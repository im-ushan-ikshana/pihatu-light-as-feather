//! Decides where the IME must keep its hands off.
//!
//! The signals Windows offers for this are the keyboard-disabled compartment, which is how
//! password boxes switch input methods off, and the `IS_PASSWORD` family of input scopes.
//! `TS_SS_NOHIDDENTEXT` is deliberately not among them: it says that a document has no
//! hidden text, which ordinary editors report too.
//!
//! The secure desktop (UAC, sign-in) is dealt with elsewhere: the service neither registers
//! for it nor activates on it.

use std::mem::ManuallyDrop;
use std::ptr::null_mut;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::Win32::UI::TextServices::*;
use windows::core::{GUID, IUnknown, Interface, Result};

use crate::edit_session::edit_now;

const SECRET_SCOPES: [InputScope; 5] = [
    IS_PASSWORD,
    IS_NUMERIC_PASSWORD,
    IS_NUMERIC_PIN,
    IS_ALPHANUMERIC_PIN,
    IS_ALPHANUMERIC_PIN_SET,
];

/// Whether `context` is a password field, read-only, or has input methods switched off. If
/// the document cannot be examined the answer is yes.
pub(crate) fn is_off_limits(
    thread_manager: &ITfThreadMgr,
    context: &ITfContext,
    client_id: u32,
) -> bool {
    is_set(thread_manager, &GUID_COMPARTMENT_KEYBOARD_DISABLED)
        || is_set(context, &GUID_COMPARTMENT_KEYBOARD_DISABLED)
        || is_set(context, &GUID_COMPARTMENT_EMPTYCONTEXT)
        || is_read_only(context)
        || holds_secret(context, client_id)
}

fn is_set(owner: &impl Interface, compartment: &GUID) -> bool {
    let value = || -> Result<VARIANT> {
        let manager: ITfCompartmentMgr = owner.cast()?;
        // SAFETY: the interfaces are live, and `compartment` is a valid GUID.
        unsafe { manager.GetCompartment(compartment)?.GetValue() }
    };
    // A compartment nobody has set is empty. Reading the field, rather than converting the
    // value, saves every application from loading propsys.dll for us.
    // SAFETY: `vt` says which field of the union is valid.
    value().is_ok_and(|value| unsafe {
        value.vt() == VT_I4 && value.Anonymous.Anonymous.Anonymous.lVal != 0
    })
}

fn is_read_only(context: &ITfContext) -> bool {
    // SAFETY: the interface is live.
    unsafe { context.GetStatus() }
        .map_or(true, |status| status.dwDynamicFlags & TF_SD_READONLY != 0)
}

fn holds_secret(context: &ITfContext, client_id: u32) -> bool {
    let document = context.clone();
    edit_now(context, client_id, TF_ES_READ, move |cookie| {
        // Most documents have no input scope, which is reported as an error.
        Ok(input_scopes(&document, cookie)
            .is_ok_and(|scopes| scopes.iter().any(|scope| SECRET_SCOPES.contains(scope))))
    })
    .unwrap_or(true)
}

fn input_scopes(context: &ITfContext, cookie: u32) -> Result<Vec<InputScope>> {
    // SAFETY: the interfaces are live and `cookie` is a read lock on `context`. On success
    // `GetInputScopes` hands over an array of `count` elements to be freed by the caller.
    unsafe {
        let property = context.GetAppProperty(&GUID_PROP_INPUTSCOPE)?;
        let value = property.GetValue(cookie, &selection(context, cookie)?)?;
        let scope: ITfInputScope = IUnknown::try_from(&value)?.cast()?;

        let (mut array, mut count) = (null_mut(), 0);
        scope.GetInputScopes(&mut array, &mut count)?;
        if array.is_null() {
            return Ok(Vec::new());
        }
        let scopes = std::slice::from_raw_parts(array, count as usize).to_vec();
        CoTaskMemFree(Some(array.cast_const().cast()));
        Ok(scopes)
    }
}

/// The selection, or the caret's position if nothing is selected.
pub(crate) fn selection(context: &ITfContext, cookie: u32) -> Result<ITfRange> {
    let mut selection = [TF_SELECTION::default()];
    let mut count = 0;
    // SAFETY: `cookie` is a lock on `context`, and `selection` has room for the one element
    // it is said to have.
    unsafe { context.GetSelection(cookie, TF_DEFAULT_SELECTION, &mut selection, &mut count)? };
    let [selection] = selection;
    ManuallyDrop::into_inner(selection.range).ok_or_else(|| TF_E_NOSELECTION.into())
}

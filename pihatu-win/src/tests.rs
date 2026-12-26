//! Drives the text service against the real TSF manager of this Windows installation. It is
//! created through the DLL's own entry point but not registered, so nothing on the machine
//! changes and no other application notices. The price is that TSF sends key events only
//! to registered services and focus events only to the foreground application, so the tests
//! call those two sinks themselves.

mod text_field;

use std::cell::Cell;
use std::ptr::null_mut;

use pihatu_core::{MAX_KEYS, Repaya};
use pihatu_settings::keys::Typed;
use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, LPARAM, S_FALSE, S_OK, WPARAM};
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};
use windows::core::{GUID, IUnknown, Interface, Result};

use crate::edit_session::edit_now;
use crate::service::{TextService, TextService_Impl};
use crate::{CLSID_PIHATU, DllGetClassObject, display_attribute};
use text_field::TextField;

thread_local! {
    /// Stands in for the user's settings.
    static CHOSEN_REPAYA: Cell<Repaya> = const { Cell::new(Repaya::Traditional) };
}

pub(crate) fn chosen_repaya() -> Repaya {
    CHOSEN_REPAYA.get()
}

thread_local! {
    /// Whether to pretend that the layout beneath is the Sinhala one, as it can happen to be.
    /// Loading it would change the keyboards of whoever runs the tests.
    static ON_SINHALA: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn as_if_on_sinhala(typed: Option<Typed>) -> Option<Typed> {
    let beneath = |c| match c {
        '.' => 'ග',
        ',' => 'ල',
        '\'' => '.',
        c if c.is_ascii_alphabetic() => 'ක',
        c => c,
    };
    typed.map(|typed| match ON_SINHALA.get() {
        true => Typed {
            beneath: Some(beneath(typed.printed)),
            ..typed
        },
        false => typed,
    })
}

/// An application with one document that has the focus, and Pihatu switched on.
struct App {
    // Fields are dropped in this order, and TSF insists on the last one being last.
    document: Document,
    service: ITfTextInputProcessorEx,
    service_id: u32,
    app_id: u32,
    thread_manager: ActiveThreadManager,
}

struct ActiveThreadManager(ITfThreadMgr);

impl std::ops::Deref for ActiveThreadManager {
    type Target = ITfThreadMgr;

    fn deref(&self) -> &ITfThreadMgr {
        &self.0
    }
}

impl Drop for ActiveThreadManager {
    fn drop(&mut self) {
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            let _ = self.0.Deactivate();
        }
    }
}

impl App {
    fn new() -> Self {
        // SAFETY: plain COM calls on live interfaces, all on this thread.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
            let thread_manager: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None::<&IUnknown>, CLSCTX_INPROC_SERVER)
                    .unwrap();
            let app_id = thread_manager.Activate().unwrap();
            let document = Document::new(&thread_manager, app_id);
            let service_id = thread_manager
                .cast::<ITfClientId>()
                .unwrap()
                .GetClientId(&CLSID_PIHATU)
                .unwrap();
            let service: ITfTextInputProcessorEx =
                class_factory().CreateInstance(None::<&IUnknown>).unwrap();
            implementation(&service)
                .start(&thread_manager, service_id)
                .unwrap();
            Self {
                thread_manager: ActiveThreadManager(thread_manager),
                app_id,
                document,
                service,
                service_id,
            }
        }
    }

    /// Presses a key the way an application does: ask first, and only deliver the key if
    /// the answer is yes. Returns whether it was consumed.
    fn press(&self, key: VIRTUAL_KEY) -> bool {
        let sink: ITfKeyEventSink = self.service.cast().unwrap();
        let key = WPARAM(key.0.into());
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            sink.OnTestKeyDown(&self.document.context, key, LPARAM(0))
                .unwrap()
                .as_bool()
                && sink
                    .OnKeyDown(&self.document.context, key, LPARAM(0))
                    .unwrap()
                    .as_bool()
        }
    }

    fn type_keys(&self, keys: &str) {
        for key in keys.bytes() {
            hold(VK_SHIFT, key.is_ascii_uppercase());
            let consumed = self.press(VIRTUAL_KEY(key.to_ascii_uppercase().into()));
            assert!(consumed, "{}", key as char);
        }
        hold(VK_SHIFT, false);
    }

    fn read<T: 'static>(&self, f: impl FnOnce(&ITfContext, u32) -> Result<T> + 'static) -> T {
        let context = self.document.context.clone();
        edit_now(
            &self.document.context,
            self.app_id,
            TF_ES_READWRITE,
            move |cookie| f(&context, cookie),
        )
        .unwrap()
    }

    fn text(&self) -> String {
        // SAFETY: the cookie is a lock on the context.
        self.read(|context, cookie| unsafe { text_of(&context.GetStart(cookie)?, context, cookie) })
    }

    fn is_composing(&self) -> bool {
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            let compositions = self
                .document
                .context
                .cast::<ITfContextComposition>()
                .unwrap()
                .EnumCompositions()
                .unwrap();
            let mut found = [None];
            let mut count = 0;
            let _ = compositions.Next(&mut found, &mut count);
            count > 0
        }
    }

    fn set_compartment(&self, owner: &impl Interface, compartment: &GUID, value: i32) {
        let manager: ITfCompartmentMgr = owner.cast().unwrap();
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            manager
                .GetCompartment(compartment)
                .unwrap()
                .SetValue(self.app_id, &VARIANT::from(value))
                .unwrap();
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = implementation(&self.service).stop();
    }
}

fn implementation(service: &ITfTextInputProcessorEx) -> &TextService_Impl {
    service.cast_object_ref::<TextService>().unwrap()
}

fn class_factory() -> IClassFactory {
    let mut factory = null_mut();
    // SAFETY: valid pointers; on success `factory` is an owned `IClassFactory`.
    unsafe {
        DllGetClassObject(&CLSID_PIHATU, &IClassFactory::IID, &mut factory)
            .ok()
            .unwrap();
        IClassFactory::from_raw(factory)
    }
}

struct Document {
    manager: ITfDocumentMgr,
    context: ITfContext,
}

impl Document {
    /// Creates an empty document and gives it the focus.
    fn new(thread_manager: &ITfThreadMgr, app_id: u32) -> Self {
        Self::with_store(thread_manager, app_id, None)
    }

    fn with_store(thread_manager: &ITfThreadMgr, app_id: u32, store: Option<&IUnknown>) -> Self {
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            let manager = thread_manager.CreateDocumentMgr().unwrap();
            let (mut context, mut cookie) = (None, 0);
            manager
                .CreateContext(app_id, 0, store, &mut context, &mut cookie)
                .unwrap();
            let context = context.unwrap();
            manager.Push(&context).unwrap();
            thread_manager.SetFocus(&manager).unwrap();
            Self { manager, context }
        }
    }
}

impl Drop for Document {
    /// TSF requires this before a document manager is released, and crashes without it.
    fn drop(&mut self) {
        // SAFETY: plain COM calls on live interfaces.
        unsafe { self.manager.Pop(TF_POPF_ALL).unwrap() };
    }
}

/// Runs what TSF has put off until the application gets back to its message loop.
fn pump_messages() {
    let mut message = MSG::default();
    // SAFETY: `message` is a local, and dispatching needs no more than that.
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&message);
        }
    }
}

/// # Safety
/// `cookie` must be a lock on `context`.
unsafe fn text_of(start: &ITfRange, context: &ITfContext, cookie: u32) -> Result<String> {
    let mut units = [0; 1024];
    let mut len = 0;
    // SAFETY: the caller holds the lock.
    unsafe {
        let range = start.Clone()?;
        range.ShiftEndToRange(cookie, &context.GetEnd(cookie)?, TF_ANCHOR_END)?;
        range.GetText(cookie, 0, &mut units, &mut len)?;
    }
    Ok(String::from_utf16(&units[..len as usize]).unwrap())
}

/// Sets whether this thread, and only this thread, sees `key` as held down.
fn hold(key: VIRTUAL_KEY, down: bool) {
    let mut keys = [0; 256];
    // SAFETY: the array has the size both calls expect.
    unsafe {
        GetKeyboardState(&mut keys).unwrap();
        keys[usize::from(key.0)] = if down { 0x80 } else { 0 };
        SetKeyboardState(&keys).unwrap();
    }
}

#[test]
fn typing_composes_in_place() {
    let app = App::new();
    app.type_keys("shrii");
    assert_eq!(app.text(), "ශ්\u{200D}රී");
    assert!(app.is_composing());

    // Space is the application's to insert, but only once the word is finished.
    assert!(!app.press(VK_SPACE));
    assert!(!app.is_composing());
    assert_eq!(app.text(), "ශ්\u{200D}රී");

    app.type_keys("laxkaa");
    assert_eq!(app.text(), "ශ්\u{200D}රීලංකා");
}

#[test]
fn shift_selects_the_other_letter() {
    let app = App::new();
    app.type_keys("koLaNa");
    assert_eq!(app.text(), "කොළණ");
}

#[test]
fn punctuation_is_what_is_printed_on_the_key() {
    ON_SINHALA.set(true);
    let app = App::new();
    app.type_keys("mata");
    // Left to the layout beneath, this would be a ග.
    assert!(app.press(VK_OEM_PERIOD));
    assert_eq!(app.text(), "මට.");
    assert!(!app.is_composing());

    // Also where there is no word to end.
    assert!(app.press(VK_OEM_COMMA));
    assert!(app.press(VK_OEM_7));
    assert_eq!(app.text(), "මට.,'");
    assert!(!app.is_composing());

    // Digits and spaces come out right by themselves, so the application gets those keys.
    assert!(!app.press(VK_7));
    assert!(!app.press(VK_SPACE));
    app.type_keys("tha");
    assert_eq!(app.text(), "මට.,'ත");
}

#[test]
fn punctuation_is_left_alone_in_password_fields_and_shortcuts() {
    ON_SINHALA.set(true);
    let app = App::new();
    hold(VK_CONTROL, true);
    assert!(!app.press(VK_OEM_PERIOD));
    hold(VK_CONTROL, false);
    app.set_compartment(
        &app.document.context,
        &GUID_COMPARTMENT_KEYBOARD_DISABLED,
        1,
    );
    assert!(!app.press(VK_OEM_PERIOD));
    assert_eq!(app.text(), "");
}

#[test]
fn backspace_edits_the_composition_and_then_the_document() {
    let app = App::new();
    app.type_keys("kra");
    assert!(app.press(VK_BACK));
    assert_eq!(app.text(), "ක්\u{200D}ර්");
    assert!(app.press(VK_BACK));
    assert!(app.press(VK_BACK));
    assert_eq!(app.text(), "");
    assert!(!app.is_composing());
    assert!(!app.press(VK_BACK));
}

#[test]
fn words_longer_than_the_buffer() {
    let app = App::new();
    let syllables = MAX_KEYS * 2;
    app.type_keys(&"ka".repeat(syllables));
    assert_eq!(app.text(), "ක".repeat(syllables));
    assert!(app.is_composing());
}

#[test]
fn shortcuts_commit_and_pass_through() {
    let app = App::new();
    app.type_keys("ka");
    hold(VK_CONTROL, true);
    assert!(!app.press(VK_CONTROL));
    assert!(app.is_composing(), "Ctrl by itself does nothing");
    assert!(!app.press(VK_S));
    hold(VK_CONTROL, false);
    assert!(!app.is_composing());
    assert_eq!(app.text(), "ක");
}

#[test]
fn losing_focus_commits() {
    let app = App::new();
    app.type_keys("ka");
    let sink: ITfThreadMgrEventSink = app.service.cast().unwrap();
    // SAFETY: plain COM calls on live interfaces.
    unsafe {
        sink.OnSetFocus(None::<&ITfDocumentMgr>, None::<&ITfDocumentMgr>)
            .unwrap();
    }
    assert!(!app.is_composing());
    assert_eq!(app.text(), "ක");
}

/// As when the user changes something in the tray app and returns to what they were writing.
#[test]
fn settings_apply_when_the_focus_returns() {
    let app = App::new();
    let sink: ITfThreadMgrEventSink = app.service.cast().unwrap();
    for repaya in [Repaya::Modern, Repaya::Traditional] {
        CHOSEN_REPAYA.set(repaya);
        // SAFETY: plain COM calls on live interfaces.
        unsafe {
            sink.OnSetFocus(None::<&ITfDocumentMgr>, None::<&ITfDocumentMgr>)
                .unwrap();
        }
        app.type_keys("karma");
        assert!(!app.press(VK_SPACE));
    }
    assert_eq!(app.text(), "කර්මකර්\u{200D}ම");
}

#[test]
fn typing_elsewhere_without_a_focus_event_commits() {
    let mut app = App::new();
    app.type_keys("ka");
    let second = Document::new(&app.thread_manager, app.app_id);
    let first = std::mem::replace(&mut app.document, second);
    app.type_keys("ma");
    assert_eq!(app.text(), "ම");

    app.document = first;
    assert_eq!(app.text(), "ක");
    assert!(!app.is_composing());
}

#[test]
fn a_document_may_close_in_the_middle_of_a_word() {
    let mut app = App::new();
    app.type_keys("ka");
    app.document = Document::new(&app.thread_manager, app.app_id);
    app.type_keys("a");
    assert_eq!(app.text(), "අ");
}

#[test]
fn moving_the_caret_away_commits() {
    let app = App::new();
    app.type_keys("ka");
    assert!(!app.press(VK_SPACE));
    app.type_keys("ma");
    app.read(|context, cookie| {
        // SAFETY: the cookie is a lock on the context, and the range is released once.
        unsafe {
            let start = context.GetStart(cookie)?;
            let mut selection = TF_SELECTION {
                range: std::mem::ManuallyDrop::new(Some(start)),
                ..Default::default()
            };
            let result = context.SetSelection(cookie, std::slice::from_ref(&selection));
            std::mem::ManuallyDrop::drop(&mut selection.range);
            result
        }
    });
    pump_messages();
    assert!(!app.is_composing());
    app.type_keys("tha");
    assert_eq!(app.text(), "තකම");
}

#[test]
fn an_application_may_end_the_composition() {
    let app = App::new();
    app.type_keys("ka");
    // SAFETY: plain COM calls on live interfaces.
    unsafe {
        app.document
            .context
            .cast::<ITfContextOwnerCompositionServices>()
            .unwrap()
            .TerminateComposition(None::<&ITfCompositionView>)
            .unwrap();
    }
    assert!(!app.is_composing());
    // Had the engine kept its keys, this would continue the old syllable.
    app.type_keys("a");
    assert_eq!(app.text(), "කඅ");
}

#[test]
fn disabled_keyboards_are_left_alone() {
    let app = App::new();
    app.type_keys("ka");
    // As when a field becomes a password field with a word half typed.
    app.set_compartment(
        &app.document.context,
        &GUID_COMPARTMENT_KEYBOARD_DISABLED,
        1,
    );
    assert!(!app.press(VK_K));
    assert!(!app.is_composing());
    app.set_compartment(
        &app.document.context,
        &GUID_COMPARTMENT_KEYBOARD_DISABLED,
        0,
    );
    assert!(app.press(VK_K));
    assert!(!app.press(VK_SPACE));

    app.set_compartment(&*app.thread_manager, &GUID_COMPARTMENT_KEYBOARD_DISABLED, 1);
    assert!(!app.press(VK_K));
    assert_eq!(app.text(), "කක්");
}

/// Whether Pihatu wants a letter typed into such a field.
fn accepts(scope: Option<InputScope>, read_only: bool) -> bool {
    let mut app = App::new();
    let store = TextField::create(scope, read_only);
    app.document = Document::with_store(&app.thread_manager, app.app_id, Some(&store));
    let sink: ITfKeyEventSink = app.service.cast().unwrap();
    // SAFETY: plain COM calls on live interfaces.
    unsafe {
        sink.OnTestKeyDown(&app.document.context, WPARAM(VK_K.0.into()), LPARAM(0))
            .unwrap()
            .as_bool()
    }
}

#[test]
fn password_fields_are_left_alone() {
    for secret in [
        IS_PASSWORD,
        IS_NUMERIC_PASSWORD,
        IS_NUMERIC_PIN,
        IS_ALPHANUMERIC_PIN,
        IS_ALPHANUMERIC_PIN_SET,
    ] {
        assert!(!accepts(Some(secret), false), "{secret:?}");
    }
    for harmless in [None, Some(IS_DEFAULT), Some(IS_EMAIL_SMTPEMAILADDRESS)] {
        assert!(accepts(harmless, false), "{harmless:?}");
    }
}

#[test]
fn read_only_documents_are_left_alone() {
    assert!(!accepts(None, true));
}

#[test]
fn the_secure_desktop_is_left_alone() {
    let app = App::new();
    implementation(&app.service).stop().unwrap();
    // Outside secure mode this fails, since only a registered service may listen for keys.
    // That it succeeds in secure mode shows that the service did not try.
    // SAFETY: plain COM calls on live interfaces.
    unsafe {
        let activate = |flags| {
            app.service
                .ActivateEx(&*app.thread_manager, app.service_id, flags)
        };
        assert!(activate(0).is_err());
        assert!(activate(TF_TMAE_SECUREMODE).is_ok());
    }
    assert!(!app.press(VK_K));
    assert_eq!(app.text(), "");
}

#[test]
fn deactivating_commits_and_disconnects() {
    let app = App::new();
    let service = implementation(&app.service);
    app.type_keys("ka");
    service.stop().unwrap();
    assert!(!app.is_composing());
    assert_eq!(app.text(), "ක");
    assert!(!app.press(VK_K));

    service.start(&app.thread_manager, app.service_id).unwrap();
    assert!(app.press(VK_K));
}

#[test]
fn the_composition_is_underlined() {
    let app = App::new();
    app.type_keys("ka");
    let atom = |app: &App| {
        app.read(|context, cookie| {
            // SAFETY: the cookie is a lock on the context.
            unsafe {
                let property = context.GetProperty(&GUID_PROP_ATTRIBUTE)?;
                let range = context.GetStart(cookie)?;
                range.ShiftEndToRange(cookie, &context.GetEnd(cookie)?, TF_ANCHOR_END)?;
                let value = property.GetValue(cookie, &range)?;
                Ok((!value.is_empty()).then(|| i32::try_from(&value).unwrap()))
            }
        })
    };
    let tagged = atom(&app).expect("the composition carries an attribute");
    // SAFETY: plain COM calls on live interfaces.
    let guid = unsafe {
        CoCreateInstance::<_, ITfCategoryMgr>(
            &CLSID_TF_CategoryMgr,
            None::<&IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .unwrap()
        .GetGUID(tagged as u32)
        .unwrap()
    };
    assert_eq!(guid, display_attribute::COMPOSING);

    app.press(VK_SPACE);
    assert_eq!(atom(&app), None);
}

#[test]
fn display_attributes_are_enumerated_once() {
    let all = display_attribute::all();
    let (mut infos, mut count) = ([None, None], 0);
    // SAFETY: plain COM calls with valid pointers.
    unsafe {
        let next = |infos: &mut [Option<ITfDisplayAttributeInfo>], count: &mut u32| {
            (Interface::vtable(&all).Next)(
                all.as_raw(),
                infos.len() as u32,
                infos.as_mut_ptr().cast(),
                count,
            )
        };
        assert_eq!(next(&mut infos, &mut count), S_FALSE);
        assert_eq!(count, 1);
        let info = infos[0].take().unwrap();
        assert_eq!(info.GetGUID().unwrap(), display_attribute::COMPOSING);
        let mut style = TF_DISPLAYATTRIBUTE::default();
        info.GetAttributeInfo(&mut style).unwrap();
        assert_eq!(style.lsStyle, TF_LS_DOT);

        assert_eq!(next(&mut infos[..1], &mut count), S_FALSE);
        assert_eq!(count, 0);
        all.Reset().unwrap();
        assert_eq!(next(&mut infos[..1], &mut count), S_OK);
    }
}

#[test]
fn only_our_class_is_served() {
    let mut object = null_mut();
    // SAFETY: valid pointers.
    let result = unsafe { DllGetClassObject(&GUID::zeroed(), &IClassFactory::IID, &mut object) };
    assert_eq!(result, CLASS_E_CLASSNOTAVAILABLE);
    assert!(object.is_null());
}

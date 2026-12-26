//! The underline beneath text that is still being composed.
//!
//! An application learns how to draw it by asking the text service for the attribute whose
//! GUID the composition is tagged with. There is just the one, and it never changes.

use std::cell::Cell;

use windows::Win32::Foundation::{E_INVALIDARG, S_FALSE};
use windows::Win32::UI::TextServices::*;
use windows::core::{BSTR, GUID, Result, implement};

use crate::thread_bound::ThreadBound;

pub(crate) const COMPOSING: GUID = GUID::from_u128(0x3a39c808_7b28_4dbd_88a7_215cd4e873f0);

#[implement(ITfDisplayAttributeInfo)]
struct Underline;

/// Finds an attribute by GUID.
pub(crate) fn find(guid: &GUID) -> Result<ITfDisplayAttributeInfo> {
    if *guid == COMPOSING {
        Ok(Underline.into())
    } else {
        Err(E_INVALIDARG.into())
    }
}

/// Enumerates all one of them.
pub(crate) fn all() -> IEnumTfDisplayAttributeInfo {
    Enumerator::at(false)
}

impl ITfDisplayAttributeInfo_Impl for Underline_Impl {
    fn GetGUID(&self) -> Result<GUID> {
        Ok(COMPOSING)
    }

    fn GetDescription(&self) -> Result<BSTR> {
        Ok(BSTR::from("Pihatu composition"))
    }

    fn GetAttributeInfo(&self, info: *mut TF_DISPLAYATTRIBUTE) -> Result<()> {
        if info.is_null() {
            return Err(E_INVALIDARG.into());
        }
        // The default colours mean "whatever the application uses".
        let underline = TF_DISPLAYATTRIBUTE {
            lsStyle: TF_LS_DOT,
            bAttr: TF_ATTR_INPUT,
            ..Default::default()
        };
        // SAFETY: not NULL, so by COM's rules it points to space for the result.
        unsafe { info.write(underline) };
        Ok(())
    }

    fn SetAttributeInfo(&self, _info: *const TF_DISPLAYATTRIBUTE) -> Result<()> {
        Ok(())
    }

    fn Reset(&self) -> Result<()> {
        Ok(())
    }
}

#[implement(IEnumTfDisplayAttributeInfo, Agile = false)]
struct Enumerator {
    done: ThreadBound<Cell<bool>>,
}

impl Enumerator {
    fn at(done: bool) -> IEnumTfDisplayAttributeInfo {
        let done = ThreadBound::new(Cell::new(done));
        Self { done }.into()
    }
}

impl IEnumTfDisplayAttributeInfo_Impl for Enumerator_Impl {
    fn Clone(&self) -> Result<IEnumTfDisplayAttributeInfo> {
        Ok(Enumerator::at(self.done.get()?.get()))
    }

    fn Next(
        &self,
        count: u32,
        infos: *mut Option<ITfDisplayAttributeInfo>,
        fetched: *mut u32,
    ) -> Result<()> {
        let done = self.done.get()?;
        if infos.is_null() {
            return Err(E_INVALIDARG.into());
        }
        let found = count > 0 && !done.replace(done.get() || count > 0);
        if found {
            // SAFETY: `infos` has room for `count` elements, which is at least one. It is
            // uninitialised by COM's rules, hence `write`.
            unsafe { infos.write(Some(Underline.into())) };
        }
        if !fetched.is_null() {
            // SAFETY: not NULL, so it points to space for the result.
            unsafe { fetched.write(found.into()) };
        }
        if u32::from(found) == count {
            Ok(())
        } else {
            Err(S_FALSE.into()) // not a failure: "fewer than you asked for"
        }
    }

    fn Reset(&self) -> Result<()> {
        self.done.get()?.set(false);
        Ok(())
    }

    fn Skip(&self, count: u32) -> Result<()> {
        if count > 0 {
            self.done.get()?.set(true);
        }
        Ok(())
    }
}

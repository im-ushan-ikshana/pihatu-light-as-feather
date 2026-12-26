//! An empty text field that declares what it is for, as password boxes in browsers and
//! modern toolkits do. TSF finds out by asking its text store for an input scope.

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, HWND, POINT, RECT};
use windows::Win32::System::Com::{CoTaskMemAlloc, FORMATETC, IDataObject};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::TextServices::*;
use windows::core::*;

use crate::thread_bound::ThreadBound;

#[implement(ITextStoreACP, Agile = false)]
pub(super) struct TextField(ThreadBound<Properties>);

struct Properties {
    scope: Option<InputScope>,
    read_only: bool,
    sink: RefCell<Option<ITextStoreACPSink>>,
    /// TSF has asked for the input scope and not collected it yet.
    asked: Cell<bool>,
}

impl TextField {
    pub(super) fn create(scope: Option<InputScope>, read_only: bool) -> IUnknown {
        let field = Self(ThreadBound::new(Properties {
            scope,
            read_only,
            sink: RefCell::new(None),
            asked: Cell::new(false),
        }));
        ITextStoreACP::from(field).cast().unwrap()
    }
}

#[implement(ITfInputScope)]
struct Scope(InputScope);

impl ITfInputScope_Impl for Scope_Impl {
    fn GetInputScopes(&self, scopes: *mut *mut InputScope, count: *mut u32) -> Result<()> {
        // SAFETY: valid pointers by COM's rules; the caller frees the array.
        unsafe {
            let array: *mut InputScope = CoTaskMemAlloc(size_of::<InputScope>()).cast();
            array.write(self.0);
            scopes.write(array);
            count.write(1);
        }
        Ok(())
    }

    fn GetPhrase(&self, _: *mut *mut BSTR, _: *mut u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetRegularExpression(&self) -> Result<BSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetSRGS(&self) -> Result<BSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetXML(&self) -> Result<BSTR> {
        Err(E_NOTIMPL.into())
    }
}

impl TextField_Impl {
    fn note_request(&self, count: u32, attributes: *const GUID) -> Result<()> {
        // SAFETY: an array of `count` GUIDs by COM's rules.
        let attributes = unsafe { std::slice::from_raw_parts(attributes, count as usize) };
        let field = self.0.get()?;
        field
            .asked
            .set(field.scope.is_some() && attributes.contains(&GUID_PROP_INPUTSCOPE));
        Ok(())
    }
}

impl ITextStoreACP_Impl for TextField_Impl {
    fn AdviseSink(&self, _: *const GUID, sink: Ref<IUnknown>, _: u32) -> Result<()> {
        let sink = sink.ok()?.cast()?;
        self.0.get()?.sink.replace(Some(sink));
        Ok(())
    }

    fn UnadviseSink(&self, _: Ref<IUnknown>) -> Result<()> {
        self.0.get()?.sink.take();
        Ok(())
    }

    fn RequestLock(&self, flags: u32) -> Result<HRESULT> {
        let sink = self.0.get()?.sink.borrow().clone().ok_or(E_INVALIDARG)?;
        // SAFETY: the interface is live, and nobody else has a lock.
        let result = unsafe { sink.OnLockGranted(TEXT_STORE_LOCK_FLAGS(flags & !TS_LF_SYNC)) };
        Ok(result.into())
    }

    fn GetStatus(&self) -> Result<TS_STATUS> {
        Ok(TS_STATUS {
            dwDynamicFlags: if self.0.get()?.read_only {
                TS_SD_READONLY
            } else {
                0
            },
            // What a normal editor reports. It must not be taken for a password field.
            dwStaticFlags: TS_SS_NOHIDDENTEXT,
        })
    }

    fn GetSelection(
        &self,
        _: u32,
        _: u32,
        selection: *mut TS_SELECTION_ACP,
        count: *mut u32,
    ) -> Result<()> {
        // SAFETY: valid pointers by COM's rules, with room for at least one selection.
        unsafe {
            selection.write(TS_SELECTION_ACP::default());
            count.write(1);
        }
        Ok(())
    }

    fn RequestSupportedAttrs(&self, _: u32, count: u32, attributes: *const GUID) -> Result<()> {
        self.note_request(count, attributes)
    }

    fn RequestAttrsAtPosition(
        &self,
        _: i32,
        count: u32,
        attributes: *const GUID,
        _: u32,
    ) -> Result<()> {
        self.note_request(count, attributes)
    }

    fn RetrieveRequestedAttrs(
        &self,
        room: u32,
        values: *mut TS_ATTRVAL,
        count: *mut u32,
    ) -> Result<()> {
        let field = self.0.get()?;
        let scope = field.scope.filter(|_| field.asked.take() && room > 0);
        // SAFETY: valid pointers by COM's rules, with space for `room` values.
        unsafe {
            count.write(scope.is_some().into());
            if let Some(scope) = scope {
                values.write(TS_ATTRVAL {
                    idAttr: GUID_PROP_INPUTSCOPE,
                    dwOverlapId: 0,
                    varValue: VARIANT::from(ITfInputScope::from(Scope(scope)).cast::<IUnknown>()?),
                });
            }
        }
        Ok(())
    }

    fn GetEndACP(&self) -> Result<i32> {
        Ok(0)
    }

    fn GetActiveView(&self) -> Result<u32> {
        Ok(0)
    }

    // The rest concerns text and layout, of which this field has none.

    fn QueryInsert(&self, _: i32, _: i32, _: u32, _: *mut i32, _: *mut i32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn SetSelection(&self, _: u32, _: *const TS_SELECTION_ACP) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetText(
        &self,
        _: i32,
        _: i32,
        _: PWSTR,
        _: u32,
        _: *mut u32,
        _: *mut TS_RUNINFO,
        _: u32,
        _: *mut u32,
        _: *mut i32,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn SetText(&self, _: u32, _: i32, _: i32, _: &PCWSTR, _: u32) -> Result<TS_TEXTCHANGE> {
        Err(E_NOTIMPL.into())
    }

    fn GetFormattedText(&self, _: i32, _: i32) -> Result<IDataObject> {
        Err(E_NOTIMPL.into())
    }

    fn GetEmbedded(&self, _: i32, _: *const GUID, _: *const GUID) -> Result<IUnknown> {
        Err(E_NOTIMPL.into())
    }

    fn QueryInsertEmbedded(&self, _: *const GUID, _: *const FORMATETC) -> Result<BOOL> {
        Err(E_NOTIMPL.into())
    }

    fn InsertEmbedded(&self, _: u32, _: i32, _: i32, _: Ref<IDataObject>) -> Result<TS_TEXTCHANGE> {
        Err(E_NOTIMPL.into())
    }

    fn InsertTextAtSelection(
        &self,
        _: u32,
        _: &PCWSTR,
        _: u32,
        _: *mut i32,
        _: *mut i32,
        _: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn InsertEmbeddedAtSelection(
        &self,
        _: u32,
        _: Ref<IDataObject>,
        _: *mut i32,
        _: *mut i32,
        _: *mut TS_TEXTCHANGE,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn RequestAttrsTransitioningAtPosition(
        &self,
        _: i32,
        _: u32,
        _: *const GUID,
        _: u32,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn FindNextAttrTransition(
        &self,
        _: i32,
        _: i32,
        _: u32,
        _: *const GUID,
        _: u32,
        _: *mut i32,
        _: *mut BOOL,
        _: *mut i32,
    ) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetACPFromPoint(&self, _: u32, _: *const POINT, _: u32) -> Result<i32> {
        Err(E_NOTIMPL.into())
    }

    fn GetTextExt(&self, _: u32, _: i32, _: i32, _: *mut RECT, _: *mut BOOL) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn GetScreenExt(&self, _: u32) -> Result<RECT> {
        Err(E_NOTIMPL.into())
    }

    fn GetWnd(&self, _: u32) -> Result<HWND> {
        Err(E_NOTIMPL.into())
    }
}

//! Pihatu as a Windows input method: an in-process COM server that implements the Text
//! Services Framework (TSF).
//!
//! Windows loads this DLL into every application the user types in. So nothing here may
//! block, panic outwards, or write anything down.
//!
//! * `service`: the text service, i.e. key events in, composition out
//! * `edit_session`: running code under a document lock
//! * `protection`: password fields and other places to stay out of
//! * `display_attribute`: the underline beneath the composition
//! * `registration`: what `regsvr32` triggers

#![cfg(windows)]

mod display_attribute;
mod edit_session;
mod keyboard;
mod protection;
mod registration;
mod service;
#[cfg(test)]
mod tests;
mod thread_bound;

use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::core::{BOOL, GUID, HRESULT, IUnknown, Interface, Ref, Result, implement};

use service::TextService;

const CLSID_PIHATU: GUID = GUID::from_u128(pihatu_settings::keyboard::CLSID);

/// Text services and server locks alive. While there are any, the DLL has to stay loaded.
static IN_USE: AtomicUsize = AtomicUsize::new(0);

struct KeepLoaded;

impl KeepLoaded {
    fn new() -> Self {
        IN_USE.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for KeepLoaded {
    fn drop(&mut self) {
        IN_USE.fetch_sub(1, Ordering::Release);
    }
}

/// Runs the body of a COM method. A panic becomes an error code, where letting it reach
/// the caller would abort the application we are a guest in.
fn guard<T>(body: impl FnOnce() -> Result<T>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(|_| Err(E_UNEXPECTED.into()))
}

#[implement(IClassFactory)]
struct ClassFactory;

impl IClassFactory_Impl for ClassFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        object: *mut *mut c_void,
    ) -> Result<()> {
        guard(|| {
            if !outer.is_null() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            if iid.is_null() || object.is_null() {
                return Err(E_POINTER.into());
            }
            let service: IUnknown = TextService::new().into();
            // SAFETY: both pointers are valid by COM's rules, and not NULL.
            unsafe { service.query(iid, object) }.ok()
        })
    }

    fn LockServer(&self, lock: BOOL) -> Result<()> {
        if lock.as_bool() {
            std::mem::forget(KeepLoaded::new());
        } else {
            drop(KeepLoaded);
        }
        Ok(())
    }
}

/// # Safety
/// Called by COM, with valid pointers.
#[unsafe(no_mangle)]
unsafe extern "system" fn DllGetClassObject(
    class: *const GUID,
    iid: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    if class.is_null() || iid.is_null() || object.is_null() {
        return E_POINTER;
    }
    guard(|| {
        // SAFETY: the pointers are valid by COM's rules, and not NULL.
        unsafe {
            object.write(std::ptr::null_mut());
            if *class != CLSID_PIHATU {
                return Err(CLASS_E_CLASSNOTAVAILABLE.into());
            }
            let factory: IClassFactory = ClassFactory.into();
            factory.query(iid, object).ok()
        }
    })
    .into()
}

#[unsafe(no_mangle)]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    if IN_USE.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

/// Run by `regsvr32 pihatu.dll`. Needs administrator rights; nothing else here does.
#[unsafe(no_mangle)]
extern "system" fn DllRegisterServer() -> HRESULT {
    guard(registration::register).into()
}

/// Run by `regsvr32 /u pihatu.dll`.
#[unsafe(no_mangle)]
extern "system" fn DllUnregisterServer() -> HRESULT {
    guard(registration::unregister).into()
}

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::Foundation::E_UNEXPECTED;
use windows::Win32::UI::TextServices::*;
use windows::core::{Result, implement};

use crate::guard;
use crate::thread_bound::ThreadBound;

type Work = Box<dyn FnOnce(u32) -> Result<()>>;

/// TSF lets nobody read or write a document without holding a lock, which it grants by
/// calling back into one of these. The `u32` is the cookie that proves the lock is held.
#[implement(ITfEditSession, Agile = false)]
struct EditSession(ThreadBound<RefCell<Option<Work>>>);

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, cookie: u32) -> Result<()> {
        guard(|| {
            let work = self.0.get()?.borrow_mut().take();
            work.ok_or(E_UNEXPECTED)?(cookie)
        })
    }
}

/// Runs `work` under a document lock and waits for its result. Fails without running it if
/// the application cannot grant the lock right now.
pub(crate) fn edit_now<T: 'static>(
    context: &ITfContext,
    client_id: u32,
    access: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    work: impl FnOnce(u32) -> Result<T> + 'static,
) -> Result<T> {
    let result = Rc::new(Cell::new(None));
    let slot = result.clone();
    request(context, client_id, access | TF_ES_SYNC, move |cookie| {
        slot.set(Some(work(cookie)));
        Ok(())
    })?;
    result.take().ok_or(E_UNEXPECTED)?
}

/// Runs `work` under a write lock as soon as the application allows: usually right away,
/// but possibly after this returns.
pub(crate) fn edit_soon(
    context: &ITfContext,
    client_id: u32,
    work: impl FnOnce(u32) -> Result<()> + 'static,
) -> Result<()> {
    request(
        context,
        client_id,
        TF_ES_READWRITE | TF_ES_ASYNCDONTCARE,
        work,
    )
}

fn request(
    context: &ITfContext,
    client_id: u32,
    flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    work: impl FnOnce(u32) -> Result<()> + 'static,
) -> Result<()> {
    let work: Work = Box::new(work);
    let session: ITfEditSession = EditSession(ThreadBound::new(RefCell::new(Some(work)))).into();
    // SAFETY: both interfaces are live for the duration of the call.
    unsafe { context.RequestEditSession(client_id, &session, flags)? }.ok()
}

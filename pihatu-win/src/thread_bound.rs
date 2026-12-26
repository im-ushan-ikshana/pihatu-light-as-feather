use std::mem::ManuallyDrop;

use windows::Win32::Foundation::RPC_E_WRONG_THREAD;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::core::Result;

/// Ties a value to the thread that created it.
///
/// TSF is apartment-threaded: a text service is created, called and released on one UI
/// thread. COM objects in Rust must nevertheless be `Send + Sync`, because nothing in the
/// type system stops a host from breaking that rule. This makes a host that does get an
/// error instead of a data race.
pub(crate) struct ThreadBound<T> {
    owner: u32,
    value: ManuallyDrop<T>,
}

// SAFETY: the value can only be reached through `get` and `drop`, and both refuse to touch
// it on any thread but the one it belongs to.
unsafe impl<T> Send for ThreadBound<T> {}
// SAFETY: as above.
unsafe impl<T> Sync for ThreadBound<T> {}

impl<T> ThreadBound<T> {
    pub(crate) fn new(value: T) -> Self {
        Self {
            owner: current_thread(),
            value: ManuallyDrop::new(value),
        }
    }

    pub(crate) fn get(&self) -> Result<&T> {
        if self.owner == current_thread() {
            Ok(&self.value)
        } else {
            Err(RPC_E_WRONG_THREAD.into())
        }
    }
}

impl<T> Drop for ThreadBound<T> {
    /// On the wrong thread this leaks the value: the only sound thing left to do with it.
    fn drop(&mut self) {
        if self.owner == current_thread() {
            // SAFETY: `drop` runs once, and nothing uses `value` after it.
            unsafe { ManuallyDrop::drop(&mut self.value) };
        }
    }
}

fn current_thread() -> u32 {
    // SAFETY: no preconditions.
    unsafe { GetCurrentThreadId() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn other_threads_are_turned_away() {
        let shared = Rc::new(());
        let bound = ThreadBound::new(shared.clone());
        assert!(bound.get().is_ok());
        std::thread::spawn(move || {
            assert_eq!(bound.get().unwrap_err().code(), RPC_E_WRONG_THREAD);
        })
        .join()
        .unwrap();
        // Dropped over there, so leaked rather than touched.
        assert_eq!(Rc::strong_count(&shared), 2);
    }
}

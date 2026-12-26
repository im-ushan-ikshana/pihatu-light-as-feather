//! The part of installing that concerns one person's account and not the whole computer. The
//! installer cannot do it itself, since it works on behalf of everyone.

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, ReleaseMutex, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
};
use windows::core::{PCWSTR, w};
use windows_registry::CURRENT_USER;

use crate::error::{Doing, Error, Result, if_present};
use crate::{STARTUP, Shortcut, guide, has_studio, keyboard};

/// Names by which Pihatu's programs find each other.
pub const TRAY_CLASS: PCWSTR = w!("PihatuTray");
pub const STUDIO_CLASS: PCWSTR = w!("Zed::Window"); // GPUI does not let one choose
pub const STUDIO_TITLE: PCWSTR = w!("Pihatu Studio");
/// Held by Studio's helper from beginning to end.
pub const STUDIO_MUTEX: PCWSTR = w!("Local\\PihatuStudio");

/// How long to wait for a program to close, in milliseconds.
const PATIENCE: u32 = 5000;

/// Puts the keyboard under Win+Space, and Studio on the desktop if it is installed. If it is not,
/// a shortcut to it may be left from when it was. One failing does not keep the other from being
/// tried. COM must be initialised on the calling thread.
pub fn set_up() -> Vec<Error> {
    let shortcut = || Shortcut::on_desktop()?.set(has_studio());
    [keyboard::add(), shortcut()]
        .into_iter()
        .filter_map(Result::err)
        .collect()
}

/// Undoes `set_up`, and removes everything else Pihatu has stored in this account.
pub fn clean_up() -> Vec<Error> {
    let shortcut = || Shortcut::on_desktop()?.set(false);
    let settings = || {
        if_present(CURRENT_USER.remove_tree(keyboard::KEY))
            .map(drop)
            .doing("remove its settings")
    };
    [
        keyboard::remove(),
        STARTUP.set(false),
        shortcut(),
        guide::remove_guide(),
        settings(),
    ]
    .into_iter()
    .filter_map(Result::err)
    .collect()
}

/// Asks the feather and Studio to close, and waits until they have, so that their files can be
/// replaced or removed.
pub fn close_programs() {
    // SAFETY: the names are constants. A window that closes in the meantime makes the calls on
    // it fail, and no more.
    unsafe {
        for (class, title) in [(TRAY_CLASS, PCWSTR::null()), (STUDIO_CLASS, STUDIO_TITLE)] {
            if let Ok(window) = FindWindowW(class, title) {
                close(window);
            }
        }
        // Studio's helper has no window. It lets go of this when it is done.
        if let Ok(mutex) = CreateMutexW(None, false, STUDIO_MUTEX) {
            WaitForSingleObject(mutex, PATIENCE);
            let _ = ReleaseMutex(mutex);
            let _ = CloseHandle(mutex);
        }
    }
}

/// # Safety
/// None beyond being a call into Windows; an invalid `window` is an error like any other.
unsafe fn close(window: HWND) {
    // SAFETY: `process` is closed exactly once, after its last use.
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_SYNCHRONIZE, false, id);
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        if let Ok(process) = process {
            WaitForSingleObject(process, PATIENCE);
            let _ = CloseHandle(process);
        }
    }
}

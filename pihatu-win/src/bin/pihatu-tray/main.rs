//! The feather in the notification area: a way to open Studio, and the settings one might want
//! to flip in passing. In Pihatu Mini, which has no Studio, it also sees to the keyboard list.
//!
//! This is a convenience. Windows loads the keyboard itself (`pihatu.dll`) without any help
//! from here, and what is typed never comes this way.
//!
//! The installer also calls on it for what concerns the account of whoever is installing:
//!
//! * `--set-up`: puts the keyboard under Win+Space, and Studio, if there, on the desktop; and stays
//! * `--close`: closes the feather and Studio, for an update
//! * `--clean-up`: closes them and removes all that Pihatu has stored in the account

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod tray;

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use pihatu_settings::account;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

    // SAFETY: no preconditions. If it fails, so will the shortcut, with a message.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    match std::env::args().nth(1).as_deref() {
        Some("--set-up") => tray::run(&account::set_up()),
        Some("--close") => {
            account::close_programs();
            Ok(())
        }
        Some("--clean-up") => {
            account::close_programs();
            // Pihatu is on its way out, and nothing that may remain does any harm.
            let _ = account::clean_up();
            Ok(())
        }
        _ => tray::run(&[]),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("On Linux, IBus and Fcitx5 have a tray icon of their own.");
}

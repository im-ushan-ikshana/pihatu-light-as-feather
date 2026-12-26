//! Pihatu Studio: practise typing, look up letters, change settings.
//!
//! It runs as two processes, so that no part of it has more rights than it needs.
//!
//! * The *window* draws, using GPUI and the couple of hundred crates that come with it. It is
//!   locked into a Windows sandbox (an AppContainer without capabilities) where the network,
//!   the registry, the user's files and other programs are out of reach. See `sandbox`.
//! * The *helper* is what the user starts. It sets up the sandbox, then does the few things
//!   the window may ask for, each of which is a single byte. See `protocol` and `helper`.
//!
//! Without the sandbox there is no window: if it cannot be set up, Studio says why and exits.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod assets;
#[cfg(windows)]
mod failure;
#[cfg(windows)]
mod helper;
#[cfg(windows)]
mod practice;
#[cfg(windows)]
mod protocol;
#[cfg(windows)]
mod sandbox;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    let result = match std::env::args_os().nth(1) {
        Some(role) if role == sandbox::WINDOW_ROLE => {
            window::run().map(|()| std::process::ExitCode::SUCCESS)
        }
        _ => helper::run(),
    };
    match result {
        Ok(code) => code,
        Err(failure) => {
            failure.show();
            failure::REPORTED.into()
        }
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Pihatu Studio is for Windows. On Linux, IBus and Fcitx5 have their own settings.");
}

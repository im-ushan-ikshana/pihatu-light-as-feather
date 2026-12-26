use std::fmt;

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_SETFOREGROUND, MessageBoxW};
use windows::core::{HSTRING, w};

/// Exit code of a process that has already told the user what went wrong.
pub const REPORTED: u8 = 2;

/// Why Studio cannot run, in words fit to show to the user. Problems that leave it running,
/// such as a setting that cannot be saved, are shown in the window instead.
#[derive(Debug)]
pub enum Failure {
    /// `doing` completes the sentence "Windows couldn't …".
    Sandbox {
        doing: &'static str,
        cause: windows::core::Error,
    },
    /// The window process was started by hand, outside of the sandbox.
    NotSandboxed,
    /// Another Studio has been closing for so long that it must be stuck.
    Busy,
    Graphics(String),
    /// The window process ended with something other than success.
    Stopped {
        code: u32,
    },
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sandbox { doing, cause } => write!(
                f,
                "Studio only runs in a sandbox that keeps it off the network, and Windows \
                 couldn't {doing}. To be on the safe side, it hasn't started.\n\n{} (0x{:08X})",
                cause.message().trim_end(),
                cause.code().0
            ),
            Self::NotSandboxed => f.write_str(
                "This part of Studio only runs in its sandbox. Please start pihatu-studio.exe \
                 without any options.",
            ),
            Self::Busy => f.write_str(
                "Another Studio is still closing. Please wait a moment and try again. If that \
                 doesn't help, end pihatu-studio.exe in Task Manager.",
            ),
            Self::Graphics(details) => write!(
                f,
                "Studio couldn't open its window. Updating or reinstalling the graphics driver \
                 usually helps.\n\n{details}"
            ),
            Self::Stopped { code } => write!(
                f,
                "Studio stopped unexpectedly and has closed. What you typed in it is gone; it is \
                 never saved.\n\nPlease open it again. If this keeps happening, mention code \
                 0x{code:08X} when you report it."
            ),
        }?;
        f.write_str("\n\nYour keyboard is not affected.")
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sandbox { cause, .. } => Some(cause),
            _ => None,
        }
    }
}

impl Failure {
    pub fn show(&self) {
        // SAFETY: the strings outlive the call.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(self.to_string()),
                w!("Pihatu Studio"),
                MB_ICONWARNING | MB_SETFOREGROUND,
            );
        }
    }
}

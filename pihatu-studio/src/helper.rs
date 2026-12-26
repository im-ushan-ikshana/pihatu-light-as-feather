//! The part of Studio outside of the sandbox. It shows nothing and decides nothing; it does
//! what the window asks for, provided that is on the list.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::windows::io::AsHandle;
use std::process::ExitCode;
use std::sync::{Mutex, PoisonError};

use pihatu_core::Repaya;
use pihatu_settings::account::{STUDIO_CLASS, STUDIO_MUTEX, STUDIO_TITLE};
use pihatu_settings::{STARTUP, Shortcut, keyboard};
use windows::Win32::Foundation::{
    CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
};
use windows::core::w;

use crate::failure::{Failure, REPORTED};
use crate::protocol::{Reply, Request, State};
use crate::sandbox::{Sandboxed, WINDOW_ROLE};

pub fn run() -> Result<ExitCode, Failure> {
    let Some(_only) = OnlyOne::claim()? else {
        return Ok(ExitCode::SUCCESS);
    };
    // SAFETY: no preconditions.
    unsafe {
        // Inherited by the window. Together with the job's limits it keeps Windows from
        // writing, and offering to send, a crash report.
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        // For the desktop shortcut. Should it fail, so will the shortcut, with a message.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let program = std::env::current_exe().map_err(|error| Failure::Sandbox {
        doing: "find pihatu-studio.exe",
        cause: error.into(),
    })?;
    let window = Sandboxed::start(&program, WINDOW_ROLE)?;
    match supervise(&window) {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(failure) => {
            // Now rather than on returning, because cleaning up after the window takes a moment.
            failure.show();
            Ok(REPORTED.into())
        }
    }
}

fn supervise(window: &Sandboxed) -> Result<(), Failure> {
    if serve(&window.from, &window.to, act).is_err() {
        // It broke the rules or the connection. Dropping `window` will end it.
        return Err(Failure::Stopped { code: 1 });
    }
    match window.wait()? {
        0 => Ok(()),
        code if code == u32::from(REPORTED) => Ok(()),
        code => Err(Failure::Stopped { code }),
    }
}

/// Answers requests until the window closes.
fn serve(
    mut requests: impl Read,
    mut replies: impl Write,
    mut act: impl FnMut(Request) -> Reply,
) -> io::Result<()> {
    while let Some(request) = Request::receive(&mut requests)? {
        act(request).send(&mut replies)?;
    }
    Ok(())
}

fn act(request: Request) -> Reply {
    let result = match request {
        Request::ReadState => Ok(()),
        Request::SetModernRepaya(true) => keyboard::set_repaya(Repaya::Modern),
        Request::SetModernRepaya(false) => keyboard::set_repaya(Repaya::Traditional),
        Request::SetStartup(on) => STARTUP.set(on),
        Request::SetShortcut(on) => Shortcut::on_desktop().and_then(|shortcut| shortcut.set(on)),
        Request::OpenGuide => pihatu_settings::open_guide(),
        Request::AddKeyboard => keyboard::add(),
    };
    let mut error = result.err();
    let state = State {
        modern_repaya: note(
            keyboard::repaya().map(|repaya| repaya == Repaya::Modern),
            &mut error,
        ),
        startup: note(STARTUP.is_on(), &mut error),
        shortcut: note(
            Shortcut::on_desktop().and_then(|shortcut| shortcut.exists()),
            &mut error,
        ),
        keyboard_installed: note(keyboard::is_installed(), &mut error),
        keyboard_added: note(keyboard::is_added(), &mut error),
    };
    Reply {
        state,
        error: error.map(|error| error.to_string()),
    }
}

/// Keeps the first error, which is the one the user's click has caused.
fn note<T>(
    result: pihatu_settings::Result<T>,
    first: &mut Option<pihatu_settings::Error>,
) -> Option<T> {
    result
        .map_err(|error| {
            first.get_or_insert(error);
        })
        .ok()
}

/// The window's end of the connection.
pub struct Helper {
    pipes: Mutex<Pipes>,
}

struct Pipes {
    from: File,
    to: File,
}

/// The helper is gone or talks nonsense. Neither can be mended from within the window.
#[derive(Debug)]
pub struct Unreachable;

impl std::fmt::Display for Unreachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "The part of Studio that reads and changes settings has stopped. Please close \
             Studio and open it again. Your settings are as they were.",
        )
    }
}

impl std::error::Error for Unreachable {}

impl Helper {
    /// Connects through standard input and output, where the helper has put the pipes.
    pub fn connect() -> io::Result<Self> {
        let from = io::stdin().as_handle().try_clone_to_owned()?.into();
        let to = io::stdout().as_handle().try_clone_to_owned()?.into();
        Ok(Self {
            pipes: Mutex::new(Pipes { from, to }),
        })
    }

    /// Waits for the reply, so not to be called from the thread that draws.
    pub fn ask(&self, request: Request) -> Result<Reply, Unreachable> {
        let pipes = self.pipes.lock().unwrap_or_else(PoisonError::into_inner);
        request.send(&pipes.to).map_err(|_| Unreachable)?;
        Reply::receive(&pipes.from).map_err(|_| Unreachable)
    }
}

/// Held for as long as this Studio is around, to keep it the only one.
struct OnlyOne(HANDLE);

impl OnlyOne {
    /// `None` if Studio is open already, in which case it is now in front.
    ///
    /// There may also be one that has just closed and is still cleaning up. Leaving because of
    /// that would look as if nothing had happened, so wait for it to finish.
    fn claim() -> Result<Option<Self>, Failure> {
        let failed = |cause| Failure::Sandbox {
            doing: "tell whether Studio is already open",
            cause,
        };
        // SAFETY: the name is a constant, and the handle is closed in `drop`.
        let mutex = unsafe { CreateMutexW(None, false, STUDIO_MUTEX) };
        let only = Self(mutex.map_err(failed)?);
        for patience in std::iter::once(0).chain([100; 100]) {
            // SAFETY: the handle is open.
            match unsafe { WaitForSingleObject(only.0, patience) } {
                WAIT_OBJECT_0 | WAIT_ABANDONED => return Ok(Some(only)),
                WAIT_TIMEOUT if bring_to_front() => return Ok(None),
                WAIT_TIMEOUT => {}
                _ => return Err(failed(windows::core::Error::from_thread())),
            }
        }
        Err(Failure::Busy)
    }
}

impl Drop for OnlyOne {
    fn drop(&mut self) {
        // SAFETY: the handle is open, and ours. Releasing fails if we never got hold of it,
        // which is fine.
        unsafe {
            let _ = ReleaseMutex(self.0);
            let _ = CloseHandle(self.0);
        }
    }
}

/// Brings Studio, or its last words, to the front. False if there is nothing to bring.
fn bring_to_front() -> bool {
    // By class as well as by title, since a folder could have that title too.
    let classes = [STUDIO_CLASS, w!("#32770")];
    // SAFETY: a window that closes in the meantime makes these calls fail, and no more.
    unsafe {
        for class in classes {
            if let Ok(window) = FindWindowW(class, STUDIO_TITLE) {
                if IsIconic(window).as_bool() {
                    let _ = ShowWindow(window, SW_RESTORE);
                }
                let _ = SetForegroundWindow(window);
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(_: Request) -> Reply {
        Reply {
            state: State::default(),
            error: None,
        }
    }

    #[test]
    fn serves_until_the_window_closes() {
        let mut requests = Vec::new();
        Request::ReadState.send(&mut requests).unwrap();
        Request::SetStartup(true).send(&mut requests).unwrap();
        let (mut seen, mut replies) = (Vec::new(), Vec::new());
        serve(&*requests, &mut replies, |request| {
            seen.push(request);
            answer(request)
        })
        .unwrap();
        assert_eq!(seen, [Request::ReadState, Request::SetStartup(true)]);
        assert_eq!(replies.len(), 2 * 7);
    }

    #[test]
    fn stops_at_the_first_thing_that_is_not_a_request() {
        let mut count = 0;
        let result = serve(&[0, 200, 0][..], io::sink(), |request| {
            count += 1;
            answer(request)
        });
        assert!(result.is_err());
        assert_eq!(count, 1);
    }

    #[test]
    fn the_first_error_is_kept() {
        let missing = |program| pihatu_settings::Error::Missing {
            program,
            folder: "C:\\".into(),
        };
        let mut error = None;
        assert_eq!(note(Ok(1), &mut error), Some(1));
        assert_eq!(note::<u8>(Err(missing("a")), &mut error), None);
        assert_eq!(note::<u8>(Err(missing("b")), &mut error), None);
        assert!(error.unwrap().to_string().starts_with("a is missing"));
    }

    #[test]
    fn a_lost_connection_is_reported() {
        let (from, _) = io::pipe().unwrap();
        let (_, to) = io::pipe().unwrap();
        let helper = Helper {
            pipes: Mutex::new(Pipes {
                from: std::os::windows::io::OwnedHandle::from(from).into(),
                to: std::os::windows::io::OwnedHandle::from(to).into(),
            }),
        };
        assert!(helper.ask(Request::ReadState).is_err());
    }
}

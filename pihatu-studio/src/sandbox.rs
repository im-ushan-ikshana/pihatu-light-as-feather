//! Runs the window where it can do no harm.
//!
//! The means is an AppContainer, the same mechanism that confines Store apps and browser
//! tabs. One that is given no capabilities has no network access: the kernel turns down every
//! connection, no matter which code asks for it. The same goes for the user's files and for
//! writing to the registry. A job object on top keeps the window from starting programs, and
//! ends it should the helper go away.

use std::ffi::c_void;
use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;

use windows::Win32::Foundation::*;
use windows::Win32::Security::Isolation::*;
use windows::Win32::Security::*;
use windows::Win32::System::JobObjects::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

use crate::failure::Failure;

/// The command-line argument that tells the program it is to be the window.
pub const WINDOW_ROLE: &str = "--window";

const NAME: PCWSTR = w!("Pihatu.Studio");

trait Doing<T> {
    fn doing(self, doing: &'static str) -> Result<T, Failure>;
}

impl<T, E: Into<windows::core::Error>> Doing<T> for Result<T, E> {
    fn doing(self, doing: &'static str) -> Result<T, Failure> {
        self.map_err(|cause| Failure::Sandbox {
            doing,
            cause: cause.into(),
        })
    }
}

/// A process in the sandbox. Its standard input and output lead here.
pub struct Sandboxed {
    pub from: File,
    pub to: File,
    process: OwnedHandle,
    /// Closing the job ends the process, so this comes before the container it runs in.
    _job: OwnedHandle,
    _container: Container,
}

impl Sandboxed {
    pub fn start(program: &Path, arguments: &str) -> Result<Self, Failure> {
        const PIPES: &str = "connect it to its helper";
        let container = Container::create()?;
        let job = create_job()?;
        let (from, their_output) = std::io::pipe().doing(PIPES)?;
        let (their_input, to) = std::io::pipe().doing(PIPES)?;
        // The two pipe ends are all that is passed on; see `HANDLE_LIST` below.
        let mut inherited = [their_input.as_raw_handle(), their_output.as_raw_handle()].map(HANDLE);
        for handle in inherited {
            // SAFETY: the handle is open.
            unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
                .doing(PIPES)?;
        }

        let mut capabilities = SECURITY_CAPABILITIES {
            AppContainerSid: container.sid,
            ..Default::default() // and that means none
        };
        let mut jobs = [HANDLE(job.as_raw_handle())];
        let mut attributes = Attributes::new(3)?;
        // SAFETY: the values have the types these attributes call for, and outlive
        // `attributes`, which is last used by `CreateProcessW` below.
        unsafe {
            attributes.set(
                PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES,
                &mut capabilities,
            )?;
            attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &mut inherited)?;
            attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &mut jobs)?;
        }

        let startup = STARTUPINFOEXW {
            StartupInfo: STARTUPINFOW {
                cb: size_of::<STARTUPINFOEXW>() as u32,
                dwFlags: STARTF_USESTDHANDLES,
                hStdInput: inherited[0],
                hStdOutput: inherited[1],
                ..Default::default()
            },
            lpAttributeList: attributes.list(),
        };
        let mut command: Vec<u16> = format!("\"{}\" {arguments}\0", program.display())
            .encode_utf16()
            .collect();
        let mut created = PROCESS_INFORMATION::default();
        // SAFETY: all pointers are to locals that outlive the call, the command line is
        // writable and NUL-terminated, and `startup` is as large as it says it is.
        unsafe {
            CreateProcessW(
                &HSTRING::from(program),
                Some(PWSTR(command.as_mut_ptr())),
                None,
                None,
                true,
                EXTENDED_STARTUPINFO_PRESENT,
                None,
                None,
                &startup.StartupInfo,
                &mut created,
            )
            .doing("start it in the sandbox")?;
            // The user has just clicked something to get here, so the window may come to the
            // front. If Windows thinks otherwise it flashes in the taskbar.
            let _ = AllowSetForegroundWindow(created.dwProcessId);
            // SAFETY: both handles are open, and ours to close.
            drop(OwnedHandle::from_raw_handle(created.hThread.0));
            Ok(Self {
                from: OwnedHandle::from(from).into(),
                to: OwnedHandle::from(to).into(),
                process: OwnedHandle::from_raw_handle(created.hProcess.0),
                _job: job,
                _container: container,
            })
        }
    }

    /// Waits for the process to end and returns its exit code.
    pub fn wait(&self) -> Result<u32, Failure> {
        const DOING: &str = "keep an eye on it";
        let process = HANDLE(self.process.as_raw_handle());
        let mut code = 0;
        // SAFETY: the handle is open, and `code` is a local.
        unsafe {
            if WaitForSingleObject(process, INFINITE) == WAIT_FAILED {
                return Err(windows::core::Error::from_thread()).doing(DOING);
            }
            GetExitCodeProcess(process, &mut code).doing(DOING)?;
        }
        Ok(code)
    }
}

/// An identity without rights, which exists for as long as Studio runs. Deleting it also
/// deletes the folder Windows sets aside for it, so nothing is left behind.
struct Container {
    sid: PSID,
}

impl Container {
    fn create() -> Result<Self, Failure> {
        // SAFETY: the strings are constants, and the SID is freed in `drop`.
        let sid = unsafe {
            CreateAppContainerProfile(NAME, w!("Pihatu Studio"), w!("Pihatu Studio"), None).or_else(
                |error| {
                    // Left over from a time when Studio could not clean up after itself.
                    if error.code() == ERROR_ALREADY_EXISTS.to_hresult() {
                        DeriveAppContainerSidFromAppContainerName(NAME)
                    } else {
                        Err(error)
                    }
                },
            )
        };
        let sid = sid.doing("create the sandbox")?;
        Ok(Self { sid })
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        // SAFETY: the SID is ours, and not used again. If the profile cannot be deleted now,
        // it is reused next time.
        unsafe {
            FreeSid(self.sid);
            let _ = DeleteAppContainerProfile(NAME);
        }
    }
}

fn create_job() -> Result<OwnedHandle, Failure> {
    const DOING: &str = "limit what it can do";
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        // A crash ends it there and then, without a report that could contain what was typed.
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    // SAFETY: `limits` is what this information class calls for, and the handle is ours.
    unsafe {
        let job = CreateJobObjectW(None, None).doing(DOING)?;
        let owned = OwnedHandle::from_raw_handle(job.0);
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )
        .doing(DOING)?;
        Ok(owned)
    }
}

/// Extra parameters for `CreateProcessW`, in the opaque form it wants them.
struct Attributes {
    /// Not bytes, because the list has to be aligned like a pointer.
    storage: Vec<usize>,
}

impl Attributes {
    const DOING: &str = "describe the sandbox";

    fn new(count: u32) -> Result<Self, Failure> {
        let mut size = 0;
        // SAFETY: the first call only reports the size, and "fails" in doing so. The second
        // gets as much space as that.
        unsafe {
            let _ = InitializeProcThreadAttributeList(None, count, None, &mut size);
            let mut attributes = Self {
                storage: vec![0; size.div_ceil(size_of::<usize>())],
            };
            let list = LPPROC_THREAD_ATTRIBUTE_LIST(attributes.storage.as_mut_ptr().cast());
            if let Err(error) =
                InitializeProcThreadAttributeList(Some(list), count, None, &mut size)
            {
                attributes.storage.clear(); // nothing for `drop` to delete
                return Err(error).doing(Self::DOING);
            }
            Ok(attributes)
        }
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.storage.as_mut_ptr().cast())
    }

    /// # Safety
    /// `value` must be what `attribute` calls for, and must outlive the last use of the list.
    unsafe fn set<T>(&mut self, attribute: u32, value: &mut T) -> Result<(), Failure> {
        // SAFETY: the list is initialised, and the caller vouches for the rest.
        unsafe {
            UpdateProcThreadAttribute(
                self.list(),
                0,
                attribute as usize,
                Some((&raw mut *value).cast_const().cast()),
                size_of::<T>(),
                None,
                None,
            )
        }
        .doing(Self::DOING)
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        if !self.storage.is_empty() {
            // SAFETY: the list is initialised, and not used again.
            unsafe { DeleteProcThreadAttributeList(self.list()) };
        }
    }
}

/// Makes sure that this process is in a sandbox without capabilities, and so without a
/// network. Asks Windows rather than trusting the command line.
pub fn verify() -> Result<(), Failure> {
    const DOING: &str = "confirm that the sandbox is in place";
    let mut token = HANDLE::default();
    // SAFETY: `token` is a local, and the handle is closed when `_owned` is dropped.
    let _owned = unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).doing(DOING)?;
        OwnedHandle::from_raw_handle(token.0)
    };
    // Room for a handful of capabilities. If there are more, the call fails, as it should.
    let mut capabilities = [0_usize; 64];
    let mut confined = 0_u32;
    let mut len = 0;
    // SAFETY: the buffers are aligned for what is written to them, and as large as stated.
    // `TOKEN_GROUPS` begins with the number of entries.
    let count = unsafe {
        GetTokenInformation(
            token,
            TokenIsAppContainer,
            Some((&raw mut confined).cast::<c_void>()),
            size_of_val(&confined) as u32,
            &mut len,
        )
        .doing(DOING)?;
        GetTokenInformation(
            token,
            TokenCapabilities,
            Some(capabilities.as_mut_ptr().cast::<c_void>()),
            size_of_val(&capabilities) as u32,
            &mut len,
        )
        .doing(DOING)?;
        capabilities.as_ptr().cast::<u32>().read()
    };
    if confined != 0 && count == 0 {
        Ok(())
    } else {
        Err(Failure::NotSandboxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::{TcpListener, TcpStream, UdpSocket};
    use std::time::Duration;

    /// "Permission denied", as opposed to "unreachable" or "timed out". Spelled out because
    /// Studio does not even enable the bindings that define it.
    const WSAEACCES: i32 = 10013;
    const ADDRESSES: &str = "PIHATU_TEST_ADDRESSES";

    /// Runs `probe` below in the sandbox. It does its own asserting.
    #[test]
    fn the_sandbox_holds() {
        assert!(matches!(verify(), Err(Failure::NotSandboxed)));

        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        udp.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let addresses = [tcp.local_addr(), udp.local_addr()].map(|a| a.unwrap().to_string());
        // SAFETY: the only other test that reads the environment runs in the child.
        unsafe { std::env::set_var(ADDRESSES, addresses.join(" ")) };

        let program = std::env::current_exe().unwrap();
        let arguments = "sandbox::tests::probe --exact --ignored --nocapture";
        let mut child = Sandboxed::start(&program, arguments).unwrap();
        let mut output = String::new();
        child.from.read_to_string(&mut output).unwrap();
        assert_eq!(child.wait().unwrap(), 0, "{output}");
        assert!(output.contains("1 passed"), "{output}");

        // Windows does not tell the sender that a datagram has been thrown away, so whether it
        // was can only be seen from here. First, that one would arrive if it were not:
        let mut datagram = [0; 16];
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        sender
            .send_to(b"outside", udp.local_addr().unwrap())
            .unwrap();
        let len = udp.recv(&mut datagram).unwrap();
        assert_eq!(&datagram[..len], b"outside", "the sandbox leaks");
        assert!(udp.recv(&mut datagram).is_err(), "the sandbox leaks");
    }

    #[test]
    #[ignore = "only makes sense inside the sandbox"]
    fn probe() {
        verify().unwrap();

        // An address reserved for documentation. Nobody is there, and nothing gets out.
        let internet = "192.0.2.1:443".parse().unwrap();
        let addresses = std::env::var(ADDRESSES).unwrap();
        let (tcp, udp) = addresses.split_once(' ').unwrap();
        let wait = Duration::from_secs(1);
        let error = TcpStream::connect_timeout(&internet, wait).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(WSAEACCES));
        assert!(TcpStream::connect_timeout(&tcp.parse().unwrap(), wait).is_err());
        // The other side checks that this does not arrive.
        let _ = UdpSocket::bind("0.0.0.0:0").and_then(|socket| socket.send_to(b"inside", udp));

        // Settings, files and programs are out of reach too.
        assert!(pihatu_settings::keyboard::set_repaya(pihatu_core::Repaya::Traditional).is_err());
        let profile = std::env::var("USERPROFILE").unwrap();
        assert!(std::fs::read_dir(Path::new(&profile).join("Documents")).is_err());
        assert!(std::fs::write(Path::new(&profile).join("pihatu-test.txt"), "x").is_err());
        assert!(
            std::process::Command::new("cmd.exe")
                .arg("/c")
                .spawn()
                .is_err()
        );
    }
}

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::MAX_PATH;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, Interface, w};

use crate::error::{Doing, Result};
use crate::guide::known_folder;
use crate::programs::{STUDIO, find};

const FILE_NAME: &str = "Pihatu Studio.lnk";

/// Studio's icon on the desktop. COM must be initialised on the calling thread.
pub struct Shortcut {
    file: PathBuf,
}

impl Shortcut {
    pub fn on_desktop() -> Result<Self> {
        let desktop = known_folder(&FOLDERID_Desktop).doing("find your desktop")?;
        Ok(Self::in_folder(&desktop))
    }

    fn in_folder(folder: &Path) -> Self {
        Self {
            file: folder.join(FILE_NAME),
        }
    }

    pub fn exists(&self) -> Result<bool> {
        match find(STUDIO) {
            Ok(studio) => self.opens(&studio),
            Err(_) => Ok(false), // there is nothing a shortcut could open
        }
    }

    pub fn set(&self, wanted: bool) -> Result<()> {
        if wanted {
            self.create(&find(STUDIO)?)
        } else {
            self.remove()
        }
    }

    /// A shortcut to a copy that has since moved does not count.
    fn opens(&self, program: &Path) -> Result<bool> {
        const DOING: &str = "read the desktop shortcut";
        if !self.file.try_exists().doing(DOING)? {
            return Ok(false);
        }
        let mut target = [0; MAX_PATH as usize];
        // SAFETY: the interfaces are live, and `target` says how long it is.
        unsafe {
            let link = new_link().doing(DOING)?;
            link.cast::<IPersistFile>()
                .and_then(|file| file.Load(&HSTRING::from(self.file.as_path()), STGM_READ))
                .doing(DOING)?;
            link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
                .doing(DOING)?;
        }
        let len = target.iter().position(|&unit| unit == 0);
        let target = String::from_utf16_lossy(&target[..len.unwrap_or(target.len())]);
        Ok(target.eq_ignore_ascii_case(&program.to_string_lossy()))
    }

    fn create(&self, program: &Path) -> Result<()> {
        // SAFETY: the interfaces are live and the strings outlive the calls.
        unsafe {
            new_link().and_then(|link| {
                link.SetPath(&HSTRING::from(program))?;
                if let Some(folder) = program.parent() {
                    link.SetWorkingDirectory(&HSTRING::from(folder))?;
                }
                link.SetDescription(w!("Practise typing Sinhala and change Pihatu's settings"))?;
                link.SetShowCmd(SW_SHOWNORMAL)?;
                link.cast::<IPersistFile>()?
                    .Save(&HSTRING::from(self.file.as_path()), true)
            })
        }
        .doing("create the desktop shortcut")
    }

    fn remove(&self) -> Result<()> {
        match std::fs::remove_file(&self.file) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result.doing("remove the desktop shortcut"),
        }
    }
}

/// # Safety
/// COM must be initialised on this thread.
unsafe fn new_link() -> windows::core::Result<IShellLinkW> {
    // SAFETY: the caller has initialised COM.
    unsafe {
        CoCreateInstance(
            &ShellLink,
            None::<&windows::core::IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creating_and_removing() {
        // SAFETY: no preconditions; balanced by the thread ending.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .unwrap();
        // Not the real desktop.
        let folder = std::env::temp_dir().join(format!("pihatu-test-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let shortcut = Shortcut::in_folder(&folder);
        let program = std::env::current_exe().unwrap();

        assert!(!shortcut.opens(&program).unwrap());
        shortcut.remove().unwrap(); // already gone, which is fine

        shortcut.create(&program).unwrap();
        assert!(shortcut.opens(&program).unwrap());
        assert!(!shortcut.opens(Path::new(r"C:\Moved\studio.exe")).unwrap());

        shortcut.remove().unwrap();
        assert!(!shortcut.opens(&program).unwrap());

        std::fs::write(&shortcut.file, "not a shortcut").unwrap();
        assert!(shortcut.opens(&program).is_err());
        shortcut.remove().unwrap();
        std::fs::remove_dir(&folder).unwrap();

        // The folder is gone, so this has to fail, and say so.
        assert!(shortcut.create(&program).is_err());
    }
}

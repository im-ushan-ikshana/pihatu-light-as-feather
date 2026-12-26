use std::path::{Path, PathBuf};

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{GUID, HSTRING, w};

use crate::error::{Doing, Result};

/// The whole guide in one file. Written by a test in `pihatu-core`, from what the engine does.
const GUIDE: &str = include_str!("../../assets/guide.html");

/// Opens the typing guide in the browser, as a file on this computer. It loads nothing from
/// anywhere, and tells the browser to see to that.
pub fn open_guide() -> Result<()> {
    let file = write_guide(&guide_folder()?)?;
    // SAFETY: the strings outlive the call.
    let result = unsafe {
        let mut execute = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            // Leaves telling the user about errors to us.
            fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
            lpVerb: w!("open"),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        let file = HSTRING::from(file.as_path());
        execute.lpFile = windows::core::PCWSTR(file.as_ptr());
        ShellExecuteExW(&mut execute)
    };
    result.doing("open the typing guide in your browser")
}

pub(crate) fn remove_guide() -> Result<()> {
    match std::fs::remove_dir_all(guide_folder()?) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result.doing("remove the typing guide"),
    }
}

fn guide_folder() -> Result<PathBuf> {
    Ok(known_folder(&FOLDERID_LocalAppData)
        .doing("find a place for the typing guide")?
        .join("Pihatu"))
}

/// Every time, so that the guide is that of this version and has not been tampered with.
fn write_guide(folder: &Path) -> Result<PathBuf> {
    let file = folder.join("typing-guide.html");
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&file, GUIDE))
        .doing("save the typing guide")?;
    Ok(file)
}

pub(crate) fn known_folder(id: &GUID) -> windows::core::Result<PathBuf> {
    // SAFETY: on success the string is ours to read and then free.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let folder = PathBuf::from(path.to_hstring().to_os_string());
        CoTaskMemFree(Some(path.as_ptr().cast_const().cast()));
        Ok(folder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_is_written_afresh() {
        let folder = std::env::temp_dir().join(format!("pihatu-guide-{}", std::process::id()));
        let file = write_guide(&folder).unwrap();
        std::fs::write(&file, "tampered with").unwrap();
        write_guide(&folder).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), GUIDE);

        // Where a file is in the way of the folder, this has to fail, and say so.
        let error = write_guide(&file).unwrap_err().to_string();
        assert!(
            error.starts_with("Pihatu couldn't save the typing guide."),
            "{error}"
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

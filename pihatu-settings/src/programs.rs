use std::path::PathBuf;
use std::process::Command;

use crate::error::{Doing, Error, Result};

pub(crate) const TRAY: &str = "pihatu-tray.exe";
pub(crate) const STUDIO: &str = "pihatu-studio.exe";

/// Whether Studio is installed. Pihatu Mini does without it.
pub fn has_studio() -> bool {
    find(STUDIO).is_ok()
}

/// Opens Studio, or brings it to the front if it is open already.
pub fn open_studio() -> Result<()> {
    Command::new(find(STUDIO)?)
        .spawn()
        .map(drop)
        .doing("open Studio")
}

/// All of Pihatu's programs live in one folder, so any of them can find the others.
pub(crate) fn find(program: &'static str) -> Result<PathBuf> {
    let path = std::env::current_exe()
        .doing("find its own folder")?
        .with_file_name(program);
    if path.is_file() {
        return Ok(path);
    }
    let folder = path.parent().map(PathBuf::from).unwrap_or_default();
    Err(Error::Missing { program, folder })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_program_is_named() {
        let error = find("no-such-program.exe").unwrap_err();
        assert!(matches!(&error, Error::Missing { folder, .. } if folder.is_dir()));
        assert!(
            error
                .to_string()
                .starts_with("no-such-program.exe is missing.")
        );
    }
}

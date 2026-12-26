use std::fmt;
use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};

pub type Result<T> = std::result::Result<T, Error>;

/// Something that went wrong, in words fit to show to the user.
#[derive(Debug)]
pub enum Error {
    /// Windows refused. `doing` completes the sentence "Pihatu couldn't …".
    Windows {
        doing: &'static str,
        cause: windows::core::Error,
    },
    /// One of Pihatu's programs is not where it belongs, which is next to the others.
    Missing {
        program: &'static str,
        folder: PathBuf,
    },
    /// Windows took the keyboard, and then did not list it.
    NotAdded,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Windows { doing, cause } => {
                let reason = cause.message();
                let reason = reason.trim_end().trim_end_matches('.');
                write!(f, "Pihatu couldn't {doing}. ")?;
                if !reason.is_empty() {
                    write!(f, "Windows says: {reason}. ")?;
                }
                write!(f, "(Error 0x{:08X})", cause.code().0)
            }
            Self::NotAdded => f.write_str(
                "Pihatu is installed, but Windows didn't add it to your keyboards. You can do that \
                 yourself: open Settings, Time & language, Language & region, add Sinhala, and \
                 choose Pihatu among its keyboards.",
            ),
            Self::Missing { program, folder } => write!(
                f,
                "{program} is missing. It belongs in {}, next to Pihatu's other files. \
                 Copy it there and try again.",
                folder.display()
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Windows { cause, .. } => Some(cause),
            Self::Missing { .. } | Self::NotAdded => None,
        }
    }
}

/// Says what was being attempted when Windows refused.
pub(crate) trait Doing<T> {
    fn doing(self, doing: &'static str) -> Result<T>;
}

impl<T, E: Into<windows::core::Error>> Doing<T> for std::result::Result<T, E> {
    fn doing(self, doing: &'static str) -> Result<T> {
        self.map_err(|cause| Error::Windows {
            doing,
            cause: cause.into(),
        })
    }
}

/// Tells "there is none", which is fine, from "it could not be read", which is not.
pub(crate) fn if_present<T>(result: windows::core::Result<T>) -> windows::core::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error)
            if [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND]
                .iter()
                .any(|absent| error.code() == absent.to_hresult()) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::E_ACCESSDENIED;

    #[test]
    fn messages_say_what_failed_and_why() {
        let refused: windows::core::Result<()> = Err(E_ACCESSDENIED.into());
        let message = refused.doing("save the setting").unwrap_err().to_string();
        assert!(message.starts_with("Pihatu couldn't save the setting. Windows says: "));
        assert!(message.ends_with("(Error 0x80070005)"), "{message}");

        let missing = Error::Missing {
            program: "pihatu-studio.exe",
            folder: r"C:\Pihatu".into(),
        };
        assert!(missing.to_string().contains(r"It belongs in C:\Pihatu,"));
    }

    #[test]
    fn absent_is_not_an_error() {
        let absent: windows::core::Result<()> = Err(ERROR_FILE_NOT_FOUND.to_hresult().into());
        assert_eq!(if_present(absent).unwrap(), None);
        let refused: windows::core::Result<()> = Err(E_ACCESSDENIED.into());
        assert!(if_present(refused).is_err());
    }
}

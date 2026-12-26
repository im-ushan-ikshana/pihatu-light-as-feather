//! Pictures, all of them built into the program.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub const FEATHER: &str = "pihatu.svg";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Alert,
    Book,
    Check,
    Chevron,
    Close,
    Copy,
    Document,
    Eye,
    Grid,
    Keyboard,
    Lock,
    Maximize,
    Minimize,
    Pen,
    Restore,
    Search,
    Shield,
    Sliders,
    Trash,
}

impl Icon {
    const ALL: [Self; 19] = [
        Self::Alert,
        Self::Book,
        Self::Check,
        Self::Chevron,
        Self::Close,
        Self::Copy,
        Self::Document,
        Self::Eye,
        Self::Grid,
        Self::Keyboard,
        Self::Lock,
        Self::Maximize,
        Self::Minimize,
        Self::Pen,
        Self::Restore,
        Self::Search,
        Self::Shield,
        Self::Sliders,
        Self::Trash,
    ];

    pub fn path(self) -> SharedString {
        format!("icon/{self:?}").into()
    }

    /// Lines on a 24 by 24 grid. The colour comes from where the icon is used.
    fn lines(self) -> &'static str {
        match self {
            Self::Alert => "M12 4 21 19.5H3ZM12 10v4M12 16.9v.1",
            Self::Book => {
                "M12 6.5C10 5 7 4.500 4 5v13.500c3-.5 6 0 8 1.500 2-1.500 5-2 8-1.500V5c-3-.5-6 0-8 1.500ZM12 6.500V20"
            }
            Self::Check => "M5 12.5 10 17.5 19.5 7",
            Self::Chevron => "M7 10l5 5 5-5",
            Self::Close => "M6.5 6.5 17.5 17.5M17.5 6.5 6.5 17.5",
            Self::Copy => "M9 9h11v11H9ZM15 9V4H4v11h5",
            Self::Document => "M6 3.5h8.5L18 7v13.5H6ZM14.500 3.500V7H18M9 11.500h6M9 15h6",
            Self::Eye => {
                "M3 12c2-4 5.200-6 9-6s7 2 9 6c-2 4-5.200 6-9 6s-7-2-9-6ZM14.800 12a2.800 2.800 0 1 1-5.600 0 2.800 2.800 0 0 1 5.600 0ZM4.500 4.500l15 15"
            }
            Self::Grid => {
                "M4 4h6.5v6.5H4ZM13.5 4H20v6.5h-6.5ZM4 13.5h6.5V20H4ZM13.5 13.5H20V20h-6.5Z"
            }
            Self::Keyboard => {
                "M3.500 7h17v10.500h-17ZM7 10.500v.1M10.300 10.500v.1M13.600 10.500v.1M17 10.500v.1M8.500 14h7"
            }
            Self::Lock => "M5.500 11h13v9h-13ZM8.500 11V8a3.500 3.500 0 0 1 7 0v3",
            Self::Maximize => "M7 7h10v10H7Z",
            Self::Minimize => "M7 12h10",
            Self::Pen => "M4 20l1-4.5L16.5 4 20 7.5 8.5 19ZM14 6.5 17.5 10",
            Self::Restore => "M7 9.500h7.500V17H7ZM9.500 9.500V7H17v7.500h-2.500",
            Self::Search => "M17 11a6 6 0 1 1-12 0 6 6 0 0 1 12 0ZM15.5 15.5 20 20",
            Self::Shield => {
                "M12 3.5 19.5 6v6c0 4.5-3.2 7.2-7.5 8.7C7.700 19.2 4.500 16.500 4.500 12V6ZM8.700 12l2.300 2.300 4.300-4.500"
            }
            Self::Sliders => "M4 8h9M17 8h3M13 5.500v5M4 16h3M11 16h9M11 13.500v5",
            Self::Trash => {
                "M4.500 7h15M9.500 7V4.500h5V7M6.500 7l1 13h9l1-13M10.500 11v5M13.500 11v5"
            }
        }
    }

    fn svg(self) -> String {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="none" stroke="#000" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" d="{}"/></svg>"##,
            self.lines()
        )
    }
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == FEATHER {
            let feather = include_bytes!("../../assets/pihatu.svg");
            return Ok(Some(Cow::Borrowed(feather)));
        }
        let icon = Icon::ALL.into_iter().find(|icon| icon.path() == path);
        Ok(icon.map(|icon| icon.svg().into_bytes().into()))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Icon::ALL.iter().map(|icon| icon.path()).collect())
    }
}

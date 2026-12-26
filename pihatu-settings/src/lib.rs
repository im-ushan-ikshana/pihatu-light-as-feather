//! What the user can choose, and where Windows keeps it. Shared by the keyboard, which only
//! reads, and by the tray app and Studio, which also write.
//!
//! Everything here is per user and works without administrator rights. Only `legal` is available
//! on all platforms: the website is generated from the same texts.

pub mod legal;

#[cfg(windows)]
mod windows_only {
    pub use crate::error::{Error, Result};
    pub use crate::guide::open_guide;
    pub use crate::programs::{has_studio, open_studio};
    pub use crate::shortcut::Shortcut;
    pub use crate::startup::STARTUP;
}
#[cfg(windows)]
pub use windows_only::*;

#[cfg(windows)]
pub mod account;
#[cfg(windows)]
mod error;
#[cfg(windows)]
mod guide;
#[cfg(windows)]
pub mod keyboard;
#[cfg(windows)]
pub mod keys;
#[cfg(windows)]
mod programs;
#[cfg(windows)]
mod shortcut;
#[cfg(windows)]
mod startup;

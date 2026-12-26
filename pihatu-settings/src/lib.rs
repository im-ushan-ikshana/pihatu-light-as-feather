//! What the user can choose, and where Windows keeps it. Shared by the keyboard, which only
//! reads, and by the tray app and Studio, which also write.
//!
//! Everything here is per user and works without administrator rights.

#![cfg(windows)]

pub mod account;
mod error;
mod guide;
pub mod keyboard;
pub mod keys;
pub mod legal;
mod programs;
mod shortcut;
mod startup;

pub use error::{Error, Result};
pub use guide::open_guide;
pub use programs::{has_studio, open_studio};
pub use shortcut::Shortcut;
pub use startup::STARTUP;

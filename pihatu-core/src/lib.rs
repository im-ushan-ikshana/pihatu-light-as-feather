//! Pihatu's Singlish-to-Sinhala engine.
//!
//! The engine keeps the ASCII keystrokes of the word being typed and derives the
//! Sinhala text from all of them on every key. Nothing is patched in place, so
//! backspace is simply "drop the last keystroke and compose again", and what is on
//! screen can never drift from what was typed. With at most [`MAX_KEYS`] keystrokes
//! to go through, that takes less than a microsecond.
//!
//! * `keymap`: which keystrokes mean what (data only, plus the compile-time trie)
//! * `compose`: how tokens combine into well-formed Sinhala Unicode
//! * `engine`: the pre-edit state machine the OS frontends drive
//! * `filter`: which characters may enter a text from outside
//! * `scheme`: the keymap as something to show to people
//! * `secret`: the fixed-size, self-erasing buffer everything is stored in

#![no_std]
#![cfg_attr(not(test), forbid(unsafe_code))]

mod compose;
mod engine;
mod filter;
mod keymap;
mod scheme;
mod secret;

pub use compose::Repaya;
pub use engine::{Disposition, Engine, Key, MAX_KEYS, Modifiers, Outcome, TEXT_CAPACITY};
pub use filter::Filter;
pub use scheme::{Kind, Mapping, explain, mappings};

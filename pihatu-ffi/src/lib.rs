//! C ABI over `pihatu-core` for the Linux input method frameworks.
//!
//! Two rules hold for every function here. No panic crosses into C: it is caught, the
//! composition is erased, and the call reports "not handled", so the user's key still
//! reaches the application. And no memory changes hands: text is copied into a struct the
//! caller owns, which leaves `pihatu_free` as the only thing there is to free.

use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};

use pihatu_core::{Engine, Filter, Key, Modifiers, Outcome, Repaya, TEXT_CAPACITY};
use zeroize::Zeroize;

/// Size of the text fields of `PihatuOutput`, including the terminating NUL.
pub const PIHATU_TEXT_SIZE: usize = 289;
const _: () = assert!(PIHATU_TEXT_SIZE == TEXT_CAPACITY + 1);

/// The composition of one input context. Not thread-safe: use it from one thread at a
/// time.
pub struct PihatuEngine(Engine);

/// What to do after a call: insert `commit` if it is not empty, then show `preedit` in
/// place of the previous one. Both are NUL-terminated UTF-8.
///
/// This holds what the user typed. Pass it to `pihatu_output_clear` once it is used.
#[repr(C)]
pub struct PihatuOutput {
    pub commit: [c_char; PIHATU_TEXT_SIZE],
    pub preedit: [c_char; PIHATU_TEXT_SIZE],
    /// Length of `preedit` in code points: the caret position at its end.
    pub preedit_chars: u32,
}

impl PihatuOutput {
    const EMPTY: Self = Self {
        commit: [0; PIHATU_TEXT_SIZE],
        preedit: [0; PIHATU_TEXT_SIZE],
        preedit_chars: 0,
    };

    fn fill(&mut self, outcome: &Outcome<'_>) {
        copy_text(&mut self.commit, outcome.commit());
        copy_text(&mut self.preedit, outcome.preedit());
        self.preedit_chars = outcome.preedit().chars().count() as u32;
    }

    fn clear(&mut self) {
        self.commit.zeroize();
        self.preedit.zeroize();
        self.preedit_chars.zeroize();
    }
}

/// `to` is all zeros beforehand and longer than any text, so the result is terminated.
fn copy_text(to: &mut [c_char; PIHATU_TEXT_SIZE], text: &str) {
    for (slot, byte) in to.iter_mut().zip(text.bytes()) {
        *slot = byte as c_char;
    }
}

/// Creates an engine, or returns NULL on failure. Release it with `pihatu_free`.
#[unsafe(no_mangle)]
pub extern "C" fn pihatu_new() -> *mut PihatuEngine {
    catch_unwind(|| Box::into_raw(Box::new(PihatuEngine(Engine::new(Repaya::default())))))
        .unwrap_or(std::ptr::null_mut())
}

/// Erases and frees an engine. NULL is allowed.
///
/// # Safety
/// `engine` must come from `pihatu_new` and must not be used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_free(engine: *mut PihatuEngine) {
    if engine.is_null() {
        return;
    }
    let _ = catch_unwind(|| {
        // SAFETY: the pointer came from `Box::into_raw` in `pihatu_new`, and the caller
        // gives up ownership here.
        drop(unsafe { Box::from_raw(engine) });
    });
}

/// Processes a key press and fills in `out`. Returns whether the key was consumed; if
/// not, the application must still receive it, after `commit` has been inserted.
///
/// `keysym` is an X11 keysym and `state` the X11 modifier mask, exactly as IBus and
/// Fcitx5 deliver them. Key releases are ignored.
///
/// # Safety
/// `engine` must be NULL or a live engine, and `out` NULL or writable. `out` need not be
/// initialised.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_process_key(
    engine: *mut PihatuEngine,
    keysym: u32,
    state: u32,
    out: *mut PihatuOutput,
) -> bool {
    // SAFETY: the caller's obligations are the same as ours.
    unsafe {
        with_engine(engine, out, |engine, out| {
            let outcome = engine.process_key(key(keysym, state), modifiers(state));
            out.fill(&outcome);
            outcome.handled()
        })
    }
}

/// Ends the composition and returns its text in `out->commit`: for when the text field
/// goes away in some other way than by a key.
///
/// # Safety
/// As for `pihatu_process_key`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_flush(engine: *mut PihatuEngine, out: *mut PihatuOutput) {
    // SAFETY: the caller's obligations are the same as ours.
    unsafe {
        with_engine(engine, out, |engine, out| {
            out.fill(&engine.flush());
            true
        });
    }
}

/// Discards the composition and erases it from memory.
///
/// # Safety
/// `engine` must be NULL or a live engine.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_reset(engine: *mut PihatuEngine) {
    let mut unused = PihatuOutput::EMPTY;
    // SAFETY: the caller vouches for `engine`, and `unused` is ours.
    unsafe {
        with_engine(engine, &raw mut unused, |engine, _| {
            engine.reset();
            true
        });
    }
}

/// Chooses between the modern spelling of `karma` (plain al-lakuna) and the traditional
/// one with a repaya, which is the default.
///
/// # Safety
/// `engine` must be NULL or a live engine.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_set_modern_repaya(engine: *mut PihatuEngine, modern: bool) {
    let mut unused = PihatuOutput::EMPTY;
    // SAFETY: the caller vouches for `engine`, and `unused` is ours.
    unsafe {
        with_engine(engine, &raw mut unused, |engine, _| {
            engine.set_repaya(if modern {
                Repaya::Modern
            } else {
                Repaya::Traditional
            });
            true
        });
    }
}

/// Whether the character with the code point `c` may enter a text from outside, as when pasting.
/// Rejects characters that are invisible but have an effect, such as those that reverse the
/// direction of text.
///
/// `state` is 0 at the beginning of a text and is updated with every call.
///
/// # Safety
/// `state` must be NULL or valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_allows(state: *mut u32, c: u32) -> bool {
    // SAFETY: the caller vouches that `state` is NULL or valid.
    let (Some(state), Some(c)) = (unsafe { state.as_mut() }, char::from_u32(c)) else {
        return false;
    };
    let mut filter = Filter::from_bits(*state);
    let allowed = filter.allows(c);
    *state = filter.to_bits();
    allowed
}

/// Erases text the caller is done with, in a way the compiler will not optimise out.
///
/// # Safety
/// `out` must be NULL or a `PihatuOutput` that one of these functions has filled in.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pihatu_output_clear(out: *mut PihatuOutput) {
    // SAFETY: the caller vouches that `out` is NULL or valid, and initialised.
    if let Some(out) = unsafe { out.as_mut() } {
        out.clear();
    }
}

/// Runs `f` with panics contained and `out` starting from empty. Returns false if a
/// pointer is NULL or `f` panicked.
///
/// # Safety
/// `engine` must be NULL or a live engine nobody else is using, and `out` NULL or
/// writable.
unsafe fn with_engine(
    engine: *mut PihatuEngine,
    out: *mut PihatuOutput,
    f: impl FnOnce(&mut Engine, &mut PihatuOutput) -> bool,
) -> bool {
    if out.is_null() {
        return false;
    }
    // SAFETY: `out` is not NULL, so it is writable. Writing before borrowing makes it
    // sound for the caller to pass uninitialised memory.
    let out = unsafe {
        out.write(PihatuOutput::EMPTY);
        &mut *out
    };
    // SAFETY: the caller vouches that `engine` is NULL or live and unaliased.
    let Some(PihatuEngine(engine)) = (unsafe { engine.as_mut() }) else {
        return false;
    };
    catch_unwind(AssertUnwindSafe(|| f(engine, out))).unwrap_or_else(|_| {
        engine.reset();
        out.clear();
        false
    })
}

const RELEASE: u32 = 1 << 30;
const CAPS_LOCK: u32 = 1 << 1;
/// Control, Mod1 (Alt), Mod4 (Super), and the virtual Super, Hyper and Meta bits.
const SHORTCUT: u32 = 1 << 2 | 1 << 3 | 1 << 6 | 1 << 26 | 1 << 27 | 1 << 28;

fn modifiers(state: u32) -> Modifiers {
    Modifiers {
        shortcut: state & SHORTCUT != 0,
        caps_lock: state & CAPS_LOCK != 0,
    }
}

fn key(keysym: u32, state: u32) -> Key {
    if state & RELEASE != 0 {
        return Key::Modifier; // like a lone Shift, it means nothing to the engine
    }
    match keysym {
        // For ASCII, a keysym is the character.
        0x20..=0x7E => Key::Char(char::from(keysym as u8)),
        0xFF08 => Key::Backspace,
        // ISO level and group shifts; Mode_switch, Num_Lock; Shift_L to Hyper_R.
        0xFE01..=0xFE13 | 0xFF7E..=0xFF7F | 0xFFE1..=0xFFEE => Key::Modifier,
        _ => Key::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_is_contained_and_erases_everything() {
        let engine = pihatu_new();
        let mut out = PihatuOutput::EMPTY;
        // SAFETY: `engine` is live until `pihatu_free`, and `out` is a local.
        unsafe {
            assert!(pihatu_process_key(engine, 'k' as u32, 0, &mut out));
            let handled = with_engine(engine, &mut out, |engine, out| {
                out.fill(&engine.process_key(Key::Char('a'), Modifiers::default()));
                panic!("deliberate: testing that this does not unwind into C");
            });
            assert!(!handled);
            assert!(!(*engine).0.is_composing());
            pihatu_free(engine);
        }
        assert!(out.commit.iter().chain(&out.preedit).all(|&b| b == 0));
        assert_eq!(out.preedit_chars, 0);
    }
}

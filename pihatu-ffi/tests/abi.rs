//! The C ABI, used the way the IBus and Fcitx5 adapters use it.

use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;
use std::ptr::null_mut;

use pihatu_ffi::*;

const BACKSPACE: u32 = 0xFF08;
const RETURN: u32 = 0xFF0D;
const SHIFT_L: u32 = 0xFFE1;
const LOCK: u32 = 1 << 1;
const CONTROL: u32 = 1 << 2;
const RELEASE: u32 = 1 << 30;

struct Context(*mut PihatuEngine);

impl Context {
    fn new() -> Self {
        let engine = pihatu_new();
        assert!(!engine.is_null());
        Self(engine)
    }

    /// Returns (handled, commit, preedit).
    fn key(&mut self, keysym: u32, state: u32) -> (bool, String, String) {
        // C callers pass uninitialised stack memory, so the test does too.
        let mut out = MaybeUninit::<PihatuOutput>::uninit();
        // SAFETY: the engine is live, and `out` is initialised by the call.
        let (handled, out) = unsafe {
            let handled = pihatu_process_key(self.0, keysym, state, out.as_mut_ptr());
            (handled, out.assume_init_ref())
        };
        let (commit, preedit) = (text(&out.commit), text(&out.preedit));
        assert_eq!(out.preedit_chars as usize, preedit.chars().count());
        (handled, commit, preedit)
    }

    fn word(&mut self, keys: &str) -> String {
        keys.chars()
            .map(|c| self.key(c as u32, 0).2)
            .last()
            .unwrap()
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: created by `pihatu_new` and not used afterwards.
        unsafe { pihatu_free(self.0) };
    }
}

fn text(field: &[c_char]) -> String {
    let bytes: Vec<u8> = field.iter().map(|&b| b as u8).collect();
    let text = CStr::from_bytes_until_nul(&bytes).expect("NUL-terminated");
    text.to_str().expect("UTF-8").to_owned()
}

#[test]
fn typing_a_word() {
    let mut context = Context::new();
    assert_eq!(context.word("shrii"), "ශ්\u{200D}රී");
    assert_eq!(
        context.key(BACKSPACE, 0),
        (true, String::new(), "ශ්\u{200D}රි".into())
    );
    assert_eq!(
        context.key(RETURN, 0),
        (false, "ශ්\u{200D}රි".into(), String::new())
    );
    assert!(!context.key(BACKSPACE, 0).0);
}

#[test]
fn modifiers_and_releases() {
    let mut context = Context::new();
    context.word("ka");
    let unchanged = (false, String::new(), "ක".to_owned());
    assert_eq!(context.key(SHIFT_L, 0), unchanged);
    assert_eq!(context.key('a' as u32, RELEASE), unchanged);
    assert_eq!(context.key(RETURN, RELEASE), unchanged);
    assert_eq!(context.key('T' as u32, LOCK).2, "කට්");
    assert_eq!(
        context.key('c' as u32, CONTROL),
        (false, "කට්".into(), String::new())
    );
}

#[test]
fn repaya_setting() {
    let mut context = Context::new();
    // SAFETY: the engine is live.
    unsafe { pihatu_set_modern_repaya(context.0, true) };
    assert_eq!(context.word("karma"), "කර්ම");
}

#[test]
fn flush_reset_and_clear() {
    let mut context = Context::new();
    let mut out = MaybeUninit::<PihatuOutput>::uninit();

    context.word("ka");
    // SAFETY: the engine is live, and `pihatu_flush` initialises `out`.
    let out = unsafe {
        pihatu_flush(context.0, out.as_mut_ptr());
        out.assume_init_mut()
    };
    assert_eq!(
        (text(&out.commit), text(&out.preedit)),
        ("ක".into(), "".into())
    );
    // SAFETY: `out` is initialised.
    unsafe { pihatu_output_clear(out) };
    assert!(out.commit.iter().all(|&b| b == 0));

    context.word("ka");
    // SAFETY: the engine is live.
    unsafe { pihatu_reset(context.0) };
    assert_eq!(
        context.key(RETURN, 0),
        (false, String::new(), String::new())
    );
}

#[test]
fn null_pointers_are_tolerated() {
    let context = Context::new();
    let mut out = MaybeUninit::<PihatuOutput>::uninit();
    // SAFETY: every function documents NULL as allowed.
    unsafe {
        assert!(!pihatu_process_key(
            null_mut(),
            'k' as u32,
            0,
            out.as_mut_ptr()
        ));
        assert_eq!(text(&out.assume_init_ref().preedit), "");
        assert!(!pihatu_process_key(context.0, 'k' as u32, 0, null_mut()));
        pihatu_flush(null_mut(), null_mut());
        pihatu_reset(null_mut());
        pihatu_set_modern_repaya(null_mut(), true);
        pihatu_output_clear(null_mut());
        pihatu_free(null_mut());
    }
}

/// Any number may arrive as a key, also those that are no character at all.
#[test]
fn odd_keys_do_no_harm() {
    let engine = pihatu_new();
    let mut out = MaybeUninit::uninit();
    let odd = [
        0,
        0x7F,
        0x80,
        0xD800,
        0xDFFF,
        0xFFFF,
        0x11_0000,
        0x0100_202E,
        0x8000_0000,
        u32::MAX,
    ];
    for keysym in odd
        .into_iter()
        .chain(0x100..0x3000)
        .chain(0x0100_0D80..0x0100_0E00)
    {
        // SAFETY: `engine` is live, and `out` is a local that the call initialises.
        unsafe {
            assert!(pihatu_process_key(engine, 'k' as u32, 0, out.as_mut_ptr()));
            assert!(
                !pihatu_process_key(engine, keysym, 0, out.as_mut_ptr()),
                "{keysym:#x}"
            );
            assert_eq!(out.assume_init_ref().preedit_chars, 0, "{keysym:#x}");
        }
    }
    // SAFETY: not used again.
    unsafe { pihatu_free(engine) };
}

#[test]
fn hidden_characters_are_not_allowed() {
    let allowed = |text: &str| {
        let mut state = 0;
        // SAFETY: `state` is a local.
        let allows = |&c: &char| unsafe { pihatu_allows(&mut state, c.into()) };
        text.chars().filter(allows).collect::<String>()
    };
    assert_eq!(
        allowed("a\u{202E}b\u{200B}\u{E0041}😀 ශ්\u{200D}රී"),
        "ab😀 ශ්\u{200D}රී"
    );
    for state in [0, 1, 2, 3, u32::MAX] {
        let mut state = state;
        // SAFETY: `state` is a local, and NULL is allowed.
        unsafe {
            assert!(!pihatu_allows(&mut state, 0xD800) && !pihatu_allows(&mut state, u32::MAX));
            assert!(!pihatu_allows(std::ptr::null_mut(), 'a' as u32));
        }
    }
}

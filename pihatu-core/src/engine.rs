use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::compose::{Repaya, compose, last_syllable};
use crate::keymap::fold_case;
use crate::secret::SecretBuf;

/// Most keystrokes one composition can hold.
pub const MAX_KEYS: usize = 32;

/// Most bytes of UTF-8 a commit or pre-edit can take. One keystroke yields at most a
/// consonant, an al-lakuna and a ZWJ, of three bytes each.
pub const TEXT_CAPACITY: usize = MAX_KEYS * 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A key that types a character, as the keyboard layout reports it.
    Char(char),
    Backspace,
    /// Shift, Ctrl, Caps Lock and the like, pressed by themselves.
    Modifier,
    /// Everything else: Enter, Tab, Esc, navigation and function keys.
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Ctrl, Alt or Super/Win is held, so the key is a shortcut and not text.
    pub shortcut: bool,
    /// Caps Lock is on *and* the character passed in already reflects it. The engine
    /// undoes that, which leaves Shift as the only thing that picks between `t` and `T`.
    pub caps_lock: bool,
}

/// What a key would do, for frontends that must answer before they may act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// The engine consumes the key and updates the composition.
    Compose,
    /// The key ends the composition and then goes to the application.
    Flush,
    /// The key goes to the application and changes nothing.
    Ignore,
}

/// One input context's composition.
///
/// Deliberately not `Debug` or `Clone`: neither should typed text reach a log, nor should
/// there be a second copy of it to erase.
pub struct Engine {
    keys: SecretBuf<MAX_KEYS>,
    preedit: SecretBuf<TEXT_CAPACITY>,
    commit: SecretBuf<TEXT_CAPACITY>,
    repaya: Repaya,
}

impl Engine {
    pub const fn new(repaya: Repaya) -> Self {
        Self {
            keys: SecretBuf::new(),
            preedit: SecretBuf::new(),
            commit: SecretBuf::new(),
            repaya,
        }
    }

    /// Takes effect from the next keystroke.
    pub fn set_repaya(&mut self, repaya: Repaya) {
        self.repaya = repaya;
    }

    pub fn is_composing(&self) -> bool {
        !self.keys.is_empty()
    }

    /// The Sinhala text of the composition in progress.
    pub fn preedit(&self) -> &str {
        self.preedit.as_str()
    }

    /// The keystrokes the composition is made of, as the engine understood them.
    pub fn keys(&self) -> &str {
        self.keys.as_str()
    }

    pub fn disposition(&self, key: Key, modifiers: Modifiers) -> Disposition {
        match key {
            Key::Modifier => Disposition::Ignore,
            Key::Char(c) if c.is_ascii_alphabetic() && !modifiers.shortcut => Disposition::Compose,
            _ if !self.is_composing() => Disposition::Ignore,
            Key::Backspace if !modifiers.shortcut => Disposition::Compose,
            _ => Disposition::Flush,
        }
    }

    pub fn process_key(&mut self, key: Key, modifiers: Modifiers) -> Outcome<'_> {
        let disposition = self.disposition(key, modifiers);
        match (disposition, key) {
            (Disposition::Ignore, _) => {}
            (Disposition::Compose, Key::Char(c)) => self.type_letter(c, modifiers.caps_lock),
            (Disposition::Compose, _) => {
                self.keys.pop();
                self.recompose();
            }
            (Disposition::Flush, _) => self.finish(),
        }
        Outcome {
            handled: disposition == Disposition::Compose,
            engine: self,
        }
    }

    /// Ends the composition and hands over its text: for focus changes, mouse clicks and
    /// anything else that is not a key.
    pub fn flush(&mut self) -> Outcome<'_> {
        self.finish();
        Outcome {
            handled: true,
            engine: self,
        }
    }

    /// Discards the composition.
    pub fn reset(&mut self) {
        self.keys.zeroize();
        self.preedit.zeroize();
        self.commit.zeroize();
    }

    fn type_letter(&mut self, c: char, caps_lock: bool) {
        // `disposition` lets only ASCII letters through, so nothing is lost here.
        let mut key = c as u8;
        if caps_lock {
            key ^= 0x20;
        }
        if self.keys.is_full() {
            self.spill();
        }
        self.keys.push(fold_case(key));
        self.recompose();
    }

    /// Makes room by committing all but the last syllable, which may still change. Input
    /// without syllables, such as a held-down key, is committed whole.
    fn spill(&mut self) {
        match last_syllable(self.keys.as_bytes()) {
            0 => self.finish(),
            start => {
                let settled = &self.keys.as_bytes()[..start];
                compose(settled, self.repaya, |c| self.commit.push_char(c));
                self.keys.drop_front(start);
            }
        }
    }

    fn finish(&mut self) {
        compose(self.keys.as_bytes(), self.repaya, |c| {
            self.commit.push_char(c);
        });
        self.keys.zeroize();
        self.preedit.zeroize();
    }

    fn recompose(&mut self) {
        self.preedit.zeroize();
        compose(self.keys.as_bytes(), self.repaya, |c| {
            self.preedit.push_char(c);
        });
    }
}

impl ZeroizeOnDrop for Engine {}

/// The result of a key. Insert [`commit`](Self::commit) first, then show
/// [`preedit`](Self::preedit). The committed text is erased when this is dropped.
#[must_use]
pub struct Outcome<'e> {
    engine: &'e mut Engine,
    handled: bool,
}

impl Outcome<'_> {
    /// Whether the key was consumed. If not, the application must still receive it.
    pub fn handled(&self) -> bool {
        self.handled
    }

    /// Finished text to insert; often empty.
    pub fn commit(&self) -> &str {
        self.engine.commit.as_str()
    }

    pub fn preedit(&self) -> &str {
        self.engine.preedit()
    }
}

impl Drop for Outcome<'_> {
    fn drop(&mut self) {
        self.engine.commit.zeroize();
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use std::string::String;

    const PLAIN: Modifiers = Modifiers {
        shortcut: false,
        caps_lock: false,
    };

    fn composing(word: &str) -> Engine {
        let mut engine = Engine::new(Repaya::Traditional);
        for c in word.chars() {
            let _ = engine.process_key(Key::Char(c), PLAIN);
        }
        assert!(engine.is_composing());
        engine
    }

    fn is_erased(engine: &Engine) -> bool {
        engine.keys.is_erased() && engine.preedit.is_erased() && engine.commit.is_erased()
    }

    #[test]
    fn every_way_out_erases_the_buffers() {
        let ways: [fn(&mut Engine); 5] = [
            |e| e.reset(),
            |e| drop(e.flush()),
            |e| drop(e.process_key(Key::Char(' '), PLAIN)),
            |e| drop(e.process_key(Key::Other, PLAIN)),
            |e| {
                while e.is_composing() {
                    let _ = e.process_key(Key::Backspace, PLAIN);
                }
            },
        ];
        for (i, leave) in ways.iter().enumerate() {
            let mut engine = composing("kshathriya");
            leave(&mut engine);
            assert!(is_erased(&engine), "way {i}");
        }
    }

    #[test]
    fn a_shrinking_preedit_leaves_no_tail() {
        let mut engine = composing("kshathriya");
        while engine.is_composing() {
            let _ = engine.process_key(Key::Backspace, PLAIN);
            assert!(engine.keys.tail_is_erased() && engine.preedit.tail_is_erased());
        }
    }

    /// Composing through a full buffer gives the same text as an unbounded one would.
    #[test]
    fn spilling_does_not_change_the_text() {
        for word in [
            "vishvavidyaalayiiyakaNDaayama",
            "raaShTriyavidhyaatmakaparyeShaNa",
            "indraxkaaryaqngrangthakShakRtii",
        ] {
            let keys = word.repeat(5);
            let mut engine = Engine::new(Repaya::Traditional);
            let mut typed = String::new();
            for c in keys.chars() {
                typed.push_str(engine.process_key(Key::Char(c), PLAIN).commit());
            }
            typed.push_str(engine.flush().commit());

            let mut expected = String::new();
            compose(keys.as_bytes(), Repaya::Traditional, |c| expected.push(c));
            assert_eq!(typed, expected);
        }
    }

    /// The densest output there is must fit; `push_char` asserts that it does.
    #[test]
    fn the_worst_case_fits() {
        for word in ["kS", "tv", "ky", "kr", "r", "rk", "k", "kkS"] {
            let engine = composing(&word.repeat(MAX_KEYS / word.len()));
            assert!(engine.preedit().len() <= TEXT_CAPACITY);
        }
    }
}

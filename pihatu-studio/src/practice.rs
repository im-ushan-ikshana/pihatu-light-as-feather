//! The practice box, minus the box: what typing does to the text in it.

use pihatu_core::{Engine, Filter, Key, Modifiers, Repaya, explain};
use zeroize::Zeroizing;

/// Plenty for practice, and a bound on what a held-down key can do.
const LIMIT: usize = 4096;

/// Uses the engine the keyboard uses, so what one sees here is what one gets elsewhere.
pub struct Practice {
    engine: Engine,
    /// Finished text. Never grows beyond its initial capacity, because that would leave a copy
    /// behind that nobody erases.
    text: Zeroizing<String>,
}

impl Practice {
    pub fn new() -> Self {
        Self {
            engine: Engine::new(Repaya::default()),
            text: Zeroizing::new(String::with_capacity(LIMIT)),
        }
    }

    pub fn set_repaya(&mut self, repaya: Repaya) {
        self.engine.set_repaya(repaya);
    }

    /// Finished text, and the word still being typed.
    pub fn text(&self) -> (&str, &str) {
        (&self.text, self.engine.preedit())
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty() && !self.engine.is_composing()
    }

    pub fn is_full(&self) -> bool {
        // Leaves room for whatever a single key can commit.
        self.text.len() + pihatu_core::TEXT_CAPACITY >= LIMIT
    }

    /// The keys of the word being typed, each with the letter it stands for.
    pub fn word(&self) -> impl Iterator<Item = (&str, Option<char>)> {
        explain(self.engine.keys())
    }

    /// `inserts` is what the key does if the engine leaves it alone, such as a space. Invisible
    /// characters, which other programs can send as key presses, are dropped.
    pub fn press(&mut self, key: Key, modifiers: Modifiers, inserts: Option<&str>) {
        if self.is_full() && key != Key::Backspace {
            return;
        }
        let outcome = self.engine.process_key(key, modifiers);
        self.text.push_str(outcome.commit());
        if outcome.handled() || modifiers.shortcut {
            return;
        }
        if key == Key::Backspace {
            self.text.pop();
            // A joiner with nothing left to join would linger unseen.
            if self.text.ends_with('\u{200D}') {
                self.text.pop();
            }
        } else if let Some(inserts) = inserts {
            let mut filter = Filter::new();
            self.text
                .extend(inserts.chars().filter(|&c| filter.allows(c)));
        }
    }

    pub fn type_all(&mut self, keys: &str) {
        for c in keys.chars() {
            self.press(
                Key::Char(c),
                Modifiers::default(),
                Some(c.encode_utf8(&mut [0; 4])),
            );
        }
    }

    pub fn clear(&mut self) {
        self.engine.reset();
        self.text = Self::new().text;
    }
}

/// What the engine makes of `keys`, for showing examples that are always right.
pub fn compose(keys: &str, repaya: Repaya) -> String {
    let mut practice = Practice::new();
    practice.set_repaya(repaya);
    practice.type_all(keys);
    let (text, word) = practice.text();
    format!("{text}{word}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Modifiers = Modifiers {
        shortcut: false,
        caps_lock: false,
    };

    fn typed(keys: &str) -> Practice {
        let mut practice = Practice::new();
        practice.type_all(keys);
        practice
    }

    #[test]
    fn words_and_spaces() {
        let practice = typed("shrii laxkaa");
        assert_eq!(practice.text(), ("ශ්\u{200D}රී ", "ලංකා"));
        let word: Vec<_> = practice.word().collect();
        assert_eq!(word[0], ("l", Some('ල')));
        assert_eq!(typed("ka, ma!").text(), ("ක, ම!", ""));
    }

    #[test]
    fn backspace_goes_on_past_the_word() {
        let mut practice = typed("kra k");
        for expected in [
            ("ක්\u{200D}ර ", ""),
            ("ක්\u{200D}ර", ""),
            ("ක්", ""),
            ("ක", ""),
        ] {
            practice.press(Key::Backspace, PLAIN, None);
            assert_eq!(practice.text(), expected);
        }
        practice.press(Key::Backspace, PLAIN, None);
        assert!(practice.is_empty());
        practice.press(Key::Backspace, PLAIN, None);
        assert!(practice.is_empty());
    }

    #[test]
    fn invisible_characters_are_dropped() {
        let mut practice = typed("ka ");
        for hidden in [
            '\u{202E}',
            '\u{2066}',
            '\u{200B}',
            '\u{200D}',
            '\u{E0041}',
            '\0',
            '\u{1B}',
        ] {
            practice.press(Key::Other, PLAIN, Some(hidden.encode_utf8(&mut [0; 4])));
        }
        assert_eq!(practice.text(), ("ක ", ""));
        practice.press(Key::Other, PLAIN, Some("😀"));
        practice.press(Key::Other, PLAIN, Some("<"));
        assert_eq!(practice.text(), ("ක 😀<", ""));
    }

    #[test]
    fn shortcuts_insert_nothing() {
        let mut practice = typed("ka");
        let shortcut = Modifiers {
            shortcut: true,
            ..PLAIN
        };
        practice.press(Key::Char('s'), shortcut, Some("s"));
        assert_eq!(practice.text(), ("ක", ""));
    }

    #[test]
    fn it_fills_up_without_reallocating() {
        let mut practice = Practice::new();
        let before = practice.text.as_ptr();
        for _ in 0..LIMIT {
            practice.type_all("ksha ");
        }
        assert!(practice.is_full());
        assert_eq!(practice.text.as_ptr(), before);
        practice.press(Key::Backspace, PLAIN, None);
        practice.clear();
        assert!(practice.is_empty() && !practice.is_full());
    }

    #[test]
    fn examples_come_out_right() {
        assert_eq!(compose("karma", Repaya::Modern), "කර්ම");
        assert_eq!(compose("karma", Repaya::Traditional), "කර්\u{200D}ම");
    }
}

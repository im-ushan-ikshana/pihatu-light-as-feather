//! The engine as a frontend sees it: which keys it takes, and when text is committed.

use pihatu_core::{Disposition, Engine, Key, MAX_KEYS, Modifiers, Repaya, TEXT_CAPACITY};

const PLAIN: Modifiers = Modifiers {
    shortcut: false,
    caps_lock: false,
};
const SHORTCUT: Modifiers = Modifiers {
    shortcut: true,
    ..PLAIN
};
const CAPS_LOCK: Modifiers = Modifiers {
    caps_lock: true,
    ..PLAIN
};

fn composing(word: &str) -> Engine {
    let mut engine = Engine::new(Repaya::Traditional);
    for c in word.chars() {
        assert!(engine.process_key(Key::Char(c), PLAIN).handled());
    }
    engine
}

/// After each backspace the pre-edit is what typing the remaining keys would have given.
#[test]
fn backspace_undoes_one_keystroke_at_a_time() {
    for word in [
        "kshathriya",
        "chandra",
        "ingreesi",
        "karmaya",
        "kanqda",
        "kRRndga",
    ] {
        let mut engine = composing(word);
        for len in (0..word.len()).rev() {
            let outcome = engine.process_key(Key::Backspace, PLAIN);
            assert!(outcome.handled());
            assert_eq!(outcome.commit(), "");
            assert_eq!(outcome.preedit(), composing(&word[..len]).preedit());
        }
        assert!(!engine.is_composing());
        assert!(!engine.process_key(Key::Backspace, PLAIN).handled());
    }
}

#[test]
fn word_boundaries_commit_and_reach_the_application() {
    let boundaries = [
        Key::Char(' '),
        Key::Char('.'),
        Key::Char('7'),
        Key::Char('é'),
        Key::Other,
    ];
    for key in boundaries {
        let mut engine = composing("amma");
        let outcome = engine.process_key(key, PLAIN);
        assert!(!outcome.handled(), "{key:?}");
        assert_eq!(outcome.commit(), "අම්ම", "{key:?}");
        assert_eq!(outcome.preedit(), "", "{key:?}");
        drop(outcome);

        // The text is handed over once.
        assert_eq!(engine.process_key(key, PLAIN).commit(), "");
    }
}

#[test]
fn shortcuts_are_never_consumed() {
    for key in [Key::Char('s'), Key::Backspace, Key::Other] {
        assert!(!composing("").process_key(key, SHORTCUT).handled());

        // Ctrl+S in the middle of a word has to save the word too.
        let mut engine = composing("ka");
        let outcome = engine.process_key(key, SHORTCUT);
        assert!(!outcome.handled());
        assert_eq!(outcome.commit(), "ක");
    }
}

#[test]
fn pressing_shift_does_not_end_the_word() {
    let mut engine = composing("ka");
    let outcome = engine.process_key(Key::Modifier, SHORTCUT);
    assert!(!outcome.handled());
    assert_eq!((outcome.commit(), outcome.preedit()), ("", "ක"));
}

/// With Caps Lock on, the layout reports `T` for a bare T key and `t` for Shift+T.
#[test]
fn caps_lock_does_not_change_the_letters() {
    for (key, expected) in [('T', "ට්"), ('t', "ඨ්")] {
        let mut engine = composing("");
        let outcome = engine.process_key(Key::Char(key), CAPS_LOCK);
        assert_eq!(outcome.preedit(), expected);
    }
}

#[test]
fn a_held_down_key_stays_bounded() {
    for key in ['k', 'a', 'x', 'q', 'z', 'r'] {
        let mut engine = composing("");
        let mut committed = 0;
        for _ in 0..10_000 {
            let outcome = engine.process_key(Key::Char(key), PLAIN);
            assert!(outcome.handled());
            assert!(outcome.commit().len() <= TEXT_CAPACITY);
            assert!(outcome.preedit().len() <= TEXT_CAPACITY);
            committed += outcome.commit().len();
        }
        assert!(committed > 0, "{key}");
    }
}

/// The syllable being typed survives the buffer filling up under it.
#[test]
fn a_full_buffer_keeps_the_open_syllable() {
    let mut engine = composing(&"ka".repeat(MAX_KEYS / 2 - 1));
    let _ = engine.process_key(Key::Char('k'), PLAIN);
    let _ = engine.process_key(Key::Char('r'), PLAIN);
    let outcome = engine.process_key(Key::Char('i'), PLAIN);
    assert_eq!(outcome.commit(), "ක".repeat(MAX_KEYS / 2 - 1));
    assert_eq!(outcome.preedit(), "ක්\u{200D}රි");
}

/// Every string of up to three letters: well-formed output, and no key is unaccounted for.
#[test]
fn no_input_produces_malformed_text() {
    let letters: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
    let is_consonant = |c: char| ('\u{0D9A}'..='\u{0DC6}').contains(&c);
    let is_sign = |c: char| ('\u{0DCF}'..='\u{0DDF}').contains(&c) || c == '\u{0DF2}';

    for i in 0..letters.len().pow(3) {
        let n = letters.len();
        let mut engine = composing("");
        for key in [letters[i / n / n], letters[i / n % n], letters[i % n]] {
            let _ = engine.process_key(Key::Char(key), PLAIN);
        }
        let text: Vec<char> = engine.preedit().chars().collect();
        assert!(!text.is_empty());
        for (at, &c) in text.iter().enumerate() {
            let before = at.checked_sub(1).map(|b| text[b]);
            let after = text.get(at + 1).copied();
            let ok = match c {
                '\u{200D}' => before == Some('\u{0DCA}') && after.is_some_and(is_consonant),
                '\u{0DCA}' => before.is_some_and(is_consonant),
                c if is_sign(c) => before.is_some_and(is_consonant),
                _ => true,
            };
            assert!(ok, "{text:?}");
        }
    }
}

#[test]
fn disposition_predicts_process_key() {
    let keys = [
        Key::Char('k'),
        Key::Char(' '),
        Key::Backspace,
        Key::Modifier,
        Key::Other,
    ];
    for word in ["", "ka"] {
        for key in keys {
            for modifiers in [PLAIN, SHORTCUT, CAPS_LOCK] {
                let mut engine = composing(word);
                let disposition = engine.disposition(key, modifiers);
                let outcome = engine.process_key(key, modifiers);
                assert_eq!(outcome.handled(), disposition == Disposition::Compose);
                assert_eq!(
                    !outcome.commit().is_empty(),
                    disposition == Disposition::Flush
                );
            }
        }
    }
}

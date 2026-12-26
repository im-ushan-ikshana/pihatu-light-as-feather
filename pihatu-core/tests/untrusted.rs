//! Input that is not meant well, or not meant for Pihatu: every character there is, in every
//! state the engine can be in, and texts made to deceive.

use pihatu_core::{Engine, Filter, Key, MAX_KEYS, Modifiers, Repaya, TEXT_CAPACITY};

const PLAIN: Modifiers = Modifiers {
    shortcut: false,
    caps_lock: false,
};

fn every_character() -> impl Iterator<Item = char> {
    '\0'..=char::MAX
}

/// All the engine may ever produce: Sinhala, the joiner, and Latin letters that stand for no
/// Sinhala one, such as z.
fn is_expected(c: char) -> bool {
    matches!(c, '\u{0D81}'..='\u{0DF4}' | '\u{200D}') || c.is_ascii_alphabetic()
}

fn filtered(text: &str) -> String {
    let mut filter = Filter::new();
    text.chars().filter(|&c| filter.allows(c)).collect()
}

#[test]
fn only_latin_letters_get_into_the_engine() {
    let mut idle = Engine::new(Repaya::Traditional);
    for c in every_character() {
        let mut composing = Engine::new(Repaya::Traditional);
        let _ = composing.process_key(Key::Char('k'), PLAIN);
        for engine in [&mut idle, &mut composing] {
            let handled = engine.process_key(Key::Char(c), PLAIN).handled();
            assert_eq!(handled, c.is_ascii_alphabetic(), "{c:?}");
            let odd = engine.preedit().chars().find(|&c| !is_expected(c));
            assert_eq!(odd, None, "{c:?}");
            if !handled {
                assert!(engine.keys().is_empty(), "{c:?} was remembered");
            }
        }
        idle.reset();
    }
}

#[test]
fn nothing_unexpected_comes_out() {
    // The same sequence every time, and different from any that was thought of.
    let mut seed = 0x2545_F491_4F6C_DD1Du64;
    let mut random = move |below: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 32) as u32 % below
    };
    let mut engine = Engine::new(Repaya::Modern);
    for _ in 0..300_000 {
        let key = match random(10) {
            0 => Key::Backspace,
            1 => Key::Other,
            2 => Key::Modifier,
            3 => char::from_u32(random(0x11_0000)).map_or(Key::Other, Key::Char),
            _ => Key::Char(char::from(
                b"abcdefghijklmnopqrstuvwxyzADHILNOSTU"[random(36) as usize],
            )),
        };
        let modifiers = Modifiers {
            shortcut: random(20) == 0,
            caps_lock: random(20) == 0,
        };
        let outcome = engine.process_key(key, modifiers);
        for text in [outcome.commit(), outcome.preedit()] {
            assert!(
                text.len() <= TEXT_CAPACITY && text.chars().all(is_expected),
                "{text:?}"
            );
        }
        drop(outcome);
        assert!(engine.keys().len() <= MAX_KEYS);
    }
}

#[test]
fn hidden_characters_are_rejected_wherever_they_are() {
    let hidden = |c: char| {
        let code = c as u32;
        (c.is_control() && c != '\n' && c != '\t')
            || matches!(code, 0x202A..=0x202E | 0x2066..=0x2069 | 0x200E | 0x200F | 0x061C)
            || matches!(
                code,
                0x200B | 0x2060..=0x2064 | 0xFEFF | 0x00AD | 0x2028 | 0x2029
            )
            || matches!(code, 0xE0000..=0xE01EF | 0xE000..=0xF8FF | 0xFFF9..=0xFFFB | 0x3164)
            || code & 0xFFFE == 0xFFFE
    };
    for c in every_character().filter(|&c| hidden(c)) {
        assert_eq!(filtered(&format!("ab{c}c")), "abc", "U+{:04X}", c as u32);
    }
}

#[test]
fn attacks_lose_their_effect() {
    for (attack, harmless) in [
        // Trojan Source: looks different from what it is
        ("invoice\u{202E}fdp.exe", "invoicefdp.exe"),
        ("a\u{2066}b\u{2069}c", "abc"),
        // A hidden message in tags, and one in selectors
        ("hi\u{E0001}\u{E0068}\u{E0069}", "hi"),
        ("a\u{E0100}\u{E0101}b", "ab"),
        // Words that look the same and are not
        ("pi\u{200B}ha\u{2060}tu\u{FEFF}", "pihatu"),
        // The end of a string or a terminal command
        ("a\0b\u{1B}[2Jc\u{2028}d", "ab[2Jcd"),
        ("\u{200D}\u{200D}k\u{200D}\u{200D}\u{200D}", "k\u{200D}"),
    ] {
        assert_eq!(filtered(attack), harmless);
    }
    let pile = format!("a{}", "\u{0301}".repeat(500));
    assert_eq!(filtered(&pile).chars().count(), 5);
    // Markup is ordinary text. Whoever shows it has to treat it as such.
    assert_eq!(
        filtered("<img src=x onerror=alert(1)>"),
        "<img src=x onerror=alert(1)>"
    );
}

#[test]
fn ordinary_text_passes_unchanged() {
    for text in [
        "ශ්\u{200D}රී ලංකා, කර්\u{200D}ම\nක්\u{200D}ෂ\t1.",
        "Crème brûlée, Việt Nam, Ελλάδα, Привет, 中文, தமிழ், हिन्दी, עברית, العربية",
        "👨\u{200D}👩\u{200D}👧\u{200D}👦 ❤\u{FE0F} 👍🏽 🇱🇰 1\u{FE0F}\u{20E3} 🏳\u{FE0F}\u{200D}🌈",
        "e\u{0301}\u{0323}",
    ] {
        assert_eq!(filtered(text), text);
        assert_eq!(filtered(&filtered(text)), filtered(text));
    }
}

#[test]
fn the_engine_passes_its_own_filter() {
    let letters = || (b'a'..=b'z').chain(b'A'..=b'Z').map(char::from);
    for a in letters() {
        for b in letters() {
            for c in letters() {
                let mut engine = Engine::new(Repaya::Traditional);
                for key in [a, b, c] {
                    let _ = engine.process_key(Key::Char(key), PLAIN);
                }
                assert_eq!(filtered(engine.preedit()), engine.preedit(), "{a}{b}{c}");
            }
        }
    }
}

#[test]
fn the_state_survives_as_a_number() {
    let mut filter = Filter::new();
    for c in "a\u{0301}\u{0301}\u{200D}b \u{200D}c".chars() {
        let mut other = Filter::from_bits(filter.to_bits());
        assert_eq!(filter.allows(c), other.allows(c));
        assert_eq!(filter, other);
    }
}

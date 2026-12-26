use pihatu_core::{Engine, Key, Kind, Modifiers, Repaya, explain, mappings};

fn typed(keys: &str) -> Engine {
    let mut engine = Engine::new(Repaya::default());
    for c in keys.chars() {
        let _ = engine.process_key(Key::Char(c), Modifiers::default());
    }
    engine
}

/// Typing what the key map says gives the letter it says, for all of it.
#[test]
fn the_key_map_tells_the_truth() {
    let mut count = 0;
    for mapping in mappings() {
        let (first, second) = mapping.keys;
        // A consonant is shown without the al-lakuna it has until a vowel follows.
        let vowel = match mapping.kind {
            Kind::Consonant | Kind::Prenasalised => "a",
            Kind::Vowel | Kind::Sign => "",
        };
        let keys = format!("{first}{second}{vowel}");
        assert_eq!(typed(&keys).preedit(), mapping.letter.to_string(), "{keys}");
        count += 1;
    }
    assert!(count > 80, "only {count}");
}

#[test]
fn words_come_apart_into_letters() {
    let engine = typed("shrii");
    let parts: Vec<_> = explain(engine.keys()).collect();
    assert_eq!(
        parts,
        [("sh", Some('ශ')), ("r", Some('ර')), ("ii", Some('ඊ'))]
    );

    // As the engine understood it: `K` is just another `k`.
    let engine = typed("Kaqi");
    let parts: Vec<_> = explain(engine.keys()).collect();
    assert_eq!(
        parts,
        [
            ("k", Some('ක')),
            ("a", Some('අ')),
            ("q", None),
            ("i", Some('ඉ'))
        ]
    );
    assert_eq!(explain("").count(), 0);
}

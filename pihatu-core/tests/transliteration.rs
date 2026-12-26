//! What typing a word produces. Joiners are spelled out as `\u{200D}` because they are
//! invisible, and their absence or presence is half of what is being tested.

use pihatu_core::{Engine, Key, Modifiers, Repaya};

fn typed(keys: &str, repaya: Repaya) -> String {
    let mut engine = Engine::new(repaya);
    for c in keys.chars() {
        assert!(
            engine
                .process_key(Key::Char(c), Modifiers::default())
                .handled()
        );
    }
    engine.preedit().to_owned()
}

#[track_caller]
fn check(cases: &[(&str, &str)]) {
    let failures: Vec<_> = cases
        .iter()
        .map(|&(keys, expected)| (keys, expected, typed(keys, Repaya::Traditional)))
        .filter(|(_, expected, actual)| expected != actual)
        .map(|(keys, expected, actual)| {
            format!(
                "{keys}: expected {expected} ({}), got {actual} ({})",
                expected.escape_unicode(),
                actual.escape_unicode()
            )
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn independent_vowels() {
    check(&[
        ("a", "අ"),
        ("aa", "ආ"),
        ("A", "ඇ"),
        ("ae", "ඇ"),
        ("AA", "ඈ"),
        ("aee", "ඈ"),
        ("i", "ඉ"),
        ("ii", "ඊ"),
        ("ee", "ඊ"),
        ("u", "උ"),
        ("uu", "ඌ"),
        ("oo", "ඌ"),
        ("R", "ඍ"),
        ("RR", "ඎ"),
        ("e", "එ"),
        ("E", "ඒ"),
        ("ea", "ඒ"),
        ("ai", "ඓ"),
        ("o", "ඔ"),
        ("O", "ඕ"),
        ("oe", "ඕ"),
        ("au", "ඖ"),
        // After another vowel they stay independent.
        ("aai", "ආඉ"),
        ("kaaa", "කාඅ"),
    ]);
}

/// Code points, not glyphs: signs follow the consonant and are never split in two.
#[test]
fn vowel_signs() {
    check(&[
        ("k", "\u{0D9A}\u{0DCA}"),
        ("ka", "\u{0D9A}"),
        ("kaa", "\u{0D9A}\u{0DCF}"),
        ("kA", "\u{0D9A}\u{0DD0}"),
        ("kAA", "\u{0D9A}\u{0DD1}"),
        ("ki", "\u{0D9A}\u{0DD2}"),
        ("kii", "\u{0D9A}\u{0DD3}"),
        ("ku", "\u{0D9A}\u{0DD4}"),
        ("kuu", "\u{0D9A}\u{0DD6}"),
        ("kR", "\u{0D9A}\u{0DD8}"),
        ("kRR", "\u{0D9A}\u{0DF2}"),
        ("ke", "\u{0D9A}\u{0DD9}"),
        ("kE", "\u{0D9A}\u{0DDA}"),
        ("kai", "\u{0D9A}\u{0DDB}"),
        ("ko", "\u{0D9A}\u{0DDC}"),
        ("kO", "\u{0D9A}\u{0DDD}"),
        ("kau", "\u{0D9A}\u{0DDE}"),
    ]);
}

#[test]
fn consonants() {
    check(&[
        ("kha", "ඛ"),
        ("gha", "ඝ"),
        ("Xa", "ඞ"),
        ("cha", "ච"),
        ("Cha", "ඡ"),
        ("chha", "ඡ"),
        ("ja", "ජ"),
        ("jha", "ඣ"),
        ("kna", "ඤ"),
        ("gna", "ඥ"),
        ("ta", "ට"),
        ("Ta", "ඨ"),
        ("tha", "ත"),
        ("Tha", "ථ"),
        ("THa", "ථ"),
        ("da", "ඩ"),
        ("Da", "ඪ"),
        ("dha", "ද"),
        ("Dha", "ධ"),
        ("DHa", "ධ"),
        ("na", "න"),
        ("Na", "ණ"),
        ("pha", "ඵ"),
        ("bha", "භ"),
        ("la", "ල"),
        ("La", "ළ"),
        ("va", "ව"),
        ("wa", "ව"),
        ("sa", "ස"),
        ("sha", "ශ"),
        ("Sa", "ෂ"),
        ("Sha", "ෂ"),
        ("ha", "හ"),
        ("fa", "ෆ"),
        // Capitals without a meaning of their own fall back to the small letter.
        ("Ka", "ක"),
        ("Ma", "ම"),
    ]);
}

#[test]
fn rakaransaya_and_yansaya() {
    check(&[
        ("kr", "ක්\u{200D}ර්"),
        ("kra", "ක්\u{200D}ර"),
        ("kree", "ක්\u{200D}රී"),
        ("kro", "ක්\u{200D}රො"),
        ("kya", "ක්\u{200D}ය"),
        ("kyaa", "ක්\u{200D}යා"),
        ("shrii", "ශ්\u{200D}රී"),
        ("puthraa", "පුත්\u{200D}රා"),
        ("vidhyaava", "විද්\u{200D}යාව"),
        ("dhravya", "ද්\u{200D}රව්\u{200D}ය"),
        ("shaasthra", "ශාස්ත්\u{200D}ර"),
        ("raaShtra", "රාෂ්ට්\u{200D}ර"),
        // Doubled letters are not conjuncts, and a rakaransaya does not carry another.
        ("arra", "අර්ර"),
        ("ayya", "අය්ය"),
        ("krka", "ක්\u{200D}ර්ක"),
    ]);
}

#[test]
fn repaya_is_configurable() {
    for (keys, traditional, modern) in [
        ("karma", "කර්\u{200D}ම", "කර්ම"),
        ("varSha", "වර්\u{200D}ෂ", "වර්ෂ"),
        ("suurya", "සූර්\u{200D}ය", "සූර්ය"),
        // Conjuncts other than the repaya are the same in both styles.
        ("kra", "ක්\u{200D}ර", "ක්\u{200D}ර"),
    ] {
        assert_eq!(typed(keys, Repaya::Traditional), traditional, "{keys}");
        assert_eq!(typed(keys, Repaya::Modern), modern, "{keys}");
    }
}

#[test]
fn touching_letters() {
    check(&[
        ("ksha", "ක්\u{200D}ෂ"),
        ("kSa", "ක්\u{200D}ෂ"),
        ("kSha", "ක්\u{200D}ෂ"),
        ("lakShya", "ලක්\u{200D}ෂ්\u{200D}ය"),
        ("thva", "ත්\u{200D}ව"),
        ("thaththvaya", "තත්ත්\u{200D}වය"),
        ("dhva", "ද්\u{200D}ව"),
        ("dhvi", "ද්\u{200D}වි"),
        // Not a touching pair.
        ("ashva", "අශ්ව"),
    ]);
}

#[test]
fn prenasalised_letters() {
    check(&[
        ("n", "න්"),
        ("nd", "ඬ්"),
        ("ndh", "ඳ්"),
        ("ndg", "ඟ්"),
        ("ng", "ඟ්"),
        ("nga", "ඟ"),
        ("nja", "ඦ"),
        ("nda", "ඬ"),
        ("Nda", "ඬ"),
        ("ndha", "ඳ"),
        ("mba", "ඹ"),
        ("Ba", "ඹ"),
        ("handa", "හඬ"),
        ("handha", "හඳ"),
        ("lindha", "ලිඳ"),
        ("koLamba", "කොළඹ"),
        // An aspirated stop has no prenasalised form.
        ("gambhiira", "ගම්භීර"),
        ("ganDha", "ගන්ධ"),
        // Nor does a stop that is part of a cluster.
        ("chandhra", "චන්ද්\u{200D}ර"),
        ("dhvandhva", "ද්\u{200D}වන්ද්\u{200D}ව"),
        ("novAmbra", "නොවැම්බ්\u{200D}ර"),
        ("ingreesi", "ඉංග්\u{200D}රීසි"),
    ]);
}

#[test]
fn signs() {
    check(&[
        ("laxkaa", "ලංකා"),
        ("sixhala", "සිංහල"),
        ("dhuHkha", "දුඃඛ"),
        ("Q", "\u{0DF4}"),
        ("kx", "කං"),
    ]);
}

/// `q` keeps its neighbours from merging.
#[test]
fn the_break_key() {
    check(&[
        ("kanqdha", "කන්ද"),
        ("sunqdhara", "සුන්දර"),
        ("agqni", "අග්නි"),
        ("kqra", "ක්ර"),
        ("kqa", "ක්අ"),
        ("aqi", "අඉ"),
        ("q", "q"),
    ]);
}

/// The hard and the soft letters, which are what sets Singlish apart from other schemes.
#[test]
fn letters_are_typed_the_way_they_sound() {
    check(&[
        ("t", "ට්"),
        ("th", "ත්"),
        ("d", "ඩ්"),
        ("dh", "ද්"),
        ("kata", "කට"),
        ("katha", "කත"),
        ("nadaya", "නඩය"),
        ("nadhiya", "නදිය"),
        ("aTTa", "අඨ්ඨ"),
        ("atthikkaa", "අට්තික්කා"),
        ("aththikkaa", "අත්තික්කා"),
    ]);
}

#[test]
fn everyday_words() {
    check(&[
        ("ammaa", "අම්මා"),
        ("mama", "මම"),
        ("mata", "මට"),
        ("oyaata", "ඔයාට"),
        ("oyaa", "ඔයා"),
        ("eyaa", "එයා"),
        ("Eka", "ඒක"),
        ("kohomadha", "කොහොමද"),
        ("gedhara", "ගෙදර"),
        ("potha", "පොත"),
        ("kAAma", "කෑම"),
        ("bohoma", "බොහොම"),
        ("isthuthiyi", "ඉස්තුතියි"),
        ("gnaanaya", "ඥානය"),
        ("vaidhya", "වෛද්\u{200D}ය"),
        ("gaurava", "ගෞරව"),
        ("kRthi", "කෘති"),
        ("budhDha", "බුද්ධ"),
        ("pihaatu", "පිහාටු"),
    ]);
}

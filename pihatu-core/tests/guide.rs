//! Writes `assets/guide.html`, the typing guide, out of `assets/guide.template.html` and what
//! the engine actually does. It is checked in, so that programs can embed it and people can
//! read it, and this test fails when it is out of date. The website has a copy of its own,
//! which `pihatu-settings/tests/site.rs` writes.

use std::fmt::Write;
use std::path::Path;

use pihatu_core::{Engine, Key, Kind, Modifiers, Repaya, mappings};

const JOINING: &[(&str, &str, &str, &[&str])] = &[
    (
        "Rakaransaya",
        "රකාරාංශය",
        "An r after a consonant goes underneath it.",
        &["kra", "shrii", "puthraa", "chandhra"],
    ),
    (
        "Yansaya",
        "යංශය",
        "A y after a consonant attaches to it.",
        &["kya", "vidhyaava", "dhravya"],
    ),
    (
        "Repaya",
        "රේඵය",
        "An r before a consonant goes on top. Pihatu's settings can switch this off.",
        &["karma", "varSha", "suurya"],
    ),
    (
        "Touching letters",
        "බැඳි අකුරු",
        "Some pairs are written as one.",
        &["ksha", "thva", "dhva"],
    ),
    (
        "Keeping letters apart",
        "",
        "A q between two letters stops them from merging.",
        &["kandha", "kanqdha", "agni", "agqni"],
    ),
];

const WORDS: &[&str] = &[
    "ammaa",
    "mata",
    "kohomadha",
    "gedhara",
    "potha",
    "shrii",
    "laxkaa",
    "sixhala",
    "gnaanaya",
    "koLamba",
    "ingreesi",
    "pihaatu",
];

fn typed(keys: &str) -> String {
    let mut engine = Engine::new(Repaya::Traditional);
    for c in keys.chars() {
        let _ = engine.process_key(Key::Char(c), Modifiers::default());
    }
    engine.preedit().to_owned()
}

/// Letters of a kind, each once, with all the keys for it.
fn letters(kind: Kind) -> Vec<(char, Vec<String>)> {
    let mut letters: Vec<(char, Vec<String>)> = Vec::new();
    for mapping in mappings().filter(|mapping| mapping.kind == kind) {
        let keys = [mapping.keys.0, mapping.keys.1].concat();
        match letters
            .iter_mut()
            .find(|(letter, _)| *letter == mapping.letter)
        {
            Some((_, all)) => all.push(keys),
            None => letters.push((mapping.letter, vec![keys])),
        }
    }
    letters
}

fn tile(sinhala: &str, keys: &[String]) -> String {
    let keys: String = keys
        .iter()
        .map(|keys| format!("<kbd>{keys}</kbd>"))
        .collect();
    format!("      <li><b lang=\"si\">{sinhala}</b><span>{keys}</span></li>\n")
}

fn tiles(kind: Kind) -> String {
    letters(kind)
        .iter()
        .map(|(letter, keys)| tile(&letter.to_string(), keys))
        .collect()
}

fn guide() -> String {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let read = |name| {
        std::fs::read_to_string(assets.join(name))
            .unwrap()
            .replace("\r\n", "\n")
    };

    let vowels = letters(Kind::Vowel);
    let mut vowel_signs = tile(&typed("k"), &["k".to_owned()]);
    for (_, keys) in &vowels {
        let keys: Vec<_> = keys.iter().map(|keys| format!("k{keys}")).collect();
        let sinhala = typed(&keys[0]);
        assert!(keys.iter().all(|keys| typed(keys) == sinhala), "{keys:?}");
        vowel_signs += &tile(&sinhala, &keys);
    }

    let mut joining = String::new();
    for (name, sinhala, explanation, examples) in JOINING {
        let _ = write!(joining, "      <article>\n        <h3>{name}");
        if !sinhala.is_empty() {
            let _ = write!(joining, " <span lang=\"si\">{sinhala}</span>");
        }
        let _ = write!(joining, "</h3>\n        <p>{explanation}</p>\n        <dl>");
        for keys in *examples {
            let _ = write!(
                joining,
                "<div><dt><kbd>{keys}</kbd></dt><dd lang=\"si\">{}</dd></div>",
                typed(keys)
            );
        }
        joining += "</dl>\n      </article>\n";
    }

    let words: String = WORDS
        .iter()
        .map(|&keys| tile(&typed(keys), &[keys.to_owned()]))
        .collect();

    // The drawing without its comments, which are for whoever edits it.
    let feather = read("pihatu.svg");
    let mut plain = String::new();
    let mut rest = feather.as_str();
    while let Some((before, after)) = rest.split_once("<!--") {
        plain += before.trim_end();
        rest = after.split_once("-->").unwrap().1;
    }
    plain += rest;
    let feather = plain
        .trim_end()
        .replace("<svg ", "<svg role=\"img\" aria-label=\"A feather\" ");

    let mut html = read("guide.template.html");
    for (name, content) in [
        ("feather", &*feather),
        ("vowels", &tiles(Kind::Vowel)),
        ("vowel_signs", &vowel_signs),
        ("consonants", &tiles(Kind::Consonant)),
        ("prenasalised", &tiles(Kind::Prenasalised)),
        ("signs", &tiles(Kind::Sign)),
        ("joining", &joining),
        ("words", &words),
    ] {
        let place = format!("{{{{{name}}}}}");
        assert_eq!(html.matches(&place).count(), 1, "{place}");
        html = html.replace(&place, content.trim_end_matches('\n'));
    }
    assert!(!html.contains("{{"), "something has not been filled in");
    html
}

#[test]
fn the_guide_is_up_to_date() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/guide.html");
    let guide = guide();
    if std::env::var_os("PIHATU_BLESS").is_some() {
        std::fs::write(&path, &guide).unwrap();
    }
    let checked_in = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        checked_in.replace("\r\n", "\n") == guide,
        "assets/guide.html is out of date; run: PIHATU_BLESS=1 cargo test -p pihatu-core --test guide"
    );
}

/// Nothing in it may run, or fetch anything from anywhere.
#[test]
fn the_guide_is_self_contained() {
    let guide = guide().to_ascii_lowercase();
    assert!(guide.contains("default-src 'none'"));
    let addresses = guide.matches("://").count();
    let namespaces = guide
        .matches("xmlns=\"http://www.w3.org/2000/svg\"")
        .count();
    assert_eq!(addresses, namespaces, "it refers to something elsewhere");
    for forbidden in [
        "<script",
        "<link",
        "<img",
        "<iframe",
        "@import",
        "javascript:",
    ] {
        assert!(!guide.contains(forbidden), "{forbidden}");
    }
    let mut words = guide.split_ascii_whitespace();
    let handler = words.find(|word| word.starts_with("on") && word.contains('='));
    assert_eq!(handler, None, "an event handler is a script too");
}

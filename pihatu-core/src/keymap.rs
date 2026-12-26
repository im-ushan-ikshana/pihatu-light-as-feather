//! The keyboard scheme: which keystrokes stand for which Sinhala letter.
//!
//! To change the scheme, edit [`RULES`]. It is compiled into a trie at build time, so a
//! duplicate or non-alphabetic sequence is a compile error. How letters *combine*
//! (vowel signs, conjuncts, prenasalised consonants) is `compose`'s job, not this one's.
//!
//! It is the scheme known as Singlish: letters are typed the way they sound, so `t` is `ට` and
//! `th` is `ත`. Others that go by that name agree on this (`si-singlish`, `si-samanala` and
//! `si-sumihiri` of the m17n database, used on Linux). Academic transliteration, where `t` is
//! `ත` and `T` is `ට`, is something else.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Consonant(char),
    /// `sign` is the dependent form (pilla); `None` for `a`, which is inherent.
    Vowel {
        letter: char,
        sign: Option<char>,
    },
    /// Anusvaraya or visargaya: closes the syllable it follows.
    Mark(char),
    /// Stands alone and never combines.
    Symbol(char),
    /// Ends the current letter without producing one, so its neighbours do not merge.
    Break,
}

const fn c(letter: char) -> Token {
    Token::Consonant(letter)
}

const fn v(letter: char, sign: char) -> Token {
    Token::Vowel {
        letter,
        sign: Some(sign),
    }
}

/// Longest match wins, so `aa` is tried before `a`. Case is significant.
pub(crate) const RULES: &[(&str, Token)] = &[
    // Vowels
    (
        "a",
        Token::Vowel {
            letter: 'අ',
            sign: None,
        },
    ),
    ("aa", v('ආ', '\u{0DCF}')),
    ("A", v('ඇ', '\u{0DD0}')),
    ("ae", v('ඇ', '\u{0DD0}')),
    ("AA", v('ඈ', '\u{0DD1}')),
    ("Aa", v('ඈ', '\u{0DD1}')),
    ("aee", v('ඈ', '\u{0DD1}')),
    ("i", v('ඉ', '\u{0DD2}')),
    ("ii", v('ඊ', '\u{0DD3}')),
    ("I", v('ඊ', '\u{0DD3}')),
    ("ee", v('ඊ', '\u{0DD3}')),
    ("u", v('උ', '\u{0DD4}')),
    ("uu", v('ඌ', '\u{0DD6}')),
    ("U", v('ඌ', '\u{0DD6}')),
    ("oo", v('ඌ', '\u{0DD6}')),
    ("R", v('ඍ', '\u{0DD8}')),
    ("Ru", v('ඍ', '\u{0DD8}')),
    ("RR", v('ඎ', '\u{0DF2}')),
    ("Ruu", v('ඎ', '\u{0DF2}')),
    ("e", v('එ', '\u{0DD9}')),
    ("E", v('ඒ', '\u{0DDA}')),
    ("ea", v('ඒ', '\u{0DDA}')),
    ("ai", v('ඓ', '\u{0DDB}')),
    ("o", v('ඔ', '\u{0DDC}')),
    ("O", v('ඕ', '\u{0DDD}')),
    ("oe", v('ඕ', '\u{0DDD}')),
    ("au", v('ඖ', '\u{0DDE}')),
    // Velar
    ("k", c('ක')),
    ("kh", c('ඛ')),
    ("g", c('ග')),
    ("gh", c('ඝ')),
    ("X", c('ඞ')),
    // Palatal
    ("c", c('ච')),
    ("ch", c('ච')),
    ("C", c('ච')),
    ("Ch", c('ඡ')),
    ("chh", c('ඡ')),
    ("j", c('ජ')),
    ("jh", c('ඣ')),
    ("kn", c('ඤ')),
    ("gn", c('ඥ')),
    // The hard ones, as in English "top" and "dog"
    ("t", c('ට')),
    ("T", c('ඨ')),
    ("d", c('ඩ')),
    ("D", c('ඪ')),
    ("N", c('ණ')),
    // The soft ones, with an h
    ("th", c('ත')),
    ("Th", c('ථ')),
    ("TH", c('ථ')),
    ("dh", c('ද')),
    ("Dh", c('ධ')),
    ("DH", c('ධ')),
    ("n", c('න')),
    // Labial
    ("p", c('ප')),
    ("ph", c('ඵ')),
    ("b", c('බ')),
    ("bh", c('භ')),
    ("m", c('ම')),
    ("f", c('ෆ')),
    // Semivowels, sibilants, the rest
    ("y", c('ය')),
    ("r", c('ර')),
    ("l", c('ල')),
    ("L", c('ළ')),
    ("v", c('ව')),
    ("w", c('ව')),
    ("sh", c('ශ')),
    ("S", c('ෂ')),
    ("Sh", c('ෂ')),
    ("SH", c('ෂ')),
    ("s", c('ස')),
    ("h", c('හ')),
    // Prenasalised letters with a sequence of their own. The regular spellings (`ng`,
    // `nj`, `nd`, `ndh`, `mb`) depend on what follows them, so `compose` handles those.
    ("ndg", c('ඟ')),
    ("B", c('ඹ')),
    // Signs
    ("x", Token::Mark('\u{0D82}')),
    ("H", Token::Mark('\u{0D83}')),
    ("Q", Token::Symbol('\u{0DF4}')),
    ("q", Token::Break),
];

const LETTERS: usize = 52;

#[derive(Clone, Copy)]
struct Node {
    /// Child node per letter; 0 (the root, which is nobody's child) means none.
    next: [u8; LETTERS],
    /// Index into `RULES` plus one; 0 means no rule ends here.
    rule: u8,
}

/// One node per keystroke in the table plus the root: shared prefixes only save some.
const NODES: usize = {
    let mut total = 1;
    let mut i = 0;
    while i < RULES.len() {
        total += RULES[i].0.len();
        i += 1;
    }
    assert!(total <= u8::MAX as usize && RULES.len() < u8::MAX as usize);
    total
};

static TRIE: [Node; NODES] = build_trie();

const fn slot(key: u8) -> Option<usize> {
    match key {
        b'a'..=b'z' => Some((key - b'a') as usize),
        b'A'..=b'Z' => Some((key - b'A') as usize + 26),
        _ => None,
    }
}

const fn build_trie() -> [Node; NODES] {
    let mut nodes = [Node {
        next: [0; LETTERS],
        rule: 0,
    }; NODES];
    let mut used = 1;
    let mut i = 0;
    while i < RULES.len() {
        let keys = RULES[i].0.as_bytes();
        let mut node = 0;
        let mut k = 0;
        while k < keys.len() {
            let Some(slot) = slot(keys[k]) else {
                panic!("a key sequence may only contain ASCII letters");
            };
            if nodes[node].next[slot] == 0 {
                nodes[node].next[slot] = used as u8;
                used += 1;
            }
            node = nodes[node].next[slot] as usize;
            k += 1;
        }
        assert!(node != 0, "empty key sequence");
        assert!(nodes[node].rule == 0, "duplicate key sequence");
        nodes[node].rule = i as u8 + 1;
        i += 1;
    }
    nodes
}

/// Reads the first token of `keys` and how many keystrokes it takes up. `None` only
/// when `keys` is empty: an unassigned letter stands for itself.
pub(crate) fn next_token(keys: &[u8]) -> Option<(Token, usize)> {
    let mut found = (Token::Symbol(char::from(*keys.first()?)), 1);
    let mut node = &TRIE[0];
    for (i, &key) in keys.iter().enumerate() {
        let child = slot(key).map_or(0, |s| node.next[s]);
        if child == 0 {
            break;
        }
        node = &TRIE[usize::from(child)];
        if let Some(rule) = node.rule.checked_sub(1) {
            found = (RULES[usize::from(rule)].1, i + 1);
        }
    }
    Some(found)
}

/// Lower-cases capitals the scheme gives no meaning to, so a stray Shift on `K` or `M`
/// still produces the letter the user was after.
pub(crate) fn fold_case(key: u8) -> u8 {
    match slot(key) {
        Some(s) if TRIE[0].next[s] == 0 => key.to_ascii_lowercase(),
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_is_reachable() {
        for &(keys, token) in RULES {
            assert_eq!(
                next_token(keys.as_bytes()),
                Some((token, keys.len())),
                "{keys}"
            );
        }
    }

    #[test]
    fn the_longest_sequence_wins() {
        assert_eq!(next_token(b"aak"), Some((v('ආ', '\u{0DCF}'), 2)));
        // `nd` is only a prefix of `ndg`, so the match has to back up to `n`.
        assert_eq!(next_token(b"nda"), Some((c('න'), 1)));
    }

    #[test]
    fn unassigned_letters_stand_for_themselves() {
        assert_eq!(next_token(b"z"), Some((Token::Symbol('z'), 1)));
        assert_eq!(next_token(b""), None);
    }

    #[test]
    fn only_meaningless_capitals_are_folded() {
        assert_eq!(fold_case(b'K'), b'k');
        assert_eq!(fold_case(b'M'), b'm');
        for key in *b"ABCDEHILNOQRSTUX" {
            assert_eq!(fold_case(key), key);
        }
    }
}

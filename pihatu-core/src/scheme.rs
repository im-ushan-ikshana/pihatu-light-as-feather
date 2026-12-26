//! The keyboard scheme as something to look at: for key maps, guides and explanations.

use crate::compose::PRENASALISED;
use crate::keymap::{RULES, Token, next_token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Vowel,
    Consonant,
    /// A nasal and a stop in one letter, such as `ඳ`.
    Prenasalised,
    Sign,
}

/// One way to type a letter. A letter may have several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapping {
    /// To be typed one after the other. The second part is empty for most letters.
    pub keys: (&'static str, &'static str),
    pub letter: char,
    pub kind: Kind,
}

/// All of the scheme, with related letters together.
pub fn mappings() -> impl Iterator<Item = Mapping> {
    let single = RULES.iter().filter_map(|&(keys, token)| {
        let (letter, kind) = match token {
            Token::Vowel { letter, .. } => (letter, Kind::Vowel),
            Token::Consonant(letter) if is_prenasalised(letter) => (letter, Kind::Prenasalised),
            Token::Consonant(letter) => (letter, Kind::Consonant),
            Token::Mark(letter) | Token::Symbol(letter) => (letter, Kind::Sign),
            Token::Break => return None,
        };
        Some(Mapping {
            keys: (keys, ""),
            letter,
            kind,
        })
    });
    let merged = PRENASALISED.iter().filter_map(|&(nasal, stop, letter)| {
        Some(Mapping {
            keys: (keys_for(nasal)?, keys_for(stop)?),
            letter,
            kind: Kind::Prenasalised,
        })
    });
    merged.chain(single)
}

/// Takes `keys` apart into the sequences that stand for a letter each. Keys that only keep
/// others from merging come with `None`.
pub fn explain(mut keys: &str) -> impl Iterator<Item = (&str, Option<char>)> {
    core::iter::from_fn(move || {
        let (token, len) = next_token(keys.as_bytes())?;
        let (sequence, rest) = keys.split_at_checked(len)?;
        keys = rest;
        let letter = match token {
            Token::Vowel { letter, .. }
            | Token::Consonant(letter)
            | Token::Mark(letter)
            | Token::Symbol(letter) => Some(letter),
            Token::Break => None,
        };
        Some((sequence, letter))
    })
}

fn is_prenasalised(letter: char) -> bool {
    PRENASALISED.iter().any(|&(.., merged)| merged == letter)
}

/// The first sequence listed for a consonant, which is the shortest.
fn keys_for(consonant: char) -> Option<&'static str> {
    RULES
        .iter()
        .find(|&&(_, token)| token == Token::Consonant(consonant))
        .map(|&(keys, _)| keys)
}

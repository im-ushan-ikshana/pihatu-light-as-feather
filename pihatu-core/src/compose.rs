//! Turns a run of keystrokes into well-formed Sinhala Unicode.
//!
//! Text is produced in logical (storage) order: a consonant, then its vowel sign, even
//! for the kombuva family that renders to the left. Two-part signs such as `ො` come out
//! of the keymap as single code points and are never assembled from pieces.

use crate::keymap::{Token, next_token};

/// Hal kirima: marks a consonant as having no vowel.
const AL_LAKUNA: char = '\u{0DCA}';
const ZWJ: char = '\u{200D}';
const ANUSVARAYA: char = '\u{0D82}';

/// How `r` before another consonant is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repaya {
    /// `karma` → `කර්‍ම`, with ZWJ so that fonts draw the mark above the consonant.
    #[default]
    Traditional,
    /// `karma` → `කර්ම`, with a plain al-lakuna.
    Modern,
}

/// Consonant pairs joined into one touching letter, besides those `r` and `y` form.
const LIGATURES: &[(char, char)] = &[('ක', 'ෂ'), ('ත', 'ව'), ('ද', 'ව')];

/// Nasal and stop pairs that merge into one prenasalised letter.
pub(crate) const PRENASALISED: &[(char, char, char)] = &[
    ('න', 'ග', 'ඟ'),
    ('න', 'ජ', 'ඦ'),
    ('න', 'ඩ', 'ඬ'),
    ('ණ', 'ඩ', 'ඬ'),
    ('න', 'ද', 'ඳ'),
    ('ම', 'බ', 'ඹ'),
];

/// The consonant just written, while it is still waiting for a vowel.
#[derive(Clone, Copy)]
struct Dead {
    letter: char,
    /// Written as rakaransaya or yansaya, i.e. already hanging off the one before it.
    subjoined: bool,
}

/// Composes `keys`, handing each character of the result to `emit`.
pub(crate) fn compose(keys: &[u8], repaya: Repaya, mut emit: impl FnMut(char)) {
    let mut rest = keys;
    let mut dead: Option<Dead> = None;

    while let Some((mut token, len)) = next_token(rest) {
        let at_start = rest.len() == keys.len();
        rest = &rest[len..];

        if let Token::Consonant(nasal) = token {
            (token, rest) = prenasalise(nasal, rest);
        }

        match token {
            Token::Consonant(mut letter) => {
                let mut subjoined = false;
                if let Some(before) = dead {
                    if (before.letter, letter) == ('ක', 'ශ') {
                        letter = 'ෂ'; // `ksh` is always ක්‍ෂ
                    }
                    emit(AL_LAKUNA);
                    if joins(before, letter, repaya) {
                        emit(ZWJ);
                        subjoined = matches!(letter, 'ර' | 'ය') && before.letter != 'ර';
                    }
                }
                emit(letter);
                dead = Some(Dead { letter, subjoined });
            }
            Token::Vowel { letter, sign } => match (dead.take(), sign) {
                (Some(_), Some(sign)) => emit(sign),
                (Some(_), None) => {}
                (None, _) => emit(letter),
            },
            // A mark needs a syllable to sit on, so it brings out the inherent vowel.
            Token::Mark(mark) => {
                dead = None;
                emit(mark);
            }
            Token::Symbol(symbol) => {
                if dead.take().is_some() {
                    emit(AL_LAKUNA);
                }
                emit(symbol);
            }
            // With nothing before it to break off, the key stands for itself; an empty
            // pre-edit for a key that was swallowed would look like a lost keystroke.
            Token::Break if at_start => emit('q'),
            Token::Break => {
                if dead.take().is_some() {
                    emit(AL_LAKUNA);
                }
            }
        }
    }

    if dead.is_some() {
        emit(AL_LAKUNA);
    }
}

/// Merges `nasal` with a stop that follows it (`ndh` → `ඳ`), returning the resulting token
/// and the keystrokes left after it.
///
/// Prenasalised letters only occur before a vowel. When another consonant follows, the
/// cluster is an ordinary one: `chandhra` is `චන්ද්‍ර`. For `ng` the nasal is then written
/// as anusvaraya: `ingreesi` is `ඉංග්‍රීසි`.
fn prenasalise(nasal: char, rest: &[u8]) -> (Token, &[u8]) {
    let unmerged = (Token::Consonant(nasal), rest);
    let Some((Token::Consonant(stop), len)) = next_token(rest) else {
        return unmerged;
    };
    let Some(&(.., merged)) = PRENASALISED
        .iter()
        .find(|&&(n, s, _)| (n, s) == (nasal, stop))
    else {
        return unmerged;
    };
    let after = &rest[len..];
    if !matches!(next_token(after), Some((Token::Consonant(_), _))) {
        (Token::Consonant(merged), after)
    } else if stop == 'ග' {
        (Token::Mark(ANUSVARAYA), rest)
    } else {
        unmerged
    }
}

/// Whether `letter` joins the vowelless consonant before it through a ZWJ.
fn joins(before: Dead, letter: char, repaya: Repaya) -> bool {
    if before.subjoined {
        return false;
    }
    match (before.letter, letter) {
        ('ර', 'ර') | ('ය', 'ය') => false,
        ('ර', _) => repaya == Repaya::Traditional,
        (_, 'ර' | 'ය') => true,
        pair => LIGATURES.contains(&pair),
    }
}

/// Where the last syllable of `keys` starts: the last consonant that follows a vowel or
/// mark. Everything before it is final, whatever is typed next. 0 if there is no such
/// place.
pub(crate) fn last_syllable(keys: &[u8]) -> usize {
    let (mut pos, mut start, mut closed) = (0, 0, false);
    while let Some((token, len)) = next_token(&keys[pos..]) {
        if closed && matches!(token, Token::Consonant(_)) {
            start = pos;
        }
        closed = matches!(token, Token::Vowel { .. } | Token::Mark(_));
        pos += len;
    }
    start
}

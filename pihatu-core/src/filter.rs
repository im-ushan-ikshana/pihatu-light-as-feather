//! Decides which characters may enter a text from outside, as when pasting. The engine itself
//! does not need this: it accepts nothing but ASCII letters.
//!
//! Rejected is what readers cannot see but programs act on: control characters, characters that
//! reverse the direction of text ("Trojan Source"), zero-width characters and tags that can hide
//! a message, line separators that end a string in some languages, and piles of accents. Sinhala,
//! other scripts and emoji pass. Homoglyphs, such as a Cyrillic letter that looks like a Latin
//! one, also pass, because they are ordinary letters.

/// More accents than any language puts on one letter.
const MAX_ACCENTS: u8 = 4;

/// Checks a text character by character. Use a new one for each text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    before: Before,
    accents: u8,
}

/// What the previous character was, and so what may refer to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Before {
    /// Nothing, a space, or a joiner.
    #[default]
    Nothing,
    /// A letter, sign or emoji, with accents or not.
    Visible,
    /// The same with a selector, as in many emoji.
    Selected,
}

impl Filter {
    pub const fn new() -> Self {
        Self {
            before: Before::Nothing,
            accents: 0,
        }
    }

    /// Whether `c` may follow the characters allowed so far.
    pub fn allows(&mut self, c: char) -> bool {
        let (allowed, next) = match c {
            _ if is_hidden(c) => (false, self.before),
            // Zero-width non-joiner and joiner. Sinhala conjuncts and many emoji need them, but
            // only one at a time and only between two others.
            '\u{200C}' | '\u{200D}' => (self.before != Before::Nothing, Before::Nothing),
            // The choice between the text and the emoji style of the character before.
            '\u{FE00}'..='\u{FE0F}' if self.before != Before::Visible => (false, self.before),
            '\u{FE00}'..='\u{FE0F}' => (true, Before::Selected),
            _ if is_accent(c) => {
                let allowed = self.before != Before::Nothing && self.accents < MAX_ACCENTS;
                self.accents += u8::from(allowed);
                (allowed, self.before)
            }
            _ => {
                self.accents = 0;
                let visible = !c.is_whitespace();
                (
                    true,
                    if visible {
                        Before::Visible
                    } else {
                        Before::Nothing
                    },
                )
            }
        };
        self.before = next;
        allowed
    }

    /// For frontends that keep the state as a number. Anything is a valid state.
    pub const fn from_bits(bits: u32) -> Self {
        Self {
            before: match bits & 3 {
                1 => Before::Visible,
                2 => Before::Selected,
                _ => Before::Nothing,
            },
            accents: (bits >> 2) as u8 & 7,
        }
    }

    pub const fn to_bits(self) -> u32 {
        self.before as u32 | (self.accents as u32) << 2
    }
}

/// Combining marks that are not part of one particular script.
fn is_accent(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{0483}'..='\u{0489}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

fn is_hidden(c: char) -> bool {
    match c {
        '\n' | '\t' => false,
        // Soft hyphen, combining grapheme joiner, Arabic letter mark, blank letters
        '\u{00AD}' | '\u{034F}' | '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{3164}' | '\u{FFA0}'
        | '\u{17B4}' | '\u{17B5}' | '\u{2800}'
        // Mongolian selectors
        | '\u{180B}'..='\u{180F}'
        // Zero-width space, direction marks, line and paragraph separators, direction overrides
        | '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}'
        // Word joiner, invisible operators, direction isolates, deprecated format characters
        | '\u{2060}'..='\u{206F}'
        // Private use, noncharacters, byte order mark, annotations and the object placeholder
        | '\u{E000}'..='\u{F8FF}' | '\u{FDD0}'..='\u{FDEF}' | '\u{FEFF}' | '\u{FFF0}'..='\u{FFFC}'
        // Format characters of shorthand, hieroglyphs and musical notation
        | '\u{13430}'..='\u{1345F}' | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}'
        // Tags and further selectors, which can carry a whole hidden message; private use
        | '\u{E0000}'..='\u{10FFFF}' => true,
        c => c.is_control() || c as u32 & 0xFFFE == 0xFFFE,
    }
}

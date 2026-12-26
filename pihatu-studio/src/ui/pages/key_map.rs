use gpui::{prelude::*, *};
use pihatu_core::{Kind, mappings};

use super::{caret, or_blank};
use crate::assets::Icon;
use crate::practice::compose;
use crate::ui::Studio;
use crate::ui::dropdown::{Choice, Dropdown, List};
use crate::ui::layout::{GAP, Layout};
use crate::ui::parts::{ICON, SINHALA, card, heading, icon, keys, quiet, title};
use crate::ui::theme::Theme;

const KINDS: [(Kind, &str); 4] = [
    (Kind::Vowel, "Vowels"),
    (Kind::Consonant, "Consonants"),
    (Kind::Prenasalised, "Prenasalised"),
    (Kind::Sign, "Signs"),
];

/// What there is to know beyond single letters.
const RULES_OF_THUMB: [(&str, &[&str]); 7] = [
    ("An h makes t and d soft", &["ta", "tha", "da", "dha"]),
    ("Shift picks the other letter", &["na", "Na", "la", "La"]),
    ("r goes under the letter before it", &["kra", "shrii"]),
    ("y attaches to the letter before it", &["kya", "vidhyaa"]),
    ("Some letters touch", &["ksha", "thva", "dhva"]),
    ("r before a letter is a repaya", &["karma", "varSha"]),
    ("q keeps letters apart", &["kandha", "kanqdha"]),
];

impl Studio {
    pub fn key_map_page(
        &mut self,
        layout: Layout,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let sections: Vec<_> = KINDS
            .into_iter()
            .filter(|(kind, _)| self.kind.is_none_or(|only| only == *kind))
            .map(|(kind, name)| (name, letters(kind, &self.filter)))
            .filter(|(_, letters)| !letters.is_empty())
            .collect();
        let nothing = sections.is_empty();
        let everything = self.filter.is_empty() && self.kind.is_none();

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(title(
                "Key map",
                "Every letter and the keys that make it, typed the way they sound.",
                theme,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(GAP))
                    .child(self.filter_box(theme, window, cx))
                    .child(self.kinds(theme, cx)),
            )
            .children(sections.into_iter().map(|(name, letters)| {
                section(name).child(
                    div()
                        .grid()
                        .grid_cols(layout.columns(112.))
                        .gap(px(GAP))
                        .children(letters.into_iter().map(|letter| tile(letter, theme))),
                )
            }))
            .when(nothing, |this| {
                this.child(
                    card(theme)
                        .items_center()
                        .p_8()
                        .child(quiet(theme).child("No letter is typed that way.")),
                )
            })
            .when(everything, |this| {
                this.child(self.rules_of_thumb(layout, theme))
            })
    }

    fn kinds(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let all = Choice {
            value: None,
            label: "All letters",
            sample: None,
        };
        let kinds = KINDS.map(|(kind, label)| Choice {
            value: Some(kind),
            label,
            sample: None,
        });
        self.dropdown(
            Dropdown {
                list: List::Letters,
                label: "Letters to show",
                width: px(190.),
                chosen: Some(self.kind),
                choices: std::iter::once(all).chain(kinds).collect(),
                choose: |this, kind, _| this.kind = kind,
            },
            theme,
            cx,
        )
    }

    fn filter_box(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let focused = self.filter_focus.is_focused(window);
        let content = or_blank(self.filter.clone());
        let caret = caret(&content, self.filter.len(), focused, theme.accent);
        div()
            .id("filter")
            .track_focus(&self.filter_focus)
            .role(Role::SearchInput)
            .aria_label("Find keys")
            .aria_value(self.filter.clone())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.filter_key(&event.keystroke);
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.filter_focus.focus(window, cx)),
            )
            .flex()
            .flex_1()
            .min_w(px(220.))
            .items_center()
            .gap_2()
            .h(px(38.))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(if focused {
                theme.muted_foreground
            } else {
                theme.border
            })
            .text_sm()
            .cursor_text()
            .child(icon(Icon::Search, ICON, theme.muted_foreground))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .when(self.filter.is_empty(), |this| {
                        this.child(
                            quiet(theme)
                                .absolute()
                                .child("Find keys, such as th or ndh"),
                        )
                    })
                    .child(content)
                    .child(caret),
            )
    }

    fn filter_key(&mut self, keystroke: &Keystroke) {
        /// No sequence is longer than this.
        const LIMIT: usize = 8;
        // By the key and not by what it types, which is Sinhala if one has switched to Pihatu.
        match keystroke.key.as_bytes() {
            b"backspace" => {
                self.filter.pop();
            }
            [letter] if letter.is_ascii_alphabetic() && self.filter.len() < LIMIT => {
                self.filter.push(char::from(*letter));
            }
            _ => {}
        }
    }

    fn rules_of_thumb(&self, layout: Layout, theme: &Theme) -> impl IntoElement + use<> {
        let repaya = self.repaya();
        let rule =
            |(rule, examples): (&'static str, &'static [&'static str])| {
                card(theme)
                    .gap_3()
                    .p_4()
                    .child(div().text_sm().child(rule))
                    .child(div().flex().flex_wrap().gap_x_4().gap_y_2().children(
                        examples.iter().map(|&example| {
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(keys(example, theme))
                                .child(
                                    div()
                                        .font_family(SINHALA)
                                        .text_lg()
                                        .child(compose(example, repaya)),
                                )
                        }),
                    ))
            };
        section("Putting letters together").child(
            div()
                .grid()
                .grid_cols(layout.columns(300.).min(3))
                .gap(px(GAP))
                .children(RULES_OF_THUMB.map(rule)),
        )
    }
}

fn section(name: &'static str) -> Div {
    div().flex().flex_col().gap_3().child(heading(name))
}

struct Letter {
    letter: char,
    keys: Vec<String>,
}

/// The letters of a kind that match the filter, each with all the ways to type it.
fn letters(kind: Kind, filter: &str) -> Vec<Letter> {
    let mut letters: Vec<Letter> = Vec::new();
    for mapping in mappings().filter(|mapping| mapping.kind == kind) {
        let keys = format!("{}{}", mapping.keys.0, mapping.keys.1);
        match letters.iter_mut().find(|l| l.letter == mapping.letter) {
            Some(letter) => letter.keys.push(keys),
            None => letters.push(Letter {
                letter: mapping.letter,
                keys: vec![keys],
            }),
        }
    }
    let filter = filter.to_ascii_lowercase();
    letters.retain(|letter| {
        letter
            .keys
            .iter()
            .any(|keys| keys.to_ascii_lowercase().starts_with(&filter))
    });
    letters
}

fn tile(letter: Letter, theme: &Theme) -> impl IntoElement {
    let edge = theme.muted_foreground;
    card(theme)
        .items_center()
        .gap_2()
        .px_1()
        .py_3()
        .hover(move |style| style.border_color(edge))
        .child(
            div()
                .font_family(SINHALA)
                .text_2xl()
                .child(letter.letter.to_string()),
        )
        .child(
            div().flex().flex_wrap().justify_center().gap_1().children(
                letter
                    .keys
                    .into_iter()
                    .map(|sequence| keys(sequence, theme)),
            ),
        )
}

#[cfg(test)]
mod tests {
    // Not everything, because GPUI has a `test` attribute of its own.
    use super::{Kind, RULES_OF_THUMB, compose, letters};
    use pihatu_core::Repaya;

    #[test]
    fn letters_are_listed_once_with_all_their_keys() {
        let consonants = letters(Kind::Consonant, "");
        let ta = consonants.iter().find(|l| l.letter == 'ත').unwrap();
        assert_eq!(ta.keys, ["th"]);
        let prenasalised = letters(Kind::Prenasalised, "");
        let nga = prenasalised.iter().find(|l| l.letter == 'ඟ').unwrap();
        assert_eq!(nga.keys, ["ng", "ndg"]);
    }

    #[test]
    fn the_filter_ignores_case_and_matches_from_the_start() {
        let found = letters(Kind::Consonant, "TH");
        let found: String = found.iter().map(|l| l.letter).collect();
        assert_eq!(found, "තථ");
        assert!(letters(Kind::Vowel, "zz").is_empty());
    }

    #[test]
    fn every_example_is_all_sinhala() {
        for example in RULES_OF_THUMB.iter().flat_map(|(_, examples)| *examples) {
            let text = compose(example, Repaya::default());
            assert!(!text.chars().any(|c| c.is_ascii_alphabetic()), "{example}");
        }
    }
}

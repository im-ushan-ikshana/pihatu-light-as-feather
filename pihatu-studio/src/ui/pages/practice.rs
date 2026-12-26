use gpui::{prelude::*, *};
use pihatu_core::{Key, Modifiers as Held};
use pihatu_settings::keys::Printed;

use super::{caret, or_blank};
use crate::assets::Icon;
use crate::practice::compose;
use crate::ui::layout::Layout;
use crate::ui::parts::{SINHALA, button, card, focus_ring, heading, keys, quiet, separator, title};
use crate::ui::theme::Theme;
use crate::ui::{Studio, motion};

const EXAMPLES: [&str; 6] = [
    "shrii laxkaa",
    "mata puluvan",
    "chandhra",
    "gnaanaya",
    "koLamba",
    "ingreesi",
];

impl Studio {
    pub fn practice_page(
        &mut self,
        layout: Layout,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let writing = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap_4()
            .child(self.practice_box(theme, window, cx))
            .child(self.word(theme));
        let examples = self.examples(layout, theme, cx);
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(title(
                "Practice",
                "Type in Latin letters and watch the Sinhala appear. Nothing is saved.",
                theme,
            ))
            .child(
                div()
                    .flex()
                    .gap_6()
                    .map(|this| {
                        if layout.wide {
                            this.items_start()
                        } else {
                            this.flex_col()
                        }
                    })
                    .child(writing)
                    .child(examples),
            )
    }

    fn practice_box(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let focused = self.practice_focus.is_focused(window);
        let empty = self.practice.is_empty();
        let (text, word) = self.practice.text();
        let all = format!("{text}{word}");
        let content = or_blank(all.clone()).with_highlights([(
            text.len()..all.len(),
            HighlightStyle {
                underline: Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(theme.accent),
                    wavy: false,
                }),
                ..Default::default()
            },
        )]);
        let caret = caret(&content, all.len(), focused, theme.accent);

        card(theme)
            .when(focused, |this| this.border_color(theme.muted_foreground))
            .child(
                div()
                    .id("practice")
                    .track_focus(&self.practice_focus)
                    .role(Role::MultilineTextInput)
                    .aria_label("Practice")
                    .aria_value(all)
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                        this.practice_key(&event.keystroke);
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| this.practice_focus.focus(window, cx)),
                    )
                    .relative()
                    .min_h(px(200.))
                    .p_5()
                    .cursor_text()
                    .font_family(SINHALA)
                    .text_3xl()
                    .when(empty, |this| {
                        this.child(
                            div()
                                .absolute()
                                .text_color(theme.muted_foreground)
                                .opacity(0.6)
                                .child(EXAMPLES[0]),
                        )
                    })
                    .child(content)
                    .child(caret),
            )
            .child(separator(theme))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .p_2()
                    .child(
                        quiet(theme)
                            .px_2()
                            .text_xs()
                            .child(if self.practice.is_full() {
                                "That's all that fits. Clear it to go on."
                            } else {
                                "Erased when you clear or close it"
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.copy_button("text", theme).on_click(cx.listener(
                                |this, _, _, cx| {
                                    let (text, word) = this.practice.text();
                                    let all = format!("{text}{word}");
                                    if !all.is_empty() {
                                        this.copy("text", all, cx);
                                    }
                                },
                            )))
                            .child(button("clear", "Clear", Some(Icon::Trash), theme).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.practice.clear();
                                    this.practice_focus.focus(window, cx);
                                    this.copied = None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
    }

    pub fn copy_button(&self, what: &'static str, theme: &Theme) -> Stateful<Div> {
        let (label, picture) = if self.copied == Some(what) {
            ("Copied", Icon::Check)
        } else {
            ("Copy", Icon::Copy)
        };
        button("copy", label, Some(picture), theme)
    }

    /// Reads keys the way the keyboard does: Shift counts, Caps Lock does not.
    fn practice_key(&mut self, keystroke: &Keystroke) {
        self.copied = None;
        let held = Held {
            shortcut: keystroke.modifiers.control
                || keystroke.modifiers.alt
                || keystroke.modifiers.platform,
            caps_lock: false,
        };
        match keystroke.key.as_str() {
            "backspace" => self.practice.press(Key::Backspace, held, None),
            "enter" => self.practice.press(Key::Other, held, Some("\n")),
            key => match key.as_bytes() {
                [letter] if letter.is_ascii_alphabetic() => {
                    let letter = if keystroke.modifiers.shift {
                        letter.to_ascii_uppercase()
                    } else {
                        letter.to_ascii_lowercase()
                    };
                    self.practice.press(Key::Char(letter.into()), held, None);
                }
                _ => {
                    let typed = printed(keystroke);
                    let mut buffer = [0; 4];
                    let typed = typed.map(|c| &*c.encode_utf8(&mut buffer));
                    self.practice.press(Key::Other, held, typed);
                }
            },
        }
    }

    /// How the word being typed is put together.
    fn word(&self, theme: &Theme) -> impl IntoElement + use<> {
        let (_, word) = self.practice.text();
        let line = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .min_h(px(60.))
            .px_4()
            .py_3()
            .rounded_lg()
            .bg(theme.muted);
        if word.is_empty() {
            return line.child(
                quiet(theme).child("As you type a word, this shows which keys made which letter."),
            );
        }
        line.children(
            self.practice
                .word()
                .enumerate()
                .map(|(i, (sequence, letter))| {
                    motion::appear(
                        ("letter", i),
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .pr_1()
                            .child(keys(sequence.to_owned(), theme))
                            .child(match letter {
                                Some(letter) => div()
                                    .font_family(SINHALA)
                                    .text_lg()
                                    .child(letter.to_string()),
                                None => quiet(theme).text_xs().child("keeps apart"),
                            }),
                    )
                }),
        )
        .child(quiet(theme).child("="))
        .child(
            div()
                .font_family(SINHALA)
                .text_xl()
                .text_color(theme.accent)
                .child(word.to_owned()),
        )
    }

    fn examples(
        &self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let repaya = self.repaya();
        let hover = theme.muted;
        let example = |keys: &'static str| {
            focus_ring(div().id(keys), theme)
                .role(Role::Button)
                .aria_label(keys)
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .h(px(48.))
                .px_3()
                .rounded_md()
                .border_1()
                .border_color(transparent_black())
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.practice.clear();
                    this.practice.type_all(keys);
                    this.practice_focus.focus(window, cx);
                    this.copied = None;
                    cx.notify();
                }))
                .child(quiet(theme).font_family("Consolas").flex_none().child(keys))
                .child(
                    div()
                        .font_family(SINHALA)
                        .text_lg()
                        .truncate()
                        .child(compose(keys, repaya)),
                )
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_2()
            .when(layout.wide, |this| this.w(px(300.)))
            .child(heading("Try one of these"))
            .child(
                card(theme).p_1().child(
                    div()
                        .grid()
                        .grid_cols(if layout.wide { 1 } else { layout.columns(260.) })
                        .children(EXAMPLES.map(example)),
                ),
            )
    }
}

/// The character on the key, even if the layout in use types another. When one has switched to
/// Pihatu, that is Windows' own layout for Sinhala, where the full stop is a letter.
fn printed(keystroke: &Keystroke) -> Option<char> {
    let typed = keystroke.key_char.as_ref()?.chars().next()?;
    Some(Printed::find().instead_of(typed).unwrap_or(typed))
}

#[cfg(test)]
mod tests {
    // Not everything, because GPUI has a `test` attribute of its own.
    use super::{EXAMPLES, compose};
    use pihatu_core::Repaya;

    #[test]
    fn every_example_is_all_sinhala() {
        for example in EXAMPLES {
            let text = compose(example, Repaya::default());
            assert!(!text.chars().any(|c| c.is_ascii_alphabetic()), "{example}");
        }
    }
}

use gpui::{prelude::*, *};
use pihatu_core::Repaya;

use crate::assets::Icon;
use crate::practice::compose;
use crate::protocol::{Request, State};
use crate::ui::Studio;
use crate::ui::dropdown::{Choice, Dropdown, List};
use crate::ui::layout::Layout;
use crate::ui::parts::{button, card, checkbox, heading, icon, quiet, separator, title};
use crate::ui::theme::Theme;

impl Studio {
    pub fn settings_page(
        &mut self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let State {
            modern_repaya,
            startup,
            shortcut,
            keyboard_installed,
            keyboard_added,
        } = self.state.unwrap_or_default();

        let writing = card(theme).child(field(
            "Repaya",
            "How an r before another letter is written. Open apps follow when you next click \
             into a text field.",
            self.saving(&[
                Request::SetModernRepaya(true),
                Request::SetModernRepaya(false),
            ]),
            self.dropdown(
                Dropdown {
                    list: List::Repaya,
                    label: "Repaya",
                    width: px(210.),
                    chosen: modern_repaya,
                    choices: vec![
                        Choice {
                            value: false,
                            label: "Traditional",
                            sample: Some(compose("karma", Repaya::Traditional)),
                        },
                        Choice {
                            value: true,
                            label: "Modern",
                            sample: Some(compose("karma", Repaya::Modern)),
                        },
                    ],
                    choose: |this, modern, cx| this.ask(Request::SetModernRepaya(modern), cx),
                },
                theme,
                cx,
            ),
            theme,
        ));
        let opening = card(theme)
            .child(self.tick(
                "Show the feather at sign-in",
                "Next to the clock, with a menu to open Studio.",
                startup,
                Request::SetStartup,
                theme,
                cx,
            ))
            .child(separator(theme))
            .child(self.tick(
                "Desktop shortcut",
                "Another way to open Studio, besides the feather.",
                shortcut,
                Request::SetShortcut,
                theme,
                cx,
            ));
        let (color, value, detail) = match (keyboard_installed, keyboard_added) {
            (Some(true), Some(false)) => (
                theme.muted_foreground,
                "Installed, but not switched on",
                "It is on this computer, but not yet among your keyboards.",
            ),
            (Some(true), _) => (
                theme.success,
                "Ready",
                "Press Win+Space in any app to switch to Pihatu. If it is listed twice there, or \
                 the full stop types a letter, repair it.",
            ),
            (Some(false), _) => (
                theme.muted_foreground,
                "Not installed",
                "You can practise here. To type Sinhala in other apps, install Pihatu with its \
                 installer.",
            ),
            (None, _) if self.pending.is_some() => (theme.muted_foreground, "Checking", ""),
            (None, _) => (
                theme.muted_foreground,
                "Unknown",
                "Studio couldn't find out whether the keyboard is installed.",
            ),
        };
        let action = match (keyboard_installed, keyboard_added) {
            (Some(true), Some(false)) => Some("Switch on"),
            // Does the same: it makes a clean start with the list under Win+Space.
            (Some(true), _) => Some("Repair"),
            _ => None,
        };
        let keyboard = card(theme)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .p_4()
                    .child(icon(Icon::Keyboard, px(28.), color))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(heading(value))
                            .child(quiet(theme).child(detail)),
                    )
                    .children(action.map(|action| {
                        button("add", action, None, theme).on_click(
                            cx.listener(|this, _, _, cx| this.ask(Request::AddKeyboard, cx)),
                        )
                    })),
            )
            .child(separator(theme))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .p_4()
                    .child(
                        quiet(theme)
                            .flex_1()
                            .min_w(px(200.))
                            .child("Every letter and its keys, to keep open or print."),
                    )
                    .child(
                        button("guide", "Open typing guide", Some(Icon::Book), theme).on_click(
                            cx.listener(|this, _, _, cx| this.ask(Request::OpenGuide, cx)),
                        ),
                    ),
            );

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(title(
                "Settings",
                "For your account only. Changes are saved right away.",
                theme,
            ))
            .child(group(
                "Writing",
                "What the letters look like.",
                writing,
                layout,
                theme,
            ))
            .child(separator(theme))
            .child(group(
                "Opening Studio",
                "Studio itself never starts by itself.",
                opening,
                layout,
                theme,
            ))
            .child(separator(theme))
            .child(group(
                "Keyboard",
                "What types Sinhala in your other apps.",
                keyboard,
                layout,
                theme,
            ))
    }

    fn saving(&self, requests: &[Request]) -> bool {
        self.pending
            .is_some_and(|pending| requests.contains(&pending))
    }

    /// Shows what is, not what was clicked: the tick appears once the helper confirms.
    fn tick(
        &self,
        label: &'static str,
        description: &'static str,
        on: Option<bool>,
        request: fn(bool) -> Request,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let control = checkbox(label, label, on, theme).when_some(on, |this, on| {
            this.on_click(cx.listener(move |this, _, _, cx| this.ask(request(!on), cx)))
        });
        let saving = self.saving(&[request(true), request(false)]);
        field(label, description, saving, control, theme)
    }
}

/// A heading with an explanation, next to what it is about or above it.
fn group(
    name: &'static str,
    explanation: &'static str,
    content: Div,
    layout: Layout,
    theme: &Theme,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .map(|this| {
            if layout.wide {
                this.items_start().gap_8()
            } else {
                this.flex_col().gap_3()
            }
        })
        .child(
            div()
                .flex_none()
                .when(layout.wide, |this| this.w(px(220.)).pt_1())
                .child(heading(name))
                .child(quiet(theme).child(explanation)),
        )
        .child(content.flex_1().min_w_0())
}

/// A label with an explanation on the left, and something to act on at the right.
fn field(
    label: &'static str,
    description: &'static str,
    saving: bool,
    control: impl IntoElement,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_6()
        .gap_y_3()
        .p_4()
        .child(
            div()
                .flex_1()
                .min_w(px(200.))
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(label))
                .child(quiet(theme).child(description)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .when(saving, |this| {
                    this.child(quiet(theme).text_xs().child("Saving"))
                })
                .child(control),
        )
}

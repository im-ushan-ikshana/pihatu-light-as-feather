//! The pieces everything is made of, in the manner of shadcn/ui: thin borders, small radii,
//! no decoration. All that can be clicked can also be reached with Tab and pressed with Space
//! or Enter, and says what it is to screen readers.

use gpui::{prelude::*, *};

use super::motion;
use super::theme::Theme;
use crate::assets::Icon;

pub const SINHALA: &str = "Nirmala UI";
pub const ICON: Pixels = px(20.);
pub const ICON_LARGE: Pixels = px(21.);

pub fn icon(icon: Icon, size: Pixels, color: Hsla) -> Svg {
    svg()
        .path(icon.path())
        .size(size)
        .flex_none()
        .text_color(color)
}

/// Makes an element reachable with Tab, and shows when it has been reached that way.
pub fn focus_ring(element: Stateful<Div>, theme: &Theme) -> Stateful<Div> {
    let (accent, ring) = (theme.accent, theme.ring);
    element
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| {
            style.border_color(accent).shadow(vec![BoxShadow {
                color: ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(3.),
                inset: false,
            }])
        })
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    picture: Option<Icon>,
    theme: &Theme,
) -> Stateful<Div> {
    let label = label.into();
    let (hover, foreground) = (theme.muted, theme.foreground);
    focus_ring(div().id(id), theme)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h(px(36.))
        .px_3()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .active(|style| style.opacity(0.75))
        .children(picture.map(|picture| icon(picture, ICON, foreground)))
        .child(label)
}

pub fn icon_button(
    id: impl Into<ElementId>,
    label: &'static str,
    picture: Icon,
    theme: &Theme,
) -> Stateful<Div> {
    let hover = theme.muted;
    focus_ring(div().id(id), theme)
        .role(Role::Button)
        .aria_label(label)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(34.))
        .rounded_md()
        .border_1()
        .border_color(transparent_black())
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .active(|style| style.opacity(0.75))
        .child(icon(picture, ICON, theme.muted_foreground))
}

/// A square to tick. `None` while the state is not known, in which case it cannot be changed.
pub fn checkbox(
    id: impl Into<ElementId>,
    label: &'static str,
    on: Option<bool>,
    theme: &Theme,
) -> Stateful<Div> {
    let checked = on == Some(true);
    let element = div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded(px(5.))
        .border_1()
        .border_color(if checked {
            theme.accent
        } else {
            theme.muted_foreground
        })
        .when(checked, |this| {
            this.bg(theme.accent).child(motion::appear(
                "tick",
                div().child(icon(Icon::Check, px(18.), theme.background)),
            ))
        });
    if on.is_some() {
        focus_ring(element, theme).cursor_pointer()
    } else {
        element.opacity(0.4)
    }
}

pub fn card(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
}

pub fn separator(theme: &Theme) -> Div {
    div().h(px(1.)).w_full().flex_none().bg(theme.border)
}

/// Keys to press, looking like keys.
pub fn keys(keys: impl Into<SharedString>, theme: &Theme) -> Div {
    div()
        .flex_none()
        .px_1p5()
        .rounded_sm()
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted)
        .font_family("Consolas")
        .text_xs()
        .text_color(theme.foreground)
        .child(keys.into())
}

pub fn quiet(theme: &Theme) -> Div {
    div().text_sm().text_color(theme.muted_foreground)
}

pub fn title(title: &'static str, description: &'static str, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .id("title")
                .role(Role::Heading)
                .aria_level(1)
                .aria_label(title)
                .text_2xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(quiet(theme).child(description))
}

pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// Shown when the pointer rests on something that is only a picture.
pub struct Hint {
    pub text: &'static str,
}

impl Render for Hint {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        div().pl_2().child(
            div()
                .px_2()
                .py_1()
                .rounded_sm()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .shadow_md()
                .font_family("Segoe UI")
                .text_xs()
                .text_color(theme.foreground)
                .child(self.text),
        )
    }
}

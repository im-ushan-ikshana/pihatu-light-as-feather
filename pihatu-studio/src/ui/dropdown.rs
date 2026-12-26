//! Lists to choose from. They hang from their button like a blind: same width, one border
//! around both, unrolling downwards.

use gpui::{prelude::*, *};

use super::parts::{ICON, SINHALA, focus_ring, icon};
use super::theme::Theme;
use super::{Studio, motion};
use crate::assets::Icon;

const ROW: f32 = 40.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Repaya,
    Letters,
    Legal,
}

pub struct Choice<T> {
    pub value: T,
    pub label: &'static str,
    /// Sinhala to show next to the label.
    pub sample: Option<String>,
}

pub struct Dropdown<T> {
    pub list: List,
    pub label: &'static str,
    pub width: Pixels,
    /// `None` while it is not known, in which case there is nothing to choose.
    pub chosen: Option<T>,
    pub choices: Vec<Choice<T>>,
    pub choose: fn(&mut Studio, T, &mut Context<Studio>),
}

impl Studio {
    pub fn dropdown<T: Copy + PartialEq + 'static>(
        &self,
        dropdown: Dropdown<T>,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<T> {
        let Dropdown {
            list,
            label,
            width,
            chosen,
            choices,
            choose,
        } = dropdown;
        let open = self.list == Some(list);
        let hover = theme.muted;
        let current = choices.iter().find(|choice| Some(choice.value) == chosen);
        let shown = current.map_or("Unknown", |choice| choice.label);
        let sample = current.and_then(|choice| choice.sample.clone());

        let button = div()
            .id(label)
            .role(Role::ComboBox)
            .aria_label(label)
            .aria_value(shown)
            .aria_expanded(open)
            .flex()
            .items_center()
            .gap_2()
            .w(width)
            .h(px(38.))
            .pl_3()
            .pr_2()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_sm()
            .map(|this| {
                if open {
                    this.rounded_t_md()
                } else {
                    this.rounded_md()
                }
            })
            .child(div().flex_1().min_w_0().truncate().child(shown))
            .children(sample.map(|sample| div().font_family(SINHALA).child(sample)))
            .child(icon(Icon::Chevron, ICON, theme.muted_foreground));
        let button = if chosen.is_some() {
            focus_ring(button, theme)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.list = if this.list == Some(list) {
                        None
                    } else {
                        Some(list)
                    };
                    cx.notify();
                }))
        } else {
            button.opacity(0.45)
        };

        let height = ROW * choices.len() as f32 + 2.;
        let options = choices.into_iter().enumerate().map(|(i, choice)| {
            let selected = Some(choice.value) == chosen;
            let value = choice.value;
            div()
                .id((label, i))
                .role(Role::ListBoxOption)
                .aria_label(choice.label)
                .aria_selected(selected)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |style| style.bg(hover))
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(ROW))
                .pl_3()
                .pr_2()
                .text_sm()
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.list = None;
                    choose(this, value, cx);
                    cx.notify();
                }))
                .child(div().flex_1().min_w_0().truncate().child(choice.label))
                .children(
                    choice
                        .sample
                        .map(|sample| div().font_family(SINHALA).child(sample)),
                )
                .child(div().size(ICON).when(selected, |this| {
                    this.child(icon(Icon::Check, ICON, theme.accent))
                }))
        });
        let panel = open.then(|| {
            let list = div()
                .id((label, usize::MAX))
                .role(Role::ListBox)
                .aria_label(label)
                .occlude()
                .flex()
                .flex_col()
                .w(width)
                .rounded_b_md()
                .border_1()
                .border_t_0()
                .border_color(theme.border)
                .bg(theme.card)
                .text_color(theme.foreground)
                .font_family("Segoe UI")
                .shadow_lg()
                .children(options);
            deferred(anchored().child(motion::curtain("unroll", height, false, list)))
                .with_priority(1)
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(button)
            .child(div().h_0().children(panel))
    }
}

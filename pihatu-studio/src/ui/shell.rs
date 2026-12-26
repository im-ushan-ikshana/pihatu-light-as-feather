//! What surrounds every page: the sidebar, the title bar, and the curtain that comes down from
//! it.

use gpui::{prelude::*, *};

use super::layout::{Layout, TITLE_BAR};
use super::parts::{
    Hint, ICON, ICON_LARGE, SINHALA, button, focus_ring, heading, icon, icon_button, quiet,
};
use super::theme::Theme;
use super::{Curtain, Drawn, Page, Studio, motion};
use crate::assets::{FEATHER, Icon};
use crate::protocol::Request;

/// More than any curtain needs, as an upper limit for the animation.
const CURTAIN: f32 = 440.;

impl Studio {
    pub(super) fn sidebar(
        &self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entry = |label: &'static str, picture: Icon, selected: bool| {
            let hover = theme.muted;
            let color = if selected {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            focus_ring(div().id(label), theme)
                .aria_label(label)
                .flex()
                .flex_none()
                .items_center()
                .gap_3()
                .h(px(42.))
                .px_2p5()
                .rounded_md()
                .border_1()
                .border_color(transparent_black())
                .text_sm()
                .text_color(color)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .when(selected, |this| {
                    this.bg(theme.muted).font_weight(FontWeight::MEDIUM)
                })
                .child(icon(
                    picture,
                    ICON_LARGE,
                    if selected { theme.accent } else { color },
                ))
                .map(|this| {
                    if layout.rail {
                        this.justify_center()
                            .tooltip(move |_, cx| cx.new(|_| Hint { text: label }).into())
                    } else {
                        this.child(label)
                    }
                })
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(layout.sidebar)
            .h_full()
            .px_3()
            .pb_3()
            .gap_1()
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_3()
                    .h(px(76.))
                    .when(layout.rail, |this| this.justify_center())
                    .child(img(FEATHER).size(px(39.)).flex_none())
                    .when(!layout.rail, |this| {
                        this.child(
                            div()
                                .flex()
                                .flex_col()
                                .child(heading("Pihatu Studio"))
                                .child(
                                    div()
                                        .font_family(SINHALA)
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child("පිහාටු"),
                                ),
                        )
                    }),
            )
            .children(Page::ALL.map(|(page, label, picture)| {
                entry(label, picture, self.page == page)
                    .role(Role::Tab)
                    .aria_selected(self.page == page)
                    .on_click(cx.listener(move |this, _, window, cx| this.open(page, window, cx)))
            }))
            .child(div().flex_1())
            .child(
                entry("Typing guide", Icon::Book, false)
                    .role(Role::Button)
                    .aria_description("Opens in your browser, from a file on this computer")
                    .on_click(cx.listener(|this, _, _, cx| this.ask(Request::OpenGuide, cx))),
            )
    }

    pub(super) fn title_bar(
        &self,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let open = matches!(
            &self.curtain,
            Some(Drawn {
                what: Curtain::Status,
                closing: false,
                ..
            })
        );
        let hover = theme.muted;
        let control = |label: &'static str, picture: Icon, area: WindowControlArea| {
            let close = area == WindowControlArea::Close;
            let hover = if close {
                rgb(0xc42b1c).into()
            } else {
                theme.muted
            };
            div()
                .id(label)
                .role(Role::Button)
                .aria_label(label)
                .window_control_area(area)
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .w(px(48.))
                .h_full()
                .hover(move |style| style.bg(hover))
                .child(icon(picture, ICON_LARGE, theme.foreground))
        };
        div()
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h(px(TITLE_BAR))
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.background)
            .child(
                div()
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .h_full(),
            )
            .child(
                focus_ring(div().id("status"), theme)
                    .role(Role::Button)
                    .aria_label("Status: network blocked")
                    .aria_expanded(open)
                    .occlude()
                    .flex()
                    .items_center()
                    .gap_2()
                    .h_full()
                    .px_3()
                    .border_1()
                    .border_color(transparent_black())
                    .text_sm()
                    .cursor_pointer()
                    .when(open, |this| this.bg(theme.muted))
                    .hover(move |style| style.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if open {
                            this.draw_back(cx);
                        } else {
                            this.draw(Curtain::Status, cx);
                            this.ask(Request::ReadState, cx);
                        }
                    }))
                    .child(icon(Icon::Shield, ICON, theme.success))
                    .child("Network blocked")
                    .child(icon(Icon::Chevron, ICON, theme.muted_foreground)),
            )
            .child(control("Minimize", Icon::Minimize, WindowControlArea::Min))
            .child(if window.is_maximized() {
                control("Restore", Icon::Restore, WindowControlArea::Max)
            } else {
                control("Maximize", Icon::Maximize, WindowControlArea::Max)
            })
            .child(control("Close", Icon::Close, WindowControlArea::Close))
    }

    /// Hangs from the title bar, over the page. It pushes nothing aside, because that would
    /// move what the user is about to click next.
    pub(super) fn curtain(
        &self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let Drawn {
            what,
            closing,
            turn,
        } = self.curtain.as_ref()?;
        let (closing, turn) = (*closing, turn * 2 + usize::from(*closing));
        let content = match what {
            Curtain::Status => self.status(layout, theme, cx).into_any_element(),
            Curtain::Problem { message, retry } => {
                Self::problem(message.clone(), *retry, layout, theme, cx).into_any_element()
            }
        };
        let edge = match what {
            Curtain::Status => theme.border,
            Curtain::Problem { .. } => theme.danger,
        };
        let cloth = div()
            .id("curtain")
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .flex()
            .flex_col()
            // As it comes down, its lower edge goes first and brings the rest along.
            .justify_end()
            .border_b_1()
            .border_color(edge)
            .bg(theme.card)
            .shadow_lg()
            .child(div().flex_none().child(content));
        // A problem does not stop one from carrying on. Looking at the status does, briefly.
        let behind = matches!(what, Curtain::Status).then(|| {
            let behind = div()
                .id("behind")
                .occlude()
                .absolute()
                .size_full()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.draw_back(cx)),
                );
            motion::dim(("dim", turn), closing, behind)
        });
        Some(
            div()
                .absolute()
                .top(px(TITLE_BAR))
                .left_0()
                .right_0()
                .bottom_0()
                .overflow_hidden()
                .children(behind)
                .child(motion::curtain(("curtain", turn), CURTAIN, closing, cloth)),
        )
    }

    fn status(
        &self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let installed = self.state.and_then(|state| state.keyboard_installed);
        let fact = |picture: Icon,
                    color: Hsla,
                    name: &'static str,
                    value: &'static str,
                    detail: &'static str| {
            div()
                .flex()
                .items_start()
                .gap_3()
                .child(icon(picture, px(26.), color))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(quiet(theme).text_xs().child(name))
                        .child(heading(value))
                        .child(quiet(theme).pt_1().child(detail)),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap_5()
            .px(layout.margin)
            .py_6()
            .child(
                div()
                    .grid()
                    .grid_cols(if layout.wide { 3 } else { 1 })
                    .gap_5()
                    .child(fact(
                        Icon::Shield,
                        theme.success,
                        "Network",
                        "Blocked by Windows",
                        "Studio has no permission to use it, and never asks.",
                    ))
                    .child(fact(
                        Icon::Lock,
                        theme.success,
                        "Studio",
                        "Running in a sandbox",
                        "It can't open your files or start other programs.",
                    ))
                    .child(match installed {
                        Some(true) => fact(
                            Icon::Keyboard,
                            theme.success,
                            "Keyboard",
                            "Installed",
                            "Press Win+Space in any app to switch to Pihatu.",
                        ),
                        Some(false) => fact(
                            Icon::Keyboard,
                            theme.muted_foreground,
                            "Keyboard",
                            "Not installed",
                            "You can practise here. Its installer adds it to your other apps.",
                        ),
                        None => fact(
                            Icon::Keyboard,
                            theme.muted_foreground,
                            "Keyboard",
                            if self.pending.is_some() {
                                "Checking"
                            } else {
                                "Unknown"
                            },
                            "Whether it is installed can't be told right now.",
                        ),
                    }),
            )
            .child(div().flex().child(
                button("more", "More about staying offline", None, theme).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.open(Page::Offline, window, cx);
                    },
                )),
            ))
    }

    fn problem(
        message: SharedString,
        retry: Option<Request>,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .id("problem")
            .role(Role::Alert)
            .aria_label(message.clone())
            .flex()
            .items_center()
            .gap_3()
            .px(layout.margin)
            .py_4()
            .child(icon(Icon::Alert, ICON_LARGE, theme.danger))
            .child(div().flex_1().min_w_0().text_sm().child(message))
            .children(retry.map(|request| {
                button("retry", "Try again", None, theme)
                    .on_click(cx.listener(move |this, _, _, cx| this.ask(request, cx)))
            }))
            .child(
                icon_button("dismiss", "Dismiss", Icon::Close, theme)
                    .on_click(cx.listener(|this, _, _, cx| this.draw_back(cx))),
            )
    }
}

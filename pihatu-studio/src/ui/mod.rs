//! What Studio looks like and how it reacts.
//!
//! * `layout`: what goes where, depending on the width of the window
//! * `shell`: the sidebar, the title bar, and the curtain that comes down from it
//! * `pages`: what is in between
//! * `parts`, `dropdown`, `motion`, `theme`: what all of that is made of

mod dropdown;
mod layout;
mod motion;
mod pages;
mod parts;
mod shell;
mod theme;

use std::sync::Arc;

use gpui::{prelude::*, *};
use pihatu_core::{Kind, Repaya};

use crate::assets::Icon;
use crate::helper::Helper;
use crate::practice::Practice;
use crate::protocol::{Request, State};
use dropdown::List;
use layout::Layout;
use pages::LegalText;
use theme::Theme;

actions!(studio, [NextControl, PreviousControl, Dismiss]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", NextControl, None),
        KeyBinding::new("shift-tab", PreviousControl, None),
        KeyBinding::new("escape", Dismiss, None),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Practice,
    KeyMap,
    Settings,
    Offline,
    Legal,
}

impl Page {
    const ALL: [(Self, &str, Icon); 5] = [
        (Self::Practice, "Practice", Icon::Pen),
        (Self::KeyMap, "Key map", Icon::Grid),
        (Self::Settings, "Settings", Icon::Sliders),
        (Self::Offline, "Offline", Icon::Shield),
        (Self::Legal, "Legal", Icon::Document),
    ];
}

enum Curtain {
    Status,
    /// Something went wrong that Studio can live with.
    Problem {
        message: SharedString,
        /// What to do again if the user asks to. `None` if that would be pointless.
        retry: Option<Request>,
    },
}

/// A curtain in front of the page.
struct Drawn {
    what: Curtain,
    /// On its way up again.
    closing: bool,
    /// Tells one that has just come down from the one before.
    turn: usize,
}

pub struct Studio {
    helper: Arc<Helper>,
    page: Page,
    practice: Practice,
    practice_focus: FocusHandle,
    filter: String,
    filter_focus: FocusHandle,
    /// The kind of letters the key map is limited to.
    kind: Option<Kind>,
    /// What the legal page shows.
    legal: LegalText,
    /// What the helper last reported; `None` until it has.
    state: Option<State>,
    /// What the helper is busy with.
    pending: Option<Request>,
    curtain: Option<Drawn>,
    turns: usize,
    /// The dropdown that is open.
    list: Option<List>,
    /// What has just been copied, for the button to say so.
    copied: Option<&'static str>,
}

impl Studio {
    pub fn new(helper: Arc<Helper>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        let practice_focus = cx.focus_handle().tab_stop(true);
        practice_focus.focus(window, cx);
        let mut studio = Self {
            helper,
            page: Page::Practice,
            practice: Practice::new(),
            practice_focus,
            filter: String::new(),
            filter_focus: cx.focus_handle().tab_stop(true),
            kind: None,
            legal: LegalText::default(),
            state: None,
            pending: None,
            curtain: None,
            turns: 0,
            list: None,
            copied: None,
        };
        studio.ask(Request::ReadState, cx);
        studio
    }

    /// Passes a request on to the helper without holding up the window. One at a time: until
    /// the answer is there, nobody knows what the next click would be based on.
    fn ask(&mut self, request: Request, cx: &mut Context<Self>) {
        if self.pending.is_some() {
            return;
        }
        self.pending = Some(request);
        self.forget_problem(cx);
        cx.notify();

        let helper = self.helper.clone();
        let answer = cx
            .background_executor()
            .spawn(async move { helper.ask(request) });
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // Fails if the window has closed in the meantime, when it no longer matters.
            let _ = this.update(cx, |this, cx| {
                this.pending = None;
                match answer {
                    Ok(reply) => {
                        this.state = Some(reply.state);
                        this.practice.set_repaya(this.repaya());
                        if let Some(message) = reply.error {
                            this.report(message, Some(request), cx);
                        }
                    }
                    Err(unreachable) => {
                        this.state = None;
                        this.report(unreachable.to_string(), None, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn repaya(&self) -> Repaya {
        match self.state.and_then(|state| state.modern_repaya) {
            Some(true) => Repaya::Modern,
            _ => Repaya::Traditional,
        }
    }

    fn open(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.copied = None;
        match page {
            Page::Practice => self.practice_focus.focus(window, cx),
            Page::KeyMap => self.filter_focus.focus(window, cx),
            // Something may have changed elsewhere, as in the tray menu or Task Manager.
            Page::Settings => self.ask(Request::ReadState, cx),
            Page::Offline | Page::Legal => {}
        }
        // A problem stays until it has been dealt with. The status would only be in the way.
        if matches!(&self.curtain, Some(drawn) if matches!(drawn.what, Curtain::Status)) {
            self.draw_back(cx);
        }
        cx.notify();
    }

    fn draw(&mut self, what: Curtain, cx: &mut Context<Self>) {
        self.turns += 1;
        self.curtain = Some(Drawn {
            what,
            closing: false,
            turn: self.turns,
        });
        cx.notify();
    }

    fn draw_back(&mut self, cx: &mut Context<Self>) {
        let Some(curtain) = self.curtain.as_mut().filter(|curtain| !curtain.closing) else {
            return;
        };
        curtain.closing = true;
        let turn = curtain.turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::CLOSING).await;
            let _ = this.update(cx, |this, cx| {
                // Unless another has come down since.
                if this.curtain.as_ref().is_some_and(|c| c.turn == turn) {
                    this.curtain = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn report(
        &mut self,
        message: impl Into<SharedString>,
        retry: Option<Request>,
        cx: &mut Context<Self>,
    ) {
        let message = message.into();
        self.draw(Curtain::Problem { message, retry }, cx);
    }

    fn forget_problem(&mut self, cx: &mut Context<Self>) {
        if matches!(&self.curtain, Some(drawn) if matches!(drawn.what, Curtain::Problem { .. })) {
            self.draw_back(cx);
        }
    }

    /// Escape: closes what is open, starting with what was opened last.
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.list.take().is_none() && self.curtain.is_none() && self.page == Page::KeyMap {
            self.filter.clear();
        }
        self.draw_back(cx);
        cx.notify();
    }

    /// Copies, and then looks whether it has worked: another program may be holding on to the
    /// clipboard, and GPUI does not say.
    fn copy(&mut self, what: &'static str, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        let arrived = cx.read_from_clipboard().and_then(|item| item.text());
        if arrived.as_ref() == Some(&text) {
            self.copied = Some(what);
            self.forget_problem(cx);
        } else {
            self.copied = None;
            self.report(
                "Studio couldn't copy that. Another program is probably using the clipboard; \
                 please try again in a moment.",
                None,
                cx,
            );
        }
        cx.notify();
    }
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window.appearance());
        let layout = Layout::of(window);
        let page = match self.page {
            Page::Practice => self
                .practice_page(layout, &theme, window, cx)
                .into_any_element(),
            Page::KeyMap => self
                .key_map_page(layout, &theme, window, cx)
                .into_any_element(),
            Page::Settings => self.settings_page(layout, &theme, cx).into_any_element(),
            Page::Offline => self.offline_page(layout, &theme, cx).into_any_element(),
            Page::Legal => self.legal_page(layout, &theme, cx).into_any_element(),
        };
        div()
            .id("studio")
            .role(Role::Application)
            .aria_label("Pihatu Studio")
            .on_action(cx.listener(|_, _: &NextControl, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &PreviousControl, window, cx| window.focus_prev(cx)))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.dismiss(cx)))
            .flex()
            .relative()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family("Segoe UI")
            .child(self.sidebar(layout, &theme, cx))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(self.title_bar(&theme, window, cx))
                    .child(
                        // One per page, so that each keeps its own scroll position.
                        div()
                            .id(("page", self.page as usize))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .w(layout.content() + layout.margin * 2.)
                                    .mx_auto()
                                    .px(layout.margin)
                                    .py_8()
                                    .child(motion::arrive(
                                        ("arrive", self.page as usize),
                                        div().child(page),
                                    )),
                            ),
                    )
                    .children(self.curtain(layout, &theme, cx)),
            )
            // Anywhere else is the way out of a dropdown.
            .when(self.list.is_some(), |this| {
                this.child(
                    div()
                        .id("elsewhere")
                        .occlude()
                        .absolute()
                        .size_full()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.list = None;
                                cx.notify();
                            }),
                        ),
                )
            })
    }
}

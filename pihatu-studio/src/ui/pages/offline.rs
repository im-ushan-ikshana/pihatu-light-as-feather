use gpui::{prelude::*, *};

use crate::assets::Icon;
use crate::ui::Studio;
use crate::ui::layout::{GAP, Layout};
use crate::ui::parts::{card, heading, icon, quiet, title};
use crate::ui::theme::Theme;

/// Where to go for updates and help. Taken from Cargo.toml, and empty if it is not set there.
const HOME_PAGE: &str = env!("CARGO_PKG_REPOSITORY");

const PROMISES: [(Icon, &str, &str); 4] = [
    (
        Icon::Shield,
        "Blocked by Windows",
        "Studio runs in a sandbox that has no permission to use the network. Windows itself blocks \
         anything it could try to send.",
    ),
    (
        Icon::Eye,
        "Nothing is reported",
        "No update checks, no telemetry, no crash reports, no account. There is nobody at the other \
         end.",
    ),
    (
        Icon::Lock,
        "Locked in",
        "The sandbox also keeps Studio away from your files and from other programs. If it can't be \
         set up, Studio doesn't start.",
    ),
    (
        Icon::Keyboard,
        "The keyboard too",
        "It contains no network code, saves nothing you type, and stays out of password fields.",
    ),
];

impl Studio {
    pub fn offline_page(
        &mut self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let promise = |(picture, name, detail): (Icon, &'static str, &'static str)| {
            card(theme)
                .gap_3()
                .p_5()
                .child(icon(picture, px(28.), theme.accent))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(heading(name))
                        .child(quiet(theme).child(detail)),
                )
        };
        let address = (!HOME_PAGE.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .px_3()
                        .py_1p5()
                        .rounded_md()
                        .bg(theme.muted)
                        .font_family("Consolas")
                        .text_sm()
                        .child(HOME_PAGE),
                )
                .child(self.copy_button("address", theme).on_click(
                    cx.listener(|this, _, _, cx| this.copy("address", HOME_PAGE.to_owned(), cx)),
                ))
        });
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(title(
                "Offline, always",
                "Pihatu never starts a network task. Not now and not in the background.",
                theme,
            ))
            .child(
                div()
                    .grid()
                    .grid_cols(layout.columns(300.).min(2))
                    .gap(px(GAP))
                    .children(PROMISES.map(promise)),
            )
            .child(
                card(theme).p_5().gap_3().child(heading("Updates and help")).child(
                    quiet(theme).max_w(px(680.)).child(
                        "Because nothing here goes online, Pihatu can't tell you about new versions. \
                         When you want one, or need help, please visit Pihatu's GitHub page yourself, \
                         in your browser.",
                    ),
                )
                .children(address),
            )
    }
}

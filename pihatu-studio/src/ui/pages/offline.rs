use gpui::{prelude::*, *};

use crate::assets::Icon;
use crate::ui::Studio;
use crate::ui::layout::{GAP, Layout};
use crate::ui::parts::{card, heading, icon, quiet, title};
use crate::ui::theme::Theme;

/// The website, for updates and support. Taken from Cargo.toml, and empty if it is not set there.
const HOME_PAGE: &str = env!("CARGO_PKG_HOMEPAGE");

const PROMISES: [(Icon, &str, &str); 4] = [
    (
        Icon::Shield,
        "Blocked by Windows",
        "Studio runs in a sandbox without permission to use the network. Windows blocks every \
         attempt to connect.",
    ),
    (
        Icon::Eye,
        "No data collection",
        "No update checks, no telemetry, no crash reports and no accounts.",
    ),
    (
        Icon::Lock,
        "Isolated",
        "The sandbox also prevents access to your files and to other programs. Studio does not start \
         without it.",
    ),
    (
        Icon::Keyboard,
        "Offline keyboard",
        "The keyboard contains no networking code, does not store what you type, and is inactive in \
         password fields.",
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
                "Offline",
                "Pihatu does not use the network, neither while you work nor in the background.",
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
                card(theme).p_5().gap_3().child(heading("Updates and support")).child(
                    quiet(theme).max_w(px(680.)).child(
                        "Pihatu does not check for updates. For new versions and support, please open the \
                         Pihatu website in your browser.",
                    ),
                )
                .children(address),
            )
    }
}

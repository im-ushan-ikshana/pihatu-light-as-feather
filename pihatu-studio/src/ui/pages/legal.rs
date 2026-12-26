use gpui::{prelude::*, *};
use pihatu_settings::legal::{self, Block, Span};

use crate::ui::Studio;
use crate::ui::dropdown::{Choice, Dropdown, List};
use crate::ui::layout::Layout;
use crate::ui::parts::{card, heading, quiet, title};
use crate::ui::theme::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Text {
    #[default]
    Terms,
    Privacy,
    Licence,
}

impl Text {
    const ALL: [(Self, &str); 3] = [
        (Self::Terms, "Terms of use"),
        (Self::Privacy, "Privacy policy"),
        (Self::Licence, "Licence"),
    ];

    fn markdown(self) -> &'static str {
        match self {
            Self::Terms => legal::TERMS,
            Self::Privacy => legal::PRIVACY,
            Self::Licence => legal::LICENCE,
        }
    }
}

/// Without links: there is nowhere to go from here, and the files they lead to are named.
fn styled(text: &str) -> StyledText {
    let (mut plain, mut marks) = (String::new(), Vec::new());
    for span in legal::spans(text) {
        let from = plain.len();
        plain += span.text();
        let style = match span {
            Span::Strong(_) => FontWeight::SEMIBOLD.into(),
            Span::Emphasis(_) => FontStyle::Italic.into(),
            Span::Plain(_) | Span::Code(_) | Span::Link { .. } => continue,
        };
        marks.push((from..plain.len(), style));
    }
    StyledText::new(plain).with_highlights(marks)
}

impl Studio {
    pub fn legal_page(
        &mut self,
        layout: Layout,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let choose = self.dropdown(
            Dropdown {
                list: List::Legal,
                label: "Text to read",
                width: px(190.),
                chosen: Some(self.legal),
                choices: Text::ALL
                    .map(|(value, label)| Choice {
                        value,
                        label,
                        sample: None,
                    })
                    .into(),
                choose: |this, text, _| this.legal = text,
            },
            theme,
            cx,
        );
        let line = |block: Block| match block {
            // What the dropdown says already.
            Block::Heading(1, _) => div(),
            Block::Heading(2, text) => div().pt_4().text_base().child(heading(text)),
            Block::Heading(_, text) => div().pt_2().child(heading(text)),
            Block::Paragraph(text) => div().child(styled(&text)),
            Block::Item(text) => div()
                .flex()
                .gap_2()
                .pl_2()
                .child(div().flex_none().text_color(theme.accent).child("•"))
                .child(div().flex_1().min_w_0().child(styled(&text))),
        };
        let text = legal::blocks(self.legal.markdown());
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(title(
                "Legal",
                "What you may do with Pihatu, and what it does with your data: nothing.",
                theme,
            ))
            .child(choose)
            .child(
                card(theme)
                    .p(if layout.wide { px(28.) } else { px(18.) })
                    .child(
                        div()
                            .id("text")
                            .max_w(px(680.))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .text_sm()
                            .line_height(relative(1.6))
                            .children(text.into_iter().map(line)),
                    ),
            )
            .child(quiet(theme).max_w(px(680.)).child(
                "The licences of everything by others that Pihatu contains are in \
                 THIRD-PARTY-NOTICES.txt, in the folder where Pihatu is installed.",
            ))
    }
}

mod key_map;
mod legal;
mod offline;
mod practice;
mod settings;

use gpui::{prelude::*, *};

pub use legal::Text as LegalText;

/// Draws the caret where the text ends, once it is known where that is.
fn caret(text: &StyledText, at: usize, visible: bool, color: Hsla) -> impl IntoElement + use<> {
    let layout = text.layout().clone();
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            if let Some(position) = layout.position_for_index(at).filter(|_| visible) {
                let caret = size(px(1.5), layout.line_height());
                window.paint_quad(fill(Bounds::new(position, caret), color));
            }
        },
    )
    .absolute()
    .size_0()
}

/// Text to put a caret next to. Even without any there has to be a line for it to stand in.
fn or_blank(text: String) -> StyledText {
    StyledText::new(if text.is_empty() {
        "\u{200B}".to_owned()
    } else {
        text
    })
}

//! Movement, of which there is little: enough to show where something came from. GPUI skips all
//! of it if animations are turned off in Windows, and draws nothing while nothing moves.

use std::time::Duration;

use gpui::{prelude::*, *};

const QUICK: Duration = Duration::from_millis(140);
const CALM: Duration = Duration::from_millis(220);

/// How long a curtain takes to go up.
pub const CLOSING: Duration = QUICK;

fn ease(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(ease_out_quint())
}

/// Something new comes into view: it fades in and rises into place.
pub fn arrive(id: impl Into<ElementId>, element: Div) -> impl IntoElement {
    element.with_animation(id, ease(CALM), |element, t| {
        element.opacity(t).pt(px(8. * (1. - t)))
    })
}

/// Something small appears: it fades in.
pub fn appear(id: impl Into<ElementId>, element: Div) -> impl IntoElement {
    element.with_animation(id, ease(QUICK), |element, t| element.opacity(t))
}

/// Comes down from the edge it is attached to, or goes back up, like a curtain. `height` is an
/// upper limit; the element is as high as what is in it.
pub fn curtain<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    height: f32,
    closing: bool,
    element: E,
) -> impl IntoElement {
    let duration = if closing { QUICK } else { CALM };
    element
        .overflow_hidden()
        .with_animation(id, ease(duration), move |element, t| {
            element.max_h(px(height * if closing { 1. - t } else { t }))
        })
}

/// Darkens what is behind a curtain.
pub fn dim(id: impl Into<ElementId>, closing: bool, element: Stateful<Div>) -> impl IntoElement {
    element.with_animation(id, ease(CALM), move |element, t| {
        element.bg(black().opacity(0.32 * if closing { 1. - t } else { t }))
    })
}

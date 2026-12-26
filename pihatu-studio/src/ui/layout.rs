//! How the window's width decides what goes where.

use gpui::{Pixels, Window, px};

pub const TITLE_BAR: f32 = 48.;
pub const GAP: f32 = 10.;

/// Below this the sidebar shows icons only.
const RAIL_BELOW: f32 = 880.;
const SIDEBAR: f32 = 224.;
const RAIL: f32 = 68.;
/// From here on a page has room for two columns.
const WIDE_FROM: f32 = 740.;
/// Lines longer than this are hard to read, however large the window.
const WIDEST: f32 = 1080.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub sidebar: Pixels,
    /// Whether the sidebar is down to its icons.
    pub rail: bool,
    pub margin: Pixels,
    /// Whether to put things next to each other that are otherwise on top of each other.
    pub wide: bool,
    content: f32,
}

impl Layout {
    pub fn of(window: &Window) -> Self {
        Self::for_width(window.viewport_size().width.into())
    }

    fn for_width(width: f32) -> Self {
        let rail = width < RAIL_BELOW;
        let sidebar = if rail { RAIL } else { SIDEBAR };
        let margin = if width < 640. { 18. } else { 36. };
        let content = (width - sidebar - 2. * margin).clamp(0., WIDEST);
        Self {
            sidebar: px(sidebar),
            rail,
            margin: px(margin),
            wide: content >= WIDE_FROM,
            content,
        }
    }

    pub fn content(self) -> Pixels {
        px(self.content)
    }

    /// How many columns fit if none is to be narrower than `least`.
    pub fn columns(self, least: f32) -> u16 {
        (((self.content + GAP) / (least + GAP)) as u16).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::Layout;

    #[test]
    fn it_adapts_step_by_step() {
        let [phone, small, usual, huge] = [480., 800., 1080., 2560.].map(Layout::for_width);
        assert!(phone.rail && !phone.wide);
        assert!(small.rail && !small.wide);
        assert!(!usual.rail && usual.wide);
        assert_eq!(huge.content, super::WIDEST);
        assert!(phone.columns(112.) < small.columns(112.));
        assert!(small.columns(112.) < usual.columns(112.));
    }

    #[test]
    fn columns_always_fit() {
        for width in 300..3000 {
            let layout = Layout::for_width(width as f32);
            for least in [112., 300., 5000.] {
                let columns = f32::from(layout.columns(least));
                let needed = columns * least + (columns - 1.) * super::GAP;
                assert!(columns == 1. || needed <= layout.content, "{width} {least}");
            }
        }
    }
}

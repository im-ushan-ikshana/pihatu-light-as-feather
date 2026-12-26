use gpui::{Hsla, WindowAppearance, rgb, rgba};

/// Neutral greys and a single accent, after shadcn/ui's zinc palette. The accent is the
/// maroon of the feather.
#[derive(Clone, Copy)]
pub struct Theme {
    pub background: Hsla,
    pub foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub card: Hsla,
    pub border: Hsla,
    pub accent: Hsla,
    pub ring: Hsla,
    pub success: Hsla,
    pub danger: Hsla,
}

const LIGHT: [u32; 9] = [
    0xffffff, 0x09090b, 0xf4f4f5, 0x71717a, 0xffffff, 0xe4e4e7, 0x99184a, 0x15803d, 0xb91c1c,
];
const DARK: [u32; 9] = [
    0x09090b, 0xfafafa, 0x1f1f23, 0xa1a1aa, 0x0f0f12, 0x27272a, 0xf0769f, 0x4ade80, 0xf87171,
];

impl Theme {
    /// Follows the light or dark mode chosen in Windows.
    pub fn of(appearance: WindowAppearance) -> Self {
        let dark = matches!(
            appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let [
            background,
            foreground,
            muted,
            muted_foreground,
            card,
            border,
            accent,
            success,
            danger,
        ] = if dark { DARK } else { LIGHT }.map(|color| rgb(color).into());
        Self {
            background,
            foreground,
            muted,
            muted_foreground,
            card,
            border,
            accent,
            ring: rgba(if dark { 0xf0769f59 } else { 0x99184a40 }).into(),
            success,
            danger,
        }
    }
}

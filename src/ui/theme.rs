//! Restrained monochrome Zinc design system with a single studio-blue accent.

use gpui::{BoxShadow, Pixels, Rgba, hsla, point, px, rgb, rgba};

use crate::music::ChoirPart;

/// Neutral dark Zinc color tokens and single accent palette.
pub struct Palette;

impl Palette {
    // Surfaces
    pub fn bg_root() -> Rgba {
        rgb(0x09090B)
    }

    pub fn bg_surface() -> Rgba {
        rgb(0x111113)
    }

    pub fn bg_elevated() -> Rgba {
        rgb(0x18181B)
    }

    pub fn bg_hover() -> Rgba {
        rgb(0x222226)
    }

    // Hairline borders
    pub fn border_subtle() -> Rgba {
        rgb(0x1F1F23)
    }

    pub fn border_default() -> Rgba {
        rgb(0x27272A)
    }

    pub fn border_hover() -> Rgba {
        rgb(0x3F3F46)
    }

    // Typography
    pub fn text_primary() -> Rgba {
        rgb(0xFAFAFA)
    }

    pub fn text_secondary() -> Rgba {
        rgb(0xA1A1AA)
    }

    pub fn text_muted() -> Rgba {
        rgb(0x52525B)
    }

    pub fn text_on_light() -> Rgba {
        rgb(0x09090B)
    }

    // Single primary accent (clean studio blue)
    pub fn accent() -> Rgba {
        rgb(0x3B82F6)
    }

    pub fn accent_text() -> Rgba {
        rgb(0x60A5FA)
    }

    pub fn accent_soft() -> Rgba {
        rgba(0x3B82F626)
    }

    pub fn accent_border() -> Rgba {
        rgba(0x3B82F688)
    }

    // Status
    pub fn status_online() -> Rgba {
        rgb(0x22C55E)
    }

    pub fn status_offline() -> Rgba {
        rgb(0x71717A)
    }

    // White piano keys (clean matte finish)
    pub fn white_key_bg() -> Rgba {
        rgb(0xFAFAFA)
    }

    pub fn white_key_hover() -> Rgba {
        rgb(0xF4F4F5)
    }

    pub fn white_key_active() -> Rgba {
        rgb(0xDBEAFE)
    }

    pub fn white_key_divider() -> Rgba {
        rgb(0xE4E4E7)
    }

    pub fn white_key_label() -> Rgba {
        rgb(0x71717A)
    }

    pub fn white_key_note() -> Rgba {
        rgb(0xA1A1AA)
    }

    pub fn white_key_label_active() -> Rgba {
        rgb(0x1D4ED8)
    }

    // Black piano keys (clean matte charcoal)
    pub fn black_key_bg() -> Rgba {
        rgb(0x18181B)
    }

    pub fn black_key_hover() -> Rgba {
        rgb(0x27272A)
    }

    pub fn black_key_active() -> Rgba {
        rgb(0x3B82F6)
    }

    pub fn black_key_border() -> Rgba {
        rgb(0x2E2E33)
    }

    pub fn black_key_label() -> Rgba {
        rgb(0x71717A)
    }

    pub fn black_key_label_active() -> Rgba {
        rgb(0xFFFFFF)
    }

    // Subtle, tasteful SATB voice indicators (used only when Choir is selected)
    pub fn choir_part_color(part: ChoirPart) -> Rgba {
        match part {
            ChoirPart::Soprano => rgb(0x60A5FA), // clear sky blue
            ChoirPart::Alto => rgb(0xA78BFA),    // muted violet
            ChoirPart::Tenor => rgb(0x34D399),   // soft sage
            ChoirPart::Bass => rgb(0xFBBF24),    // warm amber
        }
    }

    pub fn choir_part_soft(part: ChoirPart) -> Rgba {
        match part {
            ChoirPart::Soprano => rgba(0x60A5FA24),
            ChoirPart::Alto => rgba(0xA78BFA24),
            ChoirPart::Tenor => rgba(0x34D39924),
            ChoirPart::Bass => rgba(0xFBBF2424),
        }
    }

    // Minimal functional depth for raised black keys only
    pub fn shadow_black_key() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.45).into(),
            offset: point(px(0.0), px(3.0)),
            blur_radius: px(4.0),
            spread_radius: px(0.0),
            inset: false,
        }]
    }
}

/// Shared layout geometry so Chords, Choir, and Keybed align to one clean grid.
pub struct KeybedMetrics;

impl KeybedMetrics {
    pub const WHITE_KEY_WIDTH: f32 = 46.0;
    pub const WHITE_KEY_HEIGHT: f32 = 212.0;
    pub const BLACK_KEY_WIDTH: f32 = 28.0;
    pub const BLACK_KEY_HEIGHT: f32 = 132.0;
    pub const FRAME_PADDING: f32 = 10.0;
    /// Aligned column width matching 22 white keys (1012px) + 20px frame padding.
    pub const CONTENT_WIDTH: f32 = 22.0 * Self::WHITE_KEY_WIDTH + 2.0 * Self::FRAME_PADDING;

    pub fn total_width(white_key_count: usize) -> Pixels {
        px(white_key_count as f32 * Self::WHITE_KEY_WIDTH)
    }
}

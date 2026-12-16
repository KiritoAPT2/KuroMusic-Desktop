// the app's colours and measurements in one place, so every screen uses the same numbers

// the whole palette is here even where nothing native uses a colour yet
#![allow(dead_code)]

use crate::gfx::{Color, TextStyle, Weight};

pub const BG: Color = Color::BLACK;
pub const PANEL: Color = Color::hex(0x060608);
pub const SURFACE: Color = Color::hex(0x0c0c10);
pub const SURFACE_HOVER: Color = Color::hex(0x14141b);
pub const PILL_ACTIVE: Color = Color::hex(0x1d1d26);
pub const SWITCH_ON: Color = Color::hex(0x20202b);
pub const BORDER_SUBTLE: Color = Color::WHITE.with_alpha(0.055);
pub const BORDER_GLASS: Color = Color::WHITE.with_alpha(0.08);
pub const TEXT: Color = Color::WHITE;
pub const TEXT_SECONDARY: Color = Color::WHITE.with_alpha(0.64);
pub const TEXT_TERTIARY: Color = Color::WHITE.with_alpha(0.38);
// pastel violet lives on small details only, never on surfaces
pub const ACCENT: Color = Color::hex(0xc4b5fd);
pub const ACCENT_INK: Color = Color::hex(0x140b26);
// transport and primary buttons stay paper white over pure black
pub const PLAY_BG: Color = Color::WHITE;
pub const PLAY_INK: Color = Color::hex(0x09090b);

// css blur(28px) saturate(180%), and 48 is that same blur in android's radius units
pub const GLASS_BLUR: f32 = 48.0;
pub const GLASS_SATURATION: f32 = 1.8;
pub const GLASS_TINT: Color = Color::rgba(6.0 / 255.0, 6.0 / 255.0, 9.0 / 255.0, 0.84);

// 3-pane bento shell measurements (kept for pages that read them)
pub const OUTER_GAP: f32 = 8.0;
pub const PANEL_RADIUS: f32 = 12.0;
pub const RAIL_W_COMPACT: f32 = 60.0;
pub const RAIL_W_EXPANDED: f32 = 216.0;
pub const BOTTOM_BAR_H: f32 = 52.0;
pub const RIGHT_PANE_W: f32 = 340.0;
pub const PAGE_PAD_X: f32 = 24.0;
pub const PAGE_PAD_TOP: f32 = 20.0;
pub const GUTTER: f32 = 32.0;

pub const RAIL_X: f32 = 10.0;
pub const RAIL_W: f32 = 52.0;
pub const CONTENT_X: f32 = 88.0;
pub const CONTENT_X_RAIL_HIDDEN: f32 = 52.0;

// the quick hover and colour fades
pub const HOVER: f32 = 0.16;

// size-aware tracking keeps small Vietnamese diacritics legible while keeping display titles tight
fn default_tracking(size: f32) -> f32 {
    if size <= 14.0 {
        0.0
    } else if size < 22.0 {
        -0.015
    } else {
        -0.035
    }
}

// body text is inter semibold, scaled with size-aware tracking
pub fn font(size: f32, color: Color) -> TextStyle {
    TextStyle::new(size, Weight::SemiBold, color).tracking(default_tracking(size))
}

pub fn bold(size: f32, color: Color) -> TextStyle {
    TextStyle::new(size, Weight::Bold, color).tracking(default_tracking(size))
}

/// Curated accent & Aurora themes matching the Android KuroMusic palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KuroTheme {
    #[default]
    Neon,
    PastelRose,
    PastelMint,
    ElectricCyan,
    ElectricCrimson,
    Gold,
    Mono,
    Custom,
}

impl KuroTheme {
    pub const ALL: [KuroTheme; 8] = [
        Self::Neon,
        Self::PastelRose,
        Self::PastelMint,
        Self::ElectricCyan,
        Self::ElectricCrimson,
        Self::Gold,
        Self::Mono,
        Self::Custom,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Neon => "neon",
            Self::PastelRose => "pastel_rose",
            Self::PastelMint => "pastel_mint",
            Self::ElectricCyan => "electric_cyan",
            Self::ElectricCrimson => "electric_crimson",
            Self::Gold => "gold",
            Self::Mono => "mono",
            Self::Custom => "custom",
        }
    }

    pub fn from_key(key: &str) -> Self {
        Self::ALL.into_iter().find(|t| t.key() == key).unwrap_or(Self::Neon)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Neon => "Kuro Aurora",
            Self::PastelRose => "Pastel Rose",
            Self::PastelMint => "Pastel Mint",
            Self::ElectricCyan => "Cyber Cyan",
            Self::ElectricCrimson => "Neon Crimson",
            Self::Gold => "Midnight Gold",
            Self::Mono => "Monochrome",
            Self::Custom => "Custom",
        }
    }

    /// Primary and secondary accent swatch pair for UI details and previews.
    pub fn palette(self, custom_primary: Color, custom_secondary: Color) -> (Color, Color) {
        match self {
            Self::Neon => (ACCENT, Color::hex(0x8a2be2)),
            Self::PastelRose => (Color::hex(0xf9a8d4), Color::hex(0xf472b6)),
            Self::PastelMint => (Color::hex(0x6ee7b7), Color::hex(0x34d399)),
            Self::ElectricCyan => (Color::hex(0x22d3ee), Color::hex(0x0ea5e9)),
            Self::ElectricCrimson => (Color::hex(0xf43f5e), Color::hex(0xe11d48)),
            Self::Gold => (Color::hex(0xfbbf24), Color::hex(0xd97706)),
            Self::Mono => (Color::hex(0xf4f4f5), Color::hex(0xa1a1aa)),
            Self::Custom => (custom_primary, custom_secondary),
        }
    }

    /// Aurora primary and pure black shadow base for rich saturated glow over OLED #000000.
    pub fn aurora_colors(self, custom_primary: Color, custom_secondary: Color, single_color: bool) -> (Color, Color) {
        let dark_base = Color::BLACK;
        match self {
            Self::Neon => (Color::hex(0x9333ea), dark_base),
            Self::PastelRose => (Color::hex(0xf472b6), dark_base),
            Self::PastelMint => (Color::hex(0x34d399), dark_base),
            Self::ElectricCyan => (Color::hex(0x06b6d4), dark_base),
            Self::ElectricCrimson => (Color::hex(0xf43f5e), dark_base),
            Self::Gold => (Color::hex(0xd97706), dark_base),
            Self::Mono => (Color::hex(0x52525b), dark_base),
            Self::Custom => {
                if single_color {
                    (custom_primary, dark_base)
                } else {
                    (custom_primary, custom_secondary)
                }
            }
        }
    }
}

/// Contrasting ink color over an accent surface.
pub fn ink_for(c: Color) -> Color {
    let luma = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    if luma > 0.50 { PLAY_INK } else { Color::WHITE }
}

/// Boosts muted cover colors in HSV so Dynamic Aurora glows stay vivid over pure #000000.
pub fn boost_dynamic_color(c: Color) -> (Color, Color) {
    let (h, mut s, mut v) = rgb_to_hsv(c);
    if s > 0.08 {
        s = s.clamp(0.76, 0.96);
    }
    v = v.clamp(0.80, 0.98);
    let primary = hsv_to_rgb(h, s, v);
    let secondary = hsv_to_rgb((h + 32.0) % 360.0, s, v);
    (primary, secondary)
}

pub fn rgb_to_hsv(c: Color) -> (f32, f32, f32) {
    let (r, g, b) = (c.r.clamp(0.0, 1.0), c.g.clamp(0.0, 1.0), c.b.clamp(0.0, 1.0));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-5 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) * 60.0
    } else if max == g {
        ((b - r) / d + 2.0) * 60.0
    } else {
        ((r - g) / d + 4.0) * 60.0
    };
    let s = if max < 1e-5 { 0.0 } else { d / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match (h as u32 / 60) % 6 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color::rgba((r1 + m).clamp(0.0, 1.0), (g1 + m).clamp(0.0, 1.0), (b1 + m).clamp(0.0, 1.0), 1.0)
}

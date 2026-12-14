//! Visual identity: palette, fonts, and small UI building blocks.

use bevy::prelude::*;
use bevy::text::FontSize;

// Neon-on-void: bone ink on near-black blue, cyan for interaction, magenta-red for danger,
// gold for rewards, violet for arcane. Matches `gloam_assets::PALETTE`.
pub const BG: Color = Color::srgb(0.039, 0.043, 0.075);
pub const PANEL: Color = Color::srgb(0.063, 0.071, 0.118);
pub const PANEL_HI: Color = Color::srgb(0.105, 0.118, 0.188);
pub const INK: Color = Color::srgb(0.91, 0.894, 0.941);
pub const SHADE: Color = Color::srgb(0.541, 0.565, 0.659);
pub const DIM: Color = Color::srgb(0.29, 0.31, 0.40);
pub const ACCENT: Color = Color::srgb(0.85, 0.16, 0.42);
pub const ACCENT_HI: Color = Color::srgb(1.0, 0.31, 0.53);
pub const GLOW: Color = Color::srgb(0.95, 0.84, 0.36);
pub const CYAN: Color = Color::srgb(0.153, 0.89, 1.0);

/// Design canvas in logical units; `UiScale` maps it to the window.
pub const CANVAS: Vec2 = Vec2::new(880.0, 495.0);

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static TEXT_SCALE: AtomicU32 = AtomicU32::new(0x3F80_0000); // 1.0f32
static READABLE: AtomicBool = AtomicBool::new(false);
static TOUCH_MIN: AtomicU32 = AtomicU32::new(0x4208_0000); // 34.0f32

/// Text size multiplier from the accessibility setting (applied in [`font`]).
pub fn set_text_scale(v: f32) {
    TEXT_SCALE.store(v.clamp(0.8, 1.6).to_bits(), Ordering::Relaxed);
}
pub fn text_scale() -> f32 {
    f32::from_bits(TEXT_SCALE.load(Ordering::Relaxed))
}
/// Use the readable sans font for body text instead of the pixel font.
pub fn set_readable(v: bool) {
    READABLE.store(v, Ordering::Relaxed);
}
pub fn readable() -> bool {
    READABLE.load(Ordering::Relaxed)
}
pub fn set_touch_min(v: f32) {
    TOUCH_MIN.store(v.to_bits(), Ordering::Relaxed);
}
/// Minimum interactive size in canvas units (48 on touch layouts).
pub fn touch() -> f32 {
    f32::from_bits(TOUCH_MIN.load(Ordering::Relaxed))
}

pub const BODY: f32 = 20.0;
pub const SMALL: f32 = 17.0;
pub const HEAD: f32 = 15.0;
pub const TITLE: f32 = 26.0;

#[derive(Resource, Clone)]
pub struct Fonts {
    pub body: Handle<Font>,
    /// Readable sans for long text (Atkinson Hyperlegible, SIL OFL 1.1).
    pub read: Handle<Font>,
    pub head: Handle<Font>,
    pub bold: Handle<Font>,
}

pub fn load_fonts(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let body = fonts.add(Font::from_bytes(
        include_bytes!("../../../assets/fonts/VT323-Regular.ttf").to_vec(),
    ));
    let read = fonts.add(Font::from_bytes(
        include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Regular.ttf").to_vec(),
    ));
    let head = fonts.add(Font::from_bytes(
        include_bytes!("../../../assets/fonts/Silkscreen-Regular.ttf").to_vec(),
    ));
    let bold = fonts.add(Font::from_bytes(
        include_bytes!("../../../assets/fonts/Silkscreen-Bold.ttf").to_vec(),
    ));
    commands.insert_resource(Fonts {
        body,
        read,
        head,
        bold,
    });
}

/// Replace typographic glyphs the pixel fonts may lack.
pub fn sanitize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '→' => out.push_str("->"),
            '−' | '–' => out.push('-'),
            '—' => out.push_str(" - "),
            '×' => out.push('x'),
            '…' => out.push_str("..."),
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '’' | '‘' => out.push('\''),
            '“' | '”' => out.push('"'),
            _ => out.push(c),
        }
    }
    out
}

pub fn font(f: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: f.clone().into(),
        font_size: FontSize::Px(size * text_scale()),
        ..default()
    }
}

/// Body text.
pub fn text(fonts: &Fonts, s: impl AsRef<str>, size: f32, color: Color) -> impl Bundle {
    // The sans font has taller glyphs than the pixel font: shrink slightly to keep the layout.
    let (face, k) = if readable() {
        (&fonts.read, 0.85)
    } else {
        (&fonts.body, 1.0)
    };
    (
        Text::new(sanitize(s.as_ref())),
        font(face, size * k),
        TextColor(color),
    )
}

/// Heading text (Silkscreen caps).
pub fn head(fonts: &Fonts, s: impl AsRef<str>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(sanitize(s.as_ref()).to_uppercase()),
        font(&fonts.head, size),
        TextColor(color),
    )
}

/// Large bold banner text (results, titles).
pub fn banner(fonts: &Fonts, s: impl AsRef<str>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(sanitize(s.as_ref()).to_uppercase()),
        font(&fonts.bold, size),
        TextColor(color),
    )
}

pub fn row() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(6),
        ..default()
    }
}

pub fn col() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BtnKind {
    #[default]
    Normal,
    /// The main call to action.
    Primary,
    /// Risky or hostile actions.
    Danger,
    /// Compact secondary buttons.
    Quiet,
}

/// Visual state for buttons; the hover system restyles based on it.
#[derive(Component, Clone, Copy)]
pub struct Btn {
    pub kind: BtnKind,
    pub enabled: bool,
    pub selected: bool,
}

impl Btn {
    pub fn colors(&self, hovered: bool, pressed: bool) -> (Color, Color, Color) {
        if !self.enabled {
            return (PANEL, DIM, DIM);
        }
        let (bg, border, fg) = match self.kind {
            BtnKind::Primary => (Color::srgb(0.05, 0.19, 0.25), CYAN, INK),
            BtnKind::Danger => (Color::srgb(0.22, 0.05, 0.12), ACCENT, INK),
            BtnKind::Quiet => (PANEL, DIM, SHADE),
            BtnKind::Normal => (PANEL_HI, SHADE, INK),
        };
        let bg = if self.selected {
            Color::srgb(0.16, 0.14, 0.30)
        } else {
            bg
        };
        let border = if self.selected { GLOW } else { border };
        match (pressed, hovered) {
            (true, _) => (CYAN, CYAN, BG),
            (_, true) => (bg.mix(&CYAN, 0.18), CYAN, INK),
            _ => (bg, border, fg),
        }
    }
}

/// Muted colours for status tags that are always paired with a text label.
pub const OK: Color = Color::srgb(0.35, 0.85, 0.55);

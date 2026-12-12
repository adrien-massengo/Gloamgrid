//! Procedurally authored assets: neon pixel art and synthesized audio.
//!
//! Pure Rust with no engine dependency so assets are reproducible, unit-testable and fast to
//! iterate on. The Bevy front-end converts [`Bitmap`]s to textures and WAV bytes to audio.

pub mod audio;
pub mod sprites;

/// The shared 16-colour palette (RGBA). Index 0 is transparent.
/// 1 bone · 2 steel · 3 shade · 4 void · 5 cyan · 6 magenta · 7 acid · 8 amber · 9 alarm red ·
/// 10 violet · 11 deep violet · 12 rust · 13 deep teal · 14 skin · 15 gold.
pub const PALETTE: [[u8; 4]; 16] = [
    [0, 0, 0, 0],
    [232, 228, 240, 255],
    [138, 144, 168, 255],
    [58, 61, 82, 255],
    [20, 21, 31, 255],
    [39, 227, 255, 255],
    [255, 47, 160, 255],
    [141, 255, 58, 255],
    [255, 176, 46, 255],
    [255, 59, 74, 255],
    [154, 92, 255, 255],
    [74, 44, 138, 255],
    [168, 83, 42, 255],
    [15, 107, 120, 255],
    [217, 160, 122, 255],
    [242, 214, 92, 255],
];

/// Palette index constants for readable drawing code.
pub mod pal {
    pub const CLEAR: u8 = 0;
    pub const BONE: u8 = 1;
    pub const STEEL: u8 = 2;
    pub const SHADE: u8 = 3;
    pub const VOID: u8 = 4;
    pub const CYAN: u8 = 5;
    pub const MAGENTA: u8 = 6;
    pub const ACID: u8 = 7;
    pub const AMBER: u8 = 8;
    pub const RED: u8 = 9;
    pub const VIOLET: u8 = 10;
    pub const DEEP: u8 = 11;
    pub const RUST: u8 = 12;
    pub const TEAL: u8 = 13;
    pub const SKIN: u8 = 14;
    pub const GOLD: u8 = 15;
}

/// Palette index per pixel (see [`PALETTE`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bitmap {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

impl Bitmap {
    pub fn new(w: u32, h: u32) -> Self {
        Bitmap {
            w,
            h,
            px: vec![0; (w * h) as usize],
        }
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            0
        } else {
            self.px[(y as u32 * self.w + x as u32) as usize]
        }
    }
    pub fn set(&mut self, x: i32, y: i32, v: u8) {
        if x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32 {
            let i = (y as u32 * self.w + x as u32) as usize;
            self.px[i] = v.min(15);
        }
    }
    /// Number of non-transparent pixels.
    pub fn filled(&self) -> usize {
        self.px.iter().filter(|p| **p != 0).count()
    }
    /// RGBA bytes.
    pub fn to_rgba(&self) -> Vec<u8> {
        self.px
            .iter()
            .flat_map(|p| PALETTE[(*p as usize).min(15)])
            .collect()
    }
}

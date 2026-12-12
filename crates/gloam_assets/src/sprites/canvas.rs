//! Drawing toolkit: shape painters, fills (solid / Bayer dither / lit ramp), outlines, chains.
//! Colours are palette indices (see `crate::pal`). `NONE` (255) means "no outline".
#![allow(dead_code)]
use crate::Bitmap;

pub const NONE: u8 = 255;
const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

pub fn bay(x: i32, y: i32) -> i32 {
    BAYER[(y & 3) as usize][(x & 3) as usize]
}
pub fn hash(a: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B1);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA77);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE3D);
    x ^ (x >> 16)
}
pub fn hash2(x: i32, y: i32, s: u32) -> u32 {
    hash(
        (x as u32).wrapping_mul(73_856_093)
            ^ (y as u32).wrapping_mul(19_349_663)
            ^ s.wrapping_mul(83_492_791),
    )
}
pub fn hash_str(s: &str) -> u32 {
    s.bytes().fold(2_166_136_261u32, |h, b| {
        (h ^ b as u32).wrapping_mul(16_777_619)
    })
}

pub fn s(c: u8) -> impl Fn(i32, i32) -> u8 + Copy {
    move |_, _| c
}
/// Bayer dither between `a` (fraction lvl/16) and `b`.
pub fn dth(a: u8, b: u8, lvl: i32) -> impl Fn(i32, i32) -> u8 + Copy {
    move |x, y| if bay(x, y) < lvl { a } else { b }
}
/// Lit ramp: brightest (ramp[2]) near (lx,ly), fading over radius r to ramp[0].
pub fn lit(lx: f32, ly: f32, r: f32, ramp: [u8; 3]) -> impl Fn(i32, i32) -> u8 + Copy {
    move |x, y| {
        let d = ((x as f32 - lx).powi(2) + (y as f32 - ly).powi(2)).sqrt();
        let sv = ((1.0 - d / r) * 2.0).clamp(0.0, 2.0);
        let i = (sv.floor() as usize).min(1);
        let fr = sv - i as f32;
        let up = (fr * 16.0) as i32 > bay(x, y);
        ramp[i + up as usize]
    }
}
/// Ramps are [shadow, mid, light]. A few ready-made ones:
pub const STEEL_RAMP: [u8; 3] = [3, 2, 1];
pub const CYAN_RAMP: [u8; 3] = [13, 5, 1];
pub const MAGENTA_RAMP: [u8; 3] = [11, 6, 1];
pub const VIOLET_RAMP: [u8; 3] = [11, 10, 1];
pub const RUST_RAMP: [u8; 3] = [3, 12, 8];
pub const FLESH_RAMP: [u8; 3] = [12, 14, 1];
pub const ACID_RAMP: [u8; 3] = [13, 7, 1];
pub const GOLD_RAMP: [u8; 3] = [12, 15, 1];
pub const DARK: [u8; 3] = STEEL_RAMP;
pub const PALE: [u8; 3] = [2, 1, 1];
pub const MID: [u8; 3] = [4, 3, 2];

pub struct Cv {
    pub b: Bitmap,
}

impl Cv {
    pub fn new(w: u32, h: u32) -> Self {
        Cv {
            b: Bitmap::new(w, h),
        }
    }
    pub fn px(&mut self, x: i32, y: i32, c: u8) {
        self.b.set(x, y, c);
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        self.b.get(x, y)
    }
    pub fn shape(&mut self, ins: &dyn Fn(f32, f32) -> bool, f: &dyn Fn(i32, i32) -> u8, oc: u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = (x as f32, y as f32);
                if ins(fx, fy) {
                    self.b.set(x, y, f(x, y));
                } else if oc != NONE
                    && (ins(fx - 1.0, fy)
                        || ins(fx + 1.0, fy)
                        || ins(fx, fy - 1.0)
                        || ins(fx, fy + 1.0))
                {
                    self.b.set(x, y, oc);
                }
            }
        }
    }
    pub fn ell(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, f: &dyn Fn(i32, i32) -> u8, oc: u8) {
        self.shape(
            &move |x, y| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0,
            f,
            oc,
        );
    }
    /// Shaded ball with outline.
    pub fn ballr(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, ramp: [u8; 3], oc: u8) {
        let r = rx.max(ry) * 1.7;
        self.ell(
            cx,
            cy,
            rx,
            ry,
            &lit(cx - rx * 0.45, cy - ry * 0.5, r, ramp),
            oc,
        );
    }
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, oc: u8) {
        self.ballr(cx, cy, rx, ry, DARK, oc);
    }
    pub fn pball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, oc: u8) {
        self.ballr(cx, cy, rx, ry, PALE, oc);
    }
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, f: &dyn Fn(i32, i32) -> u8, oc: u8) {
        self.shape(
            &move |x, y| x >= x0 - 0.5 && x <= x1 + 0.5 && y >= y0 - 0.5 && y <= y1 + 0.5,
            f,
            oc,
        );
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], f: &dyn Fn(i32, i32) -> u8, oc: u8) {
        let p = pts.to_vec();
        self.shape(&move |x, y| inpoly(&p, x, y), f, oc);
    }
    /// Variable-radius chain of capsules, outlined as one blob.
    pub fn chain(&mut self, pts: &[(f32, f32, f32)], f: &dyn Fn(i32, i32) -> u8, oc: u8) {
        let p = pts.to_vec();
        let p2 = p.clone();
        let test = move |pad: f32, p: &Vec<(f32, f32, f32)>, x: f32, y: f32| -> bool {
            if p.len() == 1 {
                return (x - p[0].0).hypot(y - p[0].1) <= p[0].2 + pad;
            }
            for w in p.windows(2) {
                let (ax, ay, ar) = w[0];
                let (bx, by, br) = w[1];
                let (dx, dy) = (bx - ax, by - ay);
                let l2 = (dx * dx + dy * dy).max(0.0001);
                let t = (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0);
                let d = (x - (ax + dx * t)).hypot(y - (ay + dy * t));
                if d <= ar + (br - ar) * t + pad {
                    return true;
                }
            }
            false
        };
        if oc != NONE {
            self.shape(&move |x, y| test(1.0, &p, x, y), &s(oc), NONE);
        }
        self.shape(&move |x, y| test(0.0, &p2, x, y), f, NONE);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn seg(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        r: f32,
        f: &dyn Fn(i32, i32) -> u8,
        oc: u8,
    ) {
        self.chain(&[(x0, y0, r), (x1, y1, r)], f, oc);
    }
    /// 1px line.
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u8) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) * 2.0).ceil().max(1.0) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.b.set(
                (x0 + (x1 - x0) * t).round() as i32,
                (y0 + (y1 - y0) * t).round() as i32,
                c,
            );
        }
    }
    pub fn hline(&mut self, x0: i32, x1: i32, y: i32, c: u8) {
        for x in x0..=x1 {
            self.b.set(x, y, c);
        }
    }
    pub fn vline(&mut self, x: i32, y0: i32, y1: i32, c: u8) {
        for y in y0..=y1 {
            self.b.set(x, y, c);
        }
    }
    pub fn box_(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
        self.hline(x0, x1, y0, c);
        self.hline(x0, x1, y1, c);
        self.vline(x0, y0, y1, c);
        self.vline(x1, y0, y1, c);
    }
    /// Scatter `col` on existing non-transparent pixels (optionally only where current == `on`).
    pub fn tex(&mut self, col: u8, dens: u32, seed: u32, on: u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        for y in 0..h {
            for x in 0..w {
                let v = self.b.get(x, y);
                if v != 0 && (on == NONE || v == on) && hash2(x, y, seed) % 100 < dens {
                    self.b.set(x, y, col);
                }
            }
        }
    }
    /// Replace the outermost ring of non-transparent pixels with `c`.
    pub fn rim(&mut self, c: u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        let snap = self.b.clone();
        for y in 0..h {
            for x in 0..w {
                if snap.get(x, y) != 0
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(dx, dy)| snap.get(x + dx, y + dy) == 0)
                {
                    self.b.set(x, y, c);
                }
            }
        }
    }
    /// Copy the left half onto the right half (mirror), left wins when non-transparent.
    pub fn mirror(&mut self) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        for y in 0..h {
            for x in 0..w / 2 {
                let v = self.b.get(x, y);
                if v != 0 {
                    self.b.set(w - 1 - x, y, v);
                }
            }
        }
    }
    /// Shift rows [y0,y1) horizontally by dx (glitch).
    pub fn shift_rows(&mut self, y0: i32, y1: i32, dx: i32) {
        let w = self.b.w as i32;
        for y in y0..y1 {
            let row: Vec<u8> = (0..w).map(|x| self.b.get(x, y)).collect();
            for x in 0..w {
                let sx = x - dx;
                self.b.set(
                    x,
                    y,
                    if (0..w).contains(&sx) {
                        row[sx as usize]
                    } else {
                        0
                    },
                );
            }
        }
    }
    /// Paste another bitmap (non-transparent pixels) at offset.
    pub fn paste(&mut self, o: &Bitmap, ox: i32, oy: i32) {
        for y in 0..o.h as i32 {
            for x in 0..o.w as i32 {
                let v = o.get(x, y);
                if v != 0 {
                    self.b.set(x + ox, y + oy, v);
                }
            }
        }
    }
    pub fn done(self) -> Bitmap {
        self.b
    }
}

fn inpoly(p: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let n = p.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = p[i];
        let (xj, yj) = p[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Parse an ASCII template: '.' or ' ' = transparent, '0'..'9','a'..'f' = palette index.
pub fn ascii(rows: &[&str]) -> Bitmap {
    let h = rows.len() as u32;
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u32;
    let mut b = Bitmap::new(w, h);
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.chars().enumerate() {
            let v = ch.to_digit(16).map(|d| d as u8).unwrap_or(0);
            b.set(x as i32, y as i32, v);
        }
    }
    b
}

impl Cv {
    /// Add a 1-px outer halo of colour `c` around every non-transparent pixel (neon glow).
    pub fn halo(&mut self, c: u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        let snap = self.b.clone();
        for y in 0..h {
            for x in 0..w {
                if snap.get(x, y) == 0
                    && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|&(dx, dy)| snap.get(x + dx, y + dy) != 0)
                {
                    self.b.set(x, y, c);
                }
            }
        }
    }
    /// Darken every `n`th row of non-transparent pixels to `c` (scanline look).
    pub fn scanlines(&mut self, n: i32, c: u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        for y in (0..h).filter(|y| y % n == n - 1) {
            for x in 0..w {
                if self.b.get(x, y) != 0 {
                    self.b.set(x, y, c);
                }
            }
        }
    }
    /// Fill every transparent pixel inside the canvas with `f`.
    pub fn backdrop(&mut self, f: &dyn Fn(i32, i32) -> u8) {
        let (w, h) = (self.b.w as i32, self.b.h as i32);
        for y in 0..h {
            for x in 0..w {
                if self.b.get(x, y) == 0 {
                    self.b.set(x, y, f(x, y));
                }
            }
        }
    }
    /// Replace colour `from` with `to`.
    pub fn recolor(&mut self, from: u8, to: u8) {
        for p in self.b.px.iter_mut() {
            if *p == from {
                *p = to;
            }
        }
    }
    /// Vertical gradient between two palette colours using a Bayer dither.
    pub fn vgrad(a: u8, b: u8, h: i32) -> impl Fn(i32, i32) -> u8 + Copy {
        move |x, y| {
            let lvl = (y * 16 / h.max(1)).clamp(0, 15);
            if bay(x, y) < lvl { b } else { a }
        }
    }
}

/// Temporary stand-in art: a coloured, dithered blob. Replaced by real generators per module.
pub fn placeholder(w: u32, h: u32, seed: u32) -> Bitmap {
    let mut cv = Cv::new(w, h);
    let col = [5u8, 6, 7, 8, 10, 9][(hash(seed) % 6) as usize];
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    cv.ell(cx, cy, cx * 0.7, cy * 0.7, &dth(col, 3, 6), 4);
    cv.done()
}

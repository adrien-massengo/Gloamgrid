#![allow(clippy::if_same_then_else)]
//! World art: sector floor tiles, bulkhead doors, the UI frame, the title wordmark, sector
//! backdrops, the title-screen illustration and the application icon.
//!
//! Everything is drawn in code from palette primitives. Noise comes from the shared integer hash,
//! so every output is deterministic and identical across runs and platforms.
use super::canvas::{Cv, ascii, bay, hash, hash2};
use crate::Bitmap;
use crate::pal::*;

/// Accent colour per sector: doorway posts, lift pad and lamps.
const ACCENT: [u8; 5] = [CYAN, AMBER, ACID, GOLD, MAGENTA];
/// Doorway span through a wall, in pixels. Identical on every edge so neighbouring tiles line up.
const OPEN_LO: i32 = 20;
const OPEN_HI: i32 = 44; // exclusive
/// Room wall thickness.
const BAND: i32 = 6;
const TILE: i32 = 64;

fn fill_with(cv: &mut Cv, f: impl Fn(i32, i32) -> u8) {
    let (w, h) = (cv.b.w as i32, cv.b.h as i32);
    for y in 0..h {
        for x in 0..w {
            cv.b.set(x, y, f(x, y));
        }
    }
}

/// Deterministic pseudo-random value for a salt.
fn hv(v: u32, salt: u32) -> u32 {
    hash(v.wrapping_mul(0x27D4_EB2F) ^ salt.wrapping_mul(0x1656_67B1))
}
fn pick(v: u32, salt: u32, n: u32) -> i32 {
    (hv(v, salt) % n) as i32
}
fn dist(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    (ax - bx).hypot(ay - by)
}

/// Soft dithered light: `c` fades out over radius `r` from (cx, cy).
fn glow(cv: &mut Cv, cx: f32, cy: f32, r: f32, c: u8) {
    let (x0, x1) = ((cx - r).floor() as i32, (cx + r).ceil() as i32);
    let (y0, y1) = ((cy - r).floor() as i32, (cy + r).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = dist(x as f32, y as f32, cx, cy);
            if d < r && bay(x, y) < ((1.0 - d / r) * 16.0) as i32 {
                cv.px(x, y, c);
            }
        }
    }
}

/// Silhouette skyline: towers of random width/height from `seed`, lit windows on `lights`.
#[allow(clippy::too_many_arguments)]
fn skyline(
    cv: &mut Cv,
    seed: u32,
    base: i32,
    hmin: i32,
    hmax: i32,
    body: u8,
    lights: &[u8],
    wmin: i32,
    wmax: i32,
) {
    let (w, h) = (cv.b.w as i32, cv.b.h as i32);
    let mut x = -2;
    let mut k = 0u32;
    while x < w {
        let bw = wmin + pick(seed, k * 4, (wmax - wmin + 1) as u32);
        let hh = hmin + pick(seed, k * 4 + 1, (hmax - hmin + 1) as u32);
        let top = base - hh;
        for y in top..h {
            for xx in x..x + bw {
                cv.px(xx, y, body);
            }
        }
        if pick(seed, k * 4 + 2, 3) == 0 {
            cv.vline(x + bw / 2, top - 4, top, body);
        }
        for y in (top + 3..base).step_by(4) {
            for xx in (x + 1..x + bw - 1).step_by(3) {
                let hs = hash2(xx, y, seed);
                if hs.is_multiple_of(4) {
                    cv.px(xx, y, lights[(hs / 4) as usize % lights.len()]);
                }
            }
        }
        x += bw;
        k += 1;
    }
}

// ---------------------------------------------------------------------------------------------
// Tiles
// ---------------------------------------------------------------------------------------------

/// Floor mask for rooms and the entrance: a walled box with a doorway gap per true exit.
fn room_floor(x: i32, y: i32, e: [bool; 4]) -> bool {
    let within = |a: i32| (OPEN_LO..OPEN_HI).contains(&a);
    let inner = (BAND..TILE - BAND).contains(&x) && (BAND..TILE - BAND).contains(&y);
    inner
        || (e[0] && y < BAND && within(x))
        || (e[2] && y >= TILE - BAND && within(x))
        || (e[3] && x < BAND && within(y))
        || (e[1] && x >= TILE - BAND && within(y))
}

/// Floor mask for corridors: a 24px central square plus a 24px arm towards each true exit.
fn corridor_floor(x: i32, y: i32, e: [bool; 4]) -> bool {
    let within = |a: i32| (OPEN_LO..OPEN_HI).contains(&a);
    (within(x) && within(y))
        || (e[0] && y < OPEN_LO && within(x))
        || (e[2] && y >= OPEN_HI && within(x))
        || (e[1] && x >= OPEN_HI && within(y))
        || (e[3] && x < OPEN_LO && within(y))
}

/// 1 when a 4-neighbour is floor (rim), 2 when floor is two steps away (shadow), else 0.
fn wall_dist(fl: &dyn Fn(i32, i32) -> bool, x: i32, y: i32) -> u8 {
    let mut d = 0;
    for dy in -2..=2i32 {
        for dx in -2..=2i32 {
            let m = dx.abs() + dy.abs();
            if (1..=2).contains(&m) && fl(x + dx, y + dy) {
                if m == 1 {
                    return 1;
                }
                d = 2;
            }
        }
    }
    d
}

/// Wall-post pixels framing each open doorway (drawn only where the pixel is wall).
fn door_posts(e: [bool; 4]) -> Vec<(i32, i32)> {
    let cols = [OPEN_LO - 2, OPEN_LO - 1, OPEN_HI, OPEN_HI + 1];
    let mut v = Vec::new();
    for (d, open) in e.iter().enumerate() {
        if !open {
            continue;
        }
        for k in 0..4 {
            for &p in &cols {
                v.push(match d {
                    0 => (p, k),
                    1 => (TILE - 1 - k, p),
                    2 => (p, TILE - 1 - k),
                    _ => (k, p),
                });
            }
        }
    }
    v
}

fn lift_pad(out: &mut Bitmap, t: u8) {
    let acc = ACCENT[t as usize];
    for y in 22..=41 {
        for x in 22..=41 {
            let ring = x == 22 || x == 41 || y == 22 || y == 41;
            let hazard = x <= 24 || x >= 39 || y <= 24 || y >= 39;
            let c = if ring {
                acc
            } else if hazard {
                if ((x + y) / 2) % 2 == 0 { acc } else { SHADE }
            } else {
                VOID
            };
            out.set(x, y, c);
        }
    }
    // Descending stair marker.
    for i in 0..6 {
        let yy = 27 + i * 2;
        let c = if i == 0 { BONE } else { STEEL };
        for x in 27..=36 {
            out.set(x, yy, c);
        }
    }
}

const RUNE_A: [&str; 5] = ["..f..", ".f.f.", "fffff", ".f.f.", "..f.."];
const RUNE_B: [&str; 5] = ["fffff", "f...f", "f.f.f", "f...f", "fffff"];
const RUNE_C: [&str; 5] = ["..f..", "..f..", "fffff", "..f..", ".f.f."];

/// Floor art for one sector variant, painted over the full 64x64 square (walls cover the rest).
fn floor_art(t: u8, v: u32) -> Bitmap {
    let mut cv = Cv::new(TILE as u32, TILE as u32);
    match t {
        0 => sump_floor(&mut cv, v),
        1 => foundry_floor(&mut cv, v),
        2 => archive_floor(&mut cv, v),
        3 => cathedral_floor(&mut cv, v),
        _ => heartwell_floor(&mut cv, v),
    }
    cv.done()
}

/// Sump Terraces: wet concrete slabs, teal standing water, rusted pipes and sodium lamp pools.
fn sump_floor(cv: &mut Cv, v: u32) {
    fill_with(cv, |x, y| {
        if x % 16 == 0 || y % 16 == 0 {
            return VOID;
        }
        match hash2(x, y, 11) % 100 {
            0..=4 => STEEL,
            95..=99 => VOID,
            _ => SHADE,
        }
    });
    if v.is_multiple_of(2) {
        let (lx, ly) = (16.0 + pick(v, 1, 32) as f32, 16.0 + pick(v, 2, 32) as f32);
        for y in 0..TILE {
            for x in 0..TILE {
                let d = dist(x as f32, y as f32, lx, ly);
                if d < 2.5 {
                    cv.px(x, y, AMBER);
                } else if d < 11.0 && (bay(x, y) as f32) < (1.0 - d / 11.0) * 16.0 {
                    cv.px(x, y, RUST);
                }
            }
        }
    }
    if v % 3 == 1 {
        let py = 28 + pick(v, 3, 24);
        for x in 0..TILE {
            cv.px(x, py, STEEL);
            cv.px(x, py + 1, STEEL);
            cv.px(x, py + 2, VOID);
            if x % 12 == 0 {
                cv.px(x, py, BONE);
            }
        }
    }
    for k in 0..2u32 {
        let cx = 10.0 + pick(v, 10 + k, 44) as f32;
        let cy = 10.0 + pick(v, 20 + k, 44) as f32;
        let r = 6.0 + pick(v, 30 + k, 5) as f32;
        for y in 0..TILE {
            for x in 0..TILE {
                let d = dist(x as f32, y as f32, cx, cy) + (hash2(x, y, 13) % 3) as f32 * 0.35;
                if d < r {
                    let c = if d > r - 1.4 {
                        STEEL
                    } else if hash2(x, y, 17).is_multiple_of(9) {
                        CYAN
                    } else {
                        TEAL
                    };
                    cv.px(x, y, c);
                }
            }
        }
    }
}

/// Foundry Veins: riveted rust plates, a conveyor track and glowing ember cracks.
fn foundry_floor(cv: &mut Cv, v: u32) {
    fill_with(cv, |x, y| {
        let (px, py) = (x % 16, y % 16);
        if px == 0 || py == 0 {
            return VOID;
        }
        if px == 15 || py == 15 {
            return SHADE;
        }
        match hash2(x, y, 21) % 100 {
            0..=5 => SHADE,
            96..=99 => STEEL,
            _ => RUST,
        }
    });
    if v.is_multiple_of(2) {
        for y in 0..TILE {
            for x in 40..=45 {
                let c = if x == 40 || x == 45 || y % 4 == 0 {
                    STEEL
                } else {
                    SHADE
                };
                cv.px(x, y, c);
            }
        }
        let off = v as i32 % 8;
        for k in 0..8 {
            let yy = k * 8 + off;
            for x in 42..=44 {
                cv.px(x, yy, AMBER);
            }
            cv.px(43, yy + 1, AMBER);
        }
    }
    for k in 0..3u32 {
        let mut x = pick(v, 50 + k * 5, 64) as f32;
        let mut y = pick(v, 51 + k * 5, 64) as f32;
        let mut dir = hv(v, 52 + k * 5) % 4;
        for i in 0..22u32 {
            let r = hv(v, 100 + k * 40 + i) % 10;
            let (dx, dy) = match dir % 4 {
                0 => (1.0f32, 0.0f32),
                1 => (0.0, 1.0),
                2 => (-1.0, 0.0),
                _ => (0.0, -1.0),
            };
            let (nx, ny) = (x + dx * 2.0, y + dy * 2.0);
            cv.line(x, y, nx, ny, AMBER);
            if r < 3 {
                dir += 1;
            } else if r < 5 {
                dir += 3;
            }
            x = nx;
            y = ny;
            if !(0.0..TILE as f32).contains(&x) || !(0.0..TILE as f32).contains(&y) {
                break;
            }
            if r == 9 {
                cv.px(x as i32, y as i32, RED);
            }
        }
    }
}

/// Archive Annex: cold panel floor with pale bevels, ACID data conduits and scan-darkened rows.
fn archive_floor(cv: &mut Cv, v: u32) {
    fill_with(cv, |x, y| {
        let (px, py) = (x % 16, y % 16);
        if px == 0 || py == 0 {
            return SHADE;
        }
        if px == 1 {
            return BONE;
        }
        match hash2(x, y, 31) % 100 {
            0..=3 => SHADE,
            97..=99 => BONE,
            _ => STEEL,
        }
    });
    for y in 0..TILE {
        for x in 0..TILE {
            if y % 4 == 3 && cv.get(x, y) == STEEL && bay(x, y) < 8 {
                cv.px(x, y, SHADE);
            }
        }
    }
    let off = (v % 8) as i32;
    for (k, yy) in [8, 40].into_iter().enumerate() {
        if (v >> k) & 1 == 1 {
            for x in 0..TILE {
                cv.px(x, yy, ACID);
                if (x + off) % 8 == 0 {
                    cv.px(x, yy, BONE);
                }
            }
        }
    }
    for (k, xx) in [8, 40].into_iter().enumerate() {
        if (v >> (k + 2)) & 1 == 1 {
            for y in 0..TILE {
                cv.px(xx, y, ACID);
                if (y + off) % 8 == 0 {
                    cv.px(xx, y, BONE);
                }
            }
        }
    }
    for k in 0..3u32 {
        let (tx, ty) = (pick(v, 60 + k, 52), pick(v, 70 + k, 52));
        for dy in 0..3 {
            for dx in 0..4 {
                cv.px(tx + dx, ty + dy, TEAL);
            }
        }
        cv.px(tx + 1, ty + 1, ACID);
    }
}

/// Lattice Cathedral: dark violet flagstones with gold inlaid runes and floating glints.
fn cathedral_floor(cv: &mut Cv, v: u32) {
    fill_with(cv, |x, y| {
        let (px, py) = (x % 16, y % 16);
        if px == 0 || py == 0 {
            return DEEP;
        }
        if (px < 2 || py < 2) && bay(x, y) < 8 {
            return DEEP;
        }
        if hash2(x, y, 41).is_multiple_of(180) {
            return BONE;
        }
        VOID
    });
    for fy in 0..4i32 {
        for fx in 0..4i32 {
            let k = (fy * 4 + fx) as u32;
            if hv(v, 70 + k).is_multiple_of(5) {
                let rune = match hv(v, 90 + k) % 3 {
                    0 => RUNE_A,
                    1 => RUNE_B,
                    _ => RUNE_C,
                };
                cv.paste(&ascii(&rune), fx * 16 + 5, fy * 16 + 5);
            }
        }
    }
}

/// Heartwell: black ground with magenta organic veins and pulsing mechanical nodes.
fn heartwell_floor(cv: &mut Cv, v: u32) {
    let o1 = (v % 97) as f32 * 0.37;
    let o2 = (v % 89) as f32 * 0.29;
    fill_with(cv, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let s = ((fx * 0.21 + fy * 0.13 + o1).sin() + (fy * 0.19 - fx * 0.17 + o2).cos()).abs();
        if s < 0.10 {
            MAGENTA
        } else if s < 0.22 {
            DEEP
        } else if hash2(x, y, 51).is_multiple_of(60) {
            DEEP
        } else {
            VOID
        }
    });
    for gy in 0..4i32 {
        for gx in 0..4i32 {
            let k = (gy * 4 + gx) as u32;
            if !hv(v, 200 + k).is_multiple_of(3) {
                continue;
            }
            let cx = gx * 16 + 8 + pick(v, 210 + k, 5) - 2;
            let cy = gy * 16 + 8 + pick(v, 220 + k, 5) - 2;
            for dy in -5..=5i32 {
                for dx in -5..=5i32 {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    let c = if d <= 1.3 {
                        BONE
                    } else if d <= 2.6 {
                        MAGENTA
                    } else if d <= 4.0 {
                        DEEP
                    } else {
                        continue;
                    };
                    cv.px(cx + dx, cy + dy, c);
                }
            }
        }
    }
}

/// Wall colours per sector: `d` is the distance to floor (1 = rim, 2 = shadow, 0 = body).
fn wall_px(t: u8, x: i32, y: i32, d: u8, v: u32) -> u8 {
    let speck = hash2(x, y, 300 + v % 7) % 100;
    let seam = x % 16 == 0 || y % 16 == 0;
    match t {
        0 => match d {
            1 => STEEL,
            2 => VOID,
            _ if seam => VOID,
            _ if speck < 4 => TEAL,
            _ => SHADE,
        },
        1 => match d {
            1 => {
                if bay(x, y) < 8 {
                    AMBER
                } else {
                    RUST
                }
            }
            2 => VOID,
            _ if seam => VOID,
            _ if x % 16 == 8 && y % 16 == 8 => STEEL,
            _ => SHADE,
        },
        2 => match d {
            1 => ACID,
            2 => TEAL,
            _ if seam => VOID,
            _ if speck < 1 => ACID,
            _ => SHADE,
        },
        3 => match d {
            1 => GOLD,
            2 => VOID,
            _ if seam => VOID,
            _ if speck < 3 => VIOLET,
            _ => DEEP,
        },
        _ => match d {
            1 => MAGENTA,
            2 => DEEP,
            _ if speck < 8 => DEEP,
            _ => VOID,
        },
    }
}

/// One 64x64 floor tile.
///
/// `theme` 0..5 = sector 1..5, `kind` 0 = entrance (lift pad), 1 = room, 2 = corridor.
/// `exits` = [N, E, S, W]: a true exit is an open doorway centred on that edge (24px wide).
/// `variant` selects deterministic decoration (cracks, pools, glyphs, debris).
pub fn tile(theme: u8, kind: u8, exits: [bool; 4], variant: u32) -> Bitmap {
    let t = theme.min(4);
    let floor = floor_art(t, variant);
    let mut inside = vec![false; (TILE * TILE) as usize];
    for y in 0..TILE {
        for x in 0..TILE {
            let f = if kind == 2 {
                corridor_floor(x, y, exits)
            } else {
                room_floor(x, y, exits)
            };
            inside[(y * TILE + x) as usize] = f;
        }
    }
    let is_floor = |x: i32, y: i32| {
        (0..TILE).contains(&x) && (0..TILE).contains(&y) && inside[(y * TILE + x) as usize]
    };
    let mut out = Bitmap::new(TILE as u32, TILE as u32);
    for y in 0..TILE {
        for x in 0..TILE {
            let c = if is_floor(x, y) {
                floor.get(x, y)
            } else {
                wall_px(t, x, y, wall_dist(&is_floor, x, y), variant)
            };
            out.set(x, y, c);
        }
    }
    for (x, y) in door_posts(exits) {
        if !is_floor(x, y) {
            out.set(x, y, ACCENT[t as usize]);
        }
    }
    if kind == 0 {
        lift_pad(&mut out, t);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Doors, frame, title
// ---------------------------------------------------------------------------------------------

/// 16x16 bulkhead door. Locked: red lamp and a red lock bar. Unlocked: cyan lamp and an open seam.
pub fn door(locked: bool) -> Bitmap {
    let mut b = Bitmap::new(16, 16);
    let lamp = if locked { RED } else { CYAN };
    for y in 0..16i32 {
        for x in 0..16i32 {
            if (x == 0 || x == 15) && (y == 0 || y == 15) {
                continue;
            }
            let edge = x == 0 || x == 15 || y == 0 || y == 15;
            let seam = x == 7 || x == 8;
            let c = if edge {
                STEEL
            } else if seam {
                if !locked && (5..=10).contains(&y) {
                    CYAN
                } else {
                    VOID
                }
            } else if (x == 2 || x == 13) && (y == 2 || y == 13) {
                BONE
            } else if y % 4 == 0 {
                STEEL
            } else {
                SHADE
            };
            b.set(x, y, c);
        }
    }
    for y in 1..=4 {
        for x in 6..=9 {
            let inner = (7..=8).contains(&x) && (2..=3).contains(&y);
            b.set(x, y, if inner { lamp } else { DEEP });
        }
    }
    if locked {
        for x in (4..=11).step_by(2) {
            b.set(x, 11, RED);
            b.set(x + 1, 12, RED);
        }
    }
    b
}

/// 24x24 nine-slice frame: 8px corner brackets with notches, stretchable edge bands.
pub fn frame() -> Bitmap {
    let mut b = Bitmap::new(24, 24);
    for y in 0..24i32 {
        for x in 0..24i32 {
            // Mirror so the pattern is symmetric on all four sides.
            let ax = x.min(23 - x);
            let ay = y.min(23 - y);
            let c = if ax < 8 && ay < 8 {
                corner_px(ax, ay)
            } else if ay < 2 {
                if ay == 0 {
                    if ax % 4 == 0 { CYAN } else { VIOLET }
                } else if ax % 4 == 2 {
                    CYAN
                } else {
                    CLEAR
                }
            } else if ax < 2 {
                if ax == 0 {
                    if ay % 4 == 0 { CYAN } else { VIOLET }
                } else if ay % 4 == 2 {
                    CYAN
                } else {
                    CLEAR
                }
            } else {
                CLEAR
            };
            b.set(x, y, c);
        }
    }
    b
}

/// Top-left 8x8 corner: L-bracket arms, chamfered notch and a node.
fn corner_px(ax: i32, ay: i32) -> u8 {
    match (ax, ay) {
        (0, 0) => CLEAR,
        (1, 1) => CYAN,
        (3, 3) => BONE,
        (a, 0) if (1..=7).contains(&a) => CYAN,
        (a, 1) if (1..=5).contains(&a) => VIOLET,
        (0, b) if (1..=7).contains(&b) => CYAN,
        (1, b) if (1..=5).contains(&b) => VIOLET,
        _ => CLEAR,
    }
}

/// 5x7 chunky capitals for the wordmark (each cell is scaled 3x).
fn glyph(c: char) -> [&'static str; 7] {
    match c {
        'G' => [
            ".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".###.",
        ],
        'L' => [
            "#....", "#....", "#....", "#....", "#....", "#....", "#####",
        ],
        'O' => [
            ".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
        'A' => [
            ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
        'M' => [
            "#...#", "##.##", "#####", "#.#.#", "#...#", "#...#", "#...#",
        ],
        'R' => [
            "####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#",
        ],
        'I' => [
            ".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.",
        ],
        'D' => [
            "###..", "#..#.", "#...#", "#...#", "#...#", "#..#.", "###..",
        ],
        _ => [
            ".....", ".....", ".....", ".....", ".....", ".....", ".....",
        ],
    }
}

/// 192x48 "GLOAMGRID" wordmark: cyan letters with a bone highlight, dark outline and a magenta
/// neon halo, an occult-circuit sigil above the centre and a thin lattice underline.
pub fn title() -> Bitmap {
    const W: i32 = 192;
    const H: i32 = 48;
    const SC: i32 = 3;
    const ADV: i32 = 20;
    let word = "GLOAMGRID";
    let x0 = (W - (8 * ADV + 5 * SC)) / 2;
    let y0 = 14;
    let mut ink = vec![false; (W * H) as usize];
    for (i, ch) in word.chars().enumerate() {
        for (r, row) in glyph(ch).iter().enumerate() {
            for (c, b) in row.bytes().enumerate() {
                if b != b'#' {
                    continue;
                }
                for dy in 0..SC {
                    for dx in 0..SC {
                        let px = x0 + i as i32 * ADV + c as i32 * SC + dx;
                        let py = y0 + r as i32 * SC + dy;
                        ink[(py * W + px) as usize] = true;
                    }
                }
            }
        }
    }
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < W && y < H && ink[(y * W + x) as usize];
    let mut cv = Cv::new(W as u32, H as u32);
    for y in 0..H {
        for x in 0..W {
            if on(x, y) {
                let c = if !on(x, y - 1) {
                    BONE
                } else if !on(x, y + 1) {
                    VIOLET
                } else {
                    CYAN
                };
                cv.px(x, y, c);
            } else {
                let mut dmin = 9;
                for dy in -4..=4i32 {
                    for dx in -4..=4i32 {
                        if on(x + dx, y + dy) {
                            dmin = dmin.min(dx.abs().max(dy.abs()));
                        }
                    }
                }
                match dmin {
                    1 => cv.px(x, y, DEEP),
                    2 => cv.px(x, y, MAGENTA),
                    3 => cv.px(x, y, VIOLET),
                    4 if bay(x, y) < 6 => cv.px(x, y, DEEP),
                    _ => {}
                }
            }
        }
    }
    // Lattice underline with nodes and diagonal ticks.
    cv.hline(8, 183, 39, VIOLET);
    for x in (8..=183).step_by(6) {
        cv.line(x as f32, 39.0, (x + 3) as f32, 42.0, DEEP);
    }
    for x in (8..=183).step_by(12) {
        for dy in 0..3 {
            for dx in 0..3 {
                cv.px(x + dx - 1, 38 + dy, CYAN);
            }
        }
        cv.px(x, 39, BONE);
    }
    // Occult-circuit sigil above the M: ring, diamond eye, leads and nodes.
    for y in 0..12 {
        for x in 84..109 {
            let d = dist(x as f32, y as f32, 96.0, 5.0);
            if (d - 4.5).abs() < 0.6 {
                cv.px(x, y, GOLD);
            }
            let m = (x - 96).abs() + (y - 5).abs();
            if m == 2 {
                cv.px(x, y, GOLD);
            }
        }
    }
    cv.px(96, 5, BONE);
    cv.hline(86, 90, 5, CYAN);
    cv.hline(102, 106, 5, CYAN);
    cv.px(85, 5, GOLD);
    cv.px(107, 5, GOLD);
    cv.done()
}

// ---------------------------------------------------------------------------------------------
// Backdrops and title art
// ---------------------------------------------------------------------------------------------

/// 160x90 sector scenery: dithered sky, layered silhouettes and sector light sources.
pub fn backdrop(theme: u8) -> Bitmap {
    let t = theme.min(4);
    let (top, bot) = match t {
        0 => (VOID, TEAL),
        1 => (VOID, RUST),
        2 => (VOID, SHADE),
        3 => (DEEP, VIOLET),
        _ => (VOID, DEEP),
    };
    let mut cv = Cv::new(160, 90);
    let sky = Cv::vgrad(top, bot, 90);
    fill_with(&mut cv, sky);
    let far = if t == 1 { SHADE } else { DEEP };
    let far_lights: [u8; 2] = match t {
        0 => [TEAL, AMBER],
        1 => [AMBER, RED],
        2 => [ACID, BONE],
        3 => [GOLD, VIOLET],
        _ => [MAGENTA, BONE],
    };
    skyline(&mut cv, 17 + t as u32, 62, 18, 46, far, &far_lights, 4, 9);
    match t {
        0 => {
            for &px in &[22, 131] {
                cv.vline(px, 30, 88, STEEL);
                cv.vline(px + 1, 30, 88, SHADE);
            }
        }
        1 => {
            for &sx in &[58, 112] {
                for y in 36..90 {
                    for x in sx..sx + 6 {
                        cv.px(x, y, VOID);
                    }
                }
                glow(&mut cv, sx as f32 + 3.0, 34.0, 14.0, RED);
            }
        }
        2 => {
            for y in 0..90 {
                for x in 0..160 {
                    if hash2(x, y, 406).is_multiple_of(260) {
                        cv.px(x, y, ACID);
                    }
                }
            }
        }
        3 => {
            for y in 14..46 {
                for x in 66..94 {
                    let d = dist(x as f32, y as f32, 80.0, 30.0);
                    let (dx, dy) = (x - 80, y - 30);
                    if (d - 10.0).abs() < 0.7 || d <= 1.5 {
                        cv.px(x, y, GOLD);
                    } else if d < 10.0 && (dx == dy || dx == -dy) {
                        cv.px(x, y, GOLD);
                    }
                }
            }
        }
        _ => {
            for y in 0..90 {
                for x in 0..160 {
                    if hash2(x, y, 407).is_multiple_of(300) {
                        cv.px(x, y, MAGENTA);
                    }
                }
            }
        }
    }
    skyline(
        &mut cv,
        91 + t as u32,
        78,
        6,
        26,
        VOID,
        &[ACCENT[t as usize], AMBER],
        6,
        12,
    );
    match t {
        0 => {
            glow(&mut cv, 22.0, 30.0, 16.0, AMBER);
            glow(&mut cv, 131.0, 30.0, 14.0, AMBER);
            for y in 74..90 {
                for x in 0..160 {
                    cv.px(
                        x,
                        y,
                        if hash2(x, y, 405).is_multiple_of(4) {
                            CYAN
                        } else {
                            TEAL
                        },
                    );
                }
            }
        }
        1 => {
            glow(&mut cv, 40.0, 86.0, 34.0, AMBER);
            cv.hline(0, 159, 84, RUST);
        }
        2 => {
            for y in (2..90).step_by(3) {
                for x in 0..160 {
                    if (x + y) % 2 == 0 && bay(x, y) < 8 {
                        cv.px(x, y, VOID);
                    }
                }
            }
        }
        3 => {
            glow(&mut cv, 80.0, 30.0, 24.0, VIOLET);
            cv.hline(0, 159, 84, GOLD);
        }
        _ => {
            glow(&mut cv, 80.0, 76.0, 42.0, MAGENTA);
            for x in 0..160 {
                let yy = 66.0 + ((x as f32) * 0.12).sin() * 5.0;
                cv.px(x, yy as i32, DEEP);
            }
            for y in -5..=5i32 {
                for x in -5..=5i32 {
                    let d = ((x * x + y * y) as f32).sqrt();
                    if d <= 5.0 {
                        cv.px(80 + x, 76 + y, if d <= 2.0 { BONE } else { MAGENTA });
                    }
                }
            }
        }
    }
    cv.done()
}

/// Shaft cutaway: stairwell flights, a lit lift cabin and wall lamps, descending through the level.
fn shaft(cv: &mut Cv) {
    for y in 0..96 {
        for x in 86..=105 {
            let c = if x == 86 || x == 105 {
                STEEL
            } else if x == 87 || x == 104 {
                SHADE
            } else {
                VOID
            };
            cv.px(x, y, c);
        }
    }
    for y in (0..96).step_by(8) {
        cv.line(88.0, y as f32, 103.0, (y + 4) as f32, SHADE);
    }
    for y in (4..96).step_by(12) {
        cv.px(88, y, AMBER);
        cv.px(103, y, AMBER);
    }
    cv.vline(95, 0, 52, STEEL);
    glow(cv, 95.5, 55.0, 12.0, CYAN);
    for y in 52..=58 {
        for x in 91..=100 {
            let c = if y == 52 {
                BONE
            } else if x == 91 || x == 100 {
                CYAN
            } else {
                SHADE
            };
            cv.px(x, y, c);
        }
    }
}

/// Glowing sectors at the bottom of the descent: concentric colour bands fading to a bright core.
fn pit(cv: &mut Cv) {
    let bands = [DEEP, VIOLET, MAGENTA, AMBER, GOLD, BONE];
    for y in 66..108 {
        for x in 0..192 {
            let nx = (x as f32 - 96.0) / 96.0;
            let ny = (y as f32 - 118.0) / 40.0;
            let n = (nx * nx + ny * ny).sqrt();
            if n >= 1.0 {
                continue;
            }
            let f = (1.0 - n) * 5.0;
            let band = f.floor() as usize;
            let frac = f - band as f32;
            let step = if bay(x, y) < (frac * 16.0) as i32 {
                1
            } else {
                0
            };
            cv.px(x, y, bands[(band + step).min(5)]);
        }
    }
}

/// 192x108 title illustration: a parallax megacity with neon windows, a cutaway lift shaft
/// descending into glowing sector light beneath the towers.
pub fn menu_art() -> Bitmap {
    let mut cv = Cv::new(192, 108);
    let sky = Cv::vgrad(VOID, DEEP, 108);
    fill_with(&mut cv, sky);
    for y in 0..60 {
        for x in 0..192 {
            if hash2(x, y, 401).is_multiple_of(211) {
                cv.px(x, y, VIOLET);
            }
        }
    }
    skyline(
        &mut cv,
        401,
        70,
        20,
        58,
        DEEP,
        &[CYAN, MAGENTA, AMBER],
        4,
        8,
    );
    skyline(
        &mut cv,
        402,
        82,
        14,
        44,
        SHADE,
        &[CYAN, AMBER, VIOLET],
        5,
        9,
    );
    skyline(
        &mut cv,
        403,
        96,
        8,
        30,
        VOID,
        &[MAGENTA, CYAN, AMBER],
        6,
        11,
    );
    shaft(&mut cv);
    pit(&mut cv);
    cv.done()
}

/// 64x64 app icon: a bold cyan lattice 'G' whose gap opens onto a descending shaft.
pub fn app_icon() -> Bitmap {
    let (cx, cy) = (32.0f32, 32.0f32);
    // Icon colour at a pixel, or None for background.
    let icon = |x: i32, y: i32| -> Option<u8> {
        let (fx, fy) = (x as f32, y as f32);
        let d = dist(fx, fy, cx, cy);
        let ang = (fy - cy).atan2(fx - cx).to_degrees();
        let gap = (-52.0..-8.0).contains(&ang);
        let ring = (18.0..=25.0).contains(&d) && !gap;
        let bar = (33..=50).contains(&x) && (29..=34).contains(&y);
        let slot = (29..=35).contains(&x) && (37..=50).contains(&y);
        if slot {
            let edge = x == 29 || x == 35;
            let chevron = [40, 44, 48]
                .iter()
                .any(|&k| (y == k && (31..=33).contains(&x)) || (y == k + 1 && x == 32));
            return Some(if edge {
                CYAN
            } else if chevron {
                BONE
            } else {
                VOID
            });
        }
        if ring || bar {
            return Some(if d < 19.5 {
                TEAL
            } else if d > 23.5 && x + y < 56 {
                BONE
            } else {
                CYAN
            });
        }
        None
    };
    let near = |x: i32, y: i32, r: i32| -> bool {
        for dy in -r..=r {
            for dx in -r..=r {
                if icon(x + dx, y + dy).is_some() {
                    return true;
                }
            }
        }
        false
    };
    let mut cv = Cv::new(64, 64);
    fill_with(&mut cv, |x, y| {
        if let Some(c) = icon(x, y) {
            return c;
        }
        if near(x, y, 1) {
            return VOID;
        }
        if near(x, y, 3) {
            return VIOLET;
        }
        let d = dist(x as f32, y as f32, cx, cy) / 46.0;
        if d < 0.5 && bay(x, y) < ((1.0 - d * 2.0) * 16.0) as i32 {
            DEEP
        } else {
            VOID
        }
    });
    cv.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pixels two deep inside the doorway span of edge `d` (0 = N, 1 = E, 2 = S, 3 = W).
    fn gap_pixels(d: usize) -> Vec<(i32, i32)> {
        (OPEN_LO..OPEN_HI)
            .map(|p| match d {
                0 => (p, 2),
                1 => (61, p),
                2 => (p, 61),
                _ => (2, p),
            })
            .collect()
    }

    fn exits_from(bits: u32) -> [bool; 4] {
        [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0]
    }

    #[test]
    fn tiles_are_opaque_64x64_for_all_combinations() {
        for t in 0..5u8 {
            for k in 0..3u8 {
                for bits in 0..16u32 {
                    for v in [0u32, 7] {
                        let b = tile(t, k, exits_from(bits), v);
                        assert_eq!((b.w, b.h), (64, 64));
                        assert_eq!(
                            b.filled(),
                            64 * 64,
                            "theme {t} kind {k} exits {bits} variant {v}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn open_exit_gives_doorway_gap_and_closed_exit_gives_wall() {
        for t in 0..5u8 {
            for k in 0..3u8 {
                for d in 0..4 {
                    let mut e = [false; 4];
                    let closed = tile(t, k, e, 3);
                    e[d] = true;
                    let open = tile(t, k, e, 3);
                    let differs = gap_pixels(d)
                        .iter()
                        .any(|&(x, y)| open.get(x, y) != closed.get(x, y));
                    assert!(
                        differs,
                        "theme {t} kind {k} dir {d}: doorway span identical to wall"
                    );
                }
            }
        }
    }

    #[test]
    fn tiles_are_deterministic_and_themes_differ() {
        assert_eq!(tile(1, 1, [true; 4], 5), tile(1, 1, [true; 4], 5));
        assert_ne!(tile(0, 1, [true; 4], 5), tile(3, 1, [true; 4], 5));
        assert_ne!(tile(2, 1, [true; 4], 1), tile(2, 1, [true; 4], 2));
    }

    #[test]
    fn door_frame_title_sizes() {
        for locked in [false, true] {
            let d = door(locked);
            assert_eq!((d.w, d.h), (16, 16));
            assert!(d.filled() > 200);
        }
        assert_ne!(door(false), door(true));

        let f = frame();
        assert_eq!((f.w, f.h), (24, 24));
        for y in 8..16 {
            for x in 8..16 {
                assert_eq!(
                    f.get(x, y),
                    0,
                    "frame centre must be transparent at {x},{y}"
                );
            }
        }
        assert_eq!(f.get(0, 0), 0, "corner notch");

        let t = title();
        assert_eq!((t.w, t.h), (192, 48));
        assert!(t.filled() > 600, "title filled {}", t.filled());
    }

    #[test]
    fn backdrop_menu_and_icon_are_opaque_and_sized() {
        for t in 0..5u8 {
            let b = backdrop(t);
            assert_eq!((b.w, b.h), (160, 90));
            assert_eq!(b.filled(), 160 * 90);
        }
        assert_ne!(backdrop(0), backdrop(4));

        let m = menu_art();
        assert_eq!((m.w, m.h), (192, 108));
        assert_eq!(m.filled(), 192 * 108);

        let a = app_icon();
        assert_eq!((a.w, a.h), (64, 64));
        assert_eq!(a.filled(), 64 * 64);
    }
}

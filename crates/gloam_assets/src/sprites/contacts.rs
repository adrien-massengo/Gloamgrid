//! Procedural portraits: the 36 contact busts (32x32) and the six Delver archetypes (32x32).
//!
//! Original pixel art built from the canvas primitives. Every contact is composed from shared
//! part helpers (heads, hair, hoods, helmets, masks, shoulders) plus its own props and accent.
//! Light comes from the top-left, parts are drawn without outlines and one 1-px void (4) rim is
//! added last. Fully deterministic: variation comes only from the id or the hero seed.
use super::canvas::{
    ACID_RAMP, CYAN_RAMP, Cv, FLESH_RAMP, GOLD_RAMP, MAGENTA_RAMP, NONE, PALE, RUST_RAMP,
    STEEL_RAMP, VIOLET_RAMP, bay, dth, hash, hash2, lit, s,
};
use crate::Bitmap;
use crate::pal::*;

const O: u8 = VOID;
const N: u8 = NONE;
const SZ: u32 = 32;

// Skin ramps [shadow, mid, light].
const SK_LIGHT: [u8; 3] = FLESH_RAMP;
const SK_DARK: [u8; 3] = [11, 12, 14];
const SK_PALE: [u8; 3] = [2, 1, 1];
const SK_ASH: [u8; 3] = [3, 2, 1];
const SK_CORRUPT: [u8; 3] = MAGENTA_RAMP;
// Cloth ramps.
const CLOTH: [u8; 3] = [4, 3, 2];
const HAIR_DARK: [u8; 3] = [4, 3, 2];
const HAIR_GREEN: [u8; 3] = [4, 13, 7];
const HAIR_VIOLET: [u8; 3] = [4, 11, 10];

/// Head ellipse used by the contact busts.
#[derive(Clone, Copy)]
struct Head {
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
}

const HEAD: Head = Head {
    cx: 16.0,
    cy: 12.0,
    rx: 5.5,
    ry: 6.5,
};

impl Head {
    /// Eye column for side -1 (left) or 1 (right).
    fn ex(&self, side: i32) -> i32 {
        (self.cx + side as f32 * 2.3).round() as i32
    }
    fn ey(&self) -> i32 {
        self.cy.round() as i32
    }
    fn mx(&self) -> i32 {
        self.cx.round() as i32
    }
}

// ---------- shared part helpers ----------

/// Shoulders and chest: a trapezoid bust of half-width `half` at the bottom of the canvas.
fn torso(cv: &mut Cv, ramp: [u8; 3], half: f32) {
    let c = 16.0;
    cv.poly(
        &[
            (c - half, 32.0),
            (c - half + 0.5, 25.0),
            (c - half + 3.0, 21.0),
            (c - 2.5, 19.5),
            (c + 2.5, 19.5),
            (c + half - 3.0, 21.0),
            (c + half - 0.5, 25.0),
            (c + half, 32.0),
        ],
        &lit(12.0, 22.0, 20.0, ramp),
        N,
    );
}

fn neck(cv: &mut Cv, sk: [u8; 3]) {
    cv.rect(14.0, 16.0, 18.0, 21.0, &s(sk[1]), N);
}

fn head(cv: &mut Cv, h: Head, sk: [u8; 3]) {
    cv.ballr(h.cx, h.cy, h.rx, h.ry, sk, N);
}

fn eyes(cv: &mut Cv, h: Head, c: u8) {
    for side in [-1, 1] {
        cv.px(h.ex(side), h.ey(), c);
    }
}

fn mouth(cv: &mut Cv, h: Head, c: u8, half: i32) {
    cv.hline(h.mx() - half, h.mx() + half, h.ey() + 3, c);
}

/// Hair cap over the top of the head. `drop` extends the sideburns down past the eyes.
fn hair_cap(cv: &mut Cv, h: Head, ramp: [u8; 3], drop: f32) {
    let (cx, cy, rx, ry) = (h.cx, h.cy, h.rx + 0.6, h.ry + 0.6);
    cv.shape(
        &move |x: f32, y: f32| {
            ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
                && (y < cy - 1.5 || ((x - cx).abs() > rx - 2.0 && y < cy + drop))
        },
        &lit(cx - 1.5, cy - ry, rx * 1.8, ramp),
        N,
    );
}

/// Long hair behind the head (draw before the head).
fn hair_long(cv: &mut Cv, h: Head, ramp: [u8; 3], len: f32) {
    cv.rect(
        h.cx - h.rx - 0.5,
        h.cy - 2.0,
        h.cx + h.rx + 0.5,
        h.cy + len,
        &lit(h.cx - 3.0, h.cy - 2.0, 14.0, ramp),
        N,
    );
}

/// Bun on top of the head.
fn bun(cv: &mut Cv, h: Head, ramp: [u8; 3]) {
    cv.ballr(h.cx, h.cy - h.ry + 0.5, 2.2, 2.0, ramp, N);
}

/// Hooded cloak: an outer dome plus a drape down to `drape` (absolute offset from head centre),
/// with a face opening cut out. Draw after the head.
fn hood(cv: &mut Cv, h: Head, ramp: [u8; 3], drape: f32) {
    let (cx, cy) = (h.cx, h.cy);
    let (rx, ry) = (h.rx + 2.2, h.ry + 2.0);
    let (fx, fy, fcy) = (h.rx - 1.2, h.ry - 1.4, h.cy + 1.0);
    cv.shape(
        &move |x: f32, y: f32| {
            let outer = ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
                || ((x - cx).abs() <= rx && y >= cy && y <= cy + drape);
            let face = ((x - cx) / fx).powi(2) + ((y - fcy) / fy).powi(2) <= 1.0;
            outer && !face
        },
        &lit(cx - 2.0, cy - ry * 0.6, rx * 1.8, ramp),
        N,
    );
}

/// Dome helmet with a visor band across the eyes.
fn helmet(cv: &mut Cv, h: Head, ramp: [u8; 3], visor: u8) {
    let (cx, cy) = (h.cx, h.cy);
    let (rx, ry) = (h.rx + 0.8, h.ry + 0.5);
    cv.shape(
        &move |x: f32, y: f32| {
            ((x - cx) / rx).powi(2) + ((y - cy + 0.5) / ry).powi(2) <= 1.0 && y < cy + 1.5
        },
        &lit(cx - 2.0, cy - ry, rx * 1.8, ramp),
        N,
    );
    cv.shape(
        &move |x: f32, y: f32| (x - cx).abs() <= rx - 1.0 && y >= cy - 0.5 && y <= cy + 1.2,
        &s(visor),
        N,
    );
}

/// Full face plate covering the lower face, with eye slots.
fn mask(cv: &mut Cv, h: Head, c: u8, slot: u8) {
    cv.ell(h.cx, h.cy + 0.5, h.rx - 0.2, h.ry - 0.7, &s(c), N);
    eyes(cv, h, slot);
}

/// Lens: a 3x3 ring with a dark pupil, placed centred on (x, y).
fn lens(cv: &mut Cv, x: i32, y: i32, c: u8) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx != 0 || dy != 0 {
                cv.px(x + dx, y + dy, c);
            }
        }
    }
    cv.px(x, y, VOID);
}

/// Goggles or round glasses over both eyes.
fn glasses(cv: &mut Cv, h: Head, frame: u8, glass: u8) {
    for side in [-1, 1] {
        let (x, y) = (h.ex(side), h.ey());
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = if dx == 0 && dy == 0 { glass } else { frame };
                cv.px(x + dx, y + dy, c);
            }
        }
    }
    cv.hline(h.ex(-1) + 2, h.ex(1) - 2, h.ey(), frame);
}

/// One-pixel-wide ring.
fn ring(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, t: f32, c: u8) {
    cv.shape(
        &move |x: f32, y: f32| {
            let d = ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2);
            let e = ((x - cx) / (rx - t)).powi(2) + ((y - cy) / (ry - t)).powi(2);
            d <= 1.0 && e > 1.0
        },
        &s(c),
        N,
    );
}

/// Cog wheel: a ring with four teeth.
fn cog(cv: &mut Cv, cx: f32, cy: f32, r: f32, c: u8) {
    cv.shape(
        &move |x: f32, y: f32| (x - cx).hypot(y - cy) <= r && (x - cx).hypot(y - cy) >= r - 1.2,
        &s(c),
        N,
    );
    for (dx, dy) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
        cv.px(
            (cx + dx * (r + 0.6)).round() as i32,
            (cy + dy * (r + 0.6)).round() as i32,
            c,
        );
    }
}

/// Small lantern: steel frame with a glowing core.
fn lantern(cv: &mut Cv, x: i32, y: i32, glow: u8) {
    cv.rect(
        (x - 1) as f32,
        y as f32,
        (x + 1) as f32,
        (y + 3) as f32,
        &lit(x as f32 - 1.0, y as f32, 5.0, STEEL_RAMP),
        N,
    );
    cv.px(x, y - 1, STEEL);
    cv.px(x, y + 1, glow);
    cv.px(x, y + 2, glow);
}

/// Glass vial with a coloured liquid and a cork.
fn vial(cv: &mut Cv, x: i32, y: i32, c: u8) {
    cv.rect(
        (x - 1) as f32,
        (y + 1) as f32,
        (x + 1) as f32,
        (y + 4) as f32,
        &s(STEEL),
        N,
    );
    cv.px(x, y + 2, c);
    cv.px(x, y + 3, c);
    cv.px(x, y, RUST);
}

/// Ledger or card: a filled block with faint ruled lines.
fn ledger(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, c: u8) {
    cv.rect(x0 as f32, y0 as f32, x1 as f32, y1 as f32, &s(c), N);
    let mut y = y0 + 2;
    while y < y1 {
        cv.hline(x0 + 1, x1 - 1, y, SHADE);
        y += 2;
    }
}

/// Plus-shaped rune pixel glyph.
fn glyph(cv: &mut Cv, x: i32, y: i32, c: u8) {
    cv.px(x, y - 1, c);
    cv.px(x - 1, y, c);
    cv.px(x + 1, y, c);
    cv.px(x, y + 1, c);
    cv.px(x, y, c);
}

/// Hush static: magenta speckles over the lit parts of the figure.
fn static_fx(cv: &mut Cv, seed: u32, dens: u32) {
    cv.tex(MAGENTA, dens, seed, N);
}

/// Dark sleeves and collar details shared by several Pale Ledger and Concord figures.
fn collar_v(cv: &mut Cv, c: u8) {
    cv.poly(&[(14.0, 19.5), (18.0, 19.5), (16.0, 25.0)], &s(c), N);
}

fn fist(cv: &mut Cv) {
    cv.ballr(26.0, 22.0, 3.0, 3.0, STEEL_RAMP, N);
    cv.hline(24, 28, 21, SHADE);
}

// ---------- contacts ----------

/// Jaw and cranium shapes. Each faction leans on a few of these so the busts differ in outline.
#[derive(Clone, Copy)]
enum Jaw {
    Oval,
    Long,
    Broad,
    Square,
    Small,
}

/// Draw the bare head for a jaw shape. Features still use `HEAD` positions.
fn jaw(cv: &mut Cv, j: Jaw, sk: [u8; 3]) {
    match j {
        Jaw::Oval => head(cv, HEAD, sk),
        Jaw::Long => cv.ballr(16.0, 11.5, 4.7, 7.2, sk, N),
        Jaw::Broad => cv.ballr(16.0, 12.5, 6.4, 6.0, sk, N),
        Jaw::Small => cv.ballr(16.0, 12.5, 5.0, 5.6, sk, N),
        Jaw::Square => cv.shape(
            &move |x: f32, y: f32| {
                ((x - 16.0) / 5.8).powi(2) + ((y - 11.5) / 6.4).powi(2) <= 1.0
                    || ((10.2..=21.8).contains(&x) && (11.5..=16.5).contains(&y))
            },
            &lit(13.0, 8.0, 14.0, sk),
            N,
        ),
    }
}

/// Peaked cap: a dome over the crown with a brim in front, both in one ramp.
fn peak_cap(cv: &mut Cv, ramp: [u8; 3], brim: u8, dome_y: f32) {
    cv.shape(
        &move |x: f32, y: f32| {
            ((x - 16.0) / 6.3).powi(2) + ((y - 12.0) / 6.3).powi(2) <= 1.0 && y < dome_y
        },
        &lit(13.0, 4.0, 9.0, ramp),
        N,
    );
    cv.rect(10.0, dome_y - 0.5, 22.0, dome_y + 0.5, &s(brim), N);
}

/// 32x32 contact portrait for contact id 0..36 (wraps for out-of-range ids).
pub fn contact(id: u8) -> Bitmap {
    let mut cv = Cv::new(SZ, SZ);
    draw_contact(&mut cv, id % 36);
    cv.halo(O);
    cv.done()
}

fn draw_contact(cv: &mut Cv, id: u8) {
    let h = HEAD;
    match id {
        // 0 Pell Gorrow: Rustchoir scrap-peddler, broad face, rust peaked cap, goggles on the brow.
        0 => {
            torso(cv, STEEL_RAMP, 10.5);
            cv.tex(RUST, 9, 11, STEEL);
            cv.ballr(23.0, 21.5, 2.6, 2.6, RUST_RAMP, N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Broad, SK_LIGHT);
            peak_cap(cv, RUST_RAMP, RUST, 9.0);
            cv.hline(11, 21, 7, STEEL);
            cv.px(12, 7, CYAN);
            cv.px(20, 7, CYAN);
            eyes(cv, h, AMBER);
            cv.hline(14, 18, 15, SHADE);
            cv.px(15, 15, BONE);
            cv.px(17, 15, BONE);
        }
        // 1 Ysolde Marrowby: Concord quartermaster, oval face, steel bun, cyan collar, gold epaulettes.
        1 => {
            torso(cv, STEEL_RAMP, 11.0);
            cv.rect(14.0, 19.0, 18.0, 22.0, &s(CYAN), N);
            cv.ballr(9.5, 22.0, 2.0, 1.5, GOLD_RAMP, N);
            cv.ballr(22.5, 22.0, 2.0, 1.5, GOLD_RAMP, N);
            cv.rect(15.0, 26.0, 17.0, 27.0, &s(GOLD), N);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            bun(cv, h, STEEL_RAMP);
            eyes(cv, h, VOID);
            mouth(cv, h, SHADE, 1);
        }
        // 2 Oriel Eel: Pale Ledger smuggler, long face, slicked violet hair, scarf over the mouth.
        2 => {
            torso(cv, CLOTH, 11.0);
            collar_v(cv, PALE[1]);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Long, SK_LIGHT);
            hair_cap(cv, h, VIOLET_RAMP, 2.0);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - h.cx) / (h.rx + 0.3)).powi(2) + ((y - h.cy) / (h.ry + 0.3)).powi(2) <= 1.0
                        && y > h.cy + 0.5
                        && y < h.cy + 4.5
                },
                &lit(h.cx - 2.0, h.cy, 9.0, VIOLET_RAMP),
                N,
            );
            eyes(cv, h, VIOLET);
        }
        // 3 Abbess Ferrin Dunne: Rustchoir abbess, hood and tall mitre with a gold cog.
        3 => {
            torso(cv, RUST_RAMP, 12.0);
            cv.vline(16, 19, 31, GOLD);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hood(cv, h, RUST_RAMP, 5.0);
            cv.rect(14.0, 0.0, 18.0, 5.0, &lit(14.0, 1.0, 6.0, RUST_RAMP), N);
            cog(cv, 16.0, 3.0, 1.8, GOLD);
            eyes(cv, h, AMBER);
        }
        // 4 Cadet Sorrel Vane: Concord cadet, small face, peaked cyan cap, gold buttons.
        4 => {
            torso(cv, CYAN_RAMP, 10.5);
            cv.px(16, 25, GOLD);
            cv.px(16, 28, GOLD);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Small, SK_LIGHT);
            hair_cap(cv, h, GOLD_RAMP, 0.0);
            peak_cap(cv, CYAN_RAMP, CYAN_RAMP[0], 10.5);
            eyes(cv, h, CYAN);
            mouth(cv, h, SHADE, 1);
        }
        // 5 Ruth Brassbone: Rustchoir mercenary, square jaw, brass jaw plate, cyber eye.
        5 => {
            torso(cv, CLOTH, 11.0);
            cv.line(10.0, 20.0, 23.0, 31.0, GOLD);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Square, SK_DARK);
            hair_cap(cv, h, RUST_RAMP, 0.0);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - h.cx) / h.rx).powi(2) + ((y - h.cy) / h.ry).powi(2) <= 1.0
                        && y > h.cy + 1.5
                },
                &lit(h.cx - 2.0, h.cy, 9.0, GOLD_RAMP),
                N,
            );
            eyes(cv, h, AMBER);
            cv.px(h.ex(1), h.ey(), CYAN);
        }
        // 6 Odo Crake: Pale Ledger dice-runner, violet top hat, die in hand.
        6 => {
            torso(cv, PALE, 11.0);
            collar_v(cv, VIOLET);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            cv.rect(12.0, 0.0, 20.0, 6.0, &lit(13.0, 1.0, 9.0, VIOLET_RAMP), N);
            cv.rect(8.0, 6.0, 24.0, 7.0, &lit(9.0, 6.0, 15.0, VIOLET_RAMP), N);
            eyes(cv, h, VOID);
            cv.hline(14, 18, 15, VOID);
            cv.rect(24.0, 20.0, 27.0, 23.0, &s(BONE), N);
            cv.px(25, 21, VOID);
            cv.px(26, 22, VOID);
        }
        // 7 Sister Mire Hollin: Rustchoir nurse, bone wimple, cog pin.
        7 => {
            torso(cv, RUST_RAMP, 11.5);
            cog(cv, 16.5, 22.0, 1.6, GOLD);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            hood(cv, h, PALE, 4.0);
            eyes(cv, h, VOID);
            mouth(cv, h, SHADE, 1);
        }
        // 8 Knuckle Vasso: Pale Ledger enforcer, bald, heavy brow, scar, steel fist.
        8 => {
            torso(cv, CLOTH, 11.5);
            cv.hline(7, 25, 20, VIOLET);
            fist(cv);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Broad, SK_DARK);
            cv.hline(13, 19, 10, VOID);
            cv.px(12, 8, BONE);
            eyes(cv, h, RED);
            cv.line(19.0, 9.0, 21.0, 14.0, RED);
            mouth(cv, h, VOID, 2);
        }
        // 9 Ketterly Thorn-Glass: Wickless herbwife, long green hair, thorn circlet.
        9 => {
            hair_long(cv, h, HAIR_GREEN, 8.0);
            torso(cv, CLOTH, 11.0);
            cv.ballr(6.5, 21.0, 2.0, 2.0, ACID_RAMP, N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Long, SK_LIGHT);
            hair_cap(cv, h, HAIR_GREEN, 1.0);
            for i in -2..=2 {
                let x = h.cx + i as f32 * 2.5;
                cv.poly(
                    &[
                        (x - 0.9, h.cy - 4.0),
                        (x, h.cy - 7.0),
                        (x + 0.9, h.cy - 4.0),
                    ],
                    &s(ACID),
                    N,
                );
            }
            cv.hline(12, 20, 8, ACID);
            eyes(cv, h, ACID);
        }
        // 10 Mother Alder Strand: Wickless brewer, tall brewer's hat, beard, acid flask, patchwork.
        10 => {
            torso(cv, CLOTH, 11.5);
            cv.rect(7.0, 26.0, 11.0, 29.0, &s(RUST), N);
            cv.rect(20.0, 22.0, 24.0, 25.0, &s(VIOLET), N);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Broad, SK_DARK);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            cv.ell(16.0, 16.5, 3.0, 2.2, &lit(14.0, 15.0, 6.0, STEEL_RAMP), N);
            cv.rect(11.0, 0.0, 21.0, 5.0, &s(CLOTH[2]), N);
            cv.ell(16.0, 6.0, 9.0, 1.6, &s(CLOTH[2]), N);
            cv.hline(11, 21, 4, ACID);
            eyes(cv, h, VOID);
            vial(cv, 26, 20, ACID);
        }
        // 11 Halvard Wire: Pale Ledger armourer, spiky hair, goggles, wire spool.
        11 => {
            torso(cv, CLOTH, 11.0);
            cv.hline(8, 24, 25, SHADE);
            ring(cv, 25.0, 22.0, 3.0, 3.0, 1.0, STEEL);
            cv.line(9.0, 22.0, 22.0, 30.0, STEEL);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            for x in [12.0, 15.5, 19.0] {
                cv.poly(&[(x - 1.3, 5.0), (x, 1.0), (x + 1.3, 5.0)], &s(STEEL), N);
            }
            glasses(cv, h, STEEL, ACID);
        }
        // 12 Tallow the Listener: Hush defector, long face, hood, lit candle, ear horn, magenta eye.
        12 => {
            torso(cv, CLOTH, 11.0);
            neck(cv, SK_PALE);
            jaw(cv, Jaw::Long, SK_PALE);
            hood(cv, h, STEEL_RAMP, 4.0);
            cv.rect(15.0, 1.0, 17.0, 4.0, &s(BONE), N);
            cv.px(16, 0, AMBER);
            ring(cv, 22.5, 12.0, 2.0, 3.0, 1.0, GOLD);
            lens(cv, h.ex(-1), h.ey(), MAGENTA);
            cv.px(h.ex(1), h.ey(), VOID);
        }
        // 13 Lamp-keeper Ondine Greywick: Wickless, small face, grey hood, lantern held low.
        13 => {
            torso(cv, CLOTH, 11.0);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Small, SK_LIGHT);
            hood(cv, h, STEEL_RAMP, 4.5);
            eyes(cv, h, ACID);
            cv.vline(4, 14, 15, STEEL);
            lantern(cv, 4, 16, ACID);
        }
        // 14 Vesper, Mote of Glass: beacon-spirit, a glass orb with a cyan ring.
        14 => {
            cv.ballr(16.0, 13.0, 7.0, 7.0, CYAN_RAMP, N);
            ring(cv, 16.0, 13.0, 10.0, 4.0, 1.0, CYAN);
            cv.px(13, 13, BONE);
            cv.px(19, 13, BONE);
            cv.poly(
                &[(12.0, 19.0), (20.0, 19.0), (18.0, 31.0), (14.0, 31.0)],
                &dth(CYAN, TEAL, 6),
                N,
            );
            for (x, y) in [(3, 6), (28, 9), (5, 24), (26, 25), (16, 29)] {
                cv.px(x, y, CYAN);
            }
            cv.px(4, 7, BONE);
        }
        // 15 Oriel Tanner: Concord clerk, round glasses, pencil, ledger.
        15 => {
            torso(cv, STEEL_RAMP, 11.0);
            cv.rect(7.0, 24.0, 10.0, 26.0, &s(CYAN), N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            glasses(cv, h, STEEL, CYAN);
            cv.vline(21, 8, 11, GOLD);
            mouth(cv, h, SHADE, 1);
            ledger(cv, 21, 21, 27, 28, PALE[1]);
        }
        // 16 Clinic-keeper Sennet Vauk: Concord surgeon, cloth cap, mask, cyan lens eyes.
        16 => {
            torso(cv, PALE, 11.0);
            cv.rect(14.0, 19.0, 18.0, 20.0, &s(CYAN), N);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Long, SK_DARK);
            hair_cap(cv, h, CLOTH, 0.0);
            cv.rect(11.0, 2.0, 21.0, 5.0, &lit(13.0, 3.0, 9.0, PALE), N);
            cv.hline(11, 21, 5, SHADE);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - 16.0) / 4.6).powi(2) + ((y - 15.0) / 2.6).powi(2) <= 1.0
                },
                &s(BONE),
                N,
            );
            lens(cv, h.ex(-1), h.ey(), CYAN);
            lens(cv, h.ex(1), h.ey(), CYAN);
            cv.px(16, 23, CYAN);
        }
        // 17 Threadwitch Maud Harrowgate: Wickless fate-spinner, long violet hair, headscarf, threads.
        17 => {
            hair_long(cv, h, HAIR_VIOLET, 8.0);
            torso(cv, CLOTH, 10.5);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hair_cap(cv, h, VIOLET_RAMP, 0.0);
            cv.hline(10, 22, 8, VIOLET);
            cv.ballr(23.0, 9.0, 1.6, 1.4, VIOLET_RAMP, N);
            eyes(cv, h, CYAN);
            cv.line(7.0, 22.0, 1.0, 14.0, VIOLET);
            cv.line(25.0, 22.0, 30.0, 12.0, CYAN);
            cv.line(9.0, 25.0, 2.0, 27.0, VIOLET);
            ring(cv, 4.0, 27.0, 2.0, 2.0, 1.0, CYAN);
        }
        // 18 Apothecary Loom Vantrell: Concord pharmacist, long face, gold band, gold glasses, vial.
        18 => {
            torso(cv, PALE, 11.0);
            cv.vline(16, 22, 30, STEEL);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Long, SK_LIGHT);
            hair_cap(cv, h, STEEL_RAMP, 2.0);
            cv.hline(11, 21, 8, GOLD);
            glasses(cv, h, GOLD, CYAN);
            mouth(cv, h, SHADE, 1);
            vial(cv, 25, 21, CYAN);
        }
        // 19 Corr Heddle the Tallyman: Pale Ledger, bowler hat, moustache, tally sticks.
        19 => {
            torso(cv, CLOTH, 11.0);
            collar_v(cv, PALE[1]);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - 16.0) / 5.0).powi(2) + ((y - 9.0) / 3.2).powi(2) <= 1.0 && y < 10.0
                },
                &lit(13.0, 5.0, 8.0, STEEL_RAMP),
                N,
            );
            cv.rect(9.5, 9.0, 23.5, 10.0, &lit(12.0, 8.0, 14.0, STEEL_RAMP), N);
            cv.hline(12, 20, 8, VIOLET);
            eyes(cv, h, VOID);
            cv.hline(14, 18, 14, SHADE);
            cv.line(24.0, 18.0, 27.0, 26.0, GOLD);
            cv.line(26.0, 18.0, 28.0, 26.0, GOLD);
        }
        // 20 Auditor Hesper Coyle: Concord auditor, square jaw, grey side hair, cyan monocle, gold chain.
        20 => {
            torso(cv, STEEL_RAMP, 11.0);
            cv.rect(12.0, 18.0, 20.0, 21.0, &s(CYAN), N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Square, SK_LIGHT);
            hair_cap(cv, h, STEEL_RAMP, 3.0);
            cv.px(h.ex(-1), h.ey(), VOID);
            lens(cv, h.ex(1), h.ey(), CYAN);
            cv.line(19.0, 14.0, 22.0, 22.0, GOLD);
            mouth(cv, h, SHADE, 1);
        }
        // 21 Bell-warden Tove Askew: Rustchoir bell-warden, bell headgear, cord.
        21 => {
            torso(cv, RUST_RAMP, 11.0);
            cv.line(23.0, 5.0, 25.0, 20.0, AMBER);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hair_cap(cv, h, RUST_RAMP, 0.0);
            cv.ballr(16.0, 1.5, 4.0, 3.0, GOLD_RAMP, N);
            cv.hline(12, 20, 4, GOLD);
            cv.px(16, 5, VOID);
            eyes(cv, h, AMBER);
            mouth(cv, h, SHADE, 1);
        }
        // 22 Iseult Grave: Wickless threadwright, long dark hair, violet veil, runes.
        22 => {
            hair_long(cv, h, HAIR_DARK, 9.0);
            torso(cv, CLOTH, 11.0);
            neck(cv, SK_ASH);
            jaw(cv, Jaw::Oval, SK_ASH);
            hood(cv, h, VIOLET_RAMP, 5.0);
            eyes(cv, h, VIOLET);
            glyph(cv, 3, 8, VIOLET);
            glyph(cv, 28, 10, VIOLET);
            glyph(cv, 2, 20, VIOLET);
            glyph(cv, 29, 22, CYAN);
        }
        // 23 Debt-runner Mercy Lune: Pale Ledger courier, ponytail, satchel, headband.
        23 => {
            torso(cv, CLOTH, 11.0);
            cv.line(9.0, 15.0, 22.0, 28.0, RUST);
            cv.rect(19.0, 22.0, 24.0, 27.0, &s(RUST), N);
            cv.hline(19, 24, 22, GOLD);
            cv.ballr(h.cx + h.rx + 0.5, h.cy - 2.0, 2.0, 3.0, STEEL_RAMP, N);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            cv.hline(11, 21, 9, AMBER);
            eyes(cv, h, AMBER);
            mouth(cv, h, VOID, 1);
        }
        // 24 Corporal Teodor Mink: deserter, long face, torn cap, eyepatch, scar.
        24 => {
            torso(cv, STEEL_RAMP, 11.0);
            cv.rect(19.0, 27.0, 23.0, 31.0, &s(0), N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Long, SK_LIGHT);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - 16.0) / (h.rx + 0.8)).powi(2) + ((y - 12.0) / (h.ry + 0.8)).powi(2) <= 1.0
                        && y < 10.0
                },
                &lit(13.0, 4.0, 9.0, STEEL_RAMP),
                N,
            );
            cv.hline(12, 20, 8, CYAN);
            cv.rect(9.0, 9.0, 23.0, 10.0, &s(VOID), N);
            cv.rect(
                (h.ex(-1) - 1) as f32,
                (h.ey() - 1) as f32,
                (h.ex(-1) + 1) as f32,
                (h.ey() + 1) as f32,
                &s(STEEL),
                N,
            );
            cv.px(h.ex(1), h.ey(), VOID);
            cv.line(19.0, 11.0, 21.0, 15.0, RED);
            mouth(cv, h, SHADE, 1);
        }
        // 25 Wren-7: Hush-touched scout drone, lens eye, antenna, static.
        25 => {
            cv.rect(3.0, 11.0, 7.0, 18.0, &lit(4.0, 12.0, 8.0, STEEL_RAMP), N);
            cv.rect(25.0, 11.0, 29.0, 18.0, &lit(26.0, 12.0, 8.0, STEEL_RAMP), N);
            torso(cv, STEEL_RAMP, 9.0);
            cv.ballr(16.0, 13.0, 7.0, 6.5, STEEL_RAMP, N);
            ring(cv, 16.0, 13.0, 3.5, 3.5, 1.0, CYAN);
            cv.px(16, 13, BONE);
            cv.vline(16, 3, 6, STEEL);
            cv.px(16, 2, ACID);
            static_fx(cv, 25, 14);
        }
        // 26 Ondra Pim: Concord ward, small face, helmet with cyan visor, freckles.
        26 => {
            torso(cv, STEEL_RAMP, 10.5);
            cv.px(16, 25, GOLD);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Small, SK_LIGHT);
            helmet(cv, h, STEEL_RAMP, CYAN);
            cv.tex(RUST, 15, 26, SK_LIGHT[1]);
            mouth(cv, h, SHADE, 1);
        }
        // 27 Null-Hand Benedek: Hush croupier, violet bow tie, static face, magenta card.
        27 => {
            torso(cv, CLOTH, 11.0);
            cv.rect(14.0, 19.0, 18.0, 20.0, &s(VIOLET), N);
            cv.rect(22.0, 21.0, 27.0, 28.0, &s(BONE), N);
            cv.px(24, 23, MAGENTA);
            cv.px(25, 24, MAGENTA);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Oval, SK_LIGHT);
            hair_cap(cv, h, CLOTH, 2.0);
            lens(cv, h.ex(-1), h.ey(), MAGENTA);
            cv.px(h.ex(1), h.ey(), VOID);
            for y in 6..19 {
                for x in 10..16 {
                    let v = cv.get(x, y);
                    if v != 0 && v != VOID && hash2(x, y, 27) % 100 < 45 {
                        cv.px(x, y, MAGENTA);
                    }
                }
            }
        }
        // 28 Cassander Finch: Pale Ledger loan-broker, violet waistcoat, quill.
        28 => {
            torso(cv, PALE, 11.0);
            cv.poly(
                &[(12.0, 20.0), (20.0, 20.0), (19.0, 31.0), (13.0, 31.0)],
                &lit(14.0, 22.0, 10.0, VIOLET_RAMP),
                N,
            );
            cv.line(24.0, 27.0, 28.0, 17.0, GOLD);
            cv.ballr(28.0, 15.0, 1.5, 2.5, PALE, N);
            neck(cv, SK_PALE);
            jaw(cv, Jaw::Oval, SK_PALE);
            hair_cap(cv, h, STEEL_RAMP, 1.0);
            eyes(cv, h, VIOLET);
            mouth(cv, h, SHADE, 1);
        }
        // 29 Pilgrim-broker Ysa Thorne: Wickless pilgrim, wide hat, lantern staff.
        29 => {
            torso(cv, CLOTH, 11.0);
            cv.rect(8.0, 24.0, 11.0, 27.0, &s(VIOLET), N);
            cv.vline(27, 9, 31, RUST);
            lantern(cv, 27, 5, ACID);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            cv.ell(16.0, 8.5, 9.0, 1.6, &s(VIOLET), N);
            cv.rect(12.0, 4.0, 20.0, 8.0, &lit(13.0, 4.0, 9.0, VIOLET_RAMP), N);
            cv.hline(12, 20, 7, GOLD);
            eyes(cv, h, VOID);
            mouth(cv, h, SHADE, 1);
        }
        // 30 Armourer Gunnar Scree: Rustchoir armourer, broad face, beard, leather apron, hammer.
        30 => {
            torso(cv, CLOTH, 12.0);
            cv.rect(9.0, 21.0, 23.0, 31.0, &lit(12.0, 22.0, 18.0, RUST_RAMP), N);
            cv.line(24.0, 20.0, 28.0, 30.0, SHADE);
            cv.rect(22.0, 14.0, 27.0, 17.0, &s(STEEL), N);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Broad, SK_DARK);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            cv.shape(
                &move |x: f32, y: f32| {
                    ((x - 16.0) / 4.5).powi(2) + ((y - 16.5) / 3.5).powi(2) <= 1.0 && y > 13.5
                },
                &lit(13.0, 14.0, 8.0, STEEL_RAMP),
                N,
            );
            eyes(cv, h, AMBER);
        }
        // 31 Sigil-binder Iris Teague: Wickless chip-binder, small face, rimless lenses, chip card.
        31 => {
            torso(cv, CLOTH, 11.0);
            collar_v(cv, VIOLET);
            cv.rect(23.0, 20.0, 28.0, 26.0, &s(VIOLET), N);
            cv.px(25, 22, MAGENTA);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Small, SK_LIGHT);
            hair_cap(cv, h, STEEL_RAMP, 0.0);
            lens(cv, h.ex(-1), h.ey(), CYAN);
            lens(cv, h.ex(1), h.ey(), CYAN);
            cv.line(11.0, 13.0, 9.0, 15.0, CYAN);
            cv.line(21.0, 13.0, 23.0, 15.0, CYAN);
            cv.px(11, 16, CYAN);
            mouth(cv, h, SHADE, 1);
        }
        // 32 Lumen-tapper Wexford Hale: Concord technician, cloth cap, head lamp, stubble, wrench.
        32 => {
            torso(cv, STEEL_RAMP, 11.0);
            cv.rect(8.0, 24.0, 24.0, 25.0, &s(GOLD), N);
            cv.line(24.0, 20.0, 28.0, 26.0, GOLD);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Oval, SK_DARK);
            hair_cap(cv, h, CLOTH, 0.0);
            cv.hline(10, 22, 9, STEEL);
            cv.rect(14.0, 8.0, 18.0, 9.0, &s(CYAN), N);
            eyes(cv, h, VOID);
            cv.tex(SHADE, 25, 33, SK_DARK[1]);
            mouth(cv, h, VOID, 1);
        }
        // 33 Warden Corporal Brisk Adair: Concord warden, square-jawed, cyan visor helmet, gold pauldrons.
        33 => {
            torso(cv, STEEL_RAMP, 12.0);
            cv.rect(10.0, 21.0, 22.0, 22.0, &s(CYAN), N);
            cv.ballr(7.0, 21.0, 3.5, 3.0, GOLD_RAMP, N);
            cv.ballr(25.0, 21.0, 3.5, 3.0, GOLD_RAMP, N);
            neck(cv, SK_LIGHT);
            jaw(cv, Jaw::Square, SK_LIGHT);
            helmet(cv, h, STEEL_RAMP, CYAN);
            cv.vline(16, 0, 4, STEEL);
            mouth(cv, h, VOID, 2);
        }
        // 34 Penitent Hask: Rustchoir penitent, square jaw, shaved crown, iron collar, slit eyes.
        34 => {
            torso(cv, CLOTH, 11.0);
            ring(cv, 16.0, 21.0, 6.5, 3.0, 1.0, STEEL);
            neck(cv, SK_DARK);
            jaw(cv, Jaw::Square, SK_DARK);
            cv.shape(
                &move |x: f32, y: f32| {
                    (x - 16.0).abs() > 4.2
                        && y < 12.5
                        && y > 4.0
                        && ((x - 16.0) / 5.5).powi(2) + ((y - 12.0) / 6.5).powi(2) <= 1.0
                },
                &s(STEEL),
                N,
            );
            cv.px(h.ex(-1), h.ey(), AMBER);
            cv.px(h.ex(1), h.ey(), AMBER);
        }
        // 35 Herald Vey-Unsung: Hush herald, cracked mirror mask, shard crown, static.
        _ => {
            torso(cv, VIOLET_RAMP, 11.0);
            cv.poly(
                &[(9.0, 6.0), (7.0, 0.0), (11.0, 4.0)],
                &lit(9.0, 3.0, 5.0, STEEL_RAMP),
                N,
            );
            cv.poly(
                &[(23.0, 6.0), (25.0, 0.0), (21.0, 4.0)],
                &lit(23.0, 3.0, 5.0, STEEL_RAMP),
                N,
            );
            cv.px(7, 0, MAGENTA);
            cv.px(25, 0, MAGENTA);
            neck(cv, SK_CORRUPT);
            jaw(cv, Jaw::Oval, SK_CORRUPT);
            hood(cv, h, VIOLET_RAMP, 5.0);
            mask(cv, h, BONE, MAGENTA);
            cv.line(14.0, 10.0, 17.0, 14.0, SHADE);
            static_fx(cv, 35, 10);
        }
    }
}

// ---------- heroes ----------

/// Dark trouser ramp shared by the hero legs and robes.
/// Dark trouser ramp shared by the hero legs.
const TROUSER: [u8; 3] = [4, 3, 2];
/// The Delver head: larger than the contact busts so the face reads at 40px.
const HERO_HEAD: Head = Head {
    cx: 16.0,
    cy: 10.0,
    rx: 4.4,
    ry: 4.8,
};

/// 32x32 Delver; the seed varies skin, hair, accent cloth, visor colour and scarf, the
/// archetype (0..6) the silhouette: Bruiser, Gunhand, Threadwright, Rigger, Mender, Shade.
/// Each class has its own headgear and held gear so the six read apart as silhouettes.
pub fn hero(seed: u32, archetype: u8) -> Bitmap {
    let mut cv = Cv::new(SZ, SZ);
    let r = hash(seed ^ 0x1D1E_0000);
    let skin = [SK_LIGHT, SK_DARK, SK_PALE, SK_ASH][(r % 4) as usize];
    let hair = [STEEL_RAMP, RUST_RAMP, VIOLET_RAMP, GOLD_RAMP][((r >> 4) % 4) as usize];
    let accent = [VIOLET_RAMP, RUST_RAMP, CYAN_RAMP, ACID_RAMP][((r >> 8) % 4) as usize];
    let visor = [CYAN, ACID, AMBER, MAGENTA][((r >> 12) % 4) as usize];
    let scarf = [RED, GOLD, MAGENTA, CYAN][((r >> 16) % 4) as usize];
    let h = HERO_HEAD;
    match archetype % 6 {
        // Bruiser: square steel plate, round pauldrons, cog-crested helmet, hammer on the shoulder.
        0 => {
            cv.rect(9.0, 22.0, 15.0, 30.0, &lit(10.0, 23.0, 10.0, STEEL_RAMP), N);
            cv.rect(
                17.0,
                22.0,
                23.0,
                30.0,
                &lit(18.0, 23.0, 10.0, STEEL_RAMP),
                N,
            );
            cv.rect(8.0, 27.0, 15.0, 30.0, &s(SHADE), N);
            cv.rect(17.0, 27.0, 24.0, 30.0, &s(SHADE), N);
            cv.rect(6.0, 14.0, 26.0, 24.0, &lit(10.0, 15.0, 16.0, STEEL_RAMP), N);
            cv.rect(11.0, 15.0, 21.0, 21.0, &s(STEEL_RAMP[1]), N);
            cv.hline(11, 21, 18, RUST);
            cv.px(16, 16, accent[2]);
            cv.hline(8, 24, 23, RUST);
            cv.px(16, 23, GOLD);
            cv.ballr(5.5, 15.0, 3.6, 3.2, STEEL_RAMP, N);
            cv.ballr(26.5, 15.0, 3.6, 3.2, STEEL_RAMP, N);
            cv.seg(26.0, 6.0, 25.0, 22.0, 0.6, &s(RUST), N);
            cv.rect(22.0, 1.0, 30.0, 6.0, &lit(24.0, 2.0, 9.0, STEEL_RAMP), N);
            cv.hline(23, 29, 5, SHADE);
            head(&mut cv, h, skin);
            helmet(&mut cv, h, hair, SHADE);
            cv.rect(15.0, 0.0, 17.0, 4.0, &s(RUST), N);
            eyes(&mut cv, h, visor);
        }
        // Gunhand: long flared coat, wide-brim hat, scarf, pistol held out to the right.
        1 => {
            cv.poly(
                &[(9.0, 14.0), (23.0, 14.0), (26.0, 30.0), (6.0, 30.0)],
                &lit(12.0, 16.0, 18.0, accent),
                N,
            );
            cv.vline(16, 17, 29, accent[0]);
            cv.rect(10.0, 28.0, 15.0, 30.0, &s(VOID), N);
            cv.rect(17.0, 28.0, 22.0, 30.0, &s(VOID), N);
            head(&mut cv, h, skin);
            hair_cap(&mut cv, h, hair, 1.5);
            cv.rect(11.0, 0.0, 21.0, 4.0, &lit(13.0, 1.0, 9.0, accent), N);
            cv.rect(6.0, 5.0, 26.0, 6.0, &lit(9.0, 4.0, 16.0, accent), N);
            cv.hline(11, 21, 4, scarf);
            cv.rect(12.0, 14.0, 20.0, 16.0, &s(scarf), N);
            eyes(&mut cv, h, visor);
            cv.seg(22.0, 18.0, 25.0, 20.0, 1.0, &s(accent[1]), N);
            cv.ballr(25.0, 20.0, 1.6, 1.6, skin, N);
            cv.rect(26.0, 18.0, 31.0, 20.0, &lit(27.0, 18.0, 6.0, STEEL_RAMP), N);
            cv.rect(27.0, 20.0, 28.0, 22.0, &s(RUST), N);
        }
        // Threadwright: pointed hood, tall robe, staff with a glowing orb, floating glyphs.
        2 => {
            cv.poly(
                &[(11.0, 14.0), (21.0, 14.0), (26.0, 30.0), (6.0, 30.0)],
                &lit(13.0, 16.0, 18.0, accent),
                N,
            );
            cv.rect(6.0, 26.0, 26.0, 30.0, &s(accent[1]), N);
            cv.hline(8, 24, 27, accent[2]);
            head(&mut cv, h, skin);
            hood(&mut cv, h, accent, 3.0);
            cv.poly(
                &[(10.0, 7.0), (22.0, 7.0), (16.0, 0.0)],
                &lit(15.0, 3.0, 8.0, accent),
                N,
            );
            eyes(&mut cv, h, visor);
            cv.vline(4, 13, 30, RUST);
            cv.ballr(4.0, 10.0, 2.2, 2.2, CYAN_RAMP, N);
            cv.ballr(9.0, 20.0, 1.8, 1.8, skin, N);
            glyph(&mut cv, 28, 9, visor);
            glyph(&mut cv, 28, 19, CYAN);
            glyph(&mut cv, 26, 27, visor);
        }
        // Rigger: steel backpack with a hovering drone, goggles, vest and a pipe wrench.
        3 => {
            cv.rect(
                18.0,
                11.0,
                27.0,
                23.0,
                &lit(20.0, 12.0, 10.0, STEEL_RAMP),
                N,
            );
            cv.vline(23, 13, 22, RUST);
            cv.line(27.0, 11.0, 25.0, 7.0, STEEL);
            cv.ballr(27.0, 5.0, 2.4, 2.1, STEEL_RAMP, N);
            cv.px(27, 5, visor);
            cv.rect(10.0, 23.0, 15.0, 30.0, &lit(11.0, 24.0, 8.0, TROUSER), N);
            cv.rect(17.0, 23.0, 22.0, 30.0, &lit(18.0, 24.0, 8.0, TROUSER), N);
            cv.rect(9.0, 28.0, 15.0, 30.0, &s(VOID), N);
            cv.rect(17.0, 28.0, 23.0, 30.0, &s(VOID), N);
            cv.rect(9.0, 13.0, 21.0, 24.0, &lit(12.0, 14.0, 14.0, accent), N);
            cv.rect(10.0, 18.0, 13.0, 21.0, &s(SHADE), N);
            cv.rect(17.0, 18.0, 20.0, 21.0, &s(SHADE), N);
            cv.line(9.0, 20.0, 5.0, 27.0, RUST);
            cv.ballr(4.5, 28.0, 1.6, 1.6, STEEL_RAMP, N);
            head(&mut cv, h, skin);
            hair_cap(&mut cv, h, hair, 0.0);
            glasses(&mut cv, h, STEEL, visor);
        }
        // Mender: white field coat with a red cross, nurse cap, satchel, injector in hand.
        4 => {
            cv.rect(10.0, 23.0, 15.0, 30.0, &lit(11.0, 24.0, 8.0, TROUSER), N);
            cv.rect(17.0, 23.0, 22.0, 30.0, &lit(18.0, 24.0, 8.0, TROUSER), N);
            cv.rect(9.0, 28.0, 15.0, 30.0, &s(VOID), N);
            cv.rect(17.0, 28.0, 23.0, 30.0, &s(VOID), N);
            cv.poly(
                &[(9.0, 14.0), (23.0, 14.0), (24.0, 25.0), (8.0, 25.0)],
                &lit(11.0, 15.0, 14.0, PALE),
                N,
            );
            cv.poly(&[(13.0, 14.0), (19.0, 14.0), (16.0, 19.0)], &s(PALE[1]), N);
            cv.vline(16, 19, 24, RED);
            cv.hline(14, 18, 21, RED);
            cv.line(11.0, 14.0, 21.0, 24.0, CYAN);
            cv.rect(20.0, 19.0, 25.0, 25.0, &s(RUST), N);
            cv.rect(26.0, 9.0, 28.0, 17.0, &lit(26.0, 10.0, 6.0, PALE), N);
            cv.px(27, 18, CYAN);
            cv.px(27, 19, CYAN);
            ring(&mut cv, 6.0, 17.0, 3.0, 4.5, 1.0, CYAN);
            head(&mut cv, h, skin);
            hair_cap(&mut cv, h, hair, 0.0);
            cv.rect(11.0, 1.0, 21.0, 4.0, &lit(13.0, 2.0, 10.0, PALE), N);
            cv.hline(11, 21, 4, SHADE);
            cv.px(16, 2, RED);
            eyes(&mut cv, h, visor);
        }
        // Shade: high-collared cloak with violet shimmer, deep hood and a drawn blade.
        _ => {
            cv.poly(
                &[(9.0, 13.0), (23.0, 13.0), (27.0, 31.0), (5.0, 31.0)],
                &lit(12.0, 16.0, 18.0, accent),
                N,
            );
            cv.tex(visor, 7, seed, accent[1]);
            cv.poly(
                &[(12.0, 13.0), (20.0, 13.0), (16.0, 19.0)],
                &s(accent[0]),
                N,
            );
            cv.ballr(8.5, 15.0, 2.6, 2.2, accent, N);
            cv.ballr(23.5, 15.0, 2.6, 2.2, accent, N);
            head(&mut cv, h, skin);
            hood(&mut cv, h, accent, 6.0);
            eyes(&mut cv, h, visor);
            cv.line(26.0, 24.0, 28.0, 3.0, BONE);
            cv.px(28, 2, visor);
            cv.ballr(25.5, 24.0, 1.5, 1.5, skin, N);
            cv.px(25, 26, RUST);
            cv.px(26, 26, RUST);
        }
    }
    hero_rim(&mut cv);
    cv.halo(O);
    cv.done()
}

/// Rim light: lit highlight on the top and left edges of the figure, so the silhouette separates
/// from dark backdrops. Dithered so it reads as light, not as an outline.
fn hero_rim(cv: &mut Cv) {
    let (w, h) = (cv.b.w as i32, cv.b.h as i32);
    let snap = cv.b.clone();
    for y in 0..h {
        for x in 0..w {
            let v = snap.get(x, y);
            if v != 0
                && v != VOID
                && (snap.get(x, y - 1) == 0 || snap.get(x - 1, y) == 0)
                && bay(x, y) < 11
            {
                cv.px(x, y, BONE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_are_32px_busts_and_pairwise_distinct() {
        let all: Vec<Bitmap> = (0..36).map(contact).collect();
        for (i, b) in all.iter().enumerate() {
            assert_eq!((b.w, b.h), (32, 32), "contact {i} size");
            assert!(
                b.filled() > 200,
                "contact {i} has only {} filled pixels",
                b.filled()
            );
        }
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j], "contacts {i} and {j} are identical");
            }
        }
    }

    #[test]
    fn heroes_differ_by_archetype_and_seed() {
        let arch: Vec<Bitmap> = (0..6).map(|a| hero(1, a)).collect();
        for (a, b) in arch.iter().enumerate() {
            assert_eq!((b.w, b.h), (32, 32));
            assert!(b.filled() > 200, "archetype {a} too sparse");
        }
        for i in 0..arch.len() {
            for j in i + 1..arch.len() {
                assert_ne!(arch[i], arch[j], "archetypes {i} and {j} are identical");
            }
        }
        for a in 0..6 {
            assert_ne!(hero(1, a), hero(2, a), "seed does not change archetype {a}");
            assert_eq!(hero(1, a), hero(1, a), "hero is not deterministic");
        }
    }
}

#[cfg(test)]
mod head_silhouettes {
    use super::*;

    #[test]
    fn contact_head_silhouettes_are_pairwise_distinct() {
        let mask = |id: u8| -> Vec<bool> {
            let b = contact(id);
            (0..=18)
                .flat_map(|y| (0..32).map(move |x| (x, y)))
                .map(|(x, y)| b.get(x, y) != 0)
                .collect()
        };
        for i in 0..36u8 {
            for j in i + 1..36u8 {
                if mask(i) == mask(j) {
                    panic!("contacts {i} and {j} share a head silhouette");
                }
            }
        }
    }
}

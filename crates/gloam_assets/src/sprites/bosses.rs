//! Boss portraits (48x48, transparent background) and campaign ending scenes (160x90, opaque).
//! Hand-authored procedural pixel art built with the `Cv` toolkit. Fully deterministic.
use super::canvas::{
    ACID_RAMP, CYAN_RAMP, Cv, FLESH_RAMP, GOLD_RAMP, MAGENTA_RAMP, NONE, RUST_RAMP, STEEL_RAMP,
    bay, dth, hash2, lit, s,
};
use crate::Bitmap;
use crate::pal::*;
use std::f32::consts::PI;

/// Outline the silhouette in void and optionally add a neon glow ring outside it.
fn fin(mut cv: Cv, glow: u8) -> Bitmap {
    cv.halo(VOID);
    if glow != NONE {
        cv.halo(glow);
    }
    cv.done()
}

/// Gear silhouette test. `sy` > 1 squashes the gear vertically (fallen gear).
fn gear(
    cx: f32,
    cy: f32,
    r: f32,
    teeth: u32,
    ph: f32,
    sy: f32,
) -> impl Fn(f32, f32) -> bool + Copy {
    move |x, y| {
        let (dx, dy) = (x - cx, (y - cy) / sy);
        let d = (dx * dx + dy * dy).sqrt();
        let a = dy.atan2(dx) + ph;
        let t = (a * teeth as f32 / (2.0 * PI)).rem_euclid(1.0);
        let rr = if t < 0.5 { r } else { r - 2.5 };
        d <= rr && d >= r * 0.3
    }
}

pub fn boss(id: u8) -> Bitmap {
    match id {
        0 => brineheart(),
        1 => tollkeeper(),
        2 => slag_baron(),
        3 => mothergear(),
        4 => index(),
        5 => sable_quill(),
        6 => lumen_glass(),
        7 => eternal_choir(),
        8 => holt(),
        _ => hush(),
    }
}

pub fn ending(kind: u8) -> Bitmap {
    match kind {
        0 => ending_victory(),
        1 => ending_severed(),
        2 => ending_claimed(),
        _ => ending_defeat(),
    }
}

// ---------------------------------------------------------------- bosses

fn brineheart() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    // Feeder pipes running out of the heart.
    for &(x, y) in &[
        (3.0, 9.0),
        (45.0, 7.0),
        (2.0, 35.0),
        (46.0, 37.0),
        (24.0, 1.0),
    ] {
        cv.seg(24.0, 24.0, x, y, 1.5, &s(RUST), VOID);
    }
    for &(x, y) in &[(4.0, 9.0), (44.0, 7.0)] {
        cv.ell(x, y, 2.0, 2.0, &s(STEEL), VOID); // valve nodes
    }
    let flesh = lit(19.0, 14.0, 24.0, CYAN_RAMP);
    let body = move |x: i32, y: i32| -> u8 {
        let d = (x as f32 - 24.0).hypot(y as f32 - 24.0);
        if d < 6.5 {
            if bay(x, y) < 9 { AMBER } else { GOLD }
        } else if (x + 2 * y).rem_euclid(9) == 0 {
            TEAL
        } else {
            flesh(x, y)
        }
    };
    cv.ell(17.0, 19.0, 11.0, 10.0, &body, NONE);
    cv.ell(31.0, 19.0, 11.0, 10.0, &body, NONE);
    cv.poly(&[(7.0, 21.0), (41.0, 21.0), (24.0, 42.0)], &body, NONE);
    // Pulse ring around the core.
    cv.shape(
        &|x: f32, y: f32| (11.5..=12.6).contains(&(x - 24.0).hypot(y - 24.0)),
        &s(ACID),
        NONE,
    );
    // Leeches hanging from the underside.
    for &(x, len) in &[(13.0, 6.0), (24.0, 8.0), (35.0, 5.0)] {
        cv.chain(
            &[
                (x, 36.0, 2.0),
                (x - 1.0, 36.0 + len * 0.6, 1.6),
                (x + 1.0, 36.0 + len, 1.2),
            ],
            &s(ACID),
            VOID,
        );
    }
    fin(cv, CYAN)
}

fn tollkeeper() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let st = lit(22.0, 12.0, 30.0, STEEL_RAMP);
    cv.rect(16.0, 28.0, 22.0, 42.0, &st, VOID); // legs
    cv.rect(26.0, 28.0, 32.0, 42.0, &st, VOID);
    cv.rect(11.0, 42.0, 23.0, 46.0, &s(RUST), VOID); // feet
    cv.rect(25.0, 42.0, 37.0, 46.0, &s(RUST), VOID);
    cv.rect(8.0, 21.0, 12.0, 34.0, &st, VOID); // left arm
    cv.rect(9.0, 13.0, 15.0, 22.0, &st, VOID); // left pauldron
    cv.rect(15.0, 13.0, 33.0, 29.0, &st, VOID); // torso
    cv.rect(33.0, 13.0, 39.0, 22.0, &st, VOID); // right pauldron
    cv.hline(16, 32, 24, VOID); // plate seams
    cv.hline(16, 32, 17, VOID);
    // Toll-gate boom: hazard-striped arm with a gate post.
    cv.rect(
        36.0,
        15.0,
        45.0,
        18.0,
        &|x: i32, _y: i32| -> u8 { if (x / 3) % 2 == 0 { AMBER } else { VOID } },
        VOID,
    );
    cv.rect(
        43.0,
        8.0,
        47.0,
        40.0,
        &|_x: i32, y: i32| -> u8 { if y % 6 < 2 { AMBER } else { SHADE } },
        VOID,
    );
    // Head with a red optic visor.
    cv.poly(
        &[(19.0, 6.0), (29.0, 6.0), (31.0, 13.0), (17.0, 13.0)],
        &st,
        VOID,
    );
    cv.poly(&[(22.0, 1.0), (26.0, 1.0), (24.0, 5.0)], &s(RED), VOID);
    cv.rect(19.0, 8.0, 29.0, 10.0, &s(VOID), NONE);
    cv.ell(21.5, 9.0, 1.4, 1.2, &s(RED), NONE);
    cv.ell(26.5, 9.0, 1.4, 1.2, &s(RED), NONE);
    // Chest core.
    cv.ell(
        24.0,
        21.0,
        3.6,
        3.6,
        &lit(23.0, 20.0, 5.0, [RED, RED, AMBER]),
        VOID,
    );
    fin(cv, RED)
}

fn slag_baron() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let rust = lit(18.0, 28.0, 22.0, RUST_RAMP);
    let skin = lit(20.0, 12.0, 16.0, FLESH_RAMP);
    // Chain and wrecking ball on the left, shackle on the right.
    for i in 0..8 {
        let t = i as f32;
        cv.ell(7.0 - t * 0.2, 32.0 + t * 1.6, 1.3, 1.7, &s(STEEL), VOID);
    }
    cv.ell(6.0, 46.0, 3.0, 3.0, &lit(5.0, 45.0, 4.0, STEEL_RAMP), VOID);
    cv.ell(41.0, 30.0, 2.0, 2.0, &s(STEEL), VOID);
    // Furnace body with a molten mouth.
    cv.ell(24.0, 33.0, 15.0, 12.0, &rust, VOID);
    cv.ell(
        24.0,
        35.0,
        8.0,
        4.5,
        &lit(24.0, 35.0, 9.0, [RED, AMBER, GOLD]),
        VOID,
    );
    for x in [18, 22, 26, 30] {
        cv.vline(x, 31, 38, VOID); // grate bars
    }
    // Fused human torso, arms and head.
    cv.ell(24.0, 21.0, 10.0, 9.0, &skin, VOID);
    cv.seg(14.0, 18.0, 7.0, 31.0, 2.6, &skin, VOID);
    cv.seg(34.0, 18.0, 41.0, 30.0, 2.6, &skin, VOID);
    cv.hline(14, 34, 28, VOID); // seam where flesh meets the furnace
    cv.ell(24.0, 6.0, 5.0, 5.5, &skin, VOID);
    cv.ell(24.0, 3.5, 5.4, 3.0, &s(SHADE), NONE); // soot hair
    cv.px(22, 6, AMBER);
    cv.px(26, 6, AMBER);
    // Molten drips and sparks.
    for &(x, y) in &[(12.0, 42.0), (33.0, 43.0), (24.0, 45.0)] {
        cv.seg(x, y - 3.0, x, y, 0.6, &s(AMBER), NONE);
    }
    for i in 0..12 {
        let h = hash2(i, 3, 17);
        let (x, y) = (2 + (h % 44) as i32, 2 + ((h / 61) % 30) as i32);
        if cv.get(x, y) == 0 {
            cv.px(x, y, GOLD);
        }
    }
    fin(cv, AMBER)
}

fn mothergear() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    // Tendrils writhing out behind the gears.
    for &(x, y) in &[(3.0, 5.0), (45.0, 4.0), (46.0, 44.0), (4.0, 44.0)] {
        cv.seg(24.0, 22.0, x, y, 1.0, &s(MAGENTA), VOID);
    }
    cv.shape(
        &gear(38.0, 36.0, 9.0, 7, 0.4, 1.0),
        &lit(36.0, 33.0, 8.0, STEEL_RAMP),
        VOID,
    );
    cv.shape(
        &gear(7.0, 39.0, 6.0, 6, 0.2, 1.0),
        &lit(5.0, 37.0, 6.0, STEEL_RAMP),
        VOID,
    );
    cv.shape(
        &gear(22.0, 22.0, 17.0, 9, 0.0, 1.0),
        &lit(14.0, 14.0, 26.0, STEEL_RAMP),
        VOID,
    );
    cv.shape(
        &gear(22.0, 22.0, 12.0, 9, 0.35, 1.0),
        &lit(16.0, 16.0, 18.0, RUST_RAMP),
        VOID,
    );
    // Spokes and hub.
    for k in 0..3 {
        let a = k as f32 * 2.0944 + 0.5;
        cv.seg(
            22.0 + 4.0 * a.cos(),
            22.0 + 4.0 * a.sin(),
            22.0 + 12.0 * a.cos(),
            22.0 + 12.0 * a.sin(),
            1.0,
            &s(STEEL),
            VOID,
        );
    }
    cv.ell(22.0, 22.0, 5.0, 5.0, &lit(22.0, 22.0, 6.0, ACID_RAMP), VOID);
    // Arms reaching out over the gears.
    cv.chain(
        &[
            (30.0, 14.0, 1.2),
            (38.0, 8.0, 1.0),
            (45.0, 13.0, 0.8),
            (42.0, 20.0, 0.6),
        ],
        &s(MAGENTA),
        VOID,
    );
    cv.chain(
        &[(12.0, 30.0, 1.0), (4.0, 26.0, 0.9), (2.0, 16.0, 0.7)],
        &s(MAGENTA),
        VOID,
    );
    fin(cv, MAGENTA)
}

fn index() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    cv.ell(24.0, 46.0, 14.0, 2.0, &dth(ACID, CLEAR, 5), NONE); // hover shadow
    cv.vline(24, 0, 3, STEEL);
    cv.px(24, 0, ACID);
    // Monolith of shelves with data cards; darker scanline rows.
    let shelf = |x: i32, y: i32| -> u8 {
        let band = (y - 4).div_euclid(8);
        let row = (y - 4).rem_euclid(8);
        if row == 0 {
            return SHADE;
        }
        let inside_card =
            (2..=5).contains(&row) && (14..34).contains(&x) && (x - 14).rem_euclid(5) != 4;
        if inside_card {
            [CYAN, ACID, AMBER, BONE][(hash2((x - 14).div_euclid(5), band, 3) % 4) as usize]
        } else if y % 2 == 0 {
            DEEP
        } else {
            SHADE
        }
    };
    cv.rect(12.0, 4.0, 36.0, 44.0, &shelf, VOID);
    // Single eye-lens.
    let lens = |x: i32, y: i32| -> u8 {
        let d = (x as f32 - 24.0).hypot(y as f32 - 24.0);
        if d < 1.8 {
            BONE
        } else if d < 3.4 {
            VOID
        } else if d < 5.0 {
            ACID
        } else {
            TEAL
        }
    };
    cv.ell(24.0, 24.0, 6.0, 6.0, &lens, VOID);
    fin(cv, ACID)
}

fn sable_quill() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let (cx, cy) = (24.0, 26.0);
    // Scalpel limbs fanning out from the vat.
    for &(x, y) in &[
        (3.0, 6.0),
        (45.0, 5.0),
        (2.0, 30.0),
        (46.0, 30.0),
        (9.0, 46.0),
        (40.0, 46.0),
    ] {
        cv.seg(cx, cy, x, y, 0.9, &s(STEEL), VOID);
        let (dx, dy) = (x - cx, y - cy);
        let l = dx.hypot(dy);
        let (ux, uy) = (dx / l, dy / l);
        let (nx, ny) = (-uy, ux);
        let (bx, by) = (x - ux * 7.0, y - uy * 7.0);
        cv.poly(
            &[
                (x, y),
                (bx + nx * 1.6, by + ny * 1.6),
                (bx - nx * 1.6, by - ny * 1.6),
            ],
            &s(BONE),
            NONE,
        );
    }
    // Vat of sickly fluid.
    let fluid = |x: i32, y: i32| -> u8 {
        if hash2(x, y, 5).is_multiple_of(37) {
            BONE
        } else if bay(x, y) < (y - 16) * 16 / 28 {
            TEAL
        } else {
            ACID
        }
    };
    cv.rect(15.0, 16.0, 33.0, 44.0, &fluid, VOID);
    // Figure suspended in the vat: coat, mask and surgical cap.
    cv.poly(
        &[(20.0, 18.0), (28.0, 18.0), (31.0, 34.0), (17.0, 34.0)],
        &s(SHADE),
        NONE,
    );
    cv.ell(24.0, 9.0, 4.0, 4.5, &s(SKIN), VOID);
    cv.ell(24.0, 6.5, 4.6, 2.8, &s(BONE), VOID);
    cv.rect(21.0, 9.0, 27.0, 12.0, &s(SHADE), NONE);
    cv.px(22, 8, ACID);
    cv.px(26, 8, ACID);
    cv.rect(
        13.0,
        14.0,
        35.0,
        17.0,
        &lit(20.0, 13.0, 22.0, STEEL_RAMP),
        VOID,
    ); // vat lid
    cv.vline(18, 19, 42, BONE); // glass highlight
    cv.vline(30, 19, 40, STEEL);
    fin(cv, ACID)
}

fn lumen_glass() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let pane = |x: i32, y: i32| -> u8 {
        if x % 5 == 0 || y % 5 == 0 {
            return GOLD;
        }
        [CYAN, MAGENTA, VIOLET, AMBER][(hash2(x / 5, y / 5, 11) % 4) as usize]
    };
    let robe = |x: i32, y: i32| -> u8 {
        if x % 5 == 0 || y % 5 == 0 {
            GOLD
        } else if hash2(x / 5, y / 5, 12).is_multiple_of(3) {
            MAGENTA
        } else {
            VIOLET
        }
    };
    // Stained-glass wings.
    cv.poly(
        &[(16.0, 20.0), (2.0, 6.0), (4.0, 38.0), (18.0, 42.0)],
        &pane,
        VOID,
    );
    cv.poly(
        &[(32.0, 20.0), (46.0, 6.0), (44.0, 38.0), (30.0, 42.0)],
        &pane,
        VOID,
    );
    // Robe.
    cv.poly(
        &[(17.0, 16.0), (31.0, 16.0), (39.0, 46.0), (9.0, 46.0)],
        &robe,
        VOID,
    );
    // Head and hands.
    cv.ell(
        24.0,
        13.0,
        4.6,
        5.2,
        &lit(22.0, 11.0, 8.0, [SKIN, SKIN, BONE]),
        VOID,
    );
    cv.px(22, 13, VOID);
    cv.px(26, 13, VOID);
    cv.ell(18.0, 27.0, 2.5, 2.5, &s(SKIN), VOID);
    cv.ell(30.0, 27.0, 2.5, 2.5, &s(SKIN), VOID);
    // Chest sigil and gold halo.
    cv.ell(
        24.0,
        24.0,
        3.5,
        3.5,
        &lit(24.0, 24.0, 4.0, [GOLD, GOLD, BONE]),
        VOID,
    );
    cv.shape(
        &|x: f32, y: f32| {
            let e = ((x - 24.0) / 8.5).powi(2) + ((y - 3.0) / 2.6).powi(2);
            (0.6..=1.0).contains(&e)
        },
        &s(GOLD),
        NONE,
    );
    fin(cv, VIOLET)
}

fn eternal_choir() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let (cx, cy) = (24.0, 24.0);
    // Resonance ring.
    cv.shape(
        &|x: f32, y: f32| (14.3..=15.6).contains(&(x - cx).hypot(y - cy)),
        &s(VIOLET),
        NONE,
    );
    // Organ pipes rising from a manual bar.
    cv.rect(
        13.0,
        34.0,
        35.0,
        37.0,
        &lit(24.0, 35.0, 12.0, MAGENTA_RAMP),
        VOID,
    );
    for &(x, top) in &[
        (16.0, 26.0),
        (20.0, 19.0),
        (24.0, 15.0),
        (28.0, 19.0),
        (32.0, 26.0),
    ] {
        cv.rect(
            x - 1.5,
            top,
            x + 1.5,
            34.0,
            &lit(x - 1.0, top, 10.0, MAGENTA_RAMP),
            VOID,
        );
        cv.ell(x, top, 1.5, 1.0, &s(MAGENTA), VOID);
    }
    // Ring of singing faces.
    for k in 0..8 {
        let a = -PI / 2.0 + k as f32 * PI / 4.0;
        let (fx, fy) = (cx + 15.0 * a.cos(), cy + 15.0 * a.sin());
        cv.ell(
            fx,
            fy,
            3.2,
            3.6,
            &lit(fx - 1.0, fy - 1.0, 6.0, [SHADE, BONE, BONE]),
            VOID,
        );
        let (ix, iy) = (fx as i32, fy as i32);
        cv.px(ix - 1, iy - 1, VOID);
        cv.px(ix + 1, iy - 1, VOID);
        cv.hline(ix - 1, ix + 1, iy + 1, VOID); // open mouth
    }
    fin(cv, MAGENTA)
}

fn holt() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    let plate = lit(18.0, 14.0, 26.0, STEEL_RAMP);
    // Cape.
    cv.poly(
        &[(9.0, 14.0), (39.0, 14.0), (44.0, 46.0), (4.0, 46.0)],
        &s(DEEP),
        VOID,
    );
    // Legs with gold knee trim.
    cv.rect(15.0, 33.0, 22.0, 46.0, &plate, VOID);
    cv.rect(26.0, 33.0, 33.0, 46.0, &plate, VOID);
    cv.hline(15, 22, 38, GOLD);
    cv.hline(26, 33, 38, GOLD);
    // Torso with gold trim.
    cv.poly(
        &[(14.0, 14.0), (34.0, 14.0), (32.0, 34.0), (16.0, 34.0)],
        &plate,
        VOID,
    );
    cv.vline(24, 17, 33, GOLD);
    cv.hline(16, 32, 17, GOLD);
    // Shield-cell pauldrons.
    cv.ell(10.0, 17.0, 6.5, 6.0, &plate, VOID);
    cv.ell(10.0, 17.0, 3.8, 3.6, &s(GOLD), NONE);
    cv.ell(10.0, 17.0, 2.4, 2.2, &lit(9.0, 16.0, 4.0, CYAN_RAMP), NONE);
    cv.ell(38.0, 17.0, 6.5, 6.0, &plate, VOID);
    cv.ell(38.0, 17.0, 3.8, 3.6, &s(GOLD), NONE);
    cv.ell(38.0, 17.0, 2.4, 2.2, &lit(37.0, 16.0, 4.0, CYAN_RAMP), NONE);
    // Left arm.
    cv.rect(7.0, 22.0, 12.0, 34.0, &plate, VOID);
    cv.ell(9.5, 35.0, 2.2, 2.2, &s(GOLD), VOID);
    // Helmet with visor slit and crest.
    cv.ell(24.0, 9.0, 6.5, 6.5, &plate, VOID);
    cv.rect(
        19.0,
        9.0,
        29.0,
        11.0,
        &|x: i32, y: i32| -> u8 { if (x + y) % 3 == 0 { VOID } else { GOLD } },
        VOID,
    );
    cv.poly(
        &[(22.0, 2.0), (26.0, 2.0), (27.0, 5.0), (21.0, 5.0)],
        &s(GOLD),
        VOID,
    );
    // Rail rifle braced across the right arm.
    cv.seg(20.0, 30.0, 27.0, 29.0, 2.0, &s(RUST), VOID);
    cv.seg(
        26.0,
        28.0,
        46.0,
        16.0,
        1.2,
        &lit(30.0, 22.0, 20.0, STEEL_RAMP),
        VOID,
    );
    cv.line(28.0, 26.0, 45.0, 14.0, CYAN);
    cv.ell(46.0, 16.0, 1.6, 1.6, &s(GOLD), VOID);
    cv.ell(36.0, 25.0, 2.6, 2.6, &plate, VOID);
    fin(cv, GOLD)
}

fn hush() -> Bitmap {
    let mut cv = Cv::new(48, 48);
    // Phase-shifted ghost of the mass.
    cv.ell(28.0, 25.0, 18.0, 17.0, &dth(MAGENTA, CLEAR, 4), NONE);
    // Antennae with bulb tips.
    for &(x, y, bx, by) in &[
        (17.0, 12.0, 9.0, 3.0),
        (31.0, 12.0, 39.0, 3.0),
        (24.0, 9.0, 24.0, 2.0),
    ] {
        cv.seg(x, y, bx, by, 0.7, &s(MAGENTA), NONE);
        cv.ell(bx, by, 1.6, 1.6, &s(BONE), NONE);
    }
    // Void mass with static speckle.
    let mass = |x: i32, y: i32| -> u8 {
        if hash2(x, y, 9).is_multiple_of(14) {
            MAGENTA
        } else if hash2(x, y, 4).is_multiple_of(5) {
            DEEP
        } else {
            VOID
        }
    };
    cv.ell(24.0, 26.0, 17.0, 16.0, &mass, VOID);
    // Scattered eyes.
    for j in 0..5 {
        for k in 0..5 {
            let h = hash2(k, j, 77);
            let ex = 10.0 + k as f32 * 7.0 + (h % 3) as f32;
            let ey = 12.0 + j as f32 * 6.5 + ((h / 3) % 3) as f32;
            if ((ex - 24.0) / 15.0).powi(2) + ((ey - 26.0) / 14.0).powi(2) > 0.85 {
                continue;
            }
            let c = if h.is_multiple_of(4) { BONE } else { MAGENTA };
            cv.ell(ex, ey, 1.4, 1.4, &s(c), NONE);
            cv.px(ex as i32, ey as i32, VOID);
        }
    }
    // Static tendrils dropping from the base.
    for k in 0..5 {
        let (mut x, mut y) = (8 + k * 8, 40);
        for step in 0..3 {
            let nx = x + (hash2(k, step, 6) % 5) as i32 - 2;
            let ny = y + 2;
            cv.line(x as f32, y as f32, nx as f32, ny as f32, MAGENTA);
            x = nx;
            y = ny;
        }
    }
    // Glitch row shifts.
    cv.shift_rows(20, 23, 3);
    cv.shift_rows(31, 33, -2);
    fin(cv, MAGENTA)
}

// ---------------------------------------------------------------- endings

/// Small Delver silhouette standing with feet at `y`; `lamp` is the lantern colour.
fn delver(cv: &mut Cv, x: f32, y: f32, lamp: u8) {
    cv.ell(x, y - 13.0, 2.4, 2.8, &s(VOID), CYAN); // head
    cv.poly(
        &[
            (x - 3.5, y - 9.0),
            (x + 3.5, y - 9.0),
            (x + 2.5, y - 2.0),
            (x - 2.5, y - 2.0),
        ],
        &s(VOID),
        NONE,
    );
    cv.rect(x - 2.5, y - 2.0, x - 0.5, y, &s(VOID), NONE);
    cv.rect(x + 0.5, y - 2.0, x + 2.5, y, &s(VOID), NONE);
    cv.seg(x + 3.0, y - 8.0, x + 6.0, y - 4.0, 0.8, &s(VOID), NONE);
    cv.ell(x + 6.5, y - 4.5, 1.3, 1.3, &s(lamp), NONE);
}

fn ending_victory() -> Bitmap {
    let mut cv = Cv::new(160, 90);
    cv.backdrop(&Cv::vgrad(VOID, DEEP, 90));
    for y in 0..60 {
        for x in 0..160 {
            if hash2(x, y, 31).is_multiple_of(97) {
                cv.px(x, y, CYAN);
            }
        }
    }
    // Lit stairwell: cyan at the top dissolving to amber at the bottom.
    let glow = |x: i32, y: i32| -> u8 {
        let lvl = ((y - 30) * 16 / 60).clamp(0, 15);
        if bay(x, y) < lvl { AMBER } else { CYAN }
    };
    // Doorway haze behind the Delvers so their silhouettes read.
    cv.ell(80.0, 22.0, 34.0, 16.0, &dth(TEAL, VIOLET, 7), NONE);
    cv.poly(
        &[(70.0, 30.0), (90.0, 30.0), (120.0, 90.0), (40.0, 90.0)],
        &glow,
        NONE,
    );
    // Descending steps inside the light.
    for k in 0..6 {
        let y = 40.0 + k as f32 * 8.0;
        let xl = 70.0 - (y - 30.0) * 0.5;
        let xr = 90.0 + (y - 30.0) * 0.5;
        cv.hline(xl as i32 + 2, xr as i32 - 2, y as i32, DEEP);
        cv.hline(xl as i32 + 2, xr as i32 - 2, y as i32 + 1, VOID);
    }
    cv.line(70.0, 30.0, 40.0, 90.0, BONE);
    cv.line(90.0, 30.0, 120.0, 90.0, BONE);
    // Two Delvers at the top of the stair.
    cv.ell(66.0, 24.0, 5.0, 4.0, &dth(AMBER, DEEP, 4), NONE);
    delver(&mut cv, 60.0, 30.0, AMBER);
    delver(&mut cv, 99.0, 30.0, ACID);
    cv.done()
}

fn ending_severed() -> Bitmap {
    let mut cv = Cv::new(160, 90);
    cv.backdrop(&Cv::vgrad(DEEP, VIOLET, 90));
    // Dawn light on the horizon.
    cv.ell(
        118.0,
        74.0,
        60.0,
        22.0,
        &lit(118.0, 74.0, 62.0, [VIOLET, AMBER, GOLD]),
        NONE,
    );
    // Dark city skyline with sparse lit windows.
    let mut x = 0;
    while x < 160 {
        let h = 8 + (hash2(x / 5, 0, 3) % 24) as i32;
        let windows = |px: i32, py: i32| -> u8 {
            if hash2(px, py, 9).is_multiple_of(31) {
                CYAN
            } else {
                VOID
            }
        };
        cv.rect(
            x as f32,
            (90 - h) as f32,
            (x + 4) as f32,
            90.0,
            &windows,
            NONE,
        );
        x += 5;
    }
    // Shattered lattice pillars, fading into the light below.
    crystal(&mut cv, 22.0, 14.0, 80.0, 6.0);
    crystal(&mut cv, 52.0, 6.0, 84.0, 6.0);
    crystal(&mut cv, 80.0, 10.0, 40.0, 6.0); // upper fragment, severed
    crystal(&mut cv, 80.0, 50.0, 86.0, 5.0); // lower fragment
    crystal(&mut cv, 110.0, 18.0, 80.0, 6.0);
    crystal(&mut cv, 138.0, 26.0, 84.0, 5.0);
    // Floating shards from the cut.
    for &(x, y) in &[(74.0, 44.0), (88.0, 46.0), (84.0, 36.0), (70.0, 40.0)] {
        cv.poly(
            &[(x, y), (x + 2.0, y + 3.0), (x - 1.0, y + 4.0)],
            &s(CYAN),
            VOID,
        );
    }
    cv.done()
}

fn crystal(cv: &mut Cv, cx: f32, top: f32, bot: f32, w: f32) {
    let ramp = lit(cx - 2.0, top + (bot - top) * 0.25, 40.0, CYAN_RAMP);
    let fade = move |x: i32, y: i32| -> u8 {
        let t = (y as f32 - top) / (bot - top);
        if t > 0.55 && bay(x, y) < ((t - 0.55) * 30.0) as i32 {
            VIOLET
        } else {
            ramp(x, y)
        }
    };
    let (m1, m2) = (top + 8.0, bot - 8.0);
    cv.poly(
        &[
            (cx - w * 0.5, top),
            (cx + w * 0.5, top),
            (cx + w, m1),
            (cx + w, m2),
            (cx + w * 0.5, bot),
            (cx - w * 0.5, bot),
            (cx - w, m2),
            (cx - w, m1),
        ],
        &fade,
        VOID,
    );
}

fn ending_claimed() -> Bitmap {
    let mut cv = Cv::new(160, 90);
    cv.backdrop(&Cv::vgrad(VOID, SHADE, 90));
    // Concord tower: a tapering spire banded in gold.
    let tower_ramp = lit(72.0, 30.0, 60.0, [STEEL, BONE, BONE]);
    let tower = move |x: i32, y: i32| -> u8 {
        if y % 8 == 0 {
            GOLD
        } else if (x - 80).abs() <= 1 {
            BONE
        } else {
            tower_ramp(x, y)
        }
    };
    cv.poly(
        &[(76.0, 12.0), (84.0, 12.0), (92.0, 88.0), (68.0, 88.0)],
        &tower,
        VOID,
    );
    // Crown ring and gold halo above the spire.
    cv.ell(80.0, 12.0, 9.0, 3.0, &s(GOLD), VOID);
    cv.shape(
        &|x: f32, y: f32| {
            let e = ((x - 80.0) / 22.0).powi(2) + ((y - 10.0) / 9.0).powi(2);
            (0.88..=1.0).contains(&e)
        },
        &dth(GOLD, SHADE, 10),
        NONE,
    );
    // Pipes feeding the machine heart.
    for &(x, y) in &[(60.0, 52.0), (100.0, 52.0), (50.0, 66.0), (110.0, 66.0)] {
        cv.seg(80.0, 74.0, x, y, 1.0, &s(STEEL), VOID);
    }
    // Vast glowing machine heart with a pulse ring.
    let heart_ramp = lit(80.0, 76.0, 40.0, GOLD_RAMP);
    let heart = move |x: i32, y: i32| -> u8 {
        if (x + y) % 6 == 0 {
            RUST
        } else {
            heart_ramp(x, y)
        }
    };
    cv.ell(80.0, 80.0, 46.0, 20.0, &heart, VOID);
    cv.shape(
        &|x: f32, y: f32| (25.5..=27.0).contains(&(x - 80.0).hypot((y - 80.0) * 1.8)),
        &s(GOLD),
        NONE,
    );
    // Throne-console with the figure seated on it.
    cv.poly(
        &[(73.0, 44.0), (87.0, 44.0), (90.0, 62.0), (70.0, 62.0)],
        &s(STEEL),
        VOID,
    );
    cv.vline(80, 46, 60, GOLD);
    cv.ell(80.0, 38.0, 3.0, 3.5, &s(VOID), NONE);
    cv.poly(
        &[(76.0, 42.0), (84.0, 42.0), (86.0, 62.0), (74.0, 62.0)],
        &s(VOID),
        NONE,
    );
    let screens = |x: i32, _y: i32| -> u8 { if (x / 4) % 3 == 0 { CYAN } else { DEEP } };
    cv.rect(64.0, 62.0, 96.0, 70.0, &screens, VOID);
    cv.done()
}

fn ending_defeat() -> Bitmap {
    let mut cv = Cv::new(160, 90);
    cv.backdrop(&Cv::vgrad(VOID, DEEP, 90));
    // Flooded tunnel walls with ribbing.
    cv.rect(
        0.0,
        6.0,
        159.0,
        56.0,
        &|x: i32, _y: i32| -> u8 { if (x / 12) % 2 == 0 { SHADE } else { VOID } },
        NONE,
    );
    cv.hline(0, 159, 6, STEEL);
    // Water with dim reflections.
    let water = |x: i32, y: i32| -> u8 {
        if bay(x, y) < ((y - 58) * 16 / 31).clamp(0, 15) {
            DEEP
        } else {
            TEAL
        }
    };
    cv.rect(0.0, 58.0, 159.0, 89.0, &water, NONE);
    for y in (60..90).step_by(4) {
        cv.hline(
            hash2(y, 1, 5) as i32 % 60,
            60 + hash2(y, 2, 5) as i32 % 80,
            y,
            TEAL,
        );
    }
    // Red alarm lamp with a flickering cone of light and its reflection.
    cv.rect(116.0, 0.0, 124.0, 4.0, &s(STEEL), VOID);
    cv.vline(120, 4, 8, STEEL);
    cv.poly(
        &[(116.0, 12.0), (124.0, 12.0), (146.0, 66.0), (94.0, 66.0)],
        &dth(RED, VOID, 5),
        NONE,
    );
    cv.ell(
        120.0,
        11.0,
        3.0,
        3.0,
        &lit(119.0, 10.0, 4.0, [RED, RED, AMBER]),
        VOID,
    );
    cv.ell(120.0, 66.0, 26.0, 5.0, &dth(RED, TEAL, 8), NONE);
    // Fallen gear, half-sunk in the water.
    let gear_fill = |x: i32, y: i32| -> u8 {
        if y > 72 {
            TEAL
        } else {
            lit(62.0, 62.0, 20.0, RUST_RAMP)(x, y)
        }
    };
    cv.shape(&gear(70.0, 70.0, 14.0, 12, 0.3, 1.8), &gear_fill, VOID);
    cv.ell(70.0, 70.0, 3.0, 2.0, &s(STEEL), VOID);
    cv.line(64.0, 66.0, 74.0, 72.0, VOID); // crack
    cv.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_sprites_are_substantial_and_distinct() {
        let all: Vec<Bitmap> = (0..10).map(boss).collect();
        for (i, b) in all.iter().enumerate() {
            assert_eq!((b.w, b.h), (48, 48), "boss {i} size");
            assert!(b.filled() > 400, "boss {i} too sparse: {}", b.filled());
        }
        for i in 0..10 {
            for j in i + 1..10 {
                assert_ne!(all[i].px, all[j].px, "bosses {i} and {j} identical");
            }
        }
    }

    #[test]
    fn endings_are_opaque_scenes() {
        for k in 0..4 {
            let e = ending(k);
            assert_eq!((e.w, e.h), (160, 90), "ending {k} size");
            assert!(
                e.px.iter().all(|p| *p != 0),
                "ending {k} has transparent pixels"
            );
        }
    }
}

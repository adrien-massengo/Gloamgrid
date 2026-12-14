//! Procedural monster sprites (32x32): the 36 bestiary bodies (`monster`) and ad-hoc creatures
//! picked by name (`special`).
//!
//! Each body is its own silhouette built from the canvas primitives. Parts are drawn without
//! outlines and the finished sprite gets one 1-px void rim (`halo`), so inner parts stay readable.
//! Neon accents (eyes, lamps, lenses, glyphs) are single pixels. Fully deterministic: the only
//! "randomness" is `hash2` seeded from the creature name or id.
use super::canvas::{
    ACID_RAMP, CYAN_RAMP, Cv, FLESH_RAMP, GOLD_RAMP, MAGENTA_RAMP, MID, NONE, PALE, RUST_RAMP,
    STEEL_RAMP, VIOLET_RAMP, bay, dth, hash_str, hash2, lit, s,
};
use crate::Bitmap;
use crate::pal::*;

const N: u8 = NONE;
const SZ: u32 = 32;
/// Shadow, mid, light of a red-violet glow.
const ROSE_RAMP: [u8; 3] = [11, 9, 1];
/// Cold teal to bone.
const TEAL_RAMP: [u8; 3] = [13, 5, 1];
/// Dark steel for legs and frames that should recede.
const DARK_STEEL: [u8; 3] = [4, 3, 2];

fn new_cv() -> Cv {
    Cv::new(SZ, SZ)
}

/// Outline the finished silhouette in void, optionally add a coloured neon ring outside it.
fn fin(mut cv: Cv, glow: u8) -> Bitmap {
    cv.halo(VOID);
    if glow != N {
        cv.halo(glow);
    }
    cv.done()
}

/// Ellipse ring of thickness `t`.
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

/// Lit rectangle plate (light from the top-left).
fn plate(cv: &mut Cv, x0: f32, y0: f32, x1: f32, y1: f32, ramp: [u8; 3]) {
    cv.rect(
        x0,
        y0,
        x1,
        y1,
        &lit(x0 + 1.0, y0 + 1.0, (x1 - x0).max(y1 - y0) * 1.3, ramp),
        N,
    );
}

/// Shaded limb between two points.
fn limb(cv: &mut Cv, a: (f32, f32), b: (f32, f32), r: f32, ramp: [u8; 3]) {
    let (mx, my) = ((a.0 + b.0) / 2.0 - 1.0, (a.1 + b.1) / 2.0 - 1.0);
    cv.seg(a.0, a.1, b.0, b.1, r, &lit(mx, my, 12.0, ramp), N);
}

/// Shaded blob (no outline; `fin` adds the rim).
fn blob(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, ramp: [u8; 3]) {
    cv.ballr(cx, cy, rx, ry, ramp, N);
}

/// Solid fill helper for flat accents.
fn flat(c: u8) -> impl Fn(i32, i32) -> u8 + Copy {
    s(c)
}

/// Sensor eye pairs: two single pixels.
fn eyes(cv: &mut Cv, a: (i32, i32), b: (i32, i32), c: u8) {
    cv.px(a.0, a.1, c);
    cv.px(b.0, b.1, c);
}

/// Riveted machine panel: dark plate with bright rivet pixels.
fn panel(cv: &mut Cv, x0: f32, y0: f32, x1: f32, y1: f32) {
    plate(cv, x0, y0, x1, y1, STEEL_RAMP);
    cv.rect(x0 + 1.0, y0 + 1.0, x1 - 1.0, y1 - 1.0, &s(SHADE), N);
    for (x, y) in [
        (x0 as i32 + 1, y0 as i32 + 1),
        (x1 as i32 - 1, y0 as i32 + 1),
        (x0 as i32 + 1, y1 as i32 - 1),
        (x1 as i32 - 1, y1 as i32 - 1),
    ] {
        cv.px(x, y, BONE);
    }
}

/// Rotor-and-lens drone body. `torch` adds a welding nozzle; `lens` is the eye colour.
fn drone(lens: u8, torch: bool) -> Bitmap {
    let mut cv = new_cv();
    cv.line(6.0, 4.0, 26.0, 4.0, STEEL);
    cv.rect(14.0, 3.0, 18.0, 5.0, &s(SHADE), N);
    cv.line(16.0, 5.0, 16.0, 7.0, SHADE);
    cv.ell(16.0, 13.0, 7.0, 5.0, &lit(12.0, 11.0, 14.0, STEEL_RAMP), N);
    panel(&mut cv, 11.0, 11.0, 21.0, 15.0);
    cv.ell(16.0, 13.0, 2.2, 2.2, &flat(lens), N);
    if torch {
        cv.poly(
            &[(14.0, 17.0), (18.0, 17.0), (17.0, 22.0), (15.0, 22.0)],
            &lit(15.0, 18.0, 8.0, STEEL_RAMP),
            N,
        );
        for (x, y) in [(16, 23), (16, 24)] {
            cv.px(x, y, AMBER);
        }
        for (x, y) in [(11, 25), (21, 26), (8, 21), (24, 20), (16, 28), (13, 22)] {
            cv.px(x, y, AMBER);
        }
    } else {
        limb(&mut cv, (12.0, 17.0), (10.0, 22.0), 1.2, STEEL_RAMP);
        limb(&mut cv, (20.0, 17.0), (22.0, 22.0), 1.2, STEEL_RAMP);
        cv.px(10, 23, lens);
        cv.px(22, 23, lens);
    }
    fin(cv, lens)
}

// ---------------------------------------------------------------- Sector 1: flooded drains

/// 0 Drain Rat Swarm: a heap of small steel rats with cyan eyes.
fn swarm_rats() -> Bitmap {
    let mut cv = new_cv();
    let pts: [(f32, f32, f32); 8] = [
        (8.0, 12.0, 3.0),
        (16.0, 9.0, 3.3),
        (24.0, 12.0, 3.0),
        (13.0, 16.0, 3.4),
        (21.0, 17.0, 3.2),
        (9.0, 21.0, 3.2),
        (16.0, 24.0, 3.5),
        (24.0, 23.0, 3.1),
    ];
    for (x, y, r) in pts {
        cv.ballr(x, y, r, r * 0.8, STEEL_RAMP, VOID);
        cv.line(x - r, y, x - r - 3.0, y + 2.0, SHADE);
        cv.px((x + r * 0.5) as i32, (y - 1.0) as i32, CYAN);
    }
    fin(cv, N)
}

/// 1 Sluice Leech: a tall segmented leech with a ringed, toothed mouth on top.
fn sluice_leech() -> Bitmap {
    let mut cv = new_cv();
    for i in 0..5 {
        let f = i as f32;
        cv.ballr(16.0, 27.0 - f * 4.0, 7.0 - f * 0.5, 3.4, TEAL_RAMP, VOID);
        cv.hline(10, 22, (27.0 - f * 4.0 + 2.0) as i32, DEEP);
    }
    cv.ballr(16.0, 8.0, 7.6, 5.6, TEAL_RAMP, VOID);
    cv.ell(16.0, 8.0, 4.8, 3.6, &s(VOID), N);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        cv.px(
            (16.0 + a.cos() * 4.0).round() as i32,
            (8.0 + a.sin() * 2.8).round() as i32,
            BONE,
        );
    }
    cv.px(14, 22, CYAN);
    fin(cv, N)
}

/// 2 Gutter Wraith: hooded spirit whose lower robe dissolves into dithered wisps.
fn gutter_wraith() -> Bitmap {
    let mut cv = new_cv();
    let base = lit(14.0, 10.0, 22.0, CYAN_RAMP);
    let robe = move |x: i32, y: i32| -> u8 {
        if y > 20 && bay(x, y) < (y - 20) * 2 {
            CLEAR
        } else {
            base(x, y)
        }
    };
    cv.poly(
        &[
            (10.0, 14.0),
            (22.0, 14.0),
            (25.0, 28.0),
            (22.0, 24.0),
            (19.0, 30.0),
            (16.0, 25.0),
            (13.0, 30.0),
            (10.0, 24.0),
            (7.0, 28.0),
        ],
        &robe,
        N,
    );
    cv.ell(16.0, 9.0, 6.0, 7.0, &base, N);
    cv.ell(16.0, 11.0, 3.4, 3.0, &s(VOID), N);
    eyes(&mut cv, (14, 10), (18, 10), CYAN);
    fin(cv, CYAN)
}

/// 3 Scrapper Kid: a goggled scavenger hefting a length of pipe.
fn scrapper_kid() -> Bitmap {
    let mut cv = new_cv();
    cv.ell(16.0, 8.0, 4.0, 4.5, &lit(14.0, 6.0, 10.0, FLESH_RAMP), N);
    cv.ell(16.0, 4.5, 4.4, 2.6, &lit(14.0, 3.0, 8.0, RUST_RAMP), N);
    cv.rect(12.0, 7.0, 15.0, 8.0, &flat(CYAN), N);
    cv.rect(17.0, 7.0, 20.0, 8.0, &flat(CYAN), N);
    cv.poly(
        &[(11.0, 13.0), (21.0, 13.0), (22.0, 23.0), (10.0, 23.0)],
        &lit(14.0, 14.0, 14.0, RUST_RAMP),
        N,
    );
    limb(&mut cv, (11.0, 15.0), (7.0, 22.0), 1.8, RUST_RAMP);
    limb(&mut cv, (21.0, 15.0), (24.0, 21.0), 1.8, RUST_RAMP);
    limb(&mut cv, (24.0, 21.0), (27.0, 8.0), 0.9, STEEL_RAMP);
    cv.rect(11.0, 23.0, 15.0, 28.0, &lit(12.0, 24.0, 8.0, STEEL_RAMP), N);
    cv.rect(17.0, 23.0, 21.0, 28.0, &lit(18.0, 24.0, 8.0, STEEL_RAMP), N);
    cv.rect(10.0, 28.0, 15.0, 30.0, &flat(SHADE), N);
    cv.rect(17.0, 28.0, 22.0, 30.0, &flat(SHADE), N);
    fin(cv, N)
}

/// 4 Pipe Eel: a long S-curved eel with a fin along its back and a cyan-eyed head.
fn pipe_eel() -> Bitmap {
    let mut cv = new_cv();
    let body = lit(14.0, 14.0, 20.0, CYAN_RAMP);
    cv.chain(
        &[
            (2.0, 24.0, 2.0),
            (7.0, 19.0, 2.4),
            (12.0, 24.0, 2.6),
            (17.0, 18.0, 2.7),
            (22.0, 23.0, 2.5),
            (26.0, 16.0, 2.2),
        ],
        &body,
        VOID,
    );
    cv.poly(&[(9.0, 22.0), (11.0, 16.0), (14.0, 21.0)], &flat(TEAL), N);
    cv.poly(&[(19.0, 18.0), (21.0, 13.0), (23.0, 18.0)], &flat(TEAL), N);
    cv.ballr(28.0, 11.0, 3.2, 3.0, CYAN_RAMP, VOID);
    cv.px(29, 10, CYAN);
    cv.px(28, 9, BONE);
    fin(cv, CYAN)
}

/// 5 Lampfly Cloud: a dark dithered cloud of amber lamp-flies.
fn lampfly_cloud() -> Bitmap {
    let mut cv = new_cv();
    cv.ell(16.0, 16.0, 12.5, 10.0, &lit(12.0, 12.0, 22.0, MID), N);
    cv.tex(SHADE, 25, 7, N);
    let lamps = [
        (7, 9),
        (12, 6),
        (19, 7),
        (25, 10),
        (5, 17),
        (15, 13),
        (22, 17),
        (10, 22),
        (18, 22),
        (26, 23),
        (13, 26),
        (20, 28),
    ];
    for (x, y) in lamps {
        cv.px(x, y, AMBER);
        cv.px(x + 1, y, AMBER);
        cv.px(x, y + 1, GOLD);
    }
    for (x, y) in [(12, 13), (20, 11), (9, 19), (24, 20)] {
        cv.px(x, y, BONE);
    }
    fin(cv, N)
}

/// 6 Rust Mite Brood: a rusted mound crawling with tiny legged mites.
fn rust_mite_brood() -> Bitmap {
    let mut cv = new_cv();
    cv.ell(16.0, 22.0, 12.0, 6.0, &lit(12.0, 18.0, 18.0, RUST_RAMP), N);
    let mites = [
        (8.0, 16.0),
        (14.0, 14.0),
        (20.0, 15.0),
        (25.0, 18.0),
        (11.0, 20.0),
        (18.0, 19.0),
        (23.0, 22.0),
    ];
    for (x, y) in mites {
        cv.ballr(x, y, 2.6, 1.7, RUST_RAMP, VOID);
        cv.line(x - 3.0, y + 1.0, x - 4.0, y + 2.0, SHADE);
        cv.line(x + 3.0, y + 1.0, x + 4.0, y + 2.0, SHADE);
        cv.px(x as i32 - 1, y as i32 - 1, AMBER);
    }
    fin(cv, N)
}

/// 7 Wardhound Drone: a quadruped sentry robot with a red lens and a tail antenna.
fn wardhound_drone() -> Bitmap {
    let mut cv = new_cv();
    limb(&mut cv, (7.0, 15.0), (2.0, 10.0), 1.0, STEEL_RAMP);
    plate(&mut cv, 7.0, 13.0, 24.0, 19.0, STEEL_RAMP);
    cv.hline(9, 22, 16, SHADE);
    for x in [10, 15, 20] {
        cv.px(x, 15, BONE);
    }
    for x in [8.0, 13.0, 18.0, 22.0] {
        cv.rect(x, 19.0, x + 2.0, 27.0, &lit(x, 21.0, 7.0, STEEL_RAMP), N);
    }
    cv.poly(&[(24.0, 11.0), (25.0, 6.0), (27.0, 10.0)], &flat(SHADE), N);
    cv.ballr(27.0, 13.0, 4.0, 3.5, STEEL_RAMP, N);
    cv.rect(29.0, 14.0, 31.0, 16.0, &flat(STEEL), N);
    eyes(&mut cv, (28, 12), (29, 12), RED);
    fin(cv, RED)
}

// ---------------------------------------------------------------- Sector 2: foundry veins

/// 8 Slag Crawler: a low molten mound with spikes, amber cracks and four legs.
fn slag_crawler() -> Bitmap {
    let mut cv = new_cv();
    for (x, y) in [(5.0, 25.0), (12.0, 25.0), (20.0, 25.0), (27.0, 25.0)] {
        let x2 = if x < 16.0 { x - 2.0 } else { x + 2.0 };
        limb(&mut cv, (x, 22.0), (x2, y + 3.0), 0.9, RUST_RAMP);
    }
    blob(&mut cv, 16.0, 20.0, 12.0, 6.0, RUST_RAMP);
    for (x0, x1) in [(8.0, 10.0), (14.0, 16.0), (20.0, 22.0)] {
        cv.poly(
            &[(x0 - 1.0, 16.0), ((x0 + x1) / 2.0, 11.0), (x1 + 1.0, 16.0)],
            &flat(SHADE),
            N,
        );
    }
    cv.line(9.0, 20.0, 13.0, 23.0, AMBER);
    cv.line(16.0, 22.0, 21.0, 19.0, AMBER);
    cv.line(20.0, 23.0, 24.0, 21.0, AMBER);
    eyes(&mut cv, (12, 18), (19, 18), RED);
    fin(cv, AMBER)
}

/// 9 Conveyor Wight: a hooded ember-lit wight standing over a rolling belt.
fn conveyor_wight() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(2.0, 24.0, 29.0, 27.0, &lit(10.0, 24.0, 20.0, STEEL_RAMP), N);
    for x in (3..29).step_by(3) {
        cv.vline(x, 24, 27, SHADE);
    }
    cv.hline(2, 29, 24, STEEL);
    let glow = lit(15.0, 15.0, 13.0, RUST_RAMP);
    cv.poly(
        &[(11.0, 14.0), (21.0, 14.0), (22.0, 25.0), (10.0, 25.0)],
        &glow,
        N,
    );
    cv.ell(16.0, 9.0, 5.5, 6.5, &glow, N);
    cv.ell(16.0, 10.0, 2.8, 2.8, &flat(VOID), N);
    eyes(&mut cv, (14, 9), (18, 9), AMBER);
    fin(cv, AMBER)
}

/// 10 Cinderbat: a wide-winged bat with ember-flecked wings and red eyes.
fn cinderbat() -> Bitmap {
    let mut cv = new_cv();
    let wing = lit(10.0, 12.0, 14.0, [12, 8, 15]);
    cv.poly(
        &[
            (15.0, 14.0),
            (9.0, 6.0),
            (3.0, 8.0),
            (2.0, 14.0),
            (6.0, 18.0),
            (10.0, 17.0),
            (15.0, 19.0),
        ],
        &wing,
        N,
    );
    cv.poly(
        &[
            (17.0, 14.0),
            (23.0, 6.0),
            (29.0, 8.0),
            (30.0, 14.0),
            (26.0, 18.0),
            (22.0, 17.0),
            (17.0, 19.0),
        ],
        &wing,
        N,
    );
    cv.line(15.0, 14.0, 4.0, 9.0, SHADE);
    cv.line(17.0, 14.0, 28.0, 9.0, SHADE);
    for (x, y) in [(6, 13), (4, 16), (26, 13), (28, 16), (12, 15), (20, 15)] {
        cv.px(x, y, AMBER);
    }
    cv.ell(16.0, 15.0, 3.0, 4.0, &lit(15.0, 13.0, 6.0, RUST_RAMP), N);
    cv.poly(&[(13.0, 9.0), (12.0, 3.0), (15.0, 8.0)], &flat(SHADE), N);
    cv.poly(&[(19.0, 9.0), (20.0, 3.0), (17.0, 8.0)], &flat(SHADE), N);
    cv.ell(16.0, 10.0, 3.0, 3.0, &lit(14.0, 8.0, 6.0, RUST_RAMP), N);
    eyes(&mut cv, (14, 10), (18, 10), RED);
    cv.line(16.0, 19.0, 18.0, 27.0, SHADE);
    fin(cv, N)
}

/// 11 Chainhand Brute: a broad iron-clad brute with a chain flail in one fist.
fn chainhand_brute() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(10.0, 22.0, 15.0, 30.0, &lit(12.0, 23.0, 9.0, STEEL_RAMP), N);
    cv.rect(17.0, 22.0, 22.0, 30.0, &lit(18.0, 23.0, 9.0, STEEL_RAMP), N);
    cv.poly(
        &[(7.0, 12.0), (25.0, 12.0), (23.0, 23.0), (9.0, 23.0)],
        &lit(12.0, 14.0, 14.0, STEEL_RAMP),
        N,
    );
    cv.hline(11, 21, 16, SHADE);
    limb(&mut cv, (8.0, 13.5), (4.5, 18.0), 2.5, FLESH_RAMP);
    cv.ballr(4.5, 18.0, 3.0, 3.4, FLESH_RAMP, N);
    limb(&mut cv, (24.0, 14.0), (28.0, 22.0), 2.4, FLESH_RAMP);
    for k in 0..3 {
        ring(&mut cv, 28.5, 25.0 + k as f32 * 2.0, 1.2, 1.2, 0.6, STEEL);
    }
    cv.ballr(28.0, 29.0, 2.6, 2.6, STEEL_RAMP, VOID);
    cv.ballr(16.0, 7.0, 4.0, 4.2, FLESH_RAMP, N);
    cv.rect(12.0, 4.0, 20.0, 5.0, &flat(STEEL), N);
    eyes(&mut cv, (14, 7), (18, 7), RED);
    fin(cv, N)
}

/// 12 Welder Drone: a lens-eyed rotor drone with a dripping torch nozzle.
fn welder_drone() -> Bitmap {
    drone(AMBER, true)
}

/// 13 Furnace Imp: a horned imp with a glowing furnace core in its chest.
fn furnace_imp() -> Bitmap {
    let mut cv = new_cv();
    cv.poly(&[(10.0, 9.0), (6.0, 1.0), (13.0, 8.0)], &flat(BONE), N);
    cv.poly(&[(22.0, 9.0), (26.0, 1.0), (19.0, 8.0)], &flat(BONE), N);
    cv.px(6, 1, RED);
    cv.px(26, 1, RED);
    limb(&mut cv, (12.0, 16.0), (6.0, 21.0), 1.5, RUST_RAMP);
    limb(&mut cv, (20.0, 16.0), (26.0, 21.0), 1.5, RUST_RAMP);
    limb(&mut cv, (13.0, 22.0), (10.0, 28.0), 1.8, RUST_RAMP);
    limb(&mut cv, (19.0, 22.0), (22.0, 28.0), 1.8, RUST_RAMP);
    cv.ballr(16.0, 11.0, 4.8, 4.2, RUST_RAMP, VOID);
    cv.ell(
        16.0,
        18.0,
        4.5,
        4.5,
        &lit(15.0, 17.0, 8.0, [12, 8, 15]),
        VOID,
    );
    eyes(&mut cv, (14, 11), (18, 11), RED);
    cv.px(16, 18, BONE);
    fin(cv, AMBER)
}

/// 14 Ingot Golem: a blocky golem of cast ingots with glowing amber seams.
fn ingot_golem() -> Bitmap {
    let mut cv = new_cv();
    plate(&mut cv, 9.0, 21.0, 14.0, 29.0, STEEL_RAMP);
    plate(&mut cv, 18.0, 21.0, 23.0, 29.0, STEEL_RAMP);
    plate(&mut cv, 3.0, 10.0, 7.0, 21.0, RUST_RAMP);
    plate(&mut cv, 25.0, 10.0, 29.0, 21.0, RUST_RAMP);
    plate(&mut cv, 8.0, 10.0, 24.0, 20.0, RUST_RAMP);
    plate(&mut cv, 12.0, 3.0, 20.0, 9.0, RUST_RAMP);
    cv.hline(8, 24, 15, SHADE);
    cv.vline(16, 10, 20, SHADE);
    cv.line(11.0, 12.0, 14.0, 18.0, AMBER);
    cv.line(20.0, 13.0, 18.0, 19.0, AMBER);
    cv.line(4.0, 14.0, 4.0, 18.0, AMBER);
    eyes(&mut cv, (14, 6), (18, 6), AMBER);
    fin(cv, N)
}

/// 15 Overseer Husk: a whip-carrying frame of ribs and pistons with a magenta-lit visor.
fn overseer_husk() -> Bitmap {
    let mut cv = new_cv();
    limb(&mut cv, (13.0, 22.0), (12.0, 30.0), 1.8, STEEL_RAMP);
    limb(&mut cv, (19.0, 22.0), (20.0, 30.0), 1.8, STEEL_RAMP);
    limb(&mut cv, (26.0, 14.0), (30.0, 26.0), 0.7, DARK_STEEL);
    plate(&mut cv, 10.0, 12.0, 22.0, 22.0, STEEL_RAMP);
    for y in [14, 17, 20] {
        cv.hline(11, 21, y, SHADE);
    }
    cv.ell(16.0, 17.0, 3.0, 2.5, &lit(15.0, 16.0, 5.0, MAGENTA_RAMP), N);
    plate(&mut cv, 6.0, 10.0, 10.0, 14.0, STEEL_RAMP);
    plate(&mut cv, 22.0, 10.0, 26.0, 14.0, STEEL_RAMP);
    cv.ballr(16.0, 6.0, 4.0, 4.5, STEEL_RAMP, VOID);
    cv.rect(12.0, 5.0, 20.0, 7.0, &flat(VOID), N);
    eyes(&mut cv, (14, 6), (18, 6), MAGENTA);
    cv.tex(MAGENTA, 8, 11, N);
    fin(cv, MAGENTA)
}

// ---------------------------------------------------------------- Sector 3: archive annex

/// 16 Sentry Turret: a tripod gun turret. Rounded housing, a long barrel, a lit acid-green lens
/// and seam lines on the armour.
fn sentry_turret() -> Bitmap {
    let mut cv = new_cv();
    // Tripod legs with splayed feet.
    limb(&mut cv, (13.0, 21.0), (5.0, 28.0), 0.9, DARK_STEEL);
    limb(&mut cv, (19.0, 21.0), (27.0, 28.0), 0.9, DARK_STEEL);
    limb(&mut cv, (16.0, 22.0), (16.0, 29.0), 1.0, DARK_STEEL);
    cv.rect(3.0, 28.0, 7.0, 30.0, &flat(SHADE), N);
    cv.rect(25.0, 28.0, 29.0, 30.0, &flat(SHADE), N);
    cv.rect(14.0, 29.0, 18.0, 30.0, &flat(SHADE), N);
    // Pivot collar joining the legs to the housing.
    cv.rect(12.0, 19.0, 20.0, 22.0, &lit(13.0, 19.0, 7.0, STEEL_RAMP), N);
    cv.hline(12, 20, 21, SHADE);
    // Rounded housing: a half dome over a wider base plate.
    cv.shape(
        &move |x: f32, y: f32| {
            ((x - 16.0) / 8.0).powi(2) + ((y - 16.0) / 6.5).powi(2) <= 1.0 && y <= 18.0
        },
        &lit(12.0, 11.0, 14.0, STEEL_RAMP),
        N,
    );
    cv.rect(6.0, 17.0, 26.0, 20.0, &lit(9.0, 16.0, 14.0, STEEL_RAMP), N);
    cv.hline(7, 25, 19, SHADE);
    // Seams and rivets.
    cv.vline(16, 10, 16, SHADE);
    cv.px(10, 17, BONE);
    cv.px(22, 17, BONE);
    cv.px(20, 12, BONE);
    // Barrel: a tapered sleeve with a dark muzzle and a bright top edge.
    cv.rect(20.0, 11.0, 27.0, 14.0, &lit(21.0, 11.0, 9.0, STEEL_RAMP), N);
    cv.hline(21, 26, 11, BONE);
    cv.rect(28.0, 10.0, 30.0, 15.0, &flat(SHADE), N);
    cv.vline(30, 11, 14, VOID);
    // Lens: a glowing acid eye set in a dark ring, with a specular highlight.
    cv.ell(
        11.5,
        13.0,
        3.0,
        3.0,
        &lit(10.5, 12.0, 5.0, ACID_RAMP),
        SHADE,
    );
    cv.px(10, 11, BONE);
    cv.px(11, 13, ACID);
    // Antenna with a blinking tip.
    cv.line(9.0, 9.0, 6.0, 4.0, STEEL);
    cv.px(6, 3, ACID);
    fin(cv, ACID)
}

/// 17 Redaction Specter: a pale wraith with black redaction bars across its face.
fn redaction_specter() -> Bitmap {
    let mut cv = new_cv();
    let base = lit(12.0, 12.0, 14.0, PALE);
    let robe = move |x: i32, y: i32| -> u8 {
        if y > 23 && bay(x, y) < (y - 23) * 2 {
            CLEAR
        } else {
            base(x, y)
        }
    };
    cv.poly(
        &[
            (10.0, 14.0),
            (22.0, 14.0),
            (24.0, 27.0),
            (20.0, 23.0),
            (16.0, 29.0),
            (12.0, 23.0),
            (8.0, 27.0),
        ],
        &robe,
        N,
    );
    cv.ell(16.0, 9.0, 6.0, 6.0, &base, N);
    cv.rect(7.0, 8.0, 25.0, 9.0, &flat(VOID), N);
    cv.rect(9.0, 13.0, 23.0, 14.0, &flat(VOID), N);
    cv.rect(13.0, 11.0, 19.0, 11.0, &flat(VOID), N);
    eyes(&mut cv, (12, 10), (19, 10), ACID);
    fin(cv, N)
}

/// 18 Vat Reject: a lumpy pale mutant floating in a steel-framed acid vat.
fn vat_reject() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(5.0, 2.0, 27.0, 4.0, &lit(8.0, 2.0, 14.0, STEEL_RAMP), N);
    cv.rect(6.0, 4.0, 26.0, 29.0, &flat(STEEL), N);
    cv.rect(8.0, 6.0, 24.0, 27.0, &lit(10.0, 8.0, 20.0, ACID_RAMP), N);
    blob(&mut cv, 16.0, 16.0, 6.0, 7.0, FLESH_RAMP);
    blob(&mut cv, 11.0, 11.0, 2.5, 2.2, FLESH_RAMP);
    blob(&mut cv, 21.0, 21.0, 2.4, 2.4, FLESH_RAMP);
    cv.vline(16, 0, 1, STEEL);
    for (x, y) in [(20, 8), (12, 24), (22, 23), (10, 15)] {
        cv.px(x, y, ACID);
    }
    cv.px(15, 14, RED);
    fin(cv, N)
}

/// 19 Cable Weaver: a spider of spooled cable with eight jointed cable legs.
fn cable_weaver() -> Bitmap {
    let mut cv = new_cv();
    let legs: [[(f32, f32); 3]; 8] = [
        [(12.0, 12.0), (6.0, 7.0), (3.0, 3.0)],
        [(20.0, 12.0), (26.0, 7.0), (29.0, 3.0)],
        [(11.0, 15.0), (4.0, 14.0), (1.0, 18.0)],
        [(21.0, 15.0), (28.0, 14.0), (31.0, 18.0)],
        [(12.0, 18.0), (6.0, 22.0), (3.0, 27.0)],
        [(20.0, 18.0), (26.0, 22.0), (29.0, 27.0)],
        [(14.0, 19.0), (12.0, 25.0), (10.0, 30.0)],
        [(18.0, 19.0), (20.0, 25.0), (22.0, 30.0)],
    ];
    for l in legs {
        cv.chain(
            &[
                (l[0].0, l[0].1, 0.8),
                (l[1].0, l[1].1, 0.8),
                (l[2].0, l[2].1, 0.7),
            ],
            &flat(SHADE),
            N,
        );
    }
    blob(&mut cv, 16.0, 14.0, 5.0, 4.5, STEEL_RAMP);
    ring(&mut cv, 16.0, 14.0, 5.0, 4.5, 1.0, SHADE);
    cv.px(16, 14, ACID);
    cv.px(15, 14, ACID);
    fin(cv, N)
}

/// 20 Lockstep Guard: a tall armoured warden with a visor slit and a riveted tower shield.
fn lockstep_guard() -> Bitmap {
    let mut cv = new_cv();
    plate(&mut cv, 3.0, 10.0, 10.0, 24.0, STEEL_RAMP);
    cv.rect(4.0, 12.0, 9.0, 22.0, &flat(SHADE), N);
    cv.px(6, 17, ACID);
    cv.px(6, 18, ACID);
    plate(&mut cv, 11.0, 2.0, 21.0, 8.0, STEEL_RAMP);
    cv.hline(12, 20, 5, SHADE);
    cv.hline(13, 19, 5, ACID);
    plate(&mut cv, 8.0, 9.0, 24.0, 12.0, STEEL_RAMP);
    plate(&mut cv, 10.0, 12.0, 22.0, 22.0, STEEL_RAMP);
    plate(&mut cv, 11.0, 22.0, 15.0, 29.0, STEEL_RAMP);
    plate(&mut cv, 17.0, 22.0, 21.0, 29.0, STEEL_RAMP);
    cv.vline(16, 13, 21, SHADE);
    cv.px(16, 15, ACID);
    fin(cv, N)
}

/// 21 Archivist Automaton: a round-headed robot with a drawer-chested body, a lit lens and
/// two arms clutching a stack of data-books.
fn archivist_automaton() -> Bitmap {
    let mut cv = new_cv();
    // Legs: short articulated pistons with feet.
    cv.rect(11.0, 26.0, 15.0, 29.0, &lit(12.0, 27.0, 8.0, STEEL_RAMP), N);
    cv.rect(17.0, 26.0, 21.0, 29.0, &lit(18.0, 27.0, 8.0, STEEL_RAMP), N);
    cv.rect(9.0, 29.0, 16.0, 30.0, &flat(SHADE), N);
    cv.rect(16.0, 29.0, 23.0, 30.0, &flat(SHADE), N);
    // Head: a dome with a dark visor and a lit lens.
    cv.ballr(16.0, 6.0, 5.0, 4.4, STEEL_RAMP, N);
    cv.shape(
        &move |x: f32, y: f32| (x - 16.0).abs() <= 3.6 && (4.5..=7.5).contains(&y),
        &flat(SHADE),
        N,
    );
    cv.px(14, 6, ACID);
    cv.px(18, 6, ACID);
    cv.line(12.0, 1.5, 11.0, 0.0, STEEL);
    cv.px(10, 0, AMBER);
    // Neck collar.
    cv.rect(13.0, 10.0, 19.0, 11.0, &flat(SHADE), N);
    // Chest: beveled drawer block with recessed drawers and brass pulls.
    cv.poly(
        &[
            (9.0, 11.0),
            (23.0, 11.0),
            (24.0, 14.0),
            (24.0, 25.0),
            (8.0, 25.0),
            (8.0, 14.0),
        ],
        &lit(11.0, 12.0, 16.0, STEEL_RAMP),
        N,
    );
    for y in [13, 17, 21] {
        cv.rect(11.0, y as f32, 21.0, (y + 2) as f32, &flat(SHADE), N);
        cv.hline(15, 17, y + 1, BONE);
    }
    // Shoulder joints and arms reaching round a stack of books.
    cv.ballr(8.0, 12.0, 2.2, 2.0, STEEL_RAMP, N);
    cv.ballr(24.0, 12.0, 2.2, 2.0, STEEL_RAMP, N);
    limb(&mut cv, (8.0, 13.0), (9.0, 21.0), 1.2, STEEL_RAMP);
    limb(&mut cv, (24.0, 13.0), (23.0, 21.0), 1.2, STEEL_RAMP);
    // Stack of data-books: pale cover, violet cover and an acid-green cover, each with a spine.
    cv.rect(6.0, 20.0, 26.0, 22.0, &flat(PALE[1]), N);
    cv.hline(7, 25, 21, SHADE);
    cv.rect(7.0, 23.0, 25.0, 24.0, &flat(VIOLET), N);
    cv.hline(8, 24, 23, MAGENTA);
    cv.rect(6.0, 25.0, 26.0, 27.0, &flat(ACID_RAMP[1]), N);
    cv.hline(7, 25, 26, SHADE);
    cv.px(8, 20, BONE);
    cv.px(8, 25, BONE);
    fin(cv, N)
}

/// 22 Whisper Terminal: a crashing CRT with a flickering face and fleshy magenta cables.
fn whisper_terminal() -> Bitmap {
    let mut cv = new_cv();
    limb(&mut cv, (27.0, 14.0), (30.0, 24.0), 0.8, MAGENTA_RAMP);
    limb(&mut cv, (4.0, 12.0), (1.0, 20.0), 0.8, MAGENTA_RAMP);
    plate(&mut cv, 5.0, 4.0, 27.0, 21.0, STEEL_RAMP);
    cv.rect(8.0, 7.0, 24.0, 18.0, &flat(VOID), N);
    cv.tex(MAGENTA, 18, 5, VOID);
    cv.tex(ACID, 6, 9, VOID);
    eyes(&mut cv, (12, 11), (19, 11), ACID);
    cv.hline(13, 19, 15, MAGENTA);
    plate(&mut cv, 13.0, 21.0, 19.0, 24.0, STEEL_RAMP);
    plate(&mut cv, 9.0, 24.0, 23.0, 27.0, STEEL_RAMP);
    fin(cv, MAGENTA)
}

/// 23 Glitch Hound: a quadruped hound whose rows are shredded by display glitches.
fn glitch_hound() -> Bitmap {
    let mut cv = new_cv();
    limb(&mut cv, (5.0, 13.0), (1.0, 9.0), 1.0, STEEL_RAMP);
    cv.ell(14.0, 14.0, 9.0, 5.0, &lit(12.0, 12.0, 14.0, STEEL_RAMP), N);
    for x in [7.0, 11.0, 17.0, 21.0] {
        cv.rect(x, 18.0, x + 2.0, 27.0, &lit(x, 20.0, 7.0, STEEL_RAMP), N);
    }
    cv.poly(&[(23.0, 8.0), (24.0, 3.0), (26.0, 8.0)], &flat(SHADE), N);
    blob(&mut cv, 26.0, 12.0, 4.5, 4.0, STEEL_RAMP);
    cv.rect(28.0, 12.0, 31.0, 15.0, &flat(STEEL), N);
    eyes(&mut cv, (27, 11), (29, 11), ACID);
    cv.hline(9, 22, 15, SHADE);
    cv.shift_rows(9, 12, 3);
    cv.shift_rows(17, 19, -2);
    cv.shift_rows(24, 25, 2);
    fin(cv, CYAN)
}

// ---------------------------------------------------------------- Sector 4: lattice cathedral

/// 24 Glass Acolyte: a violet-robed acolyte with a crown of glass shards and gold trim.
fn glass_acolyte() -> Bitmap {
    let mut cv = new_cv();
    cv.poly(
        &[(11.0, 7.0), (10.0, 1.0), (14.0, 5.0)],
        &lit(12.0, 4.0, 6.0, VIOLET_RAMP),
        N,
    );
    cv.poly(
        &[(16.0, 6.0), (16.0, 0.0), (19.0, 5.0)],
        &lit(17.0, 4.0, 6.0, VIOLET_RAMP),
        N,
    );
    cv.poly(
        &[(21.0, 7.0), (23.0, 2.0), (22.0, 8.0)],
        &lit(21.0, 4.0, 6.0, VIOLET_RAMP),
        N,
    );
    cv.poly(
        &[(12.0, 13.0), (20.0, 13.0), (25.0, 30.0), (7.0, 30.0)],
        &lit(12.0, 16.0, 18.0, VIOLET_RAMP),
        N,
    );
    cv.vline(16, 14, 29, GOLD);
    limb(&mut cv, (12.0, 14.0), (8.0, 21.0), 1.5, VIOLET_RAMP);
    limb(&mut cv, (20.0, 14.0), (24.0, 21.0), 1.5, VIOLET_RAMP);
    cv.ballr(16.0, 8.0, 5.0, 5.5, VIOLET_RAMP, N);
    cv.ell(16.0, 9.0, 2.6, 3.0, &flat(VOID), N);
    eyes(&mut cv, (15, 9), (17, 9), GOLD);
    cv.px(8, 21, SKIN);
    cv.px(24, 21, SKIN);
    fin(cv, VIOLET)
}

/// 25 Conduit Serpent: a serpent coiled into a spiral, with gold-flecked scales and a horned head.
fn conduit_serpent() -> Bitmap {
    let mut cv = new_cv();
    let n = 26;
    let mut pts: Vec<(f32, f32, f32)> = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = t * std::f32::consts::TAU * 1.5;
        let r = 11.0 - 5.0 * t;
        pts.push((15.0 + a.cos() * r, 17.0 + a.sin() * r * 0.75, 2.4 - 0.7 * t));
    }
    cv.chain(&pts, &lit(12.0, 12.0, 18.0, VIOLET_RAMP), VOID);
    cv.tex(GOLD, 14, 5, VIOLET);
    cv.ballr(22.0, 5.0, 3.4, 3.0, VIOLET_RAMP, VOID);
    cv.poly(&[(20.0, 4.0), (18.0, 0.0), (21.0, 2.0)], &flat(GOLD), N);
    cv.poly(&[(24.0, 3.0), (26.0, 0.0), (25.0, 5.0)], &flat(GOLD), N);
    cv.px(24, 5, GOLD);
    fin(cv, VIOLET)
}

/// 26 Rune Sentinel: a monolith of violet stone with gold glyphs and a pointed capstone.
fn rune_sentinel() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(
        9.0,
        6.0,
        23.0,
        29.0,
        &lit(11.0, 12.0, 22.0, VIOLET_RAMP),
        VOID,
    );
    cv.poly(
        &[(7.0, 7.0), (16.0, 1.0), (25.0, 7.0)],
        &lit(14.0, 4.0, 10.0, GOLD_RAMP),
        VOID,
    );
    cv.rect(7.0, 28.0, 25.0, 30.0, &flat(DEEP), N);
    ring(&mut cv, 16.0, 12.0, 3.5, 3.5, 1.0, GOLD);
    cv.vline(16, 16, 25, GOLD);
    cv.hline(12, 20, 21, GOLD);
    cv.px(12, 24, GOLD);
    cv.px(20, 24, GOLD);
    fin(cv, N)
}

/// 27 Choir Drone: a brass bell drone with a violet lens and side sound-arcs.
fn choir_drone() -> Bitmap {
    let mut cv = new_cv();
    cv.poly(
        &[(9.0, 14.0), (23.0, 14.0), (27.0, 25.0), (5.0, 25.0)],
        &lit(12.0, 16.0, 16.0, GOLD_RAMP),
        VOID,
    );
    cv.ballr(16.0, 11.0, 8.0, 6.0, GOLD_RAMP, VOID);
    cv.hline(10, 22, 18, DEEP);
    cv.hline(8, 24, 21, DEEP);
    cv.ell(16.0, 11.0, 2.6, 2.6, &flat(VIOLET), N);
    cv.px(16, 11, BONE);
    // Sound arcs: only the outer side pixels of a wider ring.
    cv.shape(
        &|x: f32, y: f32| {
            let d = ((x - 16.0) / 14.0).powi(2) + ((y - 14.0) / 12.0).powi(2);
            let e = ((x - 16.0) / 12.5).powi(2) + ((y - 14.0) / 10.5).powi(2);
            d <= 1.0 && e > 1.0 && (x - 16.0).abs() >= 10.0
        },
        &s(VIOLET),
        N,
    );
    fin(cv, N)
}

/// 28 Gloam Moth: a violet-winged moth with gold eye-spots and drifting dust motes.
fn gloam_moth() -> Bitmap {
    let mut cv = new_cv();
    let wing = lit(7.0, 9.0, 12.0, VIOLET_RAMP);
    cv.ell(8.0, 11.0, 6.0, 7.0, &wing, N);
    cv.ell(9.0, 21.0, 4.0, 4.0, &wing, N);
    cv.ell(7.0, 11.0, 1.5, 1.5, &flat(GOLD), N);
    cv.line(15.0, 7.0, 11.0, 1.0, BONE);
    cv.seg(16.0, 9.0, 16.0, 25.0, 1.2, &flat(DEEP), N);
    for (x, y) in [(2, 4), (4, 27), (12, 2), (2, 29), (13, 28)] {
        cv.px(x, y, GOLD);
    }
    cv.mirror();
    fin(cv, VIOLET)
}

/// 29 Votive Construct: a shrine-automaton with an arch, candles and clasped hands.
fn votive_construct() -> Bitmap {
    let mut cv = new_cv();
    cv.ell(16.0, 9.0, 7.5, 7.5, &lit(13.0, 6.0, 12.0, GOLD_RAMP), VOID);
    cv.ell(16.0, 9.0, 4.5, 4.5, &flat(VOID), N);
    cv.ell(16.0, 9.0, 1.5, 1.5, &flat(GOLD), N);
    plate(&mut cv, 9.0, 14.0, 23.0, 26.0, VIOLET_RAMP);
    cv.rect(12.0, 17.0, 20.0, 22.0, &flat(DEEP), N);
    cv.ell(16.0, 19.0, 1.5, 1.5, &flat(GOLD), N);
    for x in [6.0, 25.0] {
        cv.rect(x, 12.0, x + 1.0, 21.0, &lit(x, 14.0, 6.0, PALE), N);
    }
    cv.px(6, 10, AMBER);
    cv.px(25, 10, AMBER);
    cv.px(6, 11, AMBER);
    cv.px(25, 11, AMBER);
    limb(&mut cv, (12.0, 15.0), (16.0, 21.0), 1.3, VIOLET_RAMP);
    limb(&mut cv, (20.0, 15.0), (16.0, 21.0), 1.3, VIOLET_RAMP);
    blob(&mut cv, 16.0, 22.0, 2.0, 1.5, FLESH_RAMP);
    cv.rect(7.0, 27.0, 25.0, 30.0, &flat(DEEP), N);
    cv.hline(7, 25, 27, GOLD);
    fin(cv, GOLD)
}

/// 30 Hollow Pilgrim: a cloaked pilgrim with a void for a face, static crawling over it.
fn hollow_pilgrim() -> Bitmap {
    let mut cv = new_cv();
    cv.poly(
        &[(10.0, 15.0), (22.0, 15.0), (27.0, 30.0), (5.0, 30.0)],
        &lit(12.0, 20.0, 20.0, MAGENTA_RAMP),
        N,
    );
    cv.tex(MAGENTA, 12, 13, N);
    cv.ballr(16.0, 9.0, 6.0, 7.0, VIOLET_RAMP, N);
    cv.ell(16.0, 11.0, 3.0, 4.0, &flat(VOID), N);
    cv.tex(MAGENTA, 35, 21, VOID);
    limb(&mut cv, (26.0, 8.0), (26.0, 30.0), 0.7, PALE);
    blob(&mut cv, 26.0, 6.0, 2.5, 2.5, MAGENTA_RAMP);
    fin(cv, MAGENTA)
}

/// 31 Lumen Leech: a glowing gold bladder with a toothed suction mouth and trailing tendrils.
fn lumen_leech() -> Bitmap {
    let mut cv = new_cv();
    chain_tendril(
        &mut cv,
        &[(9.0, 22.0, 1.0), (5.0, 26.0, 1.0), (3.0, 30.0, 0.8)],
    );
    chain_tendril(
        &mut cv,
        &[(23.0, 22.0, 1.0), (27.0, 26.0, 1.0), (29.0, 30.0, 0.8)],
    );
    blob(&mut cv, 16.0, 14.0, 8.0, 9.0, GOLD_RAMP);
    cv.line(12.0, 8.0, 10.0, 14.0, DEEP);
    cv.line(20.0, 9.0, 22.0, 15.0, DEEP);
    cv.line(14.0, 20.0, 13.0, 24.0, DEEP);
    cv.ballr(16.0, 25.0, 4.0, 2.5, ROSE_RAMP, VOID);
    for x in [13, 16, 19] {
        cv.px(x, 24, BONE);
    }
    cv.px(14, 11, BONE);
    fin(cv, GOLD)
}

fn chain_tendril(cv: &mut Cv, pts: &[(f32, f32, f32)]) {
    cv.chain(pts, &lit(12.0, 24.0, 10.0, GOLD_RAMP), N);
}

// ---------------------------------------------------------------- Sector 5: the Heartwell

/// 32 Hushborn Thrall: a human frame half-replaced with machine plate, magenta static leaking out.
fn hushborn_thrall() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(10.0, 22.0, 15.0, 30.0, &lit(12.0, 23.0, 8.0, FLESH_RAMP), N);
    cv.rect(16.0, 22.0, 21.0, 30.0, &lit(18.0, 23.0, 8.0, STEEL_RAMP), N);
    cv.poly(
        &[(9.0, 12.0), (16.0, 12.0), (16.0, 23.0), (10.0, 23.0)],
        &lit(11.0, 14.0, 10.0, FLESH_RAMP),
        N,
    );
    cv.poly(
        &[(16.0, 12.0), (23.0, 12.0), (22.0, 23.0), (16.0, 23.0)],
        &lit(18.0, 14.0, 10.0, STEEL_RAMP),
        N,
    );
    limb(&mut cv, (9.0, 13.0), (5.0, 20.0), 2.0, FLESH_RAMP);
    limb(&mut cv, (23.0, 13.0), (27.0, 20.0), 2.3, STEEL_RAMP);
    cv.ballr(16.0, 6.0, 4.0, 4.5, FLESH_RAMP, N);
    cv.rect(16.0, 3.0, 20.0, 9.0, &lit(17.0, 4.0, 6.0, STEEL_RAMP), N);
    cv.px(18, 6, MAGENTA);
    cv.px(19, 6, MAGENTA);
    cv.tex(MAGENTA, 12, 3, FLESH_RAMP[1]);
    fin(cv, MAGENTA)
}

/// 33 Echo Double: two figures, a faded dithered echo trailing a solid magenta original.
fn echo_double() -> Bitmap {
    let mut cv = new_cv();
    let faded = dth(MAGENTA, VIOLET, 10);
    // Echo: the same body a step behind, dithered out.
    cv.rect(5.0, 24.0, 9.0, 30.0, &faded, N);
    cv.rect(10.0, 24.0, 14.0, 30.0, &faded, N);
    cv.poly(
        &[(4.0, 12.0), (16.0, 12.0), (15.0, 24.0), (5.0, 24.0)],
        &faded,
        N,
    );
    cv.ell(10.0, 7.0, 5.0, 5.0, &faded, N);
    // Original: solid, brighter, in front.
    cv.rect(17.0, 24.0, 21.0, 30.0, &flat(MAGENTA), N);
    cv.rect(23.0, 24.0, 27.0, 30.0, &flat(MAGENTA), N);
    cv.poly(
        &[(15.0, 12.0), (28.0, 12.0), (27.0, 24.0), (16.0, 24.0)],
        &lit(20.0, 14.0, 13.0, MAGENTA_RAMP),
        N,
    );
    cv.ell(22.0, 6.0, 4.5, 5.0, &lit(20.0, 4.0, 9.0, MAGENTA_RAMP), N);
    eyes(&mut cv, (20, 5), (24, 5), RED);
    fin(cv, N)
}

/// 34 Marrow Engine: a geared ribcage around a red furnace heart, with piston legs.
fn marrow_engine() -> Bitmap {
    let mut cv = new_cv();
    cv.rect(1.0, 14.0, 4.0, 19.0, &flat(STEEL), N);
    cv.rect(27.0, 14.0, 30.0, 19.0, &flat(STEEL), N);
    ring(&mut cv, 16.0, 16.0, 11.0, 11.0, 2.0, STEEL);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        cv.px(
            (16.0 + a.cos() * 11.5).round() as i32,
            (16.0 + a.sin() * 11.5).round() as i32,
            BONE,
        );
    }
    cv.line(16.0, 6.0, 16.0, 26.0, SHADE);
    cv.line(6.0, 16.0, 26.0, 16.0, SHADE);
    cv.seg(4.0, 4.0, 10.0, 10.0, 1.0, &flat(BONE), N);
    cv.seg(28.0, 4.0, 22.0, 10.0, 1.0, &flat(BONE), N);
    cv.ballr(16.0, 16.0, 4.5, 4.5, ROSE_RAMP, VOID);
    cv.px(15, 14, GOLD);
    fin(cv, RED)
}

/// 35 Static Maw: a huge toothed maw, dark throat crackling with magenta static.
fn static_maw() -> Bitmap {
    let mut cv = new_cv();
    cv.ell(
        16.0,
        16.0,
        13.0,
        12.0,
        &lit(12.0, 10.0, 22.0, MAGENTA_RAMP),
        N,
    );
    cv.ell(16.0, 17.0, 9.0, 8.0, &flat(VOID), N);
    cv.tex(MAGENTA, 40, 9, VOID);
    let mut x = 8;
    while x <= 22 {
        cv.poly(
            &[
                (x as f32, 9.0),
                (x as f32 + 2.0, 15.0),
                (x as f32 + 4.0, 9.0),
            ],
            &flat(BONE),
            N,
        );
        cv.poly(
            &[
                (x as f32, 24.0),
                (x as f32 + 2.0, 18.0),
                (x as f32 + 4.0, 24.0),
            ],
            &flat(BONE),
            N,
        );
        x += 4;
    }
    fin(cv, MAGENTA)
}

// ---------------------------------------------------------------- ad-hoc creatures

/// Hexagonal Hush sigil construct with a glyph at its heart.
fn hex_sigil() -> Bitmap {
    let mut cv = new_cv();
    cv.poly(
        &[
            (16.0, 3.0),
            (27.0, 9.5),
            (27.0, 22.5),
            (16.0, 29.0),
            (5.0, 22.5),
            (5.0, 9.5),
        ],
        &lit(12.0, 10.0, 18.0, VIOLET_RAMP),
        N,
    );
    ring(&mut cv, 16.0, 16.0, 7.0, 7.0, 1.2, MAGENTA);
    cv.poly(
        &[(16.0, 10.0), (21.0, 19.0), (11.0, 19.0)],
        &flat(MAGENTA),
        N,
    );
    cv.px(16, 15, BONE);
    fin(cv, MAGENTA)
}

/// Seeded generic hostile: one of four body plans in one of five colourways.
fn generic(seed: u32) -> Bitmap {
    let (ramp, accent) = match (seed >> 4) % 5 {
        0 => (CYAN_RAMP, CYAN),
        1 => (MAGENTA_RAMP, MAGENTA),
        2 => (ACID_RAMP, ACID),
        3 => (RUST_RAMP, AMBER),
        _ => (VIOLET_RAMP, GOLD),
    };
    let jit = |i: i32| (hash2(i, 0, seed) % 2001) as f32 / 1000.0 - 1.0;
    let mut cv = new_cv();
    match seed % 4 {
        0 => {
            // Round brute with legs.
            for i in 0..3 {
                let x = 9.0 + i as f32 * 7.0;
                limb(&mut cv, (x, 20.0), (x + jit(i) * 2.0, 28.0), 1.4, ramp);
            }
            blob(&mut cv, 16.0, 14.0, 9.0, 8.0, ramp);
            eyes(&mut cv, (13, 12), (18, 12), accent);
        }
        1 => {
            // Chain worm.
            let mut pts = Vec::new();
            for i in 0..6 {
                let t = i as f32 / 5.0;
                pts.push((
                    4.0 + t * 24.0,
                    22.0 - t * 12.0 + jit(i) * 3.0,
                    3.0 - t * 1.0,
                ));
            }
            cv.chain(&pts, &lit(14.0, 12.0, 20.0, ramp), VOID);
            cv.px(27, 9, accent);
        }
        2 => {
            // Biped.
            cv.ell(16.0, 7.0, 4.5, 5.0, &lit(14.0, 5.0, 9.0, ramp), N);
            cv.poly(
                &[(10.0, 13.0), (22.0, 13.0), (21.0, 22.0), (11.0, 22.0)],
                &lit(13.0, 14.0, 12.0, ramp),
                N,
            );
            limb(&mut cv, (10.0, 14.0), (5.0, 22.0), 1.6, ramp);
            limb(&mut cv, (22.0, 14.0), (27.0, 22.0), 1.6, ramp);
            limb(&mut cv, (13.0, 22.0), (12.0, 30.0), 2.0, ramp);
            limb(&mut cv, (19.0, 22.0), (20.0, 30.0), 2.0, ramp);
            eyes(&mut cv, (14, 6), (18, 6), accent);
        }
        _ => {
            // Cluster of three bodies.
            blob(&mut cv, 10.0, 12.0, 6.0, 6.0, ramp);
            blob(&mut cv, 21.0, 12.0, 6.0, 6.0, ramp);
            blob(&mut cv, 16.0, 22.0, 7.0, 5.0, ramp);
            cv.px(9, 11, accent);
            cv.px(20, 11, accent);
            cv.px(15, 21, accent);
        }
    }
    fin(cv, accent)
}

/// 32x32 sprite for a bestiary monster by id (0..36). Unknown ids fall back to a seeded creature.
pub fn monster(id: u8) -> Bitmap {
    match id {
        0 => swarm_rats(),
        1 => sluice_leech(),
        2 => gutter_wraith(),
        3 => scrapper_kid(),
        4 => pipe_eel(),
        5 => lampfly_cloud(),
        6 => rust_mite_brood(),
        7 => wardhound_drone(),
        8 => slag_crawler(),
        9 => conveyor_wight(),
        10 => cinderbat(),
        11 => chainhand_brute(),
        12 => welder_drone(),
        13 => furnace_imp(),
        14 => ingot_golem(),
        15 => overseer_husk(),
        16 => sentry_turret(),
        17 => redaction_specter(),
        18 => vat_reject(),
        19 => cable_weaver(),
        20 => lockstep_guard(),
        21 => archivist_automaton(),
        22 => whisper_terminal(),
        23 => glitch_hound(),
        24 => glass_acolyte(),
        25 => conduit_serpent(),
        26 => rune_sentinel(),
        27 => choir_drone(),
        28 => gloam_moth(),
        29 => votive_construct(),
        30 => hollow_pilgrim(),
        31 => lumen_leech(),
        32 => hushborn_thrall(),
        33 => echo_double(),
        34 => marrow_engine(),
        35 => static_maw(),
        _ => generic((id as u32).wrapping_mul(2_654_435_761)),
    }
}

/// 32x32 sprite for a custom creature picked by keyword in its lowercase name.
pub fn special(name: &str) -> Bitmap {
    let n = name.to_lowercase();
    let has = |ks: &[&str]| ks.iter().any(|k| n.contains(k));
    if has(&["drone"]) {
        drone(CYAN, false)
    } else if has(&["echo"]) {
        echo_double()
    } else if has(&["hex"]) {
        hex_sigil()
    } else if has(&["ghost", "wraith", "spirit"]) {
        gutter_wraith()
    } else if has(&["turret"]) {
        sentry_turret()
    } else if has(&["guard", "warden"]) {
        lockstep_guard()
    } else if has(&["kid", "scav", "thug", "raider", "human", "person"]) {
        scrapper_kid()
    } else if has(&["eel"]) {
        pipe_eel()
    } else if has(&["rat"]) {
        swarm_rats()
    } else if has(&["beast", "hound"]) {
        glitch_hound()
    } else {
        generic(hash_str(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_monsters_are_distinct_and_substantial() {
        let all: Vec<Bitmap> = (0..36u8).map(monster).collect();
        for (i, b) in all.iter().enumerate() {
            assert_eq!((b.w, b.h), (32, 32), "monster {i} size");
            assert!(
                b.filled() > 150,
                "monster {i} too sparse: {} px",
                b.filled()
            );
        }
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i].px, all[j].px, "monsters {i} and {j} are identical");
            }
        }
    }

    #[test]
    fn specials_are_32x32_and_substantial() {
        for name in [
            "Hex Drone",
            "Echo of Ash",
            "Hexwright",
            "Ghost Lamp",
            "Sentry Turret",
            "Lockstep Warden",
            "Scav Kid",
            "Sewer Hound",
            "Plain Thing",
        ] {
            let b = special(name);
            assert_eq!((b.w, b.h), (32, 32), "{name} size");
            assert!(b.filled() > 150, "{name} too sparse: {} px", b.filled());
        }
    }
}

//! Site illustrations (64x40): one bespoke scene per site id 0..40.
//!
//! Each scene is built in layers: a sector backdrop in the sector mood, background glows and
//! silhouettes, midground machinery, foreground figures and water. Shared helpers (lamps, pipes,
//! arches, water, figures, rings) keep the code small; every composition is placed by hand.
use super::canvas::{
    Cv, FLESH_RAMP, GOLD_RAMP, NONE, STEEL_RAMP, VIOLET_RAMP, bay, dth, hash2, lit, s,
};
use crate::Bitmap;
use crate::pal::*;

const W: i32 = 64;
const H: i32 = 40;
/// Idol stone: rust body with an amber rim light.
const IDOL: [u8; 3] = [RUST, RUST, AMBER];

/// 64x40 scenic illustration for site id 0..40 (sector = id / 8).
pub fn site(id: u8) -> Bitmap {
    let mut cv = Cv::new(64, 40);
    let sec = (id / 8).min(4);
    backdrop(&mut cv, sec);
    match id {
        0 => culvert(&mut cv),
        1 => sodium_shrine(&mut cv),
        2 => mite_nest(&mut cv),
        3 => scavenger_camp(&mut cv),
        4 => sluice_valves(&mut cv),
        5 => brineheart_bell(&mut cv),
        6 => drain_chapel(&mut cv),
        7 => pump_alcove(&mut cv),
        8 => slag_gallery(&mut cv),
        9 => ember_shrine(&mut cv),
        10 => cracked_crucible(&mut cv),
        11 => conveyor_ambush(&mut cv),
        12 => slag_gantry(&mut cv),
        13 => smelter_hearth(&mut cv),
        14 => welder_locker(&mut cv),
        15 => grafting_rack(&mut cv),
        16 => redacted_stair(&mut cv),
        17 => cold_dormitory(&mut cv),
        18 => sealed_vault(&mut cv),
        19 => vat_trial(&mut cv),
        20 => glitch_corridor(&mut cv),
        21 => archive_scrub(&mut cv),
        22 => cortex_clinic(&mut cv),
        23 => chip_vault(&mut cv),
        24 => glass_nave(&mut cv),
        25 => votive_font(&mut cv),
        26 => rune_cloister(&mut cv),
        27 => choir_lantern(&mut cv),
        28 => threadmarket_stall(&mut cv),
        29 => gilded_reliquary(&mut cv),
        30 => sentinel_nave(&mut cv),
        31 => cloak_chamber(&mut cv),
        32 => tap_vein(&mut cv),
        33 => mirror_pool(&mut cv),
        34 => static_confessional(&mut cv),
        35 => hushborn_choir(&mut cv),
        36 => marrow_engine(&mut cv),
        37 => severed_chapel(&mut cv),
        38 => implant_forge(&mut cv),
        _ => pale_ledger(&mut cv),
    }
    // Any gap left transparent by a scene takes the sector backdrop, so nothing is see-through.
    backdrop(&mut cv, sec);
    cv.done()
}

// ---------------------------------------------------------------------------------------------
// Sector backdrops (teal/sodium, rust/ember, cold scanlines, violet/gold, magenta/black)
// ---------------------------------------------------------------------------------------------

fn backdrop(cv: &mut Cv, sec: u8) {
    match sec {
        0 => cv.backdrop(&Cv::vgrad(VOID, TEAL, 40)),
        1 => cv.backdrop(&Cv::vgrad(VOID, RUST, 40)),
        2 => cv.backdrop(&|x: i32, y: i32| {
            if y % 4 == 3 && x % 2 == 0 {
                VOID
            } else if bay(x, y) < y * 16 / 40 {
                SHADE
            } else {
                VOID
            }
        }),
        3 => cv.backdrop(&Cv::vgrad(VOID, DEEP, 40)),
        _ => cv.backdrop(&|x: i32, y: i32| {
            let d = ((x - 32) as f32).hypot((y - 40) as f32 * 1.4);
            if d < 12.0 && bay(x, y) < ((1.0 - d / 12.0) * 16.0) as i32 {
                MAGENTA
            } else if d < 34.0 && bay(x, y) < ((1.0 - d / 34.0) * 7.0) as i32 {
                DEEP
            } else {
                VOID
            }
        }),
    }
}

// ---------------------------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------------------------

/// Dithered light spilling over existing (non-transparent) pixels around (cx, cy).
fn glow(cv: &mut Cv, cx: f32, cy: f32, r: f32, c: u8) {
    for y in 0..H {
        for x in 0..W {
            if cv.get(x, y) == 0 {
                continue;
            }
            let d = (x as f32 - cx).hypot(y as f32 - cy);
            // quadratic falloff with a low peak: a tint around the source, not a wash
            let k = (1.0 - d / r).max(0.0);
            if d < r && bay(x, y) < (k * k * 7.0) as i32 {
                cv.px(x, y, c);
            }
        }
    }
}

/// Sparse dots of `c` on existing pixels inside a box.
#[allow(clippy::too_many_arguments)]
fn speck(cv: &mut Cv, x0: i32, y0: i32, x1: i32, y1: i32, c: u8, dens: u32, seed: u32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            if cv.get(x, y) != 0 && hash2(x, y, seed) % 100 < dens {
                cv.px(x, y, c);
            }
        }
    }
}

/// Hanging lamp: chain from the top edge, lit bulb, dithered halo.
fn hang(cv: &mut Cv, x: f32, y: f32, c: u8) {
    cv.vline(x as i32, 0, (y - 2.0) as i32, STEEL);
    cv.ell(x, y, 1.6, 1.8, &s(c), VOID);
    glow(cv, x, y, 13.0, c);
}

/// Standing lamp on a post that reaches the floor (y1).
fn post_lamp(cv: &mut Cv, x: f32, y: f32, y1: f32, c: u8) {
    cv.vline(x as i32, y as i32, y1 as i32, SHADE);
    cv.ell(x, y, 1.6, 1.4, &s(c), VOID);
    glow(cv, x, y, 11.0, c);
}

fn pipe_h(cv: &mut Cv, x0: f32, x1: f32, y: f32, t: f32) {
    cv.rect(x0, y - t, x1, y + t, &dth(STEEL, SHADE, 9), VOID);
}

fn pipe_v(cv: &mut Cv, x: f32, y0: f32, y1: f32, t: f32) {
    cv.rect(x - t, y0, x + t, y1, &dth(STEEL, SHADE, 9), VOID);
}

fn pillar(cv: &mut Cv, x0: f32, x1: f32, y0: f32, y1: f32) {
    cv.rect(x0, y0, x1, y1, &lit(x0, y0, 18.0, STEEL_RAMP), VOID);
}

/// Semicircular arch ring (radius r, thickness t) sitting on `base`, with legs down to `bottom`.
#[allow(clippy::too_many_arguments)]
fn arch(
    cv: &mut Cv,
    cx: f32,
    base: f32,
    r: f32,
    t: f32,
    bottom: f32,
    f: &dyn Fn(i32, i32) -> u8,
    oc: u8,
) {
    cv.shape(
        &move |x: f32, y: f32| {
            let dx = x - cx;
            if y <= base {
                let d = dx.hypot(y - base);
                d <= r && d >= r - t
            } else {
                y <= bottom && dx.abs() <= r && dx.abs() >= r - t
            }
        },
        f,
        oc,
    );
}

/// Wheel valve with spokes and a centre light.
fn valve(cv: &mut Cv, x: f32, y: f32, r: f32, c: u8) {
    cv.ell(x, y, r, r, &dth(STEEL, SHADE, 8), VOID);
    cv.ell(x, y, r - 1.5, r - 1.5, &s(SHADE), NONE);
    cv.line(x - r + 1.0, y, x + r - 1.0, y, STEEL);
    cv.line(x, y - r + 1.0, x, y + r - 1.0, STEEL);
    cv.px(x as i32, y as i32, c);
}

/// Draws a figure into a mask, then paints it in `c` with a 1px steel rim light on its edge,
/// so silhouettes stay readable against dark backdrops.
fn fig(cv: &mut Cv, c: u8, draw: &dyn Fn(&mut Cv, u8)) {
    let mut mask = Cv::new(64, 40);
    draw(&mut mask, c);
    for y in 0..H {
        for x in 0..W {
            if mask.get(x, y) == 0 {
                continue;
            }
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dy)| mask.get(x + dx, y + dy) == 0);
            cv.px(x, y, if edge { STEEL } else { c });
        }
    }
}

/// Silhouette figure: feet at y + h.
fn person(cv: &mut Cv, x: f32, y: f32, h: f32, c: u8) {
    fig(cv, c, &move |t: &mut Cv, col: u8| {
        let f = s(col);
        t.ell(x, y, 1.5, 1.6, &f, NONE);
        t.rect(x - 2.0, y + 2.5, x + 2.0, y + h * 0.65, &f, NONE);
        t.rect(x - 1.8, y + h * 0.65, x - 0.2, y + h, &f, NONE);
        t.rect(x + 0.2, y + h * 0.65, x + 1.8, y + h, &f, NONE);
    });
}

/// Hooded, robed silhouette: feet at y + h.
fn robed(cv: &mut Cv, x: f32, y: f32, h: f32, c: u8) {
    fig(cv, c, &move |t: &mut Cv, col: u8| {
        let f = s(col);
        t.ell(x, y, 1.6, 1.8, &f, NONE);
        t.poly(
            &[
                (x - 2.5, y + 2.5),
                (x + 2.5, y + 2.5),
                (x + 3.5, y + h),
                (x - 3.5, y + h),
            ],
            &f,
            NONE,
        );
    });
}

/// Water surface from y0 to the bottom edge: dark body with light ripple rows.
fn water(cv: &mut Cv, y0: i32, dark: u8, light: u8) {
    cv.rect(
        0.0,
        y0 as f32,
        63.0,
        39.0,
        &move |x: i32, y: i32| {
            if (y - y0) % 3 == 0 && bay(x, y) < 9 {
                light
            } else {
                dark
            }
        },
        NONE,
    );
}

/// Dithered reflection of the rows just above `line`, mirrored below it.
fn reflect(cv: &mut Cv, line: i32, depth: i32) {
    for d in 1..=depth {
        for x in 0..W {
            let src = cv.get(x, line - d);
            let dy = line + d - 1;
            if src != 0 && dy < H && !hash2(x, dy, 5).is_multiple_of(3) {
                cv.px(x, dy, src);
            }
        }
    }
}

/// Elliptical ring of relative width t in colour c.
fn ring(cv: &mut Cv, cx: f32, cy: f32, rx: f32, ry: f32, t: f32, c: u8) {
    for y in 0..H {
        for x in 0..W {
            let e = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
            if e <= 1.0 && e >= (1.0 - t).powi(2) {
                cv.px(x, y, c);
            }
        }
    }
}

/// Floor band from y0 with a dithered top edge.
fn floor(cv: &mut Cv, y0: f32, c: u8) {
    cv.rect(0.0, y0, 63.0, 39.0, &dth(c, VOID, 10), NONE);
}

/// Cables: a vertical run and a sagging run.
fn cables(cv: &mut Cv) {
    cv.line(20.0, 0.0, 20.0, 39.0, SHADE);
    cv.line(0.0, 30.0, 20.0, 36.0, SHADE);
}

// ---------------------------------------------------------------------------------------------
// Sector 1 — Sump Terraces (teal, sodium amber)
// ---------------------------------------------------------------------------------------------

fn culvert(cv: &mut Cv) {
    arch(cv, 32.0, 14.0, 20.0, 3.0, 27.0, &dth(STEEL, SHADE, 8), VOID);
    cv.rect(15.0, 0.0, 49.0, 26.0, &dth(VOID, SHADE, 5), NONE);
    pipe_v(cv, 56.0, 0.0, 9.0, 1.5);
    pipe_v(cv, 6.0, 0.0, 12.0, 1.5);
    water(cv, 26, TEAL, CYAN);
    reflect(cv, 26, 7);
    // the thing under the surface: a dorsal fin inside a ring of ripples
    ring(cv, 41.0, 30.0, 9.0, 2.5, 0.3, CYAN);
    cv.poly(&[(36.0, 31.0), (40.0, 22.0), (44.0, 31.0)], &s(VOID), NONE);
    glow(cv, 41.0, 30.0, 10.0, CYAN);
}

fn sodium_shrine(cv: &mut Cv) {
    hang(cv, 18.0, 8.0, AMBER);
    hang(cv, 32.0, 6.0, AMBER);
    hang(cv, 46.0, 8.0, AMBER);
    floor(cv, 32.0, SHADE);
    cv.ell(32.0, 25.0, 8.0, 3.0, &dth(STEEL, SHADE, 8), VOID);
    cv.rect(
        28.0,
        25.0,
        36.0,
        33.0,
        &lit(30.0, 26.0, 10.0, STEEL_RAMP),
        VOID,
    );
    cv.ell(32.0, 24.0, 5.0, 1.4, &s(SHADE), NONE);
    glow(cv, 32.0, 24.0, 14.0, AMBER);
    person(cv, 14.0, 24.0, 14.0, VOID);
    person(cv, 50.0, 26.0, 12.0, VOID);
}

fn mite_nest(cv: &mut Cv) {
    pipe_h(cv, 0.0, 63.0, 4.0, 2.0);
    for i in 0..4 {
        cv.px(14 + i * 13, 6 + (i % 2), CYAN);
        cv.vline(14 + i * 13, 7, 8 + (i % 2), STEEL);
    }
    floor(cv, 34.0, SHADE);
    cv.ell(32.0, 36.0, 17.0, 8.0, &dth(RUST, SHADE, 10), VOID);
    cv.ell(32.0, 31.0, 9.0, 4.0, &s(RUST), VOID);
    speck(cv, 14, 26, 50, 40, ACID, 7, 11);
    cv.px(28, 29, ACID);
    cv.px(35, 29, ACID);
    glow(cv, 31.0, 30.0, 9.0, ACID);
}

fn scavenger_camp(cv: &mut Cv) {
    floor(cv, 33.0, SHADE);
    cv.poly(
        &[(6.0, 35.0), (16.0, 19.0), (26.0, 35.0)],
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    cv.line(16.0, 19.0, 16.0, 14.0, STEEL);
    // campfire
    cv.poly(&[(37.0, 36.0), (40.0, 27.0), (43.0, 36.0)], &s(AMBER), VOID);
    cv.poly(&[(39.0, 36.0), (40.0, 31.0), (41.0, 36.0)], &s(GOLD), NONE);
    glow(cv, 40.0, 33.0, 14.0, AMBER);
    person(cv, 33.0, 24.0, 12.0, VOID);
    person(cv, 47.0, 25.0, 11.0, VOID);
    // crates and a cyan sign on a pole
    cv.rect(52.0, 29.0, 60.0, 37.0, &dth(STEEL, SHADE, 8), VOID);
    cv.rect(52.0, 33.0, 60.0, 34.0, &s(RUST), NONE);
    cv.vline(62, 14, 28, STEEL);
    cv.rect(58.0, 10.0, 63.0, 15.0, &s(CYAN), VOID);
    glow(cv, 60.0, 12.0, 8.0, CYAN);
}

fn sluice_valves(cv: &mut Cv) {
    pipe_h(cv, 0.0, 63.0, 16.0, 1.5);
    pipe_v(cv, 16.0, 16.0, 39.0, 1.5);
    pipe_v(cv, 48.0, 16.0, 26.0, 1.5);
    valve(cv, 10.0, 16.0, 4.0, CYAN);
    valve(cv, 32.0, 16.0, 4.0, RED);
    valve(cv, 54.0, 16.0, 4.0, ACID);
    // sluice stream falling from the centre valve into the basin
    cv.rect(31.0, 20.0, 33.0, 33.0, &dth(CYAN, TEAL, 10), NONE);
    water(cv, 33, TEAL, CYAN);
    ring(cv, 32.0, 35.0, 7.0, 2.0, 0.35, CYAN);
    glow(cv, 32.0, 16.0, 9.0, RED);
    glow(cv, 54.0, 16.0, 6.0, ACID);
}

fn brineheart_bell(cv: &mut Cv) {
    cv.vline(32, 0, 4, STEEL);
    // bell body: dome plus flared skirt, bronze gradient
    let bronze = lit(26.0, 14.0, 22.0, GOLD_RAMP);
    cv.ell(32.0, 13.0, 10.0, 8.0, &bronze, VOID);
    cv.poly(
        &[(20.0, 14.0), (44.0, 14.0), (50.0, 29.0), (14.0, 29.0)],
        &bronze,
        VOID,
    );
    cv.rect(18.0, 27.0, 46.0, 29.0, &s(RUST), NONE);
    // the heart inside the bell
    cv.ell(29.0, 20.0, 2.5, 2.5, &s(CYAN), NONE);
    cv.ell(35.0, 20.0, 2.5, 2.5, &s(CYAN), NONE);
    cv.poly(&[(26.5, 21.0), (37.5, 21.0), (32.0, 27.0)], &s(CYAN), NONE);
    glow(cv, 32.0, 21.0, 12.0, CYAN);
    water(cv, 33, TEAL, CYAN);
    reflect(cv, 33, 6);
    ring(cv, 32.0, 35.0, 12.0, 2.5, 0.3, CYAN);
}

fn drain_chapel(cv: &mut Cv) {
    // pointed lancet windows lit from outside
    for &cx in &[12.0f32, 52.0] {
        cv.poly(
            &[
                (cx - 5.0, 30.0),
                (cx - 5.0, 12.0),
                (cx, 3.0),
                (cx + 5.0, 12.0),
                (cx + 5.0, 30.0),
            ],
            &dth(CYAN, TEAL, 8),
            VOID,
        );
        cv.vline(cx as i32, 6, 28, VOID);
    }
    // pipe cross above the altar
    pipe_v(cv, 32.0, 0.0, 12.0, 1.5);
    pipe_h(cv, 26.0, 38.0, 8.0, 1.5);
    pillar(cv, 0.0, 3.0, 0.0, 39.0);
    pillar(cv, 60.0, 63.0, 0.0, 39.0);
    // altar with a candle
    cv.rect(
        27.0,
        22.0,
        37.0,
        31.0,
        &lit(31.0, 24.0, 10.0, STEEL_RAMP),
        VOID,
    );
    cv.rect(31.0, 17.0, 32.0, 21.0, &s(BONE), NONE);
    cv.px(31, 16, AMBER);
    glow(cv, 31.5, 17.0, 9.0, AMBER);
    // pews
    cv.rect(3.0, 33.0, 21.0, 35.0, &s(SHADE), VOID);
    cv.rect(43.0, 33.0, 61.0, 35.0, &s(SHADE), VOID);
    floor(cv, 36.0, SHADE);
    robed(cv, 21.0, 16.0, 22.0, VOID);
}

fn pump_alcove(cv: &mut Cv) {
    cv.rect(20.0, 6.0, 46.0, 38.0, &dth(STEEL, SHADE, 7), VOID);
    cv.rect(23.0, 10.0, 41.0, 21.0, &s(VOID), VOID);
    cv.ell(
        15.0,
        22.0,
        4.0,
        6.0,
        &lit(13.0, 19.0, 10.0, STEEL_RAMP),
        VOID,
    );
    pipe_h(cv, 15.0, 22.0, 30.0, 1.5);
    pipe_v(cv, 15.0, 30.0, 39.0, 1.5);
    // keypad: cyan readout and coloured buttons
    cv.rect(25.0, 12.0, 39.0, 14.0, &s(CYAN), NONE);
    cv.px(26, 24, ACID);
    cv.px(31, 24, CYAN);
    cv.px(36, 24, AMBER);
    cv.px(26, 28, RED);
    // vend slot with a bright item
    cv.rect(26.0, 31.0, 38.0, 35.0, &s(VOID), VOID);
    cv.rect(29.0, 33.0, 35.0, 34.0, &s(ACID), NONE);
    floor(cv, 36.0, SHADE);
    glow(cv, 32.0, 13.0, 12.0, CYAN);
}

// ---------------------------------------------------------------------------------------------
// Sector 2 — Foundry Veins (rust, ember)
// ---------------------------------------------------------------------------------------------

fn slag_gallery(cv: &mut Cv) {
    // gallery rail with posts across the foreground
    cv.rect(0.0, 28.0, 63.0, 30.0, &s(STEEL), VOID);
    for x in (0..64).step_by(8) {
        cv.vline(x, 30, 37, SHADE);
    }
    // ladle tipped to pour
    cv.poly(
        &[(24.0, 8.0), (40.0, 6.0), (42.0, 15.0), (27.0, 19.0)],
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    cv.poly(
        &[(40.0, 17.0), (44.0, 17.0), (47.0, 30.0), (42.0, 30.0)],
        &dth(AMBER, RED, 10),
        NONE,
    );
    cv.rect(34.0, 34.0, 56.0, 39.0, &dth(RED, AMBER, 9), VOID);
    glow(cv, 46.0, 34.0, 16.0, AMBER);
    person(cv, 12.0, 14.0, 14.0, VOID);
}

fn ember_shrine(cv: &mut Cv) {
    pillar(cv, 0.0, 6.0, 0.0, 39.0);
    pillar(cv, 57.0, 63.0, 0.0, 39.0);
    // pit of coals at the bottom
    cv.ell(32.0, 40.0, 24.0, 8.0, &dth(RED, AMBER, 10), VOID);
    // idol on a plinth
    cv.rect(24.0, 28.0, 40.0, 33.0, &lit(28.0, 28.0, 14.0, IDOL), VOID);
    cv.rect(27.0, 17.0, 37.0, 28.0, &lit(29.0, 20.0, 12.0, IDOL), VOID);
    cv.ell(32.0, 13.0, 4.5, 4.5, &lit(29.0, 11.0, 9.0, IDOL), VOID);
    cv.px(30, 12, AMBER);
    cv.px(34, 12, AMBER);
    speck(cv, 4, 0, 60, 26, AMBER, 4, 21);
    speck(cv, 4, 0, 60, 26, RED, 2, 22);
    glow(cv, 32.0, 30.0, 18.0, AMBER);
}

fn cracked_crucible(cv: &mut Cv) {
    // bowl with a molten rim
    cv.poly(
        &[(15.0, 10.0), (49.0, 10.0), (42.0, 26.0), (22.0, 26.0)],
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    cv.ell(32.0, 10.0, 16.0, 3.0, &dth(AMBER, RED, 8), VOID);
    // cracks leaking light
    cv.line(24.0, 14.0, 30.0, 22.0, VOID);
    cv.line(30.0, 22.0, 34.0, 18.0, AMBER);
    cv.line(36.0, 13.0, 41.0, 20.0, VOID);
    cv.line(20.0, 18.0, 25.0, 12.0, AMBER);
    cv.rect(22.0, 26.0, 26.0, 34.0, &s(SHADE), VOID);
    cv.rect(38.0, 26.0, 42.0, 34.0, &s(SHADE), VOID);
    floor(cv, 35.0, SHADE);
    // a gamble: a spinning coin and a die
    cv.ell(50.0, 6.0, 2.5, 2.5, &s(GOLD), VOID);
    cv.px(50, 6, BONE);
    cv.rect(5.0, 3.0, 11.0, 9.0, &s(BONE), VOID);
    for (x, y) in [(7, 5), (9, 7), (7, 7), (9, 5)] {
        cv.px(x, y, VOID);
    }
    glow(cv, 32.0, 14.0, 20.0, RED);
}

fn conveyor_ambush(cv: &mut Cv) {
    // belt running across the scene
    cv.rect(0.0, 22.0, 63.0, 27.0, &dth(STEEL, SHADE, 8), VOID);
    for x in (0..64).step_by(4) {
        cv.vline(x, 23, 26, SHADE);
    }
    for &x in &[3.0f32, 60.0] {
        cv.ell(x, 25.0, 2.5, 2.5, &s(SHADE), VOID);
    }
    pillar(cv, 6.0, 9.0, 27.0, 39.0);
    pillar(cv, 54.0, 57.0, 27.0, 39.0);
    // claws dropping from the gantry
    cv.line(20.0, 0.0, 20.0, 9.0, STEEL);
    cv.poly(&[(17.0, 9.0), (23.0, 9.0), (20.0, 14.0)], &s(STEEL), VOID);
    cv.line(42.0, 0.0, 42.0, 6.0, STEEL);
    cv.poly(&[(39.0, 6.0), (45.0, 6.0), (42.0, 11.0)], &s(STEEL), VOID);
    // hidden figure on the belt
    person(cv, 32.0, 9.0, 13.0, VOID);
    cv.px(26, 14, RED);
    cv.px(38, 14, RED);
    speck(cv, 14, 0, 50, 20, AMBER, 5, 31);
    glow(cv, 32.0, 6.0, 10.0, RED);
}

fn slag_gantry(cv: &mut Cv) {
    // lattice truss across the top
    cv.rect(0.0, 0.0, 63.0, 3.0, &s(STEEL), VOID);
    for x in (0..64).step_by(6) {
        cv.line(x as f32, 3.0, x as f32 + 5.0, 0.0, SHADE);
    }
    cv.vline(8, 3, 39, STEEL);
    cv.vline(56, 3, 39, STEEL);
    // slag bucket on a hook
    cv.vline(30, 3, 13, STEEL);
    cv.poly(
        &[(22.0, 13.0), (38.0, 13.0), (35.0, 23.0), (25.0, 23.0)],
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    cv.ell(30.0, 13.0, 8.0, 2.0, &dth(AMBER, RED, 8), VOID);
    glow(cv, 30.0, 17.0, 14.0, AMBER);
    // boss on a platform at right
    cv.rect(40.0, 30.0, 58.0, 33.0, &s(SHADE), VOID);
    cv.poly(
        &[(42.0, 30.0), (56.0, 30.0), (53.0, 14.0), (45.0, 14.0)],
        &s(VOID),
        NONE,
    );
    cv.ell(49.0, 11.0, 3.5, 4.0, &s(VOID), NONE);
    cv.px(47, 11, RED);
    cv.px(51, 11, RED);
    cv.poly(
        &[
            (44.0, 8.0),
            (46.0, 4.0),
            (49.0, 6.0),
            (52.0, 4.0),
            (54.0, 8.0),
        ],
        &s(GOLD),
        VOID,
    );
    floor(cv, 34.0, SHADE);
}

fn smelter_hearth(cv: &mut Cv) {
    // furnace mouth with an ember core
    cv.ell(32.0, 34.0, 11.0, 9.0, &dth(RED, AMBER, 9), VOID);
    arch(cv, 32.0, 28.0, 14.0, 3.0, 39.0, &dth(STEEL, SHADE, 8), VOID);
    glow(cv, 32.0, 32.0, 16.0, AMBER);
    // thread-wraith figure with cyan threads
    robed(cv, 9.0, 12.0, 26.0, VOID);
    cv.line(9.0, 13.0, 22.0, 5.0, CYAN);
    cv.line(22.0, 5.0, 40.0, 3.0, CYAN);
    cv.line(9.0, 20.0, 19.0, 26.0, CYAN);
    cv.line(19.0, 26.0, 26.0, 38.0, CYAN);
    cv.line(9.0, 8.0, 3.0, 2.0, CYAN);
    floor(cv, 36.0, SHADE);
}

fn welder_locker(cv: &mut Cv) {
    for i in 0..5 {
        let x = 3.0 + i as f32 * 11.0;
        cv.rect(x, 6.0, x + 8.0, 36.0, &dth(STEEL, SHADE, 8), VOID);
        cv.px(x as i32 + 6, 20 + (i % 2), VOID);
        cv.hline(x as i32, x as i32 + 8, 14, VOID);
    }
    // one locker is open, spilling light
    cv.rect(41.0, 6.0, 52.0, 36.0, &s(BONE), NONE);
    cv.rect(51.0, 6.0, 53.0, 36.0, &s(SHADE), VOID);
    // welding mask on a hook
    cv.vline(58, 2, 6, STEEL);
    cv.ell(58.0, 11.0, 3.0, 3.5, &s(STEEL), VOID);
    cv.rect(56.0, 10.0, 60.0, 11.0, &s(VOID), NONE);
    // torch sparks
    speck(cv, 30, 8, 50, 30, AMBER, 12, 41);
    speck(cv, 30, 8, 50, 30, GOLD, 5, 42);
    glow(cv, 46.0, 20.0, 12.0, AMBER);
    floor(cv, 36.0, SHADE);
}

fn grafting_rack(cv: &mut Cv) {
    cv.vline(8, 0, 39, STEEL);
    cv.vline(56, 0, 39, STEEL);
    cv.hline(8, 56, 3, STEEL);
    cv.hline(8, 56, 33, STEEL);
    // graft torso held in clamps
    cv.ell(
        32.0,
        20.0,
        9.0,
        11.0,
        &lit(28.0, 16.0, 16.0, FLESH_RAMP),
        VOID,
    );
    cv.rect(26.0, 12.0, 30.0, 16.0, &s(STEEL), VOID);
    cv.rect(34.0, 24.0, 38.0, 28.0, &s(STEEL), VOID);
    // cyan implant wiring running to the rack
    cv.line(32.0, 9.0, 32.0, 3.0, CYAN);
    cv.line(27.0, 14.0, 14.0, 3.0, CYAN);
    cv.line(36.0, 27.0, 50.0, 33.0, CYAN);
    cv.line(36.0, 26.0, 46.0, 14.0, CYAN);
    // tools on the rack
    cv.rect(10.0, 12.0, 12.0, 26.0, &s(SHADE), NONE);
    cv.ell(11.0, 30.0, 2.0, 2.0, &s(STEEL), VOID);
    glow(cv, 32.0, 20.0, 12.0, CYAN);
    floor(cv, 35.0, SHADE);
}

// ---------------------------------------------------------------------------------------------
// Sector 3 — Archive Annex (cold white, acid scanlines)
// ---------------------------------------------------------------------------------------------

fn redacted_stair(cv: &mut Cv) {
    // stepped mass descending to the right
    for i in 0..8 {
        let x = i as f32 * 8.0;
        let top = 4.0 + i as f32 * 4.0;
        cv.rect(x, top, x + 7.0, 39.0, &dth(STEEL, SHADE, 8), VOID);
    }
    // redaction bars over the treads
    cv.rect(10.0, 11.0, 26.0, 13.0, &s(VOID), NONE);
    cv.rect(34.0, 19.0, 52.0, 21.0, &s(VOID), NONE);
    cv.rect(44.0, 27.0, 60.0, 29.0, &s(VOID), NONE);
    person(cv, 17.0, 6.0, 12.0, VOID);
    glow(cv, 58.0, 34.0, 14.0, BONE);
}

fn cold_dormitory(cv: &mut Cv) {
    for i in 0..4 {
        let x = 9.0 + i as f32 * 14.0;
        cv.ell(
            x,
            25.0,
            5.5,
            11.0,
            &lit(x - 2.0, 18.0, 10.0, [SHADE, STEEL, BONE]),
            VOID,
        );
        cv.ell(x, 24.0, 2.8, 6.0, &s(VOID), NONE);
        cv.ell(x, 22.0, 1.2, 1.4, &s(BONE), NONE);
    }
    speck(cv, 0, 0, 63, 10, BONE, 8, 51);
    cv.hline(0, 63, 36, SHADE);
    glow(cv, 32.0, 2.0, 40.0, BONE);
}

fn sealed_vault(cv: &mut Cv) {
    // circular vault door in a steel frame
    cv.rect(4.0, 0.0, 12.0, 39.0, &s(SHADE), VOID);
    cv.rect(52.0, 0.0, 60.0, 39.0, &s(SHADE), VOID);
    cv.ell(
        32.0,
        20.0,
        18.0,
        18.0,
        &lit(24.0, 12.0, 26.0, STEEL_RAMP),
        VOID,
    );
    ring(cv, 32.0, 20.0, 15.0, 15.0, 0.12, VOID);
    cv.ell(32.0, 20.0, 9.0, 9.0, &dth(STEEL, SHADE, 8), VOID);
    // locking bolts around the rim
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        cv.px(
            (32.0 + 16.5 * a.cos()) as i32,
            (20.0 + 16.5 * a.sin()) as i32,
            BONE,
        );
    }
    // seal stamp and wheel
    cv.ell(32.0, 20.0, 3.5, 3.5, &s(RED), VOID);
    cv.line(26.0, 20.0, 38.0, 20.0, VOID);
    cv.line(32.0, 14.0, 32.0, 26.0, VOID);
    // a warden in front of the door
    person(cv, 10.0, 22.0, 17.0, VOID);
    cv.px(9, 24, RED);
    glow(cv, 32.0, 20.0, 22.0, ACID);
    floor(cv, 36.0, SHADE);
}

fn vat_trial(cv: &mut Cv) {
    pipe_h(cv, 0.0, 63.0, 3.0, 1.5);
    for &x in &[6.0f32, 24.0, 42.0] {
        // glass vat with acid fluid
        cv.rect(x, 7.0, x + 12.0, 35.0, &dth(ACID, STEEL, 8), VOID);
        cv.rect(x - 1.0, 5.0, x + 13.0, 7.0, &s(STEEL), VOID);
        cv.rect(x - 1.0, 35.0, x + 13.0, 37.0, &s(STEEL), VOID);
        cv.vline((x + 6.0) as i32, 8, 34, STEEL);
        cv.px((x + 3.0) as i32, 14, BONE);
        pipe_v(cv, x + 6.0, 3.0, 5.0, 1.0);
    }
    // subject floating in the middle vat
    person(cv, 30.0, 16.0, 14.0, VOID);
    speck(cv, 6, 8, 54, 34, ACID, 4, 61);
    glow(cv, 30.0, 20.0, 18.0, ACID);
    floor(cv, 37.0, SHADE);
}

fn glitch_corridor(cv: &mut Cv) {
    // perspective walls and ceiling/floor lines
    cv.line(0.0, 0.0, 20.0, 10.0, STEEL);
    cv.line(63.0, 0.0, 43.0, 10.0, STEEL);
    cv.line(0.0, 39.0, 20.0, 29.0, STEEL);
    cv.line(63.0, 39.0, 43.0, 29.0, STEEL);
    cv.rect(20.0, 10.0, 43.0, 29.0, &dth(BONE, SHADE, 10), VOID);
    cv.rect(0.0, 0.0, 19.0, 39.0, &dth(STEEL, SHADE, 9), NONE);
    cv.rect(44.0, 0.0, 63.0, 39.0, &dth(STEEL, SHADE, 9), NONE);
    cv.rect(28.0, 14.0, 36.0, 26.0, &s(VOID), NONE);
    person(cv, 32.0, 15.0, 11.0, VOID);
    // glitch: horizontal tears across the scene
    cv.shift_rows(12, 16, 3);
    cv.shift_rows(23, 26, -4);
    speck(cv, 20, 10, 43, 29, ACID, 6, 71);
    glow(cv, 32.0, 20.0, 16.0, BONE);
}

fn archive_scrub(cv: &mut Cv) {
    // shelves of data drums
    for row in 0..4 {
        let y = 5.0 + row as f32 * 8.0;
        cv.rect(2.0, y, 22.0, y + 6.0, &s(SHADE), VOID);
        for k in 0..9 {
            let c = [STEEL, BONE, STEEL, SHADE][((k + row) % 4) as usize];
            cv.vline(4 + k * 2, y as i32 + 1, y as i32 + 5, c);
        }
    }
    // scrubber machine with a sweeping beam
    cv.rect(28.0, 14.0, 46.0, 34.0, &dth(STEEL, SHADE, 8), VOID);
    cv.ell(37.0, 14.0, 5.0, 4.0, &dth(STEEL, SHADE, 8), VOID);
    cv.poly(
        &[(44.0, 22.0), (50.0, 22.0), (60.0, 38.0), (34.0, 38.0)],
        &dth(ACID, VIOLET, 3),
        NONE,
    );
    cv.seg(46.0, 22.0, 52.0, 18.0, 1.0, &s(STEEL), VOID);
    speck(cv, 26, 32, 48, 37, ACID, 20, 81);
    glow(cv, 37.0, 14.0, 9.0, ACID);
    floor(cv, 36.0, SHADE);
}

fn cortex_clinic(cv: &mut Cv) {
    // scanner ring over the bed
    ring(cv, 32.0, 14.0, 10.0, 10.0, 0.2, STEEL);
    cv.seg(50.0, 0.0, 36.0, 6.0, 0.8, &s(STEEL), VOID);
    // cyan scan beam
    cv.poly(
        &[(28.0, 14.0), (36.0, 14.0), (44.0, 26.0), (20.0, 26.0)],
        &dth(CYAN, TEAL, 6),
        NONE,
    );
    // bed and patient
    cv.rect(12.0, 26.0, 52.0, 30.0, &s(STEEL), VOID);
    cv.rect(14.0, 30.0, 17.0, 36.0, &s(SHADE), NONE);
    cv.rect(47.0, 30.0, 50.0, 36.0, &s(SHADE), NONE);
    cv.ell(
        32.0,
        23.0,
        6.0,
        3.5,
        &dth(FLESH_RAMP[1], FLESH_RAMP[0], 8),
        VOID,
    );
    cv.line(14.0, 0.0, 14.0, 10.0, SHADE);
    speck(cv, 20, 26, 44, 30, CYAN, 8, 91);
    glow(cv, 32.0, 14.0, 18.0, CYAN);
    floor(cv, 36.0, SHADE);
}

fn chip_vault(cv: &mut Cv) {
    // wall of chip slots
    for row in 0..3 {
        for col in 0..4 {
            let x = 3.0 + col as f32 * 5.0;
            let y = 5.0 + row as f32 * 7.0;
            cv.rect(x, y, x + 3.0, y + 4.0, &s(VOID), SHADE);
            cv.px(
                x as i32 + 1,
                y as i32 + 2,
                if (row + col) % 2 == 0 { ACID } else { BONE },
            );
        }
    }
    cables(cv);
    // the vault door
    cv.rect(
        22.0,
        4.0,
        46.0,
        39.0,
        &lit(30.0, 10.0, 26.0, STEEL_RAMP),
        VOID,
    );
    ring(cv, 34.0, 20.0, 8.0, 12.0, 0.15, VOID);
    // one chip seated in a glowing slot
    cv.rect(31.0, 17.0, 37.0, 23.0, &s(ACID), VOID);
    cv.px(34, 20, VOID);
    glow(cv, 34.0, 20.0, 14.0, ACID);
}

// ---------------------------------------------------------------------------------------------
// Sector 4 — Lattice Cathedral (violet, gold glass)
// ---------------------------------------------------------------------------------------------

fn glass_nave(cv: &mut Cv) {
    pillar(cv, 0.0, 5.0, 0.0, 39.0);
    pillar(cv, 58.0, 63.0, 0.0, 39.0);
    // three tall lancet windows lit gold
    for &cx in &[16.0f32, 32.0, 48.0] {
        cv.poly(
            &[
                (cx - 5.0, 30.0),
                (cx - 5.0, 12.0),
                (cx, 2.0),
                (cx + 5.0, 12.0),
                (cx + 5.0, 30.0),
            ],
            &dth(GOLD, VIOLET, 10),
            VOID,
        );
        cv.line(cx, 3.0, cx, 29.0, VIOLET);
        cv.line(cx - 4.0, 16.0, cx + 4.0, 16.0, VIOLET);
        cv.line(cx - 4.0, 24.0, cx + 4.0, 24.0, VIOLET);
    }
    // shattered pews on the floor
    cv.poly(
        &[(8.0, 33.0), (22.0, 30.0), (24.0, 35.0), (10.0, 36.0)],
        &s(SHADE),
        VOID,
    );
    cv.poly(
        &[(36.0, 36.0), (48.0, 31.0), (56.0, 33.0), (52.0, 37.0)],
        &s(SHADE),
        VOID,
    );
    cv.poly(&[(26.0, 31.0), (32.0, 30.0), (30.0, 34.0)], &s(SHADE), VOID);
    speck(cv, 4, 26, 60, 39, GOLD, 6, 101);
    speck(cv, 4, 26, 60, 39, VIOLET, 5, 102);
    glow(cv, 32.0, 16.0, 26.0, GOLD);
    floor(cv, 35.0, DEEP);
}

fn votive_font(cv: &mut Cv) {
    // font with violet basin
    cv.rect(
        28.0,
        26.0,
        36.0,
        34.0,
        &lit(30.0, 28.0, 12.0, VIOLET_RAMP),
        VOID,
    );
    cv.ell(32.0, 25.0, 8.0, 3.0, &dth(VIOLET, DEEP, 8), VOID);
    // rune ring on the floor
    ring(cv, 32.0, 36.0, 22.0, 4.0, 0.25, VIOLET);
    // floating votive lights
    for &(x, y) in &[(14.0f32, 14.0f32), (48.0, 9.0), (20.0, 5.0), (44.0, 22.0)] {
        cv.ell(x, y, 1.5, 1.5, &s(GOLD), VOID);
        glow(cv, x, y, 8.0, GOLD);
    }
    glow(cv, 32.0, 22.0, 12.0, VIOLET);
}

fn rune_cloister(cv: &mut Cv) {
    // arcade of four arches, each with a glyph
    for (i, &cx) in [9.0f32, 23.0, 37.0, 51.0].iter().enumerate() {
        arch(cv, cx, 14.0, 7.0, 1.5, 34.0, &dth(VIOLET, DEEP, 8), VOID);
        let g = i as i32;
        cv.line(cx - 2.0, 18.0 + (g % 2) as f32, cx + 2.0, 24.0, GOLD);
        cv.px(cx as i32, 21 + g % 2, GOLD);
    }
    // puzzle tablet on a pedestal
    cv.rect(
        27.0,
        22.0,
        37.0,
        33.0,
        &lit(29.0, 24.0, 12.0, VIOLET_RAMP),
        VOID,
    );
    cv.rect(29.0, 25.0, 35.0, 29.0, &s(DEEP), GOLD);
    cv.line(30.0, 27.0, 34.0, 27.0, GOLD);
    cv.line(32.0, 25.0, 32.0, 29.0, GOLD);
    floor(cv, 34.0, DEEP);
    glow(cv, 32.0, 27.0, 14.0, GOLD);
}

fn choir_lantern(cv: &mut Cv) {
    // beams fanning down from the lantern
    cv.poly(
        &[(26.0, 24.0), (38.0, 24.0), (58.0, 39.0), (6.0, 39.0)],
        &dth(GOLD, VIOLET, 5),
        NONE,
    );
    cv.vline(32, 0, 8, STEEL);
    // lantern
    cv.ell(
        32.0,
        17.0,
        6.0,
        8.0,
        &lit(29.0, 13.0, 11.0, GOLD_RAMP),
        VOID,
    );
    cv.hline(27, 37, 17, VIOLET);
    cv.vline(32, 10, 24, VIOLET);
    // choir figures in the glow
    person(cv, 14.0, 26.0, 13.0, VOID);
    person(cv, 26.0, 28.0, 11.0, VOID);
    person(cv, 40.0, 28.0, 11.0, VOID);
    person(cv, 52.0, 26.0, 13.0, VOID);
    floor(cv, 36.0, DEEP);
    glow(cv, 32.0, 17.0, 14.0, GOLD);
}

fn threadmarket_stall(cv: &mut Cv) {
    // striped awning
    for x in 2..62 {
        let c = if (x / 4) % 2 == 0 { MAGENTA } else { VIOLET };
        cv.vline(x, 5, 12, c);
    }
    cv.poly(
        &[(2.0, 12.0), (62.0, 12.0), (56.0, 16.0), (8.0, 16.0)],
        &s(VIOLET),
        VOID,
    );
    // hanging thread lines
    cv.line(10.0, 16.0, 10.0, 24.0, MAGENTA);
    cv.line(54.0, 16.0, 54.0, 24.0, MAGENTA);
    // vendor behind the counter
    robed(cv, 32.0, 14.0, 20.0, VOID);
    cv.rect(10.0, 26.0, 54.0, 31.0, &dth(VIOLET, DEEP, 8), VOID);
    // goods on the counter
    cv.ell(16.0, 24.0, 2.5, 2.0, &s(GOLD), VOID);
    cv.ell(22.0, 24.0, 2.0, 2.0, &s(CYAN), VOID);
    cv.rect(44.0, 21.0, 49.0, 26.0, &s(MAGENTA), VOID);
    floor(cv, 33.0, DEEP);
    post_lamp(cv, 4.0, 14.0, 39.0, GOLD);
    post_lamp(cv, 60.0, 14.0, 39.0, GOLD);
    glow(cv, 32.0, 20.0, 18.0, GOLD);
}

fn gilded_reliquary(cv: &mut Cv) {
    // radiating light
    cv.poly(
        &[(32.0, 10.0), (6.0, 2.0), (6.0, 14.0)],
        &dth(GOLD, VIOLET, 4),
        NONE,
    );
    cv.poly(
        &[(32.0, 10.0), (58.0, 2.0), (58.0, 14.0)],
        &dth(GOLD, VIOLET, 4),
        NONE,
    );
    // pedestal and reliquary box
    cv.rect(
        22.0,
        28.0,
        42.0,
        36.0,
        &lit(28.0, 30.0, 16.0, GOLD_RAMP),
        VOID,
    );
    cv.rect(
        18.0,
        16.0,
        46.0,
        28.0,
        &lit(26.0, 18.0, 22.0, GOLD_RAMP),
        VOID,
    );
    cv.ell(
        32.0,
        16.0,
        14.0,
        4.0,
        &lit(28.0, 13.0, 16.0, GOLD_RAMP),
        VOID,
    );
    // gems set into the lid
    cv.ell(24.0, 16.0, 1.5, 1.5, &s(CYAN), VOID);
    cv.ell(32.0, 16.0, 1.5, 1.5, &s(MAGENTA), VOID);
    cv.ell(40.0, 16.0, 1.5, 1.5, &s(CYAN), VOID);
    cv.hline(19, 45, 22, VOID);
    cv.vline(32, 17, 28, VOID);
    floor(cv, 36.0, DEEP);
    glow(cv, 32.0, 20.0, 24.0, GOLD);
}

fn sentinel_nave(cv: &mut Cv) {
    pillar(cv, 0.0, 4.0, 0.0, 39.0);
    pillar(cv, 60.0, 63.0, 0.0, 39.0);
    // armoured statue with glowing eyes
    cv.rect(
        26.0,
        6.0,
        38.0,
        36.0,
        &lit(29.0, 10.0, 22.0, STEEL_RAMP),
        VOID,
    );
    cv.ell(32.0, 6.0, 4.5, 4.5, &lit(30.0, 4.0, 9.0, STEEL_RAMP), VOID);
    cv.rect(
        20.0,
        14.0,
        26.0,
        24.0,
        &lit(24.0, 16.0, 10.0, STEEL_RAMP),
        VOID,
    );
    cv.rect(
        38.0,
        14.0,
        44.0,
        24.0,
        &lit(40.0, 16.0, 10.0, STEEL_RAMP),
        VOID,
    );
    // spear
    cv.line(46.0, 0.0, 46.0, 39.0, STEEL);
    cv.poly(&[(44.0, 0.0), (48.0, 0.0), (46.0, 5.0)], &s(BONE), NONE);
    cv.px(30, 6, RED);
    cv.px(34, 6, RED);
    cv.hline(26, 38, 30, VIOLET);
    floor(cv, 36.0, DEEP);
    glow(cv, 32.0, 6.0, 12.0, RED);
    glow(cv, 32.0, 22.0, 26.0, VIOLET);
}

fn cloak_chamber(cv: &mut Cv) {
    // a single shaft of light from above
    cv.poly(
        &[(28.0, 0.0), (36.0, 0.0), (42.0, 30.0), (22.0, 30.0)],
        &dth(BONE, DEEP, 4),
        NONE,
    );
    // pillar hiding most of the figure
    pillar(cv, 4.0, 14.0, 6.0, 39.0);
    // cloaked figure, mostly in shadow, with cyan eyes
    cv.poly(
        &[(26.0, 14.0), (40.0, 14.0), (44.0, 38.0), (22.0, 38.0)],
        &s(VOID),
        NONE,
    );
    cv.ell(33.0, 11.0, 3.0, 3.5, &s(VOID), NONE);
    cv.px(31, 11, CYAN);
    cv.px(35, 11, CYAN);
    // long shadow on the floor
    cv.poly(
        &[(20.0, 38.0), (30.0, 36.0), (46.0, 36.0), (42.0, 39.0)],
        &s(VOID),
        NONE,
    );
    floor(cv, 35.0, DEEP);
    glow(cv, 33.0, 11.0, 7.0, CYAN);
}

// ---------------------------------------------------------------------------------------------
// Sector 5 — The Heartwell (magenta / black, organic machine)
// ---------------------------------------------------------------------------------------------

fn tap_vein(cv: &mut Cv) {
    // veins spreading across the wall
    cv.seg(0.0, 8.0, 18.0, 16.0, 0.8, &s(MAGENTA), NONE);
    cv.seg(18.0, 16.0, 30.0, 10.0, 0.6, &s(MAGENTA), NONE);
    cv.seg(18.0, 16.0, 24.0, 30.0, 0.7, &s(MAGENTA), NONE);
    cv.seg(24.0, 30.0, 40.0, 38.0, 0.5, &s(MAGENTA), NONE);
    cv.seg(60.0, 4.0, 52.0, 14.0, 0.8, &s(MAGENTA), NONE);
    // the tap pipe driven into the wall
    cv.rect(27.0, 0.0, 37.0, 12.0, &dth(STEEL, SHADE, 8), VOID);
    cv.rect(24.0, 12.0, 40.0, 17.0, &s(SHADE), VOID);
    // scorch marks
    cv.ell(46.0, 26.0, 8.0, 5.0, &s(VOID), NONE);
    cv.ell(47.0, 24.0, 3.0, 2.0, &s(RED), NONE);
    speck(cv, 30, 16, 56, 34, RED, 10, 121);
    speck(cv, 30, 16, 56, 34, MAGENTA, 6, 122);
    glow(cv, 32.0, 16.0, 12.0, MAGENTA);
    floor(cv, 36.0, DEEP);
}

fn mirror_pool(cv: &mut Cv) {
    // the figure above the pool, mirrored onto its surface
    person(cv, 32.0, 1.0, 15.0, VOID);
    cv.px(31, 3, MAGENTA);
    cv.px(33, 3, MAGENTA);
    // pool surface and its rim
    cv.ell(32.0, 26.0, 28.0, 7.0, &dth(BONE, DEEP, 4), VOID);
    reflect(cv, 19, 16);
    ring(cv, 32.0, 26.0, 28.0, 7.0, 0.18, MAGENTA);
    glow(cv, 32.0, 26.0, 26.0, MAGENTA);
}

fn static_confessional(cv: &mut Cv) {
    // booth
    cv.rect(16.0, 8.0, 48.0, 38.0, &dth(STEEL, SHADE, 8), VOID);
    // grille with holes
    for y in (14..30).step_by(3) {
        cv.hline(20, 26, y, VOID);
    }
    // a screen full of static
    cv.rect(30.0, 12.0, 40.0, 20.0, &s(VOID), VOID);
    for y in 13..20 {
        for x in 31..40 {
            let v = hash2(x, y, 131) % 4;
            cv.px(x, y, [BONE, STEEL, VOID, CYAN][v as usize]);
        }
    }
    // kneeling penitent at left
    person(cv, 8.0, 24.0, 14.0, VOID);
    cv.px(13, 13, MAGENTA);
    glow(cv, 35.0, 16.0, 13.0, CYAN);
    floor(cv, 36.0, DEEP);
}

fn hushborn_choir(cv: &mut Cv) {
    // five hooded hushborn singing in a row, with notes rising
    for i in 0..5 {
        let x = 7.0 + i as f32 * 13.0;
        let h = 22.0 - (i % 2) as f32 * 3.0;
        robed(cv, x, 39.0 - h, h, VOID);
        cv.px(x as i32, (39.0 - h + 2.0) as i32, MAGENTA);
        cv.px(x as i32 + 1, (39.0 - h + 2.0) as i32, MAGENTA);
        cv.px(x as i32 + 4 - (i % 3), 4 + i % 3, MAGENTA);
        cv.px(x as i32 + 2, 1 + (i * 3) % 5, CYAN);
    }
    speck(cv, 0, 0, 63, 39, MAGENTA, 3, 141);
    floor(cv, 36.0, DEEP);
    glow(cv, 32.0, 20.0, 30.0, MAGENTA);
}

fn marrow_engine(cv: &mut Cv) {
    // gear with bone teeth around a magenta core
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        cv.ell(
            21.0 + 13.0 * a.cos(),
            17.0 + 13.0 * a.sin(),
            2.0,
            2.0,
            &s(BONE),
            VOID,
        );
    }
    cv.ell(21.0, 17.0, 11.0, 11.0, &dth(BONE, SHADE, 8), VOID);
    cv.ell(21.0, 17.0, 4.0, 4.0, &s(MAGENTA), VOID);
    // piston column and housing
    pipe_v(cv, 42.0, 2.0, 24.0, 2.0);
    cv.rect(38.0, 22.0, 46.0, 30.0, &dth(STEEL, SHADE, 8), VOID);
    // three slot windows showing pips
    for (i, &x) in [38.0f32, 46.0, 54.0].iter().enumerate() {
        cv.rect(x - 1.0, 28.0, x + 5.0, 35.0, &s(VOID), VOID);
        cv.rect(x, 30.0, x + 4.0, 33.0, &s(BONE), NONE);
        cv.px(x as i32 + 2, 31, [MAGENTA, RED, GOLD][i]);
    }
    cv.line(4.0, 34.0, 36.0, 34.0, STEEL);
    glow(cv, 21.0, 17.0, 15.0, MAGENTA);
    floor(cv, 37.0, DEEP);
}

fn severed_chapel(cv: &mut Cv) {
    // a broken arch: a ring with its upper-left quarter missing, plus legs
    cv.shape(
        &|x: f32, y: f32| {
            let dx = x - 34.0;
            if y <= 14.0 {
                let d = dx.hypot(y - 14.0);
                let missing = x < 30.0 && y < 12.0;
                (13.0..=16.0).contains(&d) && !missing
            } else {
                y <= 30.0 && dx.abs() >= 13.0 && dx.abs() <= 16.0
            }
        },
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    // altar with a severed hand as relic
    cv.rect(
        24.0,
        28.0,
        44.0,
        33.0,
        &lit(30.0, 29.0, 14.0, STEEL_RAMP),
        VOID,
    );
    cv.ell(34.0, 26.0, 3.0, 1.8, &s(FLESH_RAMP[1]), VOID);
    // cut cables dripping from above
    cv.line(10.0, 0.0, 12.0, 12.0, MAGENTA);
    cv.line(18.0, 0.0, 16.0, 18.0, MAGENTA);
    cv.line(54.0, 0.0, 56.0, 9.0, MAGENTA);
    cv.px(12, 13, MAGENTA);
    cv.px(16, 19, MAGENTA);
    // kneeling worshipper
    person(cv, 46.0, 22.0, 15.0, VOID);
    floor(cv, 35.0, DEEP);
    glow(cv, 34.0, 14.0, 18.0, MAGENTA);
}

fn implant_forge(cv: &mut Cv) {
    // forge glow at left
    cv.ell(14.0, 32.0, 9.0, 7.0, &dth(RED, MAGENTA, 8), VOID);
    // anvil
    cv.poly(
        &[
            (30.0, 30.0),
            (46.0, 30.0),
            (44.0, 34.0),
            (50.0, 36.0),
            (26.0, 36.0),
            (32.0, 34.0),
        ],
        &dth(STEEL, SHADE, 8),
        VOID,
    );
    // implant lying on the anvil, cyan
    cv.rect(34.0, 26.0, 42.0, 29.0, &s(CYAN), VOID);
    cv.line(42.0, 27.0, 48.0, 24.0, CYAN);
    // hanging implants on a rack
    cv.hline(48, 62, 6, STEEL);
    for &x in &[50.0f32, 56.0, 61.0] {
        cv.vline(x as i32, 6, 12, STEEL);
        cv.rect(x - 1.5, 12.0, x + 1.5, 16.0, &s(MAGENTA), VOID);
    }
    // tongs
    cv.line(20.0, 26.0, 24.0, 16.0, STEEL);
    cv.line(22.0, 26.0, 26.0, 16.0, STEEL);
    speck(cv, 22, 4, 44, 26, MAGENTA, 8, 151);
    speck(cv, 22, 4, 44, 26, AMBER, 4, 152);
    glow(cv, 14.0, 30.0, 15.0, MAGENTA);
    floor(cv, 37.0, DEEP);
}

fn pale_ledger(cv: &mut Cv) {
    // vault frame
    cv.rect(3.0, 3.0, 60.0, 37.0, &s(SHADE), VOID);
    cv.rect(6.0, 6.0, 57.0, 34.0, &dth(VOID, SHADE, 6), NONE);
    // ledger stacks in gold and bone
    for i in 0..4 {
        let x = 8.0 + i as f32 * 5.0;
        let h = 9.0 + (i % 2) as f32 * 4.0;
        cv.rect(
            x,
            34.0 - h,
            x + 4.0,
            34.0,
            &s(if i % 2 == 0 { GOLD } else { BONE }),
            VOID,
        );
        cv.hline(x as i32, x as i32 + 4, (34.0 - h / 2.0) as i32, SHADE);
    }
    // pale clerk at the desk
    cv.rect(33.0, 27.0, 52.0, 30.0, &s(STEEL), VOID);
    person(cv, 40.0, 13.0, 14.0, BONE);
    cv.line(36.0, 24.0, 44.0, 26.0, VOID);
    // chains from the ceiling to the desk
    cv.line(30.0, 0.0, 30.0, 25.0, STEEL);
    cv.line(54.0, 0.0, 54.0, 25.0, STEEL);
    speck(cv, 4, 32, 60, 37, GOLD, 8, 161);
    glow(cv, 44.0, 16.0, 22.0, GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forty_distinct_opaque_scenes() {
        let all: Vec<Bitmap> = (0..40u8).map(site).collect();
        for (i, b) in all.iter().enumerate() {
            assert_eq!((b.w, b.h), (64, 40), "site {i} size");
            assert!(
                b.px.iter().all(|&p| p != 0),
                "site {i} has transparent pixels"
            );
        }
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j], "sites {i} and {j} are identical");
            }
        }
    }
}

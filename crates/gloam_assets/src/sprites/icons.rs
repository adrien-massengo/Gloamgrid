//! 16x16 icons for items, statuses, abilities and UI markers. Original procedural pixel art:
//! light from the top-left, void (4) outlines on main silhouettes, one neon accent per icon.
//! Unknown names give a small violet diamond.
use super::canvas::{
    ACID_RAMP, CYAN_RAMP, Cv, FLESH_RAMP, GOLD_RAMP, MAGENTA_RAMP, PALE, RUST_RAMP, STEEL_RAMP,
    VIOLET_RAMP, hash2, lit, s,
};
use crate::Bitmap;
use crate::pal::*;
use std::f32::consts::{PI, TAU};

const O: u8 = VOID;
const N: u8 = super::canvas::NONE;

/// 16x16 UI icon by name (items, statuses, abilities); unknown names give a small diamond.
pub fn icon(name: &str) -> Bitmap {
    match name {
        "sword" => sword(),
        "pistol" => pistol(),
        "rifle" => rifle(),
        "armor" => armor(),
        "chip" => chip(),
        "stim" => stim(),
        "implant" => implant(),
        "shield_cell" => shield_cell(),
        "chit" => chit(),
        "override_key" => override_key(),
        "bypass_rig" => bypass_rig(),
        "drone" => drone(),
        "lens" => lens(),
        "gauntlets" => gauntlets(),
        "soles" => soles(),
        "focus_tab" => focus_tab(),
        "patch" => patch(),
        "coil" => coil(),
        "cloak" => cloak(),
        "codex" => codex(),
        "brick" => brick(),
        "salvage" => salvage(),
        "breach" => breach(),
        "luck" => luck(),
        "hp" => hp(),
        "scrip" => scrip(),
        "brn" => brn(),
        "ref" => runner(),
        "foc" => eye(),
        "grt" => shield_heart(),
        "contaminated" => contaminated(),
        "overclocked" => overclocked(),
        "static" => static_noise(),
        "leech" => leech(),
        "ringing" => ringing(),
        "jammed" => jammed(),
        "toxin" => toxin(),
        "glitched" => glitched(),
        "entangled" => entangled(),
        "stunned" => stunned(),
        "surge" => surge(),
        "primed" => primed(),
        "site" => site(),
        "contact" => contact(),
        "chest" => chest(),
        "bag" => bag(),
        "boss" => boss(),
        "monster" => monster(),
        "arrow" => arrow(),
        "skull" => skull(),
        "st_poison" => st_poison(),
        "st_bleed" => st_bleed(),
        "st_burn" => st_burn(),
        "st_stun" => st_stun(),
        "st_shield" => st_shield(),
        "st_jam" => st_jam(),
        _ => diamond(),
    }
}

/// Heart silhouette: two lobes centred at (cx +- k, cy) and a point at (cx, cy + 2.3k).
fn heart(cx: f32, cy: f32, k: f32) -> impl Fn(f32, f32) -> bool + Copy {
    move |x, y| {
        let lobe =
            (x - (cx - k)).hypot(y - cy) <= k * 0.9 || (x - (cx + k)).hypot(y - cy) <= k * 0.9;
        let apex = cy + k * 2.3;
        let tri = y >= cy && y <= apex && (x - cx).abs() <= k * 1.9 * (apex - y) / (k * 2.3);
        lobe || tri
    }
}

/// 1px arc between angles a0..a1 (radians, 0 = pointing right, y down).
fn arc(cv: &mut Cv, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, c: u8) {
    let n = ((a1 - a0).abs() * r * 3.0).ceil() as i32;
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        cv.px(
            (cx + r * a.cos()).round() as i32,
            (cy + r * a.sin()).round() as i32,
            c,
        );
    }
}

fn sword() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.seg(3.5, 8.5, 7.0, 12.0, 0.7, &s(GOLD), N);
    cv.seg(5.5, 10.5, 2.5, 13.5, 0.9, &s(RUST), N);
    cv.ell(1.5, 14.0, 1.2, 1.2, &s(GOLD), N);
    cv.seg(13.0, 2.0, 5.0, 10.0, 1.1, &lit(10.0, 3.0, 9.0, PALE), O);
    cv.done()
}

fn pistol() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[(4.0, 6.0), (10.0, 6.0), (9.0, 13.0), (5.0, 13.0)],
        &s(SHADE),
        O,
    );
    cv.rect(2.0, 3.0, 14.0, 5.0, &lit(4.0, 2.0, 12.0, STEEL_RAMP), O);
    cv.px(14, 2, CYAN);
    cv.px(5, 7, STEEL);
    cv.done()
}

fn rifle() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[(0.0, 5.0), (4.0, 5.0), (4.0, 10.0), (1.0, 10.0)],
        &lit(2.0, 6.0, 6.0, RUST_RAMP),
        O,
    );
    cv.rect(11.0, 6.0, 15.0, 7.0, &lit(11.0, 5.0, 8.0, STEEL_RAMP), O);
    cv.rect(4.0, 5.0, 11.0, 8.0, &lit(4.0, 4.0, 10.0, STEEL_RAMP), O);
    cv.rect(6.0, 2.0, 9.0, 3.0, &s(CYAN), N);
    cv.px(7, 4, STEEL);
    cv.px(8, 4, STEEL);
    cv.poly(
        &[(7.0, 9.0), (9.0, 9.0), (8.0, 12.0), (6.0, 12.0)],
        &s(SHADE),
        N,
    );
    cv.done()
}

fn armor() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (3.0, 2.0),
            (6.0, 1.0),
            (10.0, 1.0),
            (13.0, 2.0),
            (14.0, 6.0),
            (12.0, 14.0),
            (4.0, 14.0),
            (2.0, 6.0),
        ],
        &lit(4.0, 3.0, 11.0, STEEL_RAMP),
        O,
    );
    cv.hline(5, 10, 4, SHADE);
    cv.rect(7.0, 6.0, 8.0, 10.0, &s(CYAN), N);
    cv.done()
}

fn chip() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    for x in [5, 8, 10] {
        cv.px(x, 1, STEEL);
        cv.px(x, 2, STEEL);
        cv.px(x, 13, STEEL);
        cv.px(x, 14, STEEL);
    }
    for y in [5, 8, 10] {
        cv.px(1, y, STEEL);
        cv.px(2, y, STEEL);
        cv.px(13, y, STEEL);
        cv.px(14, y, STEEL);
    }
    cv.rect(3.0, 3.0, 12.0, 12.0, &lit(4.0, 4.0, 12.0, VIOLET_RAMP), O);
    cv.poly(
        &[(8.0, 5.5), (10.5, 8.0), (8.0, 10.5), (5.5, 8.0)],
        &s(CYAN),
        N,
    );
    cv.done()
}

fn stim() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(6.0, 0.0, 9.0, 2.0, &s(STEEL), O);
    cv.rect(4.0, 3.0, 11.0, 4.0, &lit(4.0, 3.0, 8.0, STEEL_RAMP), O);
    cv.rect(5.0, 5.0, 10.0, 12.0, &s(SHADE), O);
    cv.rect(6.0, 7.0, 9.0, 11.0, &s(ACID), N);
    cv.px(6, 7, BONE);
    cv.vline(8, 13, 15, BONE);
    cv.done()
}

fn implant() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 6.5, 6.5, &lit(5.0, 5.0, 9.0, STEEL_RAMP), O);
    cv.ell(8.0, 8.0, 3.5, 3.5, &s(VOID), N);
    cv.ell(8.0, 8.0, 2.0, 2.0, &s(CYAN), N);
    cv.px(8, 2, BONE);
    cv.px(2, 8, BONE);
    cv.px(14, 8, BONE);
    cv.px(8, 14, BONE);
    cv.done()
}

fn shield_cell() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(6.0, 0.0, 9.0, 2.0, &s(STEEL), O);
    cv.rect(3.0, 3.0, 12.0, 14.0, &lit(4.0, 4.0, 10.0, STEEL_RAMP), O);
    cv.rect(5.0, 5.0, 10.0, 12.0, &lit(6.0, 6.0, 7.0, CYAN_RAMP), N);
    cv.px(6, 6, BONE);
    cv.px(6, 7, BONE);
    cv.done()
}

fn chit() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(1.0, 3.0, 14.0, 12.0, &lit(3.0, 3.0, 14.0, [13, 13, 5]), O);
    cv.hline(2, 13, 6, MAGENTA);
    cv.rect(3.0, 8.0, 6.0, 10.0, &s(GOLD), N);
    cv.hline(8, 12, 9, BONE);
    cv.hline(8, 11, 11, BONE);
    cv.done()
}

fn override_key() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(4.5, 8.0, 3.5, 3.5, &lit(3.0, 5.0, 7.0, MAGENTA_RAMP), O);
    cv.ell(4.5, 8.0, 1.3, 1.3, &s(VOID), N);
    cv.rect(7.0, 7.0, 14.0, 8.0, &s(MAGENTA), N);
    cv.rect(11.0, 9.0, 12.0, 11.0, &s(MAGENTA), N);
    cv.rect(14.0, 9.0, 14.0, 10.0, &s(MAGENTA), N);
    cv.done()
}

fn bypass_rig() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(3.0, 2.0, 4.0, 5.0, &s(STEEL), N);
    cv.rect(11.0, 2.0, 12.0, 5.0, &s(STEEL), N);
    cv.rect(1.0, 6.0, 14.0, 11.0, &lit(3.0, 5.0, 14.0, STEEL_RAMP), O);
    cv.rect(3.0, 8.0, 4.0, 9.0, &s(ACID), N);
    cv.rect(7.0, 8.0, 8.0, 9.0, &s(AMBER), N);
    cv.rect(11.0, 8.0, 12.0, 9.0, &s(RED), N);
    cv.done()
}

fn drone() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    for (x, y) in [(2.5f32, 4.0f32), (13.5, 4.0), (2.5, 12.0), (13.5, 12.0)] {
        cv.seg(8.0, 8.0, x, y, 0.6, &s(SHADE), N);
        cv.ell(x, y, 2.4, 0.9, &s(BONE), N);
    }
    cv.ell(8.0, 8.0, 3.0, 2.5, &lit(6.0, 6.0, 5.0, STEEL_RAMP), O);
    cv.hline(7, 9, 8, CYAN);
    cv.done()
}

fn lens() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 7.0, 7.0, &lit(5.0, 5.0, 10.0, STEEL_RAMP), O);
    cv.ell(8.0, 8.0, 5.0, 5.0, &s(DEEP), N);
    cv.ell(8.0, 8.0, 2.8, 2.8, &s(CYAN), N);
    cv.px(6, 5, BONE);
    cv.px(5, 6, BONE);
    cv.done()
}

fn gauntlets() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(3.5, 7.0, 1.8, 2.6, &lit(3.0, 5.0, 5.0, STEEL_RAMP), O);
    cv.ell(8.0, 6.0, 4.5, 4.5, &lit(5.0, 3.0, 8.0, STEEL_RAMP), O);
    cv.hline(6, 11, 7, SHADE);
    cv.rect(4.0, 10.0, 12.0, 14.0, &lit(4.0, 10.0, 10.0, RUST_RAMP), O);
    cv.done()
}

fn soles() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (4.0, 1.0),
            (9.0, 1.0),
            (9.0, 8.0),
            (14.0, 9.0),
            (14.0, 12.0),
            (4.0, 12.0),
        ],
        &lit(5.0, 3.0, 8.0, RUST_RAMP),
        O,
    );
    cv.rect(3.0, 13.0, 14.0, 14.0, &s(ACID), O);
    cv.hline(5, 8, 4, BONE);
    cv.px(6, 6, BONE);
    cv.done()
}

fn focus_tab() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(1.0, 1.0, 7.0, 4.0, &lit(2.0, 2.0, 6.0, VIOLET_RAMP), O);
    cv.rect(1.0, 4.0, 14.0, 14.0, &lit(4.0, 4.0, 12.0, STEEL_RAMP), O);
    cv.hline(3, 12, 7, CYAN);
    cv.hline(3, 9, 10, CYAN);
    cv.hline(3, 11, 12, STEEL);
    cv.done()
}

fn patch() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(2.0, 4.0, 13.0, 11.0, &lit(3.0, 4.0, 11.0, PALE), O);
    cv.rect(7.0, 5.0, 8.0, 10.0, &s(MAGENTA), N);
    cv.rect(5.0, 7.0, 10.0, 8.0, &s(MAGENTA), N);
    cv.done()
}

fn coil() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let f = s(ACID);
    cv.seg(3.0, 3.0, 12.0, 4.0, 0.9, &f, N);
    cv.seg(12.0, 4.0, 4.0, 7.0, 0.9, &f, N);
    cv.seg(4.0, 7.0, 12.0, 9.0, 0.9, &f, N);
    cv.seg(12.0, 9.0, 4.0, 12.0, 0.9, &f, N);
    cv.seg(4.0, 12.0, 12.0, 13.0, 0.9, &f, N);
    cv.done()
}

fn cloak() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (8.0, 1.0),
            (13.0, 3.0),
            (14.0, 13.0),
            (11.0, 11.0),
            (8.0, 14.0),
            (5.0, 11.0),
            (2.0, 13.0),
            (3.0, 3.0),
        ],
        &lit(5.0, 4.0, 10.0, VIOLET_RAMP),
        O,
    );
    cv.ell(8.0, 5.0, 2.0, 2.2, &s(VOID), N);
    cv.px(7, 5, CYAN);
    cv.px(9, 5, CYAN);
    cv.done()
}

fn codex() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(3.0, 1.0, 12.0, 14.0, &lit(4.0, 2.0, 12.0, VIOLET_RAMP), O);
    cv.rect(13.0, 2.0, 14.0, 13.0, &s(BONE), N);
    cv.hline(6, 9, 7, GOLD);
    cv.vline(7, 5, 10, GOLD);
    cv.done()
}

fn brick() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(2.0, 5.0, 13.0, 11.0, &lit(3.0, 5.0, 12.0, RUST_RAMP), O);
    cv.rect(4.0, 7.0, 11.0, 9.0, &s(ACID), N);
    cv.done()
}

fn salvage() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    for (x0, y0, x1, y1) in [
        (7.0f32, 1.0f32, 9.0f32, 3.0f32),
        (7.0, 13.0, 9.0, 15.0),
        (1.0, 7.0, 3.0, 9.0),
        (13.0, 7.0, 15.0, 9.0),
    ] {
        cv.rect(x0, y0, x1, y1, &s(RUST), N);
    }
    cv.ell(8.0, 8.0, 5.0, 5.0, &lit(5.0, 5.0, 9.0, RUST_RAMP), O);
    cv.ell(8.0, 8.0, 2.0, 2.0, &s(VOID), N);
    cv.done()
}

fn breach() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(7.0, 9.0, 5.0, 5.0, &lit(5.0, 6.0, 9.0, STEEL_RAMP), O);
    cv.rect(3.0, 8.0, 11.0, 9.0, &s(RED), N);
    cv.seg(10.0, 5.0, 12.0, 2.0, 0.5, &s(AMBER), N);
    cv.ell(13.0, 1.0, 1.4, 1.4, &s(GOLD), N);
    cv.done()
}

fn luck() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.seg(8.0, 9.0, 8.0, 15.0, 0.6, &s(ACID), N);
    for (x, y) in [(5.0f32, 5.0f32), (11.0, 5.0), (5.0, 11.0), (11.0, 11.0)] {
        cv.ell(x, y, 2.7, 2.7, &lit(x - 1.0, y - 1.0, 6.0, ACID_RAMP), N);
    }
    cv.done()
}

fn hp() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.shape(&heart(8.0, 5.5, 3.5), &lit(4.0, 4.0, 9.0, [9, 9, 1]), O);
    cv.done()
}

fn scrip() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 6.5, 6.5, &lit(5.0, 5.0, 11.0, GOLD_RAMP), O);
    cv.ell(8.0, 8.0, 4.6, 4.6, &s(AMBER), N);
    cv.vline(8, 5, 11, VOID);
    cv.done()
}

fn brn() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(2.5, 9.0, 1.7, 2.4, &lit(2.0, 7.0, 4.0, FLESH_RAMP), O);
    for (x, y) in [(5.0f32, 4.5f32), (7.8, 3.8), (10.5, 4.5)] {
        cv.ell(x, y, 1.6, 1.6, &lit(x - 1.0, y - 1.0, 4.0, FLESH_RAMP), O);
    }
    cv.rect(3.0, 5.0, 12.0, 13.0, &lit(4.0, 6.0, 10.0, FLESH_RAMP), O);
    cv.hline(5, 10, 8, RUST);
    cv.hline(5, 10, 11, RUST);
    cv.line(13.0, 1.0, 15.0, 0.0, RED);
    cv.line(14.0, 4.0, 15.0, 4.0, RED);
    cv.line(13.0, 7.0, 15.0, 8.0, RED);
    cv.done()
}

fn runner() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let f = s(CYAN);
    cv.hline(1, 4, 7, MAGENTA);
    cv.ell(10.0, 3.0, 1.8, 1.8, &f, N);
    cv.seg(9.0, 6.0, 7.0, 10.0, 1.1, &f, N);
    cv.seg(9.0, 7.0, 5.0, 9.0, 0.8, &f, N);
    cv.seg(9.0, 7.0, 13.0, 8.0, 0.8, &f, N);
    cv.seg(7.0, 10.0, 4.0, 14.0, 0.9, &f, N);
    cv.seg(7.0, 10.0, 11.0, 13.5, 0.9, &f, N);
    cv.done()
}

fn eye() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 7.0, 4.5, &lit(6.0, 5.0, 9.0, PALE), O);
    cv.ell(8.0, 8.0, 3.2, 3.2, &lit(7.0, 6.0, 5.0, CYAN_RAMP), N);
    cv.ell(8.0, 8.0, 1.4, 1.4, &s(VOID), N);
    cv.px(7, 6, BONE);
    cv.done()
}

fn shield_heart() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (2.0, 2.0),
            (14.0, 2.0),
            (14.0, 8.0),
            (8.0, 15.0),
            (2.0, 8.0),
        ],
        &lit(4.0, 3.0, 12.0, STEEL_RAMP),
        O,
    );
    cv.shape(&heart(8.0, 6.0, 2.2), &s(RED), N);
    cv.done()
}

fn contaminated() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let drop = |x: f32, y: f32| {
        (x - 8.0).hypot(y - 10.0) <= 4.3
            || ((1.0..=10.0).contains(&y) && (x - 8.0).abs() <= (y - 1.0) * 0.5)
    };
    cv.shape(&drop, &lit(6.0, 8.0, 10.0, ACID_RAMP), O);
    cv.px(6, 9, BONE);
    cv.done()
}

fn overclocked() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 6.8, 6.8, &lit(5.0, 5.0, 10.0, STEEL_RAMP), O);
    cv.ell(8.0, 8.0, 5.2, 5.2, &s(VOID), N);
    cv.seg(8.0, 8.0, 12.0, 4.0, 0.5, &s(RED), N);
    cv.ell(8.0, 8.0, 1.0, 1.0, &s(RED), N);
    cv.px(3, 8, AMBER);
    cv.px(8, 3, AMBER);
    cv.done()
}

fn static_noise() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let noise = |x: i32, y: i32| -> u8 {
        match hash2(x, y, 101) % 4 {
            0 => BONE,
            1 => STEEL,
            2 => SHADE,
            _ => VOID,
        }
    };
    cv.rect(1.0, 1.0, 14.0, 14.0, &noise, O);
    cv.done()
}

fn leech() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.chain(
        &[
            (2.0, 12.0, 1.3),
            (4.5, 8.0, 1.5),
            (7.5, 11.0, 1.6),
            (10.5, 7.0, 1.5),
            (13.0, 4.0, 1.4),
        ],
        &lit(6.0, 4.0, 8.0, MAGENTA_RAMP),
        O,
    );
    cv.px(13, 3, BONE);
    cv.done()
}

fn ringing() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(3.5, 8.0, 1.8, 1.8, &s(CYAN), N);
    arc(&mut cv, 3.5, 8.0, 4.8, -0.9, 0.9, CYAN);
    arc(&mut cv, 3.5, 8.0, 8.2, -0.9, 0.9, CYAN);
    cv.done()
}

fn jammed() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(2.0, 2.0, 13.0, 13.0, &lit(3.0, 3.0, 12.0, STEEL_RAMP), O);
    cv.seg(4.0, 4.0, 11.0, 11.0, 0.5, &s(RED), N);
    cv.seg(11.0, 4.0, 4.0, 11.0, 0.5, &s(RED), N);
    cv.done()
}

fn toxin() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(6.0, 0.0, 9.0, 5.0, &s(STEEL), O);
    cv.ell(8.0, 10.5, 5.0, 4.5, &lit(5.0, 8.0, 7.0, MAGENTA_RAMP), O);
    cv.px(6, 9, BONE);
    cv.px(10, 12, BONE);
    cv.done()
}

fn glitched() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(2.0, 2.0, 12.0, 4.0, &s(MAGENTA), N);
    cv.rect(5.0, 6.0, 14.0, 8.0, &s(CYAN), N);
    cv.rect(1.0, 10.0, 9.0, 12.0, &s(ACID), N);
    cv.px(12, 11, BONE);
    cv.px(13, 11, BONE);
    cv.done()
}

fn entangled() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let pts: Vec<(f32, f32, f32)> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0 * TAU;
            (8.0 + 6.0 * t.sin(), 8.0 + 3.0 * (2.0 * t).sin(), 0.9)
        })
        .collect();
    cv.chain(&pts, &s(VIOLET), N);
    cv.done()
}

fn stunned() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 7.0 } else { 3.0 };
            let a = -PI / 2.0 + i as f32 * PI / 5.0;
            (8.0 + r * a.cos(), 8.0 + r * a.sin())
        })
        .collect();
    cv.poly(&pts, &lit(6.0, 5.0, 9.0, GOLD_RAMP), O);
    cv.done()
}

fn surge() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (9.0, 1.0),
            (3.0, 9.0),
            (7.0, 9.0),
            (5.0, 15.0),
            (13.0, 6.0),
            (9.0, 6.0),
            (11.0, 1.0),
        ],
        &lit(8.0, 4.0, 8.0, [8, 8, 15]),
        O,
    );
    cv.done()
}

fn primed() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.shape(
        &|x: f32, y: f32| (x - 8.0).hypot(y - 8.0) >= 4.5 && (x - 8.0).hypot(y - 8.0) <= 6.2,
        &s(ACID),
        N,
    );
    cv.vline(8, 0, 1, ACID);
    cv.vline(8, 14, 15, ACID);
    cv.hline(0, 1, 8, ACID);
    cv.hline(14, 15, 8, ACID);
    cv.ell(8.0, 8.0, 1.2, 1.2, &s(ACID), N);
    cv.done()
}

fn site() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[(8.0, 1.0), (15.0, 14.0), (1.0, 14.0)],
        &lit(5.0, 4.0, 10.0, [8, 8, 15]),
        O,
    );
    cv.rect(7.0, 5.0, 8.0, 10.0, &s(VOID), N);
    cv.rect(7.0, 12.0, 8.0, 13.0, &s(VOID), N);
    cv.done()
}

fn contact() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 7.0, 6.5, 5.0, &lit(5.0, 4.0, 8.0, CYAN_RAMP), O);
    cv.poly(&[(3.0, 10.0), (3.0, 14.0), (8.0, 11.0)], &s(CYAN), N);
    for x in [5, 8, 11] {
        cv.px(x, 7, VOID);
    }
    cv.done()
}

fn chest() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(2.0, 2.0, 13.0, 7.0, &lit(3.0, 4.0, 11.0, RUST_RAMP), O);
    cv.rect(2.0, 7.0, 13.0, 14.0, &lit(3.0, 6.0, 12.0, RUST_RAMP), O);
    cv.rect(7.0, 2.0, 8.0, 14.0, &s(GOLD), N);
    cv.rect(6.0, 6.0, 9.0, 9.0, &s(GOLD), O);
    cv.done()
}

fn bag() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.rect(6.0, 3.0, 9.0, 5.0, &s(RUST), O);
    cv.ell(8.0, 10.0, 5.5, 4.5, &lit(5.0, 7.0, 8.0, [13, 13, 5]), O);
    cv.hline(7, 8, 10, GOLD);
    cv.done()
}

fn boss() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 9.0, 5.5, 4.5, &lit(4.0, 6.0, 8.0, PALE), O);
    cv.ell(5.5, 8.0, 1.6, 1.8, &s(RED), N);
    cv.ell(10.5, 8.0, 1.6, 1.8, &s(RED), N);
    cv.hline(6, 10, 12, VOID);
    cv.poly(
        &[
            (2.0, 5.0),
            (2.0, 1.0),
            (5.0, 3.0),
            (8.0, 0.0),
            (11.0, 3.0),
            (14.0, 1.0),
            (14.0, 5.0),
        ],
        &lit(3.0, 2.0, 10.0, GOLD_RAMP),
        O,
    );
    cv.px(8, 3, MAGENTA);
    cv.done()
}

fn monster() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.chain(
        &[(4.0, 1.0, 1.6), (2.5, 8.0, 1.0), (1.0, 14.0, 0.3)],
        &lit(4.0, 4.0, 6.0, [9, 9, 1]),
        O,
    );
    cv.chain(
        &[(8.0, 0.0, 1.7), (8.0, 8.0, 1.1), (8.0, 15.0, 0.3)],
        &lit(7.0, 4.0, 6.0, [9, 9, 1]),
        O,
    );
    cv.chain(
        &[(12.0, 1.0, 1.6), (13.5, 8.0, 1.0), (15.0, 14.0, 0.3)],
        &lit(11.0, 4.0, 6.0, [9, 9, 1]),
        O,
    );
    cv.done()
}

fn arrow() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.seg(2.0, 8.0, 11.0, 8.0, 0.9, &s(CYAN), N);
    cv.poly(
        &[(9.0, 3.0), (15.0, 8.0), (9.0, 13.0)],
        &lit(10.0, 5.0, 8.0, CYAN_RAMP),
        O,
    );
    cv.done()
}

fn skull() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 7.0, 6.0, 5.5, &lit(5.0, 4.0, 8.0, PALE), O);
    cv.rect(4.0, 10.0, 12.0, 14.0, &lit(5.0, 11.0, 8.0, PALE), O);
    cv.ell(5.5, 7.5, 2.0, 2.0, &s(VOID), N);
    cv.ell(10.5, 7.5, 2.0, 2.0, &s(VOID), N);
    cv.vline(7, 11, 13, VOID);
    cv.vline(9, 11, 13, VOID);
    cv.done()
}

/// Poison: an acid droplet with a bright bubble highlight.
fn st_poison() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (8.0, 1.0),
            (13.0, 8.5),
            (11.0, 13.5),
            (8.0, 15.0),
            (5.0, 13.5),
            (3.0, 8.5),
        ],
        &lit(5.0, 6.0, 9.0, ACID_RAMP),
        O,
    );
    cv.line(5.0, 8.0, 5.0, 11.0, BONE);
    cv.px(6, 6, BONE);
    cv.done()
}

/// Bleed: a crimson drop over a small splash.
fn st_bleed() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (8.0, 1.0),
            (12.5, 8.0),
            (11.0, 12.5),
            (8.0, 14.0),
            (5.0, 12.5),
            (3.5, 8.0),
        ],
        &lit(5.0, 6.0, 9.0, [9, 9, 9]),
        O,
    );
    cv.line(5.0, 8.0, 5.0, 11.0, AMBER);
    cv.px(6, 6, AMBER);
    cv.ell(3.0, 14.5, 1.2, 1.0, &s(RED), N);
    cv.ell(13.0, 14.5, 1.2, 1.0, &s(RED), N);
    cv.done()
}

/// Burn: a flame with a hot core.
fn st_burn() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (8.0, 0.5),
            (12.5, 6.0),
            (13.5, 10.5),
            (11.0, 14.5),
            (8.0, 15.5),
            (4.5, 14.5),
            (2.5, 10.5),
            (4.0, 6.0),
            (6.5, 3.5),
        ],
        &lit(6.0, 8.0, 9.0, [9, 8, GOLD]),
        O,
    );
    cv.poly(
        &[
            (8.0, 7.0),
            (10.5, 10.5),
            (9.0, 13.5),
            (6.5, 13.5),
            (5.5, 10.5),
        ],
        &s(GOLD),
        N,
    );
    cv.px(8, 10, BONE);
    cv.done()
}

/// Stun: a gold lightning bolt, the sign of a jolt.
fn st_stun() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (10.0, 0.5),
            (3.0, 9.0),
            (7.0, 9.0),
            (5.5, 15.5),
            (13.0, 6.0),
            (9.0, 6.0),
            (12.5, 0.5),
        ],
        &lit(7.0, 4.0, 9.0, GOLD_RAMP),
        O,
    );
    cv.done()
}

/// Shield: a cyan kite shield with a bright chevron.
fn st_shield() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[
            (2.0, 2.0),
            (14.0, 2.0),
            (14.0, 8.0),
            (8.0, 15.0),
            (2.0, 8.0),
        ],
        &lit(4.0, 3.0, 12.0, CYAN_RAMP),
        O,
    );
    cv.line(4.0, 7.0, 8.0, 11.0, BONE);
    cv.line(12.0, 7.0, 8.0, 11.0, BONE);
    cv.done()
}

/// Jam: a steel cog stalled by a red slash.
fn st_jam() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.ell(8.0, 8.0, 5.5, 5.5, &lit(5.0, 5.0, 9.0, STEEL_RAMP), O);
    for (x, y) in [(8, 1), (8, 15), (1, 8), (15, 8)] {
        cv.px(x, y, STEEL);
    }
    cv.ell(8.0, 8.0, 2.0, 2.0, &s(VOID), N);
    cv.seg(2.0, 14.0, 14.0, 2.0, 0.9, &s(RED), N);
    cv.done()
}

fn diamond() -> Bitmap {
    let mut cv = Cv::new(16, 16);
    cv.poly(
        &[(8.0, 1.0), (15.0, 8.0), (8.0, 15.0), (1.0, 8.0)],
        &lit(6.0, 5.0, 8.0, VIOLET_RAMP),
        O,
    );
    cv.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: &[&str] = &[
        "sword",
        "pistol",
        "rifle",
        "armor",
        "chip",
        "stim",
        "implant",
        "shield_cell",
        "chit",
        "override_key",
        "bypass_rig",
        "drone",
        "lens",
        "gauntlets",
        "soles",
        "focus_tab",
        "patch",
        "coil",
        "cloak",
        "codex",
        "brick",
        "salvage",
        "breach",
        "luck",
        "hp",
        "scrip",
        "brn",
        "ref",
        "foc",
        "grt",
        "contaminated",
        "overclocked",
        "static",
        "leech",
        "ringing",
        "jammed",
        "toxin",
        "glitched",
        "entangled",
        "stunned",
        "surge",
        "primed",
        "site",
        "contact",
        "chest",
        "bag",
        "boss",
        "monster",
        "arrow",
        "skull",
    ];

    #[test]
    fn every_icon_is_sized_filled_and_distinct() {
        let icons: Vec<(&str, Bitmap)> = NAMES.iter().map(|n| (*n, icon(n))).collect();
        for (name, b) in &icons {
            assert_eq!((b.w, b.h), (16, 16), "{name} size");
            assert!(b.filled() >= 12, "{name} has only {} filled px", b.filled());
        }
        for i in 0..icons.len() {
            for j in i + 1..icons.len() {
                assert_ne!(
                    icons[i].1, icons[j].1,
                    "{} and {} are identical",
                    icons[i].0, icons[j].0
                );
            }
        }
    }
}

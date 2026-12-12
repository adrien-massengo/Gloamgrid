//! Renders contact sheets of the procedural art to PNG for visual inspection.
//!
//! `cargo run -p gloam_assets --example dump -- <category> [outdir]` where category is one of:
//! monsters bosses contacts heroes sites icons tiles world endings
//! Output: `<outdir>/<category>.png` (default `target/art`), upscaled with a dark checker.
use gloam_assets::{Bitmap, PALETTE, sprites};
use std::io::Write;

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for n in 0..256u32 {
        let mut c = n;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        table[n as usize] = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c = table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

fn adler(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for d in data {
        a = (a + *d as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend(data);
    out.extend(&body);
    out.extend(crc32(&body).to_be_bytes());
}

fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 4 + 1) as usize * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]);
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend(c);
    }
    z.extend(adler(&raw).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = vec![];
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// Lay bitmaps out in a grid, `scale`x upscaled, over a dark-checker background.
fn sheet(items: &[Bitmap], cols: usize, scale: u32) -> (u32, u32, Vec<u8>) {
    let cw = items.iter().map(|b| b.w).max().unwrap_or(1) * scale + 8;
    let ch = items.iter().map(|b| b.h).max().unwrap_or(1) * scale + 8;
    let rows = items.len().div_ceil(cols);
    let (w, h) = (cw * cols as u32, ch * rows as u32);
    let mut img = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let v = if ((x / 8) + (y / 8)) % 2 == 0 { 24 } else { 30 };
            let i = ((y * w + x) * 4) as usize;
            img[i..i + 4].copy_from_slice(&[v, v, v + 6, 255]);
        }
    }
    for (n, b) in items.iter().enumerate() {
        let (ox, oy) = ((n % cols) as u32 * cw + 4, (n / cols) as u32 * ch + 4);
        for y in 0..b.h * scale {
            for x in 0..b.w * scale {
                let p = b.px[((y / scale) * b.w + x / scale) as usize] as usize;
                if p != 0 {
                    let i = (((oy + y) * w + ox + x) * 4) as usize;
                    img[i..i + 4].copy_from_slice(&PALETTE[p.min(15)]);
                }
            }
        }
    }
    (w, h, img)
}

/// `appicon <res_dir>`: writes nearest-neighbour launcher icons into Android mipmap folders.
fn write_app_icons(res: &str) {
    let b = sprites::app_icon();
    for (dir, size) in [
        ("mdpi", 48u32),
        ("hdpi", 72),
        ("xhdpi", 96),
        ("xxhdpi", 144),
        ("xxxhdpi", 192),
    ] {
        let mut rgba = Vec::with_capacity((size * size * 4) as usize);
        for y in 0..size {
            for x in 0..size {
                let p = b.px[((y * b.h / size) * b.w + x * b.w / size) as usize] as usize;
                rgba.extend(if p == 0 {
                    [0, 0, 0, 0]
                } else {
                    PALETTE[p.min(15)]
                });
            }
        }
        let d = format!("{res}/mipmap-{dir}");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(format!("{d}/ic_launcher.png"), png(size, size, &rgba)).unwrap();
    }
    println!("wrote launcher icons to {res}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("appicon") {
        write_app_icons(
            args.get(2)
                .map(String::as_str)
                .unwrap_or("android/app/src/main/res"),
        );
        return;
    }
    let cat = args.get(1).map(String::as_str).unwrap_or("monsters");
    let out_dir = args.get(2).cloned().unwrap_or_else(|| "target/art".into());
    let (items, cols, scale): (Vec<Bitmap>, usize, u32) = match cat {
        "monsters" => ((0..36).map(sprites::monster_sprite).collect(), 9, 4),
        "bosses" => ((0..10).map(sprites::boss_sprite).collect(), 5, 3),
        "contacts" => ((0..36).map(sprites::contact_sprite).collect(), 9, 4),
        "heroes" => (
            (0..6)
                .flat_map(|a| (0..4).map(move |s| sprites::hero_sprite(s * 7919 + 13, a)))
                .collect(),
            8,
            4,
        ),
        "sites" => ((0..40).map(sprites::site_sprite).collect(), 5, 3),
        "icons" => (ICONS.iter().map(|n| sprites::icon(n)).collect(), 12, 6),
        "tiles" => (
            (0..5u8)
                .flat_map(|t| {
                    [
                        (1u8, [true, true, true, true]),
                        (1, [true, false, true, false]),
                        (2, [false, true, false, true]),
                        (0, [true, false, false, false]),
                    ]
                    .into_iter()
                    .map(move |(k, e)| sprites::tile_bitmap(t, k, e, 3))
                })
                .collect(),
            4,
            2,
        ),
        "world" => (
            [
                sprites::title_bitmap(),
                sprites::menu_art(),
                sprites::frame_bitmap(),
                sprites::door_bitmap(false),
                sprites::door_bitmap(true),
                sprites::app_icon(),
            ]
            .into_iter()
            .chain((0..5).map(sprites::backdrop))
            .collect(),
            2,
            2,
        ),
        "endings" => ((0..4).map(sprites::ending_art).collect(), 2, 3),
        other => panic!("unknown category {other}"),
    };
    let (w, h, img) = sheet(&items, cols, scale);
    std::fs::create_dir_all(&out_dir).unwrap();
    let path = format!("{out_dir}/{cat}.png");
    std::fs::File::create(&path)
        .unwrap()
        .write_all(&png(w, h, &img))
        .unwrap();
    println!("wrote {path} ({w}x{h}, {} sprites)", items.len());
}

/// Icon names the game requests (kept in sync with `gloam_game::gfx::item_icon` and status UI).
const ICONS: &[&str] = &[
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

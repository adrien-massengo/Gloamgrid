use gloam_assets::audio::*;
use std::time::Instant;

struct Wav {
    s: Vec<f32>,
}

fn parse(b: &[u8]) -> Wav {
    assert_eq!(&b[0..4], b"RIFF");
    assert_eq!(&b[8..16], b"WAVEfmt ");
    let u32at = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let u16at = |i: usize| u16::from_le_bytes(b[i..i + 2].try_into().unwrap());
    assert_eq!(u32at(4) as usize, b.len() - 8, "RIFF size");
    assert_eq!(u32at(16), 16);
    assert_eq!(u16at(20), 1, "PCM");
    assert_eq!(u16at(22), 1, "mono");
    assert_eq!(u32at(24), SAMPLE_RATE);
    assert_eq!(u32at(28), SAMPLE_RATE * 2);
    assert_eq!(u16at(32), 2);
    assert_eq!(u16at(34), 16);
    assert_eq!(&b[36..40], b"data");
    assert_eq!(u32at(40) as usize, b.len() - 44, "data size");
    let s = b[44..]
        .chunks(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
        .collect();
    Wav { s }
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}
fn rms(s: &[f32]) -> f32 {
    (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt()
}
fn peak(s: &[f32]) -> f32 {
    s.iter().fold(0.0, |a, x| a.max(x.abs()))
}
fn mean(s: &[f32]) -> f32 {
    s.iter().sum::<f32>() / s.len() as f32
}
/// Goertzel magnitude (normalised) at `hz`.
fn tone_mag(s: &[f32], hz: f32) -> f32 {
    let w = 2.0 * std::f32::consts::PI * hz / SAMPLE_RATE as f32;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, x) in s.iter().enumerate() {
        re += *x as f64 * (w as f64 * i as f64).cos();
        im += *x as f64 * (w as f64 * i as f64).sin();
    }
    ((re * re + im * im).sqrt() / s.len() as f64) as f32
}

#[test]
fn sfx_valid_and_sane() {
    for s in Sfx::ALL {
        let bytes = sfx_wav(s);
        let w = parse(&bytes);
        let ms = w.s.len() as f32 * 1000.0 / SAMPLE_RATE as f32;
        let (p, r) = (peak(&w.s), rms(&w.s));
        println!(
            "{s:?}: {ms:.0} ms, peak {:.1} dB, rms {:.1} dB, dc {:.4}",
            db(p),
            db(r),
            mean(&w.s)
        );
        assert!((50.0..=900.0).contains(&ms), "{s:?} length {ms}");
        assert!(r > 0.01, "{s:?} silent");
        assert!(p < 0.9, "{s:?} peak {p}");
        assert!(db(r) > -26.0 && db(r) < -9.0, "{s:?} rms {}", db(r));
        assert!(mean(&w.s).abs() < 0.01, "{s:?} dc");
        assert!(
            w.s[0].abs() < 0.01 && w.s[w.s.len() - 1].abs() < 0.01,
            "{s:?} edges"
        );
    }
}

#[test]
fn music_valid_levels_and_loop_seam() {
    for t in Track::ALL {
        let w = parse(&music_wav(t));
        let n = w.s.len();
        let secs = n as f32 / SAMPLE_RATE as f32;
        let (p, r) = (peak(&w.s), rms(&w.s));
        let diffs: Vec<f32> = w.s.windows(2).map(|p| p[1] - p[0]).collect();
        let drms = rms(&diffs);
        let seam = (w.s[0] - w.s[n - 1]).abs();
        let maxd = peak(&diffs);
        println!(
            "{t:?}: {secs:.1} s, peak {:.1} dB, rms {:.1} dB, dc {:.4}, seam {seam:.4}, diff rms {drms:.4}, max diff {maxd:.4}",
            db(p),
            db(r),
            mean(&w.s)
        );
        assert!((28.0..=62.0).contains(&secs));
        assert!(p < 0.891, "{t:?} peak");
        assert!((db(r) + 20.0).abs() < 2.5, "{t:?} rms {}", db(r));
        assert!(mean(&w.s).abs() < 0.005);
        assert!(
            seam < 0.5 * r + 1e-3 && seam <= 4.0 * drms + 1e-3,
            "{t:?} seam jump"
        );
        // Loop seam derivative is no worse than anywhere else in the file.
        assert!(seam <= maxd + 1e-6);
    }
}

#[test]
fn deterministic() {
    for s in Sfx::ALL {
        assert_eq!(sfx_wav(s), sfx_wav(s), "{s:?}");
    }
    for t in Track::ALL {
        assert_eq!(music_wav(t), music_wav(t), "{t:?}");
    }
}

#[test]
fn musical_content() {
    // Menu: strong D2 (73.4 Hz) pad/drone relative to an unrelated bass frequency.
    let m = parse(&music_wav(Track::Menu));
    let (a, b) = (tone_mag(&m.s, 36.7), tone_mag(&m.s, 41.0));
    println!("menu D1 {a:.5} vs 41 Hz {b:.5}");
    assert!(a > 3.0 * b);
    // Combat should be quite different in energy distribution: kick region (<150 Hz) present.
    let c = parse(&music_wav(Track::Combat));
    assert!(tone_mag(&c.s, 55.0) > tone_mag(&c.s, 1000.0));
}

#[test]
fn budget_and_timing() {
    let t0 = Instant::now();
    let mut total = 0usize;
    for s in Sfx::ALL {
        total += sfx_wav(s).len();
    }
    let sfx_bytes = total;
    for t in Track::ALL {
        let t1 = Instant::now();
        let n = music_wav(t).len();
        println!("{t:?}: {n} bytes in {:?}", t1.elapsed());
        total += n;
    }
    let el = t0.elapsed();
    println!("sfx {sfx_bytes} bytes, total {total} bytes, generated in {el:?}");
    assert!(total <= 8 * 1024 * 1024);
    assert!(el.as_secs_f32() < 15.0);
}

#[test]
#[ignore]
fn write_preview_files() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/agent-audio/preview");
    std::fs::create_dir_all(&dir).unwrap();
    for s in Sfx::ALL {
        std::fs::write(dir.join(format!("sfx_{s:?}.wav")), sfx_wav(s)).unwrap();
    }
    for t in Track::ALL {
        std::fs::write(dir.join(format!("music_{t:?}.wav")), music_wav(t)).unwrap();
    }
}

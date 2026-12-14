use gloam_assets::audio::*;
use std::collections::HashSet;
use std::time::Instant;

/// Level band for a music track: ambient/exploration themes sit near -20 dBFS RMS, combat-like
/// themes are slightly hotter (-19 dBFS).
fn music_band(t: Track) -> (f32, f32) {
    match t {
        Track::Combat | Track::Boss | Track::Foundry | Track::Heartwell => (-20.5, -17.5),
        _ => (-21.5, -18.5),
    }
}

struct Wav {
    /// Raw 16-bit samples.
    raw: Vec<i16>,
    /// Samples as f32 in [-1, 1).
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
    let raw: Vec<i16> = b[44..]
        .chunks(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();
    let s = raw.iter().map(|&x| x as f32 / 32768.0).collect();
    Wav { raw, s }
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
/// Seam jump (last to first sample) and the 99th-percentile sample-to-sample step of the loop.
fn seam_stats(s: &[f32]) -> (f32, f32) {
    let seam = (s[0] - s[s.len() - 1]).abs();
    let mut d: Vec<f32> = s.windows(2).map(|p| (p[1] - p[0]).abs()).collect();
    d.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (seam, d[d.len() * 99 / 100])
}

#[test]
fn sfx_valid_and_sane() {
    let mut seen = HashSet::new();
    for s in Sfx::ALL {
        assert!(seen.insert(s), "{s:?} listed twice in Sfx::ALL");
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
        assert!((30.0..=1200.0).contains(&ms), "{s:?} length {ms}");
        assert!(r > 0.01, "{s:?} silent");
        assert!(p <= 0.9, "{s:?} peak {p}");
        // Quiet-ish UI cues may sit lower; combat cues are capped by the peak limiter.
        assert!(db(r) > -26.0 && db(r) < -9.0, "{s:?} rms {}", db(r));
        assert!(mean(&w.s).abs() < 0.01, "{s:?} dc");
        assert!(
            w.s[0].abs() < 0.01 && w.s[w.s.len() - 1].abs() < 0.01,
            "{s:?} edges"
        );
    }
    assert_eq!(seen.len(), 26, "expected every Sfx variant in Sfx::ALL");
}

#[test]
fn sfx_no_clipping_and_level_categories() {
    let level = |s: Sfx| db(rms(&parse(&sfx_wav(s)).s));
    for s in Sfx::ALL {
        let w = parse(&sfx_wav(s));
        let max_i = w.raw.iter().map(|x| (*x as i32).abs()).max().unwrap();
        assert!(max_i <= 29_491, "{s:?} near full scale: {max_i}");
        assert!(!w.raw.iter().any(|&x| x == i16::MIN || x == i16::MAX));
    }
    // Gameplay cues cluster around -16 dBFS RMS (peak-limited transients may sit a little lower);
    // UI blips are deliberately quieter.
    for s in Sfx::ALL {
        let l = level(s);
        match s {
            Sfx::UiOpen | Sfx::UiBack => assert!((-23.0..=-19.0).contains(&l), "{s:?} {l:.1}"),
            _ => assert!((-20.0..=-15.5).contains(&l), "{s:?} {l:.1}"),
        }
    }
    // Victory and defeat cues sit at a similar level.
    assert!((level(Sfx::Victory) - level(Sfx::Defeat)).abs() < 1.0);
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
        let (seam, p99) = seam_stats(&w.s);
        let maxd = peak(&diffs);
        println!(
            "{t:?}: {secs:.1} s, peak {:.1} dB, rms {:.1} dB, dc {:.4}, seam {seam:.4}, p99 step {p99:.4}, diff rms {drms:.4}, max diff {maxd:.4}",
            db(p),
            db(r),
            mean(&w.s)
        );
        assert!((30.0..=70.0).contains(&secs), "{t:?} length {secs}");
        assert!(p <= 0.9, "{t:?} peak {p}");
        let (lo, hi) = music_band(t);
        assert!(
            db(r) >= lo && db(r) <= hi,
            "{t:?} rms {:.2} outside {lo}..{hi}",
            db(r)
        );
        assert!(mean(&w.s).abs() < 0.005, "{t:?} dc");
        assert!(
            w.raw.iter().all(|&x| (x as i32).abs() <= 29_491),
            "{t:?} near full scale"
        );
        // Seam: the wrap step stays within the normal range of steps inside the loop. Saw-based
        // pads have one phase boundary per cycle, so a seam can look like any other cycle edge
        // (Cathedral sits near 1.2x the 99th-percentile step); a click would be far larger.
        assert!(
            seam <= 4.0 * p99 + 1e-4,
            "{t:?} seam jump {seam} vs p99 {p99}"
        );
        assert!(seam <= maxd + 1e-6, "{t:?} seam above loop maximum step");
        assert!(drms > 0.0);
    }
}

#[test]
fn music_all_tracks_non_silent() {
    for t in Track::ALL {
        let w = parse(&music_wav(t));
        assert!(rms(&w.s) > 0.02, "{t:?} silent");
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
    // Menu: strong D1 drone relative to an unrelated bass frequency.
    let m = parse(&music_wav(Track::Menu));
    let (a, b) = (tone_mag(&m.s, 36.7), tone_mag(&m.s, 41.0));
    println!("menu D1 {a:.5} vs 41 Hz {b:.5}");
    assert!(a > 3.0 * b);
    // Combat keeps a kick region (<150 Hz) present.
    let c = parse(&music_wav(Track::Combat));
    assert!(tone_mag(&c.s, 55.0) > tone_mag(&c.s, 1000.0));
    // Sump: sub on Eb1 (38.9 Hz) dominates the highs.
    let sump = parse(&music_wav(Track::Sump));
    assert!(tone_mag(&sump.s, 38.9) > tone_mag(&sump.s, 3000.0));
    // Sectors differ in key: Foundry (F) and Heartwell (C tonic) have different bass centres.
    let fdy = parse(&music_wav(Track::Foundry));
    let hw = parse(&music_wav(Track::Heartwell));
    assert!(tone_mag(&fdy.s, 43.65) > tone_mag(&fdy.s, 55.0));
    assert!(tone_mag(&hw.s, 32.7) > tone_mag(&hw.s, 1000.0));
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
    assert!(total <= 24 * 1024 * 1024);
    assert!(el.as_secs_f32() < 30.0);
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

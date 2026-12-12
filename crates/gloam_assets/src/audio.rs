//! Synthesized audio: every sound effect and music loop is generated in code (pure Rust DSP,
//! deterministic, no external samples) and returned as a complete 16-bit mono PCM WAV file.
//!
//! Layout of this module:
//! * [`Rng`] - tiny seeded PRNG (xorshift64*).
//! * [`Wave`], [`Voice`], [`Noise`], [`Buf`] - oscillators, envelopes, filtered noise and the
//!   mixing buffer (which can wrap around so that music loops are seamless).
//! * [`Svf`], [`Space`] - state-variable filter, feedback-delay + comb/allpass "reverb".
//! * `sfx_*` / `track_*` - per-asset composition.
//! * [`master`] / [`wav_bytes`] - normalisation, limiting, bit-crush and WAV serialisation.

use std::f32::consts::{PI, TAU};

/// Sample rate of every generated file (lo-fi on purpose).
pub const SAMPLE_RATE: u32 = 22_050;
const SR: f32 = SAMPLE_RATE as f32;

/// One-shot sound effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Click,
    Step,
    DoorOpen,
    DoorLocked,
    Unlock,
    Hit,
    HeroHurt,
    Miss,
    EnemyDie,
    HeroDie,
    Coin,
    Loot,
    Spell,
    Drink,
    Trap,
    LevelUp,
    Victory,
    Defeat,
    BossReveal,
    Dice,
}

impl Sfx {
    pub const ALL: [Sfx; 20] = [
        Sfx::Click,
        Sfx::Step,
        Sfx::DoorOpen,
        Sfx::DoorLocked,
        Sfx::Unlock,
        Sfx::Hit,
        Sfx::HeroHurt,
        Sfx::Miss,
        Sfx::EnemyDie,
        Sfx::HeroDie,
        Sfx::Coin,
        Sfx::Loot,
        Sfx::Spell,
        Sfx::Drink,
        Sfx::Trap,
        Sfx::LevelUp,
        Sfx::Victory,
        Sfx::Defeat,
        Sfx::BossReveal,
        Sfx::Dice,
    ];
}

/// Looping music tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Track {
    Menu,
    Explore,
    Combat,
    Boss,
}

impl Track {
    pub const ALL: [Track; 4] = [Track::Menu, Track::Explore, Track::Combat, Track::Boss];
}

/// Complete RIFF/WAVE file (PCM, 16-bit, mono, 22050 Hz) for a sound effect.
pub fn sfx_wav(s: Sfx) -> Vec<u8> {
    let (data, m) = sfx_render(s);
    master(data, &m)
}

/// Complete WAV file for a music track; the audio loops seamlessly.
pub fn music_wav(t: Track) -> Vec<u8> {
    let (data, m) = match t {
        Track::Menu => track_menu(),
        Track::Explore => track_explore(),
        Track::Combat => track_combat(),
        Track::Boss => track_boss(),
    };
    master(data, &m)
}

// ---------------------------------------------------------------------------------------------
// Utilities
// ---------------------------------------------------------------------------------------------

/// xorshift64* PRNG, seeded per asset so output is deterministic.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniform in [0, 1).
    fn uniform(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u32 << 24) as f32
    }
    /// Uniform in [-1, 1).
    fn bipolar(&mut self) -> f32 {
        self.uniform() * 2.0 - 1.0
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.uniform()
    }
}

/// MIDI note number to Hz.
fn midi(n: i32) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

/// Seconds to sample count.
fn secs(t: f32) -> usize {
    (t * SR).round().max(0.0) as usize
}

// ---------------------------------------------------------------------------------------------
// Oscillators, voices, noise
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default)]
enum Wave {
    #[default]
    Sine,
    Tri,
    Saw,
    Square,
    /// 25% pulse (hollow, nasal).
    Pulse,
    /// Additive drawbar organ.
    Organ,
    /// 2-operator FM bell (modulator ratio 3.5, index decays with the envelope).
    Bell,
}

/// `p`, `p_mod` are phases in cycles (fractional parts); `env` is the amplitude envelope.
fn osc(w: Wave, p: f32, p_mod: f32, env: f32) -> f32 {
    match w {
        Wave::Sine => (p * TAU).sin(),
        Wave::Tri => 4.0 * (p - 0.5).abs() - 1.0,
        Wave::Saw => 2.0 * p - 1.0,
        Wave::Square => {
            if p < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Pulse => {
            if p < 0.25 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Organ => {
            // Drawbars 1, 2, 3 (+ a square-ish edge) built from one sine and cheap polynomials.
            let s1 = (p * TAU).sin();
            let s2 = 2.0 * s1 * (p * TAU).cos();
            let s3 = 3.0 * s1 - 4.0 * s1 * s1 * s1;
            (s1 + 0.7 * s2 + 0.5 * s3) * 0.45
        }
        Wave::Bell => (p * TAU + 2.2 * env * (p_mod * TAU).sin()).sin(),
    }
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    Lp,
    Bp,
    Hp,
}

/// Chamberlin state-variable filter (cutoff clamped to its stable range).
#[derive(Default)]
struct Svf {
    low: f32,
    band: f32,
    last_fc: f32,
    f: f32,
}

impl Svf {
    /// `d` is the damping (1/Q). Returns (low, band, high).
    fn run(&mut self, x: f32, fc: f32, d: f32) -> (f32, f32, f32) {
        if fc != self.last_fc {
            self.last_fc = fc;
            self.f = 2.0 * (PI * fc.clamp(20.0, 3500.0) / SR).sin();
        }
        let f = self.f;
        self.low += f * self.band;
        let high = x - self.low - d * self.band;
        self.band += f * high;
        (self.low, self.band, high)
    }
    fn pick(&mut self, x: f32, fc: f32, q: f32, mode: Mode) -> f32 {
        let d = 1.0 / q;
        let (l, b, h) = self.run(x, fc, d);
        match mode {
            Mode::Lp => l,
            Mode::Bp => b * d.sqrt(),
            Mode::Hp => h,
        }
    }
}

/// Attack / exponential decay / release envelope. `att == 0 && rel == 0 && tau == 0` is flat 1.
fn envelope(t: f32, dur: f32, att: f32, tau: f32, rel: f32) -> f32 {
    let a = if att > 0.0 { (t / att).min(1.0) } else { 1.0 };
    let body = if tau > 0.0 && t < tau * 12.0 {
        (-t / tau).exp()
    } else if tau > 0.0 {
        0.0
    } else {
        1.0
    };
    let r = if t > dur && rel > 0.0 {
        (1.0 - (t - dur) / rel).max(0.0)
    } else {
        1.0
    };
    a * body * r
}

/// A pitched voice: (optionally detuned/unison) oscillator -> optional lowpass -> envelope.
#[derive(Clone, Copy)]
struct Voice {
    wave: Wave,
    f0: f32,
    /// End frequency of an exponential glide over `dur` (0 = no glide).
    f1: f32,
    dur: f32,
    amp: f32,
    att: f32,
    /// Exponential decay time constant (0 = sustain).
    tau: f32,
    rel: f32,
    /// Lowpass cutoff (0 = none), swept exponentially to `cut1` (0 = no sweep) over `dur`.
    cut0: f32,
    cut1: f32,
    lfo_hz: f32,
    lfo_depth: f32,
    /// Unison detune offsets in cents.
    uni: &'static [f32],
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            wave: Wave::Sine,
            f0: 440.0,
            f1: 0.0,
            dur: 0.1,
            amp: 1.0,
            att: 0.003,
            tau: 0.0,
            rel: 0.01,
            cut0: 0.0,
            cut1: 0.0,
            lfo_hz: 0.0,
            lfo_depth: 0.0,
            uni: &[0.0],
        }
    }
}

fn tone(wave: Wave, f0: f32, dur: f32, amp: f32) -> Voice {
    Voice {
        wave,
        f0,
        dur,
        amp,
        ..Voice::default()
    }
}

/// A sustained loop-long drone: no envelope at all, so it wraps seamlessly.
fn drone(wave: Wave, f0: f32, len_s: f32, amp: f32) -> Voice {
    Voice {
        wave,
        f0,
        dur: len_s,
        amp,
        att: 0.0,
        rel: 0.0,
        ..Voice::default()
    }
}

/// Filtered white noise burst.
#[derive(Clone, Copy)]
struct Noise {
    mode: Mode,
    dur: f32,
    amp: f32,
    att: f32,
    tau: f32,
    rel: f32,
    c0: f32,
    c1: f32,
    q: f32,
}

fn noise(mode: Mode, dur: f32, amp: f32, c0: f32) -> Noise {
    Noise {
        mode,
        dur,
        amp,
        att: 0.002,
        tau: 0.0,
        rel: 0.01,
        c0,
        c1: 0.0,
        q: 1.0,
    }
}

/// Mixing buffer. When `wrap` is set, writes past the end wrap to the start (loop tails).
struct Buf {
    data: Vec<f32>,
    wrap: bool,
}

impl Buf {
    fn one_shot(secs_len: f32) -> Self {
        Buf {
            data: vec![0.0; secs(secs_len)],
            wrap: false,
        }
    }
    fn looped(secs_len: f32) -> Self {
        Buf {
            data: vec![0.0; secs(secs_len)],
            wrap: true,
        }
    }
    fn add(&mut self, idx: usize, v: f32) {
        let n = self.data.len();
        if self.wrap {
            self.data[idx % n] += v;
        } else if idx < n {
            self.data[idx] += v;
        }
    }
    /// Render a pitched voice starting `start` seconds in.
    fn voice(&mut self, start: f32, v: &Voice) {
        let s0 = secs(start);
        let n = secs(v.dur + v.rel).min(if v.tau > 0.0 {
            secs(v.tau * 10.0)
        } else {
            usize::MAX
        });
        let len = self.data.len();
        let static_pitch = v.f1 == 0.0 || v.f1 == v.f0;
        let ratios: Vec<f64> = v
            .uni
            .iter()
            .map(|c| 2f64.powf(*c as f64 / 1200.0))
            .collect();
        // On loops with a static pitch, quantise to a whole number of cycles per loop so that
        // oscillators are phase-continuous across the loop point.
        let freqs: Vec<f64> = ratios
            .iter()
            .map(|r| {
                let f = v.f0 as f64 * r;
                if self.wrap && static_pitch {
                    let cycles = (f * len as f64 / SR as f64).round().max(1.0);
                    cycles * SR as f64 / len as f64
                } else {
                    f
                }
            })
            .collect();
        let mut ph = vec![0.0f64; ratios.len()];
        let gain = v.amp / (ratios.len() as f32).sqrt();
        let mut svf = Svf::default();
        let mut fc = v.cut0;
        let lfo_hz = if self.wrap && v.lfo_hz > 0.0 {
            let cycles = (v.lfo_hz * len as f32 / SR).round().max(1.0);
            cycles * SR / len as f32
        } else {
            v.lfo_hz
        };
        // Envelope-less loop drones pre-roll the filter over the end of the loop so its state
        // at the seam matches (no start-up transient).
        let warm: i64 = if self.wrap && v.att == 0.0 && v.cut0 > 0.0 {
            8192
        } else {
            0
        };
        for k in -warm..n as i64 {
            let t = k as f32 / SR;
            let frac = if v.dur > 0.0 {
                (t / v.dur).min(1.0)
            } else {
                1.0
            };
            let env = envelope(t, v.dur, v.att, v.tau, v.rel);
            let glide = if static_pitch {
                1.0
            } else {
                (v.f1 / v.f0).powf(frac) as f64
            };
            let mut s = 0.0;
            for (j, p) in ph.iter_mut().enumerate() {
                if static_pitch && self.wrap {
                    *p = freqs[j] * (s0 as i64 + k) as f64 / SR as f64;
                } else {
                    *p += freqs[j] * glide / SR as f64;
                }
                let pf = (*p - p.floor()) as f32;
                let pm = (*p * 3.5 - (*p * 3.5).floor()) as f32;
                s += osc(v.wave, pf, pm, env);
            }
            if v.cut0 > 0.0 {
                // Control-rate cutoff: updated every 16 samples (cheap, inaudible).
                if k.rem_euclid(16) == 0 {
                    let end = if v.cut1 > 0.0 { v.cut1 } else { v.cut0 };
                    fc = if end == v.cut0 {
                        v.cut0
                    } else {
                        v.cut0 * (end / v.cut0).powf(frac)
                    };
                    if v.lfo_depth > 0.0 {
                        fc *=
                            1.0 + v.lfo_depth * (TAU * lfo_hz * (s0 as i64 + k) as f32 / SR).sin();
                    }
                }
                s = svf.pick(s, fc, 0.8, Mode::Lp);
            }
            if k >= 0 {
                self.add(s0 + k as usize, s * env * gain);
            }
        }
    }
    /// Render a filtered-noise burst starting `start` seconds in.
    fn noise(&mut self, rng: &mut Rng, start: f32, nz: &Noise) {
        let s0 = secs(start);
        let n = secs(nz.dur + nz.rel).min(if nz.tau > 0.0 {
            secs(nz.tau * 10.0)
        } else {
            usize::MAX
        });
        let mut svf = Svf::default();
        let warm: i64 = if self.wrap && nz.att == 0.0 { 8192 } else { 0 };
        for k in -warm..n as i64 {
            let t = k as f32 / SR;
            let frac = if nz.dur > 0.0 {
                (t / nz.dur).min(1.0)
            } else {
                1.0
            };
            let end = if nz.c1 > 0.0 { nz.c1 } else { nz.c0 };
            let fc = if end == nz.c0 {
                nz.c0
            } else {
                nz.c0 * (end / nz.c0).powf(frac)
            };
            let env = envelope(t, nz.dur, nz.att, nz.tau, nz.rel);
            let x = svf.pick(rng.bipolar(), fc, nz.q, nz.mode);
            if k >= 0 {
                self.add(s0 + k as usize, x * env * nz.amp);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Effects: feedback echo + comb/allpass reverb, computed circularly so tails wrap into the start
// ---------------------------------------------------------------------------------------------

struct Ring {
    buf: Vec<f32>,
    pos: usize,
}

impl Ring {
    fn new(n: usize) -> Self {
        Ring {
            buf: vec![0.0; n.max(1)],
            pos: 0,
        }
    }
    fn read(&self) -> f32 {
        self.buf[self.pos]
    }
    fn write(&mut self, v: f32) {
        self.buf[self.pos] = v;
        self.pos = (self.pos + 1) % self.buf.len();
    }
}

struct Space {
    echo_s: f32,
    echo_fb: f32,
    echo_mix: f32,
    rev_mix: f32,
    rev_fb: f32,
    damp: f32,
}

/// Apply echo + reverb. The signal is processed twice in a row (state carried over) and the
/// second pass is kept, so the tail of the end of the loop is already present at the start.
fn space(data: &mut [f32], p: &Space) {
    let dry = data.to_vec();
    let mut echo = Ring::new(secs(p.echo_s));
    let mut echo_lp = 0.0f32;
    let mut combs: Vec<(Ring, f32)> = [1687usize, 1931, 2239, 2503]
        .iter()
        .map(|&n| (Ring::new(n), 0.0))
        .collect();
    let mut allpass: Vec<Ring> = [225usize, 556].iter().map(|&n| Ring::new(n)).collect();
    for pass in 0..2 {
        for (i, &x) in dry.iter().enumerate() {
            let ed = echo.read();
            echo_lp += (ed - echo_lp) * 0.5;
            echo.write(x + echo_lp * p.echo_fb);
            let xe = x + ed * p.echo_mix;
            let mut wet = 0.0;
            for (c, lp) in combs.iter_mut() {
                let d = c.read();
                *lp += (d - *lp) * (1.0 - p.damp);
                c.write(xe * (1.0 - p.rev_fb) + *lp * p.rev_fb);
                wet += d;
            }
            wet *= 0.25;
            for a in allpass.iter_mut() {
                let d = a.read();
                let y = -0.5 * wet + d;
                a.write(wet + 0.5 * d);
                wet = y;
            }
            if pass == 1 {
                data[i] = xe + wet * p.rev_mix;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Mastering and WAV output
// ---------------------------------------------------------------------------------------------

struct Master {
    target_db: f32,
    bits: u32,
    hold: usize,
    fade_in: f32,
    fade_out: f32,
    /// SFX: cap the gain so peaks do not slam the limiter.
    sfx: bool,
}

const MUSIC_MASTER: Master = Master {
    target_db: -20.0,
    bits: 12,
    hold: 1,
    fade_in: 0.0,
    fade_out: 0.0,
    sfx: false,
};

fn sfx_master(bits: u32, hold: usize) -> Master {
    Master {
        target_db: -16.0,
        bits,
        hold,
        fade_in: 0.003,
        fade_out: 0.02,
        sfx: true,
    }
}

/// DC removal, sample-hold + bit-crush, RMS normalisation, soft limit (peak < -1.1 dBFS), fades,
/// then WAV serialisation.
fn master(mut d: Vec<f32>, m: &Master) -> Vec<u8> {
    let n = d.len();
    if m.hold > 1 {
        for i in 0..n {
            d[i] = d[i - i % m.hold];
        }
    }
    let mean = d.iter().sum::<f32>() / n.max(1) as f32;
    d.iter_mut().for_each(|x| *x -= mean);
    let rms = (d.iter().map(|x| x * x).sum::<f32>() / n.max(1) as f32).sqrt();
    let peak = d.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let mut gain = if rms > 1e-9 {
        10f32.powf(m.target_db / 20.0) / rms
    } else {
        0.0
    };
    if m.sfx && peak > 0.0 {
        gain = gain.min(1.4 / peak);
    }
    let q = (1u32 << (m.bits - 1)) as f32;
    let fi = secs(m.fade_in).max(1);
    let fo = secs(m.fade_out).max(1);
    let out: Vec<i16> = d
        .iter()
        .enumerate()
        .map(|(i, &x)| {
            let mut y = 0.88 * (x * gain / 0.88).tanh();
            y = (y * q).round() / q;
            if m.fade_in > 0.0 && i < fi {
                y *= i as f32 / fi as f32;
            }
            if m.fade_out > 0.0 && i + fo > n {
                y *= (n - i) as f32 / fo as f32;
            }
            (y * 32767.0).round() as i16
        })
        .collect();
    wav_bytes(&out)
}

fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    v.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    v.extend_from_slice(&2u16.to_le_bytes()); // block align
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}
// ---------------------------------------------------------------------------------------------
// Sound effects: industrial / dark-synth voicing
// ---------------------------------------------------------------------------------------------

/// Glassy FM bell: the "lumen" chime.
fn bell(f: f32, dur: f32, amp: f32) -> Voice {
    Voice {
        att: 0.002,
        tau: dur * 0.3,
        rel: 0.05,
        ..tone(Wave::Bell, f, dur, amp)
    }
}

/// Pitch-dropping sine: kick / impact body.
fn thud(f0: f32, f1: f32, dur: f32, amp: f32) -> Voice {
    Voice {
        f1,
        tau: dur * 0.4,
        rel: 0.02,
        ..tone(Wave::Sine, f0, dur, amp)
    }
}

/// Inharmonic metal strike (struck plate / tuned pipe): sine partials at non-integer ratios,
/// each decaying at its own rate. Partials that would exceed the band are skipped.
fn metal(b: &mut Buf, t: f32, f: f32, tau: f32, amp: f32) {
    const PARTIALS: [(f32, f32, f32); 4] = [
        (1.0, 1.0, 1.0),
        (2.76, 0.5, 0.6),
        (5.40, 0.25, 0.35),
        (8.93, 0.12, 0.2),
    ];
    for (ratio, a, k) in PARTIALS {
        let pf = f * ratio;
        if pf < 9000.0 {
            b.voice(
                t,
                &Voice {
                    rel: 0.02,
                    tau: tau * k,
                    ..tone(Wave::Sine, pf, tau * 6.0, amp * a)
                },
            );
        }
    }
}

/// Closed/open hi-hat style tick: high-passed noise.
fn hat(b: &mut Buf, rng: &mut Rng, t: f32, tau: f32, amp: f32) {
    b.noise(
        rng,
        t,
        &Noise {
            tau,
            ..noise(Mode::Hp, tau * 4.0 + 0.01, amp, 3200.0)
        },
    );
}

/// Gated snare / clap: band-passed noise body with a short tonal knock.
fn snare(b: &mut Buf, rng: &mut Rng, t: f32, amp: f32) {
    b.noise(
        rng,
        t,
        &Noise {
            tau: 0.08,
            q: 1.2,
            ..noise(Mode::Bp, 0.15, amp, 1800.0)
        },
    );
    b.voice(
        t,
        &Voice {
            tau: 0.06,
            ..tone(Wave::Tri, 190.0, 0.1, amp * 0.6)
        },
    );
}

fn sfx_render(s: Sfx) -> (Vec<f32>, Master) {
    let mut rng = Rng::new(1000 + s as u64);
    let r = &mut rng;
    let (len, bits, hold) = match s {
        Sfx::Click => (0.08, 10, 1),
        Sfx::Step => (0.14, 9, 2),
        Sfx::DoorOpen => (0.9, 10, 2),
        Sfx::DoorLocked => (0.5, 9, 2),
        Sfx::Unlock => (0.6, 10, 1),
        Sfx::Hit => (0.22, 9, 2),
        Sfx::HeroHurt => (0.34, 7, 3),
        Sfx::Miss => (0.38, 10, 2),
        Sfx::EnemyDie => (0.65, 8, 2),
        Sfx::HeroDie => (0.9, 9, 1),
        Sfx::Coin => (0.35, 10, 1),
        Sfx::Loot => (0.6, 10, 1),
        Sfx::Spell => (0.85, 10, 1),
        Sfx::Drink => (0.5, 10, 1),
        Sfx::Trap => (0.65, 9, 1),
        Sfx::LevelUp => (0.85, 10, 1),
        Sfx::Victory => (0.9, 10, 1),
        Sfx::Defeat => (0.9, 10, 1),
        Sfx::BossReveal => (0.9, 9, 2),
        Sfx::Dice => (0.5, 9, 1),
    };
    let mut b = Buf::one_shot(len);
    match s {
        Sfx::Click => {
            // Digital blip: short square chirp with a sharp high-passed tick.
            b.voice(
                0.0,
                &Voice {
                    f1: 900.0,
                    tau: 0.012,
                    rel: 0.005,
                    cut0: 4000.0,
                    ..tone(Wave::Square, 1800.0, 0.03, 0.45)
                },
            );
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.002,
                    ..noise(Mode::Hp, 0.006, 0.35, 4000.0)
                },
            );
        }
        Sfx::Step => {
            // Soft metallic tap: a tiny low-passed click plus a struck-plate ring.
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.008,
                    ..noise(Mode::Lp, 0.02, 0.5, 1200.0)
                },
            );
            metal(&mut b, 0.0, 780.0, 0.03, 0.45);
            b.voice(0.0, &thud(90.0, 50.0, 0.05, 0.3));
        }
        Sfx::DoorOpen => {
            // Pneumatic hiss: a band-pass sweep opening up as the door travels.
            b.noise(
                r,
                0.0,
                &Noise {
                    att: 0.08,
                    rel: 0.12,
                    c1: 4000.0,
                    q: 4.0,
                    ..noise(Mode::Bp, 0.6, 0.9, 1200.0)
                },
            );
            // Servo whine with a slight wobble on the filter.
            b.voice(
                0.0,
                &Voice {
                    f1: 860.0,
                    att: 0.05,
                    rel: 0.1,
                    cut0: 2400.0,
                    lfo_hz: 7.0,
                    lfo_depth: 0.05,
                    ..tone(Wave::Saw, 420.0, 0.62, 0.22)
                },
            );
            // Latch clack and the heavy clunk of the door settling.
            metal(&mut b, 0.0, 330.0, 0.012, 0.3);
            b.noise(
                r,
                0.72,
                &Noise {
                    tau: 0.01,
                    ..noise(Mode::Lp, 0.03, 0.8, 900.0)
                },
            );
            b.voice(0.72, &thud(140.0, 55.0, 0.14, 0.9));
        }
        Sfx::DoorLocked => {
            // Dissonant buzzer: two squares a semitone-ish apart beating against each other.
            b.voice(
                0.0,
                &Voice {
                    att: 0.005,
                    rel: 0.06,
                    cut0: 1400.0,
                    ..tone(Wave::Square, 146.8, 0.44, 0.2)
                },
            );
            b.voice(
                0.0,
                &Voice {
                    att: 0.005,
                    rel: 0.06,
                    cut0: 1400.0,
                    ..tone(Wave::Square, 155.6, 0.44, 0.2)
                },
            );
            b.voice(0.0, &thud(130.0, 90.0, 0.06, 0.6));
            // Bolt relay clack at the end.
            metal(&mut b, 0.46, 520.0, 0.01, 0.25);
        }
        Sfx::Unlock => {
            // Relay chirps: three rising square blips, each with a contact tick.
            for (t, f) in [(0.0, 1800.0), (0.12, 2250.0), (0.25, 2700.0)] {
                b.noise(
                    r,
                    t,
                    &Noise {
                        tau: 0.003,
                        ..noise(Mode::Hp, 0.008, 0.6, 4000.0)
                    },
                );
                b.voice(
                    t,
                    &Voice {
                        f1: f * 1.4,
                        tau: 0.03,
                        rel: 0.01,
                        ..tone(Wave::Square, f, 0.06, 0.2)
                    },
                );
            }
            metal(&mut b, 0.36, 1320.0, 0.07, 0.25);
        }
        Sfx::Hit => {
            // Impact thump with a crunch of band-passed noise and a driven square body.
            b.voice(0.0, &thud(170.0, 40.0, 0.16, 1.0));
            b.voice(
                0.0,
                &Voice {
                    f1: 50.0,
                    tau: 0.03,
                    rel: 0.02,
                    cut0: 900.0,
                    ..tone(Wave::Square, 90.0, 0.06, 0.25)
                },
            );
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.015,
                    q: 1.2,
                    ..noise(Mode::Bp, 0.06, 0.8, 2600.0)
                },
            );
        }
        Sfx::HeroHurt => {
            // Synth growl: detuned saw falling through a closing filter, wobbling pulse, body thump.
            b.voice(
                0.0,
                &Voice {
                    f1: 120.0,
                    tau: 0.14,
                    cut0: 2000.0,
                    cut1: 400.0,
                    uni: &[-10.0, 10.0],
                    ..tone(Wave::Saw, 300.0, 0.25, 0.45)
                },
            );
            b.voice(
                0.0,
                &Voice {
                    f1: 130.0,
                    tau: 0.12,
                    lfo_hz: 28.0,
                    lfo_depth: 0.4,
                    cut0: 1200.0,
                    ..tone(Wave::Pulse, 150.0, 0.2, 0.25)
                },
            );
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.05,
                    q: 1.5,
                    ..noise(Mode::Bp, 0.18, 0.8, 1400.0)
                },
            );
            b.voice(0.0, &thud(120.0, 55.0, 0.1, 0.6));
        }
        Sfx::Miss => {
            // Air swish: a band-pass sweep falling away, with a tiny metallic tick.
            b.noise(
                r,
                0.0,
                &Noise {
                    att: 0.12,
                    rel: 0.15,
                    c1: 500.0,
                    q: 2.5,
                    ..noise(Mode::Bp, 0.3, 1.0, 3000.0)
                },
            );
            metal(&mut b, 0.0, 1100.0, 0.008, 0.12);
        }
        Sfx::EnemyDie => {
            // Digital crash: square and saw falling through a closing filter, then bit-crushed hiss.
            b.voice(
                0.0,
                &Voice {
                    f1: 60.0,
                    tau: 0.25,
                    cut0: 2400.0,
                    cut1: 300.0,
                    ..tone(Wave::Square, 600.0, 0.45, 0.4)
                },
            );
            b.voice(
                0.0,
                &Voice {
                    f1: 30.0,
                    tau: 0.25,
                    cut0: 1000.0,
                    ..tone(Wave::Saw, 300.0, 0.45, 0.3)
                },
            );
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.15,
                    c1: 300.0,
                    ..noise(Mode::Lp, 0.4, 0.6, 1800.0)
                },
            );
        }
        Sfx::HeroDie => {
            // Minor-key descent (D4 Bb3 G3 D3) on detuned saws, a sub drop and a dying lumen chime.
            for (t, n) in [(0.0, 62), (0.18, 58), (0.36, 55), (0.54, 50)] {
                let d = if n == 50 { 0.3 } else { 0.18 };
                b.voice(
                    t,
                    &Voice {
                        att: 0.01,
                        tau: 0.2,
                        rel: 0.1,
                        cut0: 1100.0,
                        uni: &[-6.0, 6.0],
                        ..tone(Wave::Saw, midi(n), d, 0.3)
                    },
                );
            }
            b.voice(
                0.0,
                &Voice {
                    f1: 40.0,
                    att: 0.05,
                    rel: 0.2,
                    cut0: 300.0,
                    ..tone(Wave::Saw, 55.0, 0.7, 0.25)
                },
            );
            b.voice(0.54, &bell(midi(38), 0.3, 0.3));
        }
        Sfx::Coin => {
            // Scrip chimes: two FM bells a fifth apart and a tiny digital tick.
            b.voice(0.0, &bell(2093.0, 0.3, 0.35));
            b.voice(0.06, &bell(3136.0, 0.25, 0.25));
            b.voice(
                0.0,
                &Voice {
                    tau: 0.004,
                    rel: 0.002,
                    ..tone(Wave::Square, 4000.0, 0.01, 0.12)
                },
            );
        }
        Sfx::Loot => {
            // Crystal arpeggio of lumen chimes with a little shower of hi-hat grit.
            let notes = [1319.0, 1568.0, 1760.0, 2093.0, 2637.0];
            for (i, f) in notes.iter().enumerate() {
                b.voice(i as f32 * 0.075, &bell(*f, 0.25, 0.35));
            }
            for t in [0.0, 0.1, 0.2] {
                let jitter = r.range(0.0, 0.03);
                hat(&mut b, r, t + jitter, 0.01, 0.3);
            }
        }
        Sfx::Spell => {
            // Chip run: an FM carrier glides up while the modulation index opens, with glitch stutter.
            b.voice(
                0.0,
                &Voice {
                    f1: 2400.0,
                    att: 0.25,
                    rel: 0.2,
                    uni: &[-6.0, 6.0],
                    ..tone(Wave::Bell, 300.0, 0.65, 0.3)
                },
            );
            for _ in 0..10 {
                let (t, f) = (r.range(0.1, 0.7), r.range(1500.0, 3500.0));
                b.voice(
                    t,
                    &Voice {
                        tau: 0.012,
                        rel: 0.004,
                        ..tone(Wave::Square, f, 0.025, 0.12)
                    },
                );
            }
            b.noise(
                r,
                0.0,
                &Noise {
                    att: 0.25,
                    rel: 0.15,
                    q: 3.0,
                    ..noise(Mode::Bp, 0.6, 0.25, 2200.0)
                },
            );
        }
        Sfx::Drink => {
            // Auto-injector: pneumatic hiss, three pump strokes and a seal click.
            b.noise(
                r,
                0.0,
                &Noise {
                    att: 0.05,
                    rel: 0.1,
                    c1: 3400.0,
                    q: 2.0,
                    ..noise(Mode::Hp, 0.4, 0.5, 2500.0)
                },
            );
            for t in [0.0, 0.12, 0.24] {
                b.voice(
                    t,
                    &Voice {
                        f1: 1400.0,
                        tau: 0.04,
                        rel: 0.02,
                        ..tone(Wave::Sine, 900.0, 0.08, 0.6)
                    },
                );
            }
            metal(&mut b, 0.42, 2200.0, 0.01, 0.18);
        }
        Sfx::Trap => {
            // Electric zap (saw crashing down a filter), then a two-tone alarm.
            b.voice(
                0.0,
                &Voice {
                    f1: 90.0,
                    tau: 0.1,
                    cut0: 4000.0,
                    cut1: 500.0,
                    ..tone(Wave::Saw, 2400.0, 0.16, 0.5)
                },
            );
            b.noise(
                r,
                0.0,
                &Noise {
                    tau: 0.01,
                    ..noise(Mode::Hp, 0.02, 0.6, 3000.0)
                },
            );
            for i in 0..3 {
                let t = 0.16 + i as f32 * 0.16;
                let f = if i % 2 == 0 { 880.0 } else { 660.0 };
                b.voice(
                    t,
                    &Voice {
                        att: 0.004,
                        rel: 0.02,
                        cut0: 2200.0,
                        ..tone(Wave::Square, f, 0.14, 0.18)
                    },
                );
            }
        }
        Sfx::LevelUp => {
            // Ascending synth arpeggio (D minor into D major), each note a filter-swept square over a saw octave.
            let notes = [62, 65, 69, 74, 77, 81, 86];
            for (i, &n) in notes.iter().enumerate() {
                let last = i == notes.len() - 1;
                let (d, tau) = if last { (0.3, 0.25) } else { (0.09, 0.07) };
                let t = i as f32 * 0.085;
                b.voice(
                    t,
                    &Voice {
                        tau,
                        cut0: 800.0,
                        cut1: 3500.0,
                        ..tone(Wave::Square, midi(n), d, 0.3)
                    },
                );
                b.voice(
                    t,
                    &Voice {
                        tau,
                        uni: &[-7.0, 7.0],
                        ..tone(Wave::Saw, midi(n - 12), d, 0.18)
                    },
                );
            }
        }
        Sfx::Victory => {
            // Bright major arpeggio resolving onto a detuned saw chord with a bell on top.
            for (i, n) in [62, 66, 69, 74].into_iter().enumerate() {
                b.voice(
                    i as f32 * 0.11,
                    &Voice {
                        tau: 0.2,
                        rel: 0.1,
                        cut0: 2600.0,
                        ..tone(Wave::Square, midi(n), 0.12, 0.3)
                    },
                );
            }
            for n in [62, 66, 69] {
                b.voice(
                    0.4,
                    &Voice {
                        att: 0.005,
                        rel: 0.15,
                        cut0: 1800.0,
                        uni: &[-8.0, 8.0],
                        ..tone(Wave::Saw, midi(n), 0.3, 0.12)
                    },
                );
            }
            b.voice(0.4, &bell(midi(86), 0.4, 0.15));
        }
        Sfx::Defeat => {
            // Minor-key descent: saw notes falling through a closing filter, then a detuned sub drop.
            for (i, n) in [62, 58, 55, 50].into_iter().enumerate() {
                let t = i as f32 * 0.18;
                b.voice(
                    t,
                    &Voice {
                        att: 0.005,
                        tau: 0.25,
                        rel: 0.08,
                        cut0: 1600.0,
                        cut1: 400.0,
                        uni: &[-6.0, 6.0],
                        ..tone(Wave::Saw, midi(n), 0.28, 0.2)
                    },
                );
            }
            b.voice(
                0.0,
                &Voice {
                    f1: 40.0,
                    att: 0.1,
                    rel: 0.1,
                    cut0: 300.0,
                    ..tone(Wave::Saw, 110.0, 0.8, 0.3)
                },
            );
        }
        Sfx::BossReveal => {
            // Rising riser (noise sweep plus filter-opening saw stack, tritone A1 + Eb2) into a tom stab.
            b.noise(
                r,
                0.0,
                &Noise {
                    att: 0.65,
                    rel: 0.05,
                    c1: 3500.0,
                    q: 2.0,
                    ..noise(Mode::Bp, 0.75, 0.6, 200.0)
                },
            );
            for (f, a) in [(55.0, 0.5), (77.8, 0.35)] {
                let v = Voice {
                    att: 0.6,
                    rel: 0.15,
                    cut0: 150.0,
                    cut1: 1800.0,
                    uni: &[-20.0, 0.0, 20.0],
                    ..tone(Wave::Saw, f, 0.72, a)
                };
                b.voice(0.0, &v);
            }
            b.voice(0.7, &thud(80.0, 35.0, 0.15, 1.0));
        }
        Sfx::Dice => {
            // Plastic rattle: eight knocks, each a short inharmonic tick over a noise transient.
            for t in [0.0f32, 0.04, 0.085, 0.13, 0.19, 0.26, 0.34, 0.43] {
                let a = r.range(0.5, 1.0);
                b.noise(
                    r,
                    t,
                    &Noise {
                        tau: 0.006,
                        q: 5.0,
                        ..noise(Mode::Bp, 0.02, a, 2200.0)
                    },
                );
                let f = r.range(900.0, 1400.0);
                metal(&mut b, t, f, 0.01, 0.12 * a);
            }
        }
    }
    (b.data, sfx_master(bits, hold))
}

// ---------------------------------------------------------------------------------------------
// Music
// ---------------------------------------------------------------------------------------------

/// Lowpassed detuned-saw pad chord.
#[allow(clippy::too_many_arguments)]
fn pad(b: &mut Buf, start: f32, dur: f32, att: f32, rel: f32, notes: &[i32], amp: f32, cut: f32) {
    for &n in notes {
        let v = Voice {
            att,
            rel,
            cut0: cut,
            lfo_hz: 0.05,
            lfo_depth: 0.3,
            uni: &[-8.0, 8.0],
            ..tone(Wave::Saw, midi(n), dur, amp)
        };
        b.voice(start, &v);
    }
}

fn kick(b: &mut Buf, t: f32, amp: f32) {
    b.voice(
        t,
        &Voice {
            f1: 45.0,
            tau: 0.09,
            rel: 0.1,
            ..tone(Wave::Sine, 120.0, 0.16, amp)
        },
    );
}

/// Menu: brooding D minor analog pad over a D1 sub, sparse lumen bells and a rain/hum bed.
fn track_menu() -> (Vec<f32>, Master) {
    let len = 40.0;
    let mut b = Buf::looped(len);
    let mut rng = Rng::new(11);
    // Sub drone on D1 (triangle) plus a slowly breathing detuned saw an octave up.
    b.voice(0.0, &drone(Wave::Tri, midi(26), len, 0.42));
    b.voice(
        0.0,
        &Voice {
            cut0: 380.0,
            lfo_hz: 0.05,
            lfo_depth: 0.5,
            uni: &[-7.0, 7.0],
            ..drone(Wave::Saw, midi(38), len, 0.10)
        },
    );
    // Analog pad, one chord per 10 s: Dm - Bb - Gm - A (the major V turns it brooding).
    let chords: [[i32; 4]; 4] = [
        [38, 45, 50, 53],
        [34, 41, 46, 50],
        [31, 38, 43, 46],
        [33, 40, 45, 49],
    ];
    for (i, c) in chords.iter().enumerate() {
        pad(&mut b, i as f32 * 10.0, 10.0, 3.5, 4.0, c, 0.18, 600.0);
    }
    // Hum bed: quiet A2 drone under faint high-passed rain noise.
    b.voice(0.0, &drone(Wave::Sine, midi(45), len, 0.03));
    b.noise(
        &mut rng,
        0.0,
        &Noise {
            att: 0.0,
            rel: 0.0,
            q: 0.8,
            ..noise(Mode::Hp, len, 0.035, 3000.0)
        },
    );
    // Sparse lumen bells.
    for (t, n) in [(3.0, 86), (11.5, 81), (19.0, 88), (26.5, 79), (33.0, 84)] {
        b.voice(t, &bell(midi(n), 4.0, 0.12));
    }
    let fx = Space {
        echo_s: 0.6,
        echo_fb: 0.45,
        echo_mix: 0.3,
        rev_mix: 0.6,
        rev_fb: 0.87,
        damp: 0.35,
    };
    space(&mut b.data, &fx);
    (b.data, MUSIC_MASTER)
}

/// Explore: tense 16th-note filtered bass pulse on D phrygian, slow pad, dissonant arps and
/// distant metallic clanks. 110 BPM, 20 bars.
fn track_explore() -> (Vec<f32>, Master) {
    let beat = 60.0 / 110.0;
    let bars = 20;
    let bar = beat * 4.0;
    let len = bar * bars as f32;
    let step = beat / 4.0;
    let mut b = Buf::looped(len);
    let mut rng = Rng::new(7);
    // Slow evolving pad: Dm - Eb - Dm - Bb, one chord per five bars, cutoff breathing.
    let chords: [[i32; 4]; 4] = [
        [50, 57, 62, 65],
        [51, 58, 63, 67],
        [50, 57, 62, 65],
        [46, 53, 58, 62],
    ];
    for (i, c) in chords.iter().enumerate() {
        pad(
            &mut b,
            i as f32 * 5.0 * bar,
            5.0 * bar,
            4.0,
            3.0,
            c,
            0.11,
            520.0,
        );
    }
    // Tense low pulse: 16th-note saw bass gated through a closing filter, D phrygian (D Eb F G A Bb C).
    let pat_a: [i32; 16] = [0, 0, 12, 0, 0, 1, 0, 0, 0, 0, 12, 0, 0, 3, 0, 1];
    let pat_b: [i32; 16] = [0, 0, 12, 0, 0, 8, 0, 0, 0, 0, 12, 0, 0, 5, 0, 1];
    for s in 0..(bars * 16) {
        let pat = if (s / 16) % 2 == 0 { &pat_a } else { &pat_b };
        let n = 38 + pat[s % 16];
        b.voice(
            s as f32 * step,
            &Voice {
                att: 0.002,
                tau: step * 0.9,
                rel: 0.01,
                cut0: 220.0,
                cut1: 650.0,
                ..tone(Wave::Saw, midi(n), step * 0.95, 0.32)
            },
        );
    }
    // Eighth-note tick on the off-beats.
    for e in 0..(bars * 8) {
        let t = e as f32 * beat * 0.5 + beat * 0.5;
        hat(&mut b, &mut rng, t, 0.012, 0.05);
    }
    // Occasional dissonant arps (minor-second clusters over D) in four bars.
    let arp = [74, 75, 81, 82, 78, 75, 70, 69];
    for bi in [3, 8, 13, 17] {
        let t0 = bi as f32 * bar + 2.0 * beat;
        for (i, &n) in arp.iter().enumerate() {
            b.voice(
                t0 + i as f32 * step,
                &Voice {
                    tau: step * 1.6,
                    cut0: 3200.0,
                    ..tone(Wave::Square, midi(n), step * 1.9, 0.07)
                },
            );
        }
    }
    // Distant metallic clanks at seeded random times.
    for _ in 0..9 {
        let t = rng.range(0.0, len);
        let f = rng.range(420.0, 1100.0);
        metal(&mut b, t, f, 0.12, 0.09);
    }
    // Two lumen bells marking the tension.
    for bi in [6.0, 14.0] {
        b.voice(bi * bar, &bell(midi(81), 3.0, 0.08));
    }
    let fx = Space {
        echo_s: beat * 0.75,
        echo_fb: 0.5,
        echo_mix: 0.3,
        rev_mix: 0.45,
        rev_fb: 0.86,
        damp: 0.4,
    };
    space(&mut b.data, &fx);
    (b.data, MUSIC_MASTER)
}

/// Combat: driving industrial loop. Gated 16th bass ostinato, four-on-the-floor kick, noise
/// snare/hats and distorted minor-second stabs. 150 BPM, 20 bars.
fn track_combat() -> (Vec<f32>, Master) {
    let beat = 60.0 / 150.0;
    let bars = 20;
    let bar = beat * 4.0;
    let len = bar * bars as f32;
    let step = beat / 4.0;
    let mut b = Buf::looped(len);
    let mut rng = Rng::new(21);
    // Root per four-bar section (A, F, G, A, E).
    let roots = [33, 29, 31, 33, 28];
    const PATTERN: [i32; 16] = [0, 0, 12, 0, 0, 0, 12, 0, 0, 0, 12, 0, 0, 11, 0, 0];
    // Gated bass ostinato: short saw pulses with a closing filter, plus a sub octave.
    for s in 0..(bars * 16) {
        let root = roots[(s / 64) % roots.len()];
        let t = s as f32 * step;
        let n = root + PATTERN[s % 16];
        b.voice(
            t,
            &Voice {
                att: 0.001,
                tau: step * 0.55,
                rel: 0.005,
                cut0: 700.0,
                cut1: 260.0,
                ..tone(Wave::Saw, midi(n), step * 0.8, 0.38)
            },
        );
        b.voice(
            t,
            &Voice {
                att: 0.001,
                tau: step * 0.55,
                rel: 0.005,
                ..tone(Wave::Sine, midi(n - 12), step * 0.8, 0.25)
            },
        );
    }
    for bi in 0..bars {
        let t0 = bi as f32 * bar;
        let root = roots[(bi / 4) % roots.len()];
        // Four-on-the-floor kick with a pickup into every other bar.
        for k in 0..4 {
            kick(&mut b, t0 + k as f32 * beat, if k == 0 { 1.0 } else { 0.8 });
        }
        if bi % 2 == 1 {
            kick(&mut b, t0 + 3.5 * beat, 0.6);
        }
        // Noise snare on 2 and 4, hats on every 16th with accents.
        snare(&mut b, &mut rng, t0 + beat, 0.5);
        snare(&mut b, &mut rng, t0 + 3.0 * beat, 0.5);
        for s in 0..16 {
            let amp = if s % 4 == 2 {
                0.12
            } else if s % 2 == 1 {
                0.07
            } else {
                0.04
            };
            hat(&mut b, &mut rng, t0 + s as f32 * step, 0.012, amp);
        }
        // Distorted minor-second stabs in the second half of each section.
        if bi % 4 >= 2 {
            for s in [6.0, 14.0] {
                for n in [root + 24, root + 25] {
                    b.voice(
                        t0 + s * step,
                        &Voice {
                            tau: 0.07,
                            rel: 0.02,
                            cut0: 1600.0,
                            uni: &[-5.0, 5.0],
                            ..tone(Wave::Square, midi(n), 0.12, 0.1)
                        },
                    );
                }
            }
        }
        // Dark pad every four bars.
        if bi % 4 == 0 {
            pad(
                &mut b,
                t0,
                bar * 4.0,
                0.5,
                0.5,
                &[root + 12, root + 19],
                0.08,
                420.0,
            );
        }
        // Metallic rattles, occasionally.
        if rng.uniform() < 0.4 {
            metal(
                &mut b,
                t0 + rng.range(0.0, bar),
                rng.range(1200.0, 1800.0),
                0.02,
                0.05,
            );
        }
    }
    // Industrial grit: soft clip drive before the room.
    for x in b.data.iter_mut() {
        *x = (*x * 1.5).tanh() * 0.7;
    }
    let fx = Space {
        echo_s: beat * 0.75,
        echo_fb: 0.3,
        echo_mix: 0.15,
        rev_mix: 0.2,
        rev_fb: 0.7,
        damp: 0.5,
    };
    space(&mut b.data, &fx);
    (b.data, MUSIC_MASTER)
}

/// Boss: heavier and lower at 100 BPM, 16 bars. Detuned saw-choir drone, tom hits, a tritone
/// (D to G#) organ motif, and rising tension arps in the second half.
fn track_boss() -> (Vec<f32>, Master) {
    let beat = 0.6; // 100 BPM
    let bars = 16;
    let bar = beat * 4.0;
    let len = bar * bars as f32; // 38.4 s
    let step = beat / 4.0;
    let mut b = Buf::looped(len);
    let mut rng = Rng::new(33);
    // Sub: loop-long lowpassed rumble plus a D1 sine.
    b.noise(
        &mut rng,
        0.0,
        &Noise {
            att: 0.0,
            rel: 0.0,
            q: 0.7,
            ..noise(Mode::Lp, len, 0.35, 140.0)
        },
    );
    b.voice(0.0, &drone(Wave::Sine, midi(26), len, 0.25));
    // Saw-choir drone: four detuned saws per note, D-based chords with the tritone G#.
    let choir: [[i32; 3]; 4] = [[26, 32, 38], [27, 33, 39], [26, 32, 38], [25, 31, 37]];
    for (i, c) in choir.iter().enumerate() {
        for &n in c {
            let v = Voice {
                att: 0.5,
                rel: 0.5,
                cut0: 700.0,
                lfo_hz: 0.07,
                lfo_depth: 0.35,
                uni: &[-14.0, -5.0, 5.0, 14.0],
                ..tone(Wave::Saw, midi(n), bar * 4.0, 0.07)
            };
            b.voice(i as f32 * bar * 4.0, &v);
        }
    }
    // Heavy driving bass: eighth-note saw + square ostinato, root moves per four bars.
    let roots = [26, 27, 26, 25];
    for e in 0..(bars * 8) {
        let root = roots[(e / 32) % roots.len()];
        let n = root
            + if e % 8 == 6 {
                11
            } else if e % 4 == 2 {
                12
            } else {
                0
            };
        let t = e as f32 * beat * 0.5;
        b.voice(
            t,
            &Voice {
                att: 0.004,
                tau: beat * 0.4,
                rel: 0.05,
                cut0: 380.0,
                ..tone(Wave::Saw, midi(n), beat * 0.45, 0.4)
            },
        );
        b.voice(
            t,
            &Voice {
                att: 0.004,
                tau: beat * 0.4,
                rel: 0.05,
                ..tone(Wave::Square, midi(n), beat * 0.45, 0.1)
            },
        );
    }
    for bi in 0..bars {
        let t0 = bi as f32 * bar;
        // Pounding half-time kick with a pickup on odd bars.
        kick(&mut b, t0, 1.0);
        kick(&mut b, t0 + 2.0 * beat, 0.9);
        if bi % 2 == 1 {
            kick(&mut b, t0 + 3.5 * beat, 0.6);
        }
        // Noise clap on 3, tom hits on 2 and 4; a descending tom fill closes every fourth bar.
        b.noise(
            &mut rng,
            t0 + 2.0 * beat,
            &Noise {
                tau: 0.12,
                q: 1.0,
                ..noise(Mode::Bp, 0.2, 0.5, 900.0)
            },
        );
        b.voice(t0 + beat, &thud(120.0, 75.0, 0.25, 0.55));
        b.voice(t0 + 3.0 * beat, &thud(120.0, 75.0, 0.25, 0.55));
        if bi % 4 == 3 {
            for (k, f) in [(2.5, 150.0), (2.75, 130.0), (3.0, 110.0), (3.25, 90.0)] {
                b.voice(t0 + k * beat, &thud(f * 1.2, f, 0.2, 0.5));
            }
        }
        // Tritone organ motif (D3 to G#3) once per bar.
        for (k, n, d) in [
            (0.0, 50, 1.0),
            (1.5, 56, 0.5),
            (2.0, 50, 1.0),
            (3.5, 56, 0.5),
        ] {
            let v = Voice {
                att: 0.02,
                rel: 0.12,
                cut0: 1600.0,
                ..tone(Wave::Organ, midi(n), d * beat * 0.95, 0.12)
            };
            b.voice(t0 + k * beat, &v);
        }
        // Rising tension arps over the second half: a D minor run climbing an octave per bar,
        // with the filter opening on every note and the level swelling.
        if bi >= 8 {
            let scale = [50, 53, 55, 57, 60, 62, 65, 69];
            let amp = 0.05 + 0.02 * (bi - 8) as f32;
            for i in 0..16 {
                let n = scale[i % 8] + 12 * (i / 8) as i32;
                let v = Voice {
                    tau: step * 0.8,
                    rel: 0.01,
                    cut0: 400.0,
                    cut1: 3000.0,
                    ..tone(Wave::Square, midi(n), step * 0.9, amp)
                };
                b.voice(t0 + i as f32 * step, &v);
            }
        }
    }
    // Heavier, grittier timbre.
    for x in b.data.iter_mut() {
        *x = (*x * 1.8).tanh() * 0.55;
    }
    let fx = Space {
        echo_s: beat * 0.75,
        echo_fb: 0.3,
        echo_mix: 0.15,
        rev_mix: 0.2,
        rev_fb: 0.78,
        damp: 0.5,
    };
    space(&mut b.data, &fx);
    (b.data, MUSIC_MASTER)
}

//! Struck, plucked and blown sounds, synthesised note by note. No samples.

use std::f64::consts::{PI, TAU};

use super::master::momentary;
use super::{Instrument, Note, RATE};

const DT: f64 = 1.0 / RATE as f64;

pub fn hz(pitch: f64) -> f64 {
    440.0 * ((pitch - 69.0) / 12.0).exp2()
}

/// SplitMix64: the same noise on every machine.
pub struct Noise(u64);

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5851_f42d_4c95_7f2d)
    }

    /// From −1 to 1.
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }
}

/// Two-pole state-variable filter (Zavalishin's topology-preserving form). It stays stable while it is swept.
#[derive(Default)]
pub struct Filter {
    band: f64,
    low: f64,
}

impl Filter {
    /// Returns (low-pass, band-pass), the band-pass with unit gain at its centre.
    pub fn next(&mut self, input: f64, cutoff: f64, q: f64) -> (f64, f64) {
        let g = (PI * (cutoff * DT).min(0.45)).tan();
        let k = 1.0 / q;
        let band = (self.band + g * (input - self.low)) / (1.0 + g * (g + k));
        let low = self.low + g * band;
        self.band = 2.0 * band - self.band;
        self.low = 2.0 * low - self.low;
        (low, k * band)
    }
}

/// A decaying sine: frequency, amplitude and seconds until it has faded to 1/e.
struct Partial(f64, f64, f64);

fn samples(seconds: f64) -> usize {
    (seconds * RATE as f64) as usize
}

fn ring(partials: impl IntoIterator<Item = Partial>, seconds: f64) -> Vec<f64> {
    let mut out = vec![0.0; samples(seconds)];
    for Partial(hz, gain, decay) in partials {
        if hz > 0.42 * RATE as f64 {
            continue;
        }
        let (sin, cos) = (TAU * hz * DT).sin_cos();
        let shrink = (-DT / decay).exp();
        let (step_re, step_im) = (shrink * cos, shrink * sin);
        let (mut re, mut im) = (gain, 0.0);
        for sample in &mut out {
            *sample += im;
            (re, im) = (re * step_re - im * step_im, re * step_im + im * step_re);
        }
    }
    out
}

/// Hammers and strings behind felt: slightly stretched partials, a fast decay and a slow one.
fn piano(pitch: f64, force: f64, noise: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let stretch = (0.0949 * pitch - 13.9).exp();
    let felt = 650.0 + 1500.0 * force * force + 1.1 * base;
    let sustain = 1.9 * (-(pitch - 48.0) / 17.0).exp2();
    let partials = (1..=22).flat_map(|n| {
        let n = f64::from(n);
        let hz = n * base * (1.0 + stretch * n * n).sqrt();
        let gain = (0.12 + (PI * n / 7.7).sin().abs()) / n.powf(0.7) * (-hz / felt).exp();
        let decay = sustain / (1.0 + 0.32 * (n - 1.0));
        // Two strings of one note are never quite in tune.
        [Partial(hz * 0.999_84, 0.62 * gain, 0.42 * decay), Partial(hz * 1.000_16, 0.38 * gain, 1.7 * decay)]
    });
    let mut out = ring(partials, (6.0 * sustain).clamp(1.6, 7.0));
    let mut thump = Filter::default();
    for (i, sample) in out.iter_mut().enumerate().take(samples(0.12)) {
        let t = i as f64 * DT;
        *sample += 0.5 * force * thump.next(noise.next(), 260.0, 0.9).0 * (-t / 0.018).exp();
    }
    attack(&mut out, 0.0035);
    out
}

/// A nylon string under a fingertip: harmonics combed by the place of the pluck, over a small wooden body.
fn nylon(pitch: f64, force: f64, noise: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let finger = 900.0 + 2300.0 * force + 0.9 * base;
    let sustain = 1.35 * (-(pitch - 48.0) / 24.0).exp2();
    let string = (1..=24).flat_map(|n| {
        let n = f64::from(n);
        let hz = n * base * (1.0 + 3e-5 * n * n).sqrt();
        let gain = (PI * 0.27 * n).sin() / n.powf(0.85) * (-hz / finger).exp();
        let decay = sustain / (1.0 + 0.28 * (n - 1.0) + 0.05 * (n - 1.0) * (n - 1.0));
        // It swings across the body and along it: one way fades fast, the other sings on.
        [Partial(hz, 0.6 * gain, 0.5 * decay), Partial(hz * 1.000_25, 0.4 * gain, 1.4 * decay)]
    });
    let body = [Partial(104.0, 0.30 * force, 0.055), Partial(211.0, 0.22 * force, 0.035), Partial(398.0, 0.10 * force, 0.018)];
    let mut out = ring(string.chain(body), (6.0 * sustain).clamp(1.2, 5.0));
    let mut skin = Filter::default();
    for (i, sample) in out.iter_mut().enumerate().take(samples(0.03)) {
        *sample += 0.25 * force * skin.next(noise.next(), 1500.0, 0.8).1 * (-(i as f64) * DT / 0.005).exp();
    }
    attack(&mut out, 0.0025);
    out
}

/// A struck glass rod over a soft body: two pairs of frequency-modulated sines.
fn tine(pitch: f64, force: f64, _: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let sustain = 1.15 * (-(pitch - 60.0) / 26.0).exp2();
    let glass = [14.0, 11.0, 7.0, 5.0, 3.0].into_iter().find(|r| r * base < 8200.0).unwrap_or(2.0);
    let mut out: Vec<f64> = (0..samples(5.5 * sustain))
        .map(|i| {
            let t = i as f64 * DT;
            let phase = TAU * base * t;
            let body = (phase + (0.35 + 1.1 * force) * (-t / 0.55).exp() * phase.sin()).sin();
            let rod = (phase * 1.0007 + 0.55 * force * (-t / 0.11).exp() * (glass * phase).sin()).sin();
            let fade = 0.55 * (-t / (0.3 * sustain)).exp() + 0.45 * (-t / sustain).exp();
            (0.62 * body + 0.38 * rod) * fade
        })
        .collect();
    attack(&mut out, 0.002);
    out
}

/// A deep wooden bar over its resonator: tuned to the fundamental, two octaves and three octaves and a third.
fn marimba(pitch: f64, force: f64, noise: &mut Noise) -> Vec<f64> {
    let base = hz(pitch - 12.0);
    let sustain = 0.62 * (-(pitch - 60.0) / 20.0).exp2();
    let bars = [Partial(base, 1.0, sustain), Partial(3.932 * base, 0.34 * force, 0.24 * sustain), Partial(9.538 * base, 0.1 * force * force, 0.09 * sustain)];
    let mut out = ring(bars, 6.0 * sustain);
    let mut mallet = Filter::default();
    for (i, sample) in out.iter_mut().enumerate().take(samples(0.05)) {
        *sample += 0.55 * force * mallet.next(noise.next(), 900.0, 0.8).0 * (-(i as f64) * DT / 0.006).exp();
    }
    attack(&mut out, 0.0015);
    out
}

/// A plucked choir of harmonics that closes like a filter.
fn harp(pitch: f64, force: f64, _: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let sustain = 1.25 * (-(pitch - 60.0) / 24.0).exp2();
    let partials = (1..=26).flat_map(|n| {
        let n = f64::from(n);
        let gain = n.powf(-1.05) * (-n * base / (1500.0 + 4200.0 * force)).exp();
        let decay = sustain / (1.0 + 0.95 * (n - 1.0));
        [Partial(n * base * 0.9982, 0.5 * gain, decay), Partial(n * base * 1.0018, 0.5 * gain, 0.9 * decay)]
    });
    let mut out = ring(partials, 5.5 * sustain);
    attack(&mut out, 0.0025);
    out
}

/// Air across a pipe: the pitch is there, the tone is not.
fn breath(pitch: f64, force: f64, noise: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let mut pipes = [(1.0, 1.0), (2.0, 0.42), (3.0, 0.2)].map(|(ratio, gain)| (ratio * base, gain, Filter::default(), Filter::default()));
    (0..samples(2.6))
        .map(|i| {
            let t = i as f64 * DT;
            let air = noise.next();
            let blown: f64 = pipes.iter_mut().map(|(hz, gain, a, b)| *gain * 4.0 * b.next(a.next(air, *hz, 24.0).1, *hz, 24.0).1).sum();
            let tone = 0.05 * (TAU * base * t + 0.4 * (TAU * 5.1 * t).sin()).sin();
            (blown + tone) * (1.0 - (-t / 0.06).exp()) * (-t / (0.45 + 0.3 * force)).exp()
        })
        .collect()
}

/// A muted string: the pulse. It opens as it is played harder.
fn pulse(pitch: f64, force: f64, _: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let open = 260.0 + 1300.0 * force;
    let partials = (1..=14).map(|n| {
        let n = f64::from(n);
        Partial(n * base, n.powf(-0.8) * (-n * base / open).exp(), 0.26 / (1.0 + 0.55 * (n - 1.0)))
    });
    let mut out = ring(partials, 1.4);
    attack(&mut out, 0.003);
    out
}

fn spark(pitch: f64, force: f64, _: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let mut out = ring([Partial(base, 1.0, 0.11), Partial(2.0 * base, 0.3 * force, 0.05), Partial(3.0 * base, 0.12 * force, 0.03)], 0.7);
    attack(&mut out, 0.002);
    out
}

/// The clock: a small, dry escapement.
fn tick(noise: &mut Noise) -> Vec<f64> {
    let mut out = ring([Partial(1730.0, 0.8, 0.010), Partial(2890.0, 0.6, 0.007), Partial(4310.0, 0.42, 0.004), Partial(6700.0, 0.25, 0.0025)], 0.12);
    for (i, sample) in out.iter_mut().enumerate().take(samples(0.004)) {
        *sample += 0.3 * noise.next() * (-(i as f64) * DT / 0.0007).exp();
    }
    out
}

/// A year begins: a skin so large that it is felt more than heard.
fn boom(pitch: f64, _: f64, noise: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let (mut phase, mut air) = (0.0, Filter::default());
    (0..samples(4.0))
        .map(|i| {
            let t = i as f64 * DT;
            phase += TAU * base * (1.0 + 1.6 * (-t / 0.045).exp()) * DT;
            let skin = (1.5 * phase.sin()).tanh() * (0.6 * (-t / 0.34).exp() + 0.4 * (-t / 1.1).exp());
            let wind = air.next(noise.next(), 190.0 * (-t / 0.7).exp() + 60.0, 0.7).0 * (-t / 0.3).exp();
            (skin + 0.9 * wind) * (1.0 - (-t / 0.006).exp())
        })
        .collect()
}

fn star(pitch: f64, _: f64, _: &mut Noise) -> Vec<f64> {
    let base = hz(pitch);
    let mut out = ring([Partial(base, 1.0, 0.7), Partial(1.003 * base, 0.6, 0.9), Partial(2.0 * base, 0.12, 0.3)], 3.5);
    attack(&mut out, 0.03);
    out
}

fn attack(out: &mut [f64], seconds: f64) {
    let n = samples(seconds).max(1).min(out.len());
    for (i, sample) in out[..n].iter_mut().enumerate() {
        *sample *= 0.5 - 0.5 * (PI * i as f64 / n as f64).cos();
    }
}

/// Plays one note, in mono. At full force every instrument is equally loud: −20 LUFS over its first 400 ms.
pub fn play(note: &Note, seed: u64) -> Vec<f32> {
    let (pitch, force, noise) = (f64::from(note.pitch), note.force, &mut Noise::new(seed));
    let sound = match note.instrument {
        Instrument::Piano => piano(pitch, force, noise),
        Instrument::Nylon => nylon(pitch, force, noise),
        Instrument::Tine => tine(pitch, force, noise),
        Instrument::Marimba => marimba(pitch, force, noise),
        Instrument::Harp => harp(pitch, force, noise),
        Instrument::Breath => breath(pitch, force, noise),
        Instrument::Pulse => pulse(pitch, force, noise),
        Instrument::Spark => spark(pitch, force, noise),
        Instrument::Tick => tick(noise),
        Instrument::Boom => boom(pitch, force, noise),
        Instrument::Star => star(pitch, force, noise),
    };
    let window = samples(0.4).min(sound.len());
    let gain = 10f64.powf((-20.0 - momentary(&sound[..window])) / 20.0) * force.powf(1.3);
    sound.iter().map(|s| (s * gain) as f32).collect()
}

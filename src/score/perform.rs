//! From notes to sound: the instruments, the choir, the room and the balance between them.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use rayon::prelude::*;

use super::ascent::Choir;
use super::instruments::{Filter, Noise, hz, play};
use super::space::{echo, hall};
use super::{Chord, Instrument, Note, RATE, Score, Stereo};
use crate::ease::{Curve, lerp, smooth, window};
use crate::timeline::Ending;

/// How a sound sits in the mix: gain in decibels, place from −1 (left) to 1, shares sent to the hall and the echo.
struct Strip {
    gain: f64,
    place: f64,
    hall: f64,
    echo: f64,
}

fn strip(instrument: Instrument) -> Strip {
    let (gain, place, hall, echo) = match instrument {
        Instrument::Piano => (0.0, -0.05, 0.42, 0.30),
        Instrument::Nylon => (0.0, 0.26, 0.40, 0.28),
        Instrument::Tine => (-1.0, -0.42, 0.46, 0.30),
        Instrument::Marimba => (0.5, 0.48, 0.38, 0.26),
        Instrument::Harp => (-1.0, 0.08, 0.46, 0.30),
        Instrument::Breath => (-3.5, 0.0, 0.70, 0.34),
        Instrument::Pulse => (-3.0, 0.0, 0.12, 0.0),
        Instrument::Spark => (-11.0, 0.0, 0.40, 0.0),
        Instrument::Tick => (-24.0, 0.16, 0.0, 0.0),
        Instrument::Boom => (1.5, 0.0, 0.16, 0.0),
        Instrument::Star => (-19.0, 0.0, 0.95, 0.0),
    };
    Strip { gain, place, hall, echo }
}

struct Desk {
    dry: Stereo,
    hall: Stereo,
    /// One echo for each year, because each has its own interval.
    echoes: Vec<Stereo>,
}

impl Desk {
    fn new(n: usize, score: &Score) -> Self {
        Self { dry: silence(n), hall: silence(n), echoes: vec![silence(n); score.movements.len()] }
    }
}

fn silence(n: usize) -> Stereo {
    [vec![0.0; n], vec![0.0; n]]
}

fn add(into: &mut Stereo, from: &Stereo, gain: impl Fn(f64) -> f64) {
    const BLOCK: usize = 48;
    for (a, b) in into.iter_mut().zip(from) {
        for (i, (x, y)) in a.chunks_mut(BLOCK).zip(b.chunks(BLOCK)).enumerate() {
            let time = |i: usize| (i * BLOCK) as f64 / RATE as f64;
            let (g0, g1) = (gain(time(i)), gain(time(i + 1)));
            x.iter_mut().zip(y).enumerate().for_each(|(k, (x, y))| *x += (g0 + (g1 - g0) * k as f64 / BLOCK as f64) as f32 * y);
        }
    }
}

fn decibels(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

/// Lays mono notes out on the desk.
fn lay<'a>(notes: impl Iterator<Item = &'a Note>, score: &Score, desk: &mut Desk) {
    let notes: Vec<(usize, &Note)> = notes.enumerate().collect();
    let played: Vec<Vec<f32>> = notes.par_iter().map(|(seed, note)| play(note, *seed as u64)).collect();
    let n = desk.dry[0].len();
    for ((seed, note), sound) in notes.into_iter().zip(played) {
        let strip = strip(note.instrument);
        let place = match note.instrument {
            // Sparks and stars are scattered; the clock swings.
            Instrument::Spark => {
                if seed % 2 == 0 {
                    -0.7
                } else {
                    0.7
                }
            }
            Instrument::Star => (seed as f64 * 0.618_034).fract() * 1.8 - 0.9,
            _ => strip.place,
        };
        let angle = (place + 1.0) * 0.5 * FRAC_PI_2;
        let gain = decibels(strip.gain);
        let sides = [(gain * angle.cos()) as f32, (gain * angle.sin()) as f32];
        let from = (note.time.max(0.0) * RATE as f64).round() as usize;
        let year = score.movements.partition_point(|m| m.from <= note.time).max(1) - 1;
        for (side, level) in sides.into_iter().enumerate() {
            let sends = [(&mut desk.dry, 1.0), (&mut desk.hall, strip.hall), (&mut desk.echoes[year], strip.echo)];
            for (bus, share) in sends {
                if share > 0.0 && from < n {
                    let level = level * share as f32;
                    bus[side][from..].iter_mut().zip(&sound).for_each(|(x, s)| *x += level * s);
                }
            }
        }
    }
}

/// Wind through a band that moves: `band` gives centre and gain over time.
fn wind(seed: u64, n: usize, span: (f64, f64), band: impl Fn(f64) -> (f64, f64) + Sync) -> Stereo {
    [0, 1].map(|side| {
        let mut noise = Noise::new(seed + side);
        let mut filters = [Filter::default(), Filter::default()];
        let mut out = vec![0.0; n];
        let range = (span.0 * RATE as f64) as usize..((span.1 * RATE as f64) as usize).min(n);
        for i in range {
            let (centre, gain) = band(i as f64 / RATE as f64);
            let once = filters[0].next(noise.next(), centre, 1.1).1;
            out[i] = (gain * filters[1].next(once, centre, 1.1).1) as f32;
        }
        out
    })
}

pub fn perform(score: &Score) -> Stereo {
    let (start, stop, end) = (score.timeline.start, score.timeline.stop, score.timeline.duration);
    let n = (end * RATE as f64).round() as usize;
    // The share of the calendar that has gone by, as film time.
    let at = |share: f64| lerp(start, score.timeline.rest, share);
    let build = Curve::new(&[(0.0, 0.0), (start, 0.12), (at(0.25), 0.3), (at(0.5), 0.52), (at(0.75), 0.78), (at(1.0), 1.0)]);
    let Ending { closing: [question, _], fall, title, fade, .. } = score.timeline.ending;

    let choir = || {
        let pad = Choir { tones: 4, centre: 56.0, reach: 25.0, detune: 7.0, width: 0.9 };
        // Dark at first; the light comes with the years. After the stop it stays far away.
        let open = |t: f64| {
            if t < stop + 1.0 { 240.0 * (3.3 * build.at(t)).exp2() } else { lerp(420.0, 1150.0, smooth(title - 0.4, title + 3.0, t)) }
        };
        pad.sing(&score.chords, end, open)
    };
    // High strings that come in with the third year, when there is hardly a pause left.
    let strings = || {
        let high = Choir { tones: 4, centre: 81.0, reach: 13.0, detune: 12.0, width: 1.0 };
        high.sing(&score.chords, end, |t| 1500.0 * (1.9 * build.at(t)).exp2())
    };
    let ground = || {
        let bass = Choir { tones: 1, centre: 37.0, reach: 13.0, detune: 2.5, width: 0.0 };
        bass.sing(&score.chords, end, |t| if t < stop + 1.0 { 90.0 + 230.0 * build.at(t) } else { 130.0 })
    };
    let clock = || {
        let mut desk = Desk::new(n, score);
        lay(score.frame.iter().filter(|note| note.instrument == Instrument::Tick), score, &mut desk);
        desk.dry
    };
    let ((pad, strings), (ground, clock)) = rayon::join(|| rayon::join(choir, strings), || rayon::join(ground, clock));
    let (before, after) = rayon::join(|| before(score, n, &build), || after(score, n));

    // Loudness of the sustained voices over time. They stop with everything else and return for the last lines.
    let alive = |t: f64| 1.0 - smooth(stop - 0.004, stop + 0.014, t);
    let epilogue =
        |t: f64| 0.55 * window(question - 1.4, question + 0.8, fall + 0.6, fall + 2.2, t) + 0.95 * window(title - 0.1, title + 2.2, end - 2.2, end - 0.2, t);
    // One long crescendo: nothing in it is ever suddenly louder than what came before.
    let swell = |t: f64| decibels(lerp(-9.0, 0.0, build.at(t)));
    let pad_level = |t: f64| decibels(-26.5) * (smooth(0.0, 3.5, t) * swell(t) * alive(t) + 0.5 * epilogue(t));
    let strings_level = |t: f64| decibels(-31.0) * smooth(at(0.375), stop, t).powi(2) * alive(t);
    let ground_level = |t: f64| decibels(-18.5) * (smooth(0.0, 4.0, t) * swell(t) * alive(t) + 0.42 * epilogue(t));

    let mut out = silence(n);
    add(&mut out, &pad, pad_level);
    add(&mut out, &strings, strings_level);
    add(&mut out, &ground, ground_level);
    add(&mut out, &before.0, |t| swell(t) * alive(t));
    // The stop cuts the instruments off. Only the far end of the hall goes on for a moment.
    add(&mut out, &before.1, |t| swell(t) * lerp(1.0, 0.2, smooth(stop - 0.004, stop + 0.09, t)));
    add(&mut out, &after, |_| 1.0);
    // The clock alone keeps its loudness. It is plain at first and drowns in what it measures.
    add(&mut out, &clock, |_| 1.0);
    // Picture and sound go out together.
    let mut whole = silence(n);
    add(&mut whole, &out, |t| 1.0 - smooth(fade, end - 0.05, t));
    whole
}

/// Everything up to the stop, as (dry sound and echoes, hall).
fn before(score: &Score, n: usize, build: &Curve) -> (Stereo, Stereo) {
    let stop = score.timeline.stop;
    let mut desk = Desk::new(n, score);
    lay(score.models.iter().chain(score.frame.iter().filter(|note| note.time < stop && note.instrument != Instrument::Tick)), score, &mut desk);

    // A chord of the coming year, played backwards into its first beat.
    for movement in &score.movements {
        let swell = reversed(score.chord_at(movement.from));
        let to = (movement.from * RATE as f64) as usize;
        for (side, sound) in swell.iter().enumerate() {
            let len = sound.len().min(to);
            let tail = &sound[sound.len() - len..];
            for (bus, share) in [(&mut desk.dry, 0.55f32), (&mut desk.hall, 0.25)] {
                bus[side][to - len..to].iter_mut().zip(tail).for_each(|(x, s)| *x += share * s);
            }
        }
    }
    // Wind rises with the last months.
    let rise = |t: f64| (stop - t) / 9.0;
    let wind = wind(71, n, (stop - 9.0, stop + 0.1), |t| (420.0 * (3.4 * (1.0 - rise(t))).exp2(), 0.13 * (-3.4 * rise(t)).exp()));
    add(&mut desk.dry, &wind, |_| 1.0);
    add(&mut desk.hall, &wind, |_| 0.3);

    let returns: Vec<Stereo> = score.movements.par_iter().zip(&desk.echoes).map(|(m, bus)| echo(bus, 1.0 / m.pulse as f64, 0.42)).collect();
    for repeat in &returns {
        add(&mut desk.dry, repeat, |_| 1.0);
        add(&mut desk.hall, repeat, |_| 0.35);
    }
    // A wide, empty space at first; it draws in as it fills.
    let (far, near) = rayon::join(|| hall(&desk.hall, 6.5, 5200.0), || hall(&desk.hall, 2.6, 8000.0));
    let mut room = silence(n);
    add(&mut room, &far, |t| lerp(1.15, 0.4, build.at(t)));
    add(&mut room, &near, |t| lerp(0.1, 0.55, build.at(t)));
    (desk.dry, room)
}

fn reversed(chord: &Chord) -> Stereo {
    let mut dry = silence((3.2 * RATE as f64) as usize);
    for (k, pitch) in chord.figure(5, 57).into_iter().enumerate() {
        let sound = play(&Note { time: 0.0, pitch, force: 0.55, instrument: Instrument::Piano }, k as u64);
        let angle = (0.2 + 0.15 * k as f64) * FRAC_PI_2;
        for (side, level) in [angle.cos(), angle.sin()].into_iter().enumerate() {
            dry[side].iter_mut().zip(&sound).for_each(|(x, s)| *x += 0.5 * level as f32 * s);
        }
    }
    let wet = hall(&dry, 4.0, 5000.0);
    add(&mut dry, &wet, |_| 0.9);
    dry.map(|side| {
        let m = side.len();
        side.into_iter().rev().enumerate().map(|(i, s)| s * smooth(0.0, 1.0, i as f64 / m as f64).powf(1.5) as f32).collect()
    })
}

/// The epilogue, with its own hall.
fn after(score: &Score, n: usize) -> Stereo {
    let mut desk = Desk::new(n, score);
    lay(score.frame.iter().filter(|note| note.time >= score.timeline.stop && note.instrument != Instrument::Tick), score, &mut desk);

    // The fall through the ring: air rushes past, and the ground sinks by more than an octave.
    let (from, to) = (score.timeline.ending.fall, score.timeline.ending.title);
    let rush = wind(97, n, (from - 0.2, to + 0.8), |t| {
        let u = (t - from) / (to - from);
        (180.0 * (3.6 * (PI * u.clamp(0.0, 1.0)).sin()).exp2(), 0.16 * window(from - 0.1, to - 0.55, to - 0.45, to + 0.6, t))
    });
    add(&mut desk.dry, &rush, |_| 1.0);
    add(&mut desk.hall, &rush, |_| 0.5);
    let mut phase = 0.0;
    for i in (from * RATE as f64) as usize..((to + 1.2) * RATE as f64) as usize {
        let t = i as f64 / RATE as f64;
        phase += TAU * hz(lerp(45.0, 26.0, smooth(from, to + 0.4, t))) / RATE as f64;
        let level = 0.14 * window(from, to - 0.6, to - 0.2, to + 1.1, t);
        let s = (level * (phase.sin() + 0.22 * (2.0 * phase).sin())) as f32;
        desk.dry[0][i] += s;
        desk.dry[1][i] += s;
    }
    let room = hall(&desk.hall, 6.0, 4600.0);
    add(&mut desk.dry, &room, |_| 0.95);
    desk.dry
}

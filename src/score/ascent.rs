//! Harmony that only rises. At every chord change each voice glides up to the next tone. A bell-shaped loudness
//! over pitch lets voices in at the bottom and out at the top, so the climb never ends: Shepard's staircase,
//! played by chords.

use std::ops::Range;

use rayon::prelude::*;

use super::instruments::{Filter, hz};
use super::{Chord, RATE, Stereo};
use crate::ease::smooth;

/// Pitch and loudness move slowly; they are worked out once per block.
const BLOCK: usize = 64;

pub struct Choir {
    /// How many chord tones are sung: 1 is the root alone.
    pub tones: usize,
    /// Loudest pitch, and the distance at which a voice has faded out, in semitones.
    pub centre: f64,
    pub reach: f64,
    /// Detuning of the outer strings, in cents, and how far they stand apart.
    pub detune: f64,
    pub width: f64,
}

/// A sawtooth without the corner that would alias (PolyBLEP).
fn saw(phase: f64, step: f64) -> f64 {
    let naive = 2.0 * phase - 1.0;
    if phase < step {
        let t = phase / step;
        naive - (t + t - t * t - 1.0)
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        naive - (t * t + t + t + 1.0)
    } else {
        naive
    }
}

/// The pitches of `tones` voices at each chord, every one at or above the one before.
fn climb(chords: &[Chord], tones: usize) -> Vec<Vec<f64>> {
    let sorted = |chord: &Chord| {
        let mut set = chord.tones[..tones].to_vec();
        set.sort_unstable();
        set
    };
    let mut voices: Vec<Vec<f64>> = sorted(&chords[0]).iter().map(|&p| vec![f64::from(p)]).collect();
    for chord in &chords[1..] {
        let next = sorted(chord);
        let now: Vec<i32> = voices.iter().map(|v| v[v.len() - 1] as i32).collect();
        // Of all ways to hand the tones round without crossing, take the one with the smallest largest step.
        let rises = |shift: usize| -> Vec<i32> { (0..tones).map(|i| (next[(i + shift) % tones] - now[i]).rem_euclid(12)).collect() };
        let best = (0..tones).map(rises).filter(|r| r.iter().sum::<i32>() > 0).min_by_key(|r| (r.iter().max().copied(), r.iter().sum::<i32>()));
        for (voice, rise) in voices.iter_mut().zip(best.unwrap_or_else(|| vec![12; tones])) {
            voice.push(voice[voice.len() - 1] + f64::from(rise));
        }
    }
    voices
}

/// Adds up the parts of all seats, in parallel but always in the same order, so that every run rounds alike.
fn together(seats: Range<usize>, part: &(impl Fn(usize) -> Option<Stereo> + Sync)) -> Option<Stereo> {
    if seats.len() == 1 {
        return part(seats.start);
    }
    let middle = seats.start + seats.len() / 2;
    match rayon::join(|| together(seats.start..middle, part), || together(middle..seats.end, part)) {
        (Some(mut sum), Some(more)) => {
            for (into, from) in sum.iter_mut().zip(&more) {
                into.iter_mut().zip(from).for_each(|(x, y)| *x += y);
            }
            Some(sum)
        }
        (left, right) => left.or(right),
    }
}

impl Choir {
    /// Sings from 0 to `seconds`. `cutoff` is the brightness over time, in hertz.
    pub fn sing(&self, chords: &[Chord], seconds: f64, cutoff: impl Fn(f64) -> f64 + Sync) -> Stereo {
        let blocks = (seconds * RATE as f64) as usize / BLOCK;
        let block_time = |b: usize| (b * BLOCK) as f64 / RATE as f64;
        let voices: Vec<Vec<f64>> = climb(chords, self.tones)
            .into_iter()
            .flat_map(|voice| (-6..=9).map(move |octave| voice.iter().map(|p| p + 12.0 * f64::from(octave)).collect()))
            .collect();
        let part = |seat: usize| {
            let voice = &voices[seat];
            if voice.iter().all(|p| (p - self.centre).abs() >= self.reach) {
                return None;
            }
            let mut sides = [vec![0.0f32; blocks * BLOCK], vec![0.0f32; blocks * BLOCK]];
            let strings = [(-1.0, 0.0), (0.0, 0.5), (1.0, 1.0)].map(|(cents, place)| {
                let place: f64 = 0.5 + self.width * (place - 0.5) * if seat.is_multiple_of(2) { 1.0 } else { -1.0 };
                let angle = place * std::f64::consts::FRAC_PI_2;
                ((cents * self.detune / 1200.0).exp2(), angle.cos(), angle.sin())
            });
            let mut phases = [0.13, 0.47, 0.81].map(|p: f64| (p + 0.382 * seat as f64).fract());
            let (mut chord, mut was) = (0, 0.0);
            for b in 0..blocks {
                let t = block_time(b);
                while chord + 1 < chords.len() && t >= chords[chord + 1].from - 0.3 {
                    chord += 1;
                }
                let glide = if chord == 0 { 1.0 } else { smooth(chords[chord].from - 0.3, chords[chord].from + 0.35, t) };
                let pitch = voice[chord.saturating_sub(1)] + (voice[chord] - voice[chord.saturating_sub(1)]) * glide;
                let u = ((pitch - self.centre) / self.reach).clamp(-1.0, 1.0);
                let sway = 0.86 + 0.14 * (0.61 * t + 2.4 * seat as f64).sin();
                let gain = (std::f64::consts::FRAC_PI_2 * u).cos().powi(2) * sway;
                if gain > 0.0 || was > 0.0 {
                    let step = hz(pitch) / RATE as f64;
                    for i in 0..BLOCK {
                        let level = was + (gain - was) * i as f64 / BLOCK as f64;
                        for (phase, (ratio, left, right)) in phases.iter_mut().zip(&strings) {
                            let s = level * saw(*phase, step * ratio);
                            sides[0][b * BLOCK + i] += (s * left) as f32;
                            sides[1][b * BLOCK + i] += (s * right) as f32;
                            *phase = (*phase + step * ratio).fract();
                        }
                    }
                }
                was = gain;
            }
            Some(sides)
        };
        let mut out = together(0..voices.len(), &part).expect("some voice is in reach");
        out.par_iter_mut().for_each(|side| {
            let mut poles = [Filter::default(), Filter::default()];
            for (b, block) in side.chunks_mut(BLOCK).enumerate() {
                let hz = cutoff(block_time(b));
                for sample in block {
                    let once = poles[0].next(f64::from(*sample), hz, 0.54).0;
                    *sample = poles[1].next(once, hz, 1.1).0 as f32;
                }
            }
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::fixture;
    use crate::score::Score;
    use crate::timeline::Timeline;

    #[test]
    fn no_voice_ever_falls() {
        let data = fixture();
        let timeline = Timeline::new(&data);
        let score = Score::compose(&data, &timeline);
        for tones in 1..=5 {
            for voice in climb(&score.chords, tones) {
                assert!(voice.is_sorted(), "{voice:?}");
            }
        }
    }
}

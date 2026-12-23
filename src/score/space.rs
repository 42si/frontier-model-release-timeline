//! The room around the instruments: a hall, and echoes that return at the pulse of the year.

use std::f64::consts::TAU;

use super::instruments::Filter;
use super::{RATE, Stereo};

const LINES: usize = 16;
/// Prime lengths in samples, 30 to 98 ms between reflections, dealt so that both sides travel equally far.
const LENGTHS: [usize; LINES] = [1433, 1601, 2053, 1867, 2251, 2399, 2797, 2617, 3023, 3203, 3671, 3433, 3907, 4139, 4691, 4421];
const RING: usize = 8192;
/// Small, dense reflections ahead of the network, for each side.
const DIFFUSERS: [[usize; 4]; 2] = [[142, 379, 107, 277], [149, 383, 113, 283]];

struct Allpass {
    line: Vec<f32>,
    at: usize,
}

impl Allpass {
    fn next(&mut self, x: f32) -> f32 {
        let held = self.line[self.at];
        let into = x - 0.68 * held;
        self.line[self.at] = into;
        self.at = (self.at + 1) % self.line.len();
        held + 0.68 * into
    }
}

/// Every line feeds every other with equal energy.
fn hadamard(v: &mut [f32; LINES]) {
    let mut half = LINES / 2;
    while half > 0 {
        for pair in v.chunks_exact_mut(2 * half) {
            let (a, b) = pair.split_at_mut(half);
            for (x, y) in a.iter_mut().zip(b) {
                (*x, *y) = (*x + *y, *x - *y);
            }
        }
        half /= 2;
    }
    v.iter_mut().for_each(|x| *x *= 0.25);
}

/// A feedback delay network. `seconds` is the time in which it fades by 60 dB, `shade` the frequency in hertz
/// above which it fades faster.
pub fn hall(input: &Stereo, seconds: f64, shade: f64) -> Stereo {
    let n = input[0].len();
    let mut rings = vec![[0.0f32; LINES]; RING];
    let mut diffusers = DIFFUSERS.map(|side| side.map(|len| Allpass { line: vec![0.0; len], at: 0 }));
    let mut rumble = [Filter::default(), Filter::default()];
    let predelay = RATE / 45;
    let keep = LENGTHS.map(|d| 10f64.powf(-3.0 * d as f64 / (RATE as f64 * seconds)) as f32);
    let soak = (1.0 - (-TAU * shade / RATE as f64).exp()) as f32;
    let mut soft = [0.0f32; LINES];
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    // The lines drift by a few samples, each at its own speed, so that no frequency rings.
    let drift = |i: usize, t: f64| 9.0 + 7.0 * (TAU * (0.23 + 0.061 * i as f64) * t + 1.7 * i as f64).sin();
    const BLOCK: usize = 32;
    let mut reach = std::array::from_fn::<f64, LINES, _>(|i| drift(i, 0.0));
    for start in (0..n).step_by(BLOCK) {
        let next = std::array::from_fn::<f64, LINES, _>(|i| drift(i, (start + BLOCK) as f64 / RATE as f64));
        for at in start..(start + BLOCK).min(n) {
            let u = (at - start) as f64 / BLOCK as f64;
            let mut v = [0.0f32; LINES];
            for i in 0..LINES {
                let delay = LENGTHS[i] as f64 + reach[i] + (next[i] - reach[i]) * u;
                let (whole, part) = (delay as usize, delay.fract() as f32);
                let near = rings[(at + RING - whole) % RING][i];
                let far = rings[(at + RING - whole - 1) % RING][i];
                let x = near + (far - near) * part;
                soft[i] += soak * (x - soft[i]);
                v[i] = keep[i] * soft[i];
                // Even lines are heard on the left, odd ones on the right.
                out[i % 2][at] += if i / 2 % 2 == 0 { v[i] } else { -v[i] };
            }
            hadamard(&mut v);
            for side in 0..2 {
                let dry = if at >= predelay { f64::from(input[side][at - predelay]) } else { 0.0 };
                let body = (dry - rumble[side].next(dry, 170.0, 0.7).0) as f32;
                let spread = diffusers[side].iter_mut().fold(body, |x, d| d.next(x));
                for i in (side..LINES).step_by(2) {
                    v[i] += 0.5 * spread;
                }
            }
            rings[at % RING] = v;
        }
        reach = next;
    }
    out.iter_mut().flatten().for_each(|s| *s *= 0.5);
    out
}

/// Repeats every `interval` seconds, crossing sides and losing its edges each time.
pub fn echo(input: &Stereo, interval: f64, feedback: f64) -> Stereo {
    let n = input[0].len();
    let delay = (interval * RATE as f64).round() as usize;
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut tone = [(); 2].map(|()| (Filter::default(), Filter::default()));
    for at in delay..n {
        for side in 0..2 {
            let back = f64::from(input[side][at - delay]) + feedback * f64::from(out[1 - side][at - delay]);
            let (high, low) = &mut tone[side];
            let soft = high.next(back, 3200.0, 0.6).0;
            out[side][at] = (soft - low.next(soft, 240.0, 0.6).0) as f32;
        }
    }
    out
}

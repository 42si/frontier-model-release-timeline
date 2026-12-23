//! Lens glare: every bright point spreads a little light over the frame, less with distance.
//! Built from a pyramid of half-size images, so that a wide spread costs no more than a narrow one.

use rayon::prelude::*;

use super::light::Light;

/// Share of the light that each level spreads, from the finest (half size) to the coarsest.
const SPREAD: [f32; 7] = [0.040, 0.034, 0.027, 0.021, 0.016, 0.012, 0.009];

struct Level {
    width: usize,
    height: usize,
    data: Vec<f32>,
}

/// Scratch images, kept between frames.
pub struct Bloom {
    levels: [Vec<Level>; 3],
}

impl Bloom {
    pub fn new(width: usize, height: usize) -> Self {
        let pyramid = || {
            let (mut w, mut h) = (width, height);
            SPREAD
                .iter()
                .map(|_| {
                    (w, h) = (w.div_ceil(2).max(2), h.div_ceil(2).max(2));
                    Level { width: w, height: h, data: vec![0.0; w * h] }
                })
                .collect()
        };
        Self { levels: std::array::from_fn(|_| pyramid()) }
    }

    pub fn apply(&mut self, light: &mut Light) {
        let (width, height, stride) = (light.width, light.height, light.stride);
        self.levels.par_iter_mut().zip(&mut light.planes).for_each(|(levels, plane)| {
            for i in 0..levels.len() {
                let (finer, rest) = levels.split_at_mut(i);
                match finer.last() {
                    None => halve(plane, width, height, stride, &mut rest[0]),
                    Some(from) => halve(&from.data, from.width, from.height, from.width, &mut rest[0]),
                }
            }
            for i in (0..levels.len()).rev() {
                levels[i].data.iter_mut().for_each(|v| *v *= SPREAD[i]);
                let (finer, rest) = levels.split_at_mut(i + 1);
                if let Some(coarser) = rest.first() {
                    let to = &mut finer[i];
                    double_onto(coarser, &mut to.data, to.width, to.height, to.width);
                }
            }
            double_onto(&levels[0], plane, width, height, stride);
        });
    }
}

/// Halves an image with a 1-3-3-1 filter in both directions.
fn halve(from: &[f32], width: usize, height: usize, stride: usize, to: &mut Level) {
    let mut rows = vec![0.0f32; width + 3];
    for (y, out) in to.data.chunks_exact_mut(to.width).enumerate() {
        let line = |k: isize| {
            let y = (2 * y as isize + k).clamp(0, height as isize - 1) as usize;
            &from[y * stride..y * stride + width]
        };
        let (a, b, c, d) = (line(-1), line(0), line(1), line(2));
        for ((((sum, a), b), c), d) in rows[1..=width].iter_mut().zip(a).zip(b).zip(c).zip(d) {
            *sum = (a + d) + 3.0 * (b + c);
        }
        rows[0] = rows[1];
        rows[width + 1] = rows[width];
        rows[width + 2] = rows[width];
        for (out, w) in out.iter_mut().zip(rows.windows(4).step_by(2)) {
            *out = ((w[0] + w[3]) + 3.0 * (w[1] + w[2])) * (1.0 / 64.0);
        }
    }
}

/// Adds an image, enlarged twice with linear interpolation.
fn double_onto(from: &Level, to: &mut [f32], width: usize, height: usize, stride: usize) {
    let mut row = vec![0.0f32; from.width + 2];
    let mut wide = vec![0.0f32; 2 * from.width];
    for (y, out) in to.chunks_exact_mut(stride).take(height).enumerate() {
        let near = y / 2;
        let far = if y % 2 == 0 { near.saturating_sub(1) } else { (near + 1).min(from.height - 1) };
        let line = |y: usize| &from.data[y * from.width..(y + 1) * from.width];
        for ((v, a), b) in row[1..=from.width].iter_mut().zip(line(near)).zip(line(far)) {
            *v = 0.75 * a + 0.25 * b;
        }
        row[0] = row[1];
        row[from.width + 1] = row[from.width];
        for (pair, w) in wide.as_chunks_mut::<2>().0.iter_mut().zip(row.windows(3)) {
            pair[0] = 0.25 * w[0] + 0.75 * w[1];
            pair[1] = 0.75 * w[1] + 0.25 * w[2];
        }
        for (out, v) in out[..width].iter_mut().zip(&wide) {
            *out += v;
        }
    }
}

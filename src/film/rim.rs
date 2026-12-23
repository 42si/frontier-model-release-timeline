//! The horizon itself. Every release feeds light into the rim at its date; the light spreads
//! along the calendar, so the rim is dim where releases were rare and white-hot where they crowd.

use std::f32::consts::{PI, TAU};
use std::ops::Range;

use super::camera::View;
use super::lanes::Lanes;
use super::light::{Light, Rgb, add, mix, scale};

/// A release that has already erupted.
#[derive(Clone, Copy, Debug)]
pub struct Ember {
    pub day: f64,
    /// Seconds of film since the eruption.
    pub age: f32,
    pub color: Rgb,
}

/// Light along the rim, tabulated over the angles that the frame can see. The glow spreads
/// sideways as it rises, so it is kept at three heights, each softer than the one below.
pub struct Rim {
    /// Per row: the thin line (RGB, unused), the low glow (RGB, unused).
    low: Vec<[f32; 8]>,
    /// Per row: the middle glow (RGB, reach), the high glow (RGB, unused).
    high: Vec<[f32; 8]>,
    widest: f32,
    line_width: f32,
    heights: [f32; 3],
}

const ROWS: usize = 4096;
/// Seconds for a new release's light to spread out along the calendar.
const SPREAD: f32 = 2.2;

impl Rim {
    /// `dawn` is the strength of the light behind the horizon before the calendar starts.
    pub fn new(view: &View, embers: &[Ember], light: &Light, time: f32, dawn: f32) -> Self {
        let widest = (view.widest_angle(light.width as f32, light.height as f32) * 1.02).min(PI);
        let step = 2.0 * widest / (ROWS - 1) as f32;
        let days_per_radian = view.lap_days as f32 / TAU;
        let mut density = vec![0.0f32; ROWS];
        let mut line = vec![[0.0f32; 3]; ROWS];
        let mut air = vec![[0.0f32; 3]; ROWS];

        // Calls `f` with every row of `rows` within `reach` of `angle`, and how far it is from there.
        let near = |angle: f32, reach: f32, rows: Range<usize>, f: &mut dyn FnMut(usize, f32)| {
            let centre = (angle + widest) / step;
            let half = reach / step;
            let from = ((centre - half).ceil().max(0.0) as usize).max(rows.start);
            let to = (((centre + half).floor() + 1.0).max(0.0) as usize).min(rows.end);
            for row in from..to {
                f(row, (row as f32 - centre) * step);
            }
        };
        // Light runs on where the ring closes.
        let around = |angle: f32, reach: f32, f: &mut dyn FnMut(usize, f32)| {
            for lap in [-TAU, 0.0, TAU] {
                near(angle + lap, reach, 0..ROWS, f);
            }
        };

        let r = view.radius;
        let px = view.unit * view.zoom;
        for ember in embers {
            let angle = view.angle_of(ember.day);
            let settled = 1.0 - (-ember.age / SPREAD).exp();
            let sigma_days = 2.5 + 14.0 * settled;
            let sigma = sigma_days / days_per_radian;
            // Models per 30 days, so that 1 is one model a month.
            let peak = 30.0 / (sigma_days * TAU.sqrt()) * (1.0 - (-ember.age / 0.15).exp());
            // The calendar does not run on: twelve o'clock parts today from the first January.
            let back = (ember.day - view.day) as f32 / days_per_radian;
            for (angle, side) in [(back, 0..ROWS / 2), (back + TAU, ROWS / 2..ROWS)] {
                near(angle, 3.2 * sigma, side, &mut |row, a| density[row] += peak * (-0.5 * (a / sigma).powi(2)).exp());
            }

            if ember.age < 2.5 {
                // The flash at the foot of the beam, and two ripples running away along the rim.
                let flash = (-ember.age / 0.15).exp();
                let warm = mix(ember.color, [1.0, 0.72, 0.42], 0.30);
                let foot = (30.0 + 70.0 * (1.0 - flash)) * px / r;
                let glow = scale(warm, 0.85 * flash + 0.15 * (-ember.age / 0.8).exp());
                around(angle, 3.5 * foot, &mut |row, a| {
                    let f = (-0.5 * (a / foot).powi(2)).exp();
                    air[row] = add(air[row], scale(glow, f));
                    line[row] = add(line[row], scale(glow, 6.0 * f));
                });
                let travelled = 760.0 * ember.age * px / r;
                let width = (9.0 + 26.0 * ember.age) * px / r;
                let ripple = scale(warm, 2.4 * (-ember.age / 0.42).exp());
                for side in [-1.0, 1.0] {
                    around(angle + side * travelled, 3.0 * width, &mut |row, a| {
                        line[row] = add(line[row], scale(ripple, (-0.5 * (a / width).powi(2)).exp()));
                    });
                }
            }
        }

        let now_width = 3.0 * px / r;
        let mut reach = vec![1.0f32; ROWS];
        for row in 0..ROWS {
            let angle = row as f32 * step - widest;
            let ahead = angle * r / px;
            // The past reaches from now anticlockwise to the first day of the calendar.
            let days_ago = if angle <= 0.0 { -angle * days_per_radian } else { view.lap_days as f32 - angle * days_per_radian };
            let day = view.day as f32 - days_ago;
            let turn = day / view.lap_days as f32;
            let begun = (day * r / (px * days_per_radian) + 0.5).clamp(0.0, 1.0);
            let past = begun * if angle > 0.0 { 1.0 } else { (0.5 - ahead).clamp(0.0, 1.0) };
            let heat = Heat::of(density[row]);
            let shimmer = 1.0 + 0.10 * view.whole * streamers(turn, time);

            let mut l = scale(heat.line, heat.power * shimmer * past * 1.7);
            let mut a = scale(heat.air, heat.power * shimmer * past * 0.24);
            // The unlit rim is just visible: the rest of the calendar, still to come.
            l = add(l, [0.020, 0.024, 0.032]);
            // Dawn: before the first day, light gathers behind the horizon where the calendar will start.
            let gathered = dawn * (-0.5 * (ahead / 360.0).powi(2)).exp();
            l = add(l, scale([0.75, 0.88, 1.0], 1.7 * gathered));
            a = add(a, scale([0.16, 0.34, 0.80], 0.42 * gathered));
            // Now: a bead of light at the top, the brightest steady thing in the frame.
            let bead = (-0.5 * (angle / now_width).powi(2)).exp();
            let halo = (-ahead.abs() / 80.0).exp();
            l = add(l, scale([1.0, 0.97, 0.92], 6.0 * bead + 0.6 * halo));
            a = add(a, scale([0.42, 0.62, 1.0], 0.12 * halo));

            line[row] = add(line[row], l);
            air[row] = add(air[row], a);
            reach[row] = 1.0 + 0.26 * view.whole * streamers(turn + 0.37, time * 0.6);
        }

        let tall = view.tallest / (228.0 * px);
        let closed = widest >= PI;
        let rows_per_px = 1.0 / (r * step);
        let soften = |sigma: f32| blurred(&air, sigma * px * tall * rows_per_px, closed);
        let (middle, top) = (soften(22.0), soften(95.0));
        Self {
            low: line.iter().zip(&air).map(|(l, a)| [l[0], l[1], l[2], 0.0, a[0], a[1], a[2], 0.0]).collect(),
            high: middle.iter().zip(&top).zip(&reach).map(|((m, t), &reach)| [m[0], m[1], m[2], reach, t[0], t[1], t[2], 0.0]).collect(),
            widest,
            line_width: (0.85 * px * tall.powf(0.35)).max(0.55),
            heights: [6.0, 32.0, 150.0].map(|h| h * px * tall.powf(0.7)),
        }
    }

    pub fn shade<L: Lanes>(&self, view: &View, light: &mut Light) {
        let splat = L::splat;
        let px = view.unit * view.zoom;
        let (radius, cx) = (splat(view.radius), view.cx - 0.5);
        let per_radian = splat((ROWS - 1) as f32 / (2.0 * self.widest));
        let (widest, last) = (splat(self.widest), splat((ROWS - 1) as f32));
        let sharp = splat(-0.5 / (self.line_width * self.line_width));
        let [near, mid, far] = self.heights;
        let (k_near, k_mid, k_far) = (splat(-1.0 / near), splat(-1.0 / mid), splat(-1.0 / far));
        // Beyond these the light is less than a tenth of the smallest step of an 8-bit picture.
        let (inside, outside) = (-48.0 * px, far * 14.0);
        let k_inside = splat(1.0 / (4.5 * px));
        let (zero, one) = (splat(0.0), splat(1.0));

        for y in 0..light.height {
            let dy = view.cy - (y as f32 + 0.5);
            let dy2 = splat(dy * dy);
            let [red, green, blue] = light.row(y);
            for x in (0..red.len()).step_by(L::COUNT) {
                let dx = L::ramp(x as f32 - cx);
                let d = (dx * dx + dy2).sqrt() - radius;
                if d.largest() < inside || d.smallest() > outside {
                    continue;
                }
                let at = ((dx.atan2(splat(dy)) + widest) * per_radian).max(zero).min(last);
                let [lr, lg, lb, _, nr, ng, nb, _] = L::sample(&self.low, at);
                let [mr, mg, mb, reach, hr, hg, hb, _] = L::sample(&self.high, at);
                let above = d.max(zero);
                let line = (d * d * sharp).exp() + d.if_positive(zero, (d * k_inside).exp() * splat(0.040));
                let soft = one / reach;
                let near = d.if_positive(splat(0.60) * (above * k_near).exp(), zero);
                let middle = d.if_positive(splat(0.30) * (above * k_mid * soft).exp(), zero);
                let high = d.if_positive(splat(0.12) * (above * k_far * soft).exp(), zero);
                for (plane, l, n, m, h) in [(&mut *red, lr, nr, mr, hr), (&mut *green, lg, ng, mg, hg), (&mut *blue, lb, nb, mb, hb)] {
                    (L::load(&plane[x..]) + l * line + n * near + m * middle + h * high).store(&mut plane[x..]);
                }
            }
        }
    }
}

/// Three box passes: close to a Gaussian, at a cost that does not depend on its width.
fn blurred(rows: &[Rgb], sigma: f32, closed: bool) -> Vec<Rgb> {
    let n = rows.len();
    let half = ((sigma * 2.0 - 1.0) * 0.5).round().clamp(0.0, (n / 2 - 1) as f32) as usize;
    let mut out = rows.to_vec();
    if half == 0 {
        return out;
    }
    let share = 1.0 / (2 * half + 1) as f64;
    let mut sums = vec![[0.0f64; 3]; n + 2 * half + 1];
    for _ in 0..3 {
        for i in 0..n + 2 * half {
            // Beyond the ends: once round the ring if it is closed, otherwise more of the same.
            let from = if closed { (i + n - half) % n } else { i.saturating_sub(half).min(n - 1) };
            sums[i + 1] = std::array::from_fn(|k| sums[i][k] + f64::from(out[from][k]));
        }
        for (i, row) in out.iter_mut().enumerate() {
            *row = std::array::from_fn(|k| ((sums[i + 2 * half + 1][k] - sums[i][k]) * share) as f32);
        }
    }
    out
}

/// How the rim glows at a local pace of releases.
struct Heat {
    /// Models per 30 days.
    pace: f32,
    /// The rim itself: blue, then white-hot, then gold.
    line: Rgb,
    /// The air above it, like a sky from before dawn to sunrise.
    air: Rgb,
    power: f32,
}

impl Heat {
    const STEPS: [Heat; 6] = [
        Heat { pace: 0.0, line: [0.16, 0.34, 0.95], air: [0.05, 0.17, 0.70], power: 0.18 },
        Heat { pace: 1.0, line: [0.34, 0.55, 1.00], air: [0.12, 0.28, 1.00], power: 0.50 },
        Heat { pace: 2.2, line: [0.70, 0.74, 1.00], air: [0.36, 0.30, 0.95], power: 0.85 },
        Heat { pace: 3.4, line: [1.00, 0.88, 0.90], air: [0.80, 0.34, 0.60], power: 1.35 },
        Heat { pace: 5.2, line: [1.00, 0.82, 0.62], air: [1.00, 0.46, 0.22], power: 2.40 },
        Heat { pace: 9.0, line: [1.00, 0.78, 0.50], air: [1.00, 0.56, 0.24], power: 4.00 },
    ];

    fn of(pace: f32) -> Heat {
        let i = Self::STEPS.iter().rposition(|s| s.pace <= pace).unwrap_or(0).min(Self::STEPS.len() - 2);
        let (a, b) = (&Self::STEPS[i], &Self::STEPS[i + 1]);
        let u = ((pace - a.pace) / (b.pace - a.pace)).clamp(0.0, 1.0);
        Heat { pace, line: mix(a.line, b.line, u), air: mix(a.air, b.air, u), power: a.power + (b.power - a.power) * u }
    }
}

/// Slow, uneven variation around the ring, roughly between -1 and 1. Whole numbers of waves per
/// lap close it without a seam.
fn streamers(turn: f32, time: f32) -> f32 {
    const WAVES: [(f32, f32, f32); 5] = [(24.0, 0.17, 5.0), (37.0, 0.31, 0.3), (64.0, -0.23, 2.1), (113.0, 0.47, 4.4), (201.0, -0.61, 1.2)];
    WAVES.iter().map(|&(waves, rate, phase)| (turn * TAU * waves + time * rate + phase).sin()).sum::<f32>() * 0.36
}

//! Where the ring sits in the frame at each moment: one unbroken move from a flat horizon back to
//! the whole circle, and at the very end forward again, into the dark.

use std::f64::consts::TAU;

use crate::ease::{Curve, smooth, smoother};
use crate::timeline::Timeline;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Landscape,
    Portrait,
}

/// Lengths below are pixels of a frame whose short side is 1080.
struct Framing {
    /// Ring radius and the height of its top, against seconds of calendar.
    radius: &'static [(f64, f64)],
    top: &'static [(f64, f64)],
    /// Height of the tallest beam once the whole ring is in view.
    tallest: f64,
    centre: (f64, f64),
}

const LANDSCAPE: Framing = Framing {
    radius: &[
        (-4.0, 5600.0),
        (0.0, 4300.0),
        (12.0, 3300.0),
        (24.0, 2150.0),
        (30.0, 1480.0),
        (36.0, 900.0),
        (41.0, 560.0),
        (45.0, 392.0),
        (48.0, 322.0),
        (54.0, 300.0),
    ],
    top: &[(-4.0, 600.0), (0.0, 520.0), (12.0, 476.0), (24.0, 452.0), (30.0, 430.0), (36.0, 388.0), (42.0, 326.0), (48.0, 288.0), (54.0, 283.0)],
    tallest: 228.0,
    centre: (960.0, 540.0),
};

const PORTRAIT: Framing = Framing {
    radius: &[
        (-4.0, 4400.0),
        (0.0, 3300.0),
        (12.0, 2500.0),
        (24.0, 1700.0),
        (30.0, 1220.0),
        (36.0, 800.0),
        (41.0, 540.0),
        (45.0, 392.0),
        (48.0, 332.0),
        (54.0, 316.0),
    ],
    top: &[(-4.0, 850.0), (0.0, 768.0), (12.0, 716.0), (24.0, 684.0), (30.0, 652.0), (36.0, 604.0), (42.0, 542.0), (48.0, 501.0), (54.0, 495.0)],
    tallest: 222.0,
    centre: (540.0, 960.0),
};

pub struct Camera {
    log_radius: Curve,
    top: Curve,
    tallest: f64,
    final_radius: f64,
    centre: (f64, f64),
    scale: f64,
    start: f64,
}

/// The ring in frame pixels at one instant.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    /// Pixels per pixel of the 1080 design: the scale of type.
    pub unit: f32,
    /// Extra magnification of the light while the camera falls in; 1 before that.
    pub zoom: f32,
    /// Height of a beam at the top of the scale.
    pub tallest: f32,
    /// 0 while the horizon looks flat, 1 once the ring is seen whole.
    pub whole: f32,
    /// Calendar day at twelve o'clock.
    pub day: f64,
    pub px_per_day: f32,
    pub lap_days: f64,
    /// Rotation of the ring during the shutter, in pixels at the rim.
    pub smear: f32,
}

impl Camera {
    pub fn new(shape: Shape, short_side: usize, timeline: &Timeline) -> Self {
        let framing = match shape {
            Shape::Landscape => &LANDSCAPE,
            Shape::Portrait => &PORTRAIT,
        };
        // Key times are written for a four-year film; other lengths stretch the same move.
        let stretch = (timeline.rest - timeline.start) / 48.0;
        let timed = |points: &[(f64, f64)], f: fn(f64) -> f64| {
            Curve::new(&points.iter().map(|&(t, v)| (if t > 0.0 { t * stretch } else { t }, f(v))).collect::<Vec<_>>())
        };
        Self {
            log_radius: timed(framing.radius, f64::ln),
            top: timed(framing.top, |v| v),
            tallest: framing.tallest,
            final_radius: framing.radius.last().expect("keyed").1,
            centre: framing.centre,
            scale: short_side as f64 / 1080.0,
            start: timeline.start,
        }
    }

    pub fn at(&self, time: f64, shutter: f64, timeline: &Timeline) -> View {
        let t = time - self.start;
        let radius = self.log_radius.at(t).exp();
        let ending = &timeline.ending;
        // The last move: a slow approach that turns into a fall through the middle of the ring.
        let fall = smoother(ending.fall, ending.fall + 2.6, time);
        let zoom = (0.05 * smooth(ending.years, ending.fall + 1.0, time) + 2.75 * fall * fall).exp();
        let top = self.top.at(t);
        let cy = top + radius + (self.centre.1 - top - radius) * smooth(ending.fall - 1.5, ending.fall + 1.2, time);
        let px_per_day = radius * zoom * TAU / timeline.lap_days;
        let turning = if timeline.is_turning(time) { timeline.days_per_second } else { 0.0 };
        View {
            cx: (self.centre.0 * self.scale) as f32,
            cy: (cy * self.scale) as f32,
            radius: (radius * zoom * self.scale) as f32,
            unit: self.scale as f32,
            zoom: zoom as f32,
            tallest: (self.tallest * (radius / self.final_radius).powf(0.33) * zoom * self.scale) as f32,
            whole: (1.0 - smoother(420.0, 1500.0, radius)) as f32,
            day: timeline.day_at(time),
            px_per_day: (px_per_day * self.scale) as f32,
            lap_days: timeline.lap_days,
            smear: (turning * shutter * px_per_day * self.scale) as f32,
        }
    }
}

impl View {
    /// Clockwise angle from twelve o'clock of a day, between -π and π.
    pub fn angle_of(&self, day: f64) -> f32 {
        let turn = ((day - self.day) / self.lap_days + 0.5).rem_euclid(1.0) - 0.5;
        (turn * TAU) as f32
    }

    /// A point `rise` pixels outside the rim at `angle`.
    pub fn point(&self, angle: f32, rise: f32) -> (f32, f32) {
        let (sin, cos) = angle.sin_cos();
        (self.cx + (self.radius + rise) * sin, self.cy - (self.radius + rise) * cos)
    }

    /// No pixel of the frame lies further than this from twelve o'clock, seen from the centre.
    pub fn widest_angle(&self, width: f32, height: f32) -> f32 {
        let half = self.cx.max(width - self.cx);
        if self.cy > height { half.atan2(self.cy - height) } else { std::f32::consts::PI }
    }

    pub fn top(&self) -> f32 {
        self.cy - self.radius
    }
}

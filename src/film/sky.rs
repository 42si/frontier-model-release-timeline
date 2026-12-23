//! Stars behind the ring. They drift slowly, and once the ring is small enough to be seen whole
//! its rim bends their light outwards, as a black hole would.

use super::camera::View;
use super::light::{Light, Rgb, scale};

struct Star {
    /// Position in units of the short side, from the middle of the frame.
    x: f32,
    y: f32,
    light: Rgb,
    size: f32,
    twinkle: (f32, f32),
}

pub struct Sky {
    stars: Vec<Star>,
}

const STARS: usize = 3200;

impl Sky {
    pub fn new() -> Self {
        let mut random = Random(0x5EED_0F57_A125);
        let stars = (0..STARS)
            .map(|_| {
                // Few bright stars, many faint ones.
                let rarity = random.next();
                let magnitude = 0.013 / (rarity + 0.008).powf(0.88);
                let warmth = random.next();
                let tint = if warmth < 0.55 {
                    [0.78, 0.87, 1.0]
                } else if warmth < 0.85 {
                    [1.0, 0.97, 0.92]
                } else {
                    [1.0, 0.82, 0.64]
                };
                let (mut x, mut y) = ((random.next() - 0.5) * 2.7, (random.next() - 0.5) * 2.7);
                if random.next() < 0.42 {
                    // A tilted band, denser towards its middle.
                    let off = (random.next() + random.next() + random.next() - 1.5) * 0.42;
                    let along = x;
                    (x, y) = (along * 0.88 - off * 0.47, along * 0.47 + off * 0.88 - 0.25);
                }
                Star {
                    x,
                    y,
                    light: scale(tint, magnitude),
                    size: 0.62 + 0.30 * random.next(),
                    twinkle: (random.next() * std::f32::consts::TAU, 0.7 + 2.2 * random.next()),
                }
            })
            .collect();
        Self { stars }
    }

    pub fn draw(&self, view: &View, light: &mut Light, time: f32, gain: f32) {
        let short = 1080.0 * view.unit;
        let (mx, my) = (light.width as f32 * 0.5, light.height as f32 * 0.5);
        // Drifts with the turning ring, only far slower.
        let (sin, cos) = (-0.0065 * time).sin_cos();
        // Far away: the pull-back hardly moves them, and the fall only half as fast as the ring.
        let zoom = (1.0 + 0.025 * (view.radius / (view.zoom * short)).min(4.0)) * view.zoom.sqrt();
        // Radius of the Einstein ring; the bending fades in with the pull-back.
        let bend = view.radius * (1.0 - (view.radius / (0.9 * short)).min(1.0)) * 0.75;
        for star in &self.stars {
            let (x, y) = ((star.x * cos - star.y * sin) * short * zoom, (star.x * sin + star.y * cos) * short * zoom);
            let (dx, dy) = (mx + x - view.cx, my + y - view.cy);
            let distance = dx.hypot(dy).max(1.0);
            let seen = 0.5 * (distance + (distance * distance + 4.0 * bend * bend).sqrt());
            if seen < view.radius + 2.0 {
                continue;
            }
            let (px, py) = (view.cx + dx / distance * seen, view.cy + dy / distance * seen);
            let twinkle = 1.0 + 0.22 * (star.twinkle.0 + star.twinkle.1 * time).sin();
            light.spot(px, py, star.size * view.unit.max(0.6), scale(star.light, gain * twinkle));
        }
    }
}

/// SplitMix64: the same sky on every machine.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}

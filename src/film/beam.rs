//! One release: a thin column of light standing on the rim at its date, as high as its score.

use super::camera::View;
use super::lanes::Lanes;
use super::light::{Light, Rgb, mix, scale};

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub angle: f32,
    /// Final height in pixels.
    pub height: f32,
    /// Scored models end in a bright point at their score. The others dissolve: their height means nothing.
    pub scored: bool,
    pub color: Rgb,
    /// Seconds since the eruption.
    pub age: f32,
    /// Steady brightness, 1 for a fresh beam.
    pub gain: f32,
}

const WHITE: Rgb = [1.0, 0.985, 0.96];

impl Beam {
    pub fn draw<L: Lanes>(&self, view: &View, light: &mut Light) {
        let px = view.unit * view.zoom;
        let thick = px * (view.tallest / (228.0 * px)).powf(0.4);
        let burst = (-self.age / 0.10).exp();
        let glow = (-self.age / 0.75).exp();
        let grown = 1.0 - (-self.age / 0.075).exp();
        let height = (self.height * grown).max(0.5);

        let core = (0.95 + 1.5 * burst) * thick;
        let sigma = (core * core + view.smear * view.smear / 12.0).sqrt();
        let halo = 4.2 * thick;
        let wide = 15.0 * thick;
        let hot = mix(self.color, WHITE, (0.32 + 0.6 * glow + 0.5 * burst).min(1.0));
        let core_light = scale(hot, (1.7 * self.gain + 24.0 * burst + 3.4 * glow) * core / sigma);
        let halo_light = scale(self.color, 0.20 * self.gain + 2.2 * burst + 0.55 * glow);
        let wide_light = scale(self.color, 0.030 * self.gain + 0.55 * burst + 0.085 * glow);
        // Without a score there is no height to mark: the eruption just reaches further and dissolves.
        let (plume, height) = if self.scored { (0.55 * burst, height) } else { (0.0, height * (1.0 + 1.1 * burst)) };
        let mirror = 0.10 * self.gain + 0.45 * burst + 0.22 * glow;
        let mirror_depth = (8.0 + 20.0 * glow) * px;

        let (sin, cos) = self.angle.sin_cos();
        let (bx, by) = view.point(self.angle, 0.0);
        let half = 2.9 * wide;
        let bottom = -4.5 * mirror_depth;
        let plume_reach = 260.0 * px;
        let top = height + if plume > 0.004 { plume_reach } else { 3.0 * thick };

        // Bounds of the tilted box.
        let corners = [(-half, bottom), (half, bottom), (-half, top), (half, top)].map(|(p, a)| (bx + p * cos + a * sin, by + p * sin - a * cos));
        let bound = |f: fn(f32, f32) -> f32, pick: fn(&(f32, f32)) -> f32| corners.iter().map(pick).reduce(f).expect("four corners");
        let y0 = bound(f32::min, |c| c.1).floor().max(0.0) as usize;
        let y1 = bound(f32::max, |c| c.1).ceil().clamp(0.0, light.height as f32) as usize;

        let splat = L::splat;
        let zero = splat(0.0);
        let one = splat(1.0);
        let gauss = |s: f32| splat(-0.5 / (s * s));
        let (k_core, k_halo, k_wide) = (gauss(sigma), gauss((halo * halo + view.smear * view.smear / 12.0).sqrt()), gauss(wide));
        let (inv_height, k_body) = (splat(1.0 / height), splat(-1.0 / (0.30 * height)));
        let (k_plume, k_mirror) = (splat(-1.0 / plume_reach), splat(-1.0 / bottom));
        let (sin8, cos8) = (splat(sin), splat(cos));
        let edge = splat(1.0 / (1.6 * thick));

        for y in y0..y1 {
            let dy = y as f32 + 0.5 - by;
            // The span of x where the box crosses this row.
            let (mut x0, mut x1) = (0.0f32, light.width as f32);
            let mut clip = |slope: f32, offset: f32, low: f32, high: f32| {
                if slope.abs() < 1e-5 {
                    if offset < low || offset > high {
                        x1 = x0;
                    }
                    return;
                }
                let (a, b) = ((low - offset) / slope, (high - offset) / slope);
                x0 = x0.max(bx + a.min(b));
                x1 = x1.min(bx + a.max(b));
            };
            clip(cos, dy * sin, -half, half);
            clip(sin, -dy * cos, bottom, top);
            if x0 >= x1 {
                continue;
            }
            let from = (x0 as usize) / 8 * 8;
            let to = ((x1.ceil() as usize).next_multiple_of(8)).min(light.stride);
            let [red, green, blue] = light.row(y);
            for x in (from..to).step_by(L::COUNT) {
                let dx = L::ramp(x as f32 + 0.5 - bx);
                let across = dx * cos8 + splat(dy * sin);
                let along = dx * sin8 - splat(dy * cos);
                let u = (along * inv_height).max(zero).min(one);
                let across2 = across * across;
                // The column narrows a little towards its tip.
                let taper = one + u * splat(1.1);
                let body = splat(0.26) + splat(0.74) * (along.max(zero) * k_body).exp();
                let body = if self.scored { body } else { body * (one - u) * (one - u) };
                let cut = ((splat(height) - along) * edge + splat(0.5)).max(zero).min(one);
                // Both ends die out smoothly and reach zero exactly at the edge of the box.
                let fade = |left: L| {
                    let left = left.max(zero);
                    let left = left * left;
                    left * left
                };
                let above = body * cut + splat(plume) * fade(one + (along - splat(height)).max(zero) * k_plume) * (one - cut);
                let below = splat(mirror) * fade(one + along * k_mirror);
                let axial = along.if_positive(above, below);
                let c = (across2 * k_core * taper).exp() * axial;
                let h = (across2 * k_halo).exp() * axial;
                // The widest glow is gone by the tip, where it would otherwise end in a straight edge.
                let w = (across2 * k_wide).exp() * axial * (one - u * u);
                for (plane, k) in [(&mut *red, 0), (&mut *green, 1), (&mut *blue, 2)] {
                    let sum = c * splat(core_light[k]) + h * splat(halo_light[k]) + w * splat(wide_light[k]);
                    (L::load(&plane[x..]) + sum).store(&mut plane[x..]);
                }
            }
        }

        if self.scored {
            let (x, y) = view.point(self.angle, height);
            let hot = mix(self.color, WHITE, 0.55);
            light.spot(x, y, (1.25 * thick * thick + view.smear * view.smear / 12.0).sqrt(), scale(hot, 3.4 * self.gain + 12.0 * burst + 3.0 * glow));
            light.spot(x, y, 3.6 * thick, scale(self.color, 0.20 * self.gain + 1.2 * burst + 0.4 * glow));
        }
    }
}

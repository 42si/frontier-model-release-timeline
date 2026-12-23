//! From exposure to picture: tone curve, vignette, dither, and the pixel formats of the outputs.

use super::lanes::Lanes;
use super::light::Light;

/// Exposure before the tone curve.
const EXPOSURE: f32 = 1.25;

/// Maps linear light to display values from 0 to 1, in place.
///
/// The curve works on the brightest channel, so hues hold as they brighten; only light far above
/// white bleaches, the way a hot core does on film. Faint light gains colour instead: glows of
/// several hues would otherwise add up to grey.
pub fn tone<L: Lanes>(light: &mut Light) {
    let splat = L::splat;
    let (zero, one) = (splat(0.0), splat(1.0));
    let (cx, cy) = (light.width as f32 * 0.5, light.height as f32 * 0.5);
    let reach = splat(1.0 / (cx * cx + cy * cy));
    for y in 0..light.height {
        let dy = y as f32 + 0.5 - cy;
        let [red, green, blue] = light.row(y);
        for x in (0..red.len()).step_by(L::COUNT) {
            let dx = L::ramp(x as f32 + 0.5 - cx);
            let vignette = one - splat(0.16) * (dx * dx + splat(dy * dy)) * reach;
            let gain = vignette * splat(EXPOSURE);
            let [r, g, b] = [&red[x..], &green[x..], &blue[x..]].map(|p| (L::load(p) * gain).max(zero));
            let peak = r.max(g).max(b).max(splat(1e-7));
            let grey = (r + g + b) * splat(1.0 / 3.0);
            let richer = splat(0.55) * (peak * splat(-2.6)).exp();
            let [r, g, b] = [r, g, b].map(|v| (v + (v - grey) * richer).max(zero));
            let shown = one - (-peak).exp();
            let bleach = (peak - splat(1.6)).max(zero);
            let bleach = bleach / (bleach + splat(7.0));
            let k = shown / peak * (one - bleach);
            let white = shown * bleach;
            for (plane, v) in [(&mut *red, r), (&mut *green, g), (&mut *blue, b)] {
                encode(v * k + white).store(&mut plane[x..]);
            }
        }
    }
}

/// Linear light to an sRGB display value.
fn encode<L: Lanes>(v: L) -> L {
    let v = v.max(L::splat(0.0)).min(L::splat(1.0));
    let low = v * L::splat(12.92);
    let high = v.max(L::splat(1e-6)).powf(1.0 / 2.4) * L::splat(1.055) - L::splat(0.055);
    (v - L::splat(0.003_130_8)).if_positive(high, low)
}

/// Triangular noise between -1 and 1, the same in every frame: it hides the steps of dark
/// gradients without costing the video encoder anything to repeat.
#[inline(always)]
fn dither(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    ((h & 0xffff) as f32 - (h >> 16) as f32) * (1.0 / 65_536.0)
}

/// Interleaved 8-bit RGB for stills.
pub fn rgb8(light: &Light) -> Vec<u8> {
    let mut out = Vec::with_capacity(light.width * light.height * 3);
    for y in 0..light.height {
        for x in 0..light.width {
            let noise = dither(x as u32, y as u32) + 0.5;
            for plane in &light.planes {
                out.push((plane[y * light.stride + x] * 255.0 + noise).clamp(0.0, 255.0) as u8);
            }
        }
    }
    out
}

/// Planar BT.709 4:2:0, 8 bits, video range: what the encoder takes without another conversion.
pub fn yuv420(light: &Light, out: &mut Vec<u8>) {
    const KR: f32 = 0.2126;
    const KB: f32 = 0.0722;
    let (w, h, stride) = (light.width, light.height, light.stride);
    let [red, green, blue] = &light.planes;
    out.clear();
    out.resize(w * h * 3 / 2, 0);
    let (luma, chroma) = out.split_at_mut(w * h);
    let (cb, cr) = chroma.split_at_mut(w * h / 4);
    for (y, row) in luma.chunks_exact_mut(w).enumerate() {
        let at = y * stride..y * stride + w;
        for (x, (((out, r), g), b)) in row.iter_mut().zip(&red[at.clone()]).zip(&green[at.clone()]).zip(&blue[at]).enumerate() {
            let v = KR * r + (1.0 - KR - KB) * g + KB * b;
            *out = (16.5 + 219.0 * v + dither(x as u32, y as u32)).clamp(16.0, 235.0) as u8;
        }
    }
    for (y, (cb, cr)) in cb.chunks_exact_mut(w / 2).zip(cr.chunks_exact_mut(w / 2)).enumerate() {
        let rows = |plane: &Vec<f32>, x: usize| {
            let (a, b) = (2 * y * stride + 2 * x, (2 * y + 1) * stride + 2 * x);
            (plane[a] + plane[a + 1] + plane[b] + plane[b + 1]) * 0.25
        };
        for (x, (cb, cr)) in cb.iter_mut().zip(cr).enumerate() {
            let (r, g, b) = (rows(red, x), rows(green, x), rows(blue, x));
            let v = KR * r + (1.0 - KR - KB) * g + KB * b;
            let noise = 0.7 * dither(x as u32 + 7919, y as u32);
            *cb = (128.5 + 224.0 * (b - v) / (2.0 * (1.0 - KB)) + noise).clamp(16.0, 240.0) as u8;
            *cr = (128.5 + 224.0 * (r - v) / (2.0 * (1.0 - KR)) - noise).clamp(16.0, 240.0) as u8;
        }
    }
}

//! The exposure: a linear-light RGB image in floating point, brighter than white where it is hot.

pub type Rgb = [f32; 3];

/// Widest lane count of any kernel; rows are padded to it so that kernels never need a tail loop.
pub const PAD: usize = 8;

pub struct Light {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub planes: [Vec<f32>; 3],
}

impl Light {
    pub fn new(width: usize, height: usize) -> Self {
        let stride = width.next_multiple_of(PAD);
        Self { width, height, stride, planes: std::array::from_fn(|_| vec![0.0; stride * height]) }
    }

    pub fn clear(&mut self) {
        for plane in &mut self.planes {
            plane.fill(0.0);
        }
    }

    pub fn row(&mut self, y: usize) -> [&mut [f32]; 3] {
        let range = y * self.stride..(y + 1) * self.stride;
        let [r, g, b] = &mut self.planes;
        [&mut r[range.clone()], &mut g[range.clone()], &mut b[range]]
    }

    /// Adds a small round spot, centred between pixels exactly where asked.
    pub fn spot(&mut self, x: f32, y: f32, sigma: f32, light: Rgb) {
        let reach = 3.2 * sigma + 1.0;
        let (x0, x1) = ((x - reach).floor().max(0.0), (x + reach).ceil().min(self.width as f32));
        let (y0, y1) = ((y - reach).floor().max(0.0), (y + reach).ceil().min(self.height as f32));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let k = -0.5 / (sigma * sigma);
        for py in y0 as usize..y1 as usize {
            let dy = py as f32 + 0.5 - y;
            let fy = (k * dy * dy).exp();
            let start = py * self.stride;
            for px in x0 as usize..x1 as usize {
                let dx = px as f32 + 0.5 - x;
                let f = fy * (k * dx * dx).exp();
                for (plane, value) in self.planes.iter_mut().zip(light) {
                    plane[start + px] += value * f;
                }
            }
        }
    }
}

pub fn scale(c: Rgb, k: f32) -> Rgb {
    c.map(|v| v * k)
}

pub fn add(a: Rgb, b: Rgb) -> Rgb {
    std::array::from_fn(|i| a[i] + b[i])
}

pub fn mix(a: Rgb, b: Rgb, u: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

/// sRGB component to linear light.
pub fn linear(v: f32) -> f32 {
    if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

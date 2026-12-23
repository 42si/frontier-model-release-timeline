//! Small shaping functions shared by picture and score.

pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// 0 before `from`, 1 after `to`, with zero slope at both ends.
pub fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let u = clamp01((x - from) / (to - from));
    u * u * (3.0 - 2.0 * u)
}

/// Like [`smooth`], with zero curvature at both ends too.
pub fn smoother(from: f64, to: f64, x: f64) -> f64 {
    let u = clamp01((x - from) / (to - from));
    u * u * u * (u * (6.0 * u - 15.0) + 10.0)
}

/// Rises over `[a, b]`, holds, and falls over `[c, d]`.
pub fn window(a: f64, b: f64, c: f64, d: f64, x: f64) -> f64 {
    smooth(a, b, x) * (1.0 - smooth(c, d, x))
}

/// Fast start, long settle: 0 at 0, 1 at 1.
pub fn out_expo(u: f64) -> f64 {
    let u = clamp01(u);
    (1.0 - (-7.0 * u).exp()) / (1.0 - (-7.0f64).exp())
}

pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// A smooth curve through `(x, y)` points that never overshoots them (Fritsch–Carlson).
pub struct Curve {
    x: Vec<f64>,
    y: Vec<f64>,
    slope: Vec<f64>,
}

impl Curve {
    pub fn new(points: &[(f64, f64)]) -> Self {
        let (x, y): (Vec<f64>, Vec<f64>) = points.iter().copied().unzip();
        let n = x.len();
        let secant: Vec<f64> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / (x[i + 1] - x[i])).collect();
        let mut slope = vec![0.0; n];
        for i in 1..n - 1 {
            let (a, b) = (secant[i - 1], secant[i]);
            if a * b > 0.0 {
                let (h0, h1) = (x[i] - x[i - 1], x[i + 1] - x[i]);
                let (w0, w1) = (2.0 * h1 + h0, h1 + 2.0 * h0);
                slope[i] = (w0 + w1) / (w0 / a + w1 / b);
            }
        }
        Self { x, y, slope }
    }

    pub fn at(&self, x: f64) -> f64 {
        let n = self.x.len();
        if x <= self.x[0] {
            return self.y[0];
        }
        if x >= self.x[n - 1] {
            return self.y[n - 1];
        }
        let i = self.x.partition_point(|&p| p <= x) - 1;
        let h = self.x[i + 1] - self.x[i];
        let u = (x - self.x[i]) / h;
        let (u2, u3) = (u * u, u * u * u);
        (2.0 * u3 - 3.0 * u2 + 1.0) * self.y[i]
            + (u3 - 2.0 * u2 + u) * h * self.slope[i]
            + (3.0 * u2 - 2.0 * u3) * self.y[i + 1]
            + (u3 - u2) * h * self.slope[i + 1]
    }
}

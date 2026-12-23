//! One set of pixel kernels, compiled twice: four lanes at a time for the film, and one plain
//! `f32` at a time as the reference that the tests and `frontier bench` compare it with.

use std::f32::consts::{FRAC_PI_2, LN_2, LOG2_E, PI};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

use wide::{f32x4, i32x4};

pub trait Lanes:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> + AddAssign + Send + Sync
{
    const COUNT: usize;

    fn splat(value: f32) -> Self;
    /// `first`, `first + 1`, `first + 2` …
    fn ramp(first: f32) -> Self;
    fn load(from: &[f32]) -> Self;
    fn store(self, to: &mut [f32]);
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn sqrt(self) -> Self;
    /// Never quite zero: anything below e^-60 is as good as dark.
    fn exp(self) -> Self;
    /// For positive numbers.
    fn powf(self, power: f32) -> Self;
    /// `self` is the ordinate, as in `f32::atan2`.
    fn atan2(self, x: Self) -> Self;
    /// `yes` where `self > 0`, `no` elsewhere.
    fn if_positive(self, yes: Self, no: Self) -> Self;
    fn largest(self) -> f32;
    fn smallest(self) -> f32;
    /// Reads eight interpolated curves at fractional row `at`, which must lie in `0..=rows - 1`.
    fn sample(table: &[[f32; 8]], at: Self) -> [Self; 8];
}

impl Lanes for f32 {
    const COUNT: usize = 1;

    fn splat(value: f32) -> Self {
        value
    }
    fn ramp(first: f32) -> Self {
        first
    }
    fn load(from: &[f32]) -> Self {
        from[0]
    }
    fn store(self, to: &mut [f32]) {
        to[0] = self;
    }
    fn min(self, other: Self) -> Self {
        f32::min(self, other)
    }
    fn max(self, other: Self) -> Self {
        f32::max(self, other)
    }
    fn sqrt(self) -> Self {
        f32::sqrt(self)
    }
    fn exp(self) -> Self {
        f32::exp(self)
    }
    fn powf(self, power: f32) -> Self {
        f32::powf(self, power)
    }
    fn atan2(self, x: Self) -> Self {
        f32::atan2(self, x)
    }
    fn if_positive(self, yes: Self, no: Self) -> Self {
        if self > 0.0 { yes } else { no }
    }
    fn largest(self) -> f32 {
        self
    }
    fn smallest(self) -> f32 {
        self
    }
    fn sample(table: &[[f32; 8]], at: Self) -> [Self; 8] {
        let row = (at as usize).min(table.len() - 2);
        let u = at - row as f32;
        std::array::from_fn(|k| table[row][k] + (table[row + 1][k] - table[row][k]) * u)
    }
}

impl Lanes for f32x4 {
    const COUNT: usize = 4;

    #[inline(always)]
    fn splat(value: f32) -> Self {
        all(value)
    }
    #[inline(always)]
    fn ramp(first: f32) -> Self {
        all(first) + f32x4::from_array([0.0, 1.0, 2.0, 3.0])
    }
    #[inline(always)]
    fn load(from: &[f32]) -> Self {
        f32x4::from_array(from[..4].try_into().expect("four lanes"))
    }
    #[inline(always)]
    fn store(self, to: &mut [f32]) {
        to[..4].copy_from_slice(self.as_array());
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self.fast_min(other)
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self.fast_max(other)
    }
    #[inline(always)]
    fn sqrt(self) -> Self {
        f32x4::sqrt(self)
    }
    #[inline(always)]
    fn exp(self) -> Self {
        exp2(self.fast_max(all(-60.0)) * all(LOG2_E))
    }
    #[inline(always)]
    fn powf(self, power: f32) -> Self {
        exp2(log2(self) * all(power))
    }
    #[inline(always)]
    fn atan2(self, x: Self) -> Self {
        // An angle of at most 45 degrees, found from its tangent and then turned into the right octant.
        let (across, along) = (self.abs(), x.abs());
        let t = across.fast_min(along) / across.fast_max(along).fast_max(all(f32::MIN_POSITIVE));
        let t2 = t * t;
        let series = [0.002_866_225_7, -0.016_165_737, 0.042_909_614, -0.075_289_64, 0.106_562_64, -0.142_089, 0.199_935_5, -0.333_331_45];
        let turn = (horner(t2, series) * t2).mul_add(t, t);
        let turn = across.simd_gt(along).select(all(FRAC_PI_2) - turn, turn);
        let turn = x.simd_lt(all(0.0)).select(all(PI) - turn, turn);
        turn.copysign(self)
    }
    #[inline(always)]
    fn if_positive(self, yes: Self, no: Self) -> Self {
        self.simd_gt(all(0.0)).select(yes, no)
    }
    #[inline(always)]
    fn largest(self) -> f32 {
        self.fast_reduce_max()
    }
    #[inline(always)]
    fn smallest(self) -> f32 {
        self.fast_reduce_min()
    }
    #[inline(always)]
    fn sample(table: &[[f32; 8]], at: Self) -> [Self; 8] {
        let at = at.to_array();
        let halves = |from: usize| {
            f32x4::transpose(at.map(|at| {
                let row = (at as usize).min(table.len() - 2);
                let (a, b) = (f32x4::load(&table[row][from..]), f32x4::load(&table[row + 1][from..]));
                a + (b - a) * all(at - row as f32)
            }))
        };
        let ([a, b, c, d], [e, f, g, h]) = (halves(0), halves(4));
        [a, b, c, d, e, f, g, h]
    }
}

/// The same number in every lane. The library's `splat` fills an array first, which LLVM turns into a call of
/// `memset_pattern16` on macOS: more than half the time of a frame went there.
#[inline(always)]
fn all(value: f32) -> f32x4 {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: needs NEON, which is part of the baseline of every aarch64 target that Rust supports with `std`.
    return unsafe { std::arch::aarch64::vdupq_n_f32(value) }.into();
    #[cfg(not(target_arch = "aarch64"))]
    return f32x4::splat(value);
}

// The library's own functions also serve infinities, denormals and the last bit, at several times the cost.

/// A polynomial, highest power first.
#[inline(always)]
fn horner<const N: usize>(x: f32x4, factors: [f32; N]) -> f32x4 {
    let mut sum = all(factors[0]);
    for factor in &factors[1..] {
        sum = sum.mul_add(x, all(*factor));
    }
    sum
}

#[inline(always)]
fn exp2(x: f32x4) -> f32x4 {
    let whole = x.round();
    let rest = (x - whole) * all(LN_2);
    let power = horner(rest, [1.0 / 720.0, 1.0 / 120.0, 1.0 / 24.0, 1.0 / 6.0, 0.5, 1.0, 1.0]);
    let exponent = (whole.fast_round_int() + const { i32x4::splat(127) }) << 23_i32;
    power * f32x4::from_bits(exponent.cast_unsigned())
}

#[inline(always)]
fn log2(x: f32x4) -> f32x4 {
    // x = 2^e · m, with m between the square roots of 1/2 and 2.
    let root = const { i32x4::splat(0x3f35_04f3) };
    let bits = x.to_bits().cast_signed() - root;
    let m = f32x4::from_bits(((bits & const { i32x4::splat(0x007f_ffff) }) + root).cast_unsigned());
    let s = (m - all(1.0)) / (m + all(1.0));
    let ln = s * horner(s * s, [2.0 / 7.0, 2.0 / 5.0, 2.0 / 3.0, 2.0]);
    ln.mul_add(all(LOG2_E), (bits >> 23_i32).round_float())
}

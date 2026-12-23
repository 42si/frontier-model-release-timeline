//! Loudness: measured by EBU R 128, set to a target, kept under a true-peak ceiling.

use anyhow::Result;
use ebur128::{EbuR128, Mode};

use super::{RATE, Stereo};

/// Loudness of a short mono sound in LUFS, over 400 ms from its start.
pub fn momentary(sound: &[f64]) -> f64 {
    let mut window = sound.to_vec();
    window.resize(RATE * 4 / 10, 0.0);
    let mut meter = EbuR128::new(1, RATE as u32, Mode::M).expect("a valid format");
    meter.add_frames_f64(&window).expect("whole frames");
    meter.loudness_momentary().expect("mode M is on")
}

#[derive(Clone, Debug)]
pub struct Loudness {
    /// LUFS over the whole piece.
    pub integrated: f64,
    /// Loudness range in LU.
    pub range: f64,
    /// dBTP, the louder side.
    pub true_peak: f64,
}

pub fn measure(track: &Stereo) -> Result<Loudness> {
    let mut meter = EbuR128::new(2, RATE as u32, Mode::I | Mode::LRA | Mode::TRUE_PEAK)?;
    meter.add_frames_planar_f32(&[&track[0], &track[1]])?;
    let peak = meter.true_peak(0)?.max(meter.true_peak(1)?);
    Ok(Loudness { integrated: meter.loudness_global()?, range: meter.loudness_range()?, true_peak: 20.0 * peak.log10() })
}

/// Turns the piece up to `target` LUFS and holds its peaks under `ceiling` dBTP.
pub fn master(track: &mut Stereo, target: f64, ceiling: f64) -> Result<Loudness> {
    let mut found = measure(track)?;
    // Limiting takes a little loudness away, so approach the target in a few steps.
    let raw = track.clone();
    let mut gain = target - found.integrated;
    for _ in 0..6 {
        let factor = 10f64.powf(gain / 20.0) as f32;
        for (side, source) in track.iter_mut().zip(&raw) {
            side.iter_mut().zip(source).for_each(|(s, x)| *s = x * factor);
        }
        limit(track, 10f64.powf(ceiling / 20.0))?;
        found = measure(track)?;
        if (found.integrated - target).abs() < 0.05 {
            break;
        }
        gain += target - found.integrated;
    }
    Ok(found)
}

/// Milliseconds of warning the limiter has before a peak, and of hold after it.
const LOOK: usize = 5;

fn limit(track: &mut Stereo, ceiling: f64) -> Result<()> {
    const BLOCK: usize = RATE / 1000;
    let mut meter = EbuR128::new(2, RATE as u32, Mode::TRUE_PEAK)?;
    let mut needed = Vec::new();
    for (left, right) in track[0].chunks(BLOCK).zip(track[1].chunks(BLOCK)) {
        meter.add_frames_planar_f32(&[left, right])?;
        needed.push((ceiling / meter.prev_true_peak(0)?.max(meter.prev_true_peak(1)?)).min(1.0));
    }
    let around = |v: &[f64], b: usize| v[b.saturating_sub(LOOK)..(b + LOOK + 1).min(v.len())].to_vec();
    let mut held: Vec<f64> = (0..needed.len()).map(|b| around(&needed, b).into_iter().fold(1.0, f64::min)).collect();
    // Down at once, up again in about a tenth of a second.
    for b in 1..held.len() {
        held[b] = held[b].min(held[b - 1] + (1.0 - held[b - 1]) * 0.012);
    }
    let gain: Vec<f64> = (0..held.len()).map(|b| around(&held, b)).map(|w| w.iter().sum::<f64>() / w.len() as f64).collect();
    for side in track.iter_mut() {
        for (b, block) in side.chunks_mut(BLOCK).enumerate() {
            let (from, to) = (gain[b], gain[(b + 1).min(gain.len() - 1)]);
            for (i, s) in block.iter_mut().enumerate() {
                *s *= (from + (to - from) * i as f64 / BLOCK as f64) as f32;
            }
        }
    }
    Ok(())
}

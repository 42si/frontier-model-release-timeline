use std::env;
use std::path::Path;

use super::*;
use crate::data::fixture;
use crate::encode;
use rayon::prelude::*;

const LANDSCAPE: Format = Format { width: 480, height: 270, fps: 30 };
const PORTRAIT: Format = Format { width: 270, height: 480, fps: 30 };

fn drawn<L: Lanes>(format: Format, time: f64) -> Light {
    let data = fixture();
    let timeline = Timeline::new(&data);
    let mut room = Darkroom::new(format);
    Film::new(&data, &timeline, format).unwrap().render::<L>(time, &mut room);
    room.light
}

/// Compares frames with the ones in `tests/stills`, or replaces those if `UPDATE_EXPECT` is set.
#[test]
fn stills() {
    let moments = [
        (LANDSCAPE, "landscape-first-year", 9.5),
        (LANDSCAPE, "landscape-whole-ring", 21.8),
        (LANDSCAPE, "landscape-yearly-figures", 26.5),
        (LANDSCAPE, "landscape-title", 36.5),
        (PORTRAIT, "portrait-first-model", 5.45),
        (PORTRAIT, "portrait-three-in-a-day", 18.3),
        (PORTRAIT, "portrait-closing-line", 29.0),
    ];
    let changed: Vec<String> = moments
        .into_par_iter()
        .filter_map(|(format, name, time)| {
            let light = drawn::<f32x4>(format, time);
            let expected = Path::new("tests/stills").join(name).with_extension("png");
            if env::var_os("UPDATE_EXPECT").is_some() {
                encode::still(&light, &expected).unwrap();
            }
            let pixels = encode::read_still(&expected, format).unwrap();
            let difference = develop::rgb8(&light).iter().zip(&pixels).map(|(a, b)| a.abs_diff(*b)).max()?;
            // Processors round differently, which moves a value by one step.
            (difference > 2).then(|| {
                let found = Path::new("target").join(name).with_extension("png");
                encode::still(&light, &found).unwrap();
                format!("{name} differs by up to {difference} of 255; see {}", found.display())
            })
        })
        .collect();
    assert!(changed.is_empty(), "{changed:#?}");
}

#[test]
fn four_lanes_draw_what_one_draws() {
    for (format, time) in [(LANDSCAPE, 2.0), (LANDSCAPE, 8.1), (LANDSCAPE, 21.7), (LANDSCAPE, 37.0), (PORTRAIT, 18.2), (PORTRAIT, 25.0), (PORTRAIT, 32.8)] {
        let (one, four) = (drawn::<f32>(format, time), drawn::<f32x4>(format, time));
        let pairs = one.planes.iter().flatten().zip(four.planes.iter().flatten());
        let difference = 255.0 * pairs.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(difference < 0.1, "{difference} of 255 at {time} s");
    }
}

/// What makes a flash: a pixel whose signal goes up and down again, by `STEP` or more.
#[derive(Clone, Copy)]
struct Flicker {
    low: f32,
    high: f32,
    rising: Option<bool>,
    /// The last frames in which it turned. Seven turns are more than three flashes.
    turns: [i32; 7],
}

impl Flicker {
    const STILL: Self = Self { low: f32::INFINITY, high: f32::NEG_INFINITY, rising: None, turns: [i32::MIN / 2; 7] };

    /// Takes the next value and tells whether the pixel has flashed more than three times in the second up to now.
    fn flashes(&mut self, value: f32, step: f32, frame: i32, fps: i32) -> bool {
        (self.low, self.high) = (self.low.min(value), self.high.max(value));
        let change = match self.rising {
            Some(true) => self.high - value,
            Some(false) => value - self.low,
            None => self.high - self.low,
        };
        if change >= step {
            self.rising = Some(!self.rising.unwrap_or(value == self.low));
            (self.low, self.high) = (value, value);
            self.turns.rotate_left(1);
            self.turns[6] = frame;
        }
        frame - self.turns[0] < fps
    }
}

/// WCAG 2.2, success criterion 2.3.1: when the picture fills a screen of 1024 by 768 pixels, what flashes more than
/// three times in a second must cover less than a quarter of 341 by 256 of them.
#[test]
fn flashes_stay_small() {
    const LIMIT: f64 = 0.25 * 341.0 * 256.0;
    let data = Dataset::parse(include_str!("../../data/releases.json")).unwrap();
    let timeline = Timeline::new(&data);
    for format in [Format { width: 240, height: 136, fps: 30 }, Format { width: 136, height: 240, fps: 30 }] {
        let film = Film::new(&data, &timeline, format).unwrap();
        let mut pixels = vec![[Flicker::STILL; 2]; format.width * format.height];
        let pixel_on_screen = (1024.0 / format.width as f64).min(768.0 / format.height as f64).powi(2);
        let mut largest = 0;
        let frames: Vec<usize> = (0..film.frames()).collect();
        for reel in frames.chunks(120) {
            let exposed: Vec<Vec<u8>> = reel
                .into_par_iter()
                .map_init(
                    || Darkroom::new(format),
                    |room, frame| {
                        film.frame(*frame as f64 / f64::from(format.fps), room);
                        develop::rgb8(&room.light)
                    },
                )
                .collect();
            for (frame, picture) in reel.iter().zip(&exposed) {
                let mut flashing = [0; 2];
                for (pixel, color) in pixels.iter_mut().zip(picture.as_chunks::<3>().0) {
                    let [r, g, b] = color.map(|v| linear(f32::from(v) / 255.0));
                    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    let red = if r >= 0.8 * (r + g + b) { (r - g - b).max(0.0) } else { 0.0 };
                    for (((flicker, value), step), count) in pixel.iter_mut().zip([luminance, red]).zip([0.1, 20.0 / 320.0]).zip(&mut flashing) {
                        *count += usize::from(flicker.flashes(value, step, *frame as i32, format.fps as i32));
                    }
                }
                largest = flashing.into_iter().fold(largest, usize::max);
            }
        }
        let area = largest as f64 * pixel_on_screen;
        println!("{:?}: at most {area:.0} of {LIMIT} pixels flash", format.shape());
        assert!(area < LIMIT, "{:?}: {area:.0} pixels flash", format.shape());
    }
}

#[test]
fn flicker_counts_flashes() {
    let flashed = |frequency: f32, depth: f32| {
        let mut flicker = Flicker::STILL;
        let wave = (0..120).map(|frame| 0.3 + 0.5 * depth * (std::f32::consts::TAU * frequency * frame as f32 / 30.0).sin());
        wave.enumerate().any(|(frame, value)| flicker.flashes(value, 0.1, frame as i32, 30))
    };
    assert_eq!([(2.9, 0.2), (4.0, 0.2), (4.0, 0.09), (10.0, 0.12)].map(|(frequency, depth)| flashed(frequency, depth)), [false, true, false, true]);
}

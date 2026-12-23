//! The picture. Every frame is a pure function of its time, so frames render in any order.

pub mod beam;
pub mod bloom;
pub mod camera;
pub mod develop;
pub mod lanes;
pub mod light;
pub mod rim;
pub mod sky;
pub mod text;
pub mod words;

use anyhow::Result;
use wide::f32x4;

use crate::data::{Dataset, parse_color};
use crate::ease::smooth;
use crate::timeline::Timeline;
use beam::Beam;
use bloom::Bloom;
use camera::{Camera, Shape, View};
use lanes::Lanes;
use light::{Light, Rgb, linear};
use rim::{Ember, Rim};
use sky::Sky;
use words::Words;

/// Share of each frame's duration that the shutter stays open.
const SHUTTER: f64 = 0.5;
/// Beams measure the index from here. The index has no natural zero; only differences carry meaning.
pub const SCORE_FLOOR: f64 = 80.0;
const UNSCORED_HEIGHT: f32 = 0.34;

#[derive(Clone, Copy, Debug)]
pub struct Format {
    pub width: usize,
    pub height: usize,
    pub fps: u32,
}

impl Format {
    pub fn shape(self) -> Shape {
        if self.width >= self.height { Shape::Landscape } else { Shape::Portrait }
    }
}

struct Flare {
    time: f64,
    day: f64,
    /// Place among same-day models, centred on zero.
    place: f32,
    /// Share of the tallest beam, or `None` without a score.
    height: Option<f32>,
    color: Rgb,
}

pub struct Film<'a> {
    pub format: Format,
    timeline: &'a Timeline,
    camera: Camera,
    sky: Sky,
    words: Words,
    flares: Vec<Flare>,
}

/// One worker's buffers.
pub struct Darkroom {
    pub light: Light,
    bloom: Bloom,
}

impl Darkroom {
    pub fn new(format: Format) -> Self {
        Self { light: Light::new(format.width, format.height), bloom: Bloom::new(format.width, format.height) }
    }
}

impl<'a> Film<'a> {
    pub fn new(data: &Dataset, timeline: &'a Timeline, format: Format) -> Result<Self> {
        let colors: Vec<Rgb> = data.labs.iter().map(|lab| vivid(parse_color(&lab.color).expect("validated").map(linear))).collect();
        let best = data.releases.iter().filter_map(|r| r.score()).fold(SCORE_FLOOR + 1.0, f64::max);
        let flares = data
            .releases
            .iter()
            .zip(&timeline.eruptions)
            .map(|(release, eruption)| Flare {
                time: eruption.time,
                day: eruption.day,
                place: eruption.rank as f32 - (eruption.same_day - 1) as f32 * 0.5,
                height: release.score().map(|s| (((s - SCORE_FLOOR) / (best - SCORE_FLOOR)) as f32).max(0.02)),
                color: colors[data.labs.iter().position(|l| l.id == release.lab).expect("validated")],
            })
            .collect();
        let shape = format.shape();
        Ok(Self {
            format,
            timeline,
            camera: Camera::new(shape, format.width.min(format.height), timeline),
            sky: Sky::new(),
            words: Words::new(data, timeline, shape, &colors)?,
            flares,
        })
    }

    pub fn view(&self, time: f64) -> View {
        self.camera.at(time, SHUTTER / f64::from(self.format.fps), self.timeline)
    }

    pub fn frames(&self) -> usize {
        (self.timeline.duration * f64::from(self.format.fps)).round() as usize
    }

    /// Exposes and develops the frame at `time`, leaving display values in `room.light`.
    pub fn frame(&self, time: f64, room: &mut Darkroom) {
        self.render::<f32x4>(time, room);
    }

    /// The same frame through any width of the pixel kernels.
    pub fn render<L: Lanes>(&self, time: f64, room: &mut Darkroom) {
        // Beyond the horizon there is another one: under the title the film begins again.
        let again = time - self.timeline.ending.title;
        let scene = if again > 0.0 { 0.5 * again } else { time };
        let view = self.view(scene);
        self.expose::<L>(&view, scene, &mut room.light);
        room.bloom.apply(&mut room.light);
        if again > 0.0 {
            dim(&mut room.light, smooth(0.0, 2.4, again));
        }
        self.words.print(&view, time, self.timeline, &mut room.light);
        dim(&mut room.light, smooth(0.0, 0.9, time) * (1.0 - smooth(self.timeline.ending.fade, self.timeline.duration - 0.1, time)));
        develop::tone::<L>(&mut room.light);
    }

    fn expose<L: Lanes>(&self, view: &View, time: f64, light: &mut Light) {
        light.clear();
        self.sky.draw(view, light, time as f32, 1.0);

        let embers: Vec<Ember> = self.erupted(time).map(|f| Ember { day: f.day, age: (time - f.time) as f32, color: f.color }).collect();
        let dawn = 1.0 - smooth(self.timeline.start - 0.2, self.timeline.start + 5.0, time);
        Rim::new(view, &embers, light, time as f32, dawn as f32).shade::<L>(view, light);

        // Same-day beams stand side by side, never closer than a few pixels.
        let pitch = f64::from((3.2 * view.unit * view.zoom / view.px_per_day).max(0.55));
        for flare in self.erupted(time) {
            let age = (time - flare.time) as f32;
            Beam {
                angle: view.angle_of(flare.day + f64::from(flare.place) * pitch),
                height: flare.height.unwrap_or(UNSCORED_HEIGHT) * view.tallest,
                scored: flare.height.is_some(),
                color: flare.color,
                age,
                gain: 1.0 - 0.25 * (age / 12.0).min(1.0),
            }
            .draw::<L>(view, light);
        }
        self.words.names(view, time, self.timeline, light);
    }

    fn erupted(&self, time: f64) -> impl Iterator<Item = &Flare> {
        self.flares.iter().filter(move |f| f.time <= time)
    }
}

fn dim(light: &mut Light, share: f64) {
    if share < 1.0 {
        for plane in &mut light.planes {
            plane.iter_mut().for_each(|v| *v *= share as f32);
        }
    }
}

/// Lab colours are chosen for flat design; as light they need a little more saturation and a common peak.
fn vivid(color: Rgb) -> Rgb {
    let mean = color.iter().sum::<f32>() / 3.0;
    let color = color.map(|c| (mean + (c - mean) * 1.25).max(0.0));
    let peak = color.iter().copied().fold(0.0, f32::max);
    color.map(|c| c / peak)
}

#[cfg(test)]
mod tests;

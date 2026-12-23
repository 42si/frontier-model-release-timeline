//! What the four-lane kernels gain over the plain ones, and how far the two pictures differ.

use std::time::Instant;

use anyhow::Result;
use rayon::ThreadPoolBuilder;
use wide::f32x4;

use crate::data::Dataset;
use crate::film::camera::Shape;
use crate::film::lanes::Lanes;
use crate::film::{Darkroom, Film};
use crate::publish::format;
use crate::timeline::Timeline;

const ROUNDS: usize = 5;

pub fn run(data: &Dataset, timeline: &Timeline) -> Result<()> {
    let film = Film::new(data, timeline, format(Shape::Landscape, false))?;
    let moments = [
        ("horizon", 2.0),
        ("first year", timeline.start + 9.0),
        ("pull-back", 0.5 * (timeline.start + timeline.rest)),
        ("whole ring", timeline.stop - 1.0),
        ("title", timeline.ending.title + 3.0),
    ];
    println!("one core, milliseconds per 1080p frame\n{:<12} {:>9} {:>9} {:>8} {:>18}", "", "reference", "four", "gain", "largest difference");
    ThreadPoolBuilder::new().num_threads(1).build()?.install(|| {
        for (name, time) in moments {
            let (mut reference, mut four) = (Darkroom::new(film.format), Darkroom::new(film.format));
            let slow = fastest::<f32>(&film, time, &mut reference);
            let fast = fastest::<f32x4>(&film, time, &mut four);
            let planes = reference.light.planes.iter().zip(&four.light.planes);
            let difference = planes.flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| (a - b).abs())).fold(0.0, f32::max);
            println!("{name:<12} {slow:>9.1} {fast:>9.1} {:>7.1}x {:>11.3} of 255", slow / fast, difference * 255.0);
        }
    });
    Ok(())
}

fn fastest<L: Lanes>(film: &Film, time: f64, room: &mut Darkroom) -> f64 {
    let once = |room: &mut Darkroom| {
        let started = Instant::now();
        film.render::<L>(time, room);
        started.elapsed().as_secs_f64() * 1e3
    };
    (0..ROUNDS).map(|_| once(room)).fold(f64::INFINITY, f64::min)
}

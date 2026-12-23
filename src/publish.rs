//! Everything in `preview/`: made in one go, and checked against the code and the data that made it.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde_json::Value;

use crate::data::Dataset;
use crate::encode::{self, Settings};
use crate::film::camera::Shape;
use crate::film::{Darkroom, Film, Format, develop};
use crate::ledger;
use crate::score::{self, CEILING, LOUDNESS, RATE, Stereo, master};
use crate::timeline::Timeline;

const SHAPES: [Shape; 2] = [Shape::Landscape, Shape::Portrait];

fn name(shape: Shape) -> &'static str {
    match shape {
        Shape::Landscape => "landscape",
        Shape::Portrait => "portrait",
    }
}

/// Full HD at 60 frames a second, or a draft of half the size and half the rate.
pub fn format(shape: Shape, draft: bool) -> Format {
    let (long, short, fps) = if draft { (960, 540, 30) } else { (1920, 1080, 60) };
    match shape {
        Shape::Landscape => Format { width: long, height: short, fps },
        Shape::Portrait => Format { width: short, height: long, fps },
    }
}

fn settings<'a>(draft: bool, sound: &'a Path, comment: &'a str) -> Settings<'a> {
    let (preset, quality) = if draft { ("veryfast", "23") } else { ("slow", "21") };
    Settings { sound, preset, quality, comment }
}

/// Written into every film, so that one made from other data can be told apart.
fn comment(data: &Dataset) -> Result<String> {
    Ok(format!("{} models through {}, data {}", data.releases.len(), data.end_date, data.fingerprint()?))
}

/// The whole calendar in view, just before it stops.
fn poster_time(timeline: &Timeline) -> f64 {
    timeline.stop - 0.6
}

/// Files that follow from the data alone.
fn texts(data: &Dataset, timeline: &Timeline) -> Result<[(&'static str, Vec<u8>); 7]> {
    Ok([
        ("index.html", ledger::page(data).into()),
        ("sources.csv", ledger::sources_csv(data).into()),
        ("captions.vtt", ledger::captions(data, timeline).into()),
        ("stats.json", ledger::statistics(data).into()),
        ("releases.json", data.to_json()?.into()),
        ("Manrope.ttf", include_bytes!("../assets/fonts/Manrope.ttf").to_vec()),
        ("OFL.txt", include_bytes!("../assets/fonts/OFL.txt").to_vec()),
    ])
}

pub fn film(data: &Dataset, timeline: &Timeline, shape: Shape, draft: bool, sound: &Path, out: &Path) -> Result<()> {
    let film = Film::new(data, timeline, format(shape, draft))?;
    encode::film(&film, &settings(draft, sound, &comment(data)?), out)
}

pub fn build(data: &Dataset, timeline: &Timeline, draft: bool, out: &Path) -> Result<()> {
    fs::create_dir_all(out)?;
    for (file, bytes) in texts(data, timeline)? {
        fs::write(out.join(file), bytes)?;
    }
    let sound = out.join("soundtrack.m4a");
    encode::sound(&score::soundtrack(data, timeline)?, &sound)?;
    for shape in SHAPES {
        let format = format(shape, draft);
        let mut room = Darkroom::new(format);
        Film::new(data, timeline, format)?.frame(poster_time(timeline), &mut room);
        encode::still(&room.light, &out.join(format!("poster-{}.png", name(shape))))?;
        film(data, timeline, shape, draft, &sound, &out.join(format!("frontier-{}.mp4", name(shape))))?;
    }
    // The last six months, in which the ring closes.
    encode::excerpt(&out.join("frontier-landscape.mp4"), ((timeline.stop - 6.0).max(0.0), 7.0), 600, &out.join("preview.gif"))
}

/// Compares the files in `out` with what the current code makes of the data. Returns one line for each media file.
pub fn verify(data: &Dataset, timeline: &Timeline, draft: bool, out: &Path) -> Result<Vec<String>> {
    for (file, expected) in texts(data, timeline)? {
        let found = fs::read(out.join(file)).with_context(|| format!("cannot read {file}"))?;
        ensure!(found == expected, "{file} is out of date");
    }
    let mut report = vec![{
        let loudness = loudness(&out.join("soundtrack.m4a"))?;
        format!("soundtrack.m4a: {}", describe(&loudness))
    }];
    let films: Vec<Result<String>> = SHAPES.into_par_iter().map(|shape| verify_film(data, timeline, shape, draft, out)).collect();
    for film in films {
        report.push(film?);
    }
    let gif = fs::metadata(out.join("preview.gif")).context("cannot read preview.gif")?.len() as f64 / 1e6;
    ensure!(gif < 10.0, "preview.gif has {gif:.1} MB: too heavy for the README");
    report.push(format!("preview.gif: {gif:.1} MB"));
    Ok(report)
}

fn verify_film(data: &Dataset, timeline: &Timeline, shape: Shape, draft: bool, out: &Path) -> Result<String> {
    let format = format(shape, draft);
    let film = Film::new(data, timeline, format)?;
    let mut room = Darkroom::new(format);

    let poster = format!("poster-{}.png", name(shape));
    film.frame(poster_time(timeline), &mut room);
    let likeness = likeness(&develop::rgb8(&room.light), &encode::read_still(&out.join(&poster), format)?);
    ensure!(likeness > 50.0, "{poster} is not what the current code draws ({likeness:.0} dB)");

    let file = format!("frontier-{}.mp4", name(shape));
    let path = out.join(&file);
    let probe = probe(&path)?;
    let stream = |kind: &str| probe["streams"].as_array().and_then(|s| s.iter().find(|s| s["codec_type"] == kind)).cloned().unwrap_or_default();
    let (video, audio) = (stream("video"), stream("audio"));
    let found = [&video["codec_name"], &video["pix_fmt"], &video["width"], &video["height"], &video["avg_frame_rate"], &video["nb_read_frames"]]
        .map(|v| v.as_str().map_or_else(|| v.to_string(), String::from));
    let expected =
        ["h264".into(), "yuv420p".into(), format.width.to_string(), format.height.to_string(), format!("{}/1", format.fps), film.frames().to_string()];
    ensure!(found == expected, "{file}: expected {expected:?}, found {found:?}");
    let found = [&audio["codec_name"], &audio["sample_rate"], &audio["channels"]].map(|v| v.as_str().map_or_else(|| v.to_string(), String::from));
    ensure!(found == ["aac", "48000", "2"], "{file}: unexpected sound {found:?}");
    let made_from = probe["format"]["tags"]["comment"].as_str().unwrap_or("no data");
    ensure!(made_from == comment(data)?, "{file} was made from other data: {made_from}");

    // A few frames from every part, decoded and compared with fresh ones.
    let ending = &timeline.ending;
    let moments = [1.6, 0.4 * timeline.stop, 0.8 * timeline.stop, poster_time(timeline), ending.closing[0] - 2.0, ending.title + 3.5];
    // A quarter of a second makes a difference of 25 dB; a draft of the right moment stays above 33.
    let (floor, mut worst) = (if draft { 30.0 } else { 34.0 }, f64::INFINITY);
    for moment in moments {
        let frame = (moment * f64::from(format.fps)).round() / f64::from(format.fps);
        film.frame(frame, &mut room);
        let likeness = self::likeness(&develop::rgb8(&room.light), &decoded(&path, frame, format)?);
        ensure!(likeness > floor, "{file} differs from what the current code draws at {frame:.2} s ({likeness:.1} dB)");
        worst = worst.min(likeness);
    }
    let loudness = loudness(&path)?;
    let size = fs::metadata(&path)?.len() as f64 / 1e6;
    Ok(format!(
        "{file}: {}x{}, {} fps, {} frames, {size:.1} MB, at least {worst:.0} dB PSNR, {}",
        format.width,
        format.height,
        format.fps,
        film.frames(),
        describe(&loudness)
    ))
}

fn describe(loudness: &master::Loudness) -> String {
    format!("{:.1} LUFS, range {:.1} LU, {:.1} dBTP", loudness.integrated, loudness.range, loudness.true_peak)
}

fn loudness(file: &Path) -> Result<master::Loudness> {
    let sound = run(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(file).args(["-vn", "-f", "f32le", "-ac", "2", "-ar", &RATE.to_string(), "-"]))?;
    let samples: Vec<f32> = sound.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
    let track: Stereo = [0, 1].map(|side| samples.iter().skip(side).step_by(2).copied().collect());
    let found = master::measure(&track)?;
    let name = file.display();
    ensure!((found.integrated - LOUDNESS).abs() < 0.3, "{name}: {:.2} LUFS instead of {LOUDNESS}", found.integrated);
    // Lossy coding lets peaks through that the master held down.
    ensure!(found.true_peak < CEILING + 0.5, "{name}: true peak at {:.2} dBTP", found.true_peak);
    Ok(found)
}

/// Decodes the whole file, so that a damaged one is found too.
fn probe(file: &Path) -> Result<Value> {
    let entries = "stream=codec_type,codec_name,pix_fmt,width,height,avg_frame_rate,nb_read_frames,sample_rate,channels:format_tags=comment";
    let found = run(Command::new("ffprobe").args(["-v", "error", "-count_frames", "-show_entries", entries, "-of", "json"]).arg(file))?;
    Ok(serde_json::from_slice(&found)?)
}

fn decoded(film: &Path, time: f64, format: Format) -> Result<Vec<u8>> {
    // Half a frame early: the next frame is then the one asked for.
    let from = (time - 0.5 / f64::from(format.fps)).max(0.0);
    let pixels = run(Command::new("ffmpeg").args(["-v", "error", "-ss", &from.to_string(), "-i"]).arg(film).args([
        "-frames:v",
        "1",
        "-vf",
        "scale=in_color_matrix=bt709:in_range=tv:out_range=pc,format=rgb24",
        "-f",
        "rawvideo",
        "-",
    ]))?;
    ensure!(pixels.len() == format.width * format.height * 3, "{} has no frame at {time:.2} s", film.display());
    Ok(pixels)
}

fn run(command: &mut Command) -> Result<Vec<u8>> {
    let program = command.get_program().to_string_lossy().into_owned();
    let output = command.output().with_context(|| format!("{program} does not start; is FFmpeg installed?"))?;
    let complaint = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success() && complaint.trim().is_empty(), "{program}: {}", complaint.trim());
    Ok(output.stdout)
}

/// Peak signal-to-noise ratio in decibels; identical pictures are capped at 99.
fn likeness(a: &[u8], b: &[u8]) -> f64 {
    let error = a.iter().zip(b).map(|(a, b)| f64::from(a.abs_diff(*b)).powi(2)).sum::<f64>() / a.len() as f64;
    if error > 0.0 { (10.0 * (255.0f64.powi(2) / error).log10()).min(99.0) } else { 99.0 }
}

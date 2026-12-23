//! FFmpeg writes every media file. Frames are rendered here by all cores at once and handed to it in order.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;

use anyhow::{Context, Result, ensure};

use crate::film::light::Light;
use crate::film::{Darkroom, Film, Format, develop};
use crate::score::{RATE, Stereo};

/// How far ahead of the writer the workers may run, in frames per worker.
const AHEAD: usize = 3;

pub struct Settings<'a> {
    /// An AAC file, copied into the film as it is.
    pub sound: &'a Path,
    /// x264 preset and constant rate factor.
    pub preset: &'a str,
    pub quality: &'a str,
    /// Written into the file, to tell which data it shows.
    pub comment: &'a str,
}

fn ffmpeg() -> Command {
    let mut ffmpeg = Command::new("ffmpeg");
    ffmpeg.args(["-y", "-hide_banner", "-loglevel", "error"]);
    ffmpeg
}

fn feed(ffmpeg: &mut Command) -> Result<Child> {
    ffmpeg.stdin(Stdio::piped()).spawn().context("FFmpeg does not start; is it installed?")
}

fn finish(mut child: Child) -> Result<()> {
    let status = child.wait()?;
    ensure!(status.success(), "FFmpeg failed with {status}");
    Ok(())
}

pub fn film(film: &Film, settings: &Settings, out: &Path) -> Result<()> {
    let (width, height, fps) = (film.format.width, film.format.height, film.format.fps);
    let frames = film.frames();
    let color = ["-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709"];
    let mut command = ffmpeg();
    command
        .args(["-f", "rawvideo", "-pix_fmt", "yuv420p", "-s", &format!("{width}x{height}"), "-r", &fps.to_string()])
        .args(color)
        .args(["-i", "-", "-i"])
        .arg(settings.sound)
        .args(["-map", "0:v", "-map", "1:a", "-c:a", "copy"])
        .args(["-c:v", "libx264", "-preset", settings.preset, "-crf", settings.quality, "-profile:v", "high", "-pix_fmt", "yuv420p"])
        // Light on black: spend the bits on dark gradients, and none on invented grain. The level keeps
        // the film within what phones decode in hardware.
        .args(["-x264-params", "aq-mode=3:aq-strength=1.5:psy-rd=0.3,0:deblock=0,0:bframes=6:ref=4:level=4.2", "-g", &(2 * fps).to_string()])
        .args(color)
        .args(["-movflags", "+faststart", "-fflags", "+bitexact", "-flags:v", "+bitexact", "-map_metadata", "-1"])
        .args(["-metadata", &format!("comment={}", settings.comment)])
        .arg(out);
    let mut child = feed(&mut command)?;
    let mut pipe = child.stdin.take().expect("piped");

    let workers = thread::available_parallelism().map_or(4, usize::from);
    let next = AtomicUsize::new(0);
    let queue = Mutex::new((0usize, BTreeMap::<usize, Vec<u8>>::new(), Vec::<Vec<u8>>::new()));
    let changed = Condvar::new();
    let written = thread::scope(|scope| -> std::io::Result<()> {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut room = Darkroom::new(film.format);
                loop {
                    let frame = next.fetch_add(1, Ordering::Relaxed);
                    if frame >= frames {
                        return;
                    }
                    let mut state = changed.wait_while(queue.lock().expect("no panics"), |s| frame >= s.0.saturating_add(workers * AHEAD)).expect("no panics");
                    let mut bytes = state.2.pop().unwrap_or_default();
                    drop(state);
                    film.frame(frame as f64 / f64::from(fps), &mut room);
                    develop::yuv420(&room.light, &mut bytes);
                    queue.lock().expect("no panics").1.insert(frame, bytes);
                    changed.notify_all();
                }
            });
        }
        for frame in 0..frames {
            let mut state = changed.wait_while(queue.lock().expect("no panics"), |s| !s.1.contains_key(&frame)).expect("no panics");
            let bytes = state.1.remove(&frame).expect("just seen");
            drop(state);
            let sent = pipe.write_all(&bytes);
            let mut state = queue.lock().expect("no panics");
            // A closed pipe ends the film: let the workers run out instead of waiting for ever.
            state.0 = if sent.is_ok() { frame + 1 } else { usize::MAX };
            state.2.push(bytes);
            drop(state);
            changed.notify_all();
            if sent.is_err() {
                next.store(frames, Ordering::Relaxed);
                return sent;
            }
        }
        Ok(())
    });
    drop(pipe);
    finish(child)?;
    written.context("sending frames to FFmpeg")
}

/// A frame as PNG.
pub fn still(light: &Light, out: &Path) -> Result<()> {
    let file = File::create(out).with_context(|| format!("cannot write {}", out.display()))?;
    let mut png = png::Encoder::new(BufWriter::new(file), light.width as u32, light.height as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_compression(png::Compression::High);
    png.write_header()?.write_image_data(&develop::rgb8(light))?;
    Ok(())
}

/// The pixels of a PNG that [`still`] wrote.
pub fn read_still(path: &Path, format: Format) -> Result<Vec<u8>> {
    let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let mut reader = png::Decoder::new(BufReader::new(file)).read_info()?;
    let mut pixels = vec![0; format.width * format.height * 3];
    ensure!(reader.output_buffer_size() == Some(pixels.len()), "{} has the wrong size", path.display());
    reader.next_frame(&mut pixels)?;
    Ok(pixels)
}

/// AAC in an `.m4a`, or 24-bit PCM in a `.wav`.
pub fn sound(track: &Stereo, out: &Path) -> Result<()> {
    let codec: &[&str] = match out.extension().and_then(|e| e.to_str()) {
        Some("wav") => &["-c:a", "pcm_s24le"],
        Some("m4a") if has_encoder("aac_at")? => &["-c:a", "aac_at", "-b:a", "256k", "-movflags", "+faststart"],
        Some("m4a") => &["-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart"],
        _ => anyhow::bail!("{}: the score is written as .wav or .m4a", out.display()),
    };
    let mut command = ffmpeg();
    command
        .args(["-f", "f32le", "-ar", &RATE.to_string(), "-ac", "2", "-i", "-"])
        .args(codec)
        .args(["-fflags", "+bitexact", "-flags:a", "+bitexact", "-map_metadata", "-1"])
        .arg(out);
    let mut child = feed(&mut command)?;
    let bytes: Vec<u8> = track[0].iter().zip(&track[1]).flat_map(|(l, r)| [l.to_le_bytes(), r.to_le_bytes()]).flatten().collect();
    let written = child.stdin.take().expect("piped").write_all(&bytes);
    finish(child)?;
    written.context("sending the score to FFmpeg")
}

fn has_encoder(name: &str) -> Result<bool> {
    let list = Command::new("ffmpeg").args(["-hide_banner", "-encoders"]).output().context("FFmpeg does not start; is it installed?")?;
    Ok(String::from_utf8_lossy(&list.stdout).split_whitespace().any(|word| word == name))
}

/// A silent, looping excerpt of a finished film, from a time and for so many seconds.
pub fn excerpt(film: &Path, (from, seconds): (f64, f64), width: usize, out: &Path) -> Result<()> {
    // GIF counts in hundredths of a second: six of them for each frame.
    let filter = format!(
        "fps=50/3,scale={width}:-2:flags=lanczos,split[a][b];[a]palettegen=max_colors=160:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
    );
    let mut command = ffmpeg();
    command.args(["-ss", &from.to_string(), "-t", &seconds.to_string(), "-i"]).arg(film).args(["-an", "-vf", &filter, "-loop", "0"]).arg(out);
    finish(command.spawn().context("FFmpeg does not start; is it installed?")?)
}

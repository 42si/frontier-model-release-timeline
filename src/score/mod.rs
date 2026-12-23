//! The score, composed from the same dataset and the same clock as the picture.
//!
//! * A clock ticks once a second: one month of calendar. It never changes.
//! * A pulse runs beside it at the year's mean pace, in whole models a second. For 2023–2026 that is 1, 2, 3
//!   and 5, and its figure has as many notes: a root, a fifth, a triad, a ninth chord.
//! * Every model is one note. Its lab chooses the instrument and its capability index the height.
//! * Each year climbs a minor third and the harmony only ever rises. Four years make an octave, so the piece
//!   ends in the key it began in.

mod ascent;
mod instruments;
pub mod master;
mod perform;
mod space;

use anyhow::Result;

use crate::data::Dataset;
use crate::timeline::Timeline;

pub const RATE: usize = 48_000;
/// Left and right, sample by sample.
pub type Stereo = [Vec<f32>; 2];
/// Loudness of the finished score in LUFS, and the ceiling of its true peaks in dBTP.
pub const LOUDNESS: f64 = -15.0;
pub const CEILING: f64 = -1.5;
/// 120 beats a minute, four to the bar.
const BAR: f64 = 2.0;
const YEAR: f64 = 12.0;
/// D, as a MIDI pitch class.
const FIRST_KEY: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instrument {
    Piano,
    Nylon,
    Tine,
    Marimba,
    Harp,
    /// Pitched air: a model without a capability score.
    Breath,
    Pulse,
    Spark,
    Tick,
    Boom,
    Star,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub time: f64,
    /// MIDI number: 69 is A4, 440 Hz.
    pub pitch: i32,
    /// 0 to 1: how hard it is played. It changes the tone as well as the loudness.
    pub force: f64,
    pub instrument: Instrument,
}

/// Root, third, fifth, seventh and ninth as pitch classes, from `from` until the next chord.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chord {
    pub from: f64,
    pub tones: [i32; 5],
}

/// One calendar year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movement {
    pub from: f64,
    /// Pitch class of the tonic, left unwrapped so that it shows the climb.
    pub key: i32,
    /// Mean pace of the year in models a second, rounded: the pulse.
    pub pulse: usize,
}

pub struct Score<'a> {
    pub timeline: &'a Timeline,
    pub movements: Vec<Movement>,
    pub chords: Vec<Chord>,
    /// One note for each model, in the order of the dataset.
    pub models: Vec<Note>,
    /// Everything else that is struck: clock, pulse, year marks, stars and the epilogue.
    pub frame: Vec<Note>,
}

// Chords as semitones above the tonic of the minor key. The last is the dominant, with a suspended fourth, of the
// key a minor third higher: each year leads into the next.
const FIRST: [i32; 5] = [0, 3, 7, 10, 2];
const THIRD: [i32; 5] = [3, 7, 10, 2, 5];
const FOURTH: [i32; 5] = [5, 8, 0, 3, 7];
const SIXTH: [i32; 5] = [8, 0, 3, 7, 10];
const SEVENTH: [i32; 5] = [10, 3, 5, 8, 0];
const HOME: [i32; 5] = [0, 4, 7, 2, 9];

/// Chords of a year and their lengths in bars: the harmony quickens with the pace.
fn progression(pulse: usize) -> &'static [([i32; 5], f64)] {
    match pulse {
        0 | 1 => &[(FIRST, 4.0), (SEVENTH, 2.0)],
        2 => &[(FIRST, 2.0), (SIXTH, 2.0), (SEVENTH, 2.0)],
        3 => &[(FIRST, 2.0), (SIXTH, 1.0), (THIRD, 1.0), (FOURTH, 1.0), (SEVENTH, 1.0)],
        _ => &[(FIRST, 1.0), (SIXTH, 1.0), (THIRD, 1.0), (SEVENTH, 1.0), (FOURTH, 1.0), (SEVENTH, 1.0)],
    }
}

impl Chord {
    fn new(from: f64, key: i32, degrees: [i32; 5]) -> Self {
        Self { from, tones: degrees.map(|d| (key + d).rem_euclid(12)) }
    }

    /// The chord as an ascending arpeggio of `n` notes with its root at or above `floor`.
    fn figure(&self, n: usize, floor: i32) -> Vec<i32> {
        let root = floor + (self.tones[0] - floor).rem_euclid(12);
        let steps: &[usize] = match n {
            0 | 1 => &[0],
            2 => &[0, 2],
            3 => &[0, 1, 2],
            4 => &[0, 1, 2, 3],
            _ => &[0, 1, 2, 3, 4],
        };
        let mut pitches = vec![root];
        for &step in &steps[1..] {
            let last = pitches[pitches.len() - 1];
            pitches.push(last + (self.tones[step] - last).rem_euclid(12));
        }
        pitches
    }

    /// The chord tone nearest to `target` that is not in `taken`.
    fn nearest(&self, target: f64, taken: &[i32]) -> i32 {
        let distance = |pitch: i32| (f64::from(pitch) - target).abs();
        (target as i32 - 14..=target as i32 + 14)
            .filter(|p| self.tones.contains(&p.rem_euclid(12)) && !taken.contains(p))
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
            .expect("two octaves hold ten chord tones")
    }
}

/// The finished score, ready to be written to a file.
pub fn soundtrack(data: &Dataset, timeline: &Timeline) -> Result<Stereo> {
    let mut track = perform::perform(&Score::compose(data, timeline));
    master::master(&mut track, LOUDNESS, CEILING)?;
    Ok(track)
}

fn instrument(lab: &str) -> Instrument {
    match lab {
        "openai" => Instrument::Piano,
        "anthropic" => Instrument::Nylon,
        "google" => Instrument::Tine,
        "deepseek" => Instrument::Marimba,
        _ => Instrument::Harp,
    }
}

/// Height of a capability score: an octave for every 20 points.
fn height(score: f64) -> f64 {
    46.0 + 0.6 * (score - 100.0)
}

/// Moves a time to the strongest beat within reach. Sound may trail light by a little, but should not lead it.
fn on_beat(time: f64, pulse: usize) -> f64 {
    const REACH: f64 = 0.030;
    let time = time + 0.012;
    let beats = match pulse {
        0..=2 | 4 => 4.0,
        p => p as f64,
    };
    let near = |per_second: f64| (time * per_second).round() / per_second;
    [beats, 2.0 * beats, 4.0 * beats].map(near).into_iter().find(|t| (t - time).abs() <= REACH).unwrap_or(near(8.0 * beats))
}

impl<'a> Score<'a> {
    pub fn compose(data: &Dataset, timeline: &'a Timeline) -> Self {
        let (start, stop, rest) = (timeline.start, timeline.stop, timeline.rest);
        let movements: Vec<Movement> = data
            .years()
            .iter()
            .enumerate()
            .map(|(i, year)| {
                let from = start + YEAR * i as f64;
                let seconds = (stop - from).min(YEAR);
                Movement { from, key: FIRST_KEY + 3 * i as i32, pulse: (year.models as f64 / seconds).round().max(1.0) as usize }
            })
            .collect();

        let mut chords = Vec::new();
        for movement in &movements {
            let mut from = movement.from;
            for &(degrees, bars) in progression(movement.pulse) {
                chords.push(Chord::new(from, movement.key, degrees));
                from += bars * BAR;
            }
        }
        chords[0].from = 0.0;
        // A year cut short goes to its last chord at once.
        let open = Chord::new(rest, movements[movements.len() - 1].key, SEVENTH);
        chords.retain(|c| c.from < rest);
        if chords[chords.len() - 1].tones != open.tones {
            chords.push(open);
        }
        let home = FIRST_KEY + 3 * movements.len() as i32;
        chords.push(Chord::new(timeline.ending.title, home, HOME));

        let mut score = Self { timeline, movements, chords, models: Vec::new(), frame: Vec::new() };
        score.play_models(data);
        score.keep_time();
        score.epilogue(data);
        score
    }

    pub fn chord_at(&self, time: f64) -> &Chord {
        &self.chords[self.chords.partition_point(|c| c.from <= time + 1e-6).max(1) - 1]
    }

    pub fn movement_at(&self, time: f64) -> &Movement {
        &self.movements[self.movements.partition_point(|m| m.from <= time + 1e-6).max(1) - 1]
    }

    fn play_models(&mut self, data: &Dataset) {
        let timeline = self.timeline;
        let mut best = 0.0f64;
        let mut last: Option<(f64, i32)> = None;
        let mut taken: Vec<i32> = Vec::new();
        let mut beat = 0.0;
        for (release, eruption) in data.releases.iter().zip(&timeline.eruptions) {
            if eruption.rank == 0 {
                taken.clear();
                beat = on_beat(eruption.time, self.movement_at(eruption.time).pulse);
            }
            // Models of one day are a chord, strummed at the speed at which their beams appear.
            let time = beat + eruption.time - timeline.eruptions[self.models.len() - eruption.rank].time;
            let chord = self.chord_at(beat);
            let note = match release.score() {
                Some(score) => {
                    let behind = (best - score).max(0.0);
                    let force = if score > best { 1.0 } else { 0.42 + 0.38 * (-behind / 12.0).exp() };
                    best = best.max(score);
                    // The line always moves with the scores: a better model is never the same note again.
                    let mut pitch = chord.nearest(height(score), &taken);
                    if let Some((before, sung)) = last.filter(|(before, sung)| *sung == pitch && *before != score) {
                        pitch = chord.nearest(f64::from(sung) + if score > before { 2.0 } else { -2.0 }, &[&taken[..], &[sung]].concat());
                    }
                    last = Some((score, pitch));
                    Note { time, pitch, force, instrument: instrument(&release.lab) }
                }
                None => Note { time, pitch: chord.nearest(height(best.max(100.0)) - 5.0, &taken), force: 0.6, instrument: Instrument::Breath },
            };
            taken.push(note.pitch);
            self.models.push(note);
        }
    }

    fn keep_time(&mut self) {
        let (timeline, stop) = (self.timeline, self.timeline.stop);
        let mut frame = Vec::new();
        let tick = |time: f64| Note { time, pitch: 0, force: 1.0, instrument: Instrument::Tick };
        frame.extend((-1..).map(|s| timeline.start + f64::from(s)).take_while(|t| *t < stop).map(tick));

        for (i, movement) in self.movements.iter().enumerate() {
            let force = (0.5 + 0.17 * i as f64).min(1.0);
            frame.push(Note { time: movement.from, pitch: 26 + (movement.key - 2).rem_euclid(12), force, instrument: Instrument::Boom });
            let beats = movement.pulse;
            for beat in 0..YEAR as usize * beats {
                let (second, k) = (beat / beats, beat % beats);
                let time = movement.from + second as f64 + k as f64 / beats as f64;
                if time >= stop {
                    break;
                }
                let figure = self.chord_at(time).figure(beats, 45);
                frame.push(Note { time, pitch: figure[k.min(figure.len() - 1)], force: if k == 0 { 1.0 } else { 0.72 }, instrument: Instrument::Pulse });
                // From a triad on, an echo of the figure sparkles between the beats, two octaves up.
                let off = time + 0.5 / beats as f64;
                if beats >= 3 && off < stop {
                    frame.push(Note { time: off, pitch: figure[(k + 2) % figure.len()] + 24, force: 0.6, instrument: Instrument::Spark });
                }
            }
        }

        // Stars over the first, empty year and again over the title. Golden-ratio steps never fall into a rhythm.
        let sky = [(0.6, (timeline.start + 9.0).min(stop)), (timeline.ending.title + 0.8, timeline.duration - 1.6)];
        for (from, to) in sky {
            let chord = self.chord_at(from);
            for i in 0..((to - from) / 0.62) as usize {
                let scatter = |ratio: f64| (i as f64 * ratio + 0.31).fract();
                let pitch = chord.nearest(84.0 + 17.0 * scatter(0.754_877_666), &[]);
                frame.push(Note {
                    time: from + 0.62 * (i as f64 + 0.8 * scatter(0.618_033_989)),
                    pitch,
                    force: 0.3 + 0.7 * scatter(0.569_840_291),
                    instrument: Instrument::Star,
                });
            }
        }
        self.frame.extend(frame);
    }

    /// After the stop: each year's pace once more, one second each, then the closing lines and the way home.
    fn epilogue(&mut self, data: &Dataset) {
        let ending = &self.timeline.ending;
        let piano = |time: f64, pitch: i32, force: f64| Note { time, pitch, force, instrument: Instrument::Piano };
        let tick = |time: f64| Note { time, pitch: 0, force: 1.0, instrument: Instrument::Tick };
        let mut frame = Vec::new();
        let years = data.years();
        let mut from = ending.years;
        for (i, movement) in self.movements.iter().enumerate().filter(|(i, _)| years[*i].models > 0) {
            let figure = Chord::new(from, movement.key, FIRST).figure(movement.pulse, 60 + 3 * i as i32);
            frame.push(tick(from));
            frame.push(piano(from, figure[0] - 24, 0.4));
            for (k, pitch) in figure.iter().enumerate() {
                frame.push(piano(from + k as f64 / movement.pulse as f64, *pitch, if k == 0 { 0.62 } else { 0.5 }));
            }
            from += 1.0;
        }
        frame.push(tick(from));

        // "At this pace, the next one is … away." An open question on the dominant.
        let [question, answer] = ending.closing;
        let dominant = self.chord_at(question);
        let low = dominant.figure(3, 45);
        for (k, pitch) in [low[0], low[2], low[1] + 12].into_iter().enumerate() {
            frame.push(piano(question + 0.09 * k as f64, pitch, 0.42 - 0.04 * k as f64));
        }
        // "It may already be here." The sound of a model whose score nobody knows yet.
        frame.push(Note { time: answer, pitch: dominant.nearest(74.0, &[]), force: 0.7, instrument: Instrument::Breath });
        frame.push(piano(answer, low[0] - 12, 0.36));

        let title = ending.title;
        let home = self.chord_at(title);
        let root = 38 + (home.tones[0] - 38).rem_euclid(12);
        for (k, step) in [0, 7, 16, 21, 26].into_iter().enumerate() {
            frame.push(piano(title + 0.11 * k as f64, root + step, 0.5 - 0.04 * k as f64));
        }
        for (k, (step, force)) in [(28, 0.34), (26, 0.28), (31, 0.3)].into_iter().enumerate() {
            frame.push(piano(title + 2.0 + k as f64, root + step, force));
        }
        // The clock starts again, as it did at the beginning.
        frame.extend((1..).map(|s| title + f64::from(s)).take_while(|t| *t < self.timeline.duration - 0.6).map(tick));
        self.frame.extend(frame);
    }
}

#[cfg(test)]
mod tests {
    use expect_test::expect;

    use super::*;
    use crate::data::fixture;

    fn published() -> Dataset {
        Dataset::parse(include_str!("../../data/releases.json")).expect("the published dataset is valid")
    }

    #[test]
    fn composition() {
        let data = fixture();
        let timeline = Timeline::new(&data);
        let score = Score::compose(&data, &timeline);
        let named = |pitch: i32| ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"][pitch.rem_euclid(12) as usize];
        let mut sheet = String::new();
        for m in &score.movements {
            sheet += &format!("{:6.3}  {} minor, {} a second\n", m.from, named(m.key), m.pulse);
        }
        for c in &score.chords {
            sheet += &format!("{:6.3}  {}\n", c.from, c.tones.map(named).join(" "));
        }
        for (note, release) in score.models.iter().zip(&data.releases) {
            let pitch = format!("{}{}", named(note.pitch), note.pitch / 12 - 1);
            sheet += &format!("{:6.3}  {pitch:<4} {:.2}  {:<8} {}\n", note.time, note.force, format!("{:?}", note.instrument), release.name);
        }
        expect![[r#"
              4.000  D minor, 1 a second
             16.000  F minor, 1 a second
              0.000  D F A C E
             12.000  C F G Bb D
             16.000  F Ab C Eb G
             22.000  Eb Ab Bb C# F
             34.000  Ab C Eb Bb F
              5.313  A3   1.00  Piano    Alder 1
              8.000  F3   0.73  Nylon    Birch 1
              8.062  E3   0.60  Breath   Cedar 1
             14.625  F4   1.00  Marimba  Dogwood 1
             16.500  C4   0.60  Breath   Elm 1
             18.031  Ab4  1.00  Piano    Alder 2
             18.094  C5   1.00  Nylon    Birch 2
             18.156  G4   0.66  Marimba  Dogwood 2
             21.625  Eb5  1.00  Tine     Cedar 2
             21.938  C5   0.67  Harp     Elm 2
        "#]]
        .assert_eq(&sheet);
    }

    #[test]
    fn a_better_model_is_another_note_and_in_time_with_its_beam() {
        let data = published();
        let timeline = Timeline::new(&data);
        let score = Score::compose(&data, &timeline);
        let sung: Vec<_> = data.releases.iter().zip(&score.models).filter_map(|(r, note)| Some((r.score()?, note.pitch))).collect();
        assert!(sung.windows(2).all(|pair| pair[0].0 == pair[1].0 || pair[0].1 != pair[1].1));
        // Broadcasting allows sound to be 45 ms early or 125 ms late (ITU-R BT.1359).
        assert!(score.models.iter().zip(&timeline.eruptions).all(|(note, eruption)| (-0.045..0.125).contains(&(note.time - eruption.time))));
    }

    #[test]
    fn sound() {
        let data = fixture();
        let timeline = Timeline::new(&data);
        let track = soundtrack(&data, &timeline).unwrap();
        // Whoever does the work, the sound is the same to the last bit.
        let pool = rayon::ThreadPoolBuilder::new().num_threads(2).build().unwrap();
        assert!(track == pool.install(|| soundtrack(&data, &timeline)).unwrap(), "two runs differ");

        let at = |seconds: f64| (seconds * RATE as f64).round() as usize;
        assert_eq!(track.each_ref().map(Vec::len), [at(timeline.duration); 2]);
        let loudness = master::measure(&track).unwrap();
        assert!((loudness.integrated - LOUDNESS).abs() < 0.1 && loudness.true_peak < CEILING + 0.1, "{loudness:?}");

        let level = |from: f64, to: f64| {
            let sides = track.iter().flat_map(|side| &side[at(from)..at(to)]);
            10.0 * (sides.map(|s| f64::from(*s).powi(2)).sum::<f64>() / (2 * (at(to) - at(from))) as f64).max(1e-12).log10()
        };
        // Everything stops at once, and the last moment is silence.
        let (before, after, end) =
            (level(timeline.stop - 0.5, timeline.stop), level(timeline.stop + 0.1, timeline.stop + 0.6), level(timeline.duration - 0.05, timeline.duration));
        assert!(before - after > 12.0 && end < -70.0, "{before:.1} dB, {after:.1} dB, {end:.1} dB");
    }

    /// What the sheet cannot tell is whether everybody plays: the level of every octave on both sides, in decibels.
    #[test]
    fn balance() {
        let data = fixture();
        let timeline = Timeline::new(&data);
        let track = soundtrack(&data, &timeline).unwrap();
        let level = |samples: &[f32], hz: f64| {
            let mut octave = instruments::Filter::default();
            let power: f64 = samples.iter().map(|s| octave.next(f64::from(*s), hz, 1.4).1.powi(2)).sum();
            10.0 * (power / samples.len() as f64).log10()
        };
        let octaves = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
        let parts = [0.0, timeline.start, timeline.start + YEAR, timeline.stop, timeline.ending.closing[0], timeline.ending.title, timeline.duration];
        let mut table = format!("seconds      {}\n", octaves.map(|hz| format!("{hz:>6}")).concat());
        for part in parts.windows(2) {
            let [from, to] = [part[0], part[1]].map(|seconds| (seconds * RATE as f64) as usize);
            for (name, side) in ["left", "right"].into_iter().zip(&track) {
                let levels = octaves.map(|hz| format!("{:6.1}", level(&side[from..to], f64::from(hz))));
                table += &format!("{:>2.0}-{:<4.0}{name:<6}{}\n", part[0], part[1], levels.concat());
            }
        }
        expect![[r#"
            seconds          31    62   125   250   500  1000  2000  4000  8000 16000
             0-4   left   -44.6 -37.2 -32.2 -31.5 -35.4 -39.2 -43.8 -50.5 -57.6 -67.3
             0-4   right  -44.5 -37.0 -32.2 -31.9 -35.8 -40.3 -43.9 -50.1 -57.3 -67.0
             4-16  left   -28.8 -21.5 -21.2 -22.3 -25.5 -30.4 -36.2 -42.6 -49.6 -59.2
             4-16  right  -28.8 -21.5 -21.1 -21.9 -25.4 -30.6 -36.1 -42.3 -49.3 -58.9
            16-22  left   -25.8 -20.7 -18.8 -18.2 -18.8 -21.9 -26.2 -30.4 -36.4 -46.8
            16-22  right  -25.6 -20.6 -18.5 -18.0 -19.2 -22.1 -26.5 -30.5 -36.6 -47.0
            22-28  left   -39.0 -31.3 -29.1 -23.6 -25.4 -29.3 -35.0 -41.8 -48.7 -58.3
            22-28  right  -40.9 -33.2 -30.9 -25.4 -26.2 -30.0 -35.8 -42.4 -49.2 -58.9
            28-34  left   -23.9 -20.5 -24.7 -25.3 -27.0 -30.6 -33.9 -39.3 -46.6 -56.6
            28-34  right  -23.9 -20.5 -24.7 -25.5 -27.0 -30.9 -33.9 -39.4 -46.7 -56.7
            34-40  left   -26.4 -27.9 -26.3 -25.0 -26.0 -29.6 -34.9 -41.7 -48.8 -58.5
            34-40  right  -26.3 -27.2 -25.0 -24.3 -25.8 -29.8 -35.4 -42.1 -49.1 -58.7
        "#]]
        .assert_eq(&table);
    }
}

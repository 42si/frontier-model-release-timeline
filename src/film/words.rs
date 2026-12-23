//! Everything written on the screen. Type lives on the dark side of the rim or in the corners,
//! never across the beams.

use std::f32::consts::{FRAC_PI_2, PI};

use anyhow::Result;

use super::camera::{Shape, View};
use super::light::{Light, Rgb, mix, scale};
use super::text::{Font, Line, Place};
use crate::calendar::Date;
use crate::data::Dataset;
use crate::ease::{lerp, out_expo, smooth, smoother, window};
use crate::script::{Script, days};
use crate::timeline::{OPENING, Timeline};

const THIN: u16 = 300;
const TEXT: u16 = 500;
const NAME: u16 = 550;

const INK: Rgb = [0.93, 0.95, 1.0];
const MONTHS: [&str; 12] = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];

/// Seconds for the names to move down by one line.
const FALL: f64 = 0.36;
/// Each name is this much smaller than the one above it.
const SHRINK: f64 = 0.80;

/// Where things go, in design pixels. Pairs run from the closed ring to the flat horizon.
struct Layout {
    name_size: (f64, f64),
    name_depth: (f64, f64),
    /// Names in view before the last one has faded.
    name_lines: (f64, f64),
    /// Depth of the headline figure's baseline under the rim, and its size.
    figure: ((f64, f64), (f64, f64)),
    legend: Legend,
    opening: f32,
    title: f32,
}

enum Legend {
    /// Rows from the bottom left corner.
    Column { x: f32, y: f32 },
    /// One centred row.
    Row { y: f32 },
}

const LANDSCAPE: Layout = Layout {
    name_size: (30.0, 60.0),
    name_depth: (108.0, 186.0),
    name_lines: (5.4, 3.7),
    figure: ((458.0, 548.0), (116.0, 112.0)),
    legend: Legend::Column { x: 72.0, y: 1008.0 },
    opening: 850.0,
    title: 812.0,
};

const PORTRAIT: Layout = Layout {
    name_size: (34.0, 70.0),
    name_depth: (118.0, 204.0),
    name_lines: (5.4, 4.6),
    figure: ((482.0, 690.0), (124.0, 150.0)),
    legend: Legend::Row { y: 1530.0 },
    opening: 1130.0,
    title: 1090.0,
};

pub struct Words {
    font: Font,
    layout: Layout,
    names: Vec<Name>,
    marks: Vec<Mark>,
    gaps: Vec<Gap>,
    /// Days between models over the trailing year, from the day the first year was complete.
    figures: Vec<(f64, Line)>,
    figure_words: [Line; 2],
    opening: [Line; 2],
    years: Vec<Year>,
    years_unit: Line,
    closing: [Line; 2],
    title: Line,
    credits: [Line; 3],
    legend: Vec<(Line, Rgb)>,
    height_note: Line,
}

struct Name {
    time: f64,
    lab: usize,
    color: Rgb,
    line: Line,
}

/// The first day of a month, cut into the ring.
struct Mark {
    day: f64,
    month: Line,
    /// Present on 1 January.
    year: Option<Line>,
    /// Month and year, shown under the present moment while this month lasts.
    date: [Line; 2],
}

/// The days between two neighbouring release dates.
struct Gap {
    from: f64,
    to: f64,
    line: Line,
}

struct Year {
    middle: f64,
    name: Line,
    figure: Line,
}

impl Words {
    pub fn new(data: &Dataset, timeline: &Timeline, shape: Shape, colors: &[Rgb]) -> Result<Self> {
        let font = Font::new(&[THIN, TEXT, NAME])?;
        let day_of = |date: Date| f64::from(date.days_since(timeline.first_day));
        let text = |t: &str| font.line(t, TEXT, 0.0);

        let names = data
            .releases
            .iter()
            .zip(&timeline.eruptions)
            .map(|(release, eruption)| {
                let lab = data.labs.iter().position(|l| l.id == release.lab).expect("validated");
                Name { time: eruption.time, lab, color: colors[lab], line: font.line(&release.name, NAME, -0.008) }
            })
            .collect();

        let marks = (data.start_date.year()..=data.end_date.year())
            .flat_map(|year| MONTHS.iter().zip(1..).map(move |(month, number)| (year, *month, number)))
            .map(|(year, month, number)| Mark {
                day: day_of(Date::from_ymd(year, number, 1).expect("first of a month")),
                month: font.line(month, TEXT, 0.14),
                year: (number == 1).then(|| font.line(&year.to_string(), TEXT, 0.08)),
                date: [font.line(month, TEXT, 0.14), font.line(&year.to_string(), TEXT, 0.10)],
            })
            .collect();

        let mut dates: Vec<f64> = timeline.eruptions.iter().map(|e| e.day).collect();
        dates.dedup();
        let gaps = dates.windows(2).map(|w| Gap { from: w[0], to: w[1], line: font.count(&days(w[1] - w[0]), TEXT) }).collect();

        let mut figures: Vec<(f64, String)> = Vec::new();
        let first_full = data.start_date.plus_days(364);
        for date in (0..=data.end_date.days_since(first_full)).map(|i| first_full.plus_days(i)) {
            let models = data.models_in_window(date, 365);
            if models > 0 {
                let figure = (365.0 / models as f64).round().to_string();
                if figures.last().is_none_or(|f| f.1 != figure) {
                    figures.push((day_of(date) + 1.0, figure));
                }
            }
        }

        let years = data.years();
        let paced: Vec<_> = years.iter().filter_map(|y| Some((y.year, y.days_per_model?))).collect();
        let script = Script::new(data);
        Ok(Self {
            layout: match shape {
                Shape::Landscape => LANDSCAPE,
                Shape::Portrait => PORTRAIT,
            },
            names,
            marks,
            gaps,
            figures: figures.into_iter().map(|(day, f)| (day, font.line(&f, THIN, -0.045))).collect(),
            figure_words: [text("a new model every"), text("days")],
            opening: script.opening.each_ref().map(|line| text(line)),
            years: paced
                .iter()
                .map(|&(year, figure)| Year {
                    middle: day_of(Date::new_year(year)) + 182.5,
                    name: font.line(&year.to_string(), TEXT, 0.08),
                    figure: font.line(&figure.round().to_string(), THIN, -0.045),
                })
                .collect(),
            years_unit: text("days per model"),
            closing: script.closing.each_ref().map(|line| text(line)),
            title: font.line(&script.title, TEXT, 0.40),
            credits: script.credits.each_ref().map(|line| text(line)),
            legend: data.labs.iter().zip(colors).map(|(lab, &color)| (text(&lab.name), color)).collect(),
            height_note: text("Height: capability index"),
            font,
        })
    }

    /// Everything but the names. Printed after the glare has been added, so that it stays crisp.
    pub fn print(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let ending = &timeline.ending;
        if time >= ending.title {
            return self.title(view, time - ending.title, light);
        }
        self.engraving(view, time, timeline, light);
        if (timeline.start..timeline.stop + 1.0).contains(&time) {
            self.gaps(view, time, timeline, light);
        }
        self.figure(view, time, timeline, light);
        self.legend(view, time, timeline, light);
        self.opening(view, time, light);
        if time >= ending.years {
            self.epilogue(view, time, timeline, light);
        }
    }

    /// Months and years, cut into the ring like the bezel of a watch. The month at the top is
    /// written out under the present moment, and the engraved ones make way for it.
    fn engraving(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let shown = smooth(timeline.start - 1.0, timeline.start + 0.4, time) as f32;
        if shown <= 0.0 {
            return;
        }
        let px = view.unit * view.zoom;
        let month_length = 30.44 * view.px_per_day / px;
        let months = shown * smooth(150.0, 240.0, f64::from(month_length)) as f32;
        let depth = 34.0;
        for mark in &self.marks {
            let angle = view.angle_of(mark.day);
            let offset = angle * view.radius / px;
            if month_length > 60.0 && offset.abs() > 1500.0 {
                continue;
            }
            // Light from the present moment falls on the metal.
            let ink = 0.12 + 0.10 * f32::from(u8::from(mark.day <= view.day)) + 0.26 * (-(offset / 300.0).powi(2)).exp();
            let length = if mark.year.is_some() { 16.0 } else { 8.0 };
            tick(view, angle, -4.0 * px, -(4.0 + length) * px, 0.9 * px, scale(INK, shown * ink * 1.5), light);
            let clear = smooth(110.0, 210.0, f64::from((offset + 24.0).abs())) as f32;
            if months * clear > 0.01 {
                let turn = angle + 8.0 * px / view.radius;
                let (x, y) = view.point(turn, -depth * px);
                let place = Place { x, y, size: 16.0 * px, turn, align: 0.0 };
                match &mark.year {
                    Some(year) => self.font.draw(year, Place { size: 19.0 * px, ..place }, scale(INK, months * clear * ink * 1.8), light),
                    None => self.font.draw(&mark.month, place, scale(INK, months * clear * ink), light),
                }
            }
        }

        // From afar only the years are named, each in the middle of its own arc.
        let ending = timeline.ending.years;
        let far = shown * (1.0 - smooth(80.0, 145.0, f64::from(month_length)) as f32) * (1.0 - smooth(ending - 0.8, ending, time)) as f32;
        for year in &self.years {
            let angle = view.angle_of(year.middle);
            let begun = smooth(-20.0, 40.0, view.day - (year.middle - 182.5)) as f32;
            let clear = if timeline.is_turning(time) { smooth(0.26, 0.42, f64::from(angle.abs())) as f32 } else { 1.0 };
            let ink = far * begun * clear * 0.34;
            if ink > 0.005 {
                // Letters stay upright: the lower half of the ring reads from outside.
                let below = angle.abs() > FRAC_PI_2;
                let (x, y) = view.point(angle, -(if below { 24.0 } else { 37.0 }) * px);
                let turn = if below { angle + PI } else { angle };
                self.font.draw(&year.name, Place { x, y, size: 18.0 * px, turn, align: 0.5 }, scale(INK, ink), light);
            }
        }

        let now = shown * (1.0 - smooth(timeline.stop + 0.2, timeline.stop + 1.0, time)) as f32;
        if now > 0.0 {
            let i = self.marks.partition_point(|m| m.day <= view.day + 1e-6).max(1) - 1;
            let mark = &self.marks[i];
            let fresh = (-(view.day - mark.day) / (0.35 * timeline.days_per_second)).exp() as f32;
            // The present moment passes between the two words.
            for (word, side, align) in [(&mark.date[0], -1.0, 1.0), (&mark.date[1], 1.0, 0.0)] {
                let place = Place { x: view.cx + side * 13.0 * px, y: view.top() + (depth + 3.0) * px, size: 18.0 * px, turn: 0.0, align };
                self.font.draw(word, place, scale(INK, now * (0.62 + 0.35 * fresh)), light);
            }
        }
    }

    /// Dimension lines between neighbouring release dates; the last one is still growing.
    fn gaps(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let u = view.unit;
        let room = smooth(110.0, 200.0, f64::from(30.44 * view.px_per_day / u)) as f32;
        let shown = room * (1.0 - smooth(timeline.stop, timeline.stop + 0.6, time)) as f32;
        if shown <= 0.0 {
            return;
        }
        let depth = 64.0 * u;
        let size = 21.0 * u;
        for gap in self.gaps.iter().take_while(|g| g.from <= view.day) {
            let open = gap.to > view.day;
            let (a, b) = (view.angle_of(gap.from), view.angle_of(gap.to.min(view.day)));
            if b * view.radius < -1300.0 * u {
                continue;
            }
            let running;
            let line = if open {
                running = self.font.count(&days((view.day - gap.from).floor()), TEXT);
                &running
            } else {
                &gap.line
            };
            let age = ((view.day - gap.to) / timeline.days_per_second).max(0.0) as f32;
            let ink = shown * if open { 0.70 } else { 0.26 + 0.55 * (-age / 0.7).exp() };
            let length = (b - a) * view.radius;
            let text = line.width * size;
            // The words need room for themselves and for a stub of line on both sides.
            let fits = smooth(f64::from(text + 26.0 * u), f64::from(text + 60.0 * u), f64::from(length)) as f32;
            let drawn = smooth(f64::from(20.0 * u), f64::from(44.0 * u), f64::from(length)) as f32;
            let color = scale(INK, ink * drawn);
            let (inset, middle) = (6.0 * u / view.radius, (a + b) * 0.5);
            let hole = ((text * 0.5 + 11.0 * u) / view.radius).min((b - a) * 0.5 - inset).max(0.0);
            arc(view, a + inset, middle - hole, -depth, 0.8 * u, scale(color, 0.7), light);
            arc(view, middle - hole, middle + hole, -depth, 0.8 * u, scale(color, 0.7 * (1.0 - fits)), light);
            arc(view, middle + hole, b - inset, -depth, 0.8 * u, scale(color, 0.7), light);
            tick(view, a + inset, -depth - 4.0 * u, -depth + 4.0 * u, 0.8 * u, color, light);
            if !open {
                tick(view, b - inset, -depth - 4.0 * u, -depth + 4.0 * u, 0.8 * u, color, light);
            }
            if fits > 0.01 {
                let (x, y) = view.point(middle, -depth - 0.35 * size);
                self.font.draw(line, Place { x, y, size, turn: middle, align: 0.5 }, scale(color, fits * 1.15), light);
            }
        }
    }

    /// The newest name under the present moment, the earlier ones falling away towards the centre.
    /// They are light themselves, and belong in the exposure.
    pub fn names(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let u = f64::from(view.unit);
        let radius = f64::from(view.radius) / u;
        let flat = smoother(400.0, 1900.0, radius);
        let size = lerp(self.layout.name_size.0, self.layout.name_size.1, flat);
        let first = lerp(self.layout.name_depth.0, self.layout.name_depth.1, flat);
        // Once the ring stops there is nothing to hold them, and the names drop into the middle.
        let sink = smoother(timeline.stop + 0.10, timeline.stop + 1.50, time);
        let last = lerp(self.layout.name_lines.0, self.layout.name_lines.1, flat);
        let mut lines_below = 0.0;
        for name in self.names.iter().rev().skip_while(|n| n.time > time) {
            let age = time - name.time;
            let pushed = out_expo(age / FALL);
            // A new name starts half a line higher than where it settles.
            let place = lines_below - 0.5 * (1.0 - pushed) + 0.10 * (1.0 - (-age / 2.5).exp());
            lines_below += pushed;
            if place > last {
                break;
            }
            let shrink = SHRINK.powf(place);
            let depth = first + size * 1.30 * (1.0 - shrink) / (1.0 - SHRINK);
            let depth = depth + (radius.min(900.0) - depth) * sink;
            let size = size * shrink * lerp(1.0, 0.2, sink);
            // Never wider than the ring is at that height, inside its lettering.
            let inner = radius - 50.0 * (1.0 - flat);
            let chord = 2.0 * (inner * inner - (radius - depth + 0.8 * size).max(0.0).powi(2)).max(0.0).sqrt();
            let size = size.min(chord.min(1000.0) * 0.92 / f64::from(name.line.width));

            let flash = (-age / 0.14).exp() as f32;
            let warm = (-age / 1.0).exp() as f32;
            let place = place as f32;
            let seen = smooth(0.02, 0.13, age) as f32 * (1.0 - sink as f32).powi(2) * 0.78f32.powf(place.max(0.0));
            let seen = seen * (1.0 - smooth(last - 1.6, last, f64::from(place)) as f32);
            // White-hot at first, then the colour of its lab, then red.
            let own = mix(name.color, [0.80, 0.10, 0.03], 0.8 * smooth(1.2, last, f64::from(place)) as f32);
            let newest = 1.0 - smooth(0.2, 1.0, f64::from(place)) as f32;
            let color = mix(own, INK, (0.30 + 0.62 * newest).max(warm * 0.9));
            let place = Place { x: view.cx, y: ((f64::from(view.top()) / u + depth) * u) as f32, size: (size * u) as f32, turn: 0.0, align: 0.5 };
            self.font.draw(&name.line, place, scale(color, seen * (0.95 + 2.6 * flash)), light);
        }
    }

    /// The headline figure: how often a new model arrived over the last 365 days.
    fn figure(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let Some(first) = self.figures.first() else { return };
        let appears = timeline.start + first.0 / timeline.days_per_second;
        let leaves = timeline.ending.years - 0.9;
        let shown = window(appears, appears + 1.2, leaves, leaves + 0.8, time) as f32;
        if shown <= 0.0 {
            return;
        }
        let u = view.unit;
        let i = self.figures.partition_point(|f| f.0 <= view.day).max(1) - 1;
        let (since, line) = &self.figures[i];
        let age = (view.day - since) / timeline.days_per_second;
        let changed = (-age / 0.30).exp() as f32;
        let flat = smoother(400.0, 1900.0, f64::from(view.radius / (u * view.zoom)));
        let ((depth0, depth1), (size0, size1)) = self.layout.figure;
        let y = view.top() / u + lerp(depth0, depth1, flat) as f32;
        let size = lerp(size0, size1, flat) as f32;
        let [every, unit] = &self.figure_words;
        let small = 0.25 * size;
        let gap = 0.12 * size;
        // Digits and unit are centred as one; the width eases when a digit is lost.
        let width = |line: &Line| line.width * size + gap + unit.width * small;
        let before = self.figures[i.saturating_sub(1)].1.width;
        let settled = lerp(f64::from(before), f64::from(line.width), out_expo(age / 0.5)) as f32;
        let left = view.cx / u - (width(line) + (settled - line.width) * size) * 0.5;
        let at = |x: f32, y: f32, size: f32, align: f32| Place { x: x * u, y: y * u, size: size * u, turn: 0.0, align };
        self.font.draw(every, at(view.cx / u, y - 0.94 * size, small, 0.5), scale(INK, 0.55 * shown), light);
        self.font.draw(line, at(left, y, size, 0.0), scale(INK, shown * (0.95 + 0.9 * changed)), light);
        self.font.draw(unit, at(left + line.width * size + gap, y, small, 0.0), scale(INK, 0.55 * shown), light);
    }

    /// Lab colours. A lab's dot lights up when it releases.
    fn legend(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let leaves = timeline.ending.fall;
        let shown = window(timeline.start - 0.2, timeline.start + 1.0, leaves, leaves + 0.8, time) as f32;
        if shown <= 0.0 {
            return;
        }
        let u = view.unit;
        let (size, indent) = (21.0, 24.0);
        let width: f32 = self.legend.iter().map(|(line, _)| line.width * size + indent + 30.0).sum::<f32>() - 30.0;
        let (mut place, extent) = match self.layout.legend {
            Legend::Column { x, y } => {
                let height = 34.0 * (self.legend.len() - 1) as f32;
                ((x, y - height), (self.height_note.width * size + indent, height + 30.0))
            }
            Legend::Row { y } => (((light.width as f32 / u - width) * 0.5, y), (width, 68.0)),
        };
        let above = if matches!(self.layout.legend, Legend::Column { .. }) { 72.0 } else { 24.0 };
        // It steps aside while the rim and its beams sweep across it.
        let (left, top) = (place.0 * u - view.cx, (place.1 - above) * u - view.cy);
        let (right, bottom) = (left + extent.0 * u, top + (above + extent.1) * u);
        let nearest = left.max(0.0).max(-right).hypot(top.max(0.0).max(-bottom));
        let farthest = left.abs().max(right.abs()).hypot(top.abs().max(bottom.abs()));
        let inside = smooth(0.0, 90.0, f64::from((view.radius - farthest) / u - 40.0)) as f32;
        let outside = smooth(0.0, 90.0, f64::from((nearest - view.radius - view.tallest) / u)) as f32;
        let shown = shown * inside.max(outside);
        if shown <= 0.0 {
            return;
        }
        let origin = place;
        for (lab, (line, color)) in self.legend.iter().enumerate() {
            let (x, y) = place;
            let recent = self.names.iter().filter(|n| n.lab == lab && (0.0..1.5).contains(&(time - n.time)));
            let pulse = recent.map(|n| (-(time - n.time) / 0.30).exp()).sum::<f64>() as f32;
            light.spot((x + 5.0) * u, (y - 7.0) * u, 3.4 * u, scale(*color, shown * (1.7 + 3.5 * pulse)));
            let place_text = Place { x: (x + indent) * u, y: y * u, size: size * u, turn: 0.0, align: 0.0 };
            self.font.draw(line, place_text, scale(INK, shown * (0.42 + 0.45 * pulse.min(1.0))), light);
            match self.layout.legend {
                Legend::Column { .. } => place.1 += 34.0,
                Legend::Row { .. } => place.0 += line.width * size + indent + 30.0,
            }
        }

        // What the height of a beam means: a small beam, and the name of the index.
        let (x, y) = match self.layout.legend {
            Legend::Column { .. } => (origin.0, origin.1 - 44.0),
            Legend::Row { .. } => (light.width as f32 / u * 0.5 - (self.height_note.width * size + indent) * 0.5, origin.1 + 38.0),
        };
        stroke(18.0 * u, 0.7 * u.max(1.0), |v| ((x + 5.0) * u, (y + 2.0 - 18.0 * v) * u), 1.2 * u, scale(INK, 0.5 * shown), light);
        light.spot((x + 5.0) * u, (y - 16.0) * u, 1.7 * u, scale(INK, 1.4 * shown));
        self.font.draw(&self.height_note, Place { x: (x + indent) * u, y: y * u, size: size * u, turn: 0.0, align: 0.0 }, scale(INK, 0.42 * shown), light);
    }

    fn opening(&self, view: &View, time: f64, light: &mut Light) {
        for (line, (from, to)) in self.opening.iter().zip(OPENING) {
            let gain = window(from, from + 0.6, to - 0.5, to, time) as f32;
            let place = Place { x: view.cx, y: self.layout.opening * view.unit, size: 42.0 * view.unit, turn: 0.0, align: 0.5 };
            self.font.draw(line, place, scale(INK, 0.92 * gain), light);
        }
    }

    fn epilogue(&self, view: &View, time: f64, timeline: &Timeline, light: &mut Light) {
        let (u, ending) = (view.unit, &timeline.ending);
        let (x, y, r) = (view.cx, view.cy, view.radius);
        let centred = |x: f32, y: f32, size: f32| Place { x, y, size, turn: 0.0, align: 0.5 };

        // Each figure sits in its own year's part of the ring. A stop in the middle of a month counts as its
        // nearest end, so that a year all but complete leaves the figures level.
        let month = timeline.days_per_second;
        let within_month = (view.day / month).round() * month - view.day;
        let leave = ending.closing[0];
        for (i, year) in self.years.iter().enumerate() {
            let at = ending.years + i as f64;
            let shown = window(at, at + 0.30, leave - 0.7, leave - 0.2, time) as f32;
            if shown <= 0.0 {
                continue;
            }
            let turn = view.angle_of(year.middle - within_month);
            let (cx, cy) = (x + 0.56 * r * turn.sin(), y - 0.52 * r * turn.cos());
            let size = 0.33 * r;
            let flash = (-(time - at) / 0.30).exp() as f32;
            self.font.draw(&year.name, centred(cx, cy - 0.44 * size, 0.20 * size), scale(INK, 0.50 * shown), light);
            self.font.draw(&year.figure, centred(cx, cy + 0.48 * size, size), scale(INK, shown * (0.95 + 1.8 * flash)), light);
        }
        let unit = window(ending.years, ending.years + 0.6, leave - 0.7, leave - 0.2, time) as f32;
        self.font.draw(&self.years_unit, centred(x, y + 0.02 * r, 0.068 * r), scale(INK, 0.50 * unit), light);

        for ((line, from), to) in self.closing.iter().zip(ending.closing).zip([ending.closing[1], ending.title]) {
            let gain = window(from, from + 0.5, to - 0.5, to - 0.05, time) as f32;
            let size = (1.62 * r / (line.width * view.zoom)).min(30.0 * u);
            self.font.draw(line, centred(x, y + 0.3 * size, size), scale(INK, 0.95 * gain), light);
        }
    }

    /// `age` counts from the moment the first image returns.
    fn title(&self, view: &View, age: f64, light: &mut Light) {
        let u = view.unit;
        let widest = 0.86 * light.width as f32;
        let mut print = |line: &Line, drop: f32, size: f32, ink: f32, delay: f64| {
            let gain = smooth(delay, delay + 1.1, age) as f32;
            let place = Place { x: view.cx, y: (self.layout.title + drop) * u, size: (widest / line.width).min(size * u), turn: 0.0, align: 0.5 };
            self.font.draw(line, place, scale(INK, ink * gain), light);
        };
        print(&self.title, 0.0, 58.0, 0.95, 0.5);
        for (line, drop) in self.credits.iter().zip([66.0, 98.0, 130.0]) {
            print(line, drop, 20.0, 0.46, 1.1);
        }
    }
}

/// A short stroke pointing at the centre of the ring, between two heights.
fn tick(view: &View, angle: f32, from: f32, to: f32, width: f32, color: Rgb, light: &mut Light) {
    let pitch = 0.7 * width.max(1.0);
    stroke((to - from).abs(), pitch, |u| view.point(angle, from + (to - from) * u), width, color, light);
}

/// A stroke along the ring at a fixed height.
fn arc(view: &View, from: f32, to: f32, rise: f32, width: f32, color: Rgb, light: &mut Light) {
    let pitch = 0.7 * width.max(1.0);
    let length = (to - from) * (view.radius + rise);
    if length > 0.0 {
        stroke(length, pitch, |u| view.point(from + (to - from) * u, rise), width, color, light);
    }
}

/// Overlapping soft dots along a path: an evenly lit line without a rasteriser.
fn stroke(length: f32, pitch: f32, path: impl Fn(f32) -> (f32, f32), width: f32, color: Rgb, light: &mut Light) {
    if color.iter().all(|&c| c < 1e-3) {
        return;
    }
    let steps = (length / pitch).ceil().max(1.0);
    let color = scale(color, 0.56);
    for i in 0..=steps as usize {
        let (x, y) = path(i as f32 / steps);
        if (-4.0..light.width as f32 + 4.0).contains(&x) {
            light.spot(x, y, 0.5 * width.max(1.0), color);
        }
    }
}

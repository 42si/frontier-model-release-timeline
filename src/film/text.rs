//! Type: shaping and exact-coverage rasterising of the bundled variable font.

use std::collections::HashMap;
use std::ops::RangeInclusive;

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use anyhow::{Context, Result};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder, Tag};
use rustybuzz::{Face, Feature, UnicodeBuffer, Variation};

use super::light::{Light, Rgb};

static MANROPE: &[u8] = include_bytes!("../../assets/fonts/Manrope.ttf");
const WEIGHT_AXIS: Tag = Tag::from_bytes(b"wght");
const WEIGHTS: RangeInclusive<u16> = 200..=800;

/// Outlines in em units, y down.
enum Segment {
    Line(Point, Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
}

struct Style {
    face: Face<'static>,
    outlines: HashMap<u16, Vec<Segment>>,
}

/// The weights in use, with every outline ready.
pub struct Font {
    styles: HashMap<u16, Style>,
}

/// A shaped line of text at size 1, starting at the origin.
#[derive(Clone, Debug)]
pub struct Line {
    weight: u16,
    glyphs: Vec<(u16, f32)>,
    /// Advance width in ems.
    pub width: f32,
}

/// Where a line goes: its anchor point, size in pixels, clockwise turn, and which part of the
/// line sits on the anchor (0 the start, 0.5 the middle, 1 the end).
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub turn: f32,
    pub align: f32,
}

impl Font {
    pub fn new(weights: &[u16]) -> Result<Self> {
        let styles = weights
            .iter()
            .map(|&weight| {
                assert!(WEIGHTS.contains(&weight), "Manrope has no weight {weight}");
                let mut face = Face::from_slice(MANROPE, 0).context("the bundled font does not parse")?;
                face.set_variations(&[Variation { tag: WEIGHT_AXIS, value: f32::from(weight) }]);
                let outlines = (0..face.number_of_glyphs())
                    .map(|id| {
                        let mut pen =
                            Pen { em: 1.0 / f32::from(face.as_ref().units_per_em()), segments: Vec::new(), start: point(0.0, 0.0), at: point(0.0, 0.0) };
                        face.outline_glyph(GlyphId(id), &mut pen);
                        (id, pen.segments)
                    })
                    .collect();
                Ok((weight, Style { face, outlines }))
            })
            .collect::<Result<_>>()?;
        Ok(Self { styles })
    }

    /// Shapes `text` with `tracking` ems of extra space between letters.
    pub fn line(&self, text: &str, weight: u16, tracking: f32) -> Line {
        self.shape(text, weight, tracking, &[])
    }

    /// Like [`Font::line`], with figures of equal width, so that a running count does not jitter.
    pub fn count(&self, text: &str, weight: u16) -> Line {
        self.shape(text, weight, 0.0, &[Feature::new(Tag::from_bytes(b"tnum"), 1, ..)])
    }

    fn shape(&self, text: &str, weight: u16, tracking: f32, features: &[Feature]) -> Line {
        let face = &self.styles[&weight].face;
        let em = 1.0 / face.units_per_em() as f32;
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        let shaped = rustybuzz::shape(face, features, buffer);
        let mut x = 0.0;
        let glyphs = shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .map(|(info, position)| {
                let glyph = (info.glyph_id as u16, x + position.x_offset as f32 * em);
                x += position.x_advance as f32 * em + tracking;
                glyph
            })
            .collect();
        Line { weight, glyphs, width: (x - tracking).max(0.0) }
    }

    /// Adds a line of glowing type to the exposure.
    pub fn draw(&self, line: &Line, place: Place, color: Rgb, light: &mut Light) {
        let Place { x, y, size, turn, align } = place;
        if size <= 0.0 || color.iter().all(|&c| c <= 1e-4) {
            return;
        }
        let (sin, cos) = turn.sin_cos();
        let shift = -align * line.width;
        // Generous box: ascenders, descenders and side bearings all fit.
        let corners = [(shift - 0.3, -1.2), (shift + line.width + 0.3, -1.2), (shift - 0.3, 0.45), (shift + line.width + 0.3, 0.45)]
            .map(|(u, v)| (x + (u * cos - v * sin) * size, y + (u * sin + v * cos) * size));
        let low = |i: fn(&(f32, f32)) -> f32| corners.iter().map(i).fold(f32::INFINITY, f32::min).floor();
        let high = |i: fn(&(f32, f32)) -> f32| corners.iter().map(i).fold(f32::NEG_INFINITY, f32::max).ceil();
        let (x0, x1) = (low(|c| c.0), high(|c| c.0));
        let (y0, y1) = (low(|c| c.1).max(0.0), high(|c| c.1).min(light.height as f32));
        if x0 >= light.width as f32 || x1 <= 0.0 || y0 >= y1 {
            return;
        }
        // The rasteriser clips rows by itself, but takes a column out of range for one of the next row. So it gets
        // the full width, and what lies outside the picture is dropped below.
        let mut raster = Rasterizer::new((x1 - x0) as usize, (y1 - y0) as usize);
        let outlines = &self.styles[&line.weight].outlines;
        for &(glyph, offset) in &line.glyphs {
            let to = |p: Point| {
                let (u, v) = (p.x + offset + shift, p.y);
                point(x + (u * cos - v * sin) * size - x0, y + (u * sin + v * cos) * size - y0)
            };
            for segment in &outlines[&glyph] {
                match *segment {
                    Segment::Line(a, b) => raster.draw_line(to(a), to(b)),
                    Segment::Quad(a, b, c) => raster.draw_quad(to(a), to(b), to(c)),
                    Segment::Cubic(a, b, c, d) => raster.draw_cubic(to(a), to(b), to(c), to(d)),
                }
            }
        }
        let (left, top, stride, end) = (x0 as i32, y0 as usize, light.stride, light.width as i32);
        raster.for_each_pixel_2d(|px, py, coverage| {
            let column = left + px as i32;
            if coverage > 0.0 && (0..end).contains(&column) {
                let at = (top + py as usize) * stride + column as usize;
                for (plane, c) in light.planes.iter_mut().zip(color) {
                    plane[at] += c * coverage.min(1.0);
                }
            }
        });
    }
}

struct Pen {
    em: f32,
    segments: Vec<Segment>,
    start: Point,
    at: Point,
}

impl Pen {
    fn point(&self, x: f32, y: f32) -> Point {
        point(x * self.em, -y * self.em)
    }
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.start = self.point(x, y);
        self.at = self.start;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let to = self.point(x, y);
        self.segments.push(Segment::Line(self.at, to));
        self.at = to;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (control, to) = (self.point(x1, y1), self.point(x, y));
        self.segments.push(Segment::Quad(self.at, control, to));
        self.at = to;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, to) = (self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        self.segments.push(Segment::Cubic(self.at, a, b, to));
        self.at = to;
    }
    fn close(&mut self) {
        if self.at != self.start {
            self.segments.push(Segment::Line(self.at, self.start));
        }
        self.at = self.start;
    }
}

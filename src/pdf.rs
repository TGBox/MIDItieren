//! Filled vector shapes, text as outlines, and a small PDF document made from them.

use anyhow::{Context, Result};
use pdf_writer::{Content, Filter, Finish, Pdf, Rect, Ref, TextStr};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

/// A4 in points.
pub const PAGE: (f32, f32) = (595.0, 842.0);

/// Shapes with y pointing down, everything filled in black.
#[derive(Clone, Debug, Default)]
pub struct Canvas {
    segments: Vec<Segment>,
}

/// Coordinates are x and y in turn.
#[derive(Clone, Copy, Debug)]
enum Segment {
    Move([f32; 2]),
    Line([f32; 2]),
    Cubic([f32; 6]),
    /// Ends a part of a shape, such as the hole in a letter.
    Close,
    /// Fills everything since the last fill.
    Fill,
}

impl Canvas {
    fn points(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.segments.iter().flat_map(|segment| {
            let values: &[f32] = match segment {
                Segment::Move(p) | Segment::Line(p) => p,
                Segment::Cubic(p) => p,
                Segment::Close | Segment::Fill => &[],
            };
            values.as_chunks::<2>().0.iter().copied()
        })
    }

    /// Smallest and largest y, or None if nothing was drawn.
    pub fn y_range(&self) -> Option<(f32, f32)> {
        self.points().fold(None, |range, [_, y]| {
            let (low, high) = range.unwrap_or((y, y));
            Some((low.min(y), high.max(y)))
        })
    }

    #[cfg(all(test, windows))]
    pub fn x_range(&self) -> Option<(f32, f32)> {
        self.points().fold(None, |range, [x, _]| {
            let (low, high) = range.unwrap_or((x, x));
            Some((low.min(x), high.max(x)))
        })
    }

    /// Adds another drawing, scaled around its origin and then moved.
    pub fn place(&mut self, other: &Self, scale: [f32; 2], offset: [f32; 2]) {
        let map = |x: f32, y: f32| [x * scale[0] + offset[0], y * scale[1] + offset[1]];
        self.segments
            .extend(other.segments.iter().map(|segment| match *segment {
                Segment::Move([x, y]) => Segment::Move(map(x, y)),
                Segment::Line([x, y]) => Segment::Line(map(x, y)),
                Segment::Cubic([a, b, c, d, e, f]) => {
                    let (p, q, r) = (map(a, b), map(c, d), map(e, f));
                    Segment::Cubic([p[0], p[1], q[0], q[1], r[0], r[1]])
                }
                Segment::Close => Segment::Close,
                Segment::Fill => Segment::Fill,
            }));
    }

    pub fn polygon(&mut self, points: &[[f32; 2]]) {
        let Some((first, rest)) = points.split_first() else {
            return;
        };
        self.segments.push(Segment::Move(*first));
        self.segments
            .extend(rest.iter().copied().map(Segment::Line));
        self.segments.extend([Segment::Close, Segment::Fill]);
    }

    pub fn rect(&mut self, left: f32, top: f32, right: f32, bottom: f32) {
        self.polygon(&[[left, top], [right, top], [right, bottom], [left, bottom]]);
    }

    /// A closed shape made of curves, each given by two control points and its end.
    pub fn curves(&mut self, start: [f32; 2], curves: &[[f32; 6]]) {
        self.segments.push(Segment::Move(start));
        self.segments
            .extend(curves.iter().copied().map(Segment::Cubic));
        self.segments.extend([Segment::Close, Segment::Fill]);
    }

    /// A tilted ellipse with an optional hole. Each ellipse is `(rx, ry, tilt)`.
    pub fn ellipse(&mut self, center: [f32; 2], outer: [f32; 3], hole: Option<[f32; 3]>) {
        // The hole runs the other way round and therefore stays empty.
        self.add_ellipse(center, outer, 1.0);
        if let Some(hole) = hole {
            self.add_ellipse(center, hole, -1.0);
        }
        self.segments.push(Segment::Fill);
    }

    fn add_ellipse(&mut self, center: [f32; 2], [rx, ry, tilt]: [f32; 3], turn: f32) {
        /// Makes four cubic curves look like a circle.
        const K: f32 = 0.5523;
        let (sin, cos) = tilt.sin_cos();
        let at = |x: f32, y: f32| {
            let (x, y) = (x * rx, y * ry * turn);
            [center[0] + x * cos - y * sin, center[1] + x * sin + y * cos]
        };
        self.segments.push(Segment::Move(at(1.0, 0.0)));
        for [a, b, c] in [
            [(1.0, K), (K, 1.0), (0.0, 1.0)],
            [(-K, 1.0), (-1.0, K), (-1.0, 0.0)],
            [(-1.0, -K), (-K, -1.0), (0.0, -1.0)],
            [(K, -1.0), (1.0, -K), (1.0, 0.0)],
        ] {
            let (a, b, c) = (at(a.0, a.1), at(b.0, b.1), at(c.0, c.1));
            self.segments
                .push(Segment::Cubic([a[0], a[1], b[0], b[1], c[0], c[1]]));
        }
        self.segments.push(Segment::Close);
    }

    fn write(&self, content: &mut Content) {
        // A hundredth of a point is finer than any printer.
        let x = |v: f32| (v * 100.0).round() / 100.0;
        let y = |v: f32| ((PAGE.1 - v) * 100.0).round() / 100.0;
        for segment in &self.segments {
            match *segment {
                Segment::Move(p) => content.move_to(x(p[0]), y(p[1])),
                Segment::Line(p) => content.line_to(x(p[0]), y(p[1])),
                Segment::Cubic(p) => {
                    content.cubic_to(x(p[0]), y(p[1]), x(p[2]), y(p[3]), x(p[4]), y(p[5]))
                }
                Segment::Close => content.close_path(),
                Segment::Fill => content.fill_nonzero(),
            };
        }
    }
}

/// Collects the outline of a glyph, scaled and moved to its place.
struct Outline<'a> {
    canvas: &'a mut Canvas,
    scale: f32,
    offset: [f32; 2],
    last: [f32; 2],
}

impl Outline<'_> {
    fn map(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.offset[0] + x * self.scale,
            self.offset[1] - y * self.scale,
        ]
    }
}

impl OutlineBuilder for Outline<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = self.map(x, y);
        self.canvas.segments.push(Segment::Move(self.last));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.last = self.map(x, y);
        self.canvas.segments.push(Segment::Line(self.last));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        // PDF only knows cubic curves.
        let (from, mid, to) = (self.last, self.map(x1, y1), self.map(x, y));
        let toward = |p: [f32; 2], i: usize| p[i] + (mid[i] - p[i]) * 2.0 / 3.0;
        self.canvas.segments.push(Segment::Cubic([
            toward(from, 0),
            toward(from, 1),
            toward(to, 0),
            toward(to, 1),
            to[0],
            to[1],
        ]));
        self.last = to;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b, c) = (self.map(x1, y1), self.map(x2, y2), self.map(x, y));
        self.canvas
            .segments
            .push(Segment::Cubic([a[0], a[1], b[0], b[1], c[0], c[1]]));
        self.last = c;
    }

    fn close(&mut self) {
        self.canvas.segments.push(Segment::Close);
    }
}

/// A font file. Glyphs are drawn as shapes, so no font has to be put into the PDF.
pub struct Font<'a> {
    face: Face<'a>,
}

impl<'a> Font<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let face = Face::parse(bytes, 0).context("Die Schriftart ist nicht lesbar")?;
        Ok(Self { face })
    }

    fn glyphs<'s>(&'s self, text: &'s str) -> impl Iterator<Item = (GlyphId, f32)> + 's {
        text.chars()
            .filter_map(|c| {
                let glyph = self.face.glyph_index(c);
                glyph.or_else(|| self.face.glyph_index('?'))
            })
            .map(|glyph| {
                let advance = self.face.glyph_hor_advance(glyph).unwrap_or(0);
                (glyph, f32::from(advance))
            })
    }

    fn scale(&self, size: f32) -> f32 {
        size / f32::from(self.face.units_per_em())
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        self.glyphs(text).map(|g| g.1).sum::<f32>() * self.scale(size)
    }

    /// Writes text that starts at `x` on a baseline.
    pub fn text(&self, canvas: &mut Canvas, text: &str, size: f32, x: f32, baseline: f32) {
        let scale = self.scale(size);
        let mut x = x;
        for (glyph, advance) in self.glyphs(text) {
            let mut outline = Outline {
                canvas: &mut *canvas,
                scale,
                offset: [x, baseline],
                last: [x, baseline],
            };
            if self.face.outline_glyph(glyph, &mut outline).is_some() {
                canvas.segments.push(Segment::Fill);
            }
            x += advance * scale;
        }
    }

    /// Outline of one symbol with its top left corner at the origin, and its width.
    pub fn symbol(&self, symbol: char, height: f32) -> Result<(Canvas, f32)> {
        let missing = || {
            format!(
                "Die Schriftart enthält das Zeichen U+{:04X} nicht",
                symbol as u32
            )
        };
        let glyph = self.face.glyph_index(symbol).with_context(missing)?;
        let bounds = self.face.glyph_bounding_box(glyph).with_context(missing)?;
        let scale = height / f32::from(bounds.height()).max(1.0);
        let mut canvas = Canvas::default();
        let offset = [
            -f32::from(bounds.x_min) * scale,
            f32::from(bounds.y_max) * scale,
        ];
        let mut outline = Outline {
            canvas: &mut canvas,
            scale,
            offset,
            last: offset,
        };
        let outlined = self.face.outline_glyph(glyph, &mut outline);
        outlined.with_context(missing)?;
        canvas.segments.push(Segment::Fill);
        Ok((canvas, f32::from(bounds.width()) * scale))
    }
}

/// Builds a PDF with one A4 page per canvas.
pub fn document(title: &str, pages: &[Canvas]) -> Result<Vec<u8>> {
    const LEVEL: u8 = 6;
    let (catalog, tree, info) = (Ref::new(1), Ref::new(2), Ref::new(3));
    let first = 4;
    let count = i32::try_from(pages.len()).context("Zu viele Seiten")?;
    let page_ref = |index: i32| Ref::new(first + 2 * index);

    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(tree);
    pdf.document_info(info)
        .title(TextStr(title))
        .creator(TextStr("MIDItieren"));
    pdf.pages(tree)
        .kids((0..count).map(page_ref))
        .count(count)
        .media_box(Rect::new(0.0, 0.0, PAGE.0, PAGE.1));
    for (index, canvas) in (0..count).zip(pages) {
        let content_ref = Ref::new(first + 2 * index + 1);
        let mut page = pdf.page(page_ref(index));
        page.parent(tree).contents(content_ref).resources();
        page.finish();
        let mut content = Content::new();
        canvas.write(&mut content);
        let data = content.finish();
        let data = miniz_oxide::deflate::compress_to_vec_zlib(data.as_slice(), LEVEL);
        pdf.stream(content_ref, &data).filter(Filter::FlateDecode);
    }
    Ok(pdf.finish())
}

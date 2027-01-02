//! Lays out a song as printable sheet music on A4 pages.

use crate::music::{self, Names};
use crate::pdf::{self, Canvas, Font, PAGE};
use crate::reading::Clef;
use crate::rhythm::Meter;
use crate::score::{Bar, Event, Grid, Score, QUARTER};
use crate::song::{transposition_text, Song};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// Distance between two staff lines in points. All other sizes are multiples of it.
const S: f32 = 5.0;
const MARGIN: f32 = 42.0;
const RIGHT: f32 = PAGE.0 - MARGIN;
const BOTTOM: f32 = PAGE.1 - MARGIN;
const STAFF_HEIGHT: f32 = 4.0 * S;
const LINE_WIDTH: f32 = 0.11 * S;
const STEM_WIDTH: f32 = 0.13 * S;
/// Half the width of a note head, where the stem is attached.
const HEAD: f32 = 0.62 * S;
const STEM_LENGTH: f32 = 3.4 * S;
const LABEL_SIZE: f32 = 1.5 * S;
const METER_SIZE: f32 = 2.7 * S;
/// Space before the first note of a bar.
const BAR_START: f32 = 1.3 * S;

/// Additions to the notes, chosen by the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PrintOptions {
    pub names: bool,
    pub fingers: bool,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            names: true,
            fingers: false,
        }
    }
}

/// Creates a PDF file with the whole song.
pub fn sheet_pdf(song: &Song, names: Names, options: PrintOptions) -> Result<Vec<u8>> {
    // Both fonts ship with Windows and are used by the window as well.
    let read = |path| std::fs::read(path).context("Die Windows-Schriftarten fehlen");
    let text = read("C:/Windows/Fonts/segoeui.ttf")?;
    let symbols = read("C:/Windows/Fonts/seguisym.ttf")?;
    let score = Score::new(song)?;
    let title = names.text(&song.title);
    let engraver = Engraver {
        score: &score,
        fifths: song.fifths,
        names,
        options,
        text: Font::parse(&text)?,
        symbols: Symbols::new(&Font::parse(&symbols)?)?,
    };
    pdf::document(&title, &engraver.pages(song, &title)?)
}

/// A music symbol with its top left corner at the origin.
struct Symbol {
    shape: Canvas,
    width: f32,
    height: f32,
}

impl Symbol {
    fn new(font: &Font<'_>, symbol: char, spaces: f32) -> Result<Self> {
        let height = spaces * S;
        let (shape, width) = font.symbol(symbol, height)?;
        Ok(Self {
            shape,
            width,
            height,
        })
    }

    /// Draws the symbol with its left edge at `x` and its middle at `y`.
    fn centered(&self, canvas: &mut Canvas, x: f32, y: f32) {
        canvas.place(&self.shape, [1.0; 2], [x, y - self.height / 2.0]);
    }
}

struct Symbols {
    treble: Symbol,
    bass: Symbol,
    sharp: Symbol,
    flat: Symbol,
    natural: Symbol,
    /// Quarter, eighth, sixteenth and thirty-second.
    rests: [Symbol; 4],
    brace: Symbol,
    quarter: Symbol,
}

impl Symbols {
    fn new(font: &Font<'_>) -> Result<Self> {
        let symbol = |c, spaces| Symbol::new(font, c, spaces);
        Ok(Self {
            treble: symbol('\u{1D11E}', 7.0)?,
            bass: symbol('\u{1D122}', 3.3)?,
            sharp: symbol('\u{266F}', 2.7)?,
            flat: symbol('\u{266D}', 2.3)?,
            natural: symbol('\u{266E}', 2.7)?,
            rests: [
                symbol('\u{1D13D}', 2.9)?,
                symbol('\u{1D13E}', 1.9)?,
                symbol('\u{1D13F}', 2.8)?,
                symbol('\u{1D140}', 3.7)?,
            ],
            brace: symbol('{', 1.0)?,
            quarter: symbol('\u{2669}', 2.4)?,
        })
    }

    fn accidental(&self, kind: i32) -> &Symbol {
        match kind {
            0 => &self.natural,
            k if k > 0 => &self.sharp,
            _ => &self.flat,
        }
    }

    fn accidental_width(&self, kind: i32) -> f32 {
        self.accidental(kind).width * kind.unsigned_abs().max(1) as f32
    }

    /// Draws an accidental with its left edge at `x` for a note at height `y`.
    fn draw_accidental(&self, canvas: &mut Canvas, kind: i32, x: f32, y: f32) {
        let symbol = self.accidental(kind);
        // The belly of a flat is at the note, not its middle.
        let y = if kind < 0 { y - 0.55 * S } else { y };
        for index in 0..kind.unsigned_abs().max(1) {
            symbol.centered(canvas, x + index as f32 * symbol.width, y);
        }
    }
}

struct PlacedHead {
    step: i32,
    /// Offset from the column of the chord.
    dx: f32,
    /// Kind and left edge of an accidental.
    accidental: Option<(i32, f32)>,
}

/// A chord or rest with everything that does not depend on the horizontal layout.
struct Placed<'a> {
    event: &'a Event,
    heads: Vec<PlacedHead>,
    up: bool,
    /// Number of chords that share a beam, given at the first of them.
    group: usize,
    /// Only the upper voice of two writes its rests, moved up.
    shared: bool,
}

/// Room that a column needs on both sides of its notes.
#[derive(Clone, Copy, Default)]
struct Extent {
    left: f32,
    right: f32,
}

struct PlacedBar<'a> {
    bar: &'a Bar,
    /// Per staff the events of both voices.
    staves: Vec<[Vec<Placed<'a>>; 2]>,
    /// All ticks at which something starts.
    columns: BTreeMap<u32, Extent>,
}

/// Names or fingers above or below a column.
struct Label {
    x: f32,
    lines: Vec<String>,
}

struct Engraver<'a> {
    score: &'a Score,
    fifths: i32,
    names: Names,
    options: PrintOptions,
    text: Font<'a>,
    symbols: Symbols,
}

impl Engraver<'_> {
    fn pages(&self, song: &Song, title: &str) -> Result<Vec<Canvas>> {
        let bars: Vec<PlacedBar<'_>> = self.score.bars.iter().map(|b| self.place(b)).collect();
        let mut pages = Vec::new();
        let mut page = Canvas::default();
        let mut y = self.title(&mut page, song, title);
        let mut is_empty = true;
        let mut start = 0;
        while start < bars.len() {
            let left = MARGIN + self.header_width();
            let room = RIGHT - left;
            let mut end = start;
            let mut width = 0.0;
            while let Some(bar) = bars.get(end) {
                width += self.bar_width(bar, 1.0);
                if width > room && end > start {
                    break;
                }
                end += 1;
            }
            let is_last = end == bars.len();
            let system = self.system(&bars[start..end], left, start == 0, is_last);
            let (top, bottom) = system.y_range().unwrap_or_default();
            if y + bottom - top > BOTTOM && !is_empty {
                pages.push(std::mem::take(&mut page));
                y = MARGIN;
            }
            page.place(&system, [1.0; 2], [0.0, y - top]);
            y += bottom - top + 3.5 * S;
            is_empty = false;
            start = end;
        }
        pages.push(page);
        let count = pages.len();
        for (index, page) in pages.iter_mut().enumerate().filter(|_| count > 1) {
            let text = format!("{title} – Seite {} von {count}", index + 1);
            self.centered(page, &text, 8.0, PAGE.0 / 2.0, PAGE.1 - 22.0);
        }
        Ok(pages)
    }

    fn centered(&self, canvas: &mut Canvas, text: &str, size: f32, x: f32, baseline: f32) {
        let x = x - self.text.width(text, size) / 2.0;
        self.text.text(canvas, text, size, x, baseline);
    }

    /// Draws title and tempo, returns where the first system may start.
    fn title(&self, page: &mut Canvas, song: &Song, title: &str) -> f32 {
        const SIZE: f32 = 20.0;
        let room = RIGHT - MARGIN;
        let size = SIZE * (room / self.text.width(title, SIZE).max(1.0)).min(1.0);
        self.centered(page, title, size, PAGE.0 / 2.0, MARGIN + 16.0);
        let baseline = MARGIN + 42.0;
        if let Some(bar) = self.score.bars.first() {
            self.tempo(page, bar, self.score.bpm, MARGIN, baseline);
        }
        if song.transposed != 0 {
            let text = format!("Transponiert: {}", transposition_text(song.transposed));
            let x = RIGHT - self.text.width(&text, 10.0);
            self.text.text(page, &text, 10.0, x, baseline);
        }
        baseline + 2.0 * S
    }

    /// Writes a tempo as note value and number.
    fn tempo(&self, canvas: &mut Canvas, bar: &Bar, bpm: f64, x: f32, baseline: f32) {
        // Compound meters count dotted quarters.
        let compound = bar.grid.beats.iter().all(|b| b.1 == 36);
        let bpm = if compound { bpm / 1.5 } else { bpm };
        let dot = if compound { "." } else { "" };
        let note = &self.symbols.quarter;
        canvas.place(&note.shape, [1.0; 2], [x, baseline - note.height]);
        let text = format!("{dot} = {bpm:.0}");
        self.text
            .text(canvas, &text, 10.0, x + note.width + 2.0, baseline);
    }

    /// Decides heads, accidentals, stems and beams of a bar.
    fn place<'b>(&self, bar: &'b Bar) -> PlacedBar<'b> {
        let mut columns: BTreeMap<u32, Extent> = BTreeMap::new();
        let staves = bar.staves.iter().zip(&self.score.clefs);
        let staves: Vec<_> = staves
            .map(|(voices, clef)| {
                let shared = voices.iter().all(|v| !v.is_empty());
                let middle = clef.bottom_step() + 4;
                let mut placed = [0, 1].map(|voice: usize| {
                    let forced = shared.then_some(voice == 0);
                    self.place_voice(&voices[voice], &bar.grid, middle, forced)
                });
                if shared {
                    separate_heads(&mut placed);
                }
                self.place_accidentals(&mut placed);
                placed
            })
            .collect();
        for placed in staves.iter().flatten().flatten() {
            let column = columns.entry(placed.event.start).or_default();
            let extent = self.extent(placed);
            column.left = column.left.max(extent.left);
            column.right = column.right.max(extent.right);
        }
        if self.options.names {
            for event in bar
                .staves
                .iter()
                .flatten()
                .flatten()
                .filter(|e| !e.tied_from)
            {
                let widths = event.heads.iter().map(|h| {
                    let name = self.names.class(h.pitch);
                    self.text.width(&name, LABEL_SIZE) / 2.0 + 0.1 * S
                });
                let half = widths.fold(0.0, f32::max);
                let column = columns.entry(event.start).or_default();
                column.left = column.left.max(half);
                column.right = column.right.max(half);
            }
        }
        PlacedBar {
            bar,
            staves,
            columns,
        }
    }

    fn place_voice<'b>(
        &self,
        events: &'b [Event],
        grid: &Grid,
        middle: i32,
        forced_up: Option<bool>,
    ) -> Vec<Placed<'b>> {
        let mut placed = Vec::with_capacity(events.len());
        while placed.len() < events.len() {
            let rest = &events[placed.len()..];
            let group = beam_group(rest, grid);
            let steps = || {
                rest[..group]
                    .iter()
                    .flat_map(|e| e.heads.iter().map(|h| h.spelled.step))
            };
            let low = steps().min().unwrap_or(middle);
            let high = steps().max().unwrap_or(middle);
            let up = forced_up.unwrap_or(high - middle < middle - low);
            for (index, event) in rest[..group].iter().enumerate() {
                placed.push(Placed {
                    event,
                    heads: place_heads(event, up),
                    up,
                    group: if index == 0 { group } else { 0 },
                    shared: forced_up.is_some(),
                });
            }
        }
        placed
    }

    /// Accidentals stay valid until the end of the bar, for all voices of a staff.
    fn place_accidentals(&self, voices: &mut [Vec<Placed<'_>>; 2]) {
        let mut active: HashMap<i32, i32> = HashMap::new();
        let mut order: Vec<&mut Placed<'_>> = voices.iter_mut().flatten().collect();
        order.sort_by_key(|p| p.event.start);
        for chords in order.chunk_by_mut(|a, b| a.event.start == b.event.start) {
            let leftmost = chords
                .iter()
                .flat_map(|c| c.heads.iter().map(|h| h.dx))
                .fold(0.0, f32::min);
            // Columns of accidentals from right to left: lowest step so far and width.
            let mut taken: Vec<(i32, f32)> = Vec::new();
            for chord in chords {
                let heads = chord.heads.iter_mut().zip(&chord.event.heads);
                for (head, written) in heads.rev() {
                    let spelled = written.spelled;
                    let signature = music::signature_accidental(spelled.letter(), self.fifths);
                    let current = active.get(&spelled.step).copied().unwrap_or(signature);
                    if chord.event.tied_from || current == spelled.accidental {
                        continue;
                    }
                    active.insert(spelled.step, spelled.accidental);
                    let width = self.symbols.accidental_width(spelled.accidental) + 0.15 * S;
                    let free = taken.iter().position(|t| (t.0 - spelled.step).abs() >= 6);
                    let column = free.unwrap_or(taken.len());
                    if column == taken.len() {
                        taken.push((spelled.step, width));
                    } else {
                        taken[column] = (spelled.step, taken[column].1.max(width));
                    }
                    let offset: f32 = taken[..=column].iter().map(|t| t.1).sum();
                    let left = leftmost - HEAD - 0.2 * S - offset;
                    head.accidental = Some((spelled.accidental, left));
                }
            }
        }
    }

    fn extent(&self, placed: &Placed<'_>) -> Extent {
        let event = placed.event;
        if event.heads.is_empty() {
            return Extent {
                left: 0.6 * S,
                right: 0.9 * S,
            };
        }
        let offsets = || placed.heads.iter().map(|h| h.dx);
        let accidentals = placed.heads.iter().filter_map(|h| h.accidental);
        let left = accidentals
            .map(|a| a.1)
            .fold(offsets().fold(0.0, f32::min) - HEAD, f32::min);
        let mut right = offsets().fold(0.0, f32::max) + HEAD;
        if event.is_dotted() {
            right += 0.8 * S;
        }
        if placed.group == 1 && event.flags() > 0 && placed.up {
            right = right.max(HEAD + 1.1 * S);
        }
        Extent { left: -left, right }
    }

    /// Distances from column to column, ending at the bar line. `stretch` widens the
    /// free space but never the room that the symbols need.
    fn gaps(&self, bar: &PlacedBar<'_>, stretch: f32) -> Vec<f32> {
        let columns: Vec<(&u32, &Extent)> = bar.columns.iter().collect();
        let first = columns.first().map_or(0.0, |c| c.1.left);
        let meter = bar.bar.new_meter.map_or(0.0, |m| self.meter_width(m));
        let mut gaps = vec![meter + first.max(HEAD) + BAR_START - HEAD];
        for (index, (tick, extent)) in columns.iter().enumerate() {
            let next = columns.get(index + 1);
            let until = next.map_or(bar.bar.grid.bar, |n| *n.0);
            let length = until.saturating_sub(**tick) as f32;
            // The shortest sounding note sets the pace, so even rhythms look even.
            let sounding = bar.staves.iter().flatten().flatten().map(|p| p.event);
            let shortest = sounding
                .filter(|e| (e.start..e.start + e.len).contains(*tick))
                .map(|e| e.len)
                .min()
                .unwrap_or(QUARTER) as f32;
            let ideal = (1.6 + 1.35 * (1.0 + shortest / 6.0).log2()) * length / shortest;
            let ideal = ideal * S * stretch;
            let needed = extent.right + next.map_or(0.5 * S, |n| n.1.left) + 0.25 * S;
            gaps.push(ideal.max(needed));
        }
        gaps
    }

    fn bar_width(&self, bar: &PlacedBar<'_>, stretch: f32) -> f32 {
        self.gaps(bar, stretch).iter().sum()
    }

    /// Finds the stretch with which the bars fill the line.
    fn fill_line(&self, bars: &[PlacedBar<'_>], room: f32, is_last: bool) -> f32 {
        /// A short last line is not pulled apart.
        const LAST_LINE: f32 = 1.25;
        let width = |stretch| -> f32 { bars.iter().map(|b| self.bar_width(b, stretch)).sum() };
        let (mut low, mut high) = (0.0, if is_last { LAST_LINE } else { 40.0 });
        if width(high) <= room {
            return high;
        }
        for _ in 0..24 {
            let middle = (low + high) / 2.0;
            if width(middle) > room {
                high = middle;
            } else {
                low = middle;
            }
        }
        low
    }

    fn meter_digits(meter: Meter) -> (String, String) {
        let label = meter.label();
        let (top, bottom) = label.split_once('/').unwrap_or((&label, ""));
        (top.to_owned(), bottom.to_owned())
    }

    /// Width of clef and key signature.
    fn header_width(&self) -> f32 {
        let sign = self.symbols.accidental(self.fifths.signum()).width + 0.1 * S;
        4.1 * S + self.fifths.unsigned_abs() as f32 * sign
    }

    /// Room for a time signature at the start of a bar.
    fn meter_width(&self, meter: Meter) -> f32 {
        let (top, bottom) = Self::meter_digits(meter);
        let width = |t: &str| self.text.width(t, METER_SIZE);
        width(&top).max(width(&bottom)) + 0.9 * S
    }

    fn draw_meter(&self, canvas: &mut Canvas, meter: Meter, bar_left: f32) {
        let (top, bottom) = Self::meter_digits(meter);
        let center = bar_left + 0.2 * S + self.meter_width(meter) / 2.0;
        self.centered(canvas, &top, METER_SIZE, center, 1.95 * S);
        self.centered(canvas, &bottom, METER_SIZE, center, 3.95 * S);
    }

    /// Draws one line of music with all its staves.
    fn system(&self, bars: &[PlacedBar<'_>], left: f32, is_first: bool, is_last: bool) -> Canvas {
        let stretch = self.fill_line(bars, RIGHT - left, is_last);
        let natural: f32 = bars.iter().map(|b| self.bar_width(b, stretch)).sum();
        // A single overfull bar is squeezed instead of leaving the page.
        let squeeze = ((RIGHT - left) / natural).min(1.0);
        let mut x = left;
        let mut positions: Vec<HashMap<u32, f32>> = Vec::new();
        let mut bar_lines = vec![];
        for bar in bars {
            let gaps = self.gaps(bar, stretch);
            x += gaps[0] * squeeze;
            let mut columns = HashMap::new();
            for (tick, gap) in bar.columns.keys().zip(&gaps[1..]) {
                columns.insert(*tick, x);
                x += gap * squeeze;
            }
            positions.push(columns);
            bar_lines.push(x);
        }
        let end = x;

        let mut system = Canvas::default();
        let mut tops = Vec::new();
        let mut above = 0.0;
        for (index, clef) in self.score.clefs.iter().enumerate() {
            let staff = self.staff(bars, index, *clef, &positions, &bar_lines, left, is_first);
            let (top, bottom) = staff.y_range().unwrap_or((0.0, STAFF_HEIGHT));
            let y = if index == 0 {
                0.0
            } else {
                // Staves move apart when notes or names need the space.
                (above + 1.2 * S - top).max(above + 3.0 * S)
            };
            system.place(&staff, [1.0; 2], [0.0, y]);
            tops.push(y);
            above = y + bottom;
        }
        let low = tops.last().copied().unwrap_or(0.0) + STAFF_HEIGHT;
        let half = LINE_WIDTH / 2.0;
        for (index, x) in bar_lines.iter().enumerate() {
            if is_last && index + 1 == bar_lines.len() {
                system.rect(end - 0.5 * S, -half, end, low + half);
                system.rect(end - 1.0 * S, -half, end - 1.0 * S + 0.16 * S, low + half);
            } else {
                system.rect(x - 0.16 * S, -half, *x, low + half);
            }
        }
        if tops.len() > 1 {
            system.rect(MARGIN, -half, MARGIN + 0.16 * S, low + half);
            let brace = &self.symbols.brace;
            let scale = [1.3 * S / brace.width, low / brace.height];
            system.place(&brace.shape, scale, [MARGIN - 1.7 * S, 0.0]);
        }
        system
    }

    /// Draws one staff of a line. The top staff line is at zero.
    #[allow(clippy::too_many_arguments)]
    fn staff(
        &self,
        bars: &[PlacedBar<'_>],
        staff: usize,
        clef: Clef,
        positions: &[HashMap<u32, f32>],
        bar_lines: &[f32],
        left: f32,
        is_first: bool,
    ) -> Canvas {
        let mut canvas = Canvas::default();
        let end = bar_lines.last().copied().unwrap_or(left);
        let half = LINE_WIDTH / 2.0;
        for line in 0..5 {
            let y = line as f32 * S;
            canvas.rect(MARGIN, y - half, end, y + half);
        }
        self.header(&mut canvas, clef);

        let painter = Painter {
            symbols: &self.symbols,
            bottom_step: clef.bottom_step(),
        };
        let mut names: Vec<Label> = Vec::new();
        let mut fingers: Vec<Label> = Vec::new();
        for (index, bar) in bars.iter().enumerate() {
            let x_of = |tick: u32| positions[index].get(&tick).copied().unwrap_or(left);
            let bar_left = if index == 0 {
                left
            } else {
                bar_lines[index - 1]
            };
            let mut content_left = bar_left;
            if let Some(meter) = bar.bar.new_meter {
                self.draw_meter(&mut canvas, meter, bar_left);
                content_left += self.meter_width(meter);
            }
            for voice in &bar.staves[staff] {
                for (at, placed) in voice.iter().enumerate() {
                    if placed.event.heads.is_empty() {
                        let is_whole_bar = placed.event.len == bar.bar.grid.bar;
                        let x = if is_whole_bar {
                            (content_left + bar_lines[index]) / 2.0
                        } else {
                            x_of(placed.event.start)
                        };
                        painter.rest(&mut canvas, x, placed, is_whole_bar);
                    } else {
                        painter.heads(&mut canvas, x_of(placed.event.start), placed);
                        if placed.group > 0 {
                            let group = &voice[at..at + placed.group];
                            painter.stems(&mut canvas, group, x_of);
                        }
                    }
                }
                self.triplets(&mut canvas, &painter, voice, x_of);
            }
            self.labels(bar, staff, x_of, &mut names, &mut fingers);
        }
        for voice in 0..2 {
            painter.ties(&mut canvas, bars, staff, voice, positions, left, end);
        }

        if is_first || staff > 0 {
            // The number of the first bar is not needed.
        } else if let Some(bar) = bars.first() {
            let y = canvas.y_range().map_or(0.0, |r| r.0).min(-1.9 * S);
            // Only the clef is above the staff here, so the number fits on top of it.
            let y = y.max(-2.4 * S);
            let number = bar.bar.number.to_string();
            self.text.text(&mut canvas, &number, 7.5, MARGIN, y);
        }
        let line = 0.95 * LABEL_SIZE;
        let (top, bottom) = canvas.y_range().unwrap_or((0.0, STAFF_HEIGHT));
        for label in fingers {
            for (index, text) in label.lines.iter().enumerate() {
                let y = top - 0.5 * S - index as f32 * line;
                self.centered(&mut canvas, text, LABEL_SIZE, label.x, y);
            }
        }
        if staff == 0 {
            let top = canvas.y_range().map_or(0.0, |r| r.0).min(-S);
            for (index, bar) in bars.iter().enumerate() {
                if let Some(bpm) = bar.bar.new_bpm {
                    let x = if index == 0 {
                        left
                    } else {
                        bar_lines[index - 1]
                    };
                    self.tempo(&mut canvas, bar.bar, bpm, x, top - 0.8 * S);
                }
            }
        }
        for label in names {
            for (index, text) in label.lines.iter().rev().enumerate() {
                let y = bottom + 0.4 * S + (index + 1) as f32 * line;
                self.centered(&mut canvas, text, LABEL_SIZE, label.x, y);
            }
        }
        canvas
    }

    fn header(&self, canvas: &mut Canvas, clef: Clef) {
        let x = MARGIN + 0.5 * S;
        match clef {
            Clef::Treble => {
                let symbol = &self.symbols.treble;
                let y = STAFF_HEIGHT + 1.5 * S - symbol.height;
                canvas.place(&symbol.shape, [1.0; 2], [x, y]);
            }
            Clef::Bass => canvas.place(&self.symbols.bass.shape, [1.0; 2], [x, 0.0]),
        }
        let steps: [i32; 7] = if self.fifths > 0 {
            [38, 35, 39, 36, 33, 37, 34]
        } else {
            [34, 37, 33, 36, 32, 35, 31]
        };
        let shift = if clef == Clef::Bass { -14 } else { 0 };
        let kind = self.fifths.signum();
        let mut x = MARGIN + 3.9 * S;
        for step in steps.into_iter().take(self.fifths.unsigned_abs() as usize) {
            let y = y_of(step + shift, clef.bottom_step());
            self.symbols.draw_accidental(canvas, kind, x, y);
            x += self.symbols.accidental(kind).width + 0.1 * S;
        }
    }

    /// Writes a 3 over or under every beat with triplets.
    fn triplets(
        &self,
        canvas: &mut Canvas,
        painter: &Painter<'_>,
        voice: &[Placed<'_>],
        x_of: impl Fn(u32) -> f32,
    ) {
        let beat = |p: &Placed<'_>| p.event.start / QUARTER;
        for group in voice.chunk_by(|a, b| beat(a) == beat(b)) {
            let group: Vec<&Placed<'_>> = group.iter().filter(|p| p.event.is_triplet()).collect();
            let (Some(first), Some(last)) = (group.first(), group.last()) else {
                continue;
            };
            let chords = || group.iter().filter(|p| !p.heads.is_empty());
            let up = chords().next().is_none_or(|p| p.up);
            let ends = chords().map(|p| painter.stem_end(&[*p]));
            let edge = if up {
                ends.fold(0.0, f32::min) - 0.7 * S
            } else {
                ends.fold(STAFF_HEIGHT, f32::max) + 0.7 * S
            };
            let (from, to) = (
                x_of(first.event.start) - HEAD,
                x_of(last.event.start) + HEAD,
            );
            let center = (from + to) / 2.0;
            let size = 1.7 * S;
            let baseline = edge + if up { 0.0 } else { 1.1 * S };
            self.centered(canvas, "3", size, center, baseline);
            let is_beamed = first.group == group.len();
            if !is_beamed {
                let y = baseline - 0.6 * S;
                let hook = if up { 0.7 * S } else { -0.7 * S };
                let w = LINE_WIDTH;
                for (x0, x1) in [(from, center - 0.8 * S), (center + 0.8 * S, to)] {
                    canvas.rect(x0, y - w / 2.0, x1.max(x0), y + w / 2.0);
                }
                for x in [from, to - w] {
                    canvas.rect(x, y.min(y + hook), x + w, y.max(y + hook));
                }
            }
        }
    }

    /// Collects note names and fingers of a bar.
    fn labels(
        &self,
        bar: &PlacedBar<'_>,
        staff: usize,
        x_of: impl Fn(u32) -> f32,
        names: &mut Vec<Label>,
        fingers: &mut Vec<Label>,
    ) {
        let mut columns: BTreeMap<u32, Vec<(u8, Option<u8>)>> = BTreeMap::new();
        let events = bar.bar.staves[staff].iter().flatten();
        for event in events.filter(|e| !e.tied_from) {
            let notes = event.heads.iter().map(|h| (h.pitch, h.finger));
            columns.entry(event.start).or_default().extend(notes);
        }
        for (tick, mut notes) in columns {
            notes.sort_unstable();
            let x = x_of(tick);
            if self.options.names {
                let lines = notes.iter().map(|n| self.names.class(n.0)).collect();
                names.push(Label { x, lines });
            }
            if self.options.fingers {
                let lines = notes.iter().filter_map(|n| n.1).map(|f| f.to_string());
                let lines = lines.collect();
                fingers.push(Label { x, lines });
            }
        }
    }
}

/// Number of events at the start of the list that are joined by beams.
fn beam_group(events: &[Event], grid: &Grid) -> usize {
    let beat_of = |e: &Event| grid.beats.iter().rposition(|b| b.0 <= e.start);
    let Some(first) = events.first() else {
        return 1;
    };
    let mut at = first.start;
    let joined = events.iter().take_while(|e| {
        let connected = e.start == at;
        at = e.start + e.len;
        connected && !e.heads.is_empty() && e.flags() > 0 && beat_of(e) == beat_of(first)
    });
    joined.count().max(1)
}

/// Height of a step; the top staff line is at zero.
fn y_of(step: i32, bottom_step: i32) -> f32 {
    STAFF_HEIGHT - (step - bottom_step) as f32 * S / 2.0
}

/// Neighbouring steps of a chord sit on both sides of the stem.
fn place_heads(event: &Event, up: bool) -> Vec<PlacedHead> {
    let mut heads: Vec<PlacedHead> = event
        .heads
        .iter()
        .map(|h| PlacedHead {
            step: h.spelled.step,
            dx: 0.0,
            accidental: None,
        })
        .collect();
    let mut last: Option<i32> = None;
    let shift = |head: &mut PlacedHead, side: f32| {
        let is_shifted = last.is_some_and(|l| (l - head.step).abs() <= 1);
        if is_shifted {
            head.dx = side * 2.0 * HEAD;
        }
        last = (!is_shifted).then_some(head.step);
    };
    // The head next to the free end of the chord keeps its place.
    if up {
        heads.iter_mut().for_each({
            let mut shift = shift;
            move |h| shift(h, 1.0)
        });
    } else {
        heads.iter_mut().rev().for_each({
            let mut shift = shift;
            move |h| shift(h, -1.0)
        });
    }
    heads
}

/// Moves the lower voice aside where both voices would touch.
fn separate_heads(voices: &mut [Vec<Placed<'_>>; 2]) {
    let [upper, lower] = voices;
    for low in lower.iter_mut() {
        let Some(high) = upper.iter().find(|u| u.event.start == low.event.start) else {
            continue;
        };
        let (Some(bottom), Some(top)) = (high.heads.first(), low.heads.last()) else {
            continue;
        };
        let distance = bottom.step - top.step;
        // Two filled heads on the same step can share one place.
        let can_share = distance == 0 && high.event.len < 48 && low.event.len < 48;
        if distance <= 1 && !can_share {
            let right = high.heads.iter().map(|h| h.dx).fold(0.0, f32::max);
            for head in &mut low.heads {
                head.dx += right + 2.1 * HEAD;
            }
        }
    }
}

/// Draws the symbols of one staff.
struct Painter<'a> {
    symbols: &'a Symbols,
    bottom_step: i32,
}

impl Painter<'_> {
    fn y(&self, step: i32) -> f32 {
        y_of(step, self.bottom_step)
    }

    fn dot(canvas: &mut Canvas, x: f32, y: f32) {
        canvas.ellipse([x, y], [0.2 * S, 0.2 * S, 0.0], None);
    }

    fn rest(&self, canvas: &mut Canvas, x: f32, placed: &Placed<'_>, is_whole_bar: bool) {
        let lift = if placed.shared { -3.0 * S } else { 0.0 };
        let len = placed.event.len;
        if is_whole_bar || len >= 48 {
            // A whole rest hangs from the fourth line, a half rest lies on the third.
            let top = if is_whole_bar || len >= 96 {
                S
            } else {
                1.5 * S
            };
            let top = top + lift;
            canvas.rect(x - 0.6 * S, top, x + 0.6 * S, top + 0.5 * S);
            if lift != 0.0 {
                // Outside the staff the rest needs a line of its own.
                let line = if len >= 96 || is_whole_bar {
                    top
                } else {
                    top + 0.5 * S
                };
                let half = LINE_WIDTH / 2.0;
                canvas.rect(x - S, line - half, x + S, line + half);
            }
            return;
        }
        let symbol = match len {
            16 | 24.. => &self.symbols.rests[0],
            8 | 12.. => &self.symbols.rests[1],
            6.. => &self.symbols.rests[2],
            _ => &self.symbols.rests[3],
        };
        symbol.centered(canvas, x - symbol.width / 2.0, 2.0 * S + lift);
    }

    fn heads(&self, canvas: &mut Canvas, x: f32, placed: &Placed<'_>) {
        let len = placed.event.len;
        let right = placed.heads.iter().map(|h| h.dx).fold(0.0, f32::max);
        let mut last_dot = None;
        for head in &placed.heads {
            let (head_x, y) = (x + head.dx, self.y(head.step));
            self.ledger_lines(canvas, head_x, head.step);
            let (outer, hole) = match len {
                96.. => ([0.82 * S, 0.5 * S, 0.0], Some([0.34 * S, 0.42 * S, -0.35])),
                48.. => (
                    [0.66 * S, 0.47 * S, -0.38],
                    Some([0.55 * S, 0.25 * S, -0.55]),
                ),
                _ => ([0.66 * S, 0.47 * S, -0.38], None),
            };
            canvas.ellipse([head_x, y], outer, hole);
            if let Some((kind, left)) = head.accidental {
                self.symbols.draw_accidental(canvas, kind, x + left, y);
            }
            if placed.event.is_dotted() {
                // Dots sit in the spaces between the lines.
                let on_line = (head.step - self.bottom_step) % 2 == 0;
                let dot_y = if on_line { y - 0.5 * S } else { y };
                if last_dot != Some(dot_y) {
                    Self::dot(canvas, x + right + HEAD + 0.55 * S, dot_y);
                }
                last_dot = Some(dot_y);
            }
        }
    }

    fn ledger_lines(&self, canvas: &mut Canvas, x: f32, step: i32) {
        let bottom = self.bottom_step;
        let below = (step..bottom - 1).filter(|s| (bottom - s) % 2 == 0);
        let above = (bottom + 10..=step).filter(|s| (s - bottom) % 2 == 0);
        for line in below.chain(above) {
            let y = self.y(line);
            canvas.rect(x - 1.05 * S, y - 0.07 * S, x + 1.05 * S, y + 0.07 * S);
        }
    }

    /// Height of the free stem ends of chords that share a beam.
    fn stem_end(&self, group: &[&Placed<'_>]) -> f32 {
        let up = group.first().is_none_or(|p| p.up);
        let flags = group.iter().map(|p| p.event.flags()).max().unwrap_or(0);
        let length = STEM_LENGTH + flags.saturating_sub(2) as f32 * 0.8 * S;
        let steps = || group.iter().flat_map(|p| p.heads.iter().map(|h| h.step));
        // Stems of notes far outside the staff reach its middle line.
        let middle = 2.0 * S;
        if up {
            let high = steps().max().unwrap_or(self.bottom_step);
            (self.y(high) - length).min(middle)
        } else {
            let low = steps().min().unwrap_or(self.bottom_step);
            (self.y(low) + length).max(middle)
        }
    }

    /// Draws stems with flags, or the beams of a group.
    fn stems(&self, canvas: &mut Canvas, group: &[Placed<'_>], x_of: impl Fn(u32) -> f32) {
        let members: Vec<&Placed<'_>> = group.iter().collect();
        let Some(first) = members.first() else {
            return;
        };
        if first.event.len >= 96 {
            return;
        }
        let up = first.up;
        let end = self.stem_end(&members);
        let inward = if up { 1.0 } else { -1.0 };
        // Left edge of the stem.
        let stem_x = |p: &Placed<'_>| {
            // Every head of a shifted lower voice moves, a shifted second does not count.
            let base = p.heads.iter().map(|h| h.dx).fold(f32::INFINITY, |a, b| {
                if b.abs() < a.abs() {
                    b
                } else {
                    a
                }
            });
            let base = if base.is_finite() { base } else { 0.0 };
            let x = x_of(p.event.start) + base;
            if up {
                x + HEAD - STEM_WIDTH
            } else {
                x - HEAD
            }
        };
        for placed in &members {
            let steps = placed.heads.iter().map(|h| h.step);
            let from = if up { steps.min() } else { steps.max() };
            let from = self.y(from.unwrap_or(self.bottom_step)) - inward * 0.15 * S;
            let x = stem_x(placed);
            canvas.rect(x, from.min(end), x + STEM_WIDTH, from.max(end));
        }
        if let [single] = members.as_slice() {
            for index in 0..single.event.flags() {
                let y = end + inward * index as f32 * 0.8 * S;
                draw_flag(canvas, stem_x(single), y, inward);
            }
            return;
        }
        let mut beam = |from: f32, to: f32, level: u32| {
            let edge = end + inward * level as f32 * 0.75 * S;
            let inner = edge + inward * 0.5 * S;
            canvas.rect(from, edge.min(inner), to, edge.max(inner));
        };
        for level in 0..3 {
            for (index, placed) in members.iter().enumerate() {
                let has = |p: &Placed<'_>| p.event.flags() > level;
                if !has(placed) {
                    continue;
                }
                let x = stem_x(placed);
                let next = members.get(index + 1).filter(|p| has(p));
                let previous = index.checked_sub(1).is_some_and(|i| has(members[i]));
                if let Some(next) = next {
                    beam(x, stem_x(next) + STEM_WIDTH, level);
                } else if !previous && index > 0 {
                    beam(x - S, x + STEM_WIDTH, level);
                } else if !previous {
                    beam(x, x + S, level);
                }
            }
        }
    }

    /// Draws the ties of one voice, also those that come from or go to another line.
    #[allow(clippy::too_many_arguments)]
    fn ties(
        &self,
        canvas: &mut Canvas,
        bars: &[PlacedBar<'_>],
        staff: usize,
        voice: usize,
        positions: &[HashMap<u32, f32>],
        left: f32,
        end: f32,
    ) {
        let chords: Vec<(f32, &Placed<'_>)> = bars
            .iter()
            .zip(positions)
            .flat_map(|(bar, columns)| {
                let events = bar.staves[staff][voice].iter();
                events.map(|p| (columns.get(&p.event.start).copied().unwrap_or(left), p))
            })
            .filter(|(_, p)| !p.heads.is_empty())
            .collect();
        let edge = |p: &Placed<'_>| {
            let dot = if p.event.is_dotted() { 0.9 * S } else { 0.0 };
            HEAD + 0.15 * S + dot
        };
        if let Some((x, first)) = chords.first().filter(|(_, p)| p.event.tied_from) {
            for (index, head) in first.heads.iter().enumerate() {
                let to = x + head.dx - HEAD - 0.15 * S;
                self.tie(canvas, left.min(to - 1.5 * S), to, first, index);
            }
        }
        for (index, (x, placed)) in chords.iter().enumerate() {
            if !placed.event.tied_to {
                continue;
            }
            for (at, head) in placed.heads.iter().enumerate() {
                let from = x + head.dx + edge(placed);
                let to = chords.get(index + 1).map_or(end - 0.3 * S, |(x, next)| {
                    x + next.heads.get(at).map_or(0.0, |h| h.dx) - HEAD - 0.15 * S
                });
                self.tie(canvas, from, to, placed, at);
            }
        }
    }

    fn tie(&self, canvas: &mut Canvas, from: f32, to: f32, placed: &Placed<'_>, index: usize) {
        // Single notes bend away from the stem, the halves of a chord apart.
        let over = if placed.shared {
            placed.up
        } else if placed.heads.len() > 1 {
            index * 2 >= placed.heads.len()
        } else {
            !placed.up
        };
        let side = if over { -1.0 } else { 1.0 };
        let y = self.y(placed.heads[index].step) + side * 0.35 * S;
        let bend = side * (0.5 * S + 0.03 * (to - from)).min(1.5 * S);
        let third = (to - from) / 3.0;
        let (outer, inner) = (y + bend + side * 0.22 * S, y + bend);
        canvas.curves(
            [from, y],
            &[
                [from + third, outer, to - third, outer, to, y],
                [to - third, inner, from + third, inner, from, y],
            ],
        );
    }
}

fn draw_flag(canvas: &mut Canvas, x: f32, y: f32, inward: f32) {
    let at = |dx: f32, dy: f32| (x + dx * S, y + inward * dy * S);
    let curve = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| [a.0, a.1, b.0, b.1, c.0, c.1];
    let start = at(0.0, 0.0);
    canvas.curves(
        [start.0, start.1],
        &[
            curve(at(0.1, 1.0), at(1.7, 1.3), at(0.85, 2.9)),
            curve(at(1.25, 1.7), at(0.6, 1.2), at(0.0, 1.0)),
        ],
    );
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::lessons;
    use crate::music::{Accidentals, Notation};
    use crate::song::Hand;

    fn names(song: &Song) -> Names {
        Names {
            notation: Notation::German,
            fifths: song.spelling,
        }
    }

    fn with_engraver<T>(song: &Song, run: impl FnOnce(&Engraver<'_>) -> T) -> T {
        let text = std::fs::read("C:/Windows/Fonts/segoeui.ttf").unwrap();
        let symbols = std::fs::read("C:/Windows/Fonts/seguisym.ttf").unwrap();
        let score = Score::new(song).unwrap();
        run(&Engraver {
            score: &score,
            fifths: song.fifths,
            names: names(song),
            options: PrintOptions {
                names: true,
                fingers: true,
            },
            text: Font::parse(&text).unwrap(),
            symbols: Symbols::new(&Font::parse(&symbols).unwrap()).unwrap(),
        })
    }

    #[test]
    fn every_song_fits_on_its_pages() {
        let songs = lessons::built_in().unwrap().into_iter().map(|s| s.1);
        for song in songs.chain([dense_song(), changing_song()]) {
            let pages = with_engraver(&song, |e| e.pages(&song, &song.title).unwrap());
            for page in &pages {
                let (left, right) = page.x_range().unwrap();
                let (top, bottom) = page.y_range().unwrap();
                assert!(
                    left > 20.0 && right <= RIGHT + 1.0,
                    "{} {left} {right}",
                    song.title
                );
                assert!(
                    top > 20.0 && bottom < PAGE.1 - 15.0,
                    "{} {bottom}",
                    song.title
                );
            }
        }
    }

    /// Held notes, seconds, many accidentals, ties and uneven playing on several pages.
    fn dense_song() -> Song {
        let mut song = lessons::built_in().unwrap().remove(0).1;
        song.title = "Dichter Satz".to_owned();
        (song.fifths, song.spelling) = (-4, -4);
        let bar = [
            (
                "Ab4+C5+Eb5:1.5 Bb4+C5+F5:0.5 E5:1/3 F5:1/3 Gb5:1/3 A5:0.25 B5:0.25 C6:0.5",
                Hand::Right,
            ),
            ("C4+Db4:4", Hand::Right),
            ("Ab1+Ab2:2 - Eb3+G3+Bb3+Db4:1", Hand::Left),
            (
                "-:0.5 C3 Eb3:0.5 Ab3:0.75 G3:0.25 F3:0.25 E3:0.75",
                Hand::Left,
            ),
            ("F5:1.5 C7:1 Ab3+B3+D4+F4:3.5 Db5:2", Hand::Right),
            ("F2:8", Hand::Left),
            (
                "C3+F3:0.5 C3+F3:0.5 -:2 Db3:0.125 Eb3:0.125 F3:0.25 C3:0.5 Bb1:4",
                Hand::Left,
            ),
        ];
        let starts = [0.0, 0.0, 0.0, 0.0, 4.0, 4.0, 4.0];
        song.notes.clear();
        for round in 0..14 {
            for ((text, hand), start) in bar.iter().zip(starts) {
                let (notes, _) = crate::song::parse_voice(text, *hand).unwrap();
                for (index, mut note) in notes.into_iter().enumerate() {
                    let jitter = ((index * 7 + round * 3) % 5) as f64 * 0.01 - 0.02;
                    note.start = (note.start + start + round as f64 * 12.0 + jitter).max(0.0);
                    note.duration *= 0.93;
                    song.notes.push(note);
                }
            }
        }
        song.notes.sort_by(|a, b| a.start.total_cmp(&b.start));
        song
    }

    fn changing_song() -> Song {
        let bar = "C5 D5:0.5 C5:0.5 B4:0.5 A4:0.5";
        let right = format!("{bar} {bar} G4:4 {bar} F#4:1.5 D5:1.5 C5:2 {bar} {bar} G4:3");
        let mut song = lessons::built_in().unwrap().remove(0).1;
        song.title = "Takt- und Tempowechsel".to_owned();
        (song.notes, _) = crate::song::parse_voice(&right, Hand::Right).unwrap();
        let (left, _) =
            crate::song::parse_voice("C3:6 G2:4 C3:3 D3:3 C3:2 C3:9", Hand::Left).unwrap();
        song.notes.extend(left);
        song.timeline = crate::timeline::Timeline::new(
            vec![
                (0.0, Meter::THREE_FOUR),
                (6.0, Meter::FOUR_FOUR),
                (10.0, Meter::THREE_FOUR),
                (13.0, Meter::SIX_EIGHT),
                (16.0, Meter::TWO_FOUR),
                (18.0, Meter::THREE_FOUR),
            ],
            vec![(0.0, 120.0), (13.0, 80.0), (18.0, 120.0)],
        );
        song
    }

    /// Writes all songs to `target/sheets` for a look at the pages.
    #[test]
    #[ignore = "writes files for manual checks"]
    fn write_all_sheets() {
        std::fs::create_dir_all("target/sheets").unwrap();
        let options = PrintOptions {
            names: true,
            fingers: true,
        };
        for (index, (_, song)) in lessons::built_in().unwrap().into_iter().enumerate() {
            let bytes = sheet_pdf(&song, names(&song), options).unwrap();
            std::fs::write(format!("target/sheets/{index:02}.pdf"), bytes).unwrap();
        }
        let tannenbaum = lessons::built_in().unwrap().remove(62).1;
        for (name, semitones, accidentals) in [
            ("sharps", 0, Accidentals::Sharps),
            ("up", 4, Accidentals::Flats),
        ] {
            let song = tannenbaum.variant(semitones, accidentals);
            let bytes = sheet_pdf(&song, names(&song), PrintOptions::default()).unwrap();
            std::fs::write(format!("target/sheets/{name}.pdf"), bytes).unwrap();
        }
        let song = changing_song();
        let bytes = sheet_pdf(&song, names(&song), PrintOptions::default()).unwrap();
        std::fs::write("target/sheets/changes.pdf", bytes).unwrap();
        let song = dense_song();
        let bytes = sheet_pdf(&song, names(&song), PrintOptions::default()).unwrap();
        std::fs::write("target/sheets/dense.pdf", bytes).unwrap();
    }

    #[test]
    fn creates_a_pdf_file() {
        let song = lessons::built_in().unwrap().remove(0).1;
        let bytes = sheet_pdf(&song, names(&song), PrintOptions::default()).unwrap();
        assert!(bytes.starts_with(b"%PDF-") && bytes.ends_with(b"%%EOF"));
    }
}

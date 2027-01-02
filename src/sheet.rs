//! Draws sheet music: a scrolling staff for songs and single notes for the trainer.

use crate::music::{self, Names, Spelled};
use crate::practice::{State, Target};
use crate::reading::{Clef, Question};
use crate::song::{Hand, CHORD_EPSILON};
use crate::theme;
use crate::timeline::{Bar, Timeline};
use egui::{pos2, vec2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use std::collections::HashMap;

/// Ink height and placement of a music glyph, measured in staff spaces.
enum Anchor {
    Center,
    Bottom,
    Top,
}

struct Staff {
    clef: Clef,
    /// Vertical position of the lowest line.
    bottom: f32,
    /// Distance between two lines.
    space: f32,
}

impl Staff {
    fn y(&self, step: i32) -> f32 {
        self.bottom - (step - self.clef.bottom_step()) as f32 * self.space / 2.0
    }

    fn top(&self) -> f32 {
        self.bottom - 4.0 * self.space
    }

    fn glyph(
        &self,
        painter: &Painter,
        text: &str,
        height: f32,
        anchor: &Anchor,
        pos: Pos2,
        color: Color32,
    ) -> f32 {
        // Glyph metrics differ between fonts, so scale by the measured ink height.
        const PROBE: f32 = 64.0;
        let layout = |size| {
            painter.layout_no_wrap(text.to_owned(), FontId::new(size, theme::music()), color)
        };
        let ink = layout(PROBE).mesh_bounds.height().max(1.0);
        let galley = layout(PROBE * height * self.space / ink);
        let bounds = galley.mesh_bounds;
        let y = match anchor {
            Anchor::Center => pos.y - bounds.center().y,
            Anchor::Bottom => pos.y - bounds.bottom(),
            Anchor::Top => pos.y - bounds.top(),
        };
        painter.galley(pos2(pos.x - bounds.left(), y), galley, color);
        bounds.width()
    }

    fn lines(&self, painter: &Painter, left: f32, right: f32) {
        for line in 0..5 {
            let y = self.bottom - line as f32 * self.space;
            painter.hline(left..=right, y, Stroke::new(1.0_f32, theme::STAFF_LINE));
        }
    }

    /// Draws clef and key signature, returns the x position after them.
    fn header(&self, painter: &Painter, left: f32, fifths: i32) -> f32 {
        let s = self.space;
        let x = left + 0.6 * s;
        match self.clef {
            Clef::Treble => {
                let pos = pos2(x, self.bottom + 1.5 * s);
                self.glyph(painter, "\u{1D11E}", 7.0, &Anchor::Bottom, pos, theme::INK);
            }
            Clef::Bass => {
                let pos = pos2(x, self.top());
                self.glyph(painter, "\u{1D122}", 3.3, &Anchor::Top, pos, theme::INK);
            }
        }
        let mut x = x + 3.6 * s;
        let steps: [i32; 7] = if fifths > 0 {
            [38, 35, 39, 36, 33, 37, 34]
        } else {
            [34, 37, 33, 36, 32, 35, 31]
        };
        let shift = if self.clef == Clef::Bass { -14 } else { 0 };
        for step in steps.into_iter().take(fifths.unsigned_abs() as usize) {
            self.accidental(painter, x, step + shift, fifths.signum(), theme::INK);
            x += 1.3 * s;
        }
        x + 0.7 * s
    }

    /// Draws an accidental whose left edge is at `x`.
    fn accidental(&self, painter: &Painter, x: f32, step: i32, kind: i32, color: Color32) {
        let y = self.y(step);
        let (text, height, anchor, y) = match kind {
            0 => ("\u{266E}", 2.7, Anchor::Center, y),
            k if k > 0 => ("\u{266F}", 2.7, Anchor::Center, y),
            _ => ("\u{266D}", 2.3, Anchor::Bottom, y + 0.6 * self.space),
        };
        for index in 0..kind.unsigned_abs().max(1) {
            let x = x + index as f32 * 0.9 * self.space;
            self.glyph(painter, text, height, &anchor, pos2(x, y), color);
        }
    }

    fn ledger_lines(&self, painter: &Painter, x: f32, step: i32) {
        let bottom = self.clef.bottom_step();
        let below = (step..bottom - 1).filter(|s| (bottom - s) % 2 == 0);
        let above = (bottom + 10..=step).filter(|s| (s - bottom) % 2 == 0);
        for line in below.chain(above) {
            let range = x - 1.1 * self.space..=x + 1.1 * self.space;
            painter.hline(range, self.y(line), Stroke::new(1.2_f32, theme::STAFF_LINE));
        }
    }

    fn head(&self, painter: &Painter, center: Pos2, duration: f64, color: Color32) {
        let s = self.space;
        let ellipse = |rx: f32, ry: f32, tilt: f32| -> Vec<Pos2> {
            (0..20)
                .map(|i| {
                    let angle = i as f32 / 20.0 * std::f32::consts::TAU;
                    let (x, y) = (rx * angle.cos(), ry * angle.sin());
                    let (sin, cos) = tilt.sin_cos();
                    center + vec2(x * cos - y * sin, x * sin + y * cos)
                })
                .collect()
        };
        let none = Stroke::NONE;
        let outer = if duration >= 3.9 {
            ellipse(0.78 * s, 0.5 * s, 0.0)
        } else {
            ellipse(0.66 * s, 0.46 * s, -0.38)
        };
        painter.add(Shape::convex_polygon(outer, color, none));
        if duration >= 3.9 {
            let hole = ellipse(0.3 * s, 0.4 * s, -0.3);
            painter.add(Shape::convex_polygon(hole, theme::PAPER, none));
        } else if duration >= 1.9 {
            let hole = ellipse(0.52 * s, 0.24 * s, -0.55);
            painter.add(Shape::convex_polygon(hole, theme::PAPER, none));
        }
        if is_dotted(duration) {
            let dot = center + vec2(1.15 * s, -0.25 * s);
            painter.circle_filled(dot, 0.17 * s, color);
        }
    }

    fn rest(&self, painter: &Painter, x: f32, duration: f64) {
        let s = self.space;
        let middle = self.bottom - 2.0 * s;
        let color = theme::INK;
        if duration >= 1.9 {
            // A whole rest hangs from the fourth line, a half rest lies on the third.
            let top = if duration >= 3.9 {
                middle - s
            } else {
                middle - 0.5 * s
            };
            let block = Rect::from_min_size(pos2(x - 0.6 * s, top), vec2(1.2 * s, 0.5 * s));
            painter.rect_filled(block, 0.0, color);
            return;
        }
        let (text, height) = match duration {
            d if d >= 0.9 => ("\u{1D13D}", 2.9),
            d if d >= 0.4 => ("\u{1D13E}", 1.9),
            _ => ("\u{1D13F}", 2.8),
        };
        let pos = pos2(x - 0.5 * s, middle);
        self.glyph(painter, text, height, &Anchor::Center, pos, color);
    }
}

fn is_dotted(duration: f64) -> bool {
    [6.0, 3.0, 1.5, 0.75, 0.375]
        .iter()
        .any(|d| (duration - d).abs() < 0.01)
}

/// Number of flags or beams of a note.
fn flags(duration: f64) -> u8 {
    match duration {
        d if d > 0.76 || (d - 2.0 / 3.0).abs() < 0.01 => 0,
        d if d > 0.3 && (d - 0.375).abs() > 0.01 => 1,
        _ => 2,
    }
}

/// True for notes that divide the beat by three.
fn is_triplet(duration: f64) -> bool {
    let thirds = duration * 3.0;
    (thirds - thirds.round()).abs() < 0.01 && (duration - duration.round()).abs() > 0.01
}

/// Notes of one hand that start together.
struct Chord<'a> {
    start: f64,
    duration: f64,
    notes: Vec<(&'a Target, Spelled)>,
}

pub struct SheetView<'a> {
    pub targets: &'a [Target],
    /// Song position in beats.
    pub position: f64,
    pub start_beat: f64,
    pub end_beat: f64,
    pub timeline: &'a Timeline,
    pub fifths: i32,
    pub names: Names,
    pub show_names: bool,
    /// Notes the player should press next.
    pub next: &'a [(u8, Hand)],
}

impl SheetView<'_> {
    pub fn draw(&self, painter: &Painter, rect: Rect) {
        painter.rect_filled(rect, 0.0, theme::PAPER);
        let hands: Vec<Hand> = [Hand::Right, Hand::Left]
            .into_iter()
            .filter(|h| self.targets.iter().any(|t| t.note.hand == *h))
            .collect();
        let rows = hands.len().max(1) as f32;
        let space = (rect.height() / (rows * 13.5)).clamp(7.0, 15.0);
        let block = 13.0 * space;
        let first = rect.center().y - block * (rows - 1.0) / 2.0;
        let margin = rect.left() + 16.0;
        let right = rect.right() - 12.0;
        let staves: Vec<(Hand, Staff)> = hands
            .into_iter()
            .enumerate()
            .map(|(row, hand)| {
                let staff = Staff {
                    clef: if hand == Hand::Right {
                        Clef::Treble
                    } else {
                        Clef::Bass
                    },
                    bottom: first + row as f32 * block + space,
                    space,
                };
                (hand, staff)
            })
            .collect();
        let (Some((_, top)), Some((_, low))) = (staves.first(), staves.last()) else {
            return;
        };
        let system = top.top()..=low.bottom;

        let mut header_end = margin;
        for (_, staff) in &staves {
            staff.lines(painter, margin, right);
            header_end = staff.header(painter, margin, self.fifths);
        }
        painter.vline(margin, system.clone(), Stroke::new(2.0_f32, theme::INK));
        header_end += self.time_signature(painter, &staves, header_end);

        // Short notes need more room for heads and accidentals.
        let shortest = self
            .targets
            .iter()
            .map(|t| t.note.duration)
            .fold(1.0, f64::min)
            .max(0.25) as f32;
        let beat_width = (rect.width() / 9.0)
            .clamp(56.0, 96.0)
            .max(2.8 * space / shortest);
        let playhead = header_end + 2.5 * space;
        let x_of = |beat: f64| playhead + (beat - self.position) as f32 * beat_width;
        let clip = Rect::from_min_max(pos2(header_end, rect.top()), pos2(right, rect.bottom()));
        let painter = painter.with_clip_rect(clip.intersect(painter.clip_rect()));

        let marker = Rect::from_x_y_ranges(
            playhead - 0.9 * space..=playhead + 0.9 * space,
            system.start() - 2.5 * space..=system.end() + 2.5 * space,
        );
        painter.rect_filled(marker, 4.0, theme::RIGHT_HAND.gamma_multiply(0.28));

        let line_x = |beat: f64| x_of(beat) - 1.5 * space;
        let beat_of = |x: f32| self.position + f64::from((x - playhead) / beat_width);
        let from = beat_of(clip.left()).max(self.start_beat);
        let to = beat_of(clip.right() + 2.0 * space).min(self.end_beat);
        for bar in self.timeline.bars(from, to) {
            let x = line_x(bar.start);
            painter.vline(x, system.clone(), Stroke::new(1.2_f32, theme::INK));
            let before = bar.index.checked_sub(1).map(|i| self.timeline.bar(i).meter);
            if bar.start > self.start_beat && before.is_some_and(|meter| meter != bar.meter) {
                painter.text(
                    pos2(x, system.start() - 1.0 * space),
                    egui::Align2::CENTER_BOTTOM,
                    bar.meter.label(),
                    FontId::proportional(1.8 * space),
                    theme::INK,
                );
            }
        }
        let end = Stroke::new(3.0_f32, theme::INK);
        painter.vline(line_x(self.end_beat), system.clone(), end);
        for (hand, staff) in &staves {
            let chords = self.chords(*hand);
            self.rests(&painter, staff, &chords, x_of, clip);
            self.notes(&painter, staff, &chords, x_of, clip);
        }
    }

    /// Bar at a beat; the count-in shows the first bar of the passage.
    fn bar_at(&self, beat: f64) -> Bar {
        self.timeline.bar_at(beat.max(self.start_beat))
    }

    /// Draws the numbers and returns the width they take.
    fn time_signature(&self, painter: &Painter, staves: &[(Hand, Staff)], x: f32) -> f32 {
        let label = self.bar_at(self.position).meter.label();
        let Some((top, bottom)) = label.split_once('/') else {
            return 0.0;
        };
        let mut width = 0.0;
        for (_, staff) in staves {
            let s = staff.space;
            for (text, center) in [(top, staff.top() + s), (bottom, staff.bottom - s)] {
                let pos = pos2(x, center);
                let w = staff.glyph(painter, text, 1.8, &Anchor::Center, pos, theme::INK);
                width = f32::max(width, w);
            }
        }
        width
    }

    fn chords(&self, hand: Hand) -> Vec<Chord<'_>> {
        let mut chords: Vec<Chord<'_>> = Vec::new();
        for target in self.targets.iter().filter(|t| t.note.hand == hand) {
            let note = &target.note;
            let spelled = music::spell(note.pitch, self.names.fifths);
            match chords.last_mut() {
                Some(chord) if note.start - chord.start < CHORD_EPSILON => {
                    chord.duration = chord.duration.max(note.duration);
                    chord.notes.push((target, spelled));
                }
                _ => chords.push(Chord {
                    start: note.start,
                    duration: note.duration,
                    notes: vec![(target, spelled)],
                }),
            }
        }
        chords
    }

    fn rests(
        &self,
        painter: &Painter,
        staff: &Staff,
        chords: &[Chord<'_>],
        x_of: impl Fn(f64) -> f32,
        clip: Rect,
    ) {
        let mut from = self.start_beat;
        let ends = chords.iter().map(|c| (c.start, c.start + c.duration));
        for (start, end) in ends.chain([(self.end_beat, self.end_beat)]) {
            while start - from > 0.2 {
                // Rests never cross a bar line.
                let bar = self.bar_at(from);
                let length = bar.end - bar.start;
                let gap = (start - from).min(bar.end - from);
                let whole_bar = (from - bar.start).abs() < 0.01 && (gap - length).abs() < 0.01;
                let middle = length / 2.0 - 0.3;
                let length = [4.0, 2.0, 1.0, 0.5, 0.25]
                    .into_iter()
                    .find(|l| *l <= gap + 0.01)
                    .unwrap_or(gap);
                let (shown, length) = if whole_bar {
                    (4.0, gap)
                } else {
                    (length, length)
                };
                let offset = if whole_bar { middle } else { 0.0 };
                let x = x_of(from + offset);
                if clip.x_range().contains(x) {
                    staff.rest(painter, x, shown);
                }
                from += length.max(0.05);
            }
            from = from.max(end);
        }
    }

    /// True for notes at the playhead, or about to reach it while waiting.
    fn is_current(&self, target: &Target) -> bool {
        let (start, end) = (target.note.start, target.note.start + target.note.duration);
        let first_pending = self
            .targets
            .iter()
            .filter(|t| t.state == State::Pending)
            .map(|t| t.note.start)
            .fold(f64::INFINITY, f64::min);
        (start - 0.05..end - 0.05).contains(&self.position)
            || (start - first_pending < CHORD_EPSILON && start > self.position)
    }

    fn color(&self, target: &Target) -> Color32 {
        let note = &target.note;
        match target.state {
            State::Hit(_) => theme::GOOD_INK,
            State::Missed => theme::BAD_INK,
            State::Pending
                if self.next.contains(&(note.pitch, note.hand)) && self.is_current(target) =>
            {
                theme::NEXT_INK
            }
            State::Pending => theme::INK,
        }
    }

    fn notes(
        &self,
        painter: &Painter,
        staff: &Staff,
        chords: &[Chord<'_>],
        x_of: impl Fn(f64) -> f32,
        clip: Rect,
    ) {
        let s = staff.space;
        let middle = staff.clef.bottom_step() + 4;
        // Accidentals stay valid until the next bar line.
        let mut active: HashMap<i32, i32> = HashMap::new();
        let mut active_bar = None;
        let mut index = 0;
        while index < chords.len() {
            let group = self.beam_group(&chords[index..]);
            let members = &chords[index..index + group];
            index += group;

            let steps = || {
                members
                    .iter()
                    .flat_map(|c| c.notes.iter().map(|n| n.1.step))
            };
            let (low, high) = (
                steps().min().unwrap_or(middle),
                steps().max().unwrap_or(middle),
            );
            let up = high - middle < middle - low;
            let beam_y = if up {
                staff.y(high.max(middle - 4)) - 3.2 * s
            } else {
                staff.y(low.min(middle + 4)) + 3.2 * s
            };
            let stem_x = |x: f32| if up { x + 0.6 * s } else { x - 0.6 * s };

            for chord in members {
                let chord_bar = Some(self.bar_at(chord.start).index);
                if chord_bar != active_bar {
                    active.clear();
                    active_bar = chord_bar;
                }
                let x = x_of(chord.start);
                let visible = x > clip.left() - 40.0 && x < clip.right() + 40.0;
                let mut last_step = None;
                for (target, spelled) in &chord.notes {
                    let signature = music::signature_accidental(spelled.letter(), self.fifths);
                    let current = active.get(&spelled.step).copied().unwrap_or(signature);
                    let changed = current != spelled.accidental;
                    active.insert(spelled.step, spelled.accidental);
                    if !visible {
                        continue;
                    }
                    // Neighbouring steps in a chord sit on both sides of the stem.
                    let shifted = last_step == Some(spelled.step - 1);
                    last_step = (!shifted).then_some(spelled.step);
                    let head_x = if shifted { x + 1.2 * s } else { x };
                    let color = self.color(target);
                    staff.ledger_lines(painter, head_x, spelled.step);
                    let center = pos2(head_x, staff.y(spelled.step));
                    staff.head(painter, center, chord.duration, color);
                    if changed {
                        let width = 1.1 + 0.9 * (spelled.accidental.abs() - 1).max(0) as f32;
                        let left = x - (0.8 + width) * s;
                        staff.accidental(painter, left, spelled.step, spelled.accidental, color);
                    }
                }
                if !visible {
                    continue;
                }
                self.name_label(painter, staff, chord, x);
                if chord.duration < 3.9 {
                    let steps = chord.notes.iter().map(|n| n.1.step);
                    let from = if up { steps.min() } else { steps.max() }.unwrap_or(middle);
                    let color = self.color(chord.notes[0].0);
                    let (x, y) = (stem_x(x), staff.y(from));
                    let stem = Stroke::new(1.5_f32, color);
                    painter.line_segment([pos2(x, y), pos2(x, beam_y)], stem);
                    if members.len() == 1 {
                        draw_flags(
                            painter,
                            pos2(x, beam_y),
                            flags(chord.duration),
                            up,
                            s,
                            color,
                        );
                    }
                }
            }
            if let [first, .., last] = members {
                draw_beams(painter, members, beam_y, up, s, |beat| stem_x(x_of(beat)));
                if members.iter().any(|c| is_triplet(c.duration)) {
                    let x = (stem_x(x_of(first.start)) + stem_x(x_of(last.start))) / 2.0;
                    let y = if up {
                        beam_y - 0.9 * s
                    } else {
                        beam_y + 0.9 * s
                    };
                    painter.text(
                        pos2(x, y),
                        egui::Align2::CENTER_CENTER,
                        "3",
                        FontId::proportional(1.3 * s),
                        theme::INK,
                    );
                }
            }
        }
    }

    fn name_label(&self, painter: &Painter, staff: &Staff, chord: &Chord<'_>, x: f32) {
        if !self.show_names {
            return;
        }
        let names: Vec<String> = chord
            .notes
            .iter()
            .map(|(target, _)| self.names.class(target.note.pitch))
            .collect();
        painter.text(
            pos2(x, staff.bottom + 4.7 * staff.space),
            egui::Align2::CENTER_CENTER,
            names.join(" "),
            FontId::proportional((1.1 * staff.space).max(11.0)),
            theme::STAFF_LINE,
        );
    }

    /// Number of chords at the start of the list that share a beam.
    fn beam_group(&self, chords: &[Chord<'_>]) -> usize {
        let beat_of = |c: &Chord<'_>| {
            let bar = self.bar_at(c.start);
            // Compound meters group three eighths, others one quarter.
            let compound = bar.meter.pulse_len < 1.0 && bar.meter.groups[0] == 3;
            let beat = if compound { 1.5 } else { 1.0 };
            (bar.index, ((c.start - bar.start + 0.01) / beat) as u32)
        };
        let Some(first) = chords.first() else {
            return 1;
        };
        let mut end = first.start;
        let count = chords
            .iter()
            .take_while(|c| {
                let connected = (c.start - end).abs() < 0.05;
                end = c.start + c.duration;
                connected && c.duration < 0.8 && beat_of(c) == beat_of(first)
            })
            .count();
        count.max(1)
    }
}

fn draw_flags(painter: &Painter, tip: Pos2, count: u8, up: bool, s: f32, color: Color32) {
    let direction = if up { 1.0 } else { -1.0 };
    for index in 0..count {
        let start = tip + vec2(0.0, direction * f32::from(index) * 0.8 * s);
        let bend = start + vec2(0.9 * s, direction * 0.9 * s);
        let end = start + vec2(0.7 * s, direction * 1.9 * s);
        painter.line_segment([start, bend], Stroke::new(0.28 * s, color));
        painter.line_segment([bend, end], Stroke::new(0.14 * s, color));
    }
}

fn draw_beams(
    painter: &Painter,
    chords: &[Chord<'_>],
    y: f32,
    up: bool,
    s: f32,
    x_of: impl Fn(f64) -> f32,
) {
    let inward = if up { 1.0 } else { -1.0 };
    let beam = |from: f32, to: f32, level: f32| {
        let y = y + inward * (level * 0.75 + 0.22) * s;
        painter.hline(from..=to, y, Stroke::new(0.45 * s, theme::INK));
    };
    for pair in chords.windows(2) {
        let (x0, x1) = (x_of(pair[0].start), x_of(pair[1].start));
        let (a, b) = (flags(pair[0].duration), flags(pair[1].duration));
        // A long-short triplet pair is written without a beam.
        if a == 0 || b == 0 {
            continue;
        }
        beam(x0, x1, 0.0);
        match (a, b) {
            (2, 2) => beam(x0, x1, 1.0),
            (1, 2) => beam(x1 - 0.9 * s, x1, 1.0),
            _ => {}
        }
    }
    if let [first, second, ..] = chords {
        if flags(first.duration) == 2 && flags(second.duration) == 1 {
            let x = x_of(first.start);
            beam(x, x + 0.9 * s, 1.0);
        }
    }
}

/// Draws one large note for the reading trainer.
pub fn draw_question(painter: &Painter, rect: Rect, question: Question) {
    painter.rect_filled(rect, 0.0, theme::PAPER);
    let space = (rect.height() / 17.0).clamp(8.0, 22.0);
    let width = (34.0 * space).min(rect.width() - 24.0);
    let (left, right) = (rect.center().x - width / 2.0, rect.center().x + width / 2.0);
    let staff = Staff {
        clef: question.clef,
        bottom: rect.center().y + 2.0 * space,
        space,
    };
    staff.lines(painter, left, right);
    for x in [left, right] {
        let range = staff.top()..=staff.bottom;
        painter.vline(x, range, Stroke::new(2.0_f32, theme::INK));
    }
    staff.header(painter, left, 0);

    let note = question.note;
    let x = rect.center().x + 2.0 * space;
    let y = staff.y(note.step);
    staff.ledger_lines(painter, x, note.step);
    staff.head(painter, pos2(x, y), 1.0, theme::INK);
    if note.accidental != 0 {
        staff.accidental(
            painter,
            x - 2.1 * space,
            note.step,
            note.accidental,
            theme::INK,
        );
    }
    let up = note.step < question.clef.bottom_step() + 4;
    let side = if up { 0.6 } else { -0.6 } * space;
    let tip = if up { y - 3.5 * space } else { y + 3.5 * space };
    let stem = [pos2(x + side, y), pos2(x + side, tip)];
    painter.line_segment(stem, Stroke::new(2.0_f32, theme::INK));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_values() {
        assert_eq!([1.0, 0.5, 0.75, 0.25, 0.375].map(flags), [0, 1, 1, 2, 2]);
        assert_eq!([1.0 / 3.0, 2.0 / 3.0].map(flags), [1, 0]);
        assert!(is_triplet(1.0 / 3.0) && !is_triplet(1.0) && !is_triplet(0.5));
        assert!(is_dotted(1.5) && !is_dotted(1.0));
    }
}

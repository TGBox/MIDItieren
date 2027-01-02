//! Drawing of the falling notes, the piano keyboard and the timing meter.

use crate::chart::{ProgressChart, TimingChart};
use crate::music::{self, Names};
use crate::practice::{State, Target, PERFECT_MS};
use crate::reading::Question;
use crate::rhythm::Meter;
use crate::sheet::{self, SheetView};
use crate::song::Hand;
use crate::theme;
use crate::timeline::Timeline;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

/// Beats visible above the keyboard.
const VISIBLE_BEATS: f64 = 7.0;
const BLACK_WIDTH: f32 = 0.6;
const BLACK_HEIGHT: f32 = 0.62;

pub fn hand_color(hand: Hand) -> Color32 {
    match hand {
        Hand::Left => theme::LEFT_HAND,
        Hand::Right => theme::RIGHT_HAND,
    }
}

/// Maps pitches to horizontal key positions.
struct Keys {
    range: RangeInclusive<u8>,
    left: f32,
    white_width: f32,
}

impl Keys {
    fn new(range: RangeInclusive<u8>, rect: Rect) -> Self {
        let whites = range.clone().filter(|p| !music::is_black(*p)).count();
        Self {
            range,
            left: rect.left(),
            white_width: rect.width() / whites.max(1) as f32,
        }
    }

    fn whites_below(&self, pitch: u8) -> f32 {
        (*self.range.start()..pitch)
            .filter(|p| !music::is_black(*p))
            .count() as f32
    }

    /// Left edge and width of a key.
    fn span(&self, pitch: u8) -> (f32, f32) {
        let x = self.left + self.whites_below(pitch) * self.white_width;
        if music::is_black(pitch) {
            let width = self.white_width * BLACK_WIDTH;
            (x - width / 2.0, width)
        } else {
            (x, self.white_width)
        }
    }
}

/// Smallest readable range around the given notes that starts at C and ends at H.
pub fn key_range(pitches: impl Iterator<Item = u8>) -> RangeInclusive<u8> {
    let (low, high) = pitches.fold((60, 71), |(l, h), p| (l.min(p), h.max(p)));
    let mut low = low / 12 * 12;
    let mut high = high / 12 * 12 + 11;
    // Always show at least three octaves for orientation.
    while high - low < 35 {
        if high < 83 || low < 12 {
            high += 12;
        } else {
            low -= 12;
        }
    }
    low.max(21)..=high.min(108)
}

/// Which keys show their name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyLabels {
    #[default]
    All,
    OnlyC,
    Hidden,
}

/// What is shown above the keyboard.
pub enum Lane<'a> {
    Falling {
        /// Song position in beats.
        position: f64,
    },
    Sheet {
        position: f64,
        show_names: bool,
    },
    Question(Question),
    Metronome(BeatDisplay),
    Analysis(TimingChart<'a>),
    Progress(ProgressChart),
    Hint(&'a str),
}

/// Current state of the running metronome.
pub struct BeatDisplay {
    pub meter: Meter,
    /// Current pulse, None while stopped.
    pub pulse: Option<u32>,
    pub bpm: u32,
    pub silent: bool,
}

pub struct StageView<'a> {
    pub lane: Lane<'a>,
    pub range: RangeInclusive<u8>,
    pub held: &'a BTreeMap<u8, bool>,
    pub targets: &'a [Target],
    /// Pitches to highlight as the next keys to press.
    pub next: Vec<(u8, Hand)>,
    pub timeline: &'a Timeline,
    pub start_beat: f64,
    pub end_beat: f64,
    /// Key signature for sheet music.
    pub fifths: i32,
    pub names: Names,
    pub labels: KeyLabels,
}

impl StageView<'_> {
    /// Draws the stage and returns the key under a pressed mouse button.
    pub fn show(&self, ui: &mut Ui) -> Option<u8> {
        let size = ui.available_size();
        let (response, painter) = ui.allocate_painter(size, Sense::click_and_drag());
        let rect = response.rect;
        let keyboard_height = (rect.height() * 0.34).clamp(90.0, 170.0);
        let split = rect.bottom() - keyboard_height;
        let lane = Rect::from_min_max(rect.min, pos2(rect.right(), split));
        let keyboard = Rect::from_min_max(pos2(rect.left(), split), rect.max);
        let keys = Keys::new(self.range.clone(), rect);

        painter.rect_filled(lane, CornerRadius::ZERO, theme::STAGE);
        let clipped = painter.with_clip_rect(lane);
        match &self.lane {
            Lane::Falling { position } => self.draw_falling(&clipped, lane, &keys, *position),
            Lane::Sheet {
                position,
                show_names,
            } => SheetView {
                targets: self.targets,
                position: *position,
                start_beat: self.start_beat,
                end_beat: self.end_beat,
                timeline: self.timeline,
                fifths: self.fifths,
                names: self.names,
                show_names: *show_names,
                next: &self.next,
            }
            .draw(&clipped, lane),
            Lane::Question(question) => sheet::draw_question(&clipped, lane, *question),
            Lane::Metronome(display) => draw_beats(&clipped, lane, display),
            Lane::Analysis(chart) => {
                let pointer = response.hover_pos().filter(|p| lane.contains(*p));
                if let Some(text) = chart.draw(&clipped, lane, pointer) {
                    response.clone().on_hover_text_at_pointer(text);
                }
            }
            Lane::Progress(chart) => {
                let pointer = response.hover_pos().filter(|p| lane.contains(*p));
                if let Some(text) = chart.draw(&clipped, lane, pointer) {
                    response.clone().on_hover_text_at_pointer(text);
                }
            }
            Lane::Hint(text) => {
                clipped.text(
                    lane.center(),
                    Align2::CENTER_CENTER,
                    text,
                    FontId::proportional(18.0),
                    theme::MUTED,
                );
            }
        }
        self.draw_keyboard(&painter, keyboard, &keys);

        let pointer = response
            .is_pointer_button_down_on()
            .then(|| response.interact_pointer_pos())
            .flatten()?;
        key_at(pointer, keyboard, &keys)
    }

    fn draw_falling(&self, painter: &Painter, lane: Rect, keys: &Keys, position: f64) {
        for pitch in self.range.clone().filter(|p| p % 12 == 0) {
            let x = keys.span(pitch).0;
            painter.vline(x, lane.y_range(), Stroke::new(1.0_f32, theme::LINE));
        }
        let scale = lane.height() / VISIBLE_BEATS as f32;
        let y_of = |beat: f64| lane.bottom() - (beat - position) as f32 * scale;
        self.draw_grid(painter, lane, position, y_of);

        for target in self.targets {
            let note = &target.note;
            if note.start > position + VISIBLE_BEATS || note.start + note.duration < position {
                continue;
            }
            let (x, width) = keys.span(note.pitch);
            let bar = Rect::from_min_max(
                pos2(x + 2.0, y_of(note.start + note.duration) + 2.0),
                pos2(x + width - 2.0, y_of(note.start) - 1.0),
            );
            let color = match target.state {
                State::Pending => hand_color(note.hand),
                State::Hit(_) => theme::GOOD,
                State::Missed => theme::BAD,
            };
            painter.rect_filled(bar, CornerRadius::same(4), color);
            let name = self.names.class(note.pitch);
            let label = match note.finger {
                Some(finger) if width > 34.0 => format!("{name}  {finger}"),
                _ => name,
            };
            if let Some(finger) = note.finger.filter(|_| width <= 34.0 && bar.height() > 32.0) {
                // Narrow notes show the finger above the name.
                painter.text(
                    pos2(bar.center().x, bar.bottom() - 17.0),
                    Align2::CENTER_BOTTOM,
                    finger,
                    FontId::proportional(12.0),
                    theme::INK,
                );
            }
            if bar.height() > 15.0 && width > 15.0 {
                let size = if width > 26.0 { 14.0 } else { 11.0 };
                painter.text(
                    pos2(bar.center().x, bar.bottom() - 2.0),
                    Align2::CENTER_BOTTOM,
                    label,
                    FontId::proportional(size),
                    theme::INK,
                );
            }
        }
    }

    /// Bar and beat lines behind the falling notes.
    fn draw_grid(&self, painter: &Painter, lane: Rect, position: f64, y_of: impl Fn(f64) -> f32) {
        // Lines are also shown in the count-in before the passage.
        let meter = self.timeline.bar_at(self.start_beat).meter;
        let mut beat = self.start_beat - meter.pulse_len;
        while beat >= position {
            self.grid_line(painter, lane, y_of(beat), false);
            beat -= meter.pulse_len;
        }
        let from = position.max(self.start_beat);
        let to = (position + VISIBLE_BEATS).min(self.end_beat + 1e-3);
        for bar in self.timeline.bars(from, to) {
            self.grid_line(painter, lane, y_of(bar.start), true);
            for pulse in 1..bar.meter.pulses {
                let beat = bar.start + f64::from(pulse) * bar.meter.pulse_len;
                if beat < bar.end - 1e-6 {
                    self.grid_line(painter, lane, y_of(beat), false);
                }
            }
            if bar.start >= self.end_beat {
                continue;
            }
            let mut label = format!("Takt {}", bar.index + 1);
            let before = bar.index.checked_sub(1).map(|i| self.timeline.bar(i).meter);
            if before.is_some_and(|meter| meter != bar.meter) {
                label.push_str(&format!(", jetzt {}", bar.meter.label()));
            }
            painter.text(
                pos2(lane.left() + 6.0, y_of(bar.start) - 2.0),
                Align2::LEFT_BOTTOM,
                label,
                FontId::proportional(12.0),
                theme::MUTED,
            );
        }
    }

    fn grid_line(&self, painter: &Painter, lane: Rect, y: f32, is_bar: bool) {
        let color = if is_bar {
            theme::MUTED.gamma_multiply(0.6)
        } else {
            theme::LINE.gamma_multiply(0.7)
        };
        painter.hline(lane.x_range(), y, Stroke::new(1.0_f32, color));
    }

    fn draw_keyboard(&self, painter: &Painter, rect: Rect, keys: &Keys) {
        for black in [false, true] {
            for pitch in self.range.clone().filter(|p| music::is_black(*p) == black) {
                let (x, width) = keys.span(pitch);
                let height = if black {
                    rect.height() * BLACK_HEIGHT
                } else {
                    rect.height()
                };
                let key = Rect::from_min_size(pos2(x, rect.top()), vec2(width, height));
                self.draw_key(painter, key, pitch, black);
            }
        }
    }

    fn draw_key(&self, painter: &Painter, key: Rect, pitch: u8, black: bool) {
        let next = self.next.iter().find(|(p, _)| *p == pitch);
        let fill = match (self.held.get(&pitch), next) {
            (Some(true), _) => theme::GOOD,
            (Some(false), _) => theme::BAD,
            (None, Some((_, hand))) => hand_color(*hand),
            (None, None) if black => theme::BLACK_KEY,
            (None, None) => theme::WHITE_KEY,
        };
        let radius = CornerRadius {
            nw: 0,
            ne: 0,
            sw: 4,
            se: 4,
        };
        painter.rect_filled(key, radius, fill);
        let border = Stroke::new(1.0_f32, theme::INK);
        painter.rect_stroke(key, radius, border, StrokeKind::Inside);

        // White keys keep their plain name in every key signature.
        let names = Names {
            fifths: 0,
            ..self.names
        };
        let is_c = pitch.is_multiple_of(12);
        let (label, size) = match self.labels {
            _ if black => return,
            // C stays readable even on narrow keys.
            KeyLabels::All | KeyLabels::OnlyC if is_c => (
                names.note(pitch),
                if key.width() > 20.0 { 13.0 } else { 9.0 },
            ),
            KeyLabels::All if key.width() > 15.0 => (names.class(pitch), 13.0),
            _ => return,
        };
        painter.text(
            pos2(key.center().x, key.bottom() - 6.0),
            Align2::CENTER_BOTTOM,
            label,
            FontId::proportional(size),
            theme::INK,
        );
    }
}

/// Shows the pulses of a bar as circles and the tempo below.
fn draw_beats(painter: &Painter, rect: Rect, display: &BeatDisplay) {
    let count = display.meter.pulses;
    let spacing = (rect.width() / (count as f32 + 1.0)).min(110.0);
    let radius = (spacing * 0.3).min(rect.height() * 0.14);
    let left = rect.center().x - spacing * (count as f32 - 1.0) / 2.0;
    let y = rect.top() + rect.height() * 0.38;
    for pulse in 0..count {
        let center = pos2(left + pulse as f32 * spacing, y);
        let strong = display.meter.starts_group(pulse);
        let size = if strong { radius } else { radius * 0.72 };
        let active = display.pulse == Some(pulse);
        let color = match (active, pulse) {
            (true, _) if display.silent => theme::MUTED,
            (true, 0) => theme::RIGHT_HAND,
            (true, _) => theme::GOOD,
            (false, _) => theme::RAISED,
        };
        painter.circle_filled(center, size, color);
        painter.text(
            center,
            Align2::CENTER_CENTER,
            pulse + 1,
            FontId::proportional(size * 0.9),
            if active { theme::INK } else { theme::MUTED },
        );
    }
    let tempo = if display.silent {
        "Stiller Takt, zähl weiter".to_owned()
    } else {
        format!("{} Viertel pro Minute", display.bpm)
    };
    painter.text(
        pos2(rect.center().x, y + radius + 44.0),
        Align2::CENTER_CENTER,
        tempo,
        FontId::proportional(22.0),
        theme::TEXT,
    );
}

fn key_at(pointer: Pos2, keyboard: Rect, keys: &Keys) -> Option<u8> {
    if !keyboard.contains(pointer) {
        return None;
    }
    let inside = |pitch: &u8| {
        let (x, width) = keys.span(*pitch);
        (x..x + width).contains(&pointer.x)
    };
    let on_black_row = pointer.y < keyboard.top() + keyboard.height() * BLACK_HEIGHT;
    let mut blacks = keys.range.clone().filter(|p| music::is_black(*p));
    let mut whites = keys.range.clone().filter(|p| !music::is_black(*p));
    on_black_row
        .then(|| blacks.find(inside))
        .flatten()
        .or_else(|| whites.find(inside))
}

/// Draws recent timing offsets on a scale from early (left) to late (right).
pub fn timing_meter(ui: &mut Ui, offsets: &[f64]) {
    const LIMIT_MS: f64 = 250.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let painter = ui.painter_at(rect);
    let bar = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + 26.0));
    let x_of = |ms: f64| {
        let t = (ms / LIMIT_MS).clamp(-1.0, 1.0) as f32;
        bar.center().x + t * (bar.width() / 2.0 - 4.0)
    };
    painter.rect_filled(bar, CornerRadius::same(4), theme::STAGE);
    let perfect = Rect::from_x_y_ranges(x_of(-PERFECT_MS)..=x_of(PERFECT_MS), bar.y_range());
    painter.rect_filled(
        perfect,
        CornerRadius::ZERO,
        theme::GOOD.gamma_multiply(0.25),
    );
    painter.vline(
        bar.center().x,
        bar.y_range(),
        Stroke::new(1.0_f32, theme::MUTED),
    );

    let count = offsets.len();
    for (index, ms) in offsets.iter().enumerate() {
        // Older marks fade out, the newest one is the widest.
        let age = (count - index) as f32;
        let color = if ms.abs() <= PERFECT_MS {
            theme::GOOD
        } else {
            theme::RIGHT_HAND
        };
        let width = if age <= 1.0 { 4.0_f32 } else { 2.0 };
        painter.vline(
            x_of(*ms),
            bar.y_range().shrink(3.0),
            Stroke::new(
                width,
                color.gamma_multiply((1.1 - age * 0.06).clamp(0.2, 1.0)),
            ),
        );
    }
    let font = FontId::proportional(12.0);
    for (x, align, text) in [
        (rect.left(), Align2::LEFT_BOTTOM, "zu früh"),
        (rect.center().x, Align2::CENTER_BOTTOM, "im Takt"),
        (rect.right(), Align2::RIGHT_BOTTOM, "zu spät"),
    ] {
        painter.text(
            pos2(x, rect.bottom()),
            align,
            text,
            font.clone(),
            theme::MUTED,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_range_covers_notes_and_stays_on_the_piano() {
        let range = key_range([60, 67].into_iter());
        assert!(range.end() - range.start() >= 35);
        let range = key_range([21, 108].into_iter());
        assert_eq!(range, 21..=108);
        let range = key_range([55].into_iter());
        assert!(range.contains(&55));
    }

    #[test]
    fn finds_keys_under_the_pointer() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(210.0, 100.0));
        let keys = Keys::new(60..=95, rect);
        assert_eq!(key_at(pos2(1.0, 90.0), rect, &keys), Some(60));
        assert_eq!(key_at(pos2(10.0, 10.0), rect, &keys), Some(61));
        assert_eq!(key_at(pos2(12.0, 90.0), rect, &keys), Some(62));
        assert_eq!(key_at(pos2(10.0, 200.0), rect, &keys), None);
    }
}

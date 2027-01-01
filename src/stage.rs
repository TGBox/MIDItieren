//! Drawing of the falling notes, the piano keyboard and the timing meter.

use crate::music;
use crate::practice::{State, Target, PERFECT_MS};
use crate::song::{Hand, Meter};
use crate::theme;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui,
};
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

pub struct StageView<'a> {
    pub range: RangeInclusive<u8>,
    pub held: &'a BTreeMap<u8, bool>,
    pub targets: &'a [Target],
    /// Pitches to highlight as the next keys to press.
    pub next: Vec<(u8, Hand)>,
    /// Song position in beats, None in free play.
    pub position: Option<f64>,
    pub meter: Meter,
    pub end_beat: f64,
    pub empty_hint: &'a str,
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
        self.draw_lane(&painter.with_clip_rect(lane), lane, &keys);
        self.draw_keyboard(&painter, keyboard, &keys);

        let pointer = response
            .is_pointer_button_down_on()
            .then(|| response.interact_pointer_pos())
            .flatten()?;
        key_at(pointer, keyboard, &keys)
    }

    fn draw_lane(&self, painter: &Painter, lane: Rect, keys: &Keys) {
        for pitch in self.range.clone().filter(|p| p % 12 == 0) {
            let x = keys.span(pitch).0;
            painter.vline(x, lane.y_range(), Stroke::new(1.0_f32, theme::LINE));
        }
        let Some(position) = self.position else {
            painter.text(
                lane.center(),
                Align2::CENTER_CENTER,
                self.empty_hint,
                FontId::proportional(18.0),
                theme::MUTED,
            );
            return;
        };
        let scale = lane.height() / VISIBLE_BEATS as f32;
        let y_of = |beat: f64| lane.bottom() - (beat - position) as f32 * scale;

        let pulse = self.meter.pulse_len;
        let first = (position / pulse).ceil() as i64;
        let last = ((position + VISIBLE_BEATS).min(self.end_beat) / pulse).floor() as i64;
        for index in first..=last {
            let is_bar = index.rem_euclid(i64::from(self.meter.pulses)) == 0;
            let y = y_of(index as f64 * pulse);
            let color = if is_bar {
                theme::MUTED.gamma_multiply(0.6)
            } else {
                theme::LINE.gamma_multiply(0.7)
            };
            painter.hline(lane.x_range(), y, Stroke::new(1.0_f32, color));
            if is_bar && index >= 0 && (index as f64 * pulse) < self.end_beat {
                let bar = index / i64::from(self.meter.pulses) + 1;
                painter.text(
                    pos2(lane.left() + 6.0, y - 2.0),
                    Align2::LEFT_BOTTOM,
                    format!("Takt {bar}"),
                    FontId::proportional(12.0),
                    theme::MUTED,
                );
            }
        }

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
            let label = match note.finger {
                Some(finger) if width > 34.0 => {
                    format!("{}  {finger}", music::class_name(note.pitch))
                }
                _ => music::class_name(note.pitch).to_owned(),
            };
            if bar.height() > 16.0 && width > 18.0 {
                painter.text(
                    pos2(bar.center().x, bar.bottom() - 3.0),
                    Align2::CENTER_BOTTOM,
                    label,
                    FontId::proportional(14.0),
                    theme::INK,
                );
            }
        }
    }

    fn draw_keyboard(&self, painter: &Painter, rect: Rect, keys: &Keys) {
        let order = [false, true];
        for black in order {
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
        painter.rect_stroke(
            key,
            radius,
            Stroke::new(1.0_f32, theme::INK),
            StrokeKind::Inside,
        );
        if !black && key.width() > 15.0 {
            let label = if pitch.is_multiple_of(12) {
                music::note_name(pitch)
            } else {
                music::class_name(pitch).to_owned()
            };
            painter.text(
                pos2(key.center().x, key.bottom() - 6.0),
                Align2::CENTER_BOTTOM,
                label,
                FontId::proportional(13.0),
                theme::INK,
            );
        }
    }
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

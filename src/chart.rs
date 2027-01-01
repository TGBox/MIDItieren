//! Timeline of a recording: every note by its distance from the beat.

use crate::analysis::{Analysis, Mark, Outcome};
use crate::music::Names;
use crate::theme;
use egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};

/// Offsets beyond this are drawn at the edge.
const LIMIT_MS: f64 = 200.0;
const MARK_RADIUS: f32 = 5.0;
/// Notes this close to the pointer show their details.
const HOVER_DISTANCE: f32 = 14.0;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    OnTime,
    OffBeat,
    Wrong,
    Missed,
}

impl Style {
    fn of(mark: &Mark, tolerance: f64) -> Self {
        match mark.outcome {
            Outcome::Timed(ms) if ms.abs() <= tolerance => Self::OnTime,
            Outcome::Timed(_) => Self::OffBeat,
            Outcome::Wrong(_) => Self::Wrong,
            Outcome::Missed => Self::Missed,
        }
    }

    /// Every state has its own shape, so colour is never the only difference.
    fn draw(self, painter: &Painter, center: Pos2) {
        let r = MARK_RADIUS;
        let ring = Stroke::new(1.5_f32, theme::STAGE);
        match self {
            Self::OnTime => {
                painter.circle(center, r, theme::GOOD, ring);
            }
            Self::OffBeat => {
                let r = r + 1.0;
                let corners = [vec2(0.0, -r), vec2(r, 0.0), vec2(0.0, r), vec2(-r, 0.0)];
                let points = corners.map(|c| center + c).to_vec();
                painter.add(Shape::convex_polygon(points, theme::RIGHT_HAND, ring));
            }
            Self::Wrong => {
                let stroke = Stroke::new(2.5_f32, theme::BAD);
                painter.line_segment([center + vec2(-r, -r), center + vec2(r, r)], stroke);
                painter.line_segment([center + vec2(-r, r), center + vec2(r, -r)], stroke);
            }
            Self::Missed => {
                painter.circle_stroke(center, r, Stroke::new(2.0_f32, theme::BAD));
            }
        }
    }
}

pub struct TimingChart<'a> {
    pub analysis: &'a Analysis,
    pub tolerance: f64,
    pub names: Names,
    /// Playback position in seconds.
    pub playhead: Option<f64>,
}

impl TimingChart<'_> {
    /// Draws the chart and returns the description of the note under the pointer.
    pub fn draw(&self, painter: &Painter, rect: Rect, pointer: Option<Pos2>) -> Option<String> {
        let plot = Rect::from_min_max(
            rect.min + vec2(96.0, 46.0),
            pos2(rect.right() - 24.0, rect.bottom() - 86.0),
        );
        let marks = &self.analysis.marks;
        let times = || marks.iter().map(|m| m.time);
        let start = times().fold(0.0, f64::min);
        let end = times().fold(start + 1.0, f64::max);
        let x_of = |time: f64| {
            let share = ((time - start) / (end - start)) as f32;
            plot.left() + 10.0 + share * (plot.width() - 20.0)
        };
        let y_of = |ms: f64| {
            let share = (ms.clamp(-LIMIT_MS, LIMIT_MS) / LIMIT_MS) as f32;
            plot.center().y - share * plot.height() / 2.0
        };
        // Wrong and missed notes have no offset and get their own rows.
        let wrong_row = plot.bottom() + 20.0;
        let missed_row = wrong_row + 20.0;

        self.draw_legend(painter, pos2(plot.left(), rect.top() + 22.0));
        self.draw_axes(painter, plot, [wrong_row, missed_row], y_of);
        draw_seconds(painter, plot, missed_row, start, end, x_of);

        if let Some(time) = self.playhead.filter(|t| (start..=end).contains(t)) {
            let range = plot.top()..=missed_row + 8.0;
            painter.vline(x_of(time), range, Stroke::new(1.5_f32, theme::TEXT));
        }

        let mut closest: Option<(f32, &Mark, Pos2)> = None;
        for mark in marks {
            let y = match mark.outcome {
                Outcome::Timed(ms) => y_of(ms),
                Outcome::Wrong(_) => wrong_row,
                Outcome::Missed => missed_row,
            };
            let center = pos2(x_of(mark.time), y);
            Style::of(mark, self.tolerance).draw(painter, center);
            let Some(pointer) = pointer else {
                continue;
            };
            let distance = pointer.distance(center);
            if distance < HOVER_DISTANCE && closest.is_none_or(|(d, ..)| distance < d) {
                closest = Some((distance, mark, center));
            }
        }
        let (_, mark, center) = closest?;
        let highlight = Stroke::new(1.5_f32, theme::TEXT);
        painter.circle_stroke(center, MARK_RADIUS + 4.0, highlight);
        Some(mark.text(self.names))
    }

    fn draw_legend(&self, painter: &Painter, start: Pos2) {
        let mut x = start.x;
        for (style, text) in [
            (Style::OnTime, "im Takt"),
            (Style::OffBeat, "zu früh oder zu spät"),
            (Style::Wrong, "falsche Taste"),
            (Style::Missed, "ausgelassen"),
        ] {
            style.draw(painter, pos2(x + MARK_RADIUS, start.y));
            let label = painter.text(
                pos2(x + 18.0, start.y),
                Align2::LEFT_CENTER,
                text,
                FontId::proportional(13.0),
                theme::MUTED,
            );
            x = label.right() + 22.0;
        }
    }

    fn draw_axes(&self, painter: &Painter, plot: Rect, rows: [f32; 2], y_of: impl Fn(f64) -> f32) {
        let band =
            Rect::from_x_y_ranges(plot.x_range(), y_of(self.tolerance)..=y_of(-self.tolerance));
        painter.rect_filled(band, 0.0, theme::GOOD.gamma_multiply(0.14));
        let label = |y: f32, text: String, color: Color32| {
            let font = FontId::proportional(12.0);
            painter.text(
                pos2(plot.left() - 8.0, y),
                Align2::RIGHT_CENTER,
                text,
                font,
                color,
            );
        };
        for ms in [LIMIT_MS, LIMIT_MS / 2.0, 0.0, -LIMIT_MS / 2.0, -LIMIT_MS] {
            let (width, color) = if ms == 0.0 {
                (1.5_f32, theme::MUTED)
            } else {
                (1.0, theme::LINE)
            };
            painter.hline(plot.x_range(), y_of(ms), Stroke::new(width, color));
            let text = match ms {
                0.0 => "Schlag".to_owned(),
                ms if ms > 0.0 => format!("+{ms:.0} ms"),
                ms => format!("−{:.0} ms", -ms),
            };
            label(y_of(ms), text, theme::MUTED);
        }
        label(y_of(LIMIT_MS) - 16.0, "zu spät".to_owned(), theme::TEXT);
        label(y_of(-LIMIT_MS * 0.75), "zu früh".to_owned(), theme::TEXT);
        label(rows[0], "falsch".to_owned(), theme::TEXT);
        label(rows[1], "ausgelassen".to_owned(), theme::TEXT);
    }
}

fn draw_seconds(
    painter: &Painter,
    plot: Rect,
    below: f32,
    start: f64,
    end: f64,
    x_of: impl Fn(f64) -> f32,
) {
    let most_labels = f64::from(plot.width() / 70.0);
    let step = [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0]
        .into_iter()
        .find(|step| (end - start) / step <= most_labels)
        .unwrap_or(1800.0);
    let mut time = 0.0;
    while time <= end {
        let seconds = time as u64;
        painter.text(
            pos2(x_of(time), below + 24.0),
            Align2::CENTER_CENTER,
            format!("{}:{:02}", seconds / 60, seconds % 60),
            FontId::proportional(12.0),
            theme::MUTED,
        );
        time += step;
    }
}

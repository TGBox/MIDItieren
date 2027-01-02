//! Charts for timing analyses: the notes of a recording and the progress over time.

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

/// Result of one session.
pub struct ProgressPoint {
    pub percent: u32,
    /// Date below the chart.
    pub label: String,
    /// Shown when the pointer is on the point.
    pub details: String,
}

/// Share of notes in time over all sessions of an exercise, oldest first.
pub struct ProgressChart {
    pub points: Vec<ProgressPoint>,
}

impl ProgressChart {
    /// Draws the chart and returns the description of the point under the pointer.
    pub fn draw(&self, painter: &Painter, rect: Rect, pointer: Option<Pos2>) -> Option<String> {
        const WIDEST_STEP: f32 = 140.0;
        const LABEL_WIDTH: f32 = 54.0;
        let plot = Rect::from_min_max(
            rect.min + vec2(76.0, 52.0),
            pos2(rect.right() - 40.0, rect.bottom() - 46.0),
        );
        let small = || FontId::proportional(12.0);
        painter.text(
            pos2(plot.left(), rect.top() + 22.0),
            Align2::LEFT_CENTER,
            "Anteil der Töne im Takt",
            FontId::proportional(14.0),
            theme::TEXT,
        );
        let y_of = |percent: u32| plot.bottom() - percent as f32 / 100.0 * plot.height();
        for percent in [0, 25, 50, 75, 100] {
            let y = y_of(percent);
            painter.hline(plot.x_range(), y, Stroke::new(1.0_f32, theme::LINE));
            painter.text(
                pos2(plot.left() - 10.0, y),
                Align2::RIGHT_CENTER,
                format!("{percent} %"),
                small(),
                theme::MUTED,
            );
        }

        let gaps = self.points.len().saturating_sub(1).max(1) as f32;
        let step = ((plot.width() - 40.0) / gaps).min(WIDEST_STEP);
        let center = |index: usize, point: &ProgressPoint| {
            pos2(
                plot.left() + 20.0 + index as f32 * step,
                y_of(point.percent),
            )
        };
        let centers: Vec<Pos2> = self
            .points
            .iter()
            .enumerate()
            .map(|(index, point)| center(index, point))
            .collect();
        let line = Stroke::new(2.0_f32, theme::RIGHT_HAND);
        painter.add(Shape::line(centers.clone(), line));
        // Labels are thinned out from the end, so the latest session always has one.
        let every = (LABEL_WIDTH / step).ceil().max(1.0) as usize;
        let last = self.points.len().saturating_sub(1);
        let radius = MARK_RADIUS.min(step * 0.4).max(2.0);
        for (index, (point, center)) in self.points.iter().zip(&centers).enumerate() {
            let ring = Stroke::new(2.0_f32, theme::STAGE);
            painter.circle(*center, radius + 1.0, theme::RIGHT_HAND, ring);
            if (last - index).is_multiple_of(every) {
                painter.text(
                    pos2(center.x, plot.bottom() + 18.0),
                    Align2::CENTER_CENTER,
                    &point.label,
                    small(),
                    theme::MUTED,
                );
            }
        }
        if let (Some(point), Some(center)) = (self.points.last(), centers.last()) {
            // The latest value is the one that matters most.
            let above = point.percent < 90;
            painter.text(
                *center + vec2(0.0, if above { -12.0 } else { 12.0 }),
                if above {
                    Align2::CENTER_BOTTOM
                } else {
                    Align2::CENTER_TOP
                },
                format!("{} %", point.percent),
                FontId::proportional(14.0),
                theme::TEXT,
            );
        }
        let pointer = pointer?;
        let (index, center) = centers
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.distance(pointer).total_cmp(&b.1.distance(pointer)))
            .filter(|(_, c)| c.distance(pointer) < HOVER_DISTANCE)?;
        painter.circle_stroke(*center, radius + 5.0, Stroke::new(1.5_f32, theme::TEXT));
        let point = &self.points[index];
        Some(format!("{} % im Takt\n{}", point.percent, point.details))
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

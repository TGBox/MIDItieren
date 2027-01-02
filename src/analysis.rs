//! Evaluates how well the notes of a recording hit the beat.

use crate::music::Names;
use crate::practice::timing_text;
use serde::{Deserialize, Serialize};

/// Largest deviation that still counts as in time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tolerance {
    Strict,
    #[default]
    Normal,
    Relaxed,
}

impl Tolerance {
    pub const ALL: [Self; 3] = [Self::Strict, Self::Normal, Self::Relaxed];

    pub fn ms(self) -> f64 {
        match self {
            Self::Strict => 30.0,
            Self::Normal => 50.0,
            Self::Relaxed => 80.0,
        }
    }

    pub fn label(self) -> String {
        let name = match self {
            Self::Strict => "Streng",
            Self::Normal => "Normal",
            Self::Relaxed => "Locker",
        };
        format!("{name} (±{:.0} ms)", self.ms())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    /// Right note with its offset from the beat in milliseconds; negative is early.
    Timed(f64),
    /// Wrong key, with the note that was due if there was one.
    Wrong(Option<u8>),
    Missed,
}

/// A judged note of a recording.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "(f64, u8, Outcome)", into = "(f64, u8, Outcome)")]
pub struct Mark {
    /// Seconds from the first note of the recording.
    pub time: f64,
    pub pitch: u8,
    pub outcome: Outcome,
}

impl From<(f64, u8, Outcome)> for Mark {
    fn from((time, pitch, outcome): (f64, u8, Outcome)) -> Self {
        Self {
            time,
            pitch,
            outcome,
        }
    }
}

/// Short form for files, rounded to what can be perceived.
impl From<Mark> for (f64, u8, Outcome) {
    fn from(mark: Mark) -> Self {
        let outcome = match mark.outcome {
            Outcome::Timed(ms) => Outcome::Timed((ms * 10.0).round() / 10.0),
            other => other,
        };
        ((mark.time * 1000.0).round() / 1000.0, mark.pitch, outcome)
    }
}

impl Mark {
    pub fn text(&self, names: Names) -> String {
        let name = names.note(self.pitch);
        match self.outcome {
            Outcome::Timed(ms) if ms.abs() < 0.5 => format!("{name}: genau auf dem Schlag"),
            Outcome::Timed(ms) => {
                let side = if ms < 0.0 { "zu früh" } else { "zu spät" };
                format!("{name}: {:.0} ms {side}", ms.abs())
            }
            Outcome::Wrong(Some(expected)) => {
                format!("{name} gespielt, erwartet war {}", names.note(expected))
            }
            Outcome::Wrong(None) => format!("{name} war hier nicht dran"),
            Outcome::Missed => format!("{name} ausgelassen"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub on_time: usize,
    pub early: usize,
    pub late: usize,
    pub wrong: usize,
    pub missed: usize,
}

impl Counts {
    /// Notes that should have been played. Wrong keys are extra and not included.
    pub fn total(self) -> usize {
        self.on_time + self.early + self.late + self.missed
    }

    /// Share of these notes that were played in time.
    pub fn percent(self) -> u32 {
        let total = self.total().max(1);
        (self.on_time as f64 / total as f64 * 100.0).round() as u32
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Analysis {
    /// What was played, with tone names in braces. Equal exercises can be compared.
    pub exercise: String,
    pub tempo: String,
    /// Spelling center for note names.
    pub spelling: i32,
    /// Sorted by time.
    pub marks: Vec<Mark>,
}

impl Analysis {
    pub fn counts(&self, tolerance: f64) -> Counts {
        let mut counts = Counts::default();
        for mark in &self.marks {
            let counter = match mark.outcome {
                Outcome::Timed(ms) if ms.abs() <= tolerance => &mut counts.on_time,
                Outcome::Timed(ms) if ms < 0.0 => &mut counts.early,
                Outcome::Timed(_) => &mut counts.late,
                Outcome::Wrong(_) => &mut counts.wrong,
                Outcome::Missed => &mut counts.missed,
            };
            *counter += 1;
        }
        counts
    }

    fn offsets(&self) -> Vec<f64> {
        let offset = |mark: &Mark| match mark.outcome {
            Outcome::Timed(ms) => Some(ms),
            _ => None,
        };
        self.marks.iter().filter_map(offset).collect()
    }

    /// Average offset; negative means early.
    pub fn mean_ms(&self) -> Option<f64> {
        mean(&self.offsets())
    }

    /// Average distance from the mean, a measure of steadiness.
    pub fn spread_ms(&self) -> Option<f64> {
        let offsets = self.offsets();
        let center = mean(&offsets)?;
        let distances: Vec<f64> = offsets.iter().map(|o| (o - center).abs()).collect();
        mean(&distances)
    }

    /// Change of the average offset from the first to the last third.
    fn drift_ms(&self) -> Option<f64> {
        const MIN_NOTES: usize = 9;
        let offsets = self.offsets();
        if offsets.len() < MIN_NOTES {
            return None;
        }
        let third = offsets.len() / 3;
        Some(mean(&offsets[offsets.len() - third..])? - mean(&offsets[..third])?)
    }

    /// Up to three pitches that caused the most problems, worst first.
    pub fn trouble(&self, tolerance: f64) -> Vec<u8> {
        let mut problems: Vec<(usize, u8)> = Vec::new();
        for mark in &self.marks {
            let pitch = match mark.outcome {
                Outcome::Timed(ms) if ms.abs() <= tolerance => continue,
                Outcome::Timed(_) | Outcome::Missed => mark.pitch,
                Outcome::Wrong(expected) => expected.unwrap_or(mark.pitch),
            };
            match problems.iter_mut().find(|(_, p)| *p == pitch) {
                Some((count, _)) => *count += 1,
                None => problems.push((1, pitch)),
            }
        }
        problems.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        problems.into_iter().take(3).map(|(_, p)| p).collect()
    }

    /// One observation that helps with the next attempt.
    pub fn advice(&self, tolerance: f64) -> String {
        const DRIFT_MS: f64 = 35.0;
        let counts = self.counts(tolerance);
        if counts.wrong.max(counts.missed) * 4 > counts.total() {
            return "Viele Töne waren falsch oder fehlten. Üb die Stelle zuerst im Modus \
                    \"Warten\" oder mit weniger Tempo."
                .to_owned();
        }
        if counts.percent() >= 90 {
            return "Sehr genau gespielt. Probier etwas mehr Tempo oder eine strengere Wertung."
                .to_owned();
        }
        if let Some(drift) = self.drift_ms().filter(|d| d.abs() > DRIFT_MS) {
            return if drift < 0.0 {
                "Du wirst im Verlauf schneller als das Metronom. Hör bewusst auf den Klick."
            } else {
                "Du wirst im Verlauf langsamer als das Metronom. Etwas weniger Tempo hilft."
            }
            .to_owned();
        }
        match (self.mean_ms(), self.spread_ms()) {
            (Some(mean), Some(spread)) if mean.abs() > tolerance && spread < mean.abs() => {
                format!(
                    "Du bist gleichmäßig, aber durchgehend versetzt ({}). Fühlt sich dein Spiel \
                     richtig an, stell den Timing-Ausgleich in den Einstellungen nach.",
                    timing_text(mean)
                )
            }
            _ => "Der Abstand zum Schlag schwankt. Zähl laut mit und spiel etwas langsamer."
                .to_owned(),
        }
    }
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analysis(outcomes: &[Outcome]) -> Analysis {
        let marks = outcomes.iter().enumerate().map(|(index, outcome)| Mark {
            time: index as f64,
            pitch: 60 + index as u8 % 5,
            outcome: *outcome,
        });
        Analysis {
            exercise: String::new(),
            tempo: String::new(),
            spelling: 0,
            marks: marks.collect(),
        }
    }

    #[test]
    fn counts_depend_on_the_tolerance() {
        let analysis = analysis(&[
            Outcome::Timed(10.0),
            Outcome::Timed(-60.0),
            Outcome::Timed(70.0),
            Outcome::Wrong(Some(64)),
            Outcome::Missed,
        ]);
        let normal = analysis.counts(Tolerance::Normal.ms());
        let expected = Counts {
            on_time: 1,
            early: 1,
            late: 1,
            wrong: 1,
            missed: 1,
        };
        assert_eq!(normal, expected);
        assert_eq!((normal.total(), normal.percent()), (4, 25));
        let relaxed = analysis.counts(Tolerance::Relaxed.ms());
        assert_eq!((relaxed.on_time, relaxed.percent()), (3, 75));
        // The wrong key counts for the note that was due, here the missed one.
        assert_eq!(analysis.trouble(50.0), [64, 61, 62]);
    }

    #[test]
    fn empty_analysis_is_harmless() {
        let analysis = analysis(&[]);
        assert_eq!(analysis.counts(50.0).percent(), 0);
        assert_eq!((analysis.mean_ms(), analysis.spread_ms()), (None, None));
    }

    #[test]
    fn advice_names_the_main_problem() {
        let advice = |outcomes: &[Outcome]| analysis(outcomes).advice(50.0);
        let timed = |f: fn(i32) -> i32| -> Vec<Outcome> {
            (0..12).map(|i| Outcome::Timed(f64::from(f(i)))).collect()
        };
        assert!(advice(&timed(|_| 5)).contains("Sehr genau"));
        assert!(advice(&timed(|i| -i * 15)).contains("schneller"));
        assert!(advice(&timed(|_| 120)).contains("versetzt"));
        assert!(advice(&timed(|i| if i % 2 == 0 { 90 } else { -90 })).contains("schwankt"));
        assert!(advice(&[Outcome::Missed, Outcome::Timed(0.0)]).contains("Warten"));
    }
}

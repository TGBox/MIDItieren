//! Practice engine: compares played notes with a passage and judges pitch and timing.
//!
//! The engine knows nothing about clocks or devices. Callers pass the time in seconds
//! since the run started, which keeps it independent of the input source.

use crate::music::Names;
use crate::song::{Note, CHORD_EPSILON};
use crate::timeline::{Bar, Timeline};

/// Notes this close to the beat count as exactly in time.
pub const PERFECT_MS: f64 = 50.0;
/// Notes further away than this are off the beat, even if the pitch is right.
const MAX_WINDOW_S: f64 = 0.25;
/// A right note counts at most this many quarter notes late, or as long as it lasts.
const MAX_LATE_BEATS: f64 = 1.0;
/// A right note counts at most this many quarter notes early, if nothing else is due.
const MAX_EARLY_BEATS: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The song waits until the right notes are played.
    Wait,
    /// The song runs with the metronome and timing is judged.
    Tempo,
    /// The app plays the passage, nothing is judged.
    Listen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Pending,
    /// Played. The offset is known in tempo mode only; negative means early.
    Hit(Option<f64>),
    Missed,
}

#[derive(Clone, Debug)]
pub struct Target {
    pub note: Note,
    pub state: State,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Correct,
    /// Right pitch, with the offset from the beat in milliseconds.
    Timed(f64),
    Wrong {
        played: u8,
        expected: Option<u8>,
    },
}

impl Verdict {
    pub fn is_good(&self) -> bool {
        !matches!(self, Self::Wrong { .. })
    }

    pub fn text(&self, names: Names) -> String {
        match self {
            Self::Correct => "Richtig".to_owned(),
            Self::Timed(ms) if ms.abs() > MAX_WINDOW_S * 1000.0 => {
                format!("Richtiger Ton, aber {}", timing_text(*ms))
            }
            Self::Timed(ms) => timing_text(*ms),
            Self::Wrong {
                played,
                expected: Some(expected),
            } if played % 12 == expected % 12 => format!(
                "Richtiger Ton, falsche Oktave: {} statt {}",
                names.note(*played),
                names.note(*expected)
            ),
            Self::Wrong {
                played,
                expected: Some(expected),
            } => format!(
                "{} gespielt, erwartet war {}",
                names.note(*played),
                names.note(*expected)
            ),
            Self::Wrong {
                played,
                expected: None,
            } => format!("{} war hier nicht dran", names.note(*played)),
        }
    }
}

pub fn timing_text(ms: f64) -> String {
    if ms.abs() <= PERFECT_MS {
        "Genau im Takt".to_owned()
    } else if ms < 0.0 {
        format!("{:.0} ms zu früh", -ms)
    } else {
        format!("{ms:.0} ms zu spät")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub total: usize,
    pub hits: usize,
    /// Hits with the right pitch that were clearly too early or too late.
    pub off_beat: usize,
    pub wrong: usize,
    pub missed: usize,
    /// Average offset from the beat; negative means early. None without timing.
    pub mean_ms: Option<f64>,
    /// Average absolute deviation around the mean.
    pub spread_ms: Option<f64>,
    /// Pitches with the most mistakes, worst first.
    pub trouble: Vec<u8>,
}

impl Summary {
    /// Share of correct notes in time, with wrong extra notes counting against the player.
    pub fn percent(&self) -> u32 {
        let all = self.total + self.wrong;
        if all == 0 {
            return 0;
        }
        ((self.hits - self.off_beat) as f64 / all as f64 * 100.0).round() as u32
    }

    /// One concrete recommendation for the next attempt.
    pub fn advice(&self, names: Names) -> String {
        if self.percent() < 80 && self.mean_ms.is_some() {
            return "Nimm das Tempo zurück oder üb den Abschnitt zuerst im Warte-Modus.".to_owned();
        }
        if !self.trouble.is_empty() && self.percent() < 95 {
            return format!(
                "Achte besonders auf {}.",
                names.list(self.trouble.iter().copied())
            );
        }
        match (self.mean_ms, self.spread_ms) {
            (Some(mean), _) if mean < -PERFECT_MS => {
                "Du eilst voraus. Warte bewusst auf den Klick.".to_owned()
            }
            (Some(mean), _) if mean > PERFECT_MS => "Du kommst durchgehend etwas spät. Wenn sich \
                 dein Spiel richtig anfühlt, stell den Timing-Ausgleich nach."
                .to_owned(),
            (Some(_), Some(spread)) if spread > PERFECT_MS => {
                "Die Töne stimmen, der Takt schwankt noch. Zähl laut mit.".to_owned()
            }
            (Some(_), _) => "Sehr sauber. Erhöh das Tempo ein wenig.".to_owned(),
            (None, _) => "Die Töne sitzen. Spiel den Abschnitt jetzt im Takt.".to_owned(),
        }
    }
}

pub struct Practice {
    pub mode: Mode,
    pub targets: Vec<Target>,
    pub start_beat: f64,
    pub end_beat: f64,
    timeline: Timeline,
    /// Played tempo relative to the original, 0.5 is half as fast.
    speed: f64,
    wrong: usize,
    mistakes: Vec<u8>,
}

impl Practice {
    pub fn new(
        mode: Mode,
        notes: Vec<Note>,
        (start_beat, end_beat): (f64, f64),
        timeline: Timeline,
        speed: f64,
    ) -> Self {
        let targets = notes
            .into_iter()
            .map(|note| Target {
                note,
                state: State::Pending,
            })
            .collect();
        Self {
            mode,
            targets,
            start_beat,
            end_beat,
            timeline,
            speed: speed.max(0.01),
            wrong: 0,
            mistakes: Vec::new(),
        }
    }

    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }

    /// Quarter notes before the passage starts: one bar in its meter and tempo.
    fn count_in(&self) -> f64 {
        match self.mode {
            Mode::Tempo => self.timeline.bar_at(self.start_beat).meter.bar_len(),
            Mode::Wait | Mode::Listen => 0.0,
        }
    }

    fn seconds_per_beat(&self, beat: f64) -> f64 {
        60.0 / (self.timeline.bpm_at(beat) * self.speed)
    }

    /// Time in seconds at which a beat of the song sounds.
    pub fn time_of(&self, beat: f64) -> f64 {
        let start = self.start_beat;
        let count_in = self.count_in() * self.seconds_per_beat(start);
        if beat < start {
            // The count-in does not follow the tempo of the bars before the passage.
            return count_in + (beat - start) * self.seconds_per_beat(start);
        }
        count_in + (self.timeline.seconds(beat) - self.timeline.seconds(start)) / self.speed
    }

    fn beat_at(&self, time: f64) -> f64 {
        let start = self.start_beat;
        let played = time - self.count_in() * self.seconds_per_beat(start);
        if played < 0.0 {
            return start + played / self.seconds_per_beat(start);
        }
        let begin = self.timeline.seconds(start);
        self.timeline.beat_at(begin + played * self.speed)
    }

    /// Song position in beats. In wait mode this is the next note to play.
    pub fn position(&self, time: f64) -> f64 {
        match self.mode {
            Mode::Tempo | Mode::Listen => self.beat_at(time),
            Mode::Wait => self.next_start().unwrap_or(self.end_beat),
        }
    }

    /// Bar counted from the count-in, which has the number zero. None after the end.
    pub fn bar(&self, index: u32) -> Option<Bar> {
        // Sections start on bar lines, so bars and the passage stay aligned.
        let first = self.timeline.bar_at(self.start_beat);
        let Some(offset) = index.checked_sub(1) else {
            return Some(Bar {
                start: self.start_beat - self.count_in(),
                end: self.start_beat,
                ..first
            });
        };
        let bar = self.timeline.bar(first.index + offset);
        (bar.start < self.end_beat - 1e-6).then_some(bar)
    }

    /// Largest accepted deviation, narrower at fast tempos so neighbours stay apart.
    fn window(&self, beat: f64) -> f64 {
        (self.seconds_per_beat(beat) * 0.45).min(MAX_WINDOW_S)
    }

    /// Time until which a note can still be played late: while it sounds.
    fn late_limit(&self, note: &Note) -> f64 {
        let length = note.duration.min(MAX_LATE_BEATS);
        let end = self.time_of((note.start + length).min(self.end_beat));
        end.max(self.time_of(note.start) + self.window(note.start))
    }

    fn next_start(&self) -> Option<f64> {
        self.targets
            .iter()
            .filter(|t| t.state == State::Pending)
            .map(|t| t.note.start)
            .reduce(f64::min)
    }

    /// Pending notes of the next chord.
    pub fn next_targets(&self) -> impl Iterator<Item = &Target> {
        let start = self.next_start().unwrap_or(f64::INFINITY);
        self.targets
            .iter()
            .filter(move |t| t.state == State::Pending && t.note.start <= start + CHORD_EPSILON)
    }

    /// Judges a pressed key.
    pub fn note_on(&mut self, pitch: u8, time: f64) -> Option<Verdict> {
        match self.mode {
            Mode::Listen => None,
            Mode::Wait => Some(self.judge_wait(pitch)),
            Mode::Tempo => self.judge_tempo(pitch, time),
        }
    }

    fn judge_wait(&mut self, pitch: u8) -> Verdict {
        let start = self.next_start().unwrap_or(f64::INFINITY);
        let hit = self.targets.iter_mut().find(|t| {
            t.state == State::Pending
                && t.note.pitch == pitch
                && t.note.start <= start + CHORD_EPSILON
        });
        if let Some(target) = hit {
            target.state = State::Hit(None);
            return Verdict::Correct;
        }
        let expected = self.next_targets().map(|t| t.note.pitch);
        let expected = expected.min_by_key(|p| p.abs_diff(pitch));
        self.register_wrong(pitch, expected)
    }

    fn judge_tempo(&mut self, pitch: u8, time: f64) -> Option<Verdict> {
        // Playing along during the count-in is fine.
        if time < self.time_of(self.start_beat) - self.window(self.start_beat) {
            return None;
        }
        let offsets: Vec<f64> = self
            .targets
            .iter()
            .map(|t| time - self.time_of(t.note.start))
            .collect();
        let nearest = |matches: &dyn Fn(&Target, f64) -> bool| {
            // Players tend to react late, so with repeated notes a delay is more likely
            // than an equally early next note.
            let distance = |offset: f64| if offset < 0.0 { -2.0 * offset } else { offset };
            self.targets
                .iter()
                .zip(&offsets)
                .enumerate()
                .filter(|(_, (t, offset))| t.state == State::Pending && matches(t, **offset))
                .min_by(|(_, (_, a)), (_, (_, b))| distance(**a).total_cmp(&distance(**b)))
                .map(|(index, _)| index)
        };
        let due = |t: &Target, offset: f64| {
            offset >= -self.window(t.note.start) && time <= self.late_limit(&t.note)
        };
        let early = |t: &Target, offset: f64| {
            offset < 0.0 && -offset <= MAX_EARLY_BEATS * self.seconds_per_beat(t.note.start)
        };
        let expected = nearest(&due);
        let hit = nearest(&|t, offset| t.note.pitch == pitch && due(t, offset)).or_else(|| {
            // Far too early is only plausible while no other note is waiting.
            let hit = nearest(&|t, offset| t.note.pitch == pitch && early(t, offset));
            hit.filter(|_| expected.is_none())
        });
        if let Some(index) = hit {
            let ms = offsets[index] * 1000.0;
            self.targets[index].state = State::Hit(Some(ms));
            return Some(Verdict::Timed(ms));
        }
        let expected = expected.map(|index| self.targets[index].note.pitch);
        Some(self.register_wrong(pitch, expected))
    }

    fn register_wrong(&mut self, played: u8, expected: Option<u8>) -> Verdict {
        self.wrong += 1;
        self.mistakes.extend(expected);
        Verdict::Wrong { played, expected }
    }

    /// Marks notes as missed once their time has passed.
    /// Returns pitch and due time of the newly missed notes.
    pub fn advance(&mut self, time: f64) -> Vec<(u8, f64)> {
        let mut missed = Vec::new();
        if self.mode != Mode::Tempo {
            return missed;
        }
        for index in 0..self.targets.len() {
            let target = &self.targets[index];
            if target.state != State::Pending {
                continue;
            }
            let due = self.time_of(target.note.start);
            if time > self.late_limit(&target.note) {
                let pitch = target.note.pitch;
                missed.push((pitch, due));
                self.mistakes.push(pitch);
                self.targets[index].state = State::Missed;
            }
        }
        missed
    }

    pub fn is_finished(&self, time: f64) -> bool {
        match self.mode {
            Mode::Wait => self.next_start().is_none(),
            Mode::Tempo | Mode::Listen => {
                time > self.time_of(self.end_beat) + self.window(self.end_beat)
            }
        }
    }

    pub fn summary(&self) -> Summary {
        let count = |f: fn(&State) -> bool| self.targets.iter().filter(|t| f(&t.state)).count();
        let offsets: Vec<f64> = self
            .targets
            .iter()
            .filter_map(|t| match t.state {
                State::Hit(offset) => offset,
                _ => None,
            })
            .collect();
        let mean = |values: &[f64]| {
            (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
        };
        let mean_ms = mean(&offsets);
        let off_beat = |t: &&Target| matches!(t.state, State::Hit(Some(ms)) if ms.abs() > self.window(t.note.start) * 1000.0);
        let spread_ms = mean_ms.and_then(|m| {
            let deviations: Vec<f64> = offsets.iter().map(|o| (o - m).abs()).collect();
            mean(&deviations)
        });

        let mut trouble: Vec<(usize, u8)> = Vec::new();
        for pitch in &self.mistakes {
            match trouble.iter_mut().find(|(_, p)| p == pitch) {
                Some((n, _)) => *n += 1,
                None => trouble.push((1, *pitch)),
            }
        }
        trouble.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        Summary {
            total: self.targets.len(),
            hits: count(|s| matches!(s, State::Hit(_))),
            off_beat: self.targets.iter().filter(off_beat).count(),
            wrong: self.wrong,
            missed: count(|s| *s == State::Missed),
            mean_ms,
            spread_ms,
            trouble: trouble.into_iter().take(3).map(|(_, p)| p).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rhythm::Meter;
    use crate::song::{parse_voice, Hand};

    /// 60 bpm, so one beat is one second and the count-in lasts four seconds.
    fn practice(mode: Mode, text: &str) -> Practice {
        let (notes, _) = parse_voice(text, Hand::Right).unwrap();
        let end = notes
            .iter()
            .map(|n| n.start + n.duration)
            .fold(0.0, f64::max);
        let timeline = Timeline::steady(Meter::FOUR_FOUR, 60.0);
        Practice::new(mode, notes, (0.0, end), timeline, 1.0)
    }

    #[test]
    fn wait_mode_requires_whole_chord() {
        let mut p = practice(Mode::Wait, "C4+E4 G4");
        assert_eq!(p.note_on(60, 0.0), Some(Verdict::Correct));
        assert_eq!(p.position(0.0), 0.0);
        let wrong = p.note_on(67, 0.0);
        assert!(matches!(
            wrong,
            Some(Verdict::Wrong {
                expected: Some(64),
                ..
            })
        ));
        p.note_on(64, 0.0);
        assert_eq!(p.position(0.0), 1.0);
        p.note_on(67, 0.0);
        assert!(p.is_finished(0.0));
        let s = p.summary();
        assert_eq!((s.hits, s.wrong, s.percent()), (3, 1, 75));
        assert_eq!(s.trouble, vec![64]);
    }

    #[test]
    fn tempo_mode_measures_offsets() {
        let mut p = practice(Mode::Tempo, "C4 D4 E4 F4");
        assert_eq!(p.note_on(60, 1.0), None, "count-in is not judged");
        let Some(Verdict::Timed(early)) = p.note_on(60, 3.9) else {
            panic!("expected a hit");
        };
        assert!((early + 100.0).abs() < 1e-6);
        assert!(matches!(p.note_on(62, 5.02), Some(Verdict::Timed(_))));
        let wrong = p.note_on(65, 6.0);
        assert!(matches!(
            wrong,
            Some(Verdict::Wrong {
                expected: Some(64),
                ..
            })
        ));
        p.advance(7.1);
        assert_eq!(p.targets[2].state, State::Missed);
        assert_eq!(p.targets[3].state, State::Pending);
        p.advance(9.0);
        assert!(p.is_finished(9.0));
        let s = p.summary();
        assert_eq!((s.hits, s.missed, s.wrong), (2, 2, 1));
        assert!((s.mean_ms.unwrap() + 40.0).abs() < 1e-6);
    }

    #[test]
    fn late_notes_count_while_they_sound() {
        let mut p = practice(Mode::Tempo, "C4:0.5 D4:0.5 E4:2 F4");
        p.note_on(60, 4.2);
        p.note_on(62, 4.7);
        assert!(p.advance(5.6).is_empty(), "E4 still sounds");
        let verdict = p.note_on(64, 5.6).unwrap();
        assert!(matches!(verdict, Verdict::Timed(_)), "{verdict:?}");
        assert_eq!(
            verdict.text(Names::default()),
            "Richtiger Ton, aber 600 ms zu spät"
        );
        p.note_on(65, 7.0);
        let s = p.summary();
        assert_eq!((s.hits, s.off_beat, s.wrong, s.missed), (4, 1, 0, 0));
        assert_eq!(s.percent(), 75);
    }

    #[test]
    fn very_early_notes_count_only_while_nothing_is_due() {
        let mut p = practice(Mode::Tempo, "C4 D4");
        assert!(matches!(
            p.note_on(62, 4.6),
            Some(Verdict::Wrong {
                expected: Some(60),
                ..
            })
        ));
        p.note_on(60, 4.6);
        assert!(matches!(p.note_on(62, 4.6), Some(Verdict::Timed(ms)) if ms < -300.0));
        assert_eq!(p.summary().off_beat, 1 + 1);
    }

    #[test]
    fn steady_delay_keeps_repeated_notes_in_order() {
        let mut p = practice(Mode::Tempo, "C4:0.5 C4:0.5 C4:0.5 D4");
        for time in [4.3, 4.8, 5.3] {
            p.note_on(60, time);
            p.advance(time);
        }
        let s = p.summary();
        assert_eq!((s.hits, s.wrong, s.missed), (3, 0, 0));
    }

    #[test]
    fn repeated_notes_match_the_nearest_target() {
        let mut p = practice(Mode::Tempo, "C4:0.5 C4:0.5 C4:3");
        p.note_on(60, 4.52);
        assert_eq!(p.targets[0].state, State::Pending);
        assert!(matches!(p.targets[1].state, State::Hit(_)));
    }

    #[test]
    fn bars_cover_count_in_and_passage() {
        let p = practice(Mode::Tempo, "C4:4");
        let time = |index| p.bar(index).map(|b| p.time_of(b.start));
        assert_eq!((time(0), time(1), time(2)), (Some(0.0), Some(4.0), None));
    }

    #[test]
    fn tempo_changes_move_the_beats() {
        let (notes, _) = parse_voice("C4:4 D4:3 E4:3", Hand::Right).unwrap();
        let timeline = Timeline::new(
            vec![(0.0, Meter::FOUR_FOUR), (4.0, Meter::THREE_FOUR)],
            vec![(0.0, 60.0), (4.0, 120.0), (7.0, 60.0)],
        );
        let section = notes[1..].to_vec();
        let p = Practice::new(Mode::Tempo, section, (4.0, 10.0), timeline, 0.5);
        // Half tempo: three beats of a second count in, and later the beats get longer.
        for (beat, time) in [(1.0, 0.0), (4.0, 3.0), (7.0, 6.0), (8.0, 8.0)] {
            assert_eq!(p.time_of(beat), time);
            assert_eq!(p.position(time), beat);
        }
        let bars: Vec<f64> = (0..).map_while(|i| p.bar(i)).map(|b| b.start).collect();
        assert_eq!(bars, [1.0, 4.0, 7.0]);
    }

    #[test]
    fn octave_mistakes_are_explained() {
        let verdict = Verdict::Wrong {
            played: 72,
            expected: Some(60),
        };
        assert!(verdict.text(Names::default()).contains("Oktave"));
    }
}

//! Note reading trainer: picks notes on the staff and checks the answers.

use crate::music::{Names, Spelled};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clef {
    Treble,
    Bass,
}

impl Clef {
    /// Diatonic step of the lowest staff line: E4 or G2.
    pub fn bottom_step(self) -> i32 {
        match self {
            Self::Treble => 30,
            Self::Bass => 18,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClefChoice {
    #[default]
    Treble,
    Bass,
    Both,
}

impl ClefChoice {
    pub const ALL: [Self; 3] = [Self::Treble, Self::Bass, Self::Both];

    pub fn label(self) -> &'static str {
        match self {
            Self::Treble => "Violinschlüssel",
            Self::Bass => "Bassschlüssel",
            Self::Both => "Beide Schlüssel",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    #[default]
    FiveNotes,
    Lines,
    Spaces,
    Staff,
    Ledger,
    Accidentals,
}

impl Level {
    pub const ALL: [Self; 6] = [
        Self::FiveNotes,
        Self::Lines,
        Self::Spaces,
        Self::Staff,
        Self::Ledger,
        Self::Accidentals,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::FiveNotes => "1. Fünf Töne ab C",
            Self::Lines => "2. Auf den Linien",
            Self::Spaces => "3. In den Zwischenräumen",
            Self::Staff => "4. Ganzes Notensystem",
            Self::Ledger => "5. Mit Hilfslinien",
            Self::Accidentals => "6. Mit Vorzeichen",
        }
    }

    /// Explanation with tone names in braces.
    pub fn explanation(self, clef: ClefChoice) -> &'static str {
        match (self, clef) {
            (Self::FiveNotes, ClefChoice::Bass) => {
                "Der Bassschlüssel heißt auch F-Schlüssel: Seine zwei Punkte umschließen die \
                 Linie von {F3}. {C3} liegt im zweiten Zwischenraum von unten."
            }
            (Self::FiveNotes, _) => {
                "Das mittlere {C4} steht auf einer kleinen Hilfslinie unter dem Notensystem. Von \
                 dort geht es abwechselnd Zwischenraum, Linie, Zwischenraum aufwärts."
            }
            (Self::Lines, ClefChoice::Bass) => {
                "Die fünf Linien im Bassschlüssel heißen von unten {G2} {B2} {D3} {F3} {A3}."
            }
            (Self::Lines, _) => {
                "Die fünf Linien im Violinschlüssel heißen von unten {E4} {G4} {B4} {D5} {F5}. \
                 Der Schlüssel kringelt sich um die Linie von {G4}."
            }
            (Self::Spaces, ClefChoice::Bass) => {
                "Die vier Zwischenräume im Bassschlüssel heißen von unten {A2} {C3} {E3} {G3}."
            }
            (Self::Spaces, _) => {
                "Die vier Zwischenräume im Violinschlüssel heißen von unten {F4} {A4} {C5} {E5}."
            }
            (Self::Staff, _) => {
                "Linien und Zwischenräume gemischt. Such dir feste Ankertöne und zähl von dort: \
                 {G4} im Violinschlüssel, {F3} im Bassschlüssel."
            }
            (Self::Ledger, _) => {
                "Töne außerhalb der fünf Linien bekommen Hilfslinien. Gezählt wird genauso weiter."
            }
            (Self::Accidentals, _) => {
                "Ein Kreuz erhöht den Ton um einen Halbton, ein b erniedrigt ihn. Meist landest \
                 du auf der schwarzen Taste rechts oder links daneben."
            }
        }
    }

    /// Steps relative to the bottom line.
    fn offsets(self, clef: Clef) -> Vec<i32> {
        match self {
            Self::FiveNotes => {
                let c = if clef == Clef::Treble { 28 } else { 21 } - clef.bottom_step();
                (c..c + 5).collect()
            }
            Self::Lines => vec![0, 2, 4, 6, 8],
            Self::Spaces => vec![1, 3, 5, 7],
            Self::Staff | Self::Accidentals => (-1..=9).collect(),
            Self::Ledger => (-5..=-1).chain(9..=13).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Question {
    pub clef: Clef,
    pub note: Spelled,
}

impl Question {
    /// Where the note sits, counted from the staff.
    pub fn position_text(self) -> String {
        let offset = self.note.step - self.clef.bottom_step();
        let space = |n: i32| format!("{n}. Zwischenraum von unten");
        match offset {
            0..=8 if offset % 2 == 0 => format!("{}. Linie von unten", offset / 2 + 1),
            1..=7 => space((offset + 1) / 2),
            -1 => "direkt unter der untersten Linie".to_owned(),
            9 => "direkt über der obersten Linie".to_owned(),
            _ => {
                let (distance, side, beyond) = if offset < 0 {
                    (-offset, "unter dem System", "unter")
                } else {
                    (offset - 8, "über dem System", "über")
                };
                let line = distance / 2;
                if distance % 2 == 0 {
                    format!("auf der {line}. Hilfslinie {side}")
                } else {
                    format!("{beyond} der {line}. Hilfslinie {side}")
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub correct: u32,
    pub wrong: u32,
    pub streak: u32,
    pub best_streak: u32,
    total_time: Duration,
}

impl Stats {
    pub fn percent(self) -> Option<u32> {
        let all = self.correct + self.wrong;
        (all > 0).then(|| (self.correct * 100 + all / 2) / all)
    }

    /// Average seconds until the right key was found.
    pub fn seconds_per_note(self) -> Option<f64> {
        (self.correct > 0).then(|| self.total_time.as_secs_f64() / f64::from(self.correct))
    }
}

pub struct Trainer {
    clef: ClefChoice,
    level: Level,
    question: Question,
    asked_at: Instant,
    /// Notes that were answered wrongly come back after a few others.
    repeat: VecDeque<Question>,
    since_repeat: u32,
    missed: bool,
    random: u64,
    pub stats: Stats,
    /// Result of the last answer and its explanation.
    pub feedback: Option<(bool, String)>,
}

impl Trainer {
    pub fn new(clef: ClefChoice, level: Level, seed: u64) -> Self {
        let placeholder = Question {
            clef: Clef::Treble,
            note: Spelled {
                step: 0,
                accidental: 0,
            },
        };
        let mut trainer = Self {
            clef,
            level,
            question: placeholder,
            asked_at: Instant::now(),
            repeat: VecDeque::new(),
            since_repeat: 0,
            missed: false,
            // Xorshift must not start at zero.
            random: seed | 1,
            stats: Stats::default(),
            feedback: None,
        };
        trainer.next_question();
        trainer
    }

    /// Seed that continues the random sequence in a new trainer.
    pub fn next_seed(&self) -> u64 {
        self.random
    }

    pub fn question(&self) -> Question {
        self.question
    }

    fn pick(&mut self, count: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 16) as usize % count.max(1)
    }

    fn random_question(&mut self) -> Question {
        let treble = self.pick(2) == 0;
        let clef = match self.clef {
            ClefChoice::Treble => Clef::Treble,
            ClefChoice::Bass => Clef::Bass,
            ClefChoice::Both if treble => Clef::Treble,
            ClefChoice::Both => Clef::Bass,
        };
        let offsets = self.level.offsets(clef);
        let step = clef.bottom_step() + offsets[self.pick(offsets.len())];
        let accidental = if self.level == Level::Accidentals {
            [1, -1][self.pick(2)]
        } else {
            0
        };
        Question {
            clef,
            note: Spelled { step, accidental },
        }
    }

    fn next_question(&mut self) {
        self.since_repeat += 1;
        let repeated = (self.since_repeat > 3)
            .then(|| self.repeat.pop_front())
            .flatten();
        let next = match repeated {
            Some(question) => {
                self.since_repeat = 0;
                question
            }
            None => {
                let mut candidate = self.random_question();
                while candidate == self.question {
                    candidate = self.random_question();
                }
                candidate
            }
        };
        self.question = next;
        self.missed = false;
        self.asked_at = Instant::now();
    }

    /// Checks a pressed key and moves on after a correct answer.
    pub fn answer(&mut self, pitch: u8, names: Names, now: Instant) -> bool {
        let question = self.question;
        let wanted = question.note.pitch();
        let name = names.spelled(question.note);
        if wanted == Some(pitch) {
            if !self.missed {
                self.stats.correct += 1;
                self.stats.streak += 1;
                self.stats.best_streak = self.stats.best_streak.max(self.stats.streak);
                self.stats.total_time += now.saturating_duration_since(self.asked_at);
            }
            let text = format!("{name}: {}", question.position_text());
            self.feedback = Some((true, text));
            self.next_question();
            return true;
        }
        if !self.missed {
            self.missed = true;
            self.stats.wrong += 1;
            self.stats.streak = 0;
            self.repeat.push_back(question);
        }
        let right_class = wanted.is_some_and(|w| w % 12 == pitch % 12);
        let text = if right_class {
            "Richtiger Ton, aber in einer anderen Oktave.".to_owned()
        } else {
            format!(
                "Das war {}. Die gesuchte Note liegt: {}.",
                names.note(pitch),
                question.position_text()
            )
        };
        self.feedback = Some((false, text));
        false
    }

    /// Shows the solution without moving on.
    pub fn reveal(&mut self, names: Names) {
        if !self.missed {
            self.missed = true;
            self.stats.wrong += 1;
            self.stats.streak = 0;
            self.repeat.push_back(self.question);
        }
        let text = format!(
            "Das ist {} ({}). Spiel sie jetzt.",
            names.spelled(self.question.note),
            self.question.position_text()
        );
        self.feedback = Some((false, text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(clef: Clef, step: i32) -> Question {
        Question {
            clef,
            note: Spelled {
                step,
                accidental: 0,
            },
        }
    }

    #[test]
    fn describes_positions() {
        let text = |step| question(Clef::Treble, step).position_text();
        assert_eq!(text(30), "1. Linie von unten");
        assert_eq!(text(31), "1. Zwischenraum von unten");
        assert_eq!(text(28), "auf der 1. Hilfslinie unter dem System");
        assert_eq!(text(27), "unter der 1. Hilfslinie unter dem System");
        assert_eq!(text(40), "auf der 1. Hilfslinie über dem System");
    }

    #[test]
    fn levels_stay_on_the_piano_and_match_their_name() {
        for clef in [Clef::Treble, Clef::Bass] {
            for level in Level::ALL {
                for offset in level.offsets(clef) {
                    let pitch = question(clef, clef.bottom_step() + offset).note.pitch();
                    assert!(pitch.is_some_and(|p| (22..108).contains(&p)));
                }
            }
        }
        let first = Level::FiveNotes.offsets(Clef::Bass)[0] + Clef::Bass.bottom_step();
        assert_eq!(question(Clef::Bass, first).note.pitch(), Some(48));
    }

    #[test]
    fn wrong_notes_return_and_count_once() {
        let mut trainer = Trainer::new(ClefChoice::Both, Level::Staff, 42);
        let names = Names::default();
        let now = Instant::now();
        let first = trainer.question();
        let wrong = first.note.pitch().unwrap() + 1;
        assert!(!trainer.answer(wrong, names, now));
        assert!(!trainer.answer(wrong, names, now));
        assert_eq!(trainer.question(), first, "waits for the right key");
        let mut returned = false;
        for _ in 0..8 {
            let pitch = trainer.question().note.pitch().unwrap();
            assert!(trainer.answer(pitch, names, now));
            returned |= trainer.question() == first;
        }
        assert!(returned);
        assert_eq!((trainer.stats.correct, trainer.stats.wrong), (7, 1));
        assert_eq!(trainer.stats.percent(), Some(88));
    }
}

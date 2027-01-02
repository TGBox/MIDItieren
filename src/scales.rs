//! Generates scale exercises for every root.

use crate::fingering;
use crate::music::{self, Names};
use crate::rhythm::{Groove, Meter};
use crate::song::{Hand, Note, Section, Song};
use crate::timeline::Timeline;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleKind {
    #[default]
    Major,
    NaturalMinor,
    HarmonicMinor,
    MelodicMinor,
    MajorPentatonic,
    MinorPentatonic,
    Blues,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    WholeTone,
    Chromatic,
}

impl ScaleKind {
    pub const ALL: [Self; 14] = [
        Self::Major,
        Self::NaturalMinor,
        Self::HarmonicMinor,
        Self::MelodicMinor,
        Self::MajorPentatonic,
        Self::MinorPentatonic,
        Self::Blues,
        Self::Dorian,
        Self::Phrygian,
        Self::Lydian,
        Self::Mixolydian,
        Self::Locrian,
        Self::WholeTone,
        Self::Chromatic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Major => "Dur",
            Self::NaturalMinor => "Natürliches Moll",
            Self::HarmonicMinor => "Harmonisches Moll",
            Self::MelodicMinor => "Melodisches Moll",
            Self::MajorPentatonic => "Dur-Pentatonik",
            Self::MinorPentatonic => "Moll-Pentatonik",
            Self::Blues => "Bluestonleiter",
            Self::Dorian => "Dorisch",
            Self::Phrygian => "Phrygisch",
            Self::Lydian => "Lydisch",
            Self::Mixolydian => "Mixolydisch",
            Self::Locrian => "Lokrisch",
            Self::WholeTone => "Ganztonleiter",
            Self::Chromatic => "Chromatisch",
        }
    }

    pub fn explanation(self) -> &'static str {
        match self {
            Self::Major => {
                "Ganzton, Ganzton, Halbton, Ganzton, Ganzton, Ganzton, Halbton. Klingt hell und \
                 ist die Grundlage der meisten Lieder."
            }
            Self::NaturalMinor => {
                "Die Töne der Dur-Tonleiter, die eine kleine Terz höher liegt. Die kleine dritte \
                 Stufe macht den dunkleren Klang."
            }
            Self::HarmonicMinor => {
                "Wie natürliches Moll, aber mit erhöhter siebter Stufe. Der große Schritt davor \
                 klingt leicht orientalisch, die erhöhte Stufe zieht stark zum Grundton."
            }
            Self::MelodicMinor => {
                "Aufwärts sind die sechste und siebte Stufe erhöht, abwärts spielt man wieder \
                 natürliches Moll."
            }
            Self::MajorPentatonic => {
                "Fünf Töne ohne Halbtonschritte. Fast alles klingt zusammen gut, deshalb ideal \
                 zum ersten Improvisieren. Typisch für Country und Folk."
            }
            Self::MinorPentatonic => {
                "Die wichtigste Tonleiter für Rock und Blues. Fünf Töne, keine Halbtöne."
            }
            Self::Blues => {
                "Moll-Pentatonik plus eine \"Blue Note\" zwischen vierter und fünfter Stufe. \
                 Spiel sie als kurzen Durchgangston."
            }
            Self::Dorian => "Moll mit großer Sexte. Typisch für Jazz, Funk und irische Musik.",
            Self::Phrygian => "Moll mit kleiner Sekunde. Klingt spanisch, typisch für Flamenco.",
            Self::Lydian => "Dur mit erhöhter vierter Stufe. Schwebend, beliebt in der Filmmusik.",
            Self::Mixolydian => {
                "Dur mit kleiner Septime. Passt zu Dominantseptakkorden in Blues und Rock."
            }
            Self::Locrian => "Beginnt auf der siebten Stufe von Dur und klingt instabil.",
            Self::WholeTone => {
                "Sechs Ganztonschritte ohne Ziel. Klingt verträumt, wie bei Debussy."
            }
            Self::Chromatic => {
                "Alle zwölf Halbtöne nacheinander. Schwarze Tasten spielt der Mittelfinger, die \
                 weißen meist der Daumen."
            }
        }
    }

    /// Semitones above the root, without the octave.
    fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            Self::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Self::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Blues => &[0, 3, 5, 6, 7, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Self::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            Self::WholeTone => &[0, 2, 4, 6, 8, 10],
            Self::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        }
    }

    fn descending(self) -> &'static [u8] {
        match self {
            Self::MelodicMinor => Self::NaturalMinor.intervals(),
            other => other.intervals(),
        }
    }

    /// Key signature relative to the major key on the same root.
    fn signature_shift(self) -> i32 {
        match self {
            Self::Major | Self::MajorPentatonic | Self::WholeTone | Self::Chromatic => 0,
            Self::NaturalMinor
            | Self::HarmonicMinor
            | Self::MelodicMinor
            | Self::MinorPentatonic
            | Self::Blues => -3,
            Self::Dorian => -2,
            Self::Phrygian => -4,
            Self::Lydian => 1,
            Self::Mixolydian => -1,
            Self::Locrian => -5,
        }
    }

    fn is_minor(self) -> bool {
        matches!(
            self,
            Self::NaturalMinor | Self::HarmonicMinor | Self::MelodicMinor
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pattern {
    #[default]
    Steps,
    Thirds,
    Groups,
}

impl Pattern {
    pub const ALL: [Self; 3] = [Self::Steps, Self::Thirds, Self::Groups];

    pub fn label(self) -> &'static str {
        match self {
            Self::Steps => "Der Reihe nach",
            Self::Thirds => "In Terzen",
            Self::Groups => "In Dreiergruppen",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hands {
    #[default]
    Right,
    Left,
    Both,
}

impl Hands {
    pub const ALL: [Self; 3] = [Self::Right, Self::Left, Self::Both];

    pub fn label(self) -> &'static str {
        match self {
            Self::Right => "Rechte Hand",
            Self::Left => "Linke Hand",
            Self::Both => "Beide Hände",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScaleSetup {
    /// Pitch class of the root.
    pub root: u8,
    pub kind: ScaleKind,
    pub pattern: Pattern,
    pub hands: Hands,
    pub octaves: u8,
    /// Eighth notes instead of quarter notes.
    pub eighths: bool,
}

impl Default for ScaleSetup {
    fn default() -> Self {
        Self {
            root: 0,
            kind: ScaleKind::default(),
            pattern: Pattern::default(),
            hands: Hands::default(),
            octaves: 1,
            eighths: false,
        }
    }
}

impl ScaleSetup {
    /// Key signature with the fewest accidentals for this scale.
    pub fn fifths(self) -> i32 {
        let major = i32::from(self.root) * 7;
        let signature = major + self.kind.signature_shift();
        let fifths = (signature + 5).rem_euclid(12) - 5;
        // E flat minor is more common than D sharp minor.
        if fifths == 6 && self.kind.signature_shift() < 0 {
            -6
        } else {
            fifths
        }
    }

    /// Name of the scale on a root, such as "A minor" in braces.
    pub fn title(self) -> String {
        let root = music::symbol(self.root, self.fifths());
        match self.kind {
            ScaleKind::Major => format!("{{{root} major}}"),
            ScaleKind::NaturalMinor => format!("{{{root} minor}}"),
            ScaleKind::HarmonicMinor => format!("{{{root} minor}} harmonisch"),
            ScaleKind::MelodicMinor => format!("{{{root} minor}} melodisch"),
            kind => format!("{{{root}}} {}", kind.label()),
        }
    }

    /// Name of a root button for this kind of scale.
    pub fn root_name(self, names: Names) -> String {
        Names {
            fifths: self.fifths(),
            ..names
        }
        .class(self.root)
    }

    /// Scale tones over the chosen octaves, including the top root.
    fn tones(self, base: u8, intervals: &[u8]) -> Vec<u8> {
        let octaves = self.octaves.clamp(1, 2);
        let mut tones: Vec<u8> = (0..octaves)
            .flat_map(|octave| intervals.iter().map(move |i| base + octave * 12 + i))
            .collect();
        tones.push(base + octaves * 12);
        tones
    }

    /// Pitches of an upward run in the chosen pattern.
    fn sequence(self, tones: &[u8]) -> Vec<u8> {
        let size = match self.pattern {
            Pattern::Steps => return tones.to_vec(),
            Pattern::Thirds => 2,
            Pattern::Groups => 3,
        };
        let mut out = Vec::new();
        for window in tones.windows(3) {
            if size == 2 {
                out.extend([window[0], window[2]]);
            } else {
                out.extend(window);
            }
        }
        out.extend(tones.last());
        out
    }

    fn base(self, hand: Hand) -> u8 {
        // Keep the left hand below and the right hand around middle C.
        let low = if self.root > 7 { 48 } else { 60 } + self.root;
        match hand {
            Hand::Right => low,
            Hand::Left => low - 12,
        }
    }

    pub fn song(self) -> Song {
        let hands: &[Hand] = match self.hands {
            Hands::Right => &[Hand::Right],
            Hands::Left => &[Hand::Left],
            Hands::Both => &[Hand::Right, Hand::Left],
        };
        let meter = Meter::FOUR_FOUR;
        let length = if self.eighths { 0.5 } else { 1.0 };
        let mut notes = Vec::new();
        let mut middle = 0.0;
        let mut end = 0.0;
        for hand in hands {
            let base = self.base(*hand);
            let up = self.tones(base, self.kind.intervals());
            let down = self.tones(base, self.kind.descending());
            let upward = self.sequence(&up);
            let mut reversed: Vec<u8> = down.into_iter().rev().collect();
            reversed = self.sequence(&reversed);

            let mut line = run(&upward, 0.0, length, meter.bar_len(), *hand);
            middle = line_end(&line);
            line.extend(run(&reversed, middle, length, meter.bar_len(), *hand));
            end = line_end(&line);
            if self.pattern == Pattern::Steps {
                self.apply_standard_fingers(&mut line, base, *hand);
            }
            fingering::suggest(&mut line);
            notes.extend(line);
        }
        notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));

        let fifths = self.fifths();
        let tones: Vec<String> = self
            .tones(self.base(Hand::Right), self.kind.intervals())
            .iter()
            .take(self.kind.intervals().len())
            .map(|p| format!("{{{}}}", music::symbol(*p, fifths)))
            .collect();
        let tones = tones.join(" ");
        let section = |name: &str, explanation: String, start, end| Section {
            name: name.to_owned(),
            explanation,
            start,
            end,
        };
        Song {
            title: self.title(),
            intro: self.kind.explanation().to_owned(),
            timeline: Timeline::steady(meter, 80.0),
            fifths,
            spelling: fifths,
            transposed: 0,
            groove: Groove::Click,
            prefers_sheet: false,
            voices: Vec::new(),
            notes,
            sections: vec![
                section("Aufwärts", format!("Die Töne: {tones}."), 0.0, middle),
                section(
                    "Abwärts",
                    "Denselben Weg zurück, mit demselben Fingersatz.".to_owned(),
                    middle,
                    end,
                ),
            ],
        }
    }

    /// Uses the common fingering for major and minor scales.
    fn apply_standard_fingers(self, notes: &mut [Note], base: u8, hand: Hand) {
        let Some(table) = standard_fingers(self.root, self.kind, hand) else {
            return;
        };
        let top = base + self.octaves.clamp(1, 2) * 12;
        for note in notes {
            let above = note.pitch - base;
            // Count the scale tones below; altered descending tones keep their degree.
            let degree = self
                .kind
                .intervals()
                .iter()
                .zip(self.kind.descending())
                .position(|(up, down)| above % 12 == *up || above % 12 == *down)
                .unwrap_or_default();
            let finger = if note.pitch == top {
                table[7]
            } else if degree == 0 && above > 0 {
                // Passing the root in the middle of two octaves.
                if hand == Hand::Right && table[0] == 1 {
                    1
                } else {
                    table[7]
                }
            } else {
                table[degree]
            };
            note.finger = Some(finger);
        }
    }
}

fn line_end(notes: &[Note]) -> f64 {
    notes.last().map_or(0.0, |n| n.start + n.duration)
}

/// Even notes from `start`; the last one is extended to the end of its bar.
fn run(pitches: &[u8], start: f64, length: f64, bar: f64, hand: Hand) -> Vec<Note> {
    let mut notes: Vec<Note> = pitches
        .iter()
        .enumerate()
        .map(|(index, pitch)| Note {
            start: start + index as f64 * length,
            duration: length,
            pitch: *pitch,
            hand,
            finger: None,
        })
        .collect();
    if let Some(last) = notes.last_mut() {
        let end = ((last.start + length) / bar).ceil() * bar;
        last.duration = end - last.start;
    }
    notes
}

/// Fingers for the eight notes of one octave, lowest note first.
fn standard_fingers(root: u8, kind: ScaleKind, hand: Hand) -> Option<[u8; 8]> {
    let fingers = match (kind.is_minor(), kind == ScaleKind::Major, hand) {
        (_, true, Hand::Right) => match root {
            5 => [1, 2, 3, 4, 1, 2, 3, 4],
            10 => [2, 1, 2, 3, 1, 2, 3, 4],
            3 => [3, 1, 2, 3, 4, 1, 2, 3],
            8 => [3, 4, 1, 2, 3, 1, 2, 3],
            1 => [2, 3, 1, 2, 3, 4, 1, 2],
            6 => [2, 3, 4, 1, 2, 3, 1, 2],
            _ => [1, 2, 3, 1, 2, 3, 4, 5],
        },
        (_, true, Hand::Left) => match root {
            11 => [4, 3, 2, 1, 4, 3, 2, 1],
            10 | 3 | 8 | 1 => [3, 2, 1, 4, 3, 2, 1, 3],
            6 => [4, 3, 2, 1, 3, 2, 1, 4],
            _ => [5, 4, 3, 2, 1, 3, 2, 1],
        },
        (true, _, Hand::Right) => match root {
            5 => [1, 2, 3, 4, 1, 2, 3, 4],
            10 => [2, 1, 2, 3, 1, 2, 3, 4],
            3 => [3, 1, 2, 3, 4, 1, 2, 3],
            1 | 6 | 8 => [3, 4, 1, 2, 3, 1, 2, 3],
            _ => [1, 2, 3, 1, 2, 3, 4, 5],
        },
        (true, _, Hand::Left) => match root {
            11 => [4, 3, 2, 1, 4, 3, 2, 1],
            10 => [2, 1, 3, 2, 1, 4, 3, 2],
            3 => [2, 1, 4, 3, 2, 1, 3, 2],
            1 => [3, 2, 1, 4, 3, 2, 1, 3],
            6 => [4, 3, 2, 1, 3, 2, 1, 4],
            8 => [3, 2, 1, 3, 2, 1, 3, 2],
            _ => [5, 4, 3, 2, 1, 3, 2, 1],
        },
        _ => return None,
    };
    Some(fingers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::Notation;

    fn all_setups() -> impl Iterator<Item = ScaleSetup> {
        ScaleKind::ALL.into_iter().flat_map(|kind| {
            (0..12).flat_map(move |root| {
                Pattern::ALL.into_iter().flat_map(move |pattern| {
                    [1, 2].into_iter().map(move |octaves| ScaleSetup {
                        root,
                        kind,
                        pattern,
                        hands: Hands::Both,
                        octaves,
                        eighths: true,
                    })
                })
            })
        })
    }

    #[test]
    fn every_scale_is_playable_and_fills_bars() {
        for setup in all_setups() {
            let song = setup.song();
            assert!((-6..=6).contains(&setup.fifths()), "{setup:?}");
            assert!(song.notes.iter().all(|n| (21..=108).contains(&n.pitch)));
            assert!(song.notes.iter().all(|n| n.finger.is_some()));
            for section in &song.sections {
                assert_eq!((section.end - section.start) % 4.0, 0.0, "{setup:?}");
            }
        }
    }

    #[test]
    fn major_and_minor_keep_the_thumb_on_white_keys() {
        for setup in all_setups().filter(|s| s.pattern == Pattern::Steps) {
            if setup.kind != ScaleKind::Major && !setup.kind.is_minor() {
                continue;
            }
            // Ascending melodic minor has its own exceptions in sharp keys.
            if setup.kind == ScaleKind::MelodicMinor {
                continue;
            }
            for note in setup.song().notes {
                assert!(
                    note.finger != Some(1) || !music::is_black(note.pitch),
                    "{} {note:?}",
                    setup.title()
                );
            }
        }
    }

    #[test]
    fn titles_and_spelling() {
        let names = Names {
            notation: Notation::German,
            fifths: 0,
        };
        let title = |root, kind| {
            let setup = ScaleSetup {
                root,
                kind,
                ..ScaleSetup::default()
            };
            names.text(&setup.title())
        };
        assert_eq!(title(10, ScaleKind::Major), "B-Dur");
        assert_eq!(title(3, ScaleKind::NaturalMinor), "es-Moll");
        assert_eq!(title(1, ScaleKind::HarmonicMinor), "cis-Moll harmonisch");
        assert_eq!(title(2, ScaleKind::Dorian), "D Dorisch");
    }

    #[test]
    fn melodic_minor_descends_naturally() {
        let setup = ScaleSetup {
            root: 9,
            kind: ScaleKind::MelodicMinor,
            ..ScaleSetup::default()
        };
        let pitches: Vec<u8> = setup.song().notes.iter().map(|n| n.pitch).collect();
        assert_eq!(pitches[..8], [57, 59, 60, 62, 64, 66, 68, 69]);
        assert_eq!(pitches[8..], [69, 67, 65, 64, 62, 60, 59, 57]);
    }
}

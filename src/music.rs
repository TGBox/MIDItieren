//! Music theory helpers: spelling, note names, intervals, chords and key detection.
//!
//! Internally tones are written in international notation. Texts that mention tones mark
//! them with braces, such as `{Bb}` or `{A minor}`, and [`Names::text`] turns them into the
//! notation chosen by the user.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Notation {
    /// C D E F G A H, with "B" for B flat.
    #[default]
    German,
    /// C D E F G A B, with "Bb" for B flat.
    English,
}

/// How tones on black keys are written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accidentals {
    /// As the key demands.
    #[default]
    Key,
    Sharps,
    Flats,
}

impl Accidentals {
    pub const ALL: [Self; 3] = [Self::Key, Self::Sharps, Self::Flats];

    pub fn label(self) -> &'static str {
        match self {
            Self::Key => "Nach Tonart",
            Self::Sharps => "Immer Kreuze (#)",
            Self::Flats => "Immer Be (b)",
        }
    }

    /// Turns a key signature and a center for [`spell`] into the chosen way of writing.
    /// Keys without a usable counterpart lose their signature, and every black key
    /// gets its own accidental.
    pub fn apply(self, fifths: i32, spelling: i32) -> (i32, i32) {
        /// Centers from which on all black keys are spelled with sharps or flats.
        const ALL_SHARPS: i32 = 2;
        const ALL_FLATS: i32 = -3;
        const MOST_SIGNS: i32 = 7;
        let shift = spelling - fifths;
        match self {
            Self::Key => (fifths, spelling),
            Self::Sharps => {
                let other = Some(fifths + 12).filter(|f| *f <= MOST_SIGNS);
                let fifths = if fifths < 0 {
                    other.unwrap_or(0)
                } else {
                    fifths
                };
                (fifths, (fifths + shift.max(0)).max(ALL_SHARPS))
            }
            Self::Flats => {
                let other = Some(fifths - 12).filter(|f| *f >= -MOST_SIGNS);
                let fifths = if fifths > 0 {
                    other.unwrap_or(0)
                } else {
                    fifths
                };
                (fifths, (fifths + shift.min(0)).min(ALL_FLATS))
            }
        }
    }
}

/// Key signature after moving all tones by semitones, with as few signs as possible.
pub fn transpose_signature(fifths: i32, semitones: i32) -> i32 {
    if semitones % 12 == 0 {
        fifths
    } else {
        (fifths + 7 * semitones + 5).rem_euclid(12) - 5
    }
}

const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
const LETTER_PITCH: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// A written note: its diatonic position plus an accidental.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spelled {
    /// Letter steps above C0, so C4 is 28.
    pub step: i32,
    /// -1 is flat, 1 is sharp.
    pub accidental: i32,
}

impl Spelled {
    pub fn pitch(self) -> Option<u8> {
        let base = LETTER_PITCH[self.letter()];
        u8::try_from((self.octave() + 1) * 12 + base + self.accidental)
            .ok()
            .filter(|p| *p < 128)
    }

    /// Index into C D E F G A B.
    pub fn letter(self) -> usize {
        self.step.rem_euclid(7) as usize
    }

    pub fn octave(self) -> i32 {
        self.step.div_euclid(7)
    }
}

/// Spells a pitch in a key. `fifths` is usually the key signature: positive for sharps.
/// Higher values prefer sharps for tones outside the key.
pub fn spell(pitch: u8, fifths: i32) -> Spelled {
    let class = i32::from(pitch % 12);
    // Positions on the line of fifths (F = -1, C = 0, G = 1 ...) that fit the key,
    // from the minor third up to the raised seventh of the relative minor.
    let tonal = (fifths - 3..=fifths + 8)
        .find(|t| (t * 7).rem_euclid(12) == class)
        .unwrap_or_default();
    let accidental = (tonal + 1).div_euclid(7);
    let letter = [3, 0, 4, 1, 5, 2, 6][(tonal + 1).rem_euclid(7) as usize];
    let octave = (i32::from(pitch) - accidental).div_euclid(12) - 1;
    Spelled {
        step: octave * 7 + letter,
        accidental,
    }
}

/// Accidental that the key signature puts on a letter (index into C D E F G A B).
pub fn signature_accidental(letter: usize, fifths: i32) -> i32 {
    // Position of the unaltered letter on the line of fifths.
    let natural = [0, 2, 4, -1, 1, 3, 5][letter];
    if natural < fifths - 1 {
        1
    } else if natural > fifths + 5 {
        -1
    } else {
        0
    }
}

/// International name without octave, for use inside braces.
pub fn symbol(pitch: u8, fifths: i32) -> String {
    let spelled = spell(pitch, fifths);
    let mark = if spelled.accidental < 0 { "b" } else { "#" };
    format!(
        "{}{}",
        LETTERS[spelled.letter()],
        mark.repeat(spelled.accidental.unsigned_abs() as usize)
    )
}

/// Renders tones in the user's notation, spelled for a key.
#[derive(Clone, Copy, Debug, Default)]
pub struct Names {
    pub notation: Notation,
    pub fifths: i32,
}

impl Names {
    /// Name without octave, such as "Fis" or "F#".
    pub fn class(self, pitch: u8) -> String {
        self.symbol(&symbol(pitch, self.fifths))
    }

    /// Name with octave number, where C4 is middle C (MIDI 60).
    pub fn note(self, pitch: u8) -> String {
        let octave = spell(pitch, self.fifths).octave();
        format!("{}{octave}", self.class(pitch))
    }

    pub fn spelled(self, note: Spelled) -> String {
        let mark = if note.accidental < 0 { "b" } else { "#" };
        let marks = mark.repeat(note.accidental.unsigned_abs() as usize);
        self.symbol(&format!("{}{marks}", LETTERS[note.letter()])) + &note.octave().to_string()
    }

    /// Names of all pitches, separated by commas.
    pub fn list(self, pitches: impl IntoIterator<Item = u8>) -> String {
        let names: Vec<String> = pitches.into_iter().map(|p| self.note(p)).collect();
        names.join(", ")
    }

    pub fn chord(self, pitches: &[u8]) -> Option<String> {
        chord_template(pitches, self.fifths).map(|t| self.text(&t))
    }

    /// Replaces every `{...}` in a text by the name in the user's notation.
    pub fn text(self, template: &str) -> String {
        let mut out = String::with_capacity(template.len());
        let mut rest = template;
        while let Some((before, after)) = rest.split_once('{') {
            out.push_str(before);
            let Some((symbol, tail)) = after.split_once('}') else {
                rest = after;
                break;
            };
            out.push_str(&self.symbol(symbol));
            rest = tail;
        }
        out + rest
    }

    /// Translates `F#`, `F#4`, `C major`, `A minor` or a chord symbol such as `Bb7`.
    fn symbol(self, symbol: &str) -> String {
        if let Some(root) = symbol.strip_suffix(" major") {
            return match self.notation {
                Notation::German => format!("{}-Dur", self.symbol(root)),
                Notation::English => symbol.to_owned(),
            };
        }
        if let Some(root) = symbol.strip_suffix(" minor") {
            return match self.notation {
                Notation::German => format!("{}-Moll", self.symbol(root).to_lowercase()),
                Notation::English => symbol.to_owned(),
            };
        }
        if self.notation == Notation::English {
            return symbol.to_owned();
        }
        let mut chars = symbol.chars();
        let Some(letter) = chars.next() else {
            return String::new();
        };
        let tail = chars.as_str();
        let suffix = tail.trim_start_matches(['#', 'b']);
        let name = match (letter, &tail[..tail.len() - suffix.len()]) {
            ('B', "") => "H".to_owned(),
            ('B', "b") => "B".to_owned(),
            ('B', "bb") => "Heses".to_owned(),
            ('B', sharps) => format!("H{}", "is".repeat(sharps.len())),
            ('E' | 'A', flats) if flats.starts_with('b') => {
                format!("{letter}s{}", "es".repeat(flats.len() - 1))
            }
            (_, flats) if flats.starts_with('b') => {
                format!("{letter}{}", "es".repeat(flats.len()))
            }
            (_, sharps) => format!("{letter}{}", "is".repeat(sharps.len())),
        };
        name + suffix
    }
}

pub fn is_black(pitch: u8) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// German name of the interval between two pitches.
pub fn interval_name(a: u8, b: u8) -> String {
    let distance = a.abs_diff(b);
    let name = match distance {
        0 => "gleicher Ton",
        1 => "Halbton",
        2 => "Ganzton",
        3 => "kleine Terz",
        4 => "große Terz",
        5 => "Quarte",
        6 => "Tritonus",
        7 => "Quinte",
        8 => "kleine Sexte",
        9 => "große Sexte",
        10 => "kleine Septime",
        11 => "große Septime",
        12 => "Oktave",
        n => return format!("{n} Halbtöne"),
    };
    name.to_owned()
}

/// Recognises common chords. The result contains braces for [`Names::text`].
pub fn chord_template(pitches: &[u8], fifths: i32) -> Option<String> {
    const SHAPES: [(&[u8], &str); 13] = [
        (&[0, 4, 7], " major"),
        (&[0, 3, 7], " minor"),
        (&[0, 3, 6], "dim"),
        (&[0, 4, 8], "aug"),
        (&[0, 4, 7, 10], "7"),
        (&[0, 4, 7, 11], "maj7"),
        (&[0, 3, 7, 10], "m7"),
        (&[0, 3, 6, 9], "dim7"),
        (&[0, 3, 6, 10], "m7b5"),
        (&[0, 2, 4, 7, 10], "9"),
        (&[0, 4, 7, 9], "6"),
        (&[0, 5, 7], "sus4"),
        (&[0, 2, 7], "sus2"),
    ];
    let bass = pitches.iter().min()? % 12;
    let mut classes: Vec<u8> = pitches.iter().map(|p| p % 12).collect();
    classes.sort_unstable();
    classes.dedup();

    // Prefer the bass note as the root, then try the other chord tones.
    let roots = std::iter::once(bass).chain(classes.iter().copied().filter(|c| *c != bass));
    for root in roots {
        let mut shape: Vec<u8> = classes.iter().map(|c| (c + 12 - root) % 12).collect();
        shape.sort_unstable();
        if let Some((_, suffix)) = SHAPES.iter().find(|(s, _)| *s == shape.as_slice()) {
            let inversion = if root == bass {
                String::new()
            } else {
                format!(" mit {{{}}} im Bass", symbol(bass, fifths))
            };
            return Some(format!("{{{}{suffix}}}{inversion}", symbol(root, fifths)));
        }
    }
    None
}

/// A major or minor key with its signature.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub fifths: i32,
    root: u8,
    is_major: bool,
}

impl Key {
    /// Name in braces, for example `{Bb major}`. `spelling` is a center for [`spell`].
    pub fn name(&self, spelling: i32) -> String {
        let mode = if self.is_major { "major" } else { "minor" };
        format!("{{{} {mode}}}", symbol(self.root, spelling))
    }

    pub fn transposed(&self, semitones: i32) -> Self {
        Self {
            fifths: transpose_signature(self.fifths, semitones),
            root: (i32::from(self.root) + semitones).rem_euclid(12) as u8,
            is_major: self.is_major,
        }
    }
}

/// Estimates the key from `(pitch, duration)` pairs with the Krumhansl-Kessler profiles.
pub fn estimate_key(notes: impl Iterator<Item = (u8, f64)>) -> Option<Key> {
    const MAJOR: [f64; 12] = [
        6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
    ];
    const MINOR: [f64; 12] = [
        6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
    ];
    let mut weights = [0.0; 12];
    for (pitch, duration) in notes {
        weights[usize::from(pitch % 12)] += duration;
    }
    // Fewer than three different tones do not define a key.
    if weights.iter().filter(|w| **w > 0.0).count() < 3 {
        return None;
    }
    let mut best = (f64::NEG_INFINITY, 0u8, true);
    for root in 0..12u8 {
        for (profile, is_major) in [(&MAJOR, true), (&MINOR, false)] {
            let rotated: [f64; 12] =
                std::array::from_fn(|class| profile[(class + 12 - usize::from(root)) % 12]);
            let score = correlation(&weights, &rotated);
            if score > best.0 {
                best = (score, root, is_major);
            }
        }
    }
    let (_, root, is_major) = best;
    let major_root = if is_major { root } else { (root + 3) % 12 };
    let fifths = (i32::from(major_root) * 7 + 5).rem_euclid(12) - 5;
    Some(Key {
        fifths,
        root,
        is_major,
    })
}

fn correlation(a: &[f64; 12], b: &[f64; 12]) -> f64 {
    let mean_a = a.iter().sum::<f64>() / 12.0;
    let mean_b = b.iter().sum::<f64>() / 12.0;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - mean_a) * (y - mean_b);
        aa += (x - mean_a).powi(2);
        bb += (y - mean_b).powi(2);
    }
    if aa * bb > 0.0 {
        ab / (aa * bb).sqrt()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GERMAN: Names = Names {
        notation: Notation::German,
        fifths: 0,
    };
    const ENGLISH: Names = Names {
        notation: Notation::English,
        fifths: 0,
    };

    #[test]
    fn names_in_both_notations() {
        assert_eq!(GERMAN.note(60), "C4");
        assert_eq!(
            (GERMAN.note(71), ENGLISH.note(71)),
            ("H4".into(), "B4".into())
        );
        assert_eq!(
            (GERMAN.note(70), ENGLISH.note(70)),
            ("B4".into(), "Bb4".into())
        );
        assert_eq!(
            (GERMAN.class(66), ENGLISH.class(66)),
            ("Fis".into(), "F#".into())
        );
    }

    #[test]
    fn spelling_follows_the_key() {
        let names = |fifths| Names { fifths, ..GERMAN };
        assert_eq!(names(-4).note(68), "As4");
        assert_eq!(names(-3).note(63), "Es4");
        assert_eq!(names(-5).class(61), "Des");
        assert_eq!(names(4).class(68), "Gis");
        // E sharp in F sharp major and C flat in E flat minor.
        assert_eq!(names(6).class(65), "Eis");
        assert_eq!(names(-6).note(71), "Ces5");
        // Raised seventh of A minor.
        assert_eq!(names(0).class(68), "Gis");
    }

    #[test]
    fn spelling_keeps_the_pitch() {
        for fifths in -6..=6 {
            for pitch in 21..=108 {
                assert_eq!(spell(pitch, fifths).pitch(), Some(pitch));
            }
        }
    }

    #[test]
    fn key_signatures() {
        let marked = |fifths| -> String {
            (0..7)
                .filter(|l| signature_accidental(*l, fifths) != 0)
                .map(|l| LETTERS[l])
                .collect()
        };
        assert_eq!(marked(0), "");
        assert_eq!(marked(2), "CF");
        assert_eq!(marked(-3), "EAB");
        assert_eq!(signature_accidental(6, -1), -1);
    }

    #[test]
    fn translates_texts() {
        let text = "{B} {Bb} {A minor} {Bm7} {Eb4}";
        assert_eq!(GERMAN.text(text), "H B a-Moll Hm7 Es4");
        assert_eq!(ENGLISH.text(text), "B Bb A minor Bm7 Eb4");
    }

    #[test]
    fn recognises_chords_and_inversions() {
        assert_eq!(GERMAN.chord(&[60, 64, 67]).as_deref(), Some("C-Dur"));
        assert_eq!(GERMAN.chord(&[57, 60, 64]).as_deref(), Some("a-Moll"));
        assert_eq!(ENGLISH.chord(&[57, 60, 64]).as_deref(), Some("A minor"));
        assert_eq!(
            GERMAN.chord(&[64, 67, 72]).as_deref(),
            Some("C-Dur mit E im Bass")
        );
        assert_eq!(GERMAN.chord(&[55, 59, 62, 65]).as_deref(), Some("G7"));
        assert_eq!(GERMAN.chord(&[60, 61, 62]), None);
        assert_eq!(GERMAN.chord(&[]), None);
    }

    #[test]
    fn estimates_major_and_minor_keys() {
        let key = |pitches: &[u8]| estimate_key(pitches.iter().map(|p| (*p, 1.0)));
        let c_major = key(&[60, 62, 64, 65, 67, 64, 60, 67, 60]).unwrap();
        assert_eq!((c_major.fifths, c_major.name(0).as_str()), (0, "{C major}"));
        let a_minor = key(&[57, 59, 60, 62, 64, 68, 69, 64, 60, 57, 57]).unwrap();
        assert_eq!((a_minor.fifths, a_minor.name(0).as_str()), (0, "{A minor}"));
        let f_major = key(&[65, 67, 69, 70, 72, 69, 65, 72, 65]).unwrap();
        assert_eq!(
            (f_major.fifths, f_major.name(-1).as_str()),
            (-1, "{F major}")
        );
        assert_eq!(key(&[60]), None);
        let moved = f_major.transposed(-4);
        assert_eq!(
            (moved.fifths, moved.name(-5)),
            (-5, "{Db major}".to_owned())
        );
    }

    #[test]
    fn accidentals_can_be_chosen() {
        for fifths in -7..=7 {
            for shift in -3..=3 {
                for (choice, sign) in [(Accidentals::Sharps, 1), (Accidentals::Flats, -1)] {
                    let (signature, center) = choice.apply(fifths, fifths + shift);
                    assert!((0..=7).contains(&(signature * sign)));
                    for pitch in 21..=108 {
                        let spelled = spell(pitch, center);
                        assert_eq!(spelled.pitch(), Some(pitch));
                        assert!(spelled.accidental * sign >= 0, "{fifths} {shift} {pitch}");
                        assert!(!is_black(pitch) || spelled.accidental == sign || center.abs() > 3);
                    }
                }
            }
        }
        // D flat major becomes C sharp major, F major has no counterpart.
        assert_eq!(Accidentals::Sharps.apply(-5, -5), (7, 7));
        assert_eq!(Accidentals::Sharps.apply(-1, -1), (0, 2));
        assert_eq!(Accidentals::Flats.apply(6, 6), (-6, -6));
        assert_eq!(Accidentals::Key.apply(-3, -1), (-3, -1));
    }

    #[test]
    fn signatures_follow_a_transposition() {
        assert_eq!(transpose_signature(0, 2), 2);
        assert_eq!(transpose_signature(0, 3), -3);
        assert_eq!(transpose_signature(1, -1), 6);
        assert_eq!(transpose_signature(-6, 12), -6);
    }
}

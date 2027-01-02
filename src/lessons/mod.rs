//! Built-in lessons and songs, written in the notation of [`parse_voice`].

mod basics;
mod reading;
mod rhythm;
mod songs;
mod styles;

use crate::fingering;
use crate::music;
use crate::rhythm::{Groove, Meter};
use crate::song::{describe, parse_voice, written_accidentals, Hand, Section, Song};
use crate::timeline::Timeline;
use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Basics,
    Reading,
    Rhythm,
    Styles,
    Folk,
    World,
    Christmas,
    Classical,
}

impl Category {
    pub const LESSONS: [Self; 4] = [Self::Basics, Self::Reading, Self::Rhythm, Self::Styles];
    pub const SONGS: [Self; 4] = [Self::Folk, Self::World, Self::Christmas, Self::Classical];

    pub fn label(self) -> &'static str {
        match self {
            Self::Basics => "Grundlagen",
            Self::Reading => "Noten lesen",
            Self::Rhythm => "Takt und Rhythmus",
            Self::Styles => "Musikrichtungen",
            Self::Folk => "Deutsche Lieder",
            Self::World => "Aus aller Welt",
            Self::Christmas => "Weihnachten",
            Self::Classical => "Klassik und Ragtime",
        }
    }
}

struct Part {
    name: &'static str,
    /// Generated from the notes if empty.
    explanation: &'static str,
    /// Hands that do not play stay empty.
    right: &'static str,
    left: &'static str,
}

const PART: Part = Part {
    name: "",
    explanation: "",
    right: "",
    left: "",
};

struct Lesson {
    title: &'static str,
    intro: &'static str,
    bpm: f64,
    meter: Meter,
    fifths: i32,
    groove: Groove,
    sheet: bool,
    parts: &'static [Part],
}

const LESSON: Lesson = Lesson {
    title: "",
    intro: "",
    bpm: 80.0,
    meter: Meter::FOUR_FOUR,
    fifths: 0,
    groove: Groove::Click,
    sheet: false,
    parts: &[],
};

/// All lessons and songs with their category, in teaching order.
fn all() -> impl Iterator<Item = (Category, &'static Lesson)> {
    let group = |category, lessons: &'static [Lesson]| lessons.iter().map(move |l| (category, l));
    group(Category::Basics, basics::LESSONS)
        .chain(group(Category::Reading, reading::LESSONS))
        .chain(group(Category::Rhythm, rhythm::LESSONS))
        .chain(group(Category::Styles, styles::LESSONS))
        .chain(
            songs::LESSONS
                .iter()
                .map(|(category, song)| (*category, song)),
        )
}

/// Builds all lessons and songs, in teaching order.
pub fn built_in() -> Result<Vec<(Category, Song)>> {
    all()
        .map(|(category, l)| Ok((category, build(l)?)))
        .collect()
}

fn build(lesson: &Lesson) -> Result<Song> {
    let mut notes = Vec::new();
    let mut sections = Vec::new();
    let mut offset = 0.0;
    for part in lesson.parts {
        let (right, right_len) = parse_voice(part.right, Hand::Right)?;
        let (left, left_len) = parse_voice(part.left, Hand::Left)?;
        let len = right_len.max(left_len);
        let mut voice = right;
        voice.extend(left);
        for note in &mut voice {
            note.start += offset;
        }
        let explanation = if part.explanation.is_empty() {
            describe(&voice, lesson.fifths)
        } else {
            part.explanation.to_owned()
        };
        notes.append(&mut voice);
        sections.push(Section {
            name: part.name.to_owned(),
            explanation,
            start: offset,
            end: offset + len,
        });
        offset += len;
    }
    notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));
    fingering::suggest(&mut notes);
    Ok(Song {
        title: lesson.title.to_owned(),
        intro: lesson.intro.to_owned(),
        timeline: Timeline::steady(lesson.meter, lesson.bpm),
        fifths: lesson.fifths,
        spelling: spelling_center(lesson),
        transposed: 0,
        groove: lesson.groove,
        prefers_sheet: lesson.sheet,
        voices: Vec::new(),
        notes,
        sections,
    })
}

/// Finds the spelling center that reproduces most of the written accidentals. Pieces with
/// chromatic tones such as the D sharp in "Für Elise" need one beside their key.
fn spelling_center(lesson: &Lesson) -> i32 {
    let written: Vec<(u8, i32)> = lesson
        .parts
        .iter()
        .flat_map(|part| [part.right, part.left])
        .flat_map(written_accidentals)
        .collect();
    let mismatches = |center: i32| {
        let differs = |(pitch, accidental): &&(u8, i32)| {
            music::spell(*pitch, center).accidental != *accidental
        };
        written.iter().filter(differs).count()
    };
    (-3..=3)
        .map(|shift: i32| lesson.fifths + shift)
        .min_by_key(|center| (mismatches(*center), (center - lesson.fifths).abs()))
        .unwrap_or(lesson.fifths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_lessons_parse_and_fill_whole_bars() {
        for (_, song) in built_in().unwrap() {
            for section in &song.sections {
                let bars = (section.end - section.start) / song.timeline.first_meter().bar_len();
                assert!(
                    (bars - bars.round()).abs() < 1e-6 && bars > 0.5,
                    "{} / {} has {bars} bars",
                    song.title,
                    section.name
                );
            }
            assert!(song.notes.iter().all(|n| n.finger.is_some()));
        }
    }

    /// Notes crossing a marked bar line reveal wrong note lengths.
    #[test]
    fn bar_marks_match_the_meter() {
        for (_, lesson) in all() {
            for part in lesson.parts {
                for (text, hand) in [(part.right, Hand::Right), (part.left, Hand::Left)] {
                    for bar in text.split('|').filter(|b| !b.trim().is_empty()) {
                        let (_, len) = parse_voice(bar, hand).unwrap();
                        assert!(
                            (len - lesson.meter.bar_len()).abs() < 1e-6,
                            "{} / {}: {len} beats in \"{bar}\"",
                            lesson.title,
                            part.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn both_hands_have_equal_length() {
        for (_, lesson) in all() {
            for part in lesson.parts {
                let len = |text, hand| parse_voice(text, hand).unwrap().1;
                let (right, left) = (len(part.right, Hand::Right), len(part.left, Hand::Left));
                let single = right == 0.0 || left == 0.0;
                let name = format!("{} / {}", lesson.title, part.name);
                assert!(
                    single || (right - left).abs() < 1e-6,
                    "{name}: {right} {left}"
                );
            }
        }
    }

    #[test]
    fn tones_keep_their_written_spelling() {
        for (_, lesson) in all() {
            let center = spelling_center(lesson);
            for part in lesson.parts {
                for (pitch, accidental) in [part.right, part.left]
                    .into_iter()
                    .flat_map(written_accidentals)
                {
                    let spelled = music::spell(pitch, center);
                    assert_eq!(spelled.accidental, accidental, "{} {pitch}", lesson.title);
                }
            }
        }
    }

    #[test]
    fn titles_are_unique_and_grooves_fit() {
        let mut titles = HashSet::new();
        for (category, lesson) in all() {
            assert!(
                titles.insert((category.label(), lesson.title)),
                "{}",
                lesson.title
            );
            assert!(lesson.groove.fits(lesson.meter), "{}", lesson.title);
        }
        assert!(titles.len() > 60, "{}", titles.len());
    }
}

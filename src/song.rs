//! Song model, the compact text notation for built-in songs, and MIDI file import.

use crate::fingering;
use crate::music;
use crate::rhythm::{Groove, Meter};
use anyhow::{bail, Context, Result};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::collections::HashMap;

/// Notes starting within this many beats of each other belong to one chord.
pub const CHORD_EPSILON: f64 = 0.06;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Left,
    Right,
}

/// A note of a song. Times are measured in quarter notes from the start.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub start: f64,
    pub duration: f64,
    pub pitch: u8,
    pub hand: Hand,
    /// Suggested finger, 1 (thumb) to 5 (little finger).
    pub finger: Option<u8>,
}

/// A part of a song that can be explained and practised on its own.
#[derive(Clone, Debug)]
pub struct Section {
    pub name: String,
    /// May contain tone names in braces, see [`music::Names::text`].
    pub explanation: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Debug)]
pub struct Song {
    /// Title and intro may contain tone names in braces.
    pub title: String,
    pub intro: String,
    /// Quarter notes per minute.
    pub bpm: f64,
    pub meter: Meter,
    /// Key signature: number of sharps, or flats if negative.
    pub fifths: i32,
    /// Center for spelling tones, see [`music::spell`]. Usually equals `fifths`.
    pub spelling: i32,
    /// Drum pattern that suits the song.
    pub groove: Groove,
    /// Show sheet music instead of falling notes by default.
    pub prefers_sheet: bool,
    pub notes: Vec<Note>,
    pub sections: Vec<Section>,
}

impl Song {
    pub fn end(&self) -> f64 {
        self.notes
            .iter()
            .map(|n| n.start + n.duration)
            .fold(0.0, f64::max)
    }

    pub fn has_hand(&self, hand: Hand) -> bool {
        self.notes.iter().any(|n| n.hand == hand)
    }

    pub fn notes_in(&self, start: f64, end: f64) -> impl Iterator<Item = &Note> {
        self.notes
            .iter()
            .filter(move |n| n.start >= start - CHORD_EPSILON && n.start < end - CHORD_EPSILON)
    }
}

/// Parses the compact notation used by the built-in songs.
///
/// Tokens are `PITCH[+PITCH...][:BEATS[:FINGERS]]`, for example `C4`, `F#4:0.5:2` or
/// `C4+E4+G4:4:135`. Lengths may be fractions such as `2/3`. A dash is a rest. `|` is ignored and only helps reading.
///
/// Returns the notes and the total length including rests.
pub fn parse_voice(text: &str, hand: Hand) -> Result<(Vec<Note>, f64)> {
    let mut notes = Vec::new();
    let mut start = 0.0;
    for token in text.split_whitespace().filter(|t| *t != "|") {
        let mut parts = token.split(':');
        let pitches = parts.next().unwrap_or_default();
        let duration: f64 = match parts.next() {
            Some(beats) => {
                parse_beats(beats).with_context(|| format!("bad duration in {token}"))?
            }
            None => 1.0,
        };
        if !(duration.is_finite() && duration > 0.0) {
            bail!("duration must be positive in {token}");
        }
        let fingers = parts.next().unwrap_or_default();
        if pitches != "-" {
            for (index, name) in pitches.split('+').enumerate() {
                let finger = fingers
                    .chars()
                    .nth(index)
                    .and_then(|c| c.to_digit(10))
                    .and_then(|d| u8::try_from(d).ok());
                notes.push(Note {
                    start,
                    duration,
                    pitch: parse_pitch(name)?,
                    hand,
                    finger,
                });
            }
        }
        start += duration;
    }
    Ok((notes, start))
}

fn parse_beats(text: &str) -> Result<f64> {
    Ok(match text.split_once('/') {
        Some((top, bottom)) => top.parse::<f64>()? / bottom.parse::<f64>()?,
        None => text.parse()?,
    })
}

/// Lists the pitches of a voice together with their written accidental.
pub fn written_accidentals(text: &str) -> Vec<(u8, i32)> {
    text.split_whitespace()
        .filter_map(|token| token.split(':').next())
        .flat_map(|pitches| pitches.split('+'))
        .filter_map(|name| {
            let accidental = match name.chars().nth(1) {
                Some('#') => 1,
                Some('b') => -1,
                _ => 0,
            };
            Some((parse_pitch(name).ok()?, accidental))
        })
        .collect()
}

/// Parses scientific pitch names such as `C4`, `F#3` or `Bb4`.
fn parse_pitch(name: &str) -> Result<u8> {
    let mut chars = name.chars();
    let base = match chars.next() {
        Some('C') => 0,
        Some('D') => 2,
        Some('E') => 4,
        Some('F') => 5,
        Some('G') => 7,
        Some('A') => 9,
        Some('B') => 11,
        _ => bail!("unknown pitch {name}"),
    };
    let rest = chars.as_str();
    let (accidental, octave) = if let Some(octave) = rest.strip_prefix('#') {
        (1, octave)
    } else if let Some(octave) = rest.strip_prefix('b') {
        (-1, octave)
    } else {
        (0, rest)
    };
    let octave: i32 = octave
        .parse()
        .with_context(|| format!("bad octave in {name}"))?;
    match u8::try_from((octave + 1) * 12 + base + accidental) {
        Ok(pitch) if pitch < 128 => Ok(pitch),
        _ => bail!("pitch out of range: {name}"),
    }
}

/// Imports a standard MIDI file. Only the first tempo and time signature are used.
pub fn import_midi(title: &str, bytes: &[u8]) -> Result<Song> {
    let smf = Smf::parse(bytes).context("Das ist keine lesbare MIDI-Datei.")?;
    let ticks_per_beat = match smf.header.timing {
        Timing::Metrical(ticks) if ticks.as_int() > 0 => f64::from(ticks.as_int()),
        _ => bail!("MIDI-Dateien mit SMPTE-Zeitbasis werden nicht unterstützt."),
    };
    let mut bpm = None;
    let mut meter = None;
    let mut voices: Vec<Vec<Note>> = Vec::new();

    for track in &smf.tracks {
        let mut tick = 0u64;
        // Type 0 files keep both hands in one track, so split voices by channel.
        let mut by_channel: HashMap<u8, Vec<Note>> = HashMap::new();
        let mut open: HashMap<(u8, u8), u64> = HashMap::new();
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(us)) if us.as_int() > 0 => {
                    bpm.get_or_insert(60_000_000.0 / f64::from(us.as_int()));
                }
                TrackEventKind::Meta(MetaMessage::TimeSignature(num, den, _, _))
                    if num > 0 && den <= 5 =>
                {
                    meter.get_or_insert(Meter::from_signature(u32::from(num), 1 << den));
                }
                // Channel 10 carries drums.
                TrackEventKind::Midi { channel, message } if channel.as_int() != 9 => {
                    let (key, is_on) = match message {
                        MidiMessage::NoteOn { key, vel } => (key.as_int(), vel.as_int() > 0),
                        MidiMessage::NoteOff { key, .. } => (key.as_int(), false),
                        _ => continue,
                    };
                    let id = (channel.as_int(), key);
                    let began = if is_on {
                        open.insert(id, tick)
                    } else {
                        open.remove(&id)
                    };
                    if let Some(began) = began.filter(|b| tick > *b) {
                        by_channel.entry(id.0).or_default().push(Note {
                            start: began as f64 / ticks_per_beat,
                            duration: (tick - began) as f64 / ticks_per_beat,
                            pitch: key,
                            hand: Hand::Right,
                            finger: None,
                        });
                    }
                }
                _ => {}
            }
        }
        let mut channels: Vec<_> = by_channel.into_iter().collect();
        channels.sort_by_key(|(channel, _)| *channel);
        voices.extend(channels.into_iter().map(|(_, notes)| notes));
    }

    if voices.is_empty() {
        bail!("Die MIDI-Datei enthält keine spielbaren Noten.");
    }
    let mut notes = assign_hands(voices);
    notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));
    fingering::suggest(&mut notes);
    let fifths = music::estimate_key(notes.iter().map(|n| (n.pitch, n.duration)))
        .map_or(0, |key| key.fifths);

    let mut song = Song {
        title: title.to_owned(),
        intro: String::new(),
        bpm: bpm.unwrap_or(120.0),
        meter: meter.unwrap_or(Meter::FOUR_FOUR),
        fifths,
        spelling: fifths,
        groove: Groove::Click,
        prefers_sheet: false,
        notes,
        sections: Vec::new(),
    };
    song.sections = split_into_sections(&song);
    song.intro = format!(
        "Eigene MIDI-Datei im {}-Takt. {} Hände, Fingersatz und Abschnitte sind automatisch \
         zugeordnet.",
        song.meter.label(),
        describe(&song.notes, song.fifths)
    );
    Ok(song)
}

/// Exactly two voices are treated as two hands, anything else is split at middle C.
fn assign_hands(mut voices: Vec<Vec<Note>>) -> Vec<Note> {
    let mean = |v: &[Note]| v.iter().map(|n| f64::from(n.pitch)).sum::<f64>() / v.len() as f64;
    if voices.len() == 2 {
        let lower = usize::from(mean(&voices[1]) < mean(&voices[0]));
        for note in &mut voices[lower] {
            note.hand = Hand::Left;
        }
        voices.concat()
    } else {
        let mut notes = voices.concat();
        for note in &mut notes {
            if note.pitch < 60 {
                note.hand = Hand::Left;
            }
        }
        notes
    }
}

fn split_into_sections(song: &Song) -> Vec<Section> {
    const BARS: usize = 4;
    let bar = song.meter.bar_len();
    let bar_count = (song.end() / bar).ceil() as usize;
    (0..bar_count)
        .step_by(BARS)
        .filter_map(|first| {
            let last = (first + BARS).min(bar_count);
            let (start, end) = (first as f64 * bar, last as f64 * bar);
            let notes: Vec<Note> = song.notes_in(start, end).cloned().collect();
            (!notes.is_empty()).then(|| Section {
                name: format!("Takte {}–{}", first + 1, last),
                explanation: describe(&notes, song.fifths),
                start,
                end,
            })
        })
        .collect()
}

/// Describes a passage in plain German: key, range and the largest melodic jump.
/// Tone names are in braces.
pub fn describe(notes: &[Note], fifths: i32) -> String {
    let names = music::Names {
        notation: music::Notation::English,
        fifths,
    };
    let (Some(low), Some(high)) = (
        notes.iter().map(|n| n.pitch).min(),
        notes.iter().map(|n| n.pitch).max(),
    ) else {
        return String::new();
    };
    let mut text = format!(
        "Die Töne liegen zwischen {{{}}} und {{{}}}.",
        names.note(low),
        names.note(high)
    );
    if let Some(key) = music::estimate_key(notes.iter().map(|n| (n.pitch, n.duration))) {
        text.push_str(&format!(" Die Tonart ist vermutlich {}.", key.name));
    }
    let melody: Vec<&Note> = notes.iter().filter(|n| n.hand == Hand::Right).collect();
    let jump = melody
        .windows(2)
        .filter(|pair| pair[1].start - pair[0].start > CHORD_EPSILON)
        .max_by_key(|pair| pair[0].pitch.abs_diff(pair[1].pitch));
    if let Some([from, to]) = jump {
        if from.pitch.abs_diff(to.pitch) > 2 {
            text.push_str(&format!(
                " Größter Sprung der rechten Hand: {{{}}} nach {{{}}} ({}).",
                names.note(from.pitch),
                names.note(to.pitch),
                music::interval_name(from.pitch, to.pitch)
            ));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::{Format, Header, TrackEvent};

    #[test]
    fn parses_notes_chords_and_rests() {
        let (notes, _) = parse_voice("C4:1:1 - F#4:0.5 | C4+E4+G4:4:135", Hand::Right).unwrap();
        assert_eq!(notes.len(), 5);
        assert_eq!((notes[0].pitch, notes[0].finger), (60, Some(1)));
        assert_eq!((notes[1].pitch, notes[1].start), (66, 2.0));
        assert_eq!((notes[4].start, notes[4].finger), (2.5, Some(5)));
        let (triplet, _) = parse_voice("C4:1/3 D4:2/3", Hand::Right).unwrap();
        assert!((triplet[1].start - 1.0 / 3.0).abs() < 1e-9);
        assert!(parse_voice("C4:1/0", Hand::Right).is_err());
        assert!(parse_voice("X4", Hand::Right).is_err());
        assert!(parse_voice("C4:0", Hand::Right).is_err());
    }

    fn note_event(delta: u32, key: u8, vel: u8) -> TrackEvent<'static> {
        TrackEvent {
            delta: delta.into(),
            kind: TrackEventKind::Midi {
                channel: 0.into(),
                message: MidiMessage::NoteOn {
                    key: key.into(),
                    vel: vel.into(),
                },
            },
        }
    }

    #[test]
    fn imports_two_track_file() {
        let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
        smf.tracks.push(vec![
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::Tempo(600_000.into())),
            },
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::TimeSignature(6, 3, 24, 8)),
            },
            note_event(0, 72, 90),
            note_event(480, 72, 0),
        ]);
        smf.tracks
            .push(vec![note_event(480, 48, 90), note_event(960, 48, 0)]);
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();

        let song = import_midi("Test", &bytes).unwrap();
        assert!((song.bpm - 100.0).abs() < 1e-6);
        assert_eq!(song.meter.label(), "6/8");
        assert_eq!(song.meter.bar_len(), 3.0);
        assert_eq!(song.notes[0].hand, Hand::Right);
        assert_eq!(song.notes[1].hand, Hand::Left);
        assert_eq!((song.notes[1].start, song.notes[1].duration), (1.0, 2.0));
        assert_eq!(song.sections.len(), 1);
    }

    #[test]
    fn rejects_garbage_files() {
        assert!(import_midi("x", b"not midi").is_err());
    }
}

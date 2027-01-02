//! Song model, the compact text notation for built-in songs, and MIDI file import.

use crate::fingering;
use crate::music::{self, Accidentals};
use crate::rhythm::{Groove, Meter};
use crate::timeline::Timeline;
use anyhow::{bail, Context, Result};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::collections::{BTreeMap, HashMap};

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

/// One instrument of a MIDI file.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub label: String,
    /// True if its notes are part of the exercise.
    pub selected: bool,
}

/// Notes of one channel in one track.
struct RawVoice {
    track_name: String,
    channel: u8,
    /// General MIDI program, None if the file does not choose one.
    program: Option<u8>,
    notes: Vec<Note>,
}

impl RawVoice {
    fn is_piano(&self) -> bool {
        self.program.is_none_or(|p| p < 8)
    }

    fn mean_pitch(&self) -> f64 {
        mean_pitch(&self.notes)
    }

    fn label(&self) -> String {
        /// Names of the sixteen General MIDI instrument families.
        const FAMILIES: [&str; 16] = [
            "Klavier",
            "Glocken und Mallets",
            "Orgel",
            "Gitarre",
            "Bass",
            "Streicher",
            "Ensemble und Chor",
            "Blechbläser",
            "Holzbläser",
            "Flöten",
            "Synth-Melodie",
            "Synth-Fläche",
            "Effekte",
            "Weltinstrumente",
            "Schlaginstrumente",
            "Geräusche",
        ];
        let family = self
            .program
            .and_then(|p| FAMILIES.get(usize::from(p / 8)))
            .copied()
            .unwrap_or("Instrument unbekannt");
        let count = self.notes.len();
        if self.track_name.is_empty() {
            format!("{family}, {count} Töne")
        } else {
            format!("{} ({family}, {count} Töne)", self.track_name)
        }
    }
}

#[derive(Clone, Debug)]
pub struct Song {
    /// Title and intro may contain tone names in braces.
    pub title: String,
    pub intro: String,
    /// Meter and tempo.
    pub timeline: Timeline,
    /// Key signature: number of sharps, or flats if negative.
    pub fifths: i32,
    /// Center for spelling tones, see [`music::spell`]. Usually equals `fifths`.
    pub spelling: i32,
    /// Semitones between the original and this version.
    pub transposed: i32,
    /// Drum pattern that suits the song.
    pub groove: Groove,
    /// Show sheet music instead of falling notes by default.
    pub prefers_sheet: bool,
    /// Voices of an imported file, empty for built-in songs.
    pub voices: Vec<Voice>,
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

    /// For example "3/4-Takt" or "4/4-Takt mit Tempowechseln".
    pub fn meter_text(&self) -> String {
        let changes = match (self.timeline.changes_meter(), self.timeline.changes_tempo()) {
            (true, true) => " mit Takt- und Tempowechseln",
            (true, false) => " mit Taktwechseln",
            (false, true) => " mit Tempowechseln",
            (false, false) => "",
        };
        format!("{}-Takt{changes}", self.timeline.first_meter().label())
    }

    pub fn has_hand(&self, hand: Hand) -> bool {
        self.notes.iter().any(|n| n.hand == hand)
    }

    /// Semitones by which the song can be moved without leaving the piano.
    pub fn transpositions(&self) -> std::ops::RangeInclusive<i32> {
        const PIANO: (i32, i32) = (21, 108);
        const OCTAVE: i32 = 12;
        let pitches = || self.notes.iter().map(|n| i32::from(n.pitch));
        let down = pitches().min().map_or(0, |low| (PIANO.0 - low).min(0));
        let up = pitches().max().map_or(0, |high| (PIANO.1 - high).max(0));
        down.max(-OCTAVE)..=up.min(OCTAVE)
    }

    /// The song in another key or written with other accidentals. Explanations that
    /// would no longer be true are replaced by generated ones.
    pub fn variant(&self, semitones: i32, accidentals: Accidentals) -> Self {
        let range = self.transpositions();
        let semitones = semitones.clamp(*range.start(), *range.end());
        let moved = music::transpose_signature(self.fifths, semitones);
        let shift = self.spelling - self.fifths;
        let (fifths, spelling) = accidentals.apply(moved, moved + shift);
        let mut song = Self {
            fifths,
            spelling,
            transposed: semitones,
            ..self.clone()
        };
        for note in &mut song.notes {
            note.pitch = (i32::from(note.pitch) + semitones).clamp(0, 127) as u8;
        }
        if semitones % 12 != 0 {
            // Other keys need other fingers.
            song.notes.iter_mut().for_each(|n| n.finger = None);
            fingering::suggest(&mut song.notes);
        }

        let old = describe(&self.notes, self.fifths);
        let new = describe(&song.notes, spelling);
        if self.intro.contains(&old) {
            song.intro = self.intro.replace(&old, &new);
        } else if semitones != 0 {
            song.intro = format!("Transponiert: {}. {new}", transposition_text(semitones));
        }
        for (index, section) in self.sections.iter().enumerate() {
            let notes = |song: &Self| -> Vec<Note> {
                song.notes_in(section.start, section.end).cloned().collect()
            };
            let generated = section.explanation == describe(&notes(self), self.fifths);
            if generated || semitones != 0 {
                song.sections[index].explanation = describe(&notes(&song), spelling);
            }
        }
        song
    }

    pub fn notes_in(&self, start: f64, end: f64) -> impl Iterator<Item = &Note> {
        self.notes
            .iter()
            .filter(move |n| n.start >= start - CHORD_EPSILON && n.start < end - CHORD_EPSILON)
    }
}

/// For example "2 Halbtöne höher".
pub fn transposition_text(semitones: i32) -> String {
    let count = semitones.unsigned_abs();
    let unit = if count == 1 { "Halbton" } else { "Halbtöne" };
    let direction = if semitones < 0 { "tiefer" } else { "höher" };
    format!("{count} {unit} {direction}")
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

/// Imports a standard MIDI file.
/// `choice` lists the voices to play; without it a suitable selection is made.
pub fn import_midi(title: &str, bytes: &[u8], choice: Option<&[usize]>) -> Result<Song> {
    let smf = Smf::parse(bytes).context("Das ist keine lesbare MIDI-Datei.")?;
    let ticks_per_beat = match smf.header.timing {
        Timing::Metrical(ticks) if ticks.as_int() > 0 => f64::from(ticks.as_int()),
        _ => bail!("MIDI-Dateien mit SMPTE-Zeitbasis werden nicht unterstützt."),
    };
    let mut tempos = Vec::new();
    let mut meters = Vec::new();
    let mut voices: Vec<RawVoice> = Vec::new();
    let mut programs: HashMap<u8, u8> = HashMap::new();

    for track in &smf.tracks {
        let mut tick = 0u64;
        // Type 0 files keep both hands in one track, so split voices by channel.
        let mut by_channel: HashMap<u8, Vec<Note>> = HashMap::new();
        let mut open: HashMap<(u8, u8), u64> = HashMap::new();
        let mut track_name = String::new();
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(us)) if us.as_int() > 0 => {
                    let beat = tick as f64 / ticks_per_beat;
                    tempos.push((beat, 60_000_000.0 / f64::from(us.as_int())));
                }
                TrackEventKind::Meta(MetaMessage::TimeSignature(num, den, _, _))
                    if num > 0 && den <= 5 =>
                {
                    let beat = tick as f64 / ticks_per_beat;
                    meters.push((beat, Meter::from_signature(u32::from(num), 1 << den)));
                }
                TrackEventKind::Meta(MetaMessage::TrackName(name)) if track_name.is_empty() => {
                    track_name = decode_name(name);
                }
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::ProgramChange { program },
                } => {
                    programs.entry(channel.as_int()).or_insert(program.as_int());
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
        voices.extend(channels.into_iter().map(|(channel, notes)| RawVoice {
            track_name: track_name.clone(),
            channel,
            program: None,
            notes,
        }));
    }
    // Programs may be set in another track than the notes.
    for voice in &mut voices {
        voice.program = programs.get(&voice.channel).copied();
    }

    if voices.is_empty() {
        bail!("Die MIDI-Datei enthält keine spielbaren Noten.");
    }
    let chosen = match choice {
        Some(choice) if choice.iter().any(|i| *i < voices.len()) => choice.to_vec(),
        _ => suitable_voices(&voices),
    };
    let labels = voices.iter().enumerate().map(|(index, voice)| Voice {
        label: voice.label(),
        selected: chosen.contains(&index),
    });
    let labels = labels.collect();
    let played = voices
        .into_iter()
        .enumerate()
        .filter(|(index, _)| chosen.contains(index))
        .map(|(_, voice)| voice.notes)
        .collect();
    let mut notes = assign_hands(played);
    notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));
    fingering::suggest(&mut notes);
    let fifths = music::estimate_key(notes.iter().map(|n| (n.pitch, n.duration)))
        .map_or(0, |key| key.fifths);

    let mut song = Song {
        title: title.to_owned(),
        intro: String::new(),
        timeline: Timeline::new(meters, tempos),
        fifths,
        spelling: fifths,
        transposed: 0,
        groove: Groove::Click,
        prefers_sheet: false,
        voices: labels,
        notes,
        sections: Vec::new(),
    };
    song.sections = split_into_sections(&song);
    song.intro = format!(
        "Eigene MIDI-Datei im {}. {} Hände, Fingersatz und Abschnitte sind automatisch \
         zugeordnet.",
        song.meter_text(),
        describe(&song.notes, song.fifths)
    );
    Ok(song)
}

/// Track names are UTF-8 in newer files and Latin-1 in older ones.
fn decode_name(bytes: &[u8]) -> String {
    let text = std::str::from_utf8(bytes).map_or_else(
        |_| bytes.iter().map(|b| char::from(*b)).collect(),
        str::to_owned,
    );
    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
    clean.trim().chars().take(40).collect()
}

/// Picks the voices that make sense on a piano: the piano parts, or else the melody.
fn suitable_voices(voices: &[RawVoice]) -> Vec<usize> {
    const MAX_PIANO_PARTS: usize = 2;
    const MELODY_NAMES: [&str; 6] = ["melod", "vocal", "gesang", "stimme", "lead", "voice"];
    if voices.len() <= 2 || voices.iter().all(RawVoice::is_piano) {
        return (0..voices.len()).collect();
    }
    let by_size = |list: &mut Vec<usize>| {
        list.sort_by_key(|i| std::cmp::Reverse(voices[*i].notes.len()));
    };
    let mut pianos: Vec<usize> = (0..voices.len())
        .filter(|i| voices[*i].program.is_some() && voices[*i].is_piano())
        .collect();
    if !pianos.is_empty() {
        by_size(&mut pianos);
        pianos.truncate(MAX_PIANO_PARTS);
        return pianos;
    }
    let mut named: Vec<usize> = (0..voices.len())
        .filter(|i| {
            let name = voices[*i].track_name.to_lowercase();
            MELODY_NAMES.iter().any(|m| name.contains(m))
        })
        .collect();
    if !named.is_empty() {
        by_size(&mut named);
        named.truncate(1);
        return named;
    }
    // Without a hint, the melody is usually the highest part that plays throughout.
    let largest = voices.iter().map(|v| v.notes.len()).max().unwrap_or(0);
    (0..voices.len())
        .filter(|i| voices[*i].notes.len() * 5 >= largest)
        .max_by(|a, b| {
            let (a, b) = (voices[*a].mean_pitch(), voices[*b].mean_pitch());
            a.total_cmp(&b)
        })
        .into_iter()
        .collect()
}

fn mean_pitch(notes: &[Note]) -> f64 {
    notes.iter().map(|n| f64::from(n.pitch)).sum::<f64>() / notes.len().max(1) as f64
}

/// Two voices are treated as two hands and a single high voice as the right hand.
/// Anything else is split at middle C.
fn assign_hands(mut voices: Vec<Vec<Note>>) -> Vec<Note> {
    const LOWEST_MELODY_NOTE: u8 = 52;
    if voices.len() == 2 {
        let lower = usize::from(mean_pitch(&voices[1]) < mean_pitch(&voices[0]));
        for note in &mut voices[lower] {
            note.hand = Hand::Left;
        }
        return voices.concat();
    }
    let is_melody = voices.len() == 1 && voices[0].iter().all(|n| n.pitch >= LOWEST_MELODY_NOTE);
    let mut notes = voices.concat();
    if !is_melody {
        for note in notes.iter_mut().filter(|n| n.pitch < 60) {
            note.hand = Hand::Left;
        }
    }
    notes
}

/// Splits a song into parts of four bars and leaves out empty ones.
fn split_into_sections(song: &Song) -> Vec<Section> {
    const BARS: u32 = 4;
    let start_of = |part: u32| song.timeline.bar(part.saturating_mul(BARS)).start;
    let mut parts: BTreeMap<u32, Vec<Note>> = BTreeMap::new();
    for note in &song.notes {
        // Together with the tolerance of the timeline this is just below CHORD_EPSILON.
        let part = song.timeline.bar_at(note.start + 0.049).index / BARS;
        parts.entry(part).or_default().push(note.clone());
    }
    parts
        .into_iter()
        .map(|(part, notes)| Section {
            name: format!("Takte {}–{}", part * BARS + 1, (part + 1) * BARS),
            explanation: describe(&notes, song.fifths),
            start: start_of(part),
            end: start_of(part + 1),
        })
        .collect()
}

/// Describes a passage in plain German: key, range and the largest melodic jump.
/// Tone names are in braces, `spelling` is a center for [`music::spell`].
pub fn describe(notes: &[Note], spelling: i32) -> String {
    let names = music::Names {
        notation: music::Notation::English,
        fifths: spelling,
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
        text.push_str(&format!(
            " Die Tonart ist vermutlich {}.",
            key.name(spelling)
        ));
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

        let song = import_midi("Test", &bytes, None).unwrap();
        assert!((song.timeline.bpm_at(0.0) - 100.0).abs() < 1e-6);
        assert_eq!(song.timeline.first_meter(), Meter::SIX_EIGHT);
        assert_eq!(song.meter_text(), "6/8-Takt");
        assert_eq!(song.notes[0].hand, Hand::Right);
        assert_eq!(song.notes[1].hand, Hand::Left);
        assert_eq!((song.notes[1].start, song.notes[1].duration), (1.0, 2.0));
        assert_eq!(song.sections.len(), 1);
    }

    #[test]
    fn meter_and_tempo_changes_are_imported() {
        let meta = |delta: u32, message| TrackEvent {
            delta: delta.into(),
            kind: TrackEventKind::Meta(message),
        };
        let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(1.into())));
        smf.tracks.push(vec![
            meta(0, MetaMessage::Tempo(1_000_000.into())),
            meta(0, MetaMessage::TimeSignature(4, 2, 24, 8)),
            meta(8, MetaMessage::TimeSignature(3, 2, 24, 8)),
            meta(0, MetaMessage::Tempo(500_000.into())),
        ]);
        let notes = (0..8).flat_map(|_| [note_event(0, 60, 90), note_event(4, 60, 0)]);
        smf.tracks.push(notes.collect());
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();

        let song = import_midi("x", &bytes, None).unwrap();
        assert_eq!(song.meter_text(), "4/4-Takt mit Takt- und Tempowechseln");
        assert_eq!(song.timeline.seconds(10.0), 9.0);
        let bounds: Vec<(f64, f64)> = song.sections.iter().map(|s| (s.start, s.end)).collect();
        // Two bars of four and two of three quarters, then only bars of three.
        assert_eq!(bounds, [(0.0, 14.0), (14.0, 26.0), (26.0, 38.0)]);
        assert_eq!(song.sections[1].name, "Takte 5–8");
    }

    /// Builds a file with one track per `(name, program, pitches)`.
    fn band(parts: &[(&'static str, Option<u8>, &[u8])]) -> Vec<u8> {
        let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
        for (index, (name, program, pitches)) in parts.iter().enumerate() {
            let channel = u8::try_from(index).unwrap().into();
            let mut track = vec![TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
            }];
            if let Some(program) = program {
                track.push(TrackEvent {
                    delta: 0.into(),
                    kind: TrackEventKind::Midi {
                        channel,
                        message: MidiMessage::ProgramChange {
                            program: (*program).into(),
                        },
                    },
                });
            }
            for pitch in *pitches {
                for (delta, vel) in [(0, 90), (480, 0)] {
                    let mut event = note_event(delta, *pitch, vel);
                    if let TrackEventKind::Midi { channel: c, .. } = &mut event.kind {
                        *c = channel;
                    }
                    track.push(event);
                }
            }
            smf.tracks.push(track);
        }
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        bytes
    }

    fn selected(song: &Song) -> Vec<usize> {
        let voices = song.voices.iter().enumerate();
        voices.filter(|(_, v)| v.selected).map(|(i, _)| i).collect()
    }

    #[test]
    fn band_files_use_the_piano_or_the_melody() {
        let bass: &[u8] = &[36, 38, 40, 41];
        let high: &[u8] = &[72, 74, 76, 77];
        let with_piano = band(&[
            ("Bass", Some(33), bass),
            ("Strings", Some(48), high),
            ("Piano", Some(0), &[48, 60, 64, 67]),
        ]);
        let song = import_midi("x", &with_piano, None).unwrap();
        assert_eq!(selected(&song), [2]);
        assert_eq!(song.voices[2].label, "Piano (Klavier, 4 Töne)");
        assert!(song.has_hand(Hand::Left) && song.has_hand(Hand::Right));

        let named = band(&[
            ("Bass", Some(33), bass),
            ("Strings", Some(48), high),
            ("Lead Vocals", Some(65), &[60, 62, 64, 65]),
        ]);
        let song = import_midi("x", &named, None).unwrap();
        assert_eq!(selected(&song), [2]);
        assert!(
            !song.has_hand(Hand::Left),
            "a melody stays in the right hand"
        );

        let unnamed = band(&[
            ("", Some(33), bass),
            ("", Some(48), high),
            ("", Some(30), &[55, 57, 59, 60]),
        ]);
        assert_eq!(selected(&import_midi("x", &unnamed, None).unwrap()), [1]);

        // All parts are played if nothing marks them as other instruments.
        let score = band(&[("", None, bass), ("", None, high), ("", None, high)]);
        assert_eq!(
            selected(&import_midi("x", &score, None).unwrap()),
            [0, 1, 2]
        );
    }

    #[test]
    fn voices_can_be_chosen() {
        let bytes = band(&[
            ("Bass", Some(33), &[36, 38]),
            ("Strings", Some(48), &[72, 74, 76]),
            ("Piano", Some(0), &[60]),
        ]);
        let song = import_midi("x", &bytes, Some(&[0, 1])).unwrap();
        assert_eq!((selected(&song), song.notes.len()), (vec![0, 1], 5));
        // An outdated choice falls back to the automatic one.
        let song = import_midi("x", &bytes, Some(&[9])).unwrap();
        assert_eq!(selected(&song), [2]);
    }

    #[test]
    fn distant_notes_do_not_create_endless_sections() {
        let mut smf = Smf::new(Header::new(Format::SingleTrack, Timing::Metrical(1.into())));
        smf.tracks.push(vec![
            note_event(0, 60, 90),
            note_event(1, 60, 0),
            note_event(200_000_000, 62, 90),
            note_event(1, 62, 0),
        ]);
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        assert_eq!(import_midi("x", &bytes, None).unwrap().sections.len(), 2);
    }

    #[test]
    fn songs_can_be_transposed_and_respelled() {
        for (_, song) in crate::lessons::built_in().unwrap() {
            for semitones in song.transpositions() {
                for accidentals in Accidentals::ALL {
                    let moved = song.variant(semitones, accidentals);
                    let pairs = || song.notes.iter().zip(&moved.notes);
                    assert!(pairs().all(|(a, b)| {
                        i32::from(b.pitch) == i32::from(a.pitch) + semitones && a.start == b.start
                    }));
                    assert!(moved.notes.iter().all(|n| n.finger.is_some()));
                    assert!(moved.fifths.abs() <= 7, "{}", song.title);
                }
            }
            let same = song.variant(0, Accidentals::Key);
            assert_eq!((same.fifths, same.spelling), (song.fifths, song.spelling));
            assert_eq!(same.intro, song.intro);
            let texts = |s: &Song| -> Vec<String> {
                s.sections.iter().map(|p| p.explanation.clone()).collect()
            };
            // Hand-written texts stay unless the tones move.
            let written = texts(&song)
                .iter()
                .zip(texts(&same))
                .filter(|(a, b)| *a == b)
                .count();
            assert!(written > 0 || song.sections.is_empty());
        }
    }

    #[test]
    fn transposing_stays_on_the_piano() {
        let bytes = band(&[("Piano", Some(0), &[22, 60, 100])]);
        let song = import_midi("x", &bytes, None).unwrap();
        assert_eq!(song.transpositions(), -1..=8);
        let moved = song.variant(12, Accidentals::Key);
        assert_eq!((moved.transposed, moved.notes[2].pitch), (8, 108));
        assert!(moved.intro.starts_with("Eigene MIDI-Datei"));
        assert_eq!(transposition_text(-1), "1 Halbton tiefer");
    }

    #[test]
    fn rejects_garbage_files() {
        assert!(import_midi("x", b"not midi", None).is_err());
    }
}

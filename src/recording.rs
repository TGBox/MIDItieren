//! Recording of played notes, with export as MIDI and WAV.

use crate::analysis::{Analysis, Mark, Outcome};
use crate::synth::{self, Instrument, TimedTone};
use anyhow::Result;
use midly::num::{u15, u28};
use midly::{Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const TICKS_PER_BEAT: u16 = 480;
const SAMPLE_RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Press { pitch: u8, velocity: u8 },
    Release { pitch: u8 },
    Pedal(bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Event {
    /// Seconds since the first event.
    time: f64,
    action: Action,
}

/// Collects events while recording. The take starts with the first note.
#[derive(Default)]
pub struct Recorder {
    started: Option<Instant>,
    events: Vec<Event>,
    pedal: bool,
    /// Judged notes with the moment they were played or due.
    marks: Vec<(Instant, u8, Outcome)>,
    context: Option<PlayContext>,
}

/// Describes what is being played while recording.
#[derive(Clone, Debug)]
pub struct PlayContext {
    /// May contain tone names in braces.
    pub exercise: String,
    pub tempo: String,
    /// Spelling center for note names.
    pub spelling: i32,
}

impl Recorder {
    /// Creates a recorder; `pedal` tells whether the pedal is already down.
    pub fn new(pedal: bool) -> Self {
        Self {
            pedal,
            ..Self::default()
        }
    }

    pub fn push(&mut self, action: Action, at: Instant) {
        if self.started.is_none() {
            match action {
                Action::Press { .. } => {
                    self.started = Some(at);
                    if self.pedal {
                        self.events.push(Event {
                            time: 0.0,
                            action: Action::Pedal(true),
                        });
                    }
                }
                Action::Pedal(down) => {
                    self.pedal = down;
                    return;
                }
                // The key was pressed before the recording began.
                Action::Release { .. } => return,
            }
        }
        self.events.push(Event {
            time: self.elapsed(at).as_secs_f64(),
            action,
        });
    }

    /// Adds a judged note for the timing analysis. `context` names what is being played.
    pub fn judge(&mut self, at: Instant, pitch: u8, outcome: Outcome, context: PlayContext) {
        const MORE: &str = " und weitere";
        self.marks.push((at, pitch, outcome));
        match &mut self.context {
            None => self.context = Some(context),
            Some(known)
                if (&known.exercise, &known.tempo) != (&context.exercise, &context.tempo)
                    && !known.exercise.ends_with(MORE) =>
            {
                known.exercise.push_str(MORE);
            }
            Some(_) => {}
        }
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        self.started
            .map_or(Duration::ZERO, |s| now.saturating_duration_since(s))
    }

    /// Ends the recording. Returns None if nothing was played.
    pub fn finish(mut self, name: String, now: Instant) -> Option<Take> {
        let started = self.started?;
        let time = self.elapsed(now).as_secs_f64();
        let mut held = BTreeMap::new();
        for event in &self.events {
            match event.action {
                Action::Press { pitch, .. } => held.insert(pitch, ()),
                Action::Release { pitch } => held.remove(&pitch),
                Action::Pedal(_) => None,
            };
        }
        for pitch in held.into_keys() {
            self.events.push(Event {
                time,
                action: Action::Release { pitch },
            });
        }
        let mut marks: Vec<Mark> = self
            .marks
            .iter()
            .map(|(at, pitch, outcome)| Mark {
                // Notes missed before the first key press lie before zero.
                time: at.saturating_duration_since(started).as_secs_f64()
                    - started.saturating_duration_since(*at).as_secs_f64(),
                pitch: *pitch,
                outcome: *outcome,
            })
            .collect();
        marks.sort_by(|a, b| a.time.total_cmp(&b.time));
        let analysis = self.context.map(|context| Analysis {
            exercise: context.exercise,
            tempo: context.tempo,
            spelling: context.spelling,
            marks,
        });
        Some(Take {
            name,
            events: self.events,
            analysis,
            saved: false,
        })
    }
}

/// A finished recording.
#[derive(Clone, Debug)]
pub struct Take {
    pub name: String,
    events: Vec<Event>,
    /// Present if notes were played along with the metronome or a song in time.
    pub analysis: Option<Analysis>,
    /// True once it was exported to a file.
    pub saved: bool,
}

impl Take {
    pub fn length(&self) -> Duration {
        Duration::from_secs_f64(self.events.last().map_or(0.0, |e| e.time))
    }

    pub fn note_count(&self) -> usize {
        let is_press = |e: &&Event| matches!(e.action, Action::Press { .. });
        self.events.iter().filter(is_press).count()
    }

    /// Notes sorted by start, lengthened while the pedal is held.
    pub fn tones(&self) -> Vec<TimedTone> {
        let mut tones: Vec<TimedTone> = Vec::new();
        // Indices into `tones` for held keys and for notes ringing in the pedal.
        let mut held: BTreeMap<u8, usize> = BTreeMap::new();
        let mut ringing: Vec<usize> = Vec::new();
        let mut pedal = false;
        let close = |tones: &mut Vec<TimedTone>, index: usize, time: f64| {
            let tone: &mut TimedTone = &mut tones[index];
            tone.length = (time - tone.start).max(0.02);
        };
        for event in &self.events {
            match event.action {
                Action::Press { pitch, velocity } => {
                    if let Some(index) = held.insert(pitch, tones.len()) {
                        close(&mut tones, index, event.time);
                    }
                    tones.push(TimedTone {
                        start: event.time,
                        length: 0.0,
                        pitch,
                        velocity,
                    });
                }
                Action::Release { pitch } => {
                    if let Some(index) = held.remove(&pitch) {
                        if pedal {
                            ringing.push(index);
                        } else {
                            close(&mut tones, index, event.time);
                        }
                    }
                }
                Action::Pedal(down) => {
                    pedal = down;
                    if !down {
                        for index in ringing.drain(..) {
                            close(&mut tones, index, event.time);
                        }
                    }
                }
            }
        }
        let end = self.length().as_secs_f64();
        for index in held.into_values().chain(ringing) {
            close(&mut tones, index, end);
        }
        tones
    }

    /// Standard MIDI file with one track, including the pedal.
    pub fn to_midi(&self, bpm: u32, instrument: Instrument) -> Result<Vec<u8>> {
        let bpm = bpm.max(4);
        let ticks_per_second = f64::from(TICKS_PER_BEAT) * f64::from(bpm) / 60.0;
        let meta = |message| TrackEvent {
            delta: 0.into(),
            kind: TrackEventKind::Meta(message),
        };
        let midi = |delta: u32, message| TrackEvent {
            delta: u28::from_int_lossy(delta),
            kind: TrackEventKind::Midi {
                channel: 0.into(),
                message,
            },
        };
        let mut track = vec![
            meta(MetaMessage::TrackName(self.name.as_bytes())),
            meta(MetaMessage::Tempo((60_000_000 / bpm).into())),
            midi(
                0,
                MidiMessage::ProgramChange {
                    program: instrument.midi_program().into(),
                },
            ),
        ];
        let mut last = 0u32;
        for event in &self.events {
            let tick = (event.time * ticks_per_second).round() as u32;
            let message = match event.action {
                Action::Press { pitch, velocity } => MidiMessage::NoteOn {
                    key: pitch.into(),
                    vel: velocity.into(),
                },
                Action::Release { pitch } => MidiMessage::NoteOff {
                    key: pitch.into(),
                    vel: 0.into(),
                },
                Action::Pedal(down) => MidiMessage::Controller {
                    controller: 64.into(),
                    value: if down { 127 } else { 0 }.into(),
                },
            };
            track.push(midi(tick.saturating_sub(last), message));
            last = tick;
        }
        track.push(meta(MetaMessage::EndOfTrack));
        let mut smf = Smf::new(Header::new(
            Format::SingleTrack,
            Timing::Metrical(u15::from_int_lossy(TICKS_PER_BEAT)),
        ));
        smf.tracks.push(track);
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes)?;
        Ok(bytes)
    }

    /// Renders the take with a built-in sound as 16-bit mono WAV.
    pub fn to_wav(&self, instrument: Instrument) -> Result<Vec<u8>> {
        wav(&synth::render(&self.tones(), instrument, SAMPLE_RATE))
    }
}

fn wav(samples: &[f32]) -> Result<Vec<u8>> {
    let data_len = u32::try_from(samples.len() * 2)?;
    let riff_len = data_len
        .checked_add(36)
        .ok_or_else(|| anyhow::anyhow!("recording too long for WAV"))?;
    let mut bytes = Vec::with_capacity(samples.len() * 2 + 44);
    bytes.extend(b"RIFF");
    bytes.extend(riff_len.to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    // PCM, one channel.
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(SAMPLE_RATE.to_le_bytes());
    bytes.extend((SAMPLE_RATE * 2).to_le_bytes());
    // Bytes per frame and bits per sample.
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_len.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        bytes.extend(value.to_le_bytes());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song;

    fn take() -> Take {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut recorder = Recorder::new(false);
        recorder.push(Action::Release { pitch: 50 }, at(0));
        recorder.push(
            Action::Press {
                pitch: 60,
                velocity: 90,
            },
            at(1000),
        );
        recorder.push(Action::Pedal(true), at(1200));
        recorder.push(Action::Release { pitch: 60 }, at(1500));
        recorder.push(
            Action::Press {
                pitch: 64,
                velocity: 70,
            },
            at(2000),
        );
        recorder.push(Action::Pedal(false), at(2500));
        recorder.finish("Test".to_owned(), at(3000)).unwrap()
    }

    #[test]
    fn starts_with_the_first_note_and_closes_held_keys() {
        let take = take();
        assert_eq!(take.note_count(), 2);
        assert!((take.length().as_secs_f64() - 2.0).abs() < 1e-6);
        let tones = take.tones();
        assert_eq!(tones[0].start, 0.0);
        assert!((tones[0].length - 1.5).abs() < 1e-6, "pedal holds the note");
        assert!((tones[1].length - 1.0).abs() < 1e-6, "closed at the end");
    }

    #[test]
    fn empty_recording_is_dropped() {
        let recorder = Recorder::new(true);
        assert!(recorder.finish(String::new(), Instant::now()).is_none());
    }

    #[test]
    fn midi_export_can_be_imported_again() {
        let bytes = take().to_midi(120, Instrument::Piano).unwrap();
        let song = song::import_midi("Test", &bytes, None).unwrap();
        assert!((song.timeline.bpm_at(0.0) - 120.0).abs() < 0.01);
        assert_eq!(song.notes.len(), 2);
        assert_eq!(song.notes[1].pitch, 64);
        // One second at 120 bpm is two beats.
        assert!((song.notes[1].start - 2.0).abs() < 0.01);
    }

    #[test]
    fn wav_has_a_valid_header_and_sound() {
        let bytes = take().to_wav(Instrument::Piano).unwrap();
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[36..40], b"data");
        let len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
        assert_eq!(len + 44, bytes.len());
        assert!(len as f64 / 2.0 / f64::from(SAMPLE_RATE) > 2.0);
        assert!(bytes[44..].iter().any(|b| *b != 0));
    }
}

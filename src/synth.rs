//! Built-in synthesizer for the metronome, previews, recordings and on-screen keys.
//!
//! Sounds carry an absolute start time, so the metronome stays steady even when the
//! user interface draws slowly.

use crate::rhythm::Drum;
use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Instrument {
    #[default]
    Piano,
    ElectricPiano,
    Organ,
    Strings,
    Harpsichord,
    Vibraphone,
    MusicBox,
    Guitar,
    Flute,
    SynthLead,
}

impl Instrument {
    pub const ALL: [Self; 10] = [
        Self::Piano,
        Self::ElectricPiano,
        Self::Organ,
        Self::Strings,
        Self::Harpsichord,
        Self::Vibraphone,
        Self::MusicBox,
        Self::Guitar,
        Self::Flute,
        Self::SynthLead,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Piano => "Klavier",
            Self::ElectricPiano => "E-Piano",
            Self::Organ => "Orgel",
            Self::Strings => "Streicher",
            Self::Harpsichord => "Cembalo",
            Self::Vibraphone => "Vibraphon",
            Self::MusicBox => "Spieluhr",
            Self::Guitar => "Gitarre",
            Self::Flute => "Flöte",
            Self::SynthLead => "Synthesizer",
        }
    }

    /// General MIDI program number, counted from zero.
    pub fn midi_program(self) -> u8 {
        match self {
            Self::Piano => 0,
            Self::ElectricPiano => 4,
            Self::Organ => 16,
            Self::Strings => 48,
            Self::Harpsichord => 6,
            Self::Vibraphone => 11,
            Self::MusicBox => 10,
            Self::Guitar => 24,
            Self::Flute => 73,
            Self::SynthLead => 80,
        }
    }

    /// Instruments that keep sounding while the key is down.
    fn sustains(self) -> bool {
        matches!(
            self,
            Self::Organ | Self::Strings | Self::Flute | Self::SynthLead
        )
    }

    /// Attack and release time in seconds.
    fn envelope(self) -> (f32, f32) {
        match self {
            Self::Strings => (0.09, 0.3),
            Self::Flute => (0.05, 0.12),
            Self::Organ => (0.008, 0.06),
            Self::SynthLead => (0.006, 0.1),
            Self::Vibraphone | Self::MusicBox => (0.002, 0.35),
            _ => (0.003, 0.14),
        }
    }

    /// Waveform without attack and release. `velocity` ranges from 0 to 1.
    fn wave(self, frequency: f32, t: f32, velocity: f32) -> f32 {
        let phase = TAU * frequency * t;
        // Sum of partials given as (ratio, level, decay per second).
        let partials = |list: &[(f32, f32, f32)]| -> f32 {
            list.iter()
                // Partials near the Nyquist limit would alias.
                .filter(|(ratio, ..)| ratio * frequency < 18_000.0)
                .map(|(ratio, level, decay)| (phase * ratio).sin() * level * (-t * decay).exp())
                .sum()
        };
        let harmonics = |count: u8, level: fn(f32) -> f32| -> f32 {
            (1..=count)
                .map(f32::from)
                .filter(|n| n * frequency < 18_000.0)
                .map(|n| (phase * n).sin() * level(n))
                .sum()
        };
        // Low strings ring longer than high ones.
        let damping = (frequency / 262.0).powf(0.6);
        match self {
            Self::Piano => {
                let bright = 0.35 + 0.65 * velocity;
                let d = damping;
                partials(&[
                    (1.0, 1.0, 0.9 * d),
                    (2.001, 0.55 * bright, 1.5 * d),
                    (3.003, 0.34 * bright, 2.2 * d),
                    (4.008, 0.2 * bright, 3.2 * d),
                    (5.015, 0.13 * bright, 4.2 * d),
                    (6.026, 0.08 * bright, 5.5 * d),
                    (7.04, 0.05 * bright, 7.0 * d),
                ]) * 0.62
            }
            Self::ElectricPiano => {
                let index = (0.6 + 1.4 * velocity) * (-t * 3.5).exp();
                let body = (phase + index * phase.sin()).sin() * (-t * 1.0 * damping).exp();
                let tine = (phase * 7.0).sin() * 0.12 * (-t * 14.0).exp();
                (body + tine) * 0.8
            }
            Self::Organ => {
                partials(&[
                    (0.5, 0.5, 0.0),
                    (1.0, 0.8, 0.0),
                    (1.5, 0.3, 0.0),
                    (2.0, 0.5, 0.0),
                    (3.0, 0.22, 0.0),
                    (4.0, 0.2, 0.0),
                ]) * 0.4
            }
            Self::Strings => {
                let vibrato = 0.25 * (TAU * 5.2 * t).sin() * (t * 2.0).min(1.0);
                let voice = |detune: f32| -> f32 {
                    (1..=9u8)
                        .map(f32::from)
                        .filter(|n| n * frequency < 16_000.0)
                        .map(|n| ((phase * detune + vibrato) * n).sin() / n.powf(1.35))
                        .sum()
                };
                (voice(1.0) + voice(1.003)) * 0.3
            }
            Self::Harpsichord => {
                let pluck = harmonics(12, |n| 1.0 / n.powf(0.75));
                pluck * (-t * 2.4 * damping).exp() * 0.33
            }
            Self::Vibraphone => {
                let tremolo = 1.0 - 0.25 * (0.5 + 0.5 * (TAU * 5.5 * t).sin());
                partials(&[(1.0, 1.0, 0.8), (4.0, 0.25, 5.0), (10.0, 0.06, 18.0)]) * tremolo * 0.85
            }
            Self::MusicBox => {
                partials(&[
                    (2.0, 0.9, 2.2),
                    (4.02, 0.25, 4.5),
                    (8.1, 0.18, 9.0),
                    (12.9, 0.06, 16.0),
                ]) * 0.8
            }
            Self::Guitar => {
                let d = damping;
                partials(&[
                    (1.0, 0.9, 1.6 * d),
                    (2.0, 0.6, 2.2 * d),
                    (3.0, 0.42, 3.2 * d),
                    (4.0, 0.16, 4.5 * d),
                    (5.0, 0.2, 6.0 * d),
                    (6.0, 0.12, 8.0 * d),
                ]) * 0.65
            }
            Self::Flute => {
                let vibrato = 0.12 * (TAU * 4.8 * t).sin() * (t * 2.0).min(1.0);
                let p = phase + vibrato;
                (p.sin() + 0.22 * (2.0 * p).sin() + 0.06 * (3.0 * p).sin()) * 0.7
            }
            Self::SynthLead => {
                let odd = |n: f32| {
                    if n as u8 % 2 == 1 {
                        1.0 / n
                    } else {
                        0.25 / n
                    }
                };
                harmonics(11, odd) * 0.5
            }
        }
    }
}

/// A note to be played at a fixed time.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub pitch: u8,
    /// MIDI velocity, 1 to 127.
    pub velocity: u8,
    /// None keeps the note until it is released.
    pub duration: Option<Duration>,
}

enum Command {
    Play { tone: Tone, at: Instant },
    Release(u8),
    Pedal(bool),
    Drum { drum: Drum, at: Instant },
    Silence,
    Volume(f32),
    Instrument(Instrument),
}

pub struct Synth {
    sender: Sender<Command>,
    // Dropping the stream stops the sound.
    _stream: cpal::Stream,
}

impl Synth {
    pub fn new() -> Result<Self> {
        let device = cpal::default_host()
            .default_output_device()
            .context("Kein Audioausgang gefunden")?;
        let supported = device.default_output_config()?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let (sender, receiver) = channel();
        let stream = match format {
            SampleFormat::F32 => open::<f32>(&device, config, receiver),
            SampleFormat::I16 => open::<i16>(&device, config, receiver),
            SampleFormat::I32 => open::<i32>(&device, config, receiver),
            other => anyhow::bail!("Audioformat {other} wird nicht unterstützt"),
        }?;
        stream.play()?;
        Ok(Self {
            sender,
            _stream: stream,
        })
    }

    // A failed send means the audio device is gone. The app stays usable without sound.
    fn send(&self, command: Command) {
        let _ = self.sender.send(command);
    }

    pub fn play(&self, tone: Tone, at: Instant) {
        self.send(Command::Play { tone, at });
    }

    pub fn release(&self, pitch: u8) {
        self.send(Command::Release(pitch));
    }

    pub fn pedal(&self, down: bool) {
        self.send(Command::Pedal(down));
    }

    pub fn drum(&self, drum: Drum, at: Instant) {
        self.send(Command::Drum { drum, at });
    }

    pub fn silence(&self) {
        self.send(Command::Silence);
    }

    pub fn set_volume(&self, volume: f32) {
        self.send(Command::Volume(volume));
    }

    pub fn set_instrument(&self, instrument: Instrument) {
        self.send(Command::Instrument(instrument));
    }
}

fn open<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    receiver: Receiver<Command>,
) -> Result<cpal::Stream> {
    let channels = usize::from(config.channels).max(1);
    let mut mixer = Mixer::new(config.sample_rate as f32);
    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let now = Instant::now();
            for command in receiver.try_iter() {
                mixer.handle(command, now);
            }
            for frame in data.chunks_mut(channels) {
                frame.fill(T::from_sample(mixer.next_sample()));
            }
        },
        |error| eprintln!("Audio stream error: {error}"),
        None,
    )?;
    Ok(stream)
}

/// A note of an offline rendering, in seconds from the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedTone {
    pub start: f64,
    pub length: f64,
    pub pitch: u8,
    pub velocity: u8,
}

/// Renders notes (sorted by start) to mono samples, including the final ring-out.
pub fn render(notes: &[TimedTone], instrument: Instrument, sample_rate: u32) -> Vec<f32> {
    let rate = f64::from(sample_rate);
    let end = notes.iter().map(|n| n.start + n.length).fold(0.0, f64::max);
    let total = ((end + 0.6) * rate) as usize;
    let mut mixer = Mixer::new(sample_rate as f32);
    mixer.instrument = instrument;
    mixer.volume = 0.8;
    let mut next = 0;
    (0..total)
        .map(|index| {
            while let Some(note) = notes.get(next).filter(|n| n.start * rate <= index as f64) {
                mixer.start_tone(note.pitch, note.velocity, 0.0, note.length as f32);
                next += 1;
            }
            mixer.next_sample()
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tone {
        pitch: u8,
        instrument: Instrument,
        velocity: f32,
    },
    Drum(Drum),
}

struct Voice {
    kind: Kind,
    frequency: f32,
    /// Seconds until the voice starts; negative once it sounds.
    delay: f32,
    /// Seconds after the start at which the release begins.
    hold: f32,
    /// Released while the pedal is down.
    pedalled: bool,
}

struct Mixer {
    step: f32,
    volume: f32,
    instrument: Instrument,
    pedal: bool,
    voices: Vec<Voice>,
    noise: u32,
    last_noise: f32,
}

const DRUM_S: f32 = 0.35;
/// Decaying instruments are silent after this time, others could hang on a lost release.
const MAX_DECAY_S: f32 = 10.0;
const MAX_SUSTAIN_S: f32 = 60.0;

impl Mixer {
    fn new(sample_rate: f32) -> Self {
        Self {
            step: 1.0 / sample_rate,
            volume: 0.6,
            instrument: Instrument::default(),
            pedal: false,
            voices: Vec::with_capacity(128),
            noise: 0x2545_F491,
            last_noise: 0.0,
        }
    }

    fn start_tone(&mut self, pitch: u8, velocity: u8, delay: f32, hold: f32) {
        let limit = if self.instrument.sustains() {
            MAX_SUSTAIN_S
        } else {
            MAX_DECAY_S
        };
        self.voices.push(Voice {
            kind: Kind::Tone {
                pitch,
                instrument: self.instrument,
                velocity: f32::from(velocity.min(127)) / 127.0,
            },
            frequency: 440.0 * 2f32.powf((f32::from(pitch) - 69.0) / 12.0),
            delay,
            hold: hold.min(limit),
            pedalled: false,
        });
    }

    fn handle(&mut self, command: Command, now: Instant) {
        let delay = |at: Instant| at.saturating_duration_since(now).as_secs_f32();
        match command {
            Command::Play { tone, at } => {
                let hold = tone.duration.map_or(f32::INFINITY, |d| d.as_secs_f32());
                self.start_tone(tone.pitch, tone.velocity, delay(at), hold);
            }
            Command::Release(released) => {
                for voice in &mut self.voices {
                    let matches =
                        matches!(voice.kind, Kind::Tone { pitch, .. } if pitch == released);
                    if matches && voice.delay <= 0.0 {
                        if self.pedal {
                            voice.pedalled = true;
                        } else {
                            voice.hold = voice.hold.min(-voice.delay);
                        }
                    }
                }
            }
            Command::Pedal(down) => {
                self.pedal = down;
                if !down {
                    for voice in self.voices.iter_mut().filter(|v| v.pedalled) {
                        voice.hold = voice.hold.min(-voice.delay);
                    }
                }
            }
            Command::Drum { drum, at } => self.voices.push(Voice {
                kind: Kind::Drum(drum),
                frequency: 0.0,
                delay: delay(at),
                hold: DRUM_S,
                pedalled: false,
            }),
            Command::Silence => {
                self.voices.retain(|v| v.delay <= 0.0);
                for voice in &mut self.voices {
                    voice.hold = voice.hold.min(-voice.delay);
                }
            }
            Command::Volume(volume) => self.volume = volume.clamp(0.0, 1.0),
            Command::Instrument(instrument) => self.instrument = instrument,
        }
    }

    fn next_sample(&mut self) -> f32 {
        if self.voices.is_empty() {
            return 0.0;
        }
        // Xorshift noise; the difference of two values removes low frequencies.
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let white = self.noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
        let hiss = (white - self.last_noise) * 0.5;
        self.last_noise = white;

        let mut sum = 0.0;
        for voice in &mut self.voices {
            voice.delay -= self.step;
            if voice.delay <= 0.0 {
                sum += voice.sample(-voice.delay, white, hiss);
            }
        }
        self.voices.retain(|v| -v.delay < v.hold + v.release());
        // Soft limiting keeps full chords from clipping.
        (sum * self.volume).tanh()
    }
}

impl Voice {
    fn release(&self) -> f32 {
        match self.kind {
            Kind::Tone { instrument, .. } => instrument.envelope().1,
            Kind::Drum(_) => 0.01,
        }
    }

    fn sample(&self, t: f32, white: f32, hiss: f32) -> f32 {
        match self.kind {
            Kind::Tone {
                instrument,
                velocity,
                ..
            } => {
                let (attack, release) = instrument.envelope();
                let fade_in = (t / attack).min(1.0);
                let fade_out = (1.0 - (t - self.hold) / release).clamp(0.0, 1.0);
                let gain = 0.1 + 0.3 * velocity;
                instrument.wave(self.frequency, t, velocity) * fade_in * fade_out * gain
            }
            Kind::Drum(drum) => drum_sample(drum, t, white, hiss),
        }
    }
}

fn drum_sample(drum: Drum, t: f32, white: f32, hiss: f32) -> f32 {
    let click = |frequency: f32, level: f32| {
        (TAU * frequency * t).sin() * (-t * 70.0).exp() * (t / 0.001).min(1.0) * level
    };
    match drum {
        Drum::Accent => click(1760.0, 0.55),
        Drum::Beat => click(1175.0, 0.36),
        Drum::Sub => click(880.0, 0.14),
        Drum::Kick => {
            // The pitch falls from about 150 Hz to 48 Hz.
            let phase = TAU * (48.0 * t + 102.0 / 30.0 * (1.0 - (-t * 30.0).exp()));
            phase.sin() * (-t * 13.0).exp() * 0.75
        }
        Drum::Snare => {
            let body = (TAU * 190.0 * t).sin() * (-t * 28.0).exp() * 0.3;
            body + (white + hiss) * 0.5 * (-t * 20.0).exp() * 0.36
        }
        Drum::Hat => hiss * (-t * 55.0).exp() * 0.3,
        Drum::Rim => click(1650.0, 0.2) + click(820.0, 0.22),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(mixer: &mut Mixer, samples: usize) -> f32 {
        (0..samples)
            .map(|_| mixer.next_sample().abs())
            .fold(0.0, f32::max)
    }

    fn tone(pitch: u8) -> Tone {
        Tone {
            pitch,
            velocity: 100,
            duration: None,
        }
    }

    #[test]
    fn scheduled_click_starts_on_time() {
        let mut mixer = Mixer::new(48_000.0);
        let now = Instant::now();
        let at = now + Duration::from_millis(100);
        let drum = Drum::Accent;
        mixer.handle(Command::Drum { drum, at }, now);
        assert_eq!(peak(&mut mixer, 4_750), 0.0);
        assert!(peak(&mut mixer, 1_000) > 0.05);
        peak(&mut mixer, 48_000);
        assert!(mixer.voices.is_empty());
    }

    #[test]
    fn silence_drops_scheduled_sounds() {
        let mut mixer = Mixer::new(48_000.0);
        let now = Instant::now();
        let at = now + Duration::from_secs(1);
        mixer.handle(Command::Play { tone: tone(60), at }, now);
        mixer.handle(Command::Silence, now);
        assert_eq!(peak(&mut mixer, 60_000), 0.0);
    }

    #[test]
    fn pedal_keeps_released_notes() {
        let mut mixer = Mixer::new(48_000.0);
        mixer.instrument = Instrument::Organ;
        let now = Instant::now();
        mixer.handle(Command::Pedal(true), now);
        mixer.handle(
            Command::Play {
                tone: tone(60),
                at: now,
            },
            now,
        );
        peak(&mut mixer, 1_000);
        mixer.handle(Command::Release(60), now);
        peak(&mut mixer, 20_000);
        assert!(peak(&mut mixer, 1_000) > 0.05);
        mixer.handle(Command::Pedal(false), now);
        peak(&mut mixer, 20_000);
        assert!(mixer.voices.is_empty());
    }

    #[test]
    fn every_instrument_sounds_without_clipping() {
        let chord: Vec<TimedTone> = [36, 48, 52, 55, 60, 64, 67, 96]
            .map(|pitch| TimedTone {
                start: 0.0,
                length: 0.2,
                pitch,
                velocity: 127,
            })
            .to_vec();
        for instrument in Instrument::ALL {
            let loud = render(&chord, instrument, 22_050);
            let peak = loud.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(peak <= 1.0 && loud.iter().all(|s| s.is_finite()));
            let single = render(&chord[4..5], instrument, 22_050);
            let peak = single.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!((0.08..0.6).contains(&peak), "{instrument:?}: {peak}");
        }
    }
}

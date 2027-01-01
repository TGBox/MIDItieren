//! Small built-in synthesizer for the metronome, song previews and on-screen keys.
//!
//! Sounds carry an absolute start time, so the metronome stays steady even when the
//! user interface draws slowly.

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use std::f32::consts::TAU;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

enum Command {
    Play {
        pitch: u8,
        at: Instant,
        /// None keeps the note until it is released.
        duration: Option<Duration>,
    },
    Release(u8),
    Click {
        at: Instant,
        accent: bool,
    },
    Silence,
    Volume(f32),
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

    pub fn play(&self, pitch: u8, at: Instant, duration: Option<Duration>) {
        self.send(Command::Play {
            pitch,
            at,
            duration,
        });
    }

    pub fn release(&self, pitch: u8) {
        self.send(Command::Release(pitch));
    }

    pub fn click(&self, at: Instant, accent: bool) {
        self.send(Command::Click { at, accent });
    }

    pub fn silence(&self) {
        self.send(Command::Silence);
    }

    pub fn set_volume(&self, volume: f32) {
        self.send(Command::Volume(volume));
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

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tone(u8),
    Click,
}

struct Voice {
    kind: Kind,
    frequency: f32,
    gain: f32,
    /// Seconds until the voice starts; negative once it sounds.
    delay: f32,
    /// Seconds after the start at which the release begins.
    hold: f32,
}

struct Mixer {
    step: f32,
    volume: f32,
    voices: Vec<Voice>,
}

const RELEASE_S: f32 = 0.12;
const CLICK_S: f32 = 0.06;
const MAX_NOTE_S: f32 = 6.0;

impl Mixer {
    fn new(sample_rate: f32) -> Self {
        Self {
            step: 1.0 / sample_rate,
            volume: 0.6,
            voices: Vec::with_capacity(64),
        }
    }

    fn handle(&mut self, command: Command, now: Instant) {
        let delay = |at: Instant| at.saturating_duration_since(now).as_secs_f32();
        match command {
            Command::Play {
                pitch,
                at,
                duration,
            } => self.voices.push(Voice {
                kind: Kind::Tone(pitch),
                frequency: 440.0 * 2f32.powf((f32::from(pitch) - 69.0) / 12.0),
                gain: 0.28,
                delay: delay(at),
                hold: duration.map_or(MAX_NOTE_S, |d| d.as_secs_f32().min(MAX_NOTE_S)),
            }),
            Command::Release(pitch) => {
                for voice in &mut self.voices {
                    if voice.kind == Kind::Tone(pitch) && voice.delay <= 0.0 {
                        voice.hold = voice.hold.min(-voice.delay);
                    }
                }
            }
            Command::Click { at, accent } => self.voices.push(Voice {
                kind: Kind::Click,
                frequency: if accent { 1760.0 } else { 1175.0 },
                gain: if accent { 0.5 } else { 0.32 },
                delay: delay(at),
                hold: CLICK_S,
            }),
            Command::Silence => {
                self.voices.retain(|v| v.delay <= 0.0);
                for voice in &mut self.voices {
                    voice.hold = voice.hold.min(-voice.delay);
                }
            }
            Command::Volume(volume) => self.volume = volume.clamp(0.0, 1.0),
        }
    }

    fn next_sample(&mut self) -> f32 {
        let mut sum = 0.0;
        for voice in &mut self.voices {
            voice.delay -= self.step;
            if voice.delay <= 0.0 {
                sum += voice.sample(-voice.delay);
            }
        }
        self.voices.retain(|v| -v.delay < v.hold + RELEASE_S);
        // Soft limiting keeps full chords from clipping.
        (sum * self.volume).tanh()
    }
}

impl Voice {
    fn sample(&self, t: f32) -> f32 {
        let phase = TAU * self.frequency * t;
        let attack = (t / 0.004).min(1.0);
        let release = (1.0 - (t - self.hold) / RELEASE_S).clamp(0.0, 1.0);
        let body = match self.kind {
            Kind::Click => phase.sin() * (-t * 70.0).exp(),
            Kind::Tone(_) => {
                let tone = phase.sin()
                    + 0.45 * (2.0 * phase).sin() * (-t * 2.0).exp()
                    + 0.2 * (3.0 * phase).sin() * (-t * 4.0).exp();
                tone * (-t * 1.1).exp()
            }
        };
        body * attack * release * self.gain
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

    #[test]
    fn scheduled_click_starts_on_time() {
        let mut mixer = Mixer::new(48_000.0);
        let now = Instant::now();
        let at = now + Duration::from_millis(100);
        mixer.handle(Command::Click { at, accent: true }, now);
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
        mixer.handle(
            Command::Play {
                pitch: 60,
                at,
                duration: None,
            },
            now,
        );
        mixer.handle(Command::Silence, now);
        assert_eq!(peak(&mut mixer, 96_000), 0.0);
    }

    #[test]
    fn chords_never_clip() {
        let mut mixer = Mixer::new(48_000.0);
        let now = Instant::now();
        for pitch in 48..60 {
            mixer.handle(
                Command::Play {
                    pitch,
                    at: now,
                    duration: None,
                },
                now,
            );
        }
        assert!(peak(&mut mixer, 24_000) <= 1.0);
    }
}

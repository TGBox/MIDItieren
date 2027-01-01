//! MIDI keyboard input with automatic connection and hot-plug support.

use midir::{Ignore, MidiInput, MidiInputConnection};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const CLIENT_NAME: &str = "MIDItieren";
const RESCAN_INTERVAL: Duration = Duration::from_secs(2);
/// Layered sounds may send the same key on two channels almost at once.
const DUPLICATE_WINDOW: Duration = Duration::from_millis(30);

/// A key press or release, independent of the device it came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyEvent {
    pub pitch: u8,
    /// Zero for a released key.
    pub velocity: u8,
    pub at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    Key(KeyEvent),
    /// Sustain pedal.
    Pedal {
        down: bool,
        at: Instant,
    },
}

pub struct MidiKeyboard {
    connection: Option<(String, MidiInputConnection<()>)>,
    /// Port chosen by the user. Without a choice the best port is picked.
    preferred: Option<String>,
    ports: Vec<String>,
    last_scan: Option<Instant>,
    error: Option<String>,
    sender: Sender<InputEvent>,
    receiver: Receiver<InputEvent>,
    pressed: HashMap<u8, Instant>,
}

impl Default for MidiKeyboard {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            connection: None,
            preferred: None,
            ports: Vec::new(),
            last_scan: None,
            error: None,
            sender,
            receiver,
            pressed: HashMap::new(),
        }
    }
}

impl MidiKeyboard {
    pub fn ports(&self) -> &[String] {
        &self.ports
    }

    pub fn connected(&self) -> Option<&str> {
        self.connection.as_ref().map(|(name, _)| name.as_str())
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn select(&mut self, port: String) {
        self.connection = None;
        self.preferred = Some(port);
        self.last_scan = None;
    }

    /// Looks for devices every few seconds and connects when one is available.
    /// `wake` is called from the MIDI thread whenever a key event arrives.
    pub fn rescan(&mut self, wake: impl Fn() + Send + 'static) {
        if self
            .last_scan
            .is_some_and(|last| last.elapsed() < RESCAN_INTERVAL)
        {
            return;
        }
        self.last_scan = Some(Instant::now());
        if let Err(error) = self.try_connect(wake) {
            self.error = Some(error);
        }
    }

    fn try_connect(&mut self, wake: impl Fn() + Send + 'static) -> Result<(), String> {
        let mut input = MidiInput::new(CLIENT_NAME)
            .map_err(|e| format!("MIDI ist auf diesem PC nicht verfügbar: {e}"))?;
        input.ignore(Ignore::All);
        let ports: Vec<_> = input
            .ports()
            .into_iter()
            .filter_map(|port| Some((input.port_name(&port).ok()?, port)))
            .collect();
        self.ports = ports.iter().map(|(name, _)| name.clone()).collect();

        if let Some(name) = self.connected() {
            if self.ports.iter().any(|p| p == name) {
                return Ok(());
            }
            self.connection = None;
        }
        let wanted = match &self.preferred {
            Some(name) => Some(name.clone()),
            None => best_port(&self.ports).map(str::to_owned),
        };
        let Some((name, port)) = ports
            .into_iter()
            .find(|(name, _)| Some(name) == wanted.as_ref())
        else {
            self.error = None;
            return Ok(());
        };
        let sender = self.sender.clone();
        let connection = input
            .connect(
                &port,
                "input",
                move |_, message, ()| {
                    if let Some(event) = parse_message(message, Instant::now()) {
                        // The receiver only disappears when the app is closing.
                        let _ = sender.send(event);
                        wake();
                    }
                },
                (),
            )
            .map_err(|e| {
                format!("\"{name}\" lässt sich nicht öffnen. Nutzt es gerade ein anderes Programm? ({e})")
            })?;
        self.connection = Some((name, connection));
        self.error = None;
        Ok(())
    }

    /// Returns all events since the last call, without duplicates.
    pub fn drain(&mut self) -> Vec<InputEvent> {
        let events: Vec<InputEvent> = self.receiver.try_iter().collect();
        events
            .into_iter()
            .filter(|event| match event {
                InputEvent::Key(key) => self.accept(key),
                InputEvent::Pedal { .. } => true,
            })
            .collect()
    }

    fn accept(&mut self, event: &KeyEvent) -> bool {
        if event.velocity == 0 {
            return self.pressed.remove(&event.pitch).is_some();
        }
        let previous = self.pressed.insert(event.pitch, event.at);
        previous.is_none_or(|at| event.at.saturating_duration_since(at) > DUPLICATE_WINDOW)
    }
}

/// Picks the port that most likely belongs to a real keyboard.
fn best_port(ports: &[String]) -> Option<&str> {
    const VIRTUAL: [&str; 6] = ["loop", "through", "virtual", "bome", "test", "wavetable"];
    let is_real = |name: &&String| {
        let name = name.to_lowercase();
        !VIRTUAL.iter().any(|v| name.contains(v))
    };
    ports
        .iter()
        .find(|name| name.to_lowercase().contains("casio"))
        .or_else(|| ports.iter().find(is_real))
        .map(String::as_str)
}

fn parse_message(message: &[u8], at: Instant) -> Option<InputEvent> {
    const SUSTAIN: u8 = 64;
    let [status, first, second] = *message else {
        return None;
    };
    // Channel 10 carries the rhythm accompaniment.
    if status & 0x0F == 9 || first > 127 {
        return None;
    }
    let key = |velocity| {
        Some(InputEvent::Key(KeyEvent {
            pitch: first,
            velocity,
            at,
        }))
    };
    match status & 0xF0 {
        0x90 => key(second),
        0x80 => key(0),
        0xB0 if first == SUSTAIN => Some(InputEvent::Pedal {
            down: second >= 64,
            at,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_note_messages_only() {
        let now = Instant::now();
        let parse = |m: &[u8]| match parse_message(m, now) {
            Some(InputEvent::Key(key)) => Some((key.pitch, key.velocity)),
            _ => None,
        };
        assert_eq!(parse(&[0x90, 60, 80]), Some((60, 80)));
        assert_eq!(parse(&[0x93, 60, 0]), Some((60, 0)));
        assert_eq!(parse(&[0x80, 60, 64]), Some((60, 0)));
        assert_eq!(parse(&[0x99, 36, 80]), None, "drum channel");
        assert_eq!(parse(&[0xB0, 7, 127]), None, "volume");
        assert_eq!(parse(&[0xFE]), None, "active sensing");
    }

    #[test]
    fn parses_the_sustain_pedal() {
        let at = Instant::now();
        let pedal = |down| Some(InputEvent::Pedal { down, at });
        assert_eq!(parse_message(&[0xB0, 64, 127], at), pedal(true));
        assert_eq!(parse_message(&[0xB0, 64, 20], at), pedal(false));
    }

    #[test]
    fn drops_layered_duplicates() {
        let mut keyboard = MidiKeyboard::default();
        let now = Instant::now();
        let on = |ms| KeyEvent {
            pitch: 60,
            velocity: 80,
            at: now + Duration::from_millis(ms),
        };
        let off = KeyEvent {
            velocity: 0,
            ..on(100)
        };
        assert!(keyboard.accept(&on(0)));
        assert!(!keyboard.accept(&on(2)));
        assert!(keyboard.accept(&off));
        assert!(!keyboard.accept(&off));
        assert!(keyboard.accept(&on(110)));
    }

    #[test]
    fn prefers_real_keyboards() {
        let ports = ["Default App Loopback (A)", "USB MIDI", "CASIO USB-MIDI"].map(String::from);
        assert_eq!(best_port(&ports), Some("CASIO USB-MIDI"));
        assert_eq!(best_port(&ports[..2]), Some("USB MIDI"));
        assert_eq!(best_port(&ports[..1]), None);
    }
}

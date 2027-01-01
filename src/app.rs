//! Application state: connects input, practice engine, sound and user interface.

mod view;

use crate::lessons::Category;
use crate::midi_input::{KeyEvent, MidiKeyboard};
use crate::practice::{self, Mode, Practice, Summary, Verdict};
use crate::song::{self, Hand, Meter, Song};
use crate::synth::Synth;
use crate::theme;
use anyhow::{Context, Result};
use egui::Key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Sounds are handed to the audio thread this far ahead.
const LOOKAHEAD_S: f64 = 0.15;
const START_DELAY: Duration = Duration::from_millis(250);
const METER_MARKS: usize = 16;

/// Two rows of the PC keyboard laid out like piano keys, starting at C4.
/// Physical positions are used, so this also works on QWERTZ keyboards.
const PC_KEYS: [Key; 16] = [
    Key::A,
    Key::W,
    Key::S,
    Key::E,
    Key::D,
    Key::F,
    Key::T,
    Key::G,
    Key::Y,
    Key::H,
    Key::U,
    Key::J,
    Key::K,
    Key::O,
    Key::L,
    Key::P,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HandFilter {
    Both,
    Only(Hand),
}

impl HandFilter {
    fn allows(self, hand: Hand) -> bool {
        match self {
            Self::Both => true,
            Self::Only(only) => only == hand,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Both => "Beide Hände",
            Self::Only(Hand::Right) => "Rechte Hand",
            Self::Only(Hand::Left) => "Linke Hand",
        }
    }
}

/// Everything that survives a restart.
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    tempo_percent: u32,
    /// Subtracted from every key press before timing is judged.
    latency_ms: f64,
    volume: f32,
    /// Also play the built-in sound for keys pressed on the MIDI keyboard.
    midi_sound: bool,
    free_bpm: u32,
    best: BTreeMap<String, u32>,
    imported: Vec<PathBuf>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            tempo_percent: 70,
            latency_ms: 0.0,
            volume: 0.6,
            midi_sound: false,
            free_bpm: 80,
            best: BTreeMap::new(),
            imported: Vec::new(),
        }
    }
}

struct Entry {
    /// None for imported files.
    category: Option<Category>,
    path: Option<PathBuf>,
    song: Song,
}

/// Clock of a running exercise or metronome.
struct Run {
    started: Instant,
    next_pulse: u32,
    next_note: usize,
}

impl Run {
    fn new() -> Self {
        Self {
            started: Instant::now() + START_DELAY,
            next_pulse: 0,
            next_note: 0,
        }
    }

    fn time(&self, at: Instant) -> f64 {
        if at >= self.started {
            at.duration_since(self.started).as_secs_f64()
        } else {
            -self.started.duration_since(at).as_secs_f64()
        }
    }

    fn instant(&self, time: f64) -> Instant {
        self.started + Duration::from_secs_f64(time.max(0.0))
    }
}

pub struct MiditierenApp {
    saved: Saved,
    entries: Vec<Entry>,
    /// Index into `entries`, None for free play.
    selected: Option<usize>,
    /// Section of the selected song, None for the whole song.
    section: Option<usize>,
    hands: HandFilter,
    mode: Mode,
    practice: Practice,
    run: Option<Run>,
    summary: Option<Summary>,
    verdict: Option<Verdict>,
    offsets: VecDeque<f64>,
    /// Held keys and whether they were correct.
    held: BTreeMap<u8, bool>,
    pc_held: BTreeMap<Key, u8>,
    mouse_key: Option<u8>,
    shown_position: f64,
    header_height: f32,
    keyboard: MidiKeyboard,
    use_devices: bool,
    synth: Option<Synth>,
    /// Problem shown to the user, for example an unreadable file.
    notice: Option<String>,
}

impl MiditierenApp {
    pub fn new(cc: &eframe::CreationContext<'_>, songs: Vec<(Category, Song)>) -> Self {
        let saved: Saved = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();
        theme::apply(&cc.egui_ctx);
        let mut app = Self::without_devices(songs, saved);
        app.use_devices = true;
        match Synth::new() {
            Ok(synth) => {
                synth.set_volume(app.saved.volume);
                app.synth = Some(synth);
            }
            Err(error) => app.notice = Some(format!("Kein Ton verfügbar: {error:#}")),
        }
        app
    }

    fn without_devices(songs: Vec<(Category, Song)>, saved: Saved) -> Self {
        let mut entries: Vec<Entry> = songs
            .into_iter()
            .map(|(category, song)| Entry {
                category: Some(category),
                path: None,
                song,
            })
            .collect();
        let mut notice = None;
        for path in &saved.imported {
            match load_file(path) {
                Ok(entry) => entries.push(entry),
                Err(error) => notice = Some(format!("{error:#}")),
            }
        }
        let mut app = Self {
            saved,
            entries,
            selected: None,
            section: None,
            hands: HandFilter::Both,
            mode: Mode::Wait,
            practice: Practice::new(Mode::Wait, Vec::new(), (0.0, 0.0), Meter::FOUR_FOUR, 60.0),
            run: None,
            summary: None,
            verdict: None,
            offsets: VecDeque::new(),
            held: BTreeMap::new(),
            pc_held: BTreeMap::new(),
            mouse_key: None,
            shown_position: 0.0,
            header_height: 0.0,
            keyboard: MidiKeyboard::default(),
            use_devices: false,
            synth: None,
            notice,
        };
        app.select((!app.entries.is_empty()).then_some(0));
        app
    }

    fn song(&self) -> Option<&Song> {
        self.entries.get(self.selected?).map(|entry| &entry.song)
    }

    fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        // Beginners start with the first section instead of the whole song.
        self.section = index.map(|_| 0);
        self.hands = HandFilter::Both;
        self.reset();
    }

    /// Stops and prepares the current selection from the beginning.
    fn reset(&mut self) {
        self.stop();
        self.summary = None;
        self.verdict = None;
        self.offsets.clear();
        let Some(song) = self.song() else {
            return;
        };
        let (start, end) = match self.section.and_then(|i| song.sections.get(i)) {
            Some(section) => (section.start, section.end),
            None => (0.0, song.end()),
        };
        let notes = song
            .notes_in(start, end)
            .filter(|n| self.hands.allows(n.hand))
            .cloned()
            .collect();
        let bpm = song.bpm * f64::from(self.saved.tempo_percent) / 100.0;
        let meter = song.meter;
        self.practice = Practice::new(self.mode, notes, (start, end), meter, bpm);
        self.shown_position = start;
    }

    fn start(&mut self) {
        self.reset();
        self.run = Some(Run::new());
    }

    fn stop(&mut self) {
        self.run = None;
        if let Some(synth) = &self.synth {
            synth.silence();
        }
    }

    fn toggle(&mut self) {
        if self.run.is_some() {
            self.stop();
        } else {
            self.start();
        }
    }

    /// Key for the best result of the current selection.
    fn score_key(&self) -> Option<String> {
        let song = self.song()?;
        let part = match self.section {
            Some(index) => song.sections.get(index)?.name.as_str(),
            None => "Ganzes Stück",
        };
        let mode = match self.mode {
            Mode::Wait => "Warten",
            Mode::Tempo => "Im Takt",
            Mode::Listen => return None,
        };
        Some(format!(
            "{} | {part} | {} | {mode}",
            song.title,
            self.hands.label()
        ))
    }

    fn handle_key(&mut self, event: KeyEvent, audible: bool) {
        if event.velocity == 0 {
            self.held.remove(&event.pitch);
            if let Some(synth) = self.synth.as_ref().filter(|_| audible) {
                synth.release(event.pitch);
            }
            return;
        }
        if let Some(synth) = self.synth.as_ref().filter(|_| audible) {
            synth.play(event.pitch, event.at, None);
        }
        let mut good = true;
        let waiting = self.selected.is_some() && self.mode == Mode::Wait;
        if waiting && self.run.is_none() && self.summary.is_none() {
            // Nothing is timed here, so playing the first note is enough to begin.
            self.run = Some(Run::new());
        }
        if let Some(run) = &self.run {
            let time = run.time(event.at) - self.saved.latency_ms / 1000.0;
            let verdict = if self.selected.is_some() {
                self.practice.note_on(event.pitch, time)
            } else {
                let pulse = 60.0 / f64::from(self.saved.free_bpm.max(1));
                Some(Verdict::Timed(practice::grid_offset_ms(time, pulse)))
            };
            if let Some(verdict) = verdict {
                good = verdict.is_good();
                if let Verdict::Timed(ms) = verdict {
                    if self.offsets.len() == METER_MARKS {
                        self.offsets.pop_front();
                    }
                    self.offsets.push_back(ms);
                }
                self.verdict = Some(verdict);
            }
        }
        self.held.insert(event.pitch, good);
    }

    /// Advances the running exercise and schedules upcoming sounds.
    fn tick(&mut self, now: Instant) {
        let Some(run) = &mut self.run else {
            return;
        };
        let time = run.time(now);
        let horizon = time + LOOKAHEAD_S;
        if self.selected.is_none() {
            let pulse = 60.0 / f64::from(self.saved.free_bpm.max(1));
            while f64::from(run.next_pulse) * pulse <= horizon {
                let at = run.instant(f64::from(run.next_pulse) * pulse);
                if let Some(synth) = &self.synth {
                    synth.click(at, run.next_pulse % 4 == 0);
                }
                run.next_pulse += 1;
            }
            return;
        }

        match self.mode {
            Mode::Tempo => {
                while let Some((pulse, accent)) = self
                    .practice
                    .pulse(run.next_pulse)
                    .filter(|(pulse, _)| *pulse <= horizon)
                {
                    if let Some(synth) = &self.synth {
                        synth.click(run.instant(pulse), accent);
                    }
                    run.next_pulse += 1;
                }
            }
            Mode::Listen => {
                while let Some(target) = self.practice.targets.get(run.next_note) {
                    let note = &target.note;
                    let begin = self.practice.time_of(note.start);
                    if begin > horizon {
                        break;
                    }
                    let length = self.practice.time_of(note.start + note.duration) - begin;
                    if let Some(synth) = &self.synth {
                        let length = Duration::from_secs_f64((length * 0.92).max(0.05));
                        synth.play(note.pitch, run.instant(begin), Some(length));
                    }
                    run.next_note += 1;
                }
            }
            Mode::Wait => {}
        }

        let judged = time - self.saved.latency_ms / 1000.0;
        self.practice.advance(judged);
        if self.practice.is_finished(judged) {
            self.finish();
        }
    }

    fn finish(&mut self) {
        self.run = None;
        self.shown_position = self.practice.start_beat;
        let Some(key) = self.score_key() else {
            return;
        };
        let summary = self.practice.summary();
        let best = self.saved.best.entry(key).or_default();
        *best = (*best).max(summary.percent());
        self.summary = Some(summary);
    }

    fn import(&mut self, path: &Path) {
        if let Some(index) = self
            .entries
            .iter()
            .position(|e| e.path.as_deref() == Some(path))
        {
            self.select(Some(index));
            return;
        }
        match load_file(path) {
            Ok(entry) => {
                self.notice = None;
                self.entries.push(entry);
                self.saved.imported.push(path.to_owned());
                self.select(Some(self.entries.len() - 1));
            }
            Err(error) => self.notice = Some(format!("{error:#}")),
        }
    }

    /// Removes an imported song from the list. The file itself is kept.
    fn remove(&mut self, index: usize) {
        let entry = self.entries.remove(index);
        self.saved
            .imported
            .retain(|p| Some(p) != entry.path.as_ref());
        self.select(None);
    }

    fn collect_input(&mut self, ctx: &egui::Context) {
        if self.use_devices {
            let wake = ctx.clone();
            self.keyboard.rescan(move || wake.request_repaint());
        }
        for event in self.keyboard.drain() {
            self.handle_key(event, self.saved.midi_sound);
        }
        if self.keyboard.connected().is_none() && self.pc_held.is_empty() {
            // An unplugged keyboard never sends its releases.
            let mouse = self.mouse_key;
            self.held.retain(|pitch, _| Some(*pitch) == mouse);
        }
        self.collect_pc_keys(ctx);

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for path in dropped.into_iter().filter_map(|file| file.path) {
            self.import(&path);
        }
    }

    fn collect_pc_keys(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let (events, focused) = ctx.input(|i| (i.events.clone(), i.focused));
        if !focused || ctx.wants_keyboard_input() {
            for pitch in std::mem::take(&mut self.pc_held).into_values() {
                self.release(pitch, now);
            }
            return;
        }
        for event in events {
            let egui::Event::Key {
                key,
                physical_key,
                pressed,
                repeat: false,
                modifiers,
            } = event
            else {
                continue;
            };
            let key = physical_key.unwrap_or(key);
            if !pressed {
                if let Some(pitch) = self.pc_held.remove(&key) {
                    self.release(pitch, now);
                }
            } else if key == Key::Space {
                self.toggle();
            } else if !modifiers.any() {
                let Some(pitch) = (60..).zip(PC_KEYS).find(|(_, k)| *k == key).map(|(p, _)| p)
                else {
                    continue;
                };
                self.pc_held.insert(key, pitch);
                self.press(pitch, now);
            }
        }
    }

    fn press(&mut self, pitch: u8, at: Instant) {
        let event = KeyEvent {
            pitch,
            velocity: 90,
            at,
        };
        self.handle_key(event, true);
    }

    fn release(&mut self, pitch: u8, at: Instant) {
        let event = KeyEvent {
            pitch,
            velocity: 0,
            at,
        };
        self.handle_key(event, true);
    }

    fn mouse_input(&mut self, key: Option<u8>) {
        if key == self.mouse_key {
            return;
        }
        let now = Instant::now();
        if let Some(old) = self.mouse_key.take() {
            self.release(old, now);
        }
        if let Some(pitch) = key {
            self.press(pitch, now);
        }
        self.mouse_key = key;
    }

    fn update_ui(&mut self, ctx: &egui::Context) {
        self.collect_input(ctx);
        let now = Instant::now();
        self.tick(now);
        if let Some(run) = &self.run {
            let target = self.practice.position(run.time(now));
            self.shown_position = if self.mode == Mode::Wait {
                let dt = f64::from(ctx.input(|i| i.stable_dt)).min(0.1);
                self.shown_position + (target - self.shown_position) * (dt * 12.0).min(1.0)
            } else {
                target
            };
        }
        self.show(ctx);
        if self.run.is_some() {
            ctx.request_repaint();
        } else if self.use_devices {
            // Keeps looking for newly connected keyboards.
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
}

impl eframe::App for MiditierenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_ui(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::PANEL.to_normalized_gamma_f32()
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, &self.saved);
    }
}

fn load_file(path: &Path) -> Result<Entry> {
    let title = path
        .file_stem()
        .map_or_else(|| "MIDI-Datei".into(), |s| s.to_string_lossy());
    let bytes =
        std::fs::read(path).with_context(|| format!("\"{title}\" lässt sich nicht öffnen"))?;
    let song = song::import_midi(&title, &bytes)
        .with_context(|| format!("\"{title}\" lässt sich nicht importieren"))?;
    Ok(Entry {
        category: None,
        path: Some(path.to_owned()),
        song,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lessons;
    use egui_kittest::Harness;

    fn app() -> MiditierenApp {
        MiditierenApp::without_devices(lessons::built_in().unwrap(), Saved::default())
    }

    fn tap(app: &mut MiditierenApp, pitch: u8) {
        let now = Instant::now();
        app.press(pitch, now);
        app.release(pitch, now);
    }

    #[test]
    fn wait_mode_runs_to_a_saved_result() {
        let mut app = app();
        app.start();
        for pitch in [60, 62, 63, 64, 65, 67] {
            tap(&mut app, pitch);
        }
        app.tick(Instant::now());
        assert!(app.run.is_none());
        let summary = app.summary.as_ref().unwrap();
        assert_eq!((summary.hits, summary.wrong), (5, 1));
        assert_eq!(app.saved.best.values().copied().collect::<Vec<_>>(), [83]);
    }

    #[test]
    fn tempo_mode_respects_latency_setting() {
        let mut app = app();
        app.mode = Mode::Tempo;
        app.saved.latency_ms = 40.0;
        app.start();
        let due = app.practice.time_of(0.0) + 0.040;
        let at = app.run.as_ref().unwrap().instant(due);
        app.press(60, at);
        let Some(Verdict::Timed(ms)) = app.verdict else {
            panic!("expected a timed note");
        };
        assert!(ms.abs() < 0.01, "{ms}");
    }

    #[test]
    fn wait_mode_starts_with_the_first_note() {
        let mut app = app();
        tap(&mut app, 60);
        assert!(app.run.is_some());
        assert_eq!(app.verdict, Some(Verdict::Correct));
    }

    #[test]
    fn broken_file_shows_a_notice_and_keeps_the_song() {
        let mut app = app();
        app.import(Path::new("does-not-exist.mid"));
        assert!(app.notice.is_some());
        assert_eq!(app.selected, Some(0));
    }

    fn harness(app: MiditierenApp) -> Harness<'static, MiditierenApp> {
        let mut harness = Harness::builder()
            .with_size([1280.0, 820.0])
            .build_state(|ctx, app: &mut MiditierenApp| app.update_ui(ctx), app);
        theme::apply(&harness.ctx);
        harness.run_steps(3);
        harness
    }

    #[test]
    fn space_and_pc_keys_drive_the_exercise() {
        let mut harness = harness(app());
        harness.input_mut().focused = true;
        harness.press_key(Key::Space);
        harness.run_steps(2);
        assert!(harness.state().run.is_some());
        harness.press_key(Key::A);
        harness.run_steps(2);
        assert_eq!(harness.state().verdict, Some(Verdict::Correct));
        assert!(harness.state().held.is_empty(), "key was released");
    }

    /// Writes pictures of the main states to `target/screens` for visual checks.
    /// Needs a graphics adapter: `cargo test screenshots -- --ignored`
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn screenshots() {
        let save = |name: &str, harness: &mut Harness<'static, MiditierenApp>| {
            harness.run_steps(3);
            let dir = Path::new("target/screens");
            std::fs::create_dir_all(dir).unwrap();
            let image = harness.render().unwrap();
            image.save(dir.join(format!("{name}.png"))).unwrap();
        };
        let mut h = harness(app());
        save("start", &mut h);

        h.state_mut().select(Some(8));
        h.state_mut().start();
        h.state_mut().press(48, Instant::now());
        h.state_mut().press(66, Instant::now());
        save("waiting", &mut h);

        let app = h.state_mut();
        app.select(Some(4));
        app.mode = Mode::Tempo;
        app.start();
        for (beat, pitch, off) in [
            (0.0, 60, 0.02),
            (1.0, 62, -0.09),
            (2.0, 64, 0.1),
            (3.0, 65, 0.0),
        ] {
            let time = app.practice.time_of(beat) + off;
            let at = app.run.as_ref().unwrap().instant(time);
            app.press(pitch, at);
            app.release(pitch, at);
        }
        app.finish();
        save("result", &mut h);

        let app = h.state_mut();
        app.select(None);
        for pitch in [60, 64, 67] {
            app.held.insert(pitch, true);
        }
        app.pc_held.insert(Key::A, 60);
        save("free", &mut h);
    }
}

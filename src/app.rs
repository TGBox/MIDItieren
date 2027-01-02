//! Application state: connects input, practice engine, sound and user interface.

mod pages;
#[cfg(test)]
mod tests;
mod view;

use crate::analysis::{Analysis, Outcome, Tolerance};
use crate::engrave::{self, PrintOptions};
use crate::history::History;
use crate::lessons::Category;
use crate::library::{self, LibraryFile, ScanResult};
use crate::midi_input::{InputEvent, KeyEvent, MidiKeyboard};
use crate::music::{Accidentals, Names, Notation};
use crate::practice::{Mode, Practice, Summary, Verdict};
use crate::reading::{ClefChoice, Level, Trainer};
use crate::recording::{Action, PlayContext, Recorder, Take};
use crate::rhythm::{self, Drum, Groove, Meter, Metronome, Subdivision};
use crate::scales::ScaleSetup;
use crate::song::{self, transposition_text, Hand, Song};
use crate::stage::KeyLabels;
use crate::synth::{Instrument, Synth, TimedTone, Tone};
use crate::theme;
use crate::timeline::Timeline;
use anyhow::{Context, Result};
use egui::Key;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Window title and name of the folder for settings.
pub const APP_NAME: &str = "MIDItieren";
/// Sounds are handed to the audio thread this far ahead.
const LOOKAHEAD_S: f64 = 0.15;
const START_DELAY: Duration = Duration::from_millis(250);
const METER_MARKS: usize = 16;
/// Sections with at least this result count as learned.
const MASTERED_PERCENT: u32 = 90;

/// Two rows of the PC keyboard laid out like piano keys, starting at C4.
/// Physical positions are used, so this also works on QWERTZ keyboards.
const PC_KEYS: [Key; 18] = [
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
    // Ö and Ä on German keyboards.
    Key::Semicolon,
    Key::Quote,
];
const PC_LOWEST: u8 = 60;
const PC_HIGHEST: u8 = PC_LOWEST + PC_KEYS.len() as u8 - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Lessons,
    Songs,
    Scales,
    Reading,
    Metronome,
    Record,
    History,
}

impl Page {
    const ALL: [Self; 7] = [
        Self::Lessons,
        Self::Songs,
        Self::Scales,
        Self::Reading,
        Self::Metronome,
        Self::Record,
        Self::History,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Lessons => "Lektionen",
            Self::Songs => "Lieder",
            Self::Scales => "Tonleitern",
            Self::Reading => "Noten lesen",
            Self::Metronome => "Metronom",
            Self::Record => "Spielen & Aufnehmen",
            Self::History => "Verlauf",
        }
    }

    /// Pages on which the metronome runs on its own.
    fn has_metronome(self) -> bool {
        matches!(self, Self::Metronome | Self::Record)
    }
}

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
    notation: Notation,
    instrument: Instrument,
    tempo_percent: u32,
    /// Subtracted from every key press before timing is judged.
    latency_ms: f64,
    volume: f32,
    /// Also play the built-in sound for keys pressed on the MIDI keyboard.
    midi_sound: bool,
    metronome: Metronome,
    /// Accompany exercises with the matching groove instead of clicks.
    use_groove: bool,
    practice_subdivision: Subdivision,
    /// Record every run that is played in time.
    auto_record: bool,
    tolerance: Tolerance,
    /// Show sheet music instead of falling notes.
    sheet_view: bool,
    sheet_names: bool,
    /// What exported sheet music shows besides the notes.
    print: PrintOptions,
    key_labels: KeyLabels,
    scale: ScaleSetup,
    clef: ClefChoice,
    level: Level,
    best: BTreeMap<String, u32>,
    /// Single files added to the song list.
    imported: Vec<PathBuf>,
    /// Folders whose MIDI files are listed by subfolder.
    folders: Vec<PathBuf>,
    /// Groups of the song list that differ from their default state.
    toggled_groups: BTreeSet<String>,
    /// How black keys are written in songs.
    accidentals: Accidentals,
    /// Semitones by title, or by path for files. Songs in their own key are not listed.
    transpositions: BTreeMap<String, i32>,
    /// Voices chosen by the user for imported files.
    voices: BTreeMap<PathBuf, Vec<usize>>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            notation: Notation::default(),
            instrument: Instrument::default(),
            tempo_percent: 70,
            latency_ms: 0.0,
            volume: 0.6,
            midi_sound: false,
            metronome: Metronome::default(),
            use_groove: false,
            practice_subdivision: Subdivision::None,
            auto_record: false,
            tolerance: Tolerance::default(),
            sheet_view: false,
            sheet_names: true,
            print: PrintOptions::default(),
            key_labels: KeyLabels::default(),
            scale: ScaleSetup::default(),
            clef: ClefChoice::default(),
            level: Level::default(),
            best: BTreeMap::new(),
            imported: Vec::new(),
            folders: Vec::new(),
            toggled_groups: BTreeSet::new(),
            accidentals: Accidentals::default(),
            transpositions: BTreeMap::new(),
            voices: BTreeMap::new(),
        }
    }
}

struct Entry {
    /// None for pieces made from recordings.
    category: Option<Category>,
    song: Arc<Song>,
}

impl Entry {
    fn is_lesson(&self) -> bool {
        self.category
            .is_some_and(|c| Category::LESSONS.contains(&c))
    }
}

/// An opened file of the song list.
struct OpenFile {
    path: PathBuf,
    song: Arc<Song>,
}

/// A piece in the library, by index into `entries` or `files`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Entry(usize),
    File(usize),
}

/// A scheduled bar, used to judge free playing and to show the beat.
#[derive(Clone, Copy)]
struct Bar {
    index: u32,
    start: f64,
    seconds_per_quarter: f64,
}

/// Clock of a running exercise or metronome.
struct Run {
    started: Instant,
    next_bar: u32,
    /// Start of the next bar of the free metronome.
    next_bar_time: f64,
    bars: VecDeque<Bar>,
    drums: VecDeque<(f64, Drum)>,
    next_note: usize,
}

impl Run {
    fn new() -> Self {
        Self {
            started: Instant::now() + START_DELAY,
            next_bar: 0,
            next_bar_time: 0.0,
            bars: VecDeque::new(),
            drums: VecDeque::new(),
            next_note: 0,
        }
    }

    fn time(&self, at: Instant) -> f64 {
        signed_seconds(self.started, at)
    }

    fn instant(&self, time: f64) -> Instant {
        self.started + Duration::from_secs_f64(time.max(0.0))
    }

    /// Bar that sounds at a time; the first bar also covers the moments before it.
    fn bar_at(&self, time: f64) -> Option<Bar> {
        let current = self.bars.iter().rev().find(|b| b.start <= time);
        current.or(self.bars.front()).copied()
    }
}

fn signed_seconds(from: Instant, to: Instant) -> f64 {
    if to >= from {
        to.duration_since(from).as_secs_f64()
    } else {
        -from.duration_since(to).as_secs_f64()
    }
}

/// Plays back a recording.
struct Player {
    take: usize,
    tones: Vec<TimedTone>,
    started: Instant,
    next: usize,
}

pub struct MiditierenApp {
    saved: Saved,
    page: Page,
    entries: Vec<Entry>,
    /// Indices into `entries` for the two library pages.
    lesson: usize,
    piece: usize,
    /// Files from the user's folders, sorted by group and title.
    files: Vec<LibraryFile>,
    /// Shown on the song page instead of `piece`.
    open_file: Option<OpenFile>,
    /// The current song of the song page, transposed or respelled.
    variant: Option<Arc<Song>>,
    /// Receives the files while the folders are being read.
    scan: Option<Receiver<ScanResult>>,
    search: String,
    scale_song: Arc<Song>,
    /// Section of the current song, None for the whole song.
    section: Option<usize>,
    /// Start of the section the user chose, if the selected voices pause there.
    paused_section: Option<f64>,
    hands: HandFilter,
    mode: Mode,
    sheet: bool,
    practice: Practice,
    run: Option<Run>,
    summary: Option<Summary>,
    verdict: Option<Verdict>,
    offsets: VecDeque<f64>,
    trainer: Trainer,
    taps: Vec<Instant>,
    recorder: Option<Recorder>,
    /// The recording was started by a run and ends with it.
    auto_recording: bool,
    /// Name of the take whose timing analysis is open.
    analysed: Option<String>,
    history: History,
    /// Exercise shown on the history page, None for the latest one.
    history_exercise: Option<String>,
    /// Session whose notes are shown on the history page.
    history_session: Option<i64>,
    takes: Vec<Take>,
    take_count: u32,
    player: Option<Player>,
    /// Receives the result of a running file export: the name of the take or sheet music.
    export: Option<Receiver<Result<String, String>>>,
    /// Held keys and whether they were correct.
    held: BTreeMap<u8, bool>,
    pedal: bool,
    pc_held: BTreeMap<Key, u8>,
    mouse_key: Option<u8>,
    shown_position: f64,
    header_height: f32,
    keyboard: MidiKeyboard,
    use_devices: bool,
    synth: Option<Synth>,
    /// Message in the status bar and whether it reports a problem.
    notice: Option<(String, bool)>,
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
        if let Some(folder) = eframe::storage_dir(APP_NAME) {
            match History::load(folder.join("analysen.jsonl")) {
                Ok(history) => app.history = history,
                Err(error) => app.warn(format!("{error:#}")),
            }
        }
        match Synth::new() {
            Ok(synth) => {
                synth.set_volume(app.saved.volume);
                synth.set_instrument(app.saved.instrument);
                app.synth = Some(synth);
            }
            Err(error) => app.warn(format!("Kein Ton verfügbar: {error:#}")),
        }
        app
    }

    fn without_devices(songs: Vec<(Category, Song)>, saved: Saved) -> Self {
        let entries: Vec<Entry> = songs
            .into_iter()
            .map(|(category, song)| Entry {
                category: Some(category),
                song: Arc::new(song),
            })
            .collect();
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        let mut app = Self {
            page: Page::Lessons,
            lesson: entries.iter().position(Entry::is_lesson).unwrap_or(0),
            piece: entries.iter().position(|e| !e.is_lesson()).unwrap_or(0),
            entries,
            files: Vec::new(),
            open_file: None,
            variant: None,
            scan: None,
            search: String::new(),
            scale_song: Arc::new(saved.scale.song()),
            section: Some(0),
            paused_section: None,
            hands: HandFilter::Both,
            mode: Mode::Wait,
            sheet: false,
            practice: Practice::new(
                Mode::Wait,
                Vec::new(),
                (0.0, 0.0),
                Timeline::steady(Meter::FOUR_FOUR, 60.0),
                1.0,
            ),
            run: None,
            summary: None,
            verdict: None,
            offsets: VecDeque::new(),
            trainer: Trainer::new(saved.clef, saved.level, seed),
            taps: Vec::new(),
            recorder: None,
            auto_recording: false,
            analysed: None,
            history: History::default(),
            history_exercise: None,
            history_session: None,
            takes: Vec::new(),
            take_count: 0,
            player: None,
            export: None,
            held: BTreeMap::new(),
            pedal: false,
            pc_held: BTreeMap::new(),
            mouse_key: None,
            shown_position: 0.0,
            header_height: 0.0,
            keyboard: MidiKeyboard::default(),
            use_devices: false,
            synth: None,
            notice: None,
            saved,
        };
        app.open_song();
        app.read_folders();
        app
    }

    fn warn(&mut self, text: String) {
        self.notice = Some((text, true));
    }

    fn inform(&mut self, text: String) {
        self.notice = Some((text, false));
    }

    /// Song on the current page as it is played and shown, None on pages without exercises.
    fn song(&self) -> Option<&Arc<Song>> {
        let variant = self.variant.as_ref().filter(|_| self.page == Page::Songs);
        variant.or_else(|| self.original_song())
    }

    /// Song on the current page in its own key.
    fn original_song(&self) -> Option<&Arc<Song>> {
        let index = match self.page {
            Page::Lessons => self.lesson,
            Page::Songs => match &self.open_file {
                Some(file) => return Some(&file.song),
                None => self.piece,
            },
            Page::Scales => return Some(&self.scale_song),
            Page::Reading | Page::Metronome | Page::Record | Page::History => return None,
        };
        self.entries.get(index).map(|entry| &entry.song)
    }

    /// Note names in the user's notation, spelled for the current song.
    fn names(&self) -> Names {
        Names {
            notation: self.saved.notation,
            fifths: self.song().map_or(0, |s| s.spelling),
        }
    }

    fn open_page(&mut self, page: Page) {
        self.page = page;
        self.open_song();
    }

    /// Opens a library entry on its page.
    fn select(&mut self, index: usize) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        if entry.is_lesson() {
            self.page = Page::Lessons;
            self.lesson = index;
        } else {
            self.page = Page::Songs;
            self.piece = index;
            self.open_file = None;
        }
        self.open_song();
    }

    /// Key of the current song in the list of transpositions.
    fn transposition_key(&self) -> Option<String> {
        if self.page != Page::Songs {
            return None;
        }
        match &self.open_file {
            Some(file) => Some(file.path.display().to_string()),
            None => self.original_song().map(|s| s.title.clone()),
        }
    }

    fn transposition(&self) -> i32 {
        let key = self.transposition_key();
        let known = key.and_then(|k| self.saved.transpositions.get(&k));
        known.copied().unwrap_or(0)
    }

    fn transpose(&mut self, semitones: i32) {
        let Some(key) = self.transposition_key() else {
            return;
        };
        if semitones == 0 {
            self.saved.transpositions.remove(&key);
        } else {
            self.saved.transpositions.insert(key, semitones);
        }
        self.update_variant();
        self.reset();
    }

    fn choose_accidentals(&mut self, accidentals: Accidentals) {
        self.saved.accidentals = accidentals;
        self.update_variant();
        self.reset();
    }

    /// Lessons explain certain keys, so only songs are changed.
    fn update_variant(&mut self) {
        let (semitones, accidentals) = (self.transposition(), self.saved.accidentals);
        let is_changed = semitones != 0 || accidentals != Accidentals::Key;
        let song = self.original_song();
        let song = song.filter(|_| is_changed && self.page == Page::Songs);
        self.variant = song.map(|s| Arc::new(s.variant(semitones, accidentals)));
    }

    fn open_song(&mut self) {
        self.update_variant();
        // Beginners start with the first section instead of the whole song.
        self.section = Some(0);
        self.paused_section = None;
        self.hands = HandFilter::Both;
        self.sheet = self.saved.sheet_view || self.song().is_some_and(|s| s.prefers_sheet);
        self.reset();
    }

    fn update_scale(&mut self) {
        self.scale_song = Arc::new(self.saved.scale.song());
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
        let speed = f64::from(self.saved.tempo_percent) / 100.0;
        let timeline = song.timeline.clone();
        self.practice = Practice::new(self.mode, notes, (start, end), timeline, speed);
        // While waiting, the first note is next even if the passage starts with a rest.
        self.shown_position = match self.mode {
            Mode::Wait => self.practice.position(0.0),
            Mode::Tempo | Mode::Listen => start,
        };
    }

    fn start(&mut self) {
        self.reset();
        if self.saved.auto_record && self.is_timed() && self.recorder.is_none() {
            self.recorder = Some(Recorder::new(self.pedal));
            self.auto_recording = true;
        }
        self.run = Some(Run::new());
    }

    /// True if playing is measured against the beat on this page.
    fn is_timed(&self) -> bool {
        self.page.has_metronome() || (self.song().is_some() && self.mode == Mode::Tempo)
    }

    /// Describes what is being played, for the analysis of a recording.
    fn run_context(&self) -> PlayContext {
        let Some(song) = self.song() else {
            let metronome = &self.saved.metronome;
            let meter = metronome.meter().label();
            return PlayContext {
                exercise: format!("Metronom, {meter}"),
                tempo: format!("{} Viertel pro Minute", metronome.bpm),
                spelling: 0,
            };
        };
        let part = self.section.and_then(|i| song.sections.get(i));
        let part = part.map_or("Ganzes Stück", |s| s.name.as_str());
        let mut exercise = format!("{}, {part}", song.title);
        if let HandFilter::Only(_) = self.hands {
            exercise.push_str(&format!(", {}", self.hands.label()));
        }
        if song.transposed != 0 {
            exercise.push_str(&format!(", {}", transposition_text(song.transposed)));
        }
        PlayContext {
            exercise,
            tempo: format!("{} % Tempo", self.saved.tempo_percent),
            spelling: song.spelling,
        }
    }

    /// Stops exercises, the metronome and playback. A manual recording continues.
    fn stop(&mut self) {
        if self.auto_recording {
            self.finish_recording();
        }
        self.run = None;
        self.player = None;
        if let Some(synth) = &self.synth {
            synth.silence();
        }
    }

    fn toggle(&mut self) {
        if matches!(self.page, Page::Reading | Page::History) {
            return;
        }
        if self.run.is_some() {
            self.stop();
        } else {
            self.start();
        }
    }

    /// Title used for saved results.
    fn score_title(&self) -> Option<String> {
        let song = self.song()?;
        let title = &song.title;
        Some(if song.transposed != 0 {
            // Another key is another exercise.
            format!("{title} ({:+})", song.transposed)
        } else if self.page == Page::Scales {
            let scale = self.saved.scale;
            format!("{title} {:?} {}", scale.pattern, scale.octaves)
        } else {
            title.clone()
        })
    }

    /// Key for the best result of the current selection.
    fn score_key(&self) -> Option<String> {
        let part = match self.section {
            Some(index) => self.song()?.sections.get(index)?.name.as_str(),
            None => "Ganzes Stück",
        };
        let mode = match self.mode {
            Mode::Wait => "Warten",
            Mode::Tempo => "Im Takt",
            Mode::Listen => return None,
        };
        let title = self.score_title()?;
        Some(format!(
            "{title} | {part} | {} | {mode}",
            self.hands.label()
        ))
    }

    /// Number of sections played well for a title whose sections are not loaded.
    fn mastered_sections(&self, title: &str) -> usize {
        let prefix = format!("{title} | ");
        let parts: BTreeSet<&str> = self
            .saved
            .best
            .range(prefix.clone()..)
            .take_while(|(key, _)| key.starts_with(&prefix))
            .filter(|(_, percent)| **percent >= MASTERED_PERCENT)
            .filter_map(|(key, _)| key[prefix.len()..].split(" | ").next())
            .collect();
        parts.len()
    }

    /// Number of sections of a song that were played well, in any mode.
    fn mastered(&self, song: &Song) -> usize {
        song.sections
            .iter()
            .filter(|section| {
                let prefix = format!("{} | {} |", song.title, section.name);
                self.saved
                    .best
                    .range(prefix.clone()..)
                    .take_while(|(key, _)| key.starts_with(&prefix))
                    .any(|(_, percent)| *percent >= MASTERED_PERCENT)
            })
            .count()
    }

    fn handle_key(&mut self, event: KeyEvent, audible: bool) {
        let KeyEvent {
            pitch,
            velocity,
            at,
        } = event;
        if let Some(recorder) = &mut self.recorder {
            let action = if velocity == 0 {
                Action::Release { pitch }
            } else {
                Action::Press { pitch, velocity }
            };
            recorder.push(action, at);
        }
        let synth = self.synth.as_ref().filter(|_| audible);
        if velocity == 0 {
            self.held.remove(&pitch);
            if let Some(synth) = synth {
                synth.release(pitch);
            }
            return;
        }
        if let Some(synth) = synth {
            let tone = Tone {
                pitch,
                velocity,
                duration: None,
            };
            synth.play(tone, at);
        }
        let good = self.judge(pitch, at);
        self.held.insert(pitch, good);
    }

    /// Judges a pressed key for the current page, returns false for mistakes.
    fn judge(&mut self, pitch: u8, at: Instant) -> bool {
        let names = self.names();
        if self.page == Page::Reading {
            return self.trainer.answer(pitch, names, at);
        }
        let has_song = self.song().is_some();
        if has_song && self.mode == Mode::Wait && self.run.is_none() && self.summary.is_none() {
            // Nothing is timed here, so playing the first note is enough to begin.
            self.run = Some(Run::new());
        }
        let Some(run) = &self.run else {
            return true;
        };
        let time = run.time(at) - self.saved.latency_ms / 1000.0;
        let verdict = if has_song {
            self.practice.note_on(pitch, time)
        } else {
            run.bar_at(time).map(|bar| {
                let position = (time - bar.start) / bar.seconds_per_quarter;
                let offset = rhythm::grid_offset(position, self.saved.metronome.subdivision);
                Verdict::Timed(offset * bar.seconds_per_quarter * 1000.0)
            })
        };
        let Some(verdict) = verdict else {
            return true;
        };
        if let Verdict::Timed(ms) = verdict {
            if self.offsets.len() == METER_MARKS {
                self.offsets.pop_front();
            }
            self.offsets.push_back(ms);
        }
        let outcome = match verdict {
            Verdict::Timed(ms) => Some(Outcome::Timed(ms)),
            Verdict::Wrong { expected, .. } if self.is_timed() => Some(Outcome::Wrong(expected)),
            Verdict::Correct | Verdict::Wrong { .. } => None,
        };
        if let Some(outcome) = outcome {
            self.log_outcome(at, pitch, outcome);
        }
        let good = verdict.is_good();
        self.verdict = Some(verdict);
        good
    }

    fn log_outcome(&mut self, at: Instant, pitch: u8, outcome: Outcome) {
        if self.recorder.is_none() {
            return;
        }
        let context = self.run_context();
        if let Some(recorder) = &mut self.recorder {
            recorder.judge(at, pitch, outcome, context);
        }
    }

    fn handle_pedal(&mut self, down: bool, at: Instant) {
        self.pedal = down;
        if let Some(recorder) = &mut self.recorder {
            recorder.push(Action::Pedal(down), at);
        }
        if let Some(synth) = self.synth.as_ref().filter(|_| self.saved.midi_sound) {
            synth.pedal(down);
        }
    }

    /// Advances running exercises and playback and schedules upcoming sounds.
    fn tick(&mut self, now: Instant) {
        self.tick_player(now);
        let Some(mut run) = self.run.take() else {
            return;
        };
        let time = run.time(now);
        let horizon = time + LOOKAHEAD_S;
        let has_song = self.song().is_some();
        if has_song {
            self.schedule_exercise(&mut run, horizon);
        } else {
            self.schedule_metronome(&mut run, horizon);
        }
        while let Some((at, drum)) = run.drums.front().copied().filter(|(t, _)| *t <= horizon) {
            if let Some(synth) = &self.synth {
                synth.drum(drum, run.instant(at));
            }
            run.drums.pop_front();
        }
        self.run = Some(run);

        if has_song {
            let latency = self.saved.latency_ms / 1000.0;
            let judged = time - latency;
            for (pitch, due) in self.practice.advance(judged) {
                let at = self.run.as_ref().map(|run| run.instant(due + latency));
                self.log_outcome(at.unwrap_or(now), pitch, Outcome::Missed);
            }
            if self.practice.is_finished(judged) {
                self.finish();
            }
        }
    }

    fn schedule_metronome(&self, run: &mut Run, horizon: f64) {
        let metronome = &self.saved.metronome;
        while run.next_bar_time <= horizon {
            let index = run.next_bar;
            let start = run.next_bar_time;
            let seconds_per_quarter = 60.0 / f64::from(metronome.bpm_in_bar(index));
            let hits = metronome.hits(index).into_iter();
            run.drums
                .extend(hits.map(|h| (start + h.offset * seconds_per_quarter, h.drum)));
            run.bars.push_back(Bar {
                index,
                start,
                seconds_per_quarter,
            });
            if run.bars.len() > 4 {
                run.bars.pop_front();
            }
            run.next_bar += 1;
            run.next_bar_time += metronome.meter().bar_len() * seconds_per_quarter;
        }
    }

    fn schedule_exercise(&self, run: &mut Run, horizon: f64) {
        match self.mode {
            Mode::Wait => {}
            Mode::Tempo => {
                let Some(song) = self.song() else {
                    return;
                };
                let groove = song.groove;
                while let Some(bar) = self
                    .practice
                    .bar(run.next_bar)
                    .filter(|bar| self.practice.time_of(bar.start) <= horizon)
                {
                    // The count-in is always a plain click.
                    let hits = if run.next_bar == 0 {
                        rhythm::bar_hits(bar.meter, Groove::Click, Subdivision::None)
                    } else {
                        let groove = if self.saved.use_groove {
                            groove
                        } else {
                            Groove::Click
                        };
                        rhythm::bar_hits(bar.meter, groove, self.saved.practice_subdivision)
                    };
                    let hits = hits.into_iter().map(|h| (bar.start + h.offset, h.drum));
                    // A bar may be cut short by a new meter.
                    let hits = hits.filter(|(beat, _)| *beat < bar.end - 1e-6);
                    run.drums
                        .extend(hits.map(|(beat, drum)| (self.practice.time_of(beat), drum)));
                    run.next_bar += 1;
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
                        // The melody stands out from the accompaniment.
                        let velocity = if note.hand == Hand::Right { 96 } else { 70 };
                        let tone = Tone {
                            pitch: note.pitch,
                            velocity,
                            duration: Some(Duration::from_secs_f64((length * 0.92).max(0.05))),
                        };
                        synth.play(tone, run.instant(begin));
                    }
                    run.next_note += 1;
                }
            }
        }
    }

    fn tick_player(&mut self, now: Instant) {
        let Some(player) = &mut self.player else {
            return;
        };
        let time = signed_seconds(player.started, now);
        while let Some(tone) = player
            .tones
            .get(player.next)
            .filter(|t| t.start <= time + LOOKAHEAD_S)
        {
            if let Some(synth) = &self.synth {
                let at = player.started + Duration::from_secs_f64(tone.start);
                let duration = Some(Duration::from_secs_f64(tone.length));
                let (pitch, velocity) = (tone.pitch, tone.velocity);
                synth.play(
                    Tone {
                        pitch,
                        velocity,
                        duration,
                    },
                    at,
                );
            }
            player.next += 1;
        }
        let end = player.tones.iter().map(|t| t.start + t.length);
        if time > end.fold(0.0, f64::max) {
            self.player = None;
        }
    }

    fn finish(&mut self) {
        self.run = None;
        if self.auto_recording {
            self.finish_recording();
        }
        self.shown_position = self.practice.start_beat;
        let Some(key) = self.score_key() else {
            return;
        };
        let summary = self.practice.summary();
        let best = self.saved.best.entry(key).or_default();
        *best = (*best).max(summary.percent());
        self.summary = Some(summary);
    }

    fn toggle_recording(&mut self) {
        if self.recorder.is_some() {
            self.finish_recording();
        } else {
            self.player = None;
            self.recorder = Some(Recorder::new(self.pedal));
        }
    }

    fn finish_recording(&mut self) {
        let automatic = std::mem::take(&mut self.auto_recording);
        let Some(recorder) = self.recorder.take() else {
            return;
        };
        let name = format!("Aufnahme {}", self.take_count + 1);
        match recorder.finish(name.clone(), Instant::now()) {
            Some(take) => {
                let kept = take.analysis.clone().map_or(Ok(()), |a| self.keep(a));
                self.take_count += 1;
                self.takes.push(take);
                let page = Page::Record.label();
                match kept {
                    Ok(()) => self.inform(format!("{name} liegt unter \"{page}\" bereit.")),
                    Err(error) => self.warn(format!("{error:#}")),
                }
            }
            // Stopping a run without playing needs no message.
            None if automatic => {}
            None => self.inform("Nichts aufgenommen, es wurde keine Taste gespielt.".to_owned()),
        }
    }

    /// Adds an analysis to the history.
    fn keep(&mut self, analysis: Analysis) -> Result<()> {
        /// Runs that were stopped right away say nothing about progress.
        const MIN_NOTES: usize = 5;
        if analysis.marks.len() < MIN_NOTES {
            return Ok(());
        }
        self.history_exercise = Some(analysis.exercise.clone());
        self.history_session = None;
        self.history.add(analysis, chrono::Local::now())
    }

    /// Exercise whose progress is shown.
    fn shown_exercise(&self) -> Option<String> {
        let chosen = self.history_exercise.as_ref();
        let chosen = chosen.filter(|e| self.history.of(e).next().is_some());
        chosen.cloned().or_else(|| {
            let exercises = self.history.exercises();
            exercises.first().map(|a| a.exercise.clone())
        })
    }

    /// Analysis whose notes are shown on the current page.
    fn shown_analysis(&self) -> Option<&Analysis> {
        match self.page {
            Page::Record => self.analysed_take()?.1.analysis.as_ref(),
            Page::History => Some(&self.history.get(self.history_session?)?.analysis),
            _ => None,
        }
    }

    fn play_take(&mut self, index: usize) {
        self.stop();
        if let Some(take) = self.takes.get(index) {
            self.player = Some(Player {
                take: index,
                tones: take.tones(),
                started: Instant::now() + Duration::from_millis(100),
                next: 0,
            });
        }
    }

    /// Opens the timing analysis of a take.
    fn open_analysis(&mut self, name: String) {
        self.open_page(Page::Record);
        self.analysed = Some(name);
    }

    fn analysed_take(&self) -> Option<(usize, &Take)> {
        let name = self.analysed.as_ref()?;
        self.takes.iter().enumerate().find(|(_, t)| t.name == *name)
    }

    fn take_as_midi(&self, take: &Take) -> Result<Vec<u8>> {
        take.to_midi(self.saved.metronome.bpm, self.saved.instrument)
    }

    /// Writes a take to a MIDI or WAV file, chosen by `as_wav`.
    fn export_take(&mut self, index: usize, path: PathBuf, as_wav: bool) {
        let Some(take) = self.takes.get(index) else {
            return;
        };
        let take = take.clone();
        let (bpm, instrument) = (self.saved.metronome.bpm, self.saved.instrument);
        self.export_file(take.name.clone(), path, move || {
            if as_wav {
                take.to_wav(instrument)
            } else {
                take.to_midi(bpm, instrument)
            }
        });
    }

    /// Writes the whole current song as sheet music.
    fn export_sheet(&mut self, path: PathBuf) {
        let Some(song) = self.song().cloned() else {
            return;
        };
        let (names, options) = (self.names(), self.saved.print);
        let label = format!("Das Notenblatt \"{}\"", names.text(&song.title));
        self.export_file(label, path, move || {
            engrave::sheet_pdf(&song, names, options)
        });
    }

    /// Creates and writes a file while the window stays responsive.
    fn export_file(
        &mut self,
        name: String,
        path: PathBuf,
        create: impl FnOnce() -> Result<Vec<u8>> + Send + 'static,
    ) {
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let result = create()
                .and_then(|bytes| {
                    let shown = path.display();
                    std::fs::write(&path, bytes)
                        .with_context(|| format!("{shown} lässt sich nicht schreiben"))
                })
                .map(|()| name)
                .map_err(|error| format!("{error:#}"));
            // The receiver is gone if the app was closed meanwhile.
            let _ = sender.send(result);
        });
        self.export = Some(receiver);
    }

    fn poll_export(&mut self) {
        let Some(receiver) = &self.export else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(name)) => {
                if let Some(take) = self.takes.iter_mut().find(|t| t.name == name) {
                    take.saved = true;
                }
                self.inform(format!("{name} wurde gespeichert."));
            }
            Ok(Err(error)) => self.warn(error),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.warn("Das Speichern ist fehlgeschlagen.".to_owned());
            }
        }
        self.export = None;
    }

    /// Opens a take as a practice piece.
    fn practise_take(&mut self, index: usize) {
        let Some(take) = self.takes.get(index) else {
            return;
        };
        let song = self
            .take_as_midi(take)
            .and_then(|bytes| song::import_midi(&take.name, &bytes, None));
        match song {
            Ok(song) => {
                self.entries.push(Entry {
                    category: None,
                    song: Arc::new(song),
                });
                self.select(self.entries.len() - 1);
            }
            Err(error) => self.warn(format!("{error:#}")),
        }
    }

    /// Adds dropped or chosen files and folders and opens the last file.
    fn import(&mut self, paths: &[PathBuf]) {
        let (folders, files): (Vec<&PathBuf>, Vec<&PathBuf>) =
            paths.iter().partition(|p| p.is_dir());
        for path in &files {
            let known = self.files.iter().any(|f| f.path == **path);
            if !known {
                self.saved.imported.push((*path).clone());
                self.files.push(LibraryFile::single(path));
            }
        }
        library::sort(&mut self.files);
        if let Some(path) = files.last() {
            if !self.open_path(path) {
                // A broken file is not worth keeping.
                self.forget_file(path);
            }
        }
        if !folders.is_empty() {
            for folder in folders {
                self.add_folder(folder);
            }
            self.page = Page::Songs;
            self.open_song();
            self.read_folders();
        }
    }

    fn add_folder(&mut self, folder: &Path) {
        let folders = &mut self.saved.folders;
        if folders.iter().any(|known| folder.starts_with(known)) {
            return;
        }
        // A parent folder replaces the subfolders it contains.
        folders.retain(|known| !known.starts_with(folder));
        folders.push(folder.to_owned());
    }

    /// Lists the files of all chosen folders in the background.
    fn read_folders(&mut self) {
        let (folders, singles) = (self.saved.folders.clone(), self.saved.imported.clone());
        if folders.is_empty() {
            // Nothing to search, so there is no need for a thread.
            self.files = library::scan_all(&[], &singles).files;
            return;
        }
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            // The receiver is gone if another scan was started meanwhile.
            let _ = sender.send(library::scan_all(&folders, &singles));
        });
        self.scan = Some(receiver);
    }

    fn poll_scan(&mut self) {
        let Some(receiver) = &self.scan else {
            return;
        };
        match receiver.try_recv() {
            Ok(result) => {
                self.files = result.files;
                if let Some(problem) = result.problems.into_iter().next() {
                    self.warn(problem);
                } else if self.files.is_empty() {
                    self.warn("In dem Ordner sind keine MIDI-Dateien.".to_owned());
                }
            }
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                self.warn("Die Ordner ließen sich nicht lesen.".to_owned());
            }
        }
        self.scan = None;
    }

    fn open_piece(&mut self, piece: Piece) {
        match piece {
            Piece::Entry(index) => self.select(index),
            Piece::File(index) => {
                if let Some(path) = self.files.get(index).map(|f| f.path.clone()) {
                    self.open_path(&path);
                }
            }
        }
    }

    /// Opens a MIDI file, returns false and keeps the current piece if that fails.
    fn open_path(&mut self, path: &Path) -> bool {
        let choice = self.saved.voices.get(path).map(Vec::as_slice);
        match load_file(path, choice) {
            Ok(song) => {
                self.notice = None;
                self.open_file = Some(OpenFile {
                    path: path.to_owned(),
                    song: Arc::new(song),
                });
                self.page = Page::Songs;
                self.open_song();
                true
            }
            Err(error) => {
                self.warn(format!("{error:#}"));
                false
            }
        }
    }

    /// Plays other voices of the opened file.
    fn choose_voices(&mut self, choice: Vec<usize>) {
        let Some(path) = self.open_file.as_ref().map(|f| f.path.clone()) else {
            return;
        };
        self.saved.voices.insert(path.clone(), choice);
        let chosen = self.section.and_then(|i| self.song()?.sections.get(i));
        let chosen = self.paused_section.or(chosen.map(|s| s.start));
        let (hands, sheet) = (self.hands, self.sheet);
        if !self.open_path(&path) {
            return;
        }
        // Only the voices change, everything else stays as the user set it.
        self.sheet = sheet;
        self.section = None;
        if let (Some(start), Some(song)) = (chosen, self.song()) {
            // Sections without notes are left out, so the numbering may differ.
            let same = |s: &song::Section| (s.start - start).abs() < 1e-6;
            let found = song.sections.iter().position(same);
            let before = song.sections.iter().rposition(|s| s.start < start);
            self.paused_section = found.is_none().then_some(start);
            self.section = Some(found.or(before).unwrap_or(0));
        }
        if let HandFilter::Only(hand) = hands {
            if self.song().is_some_and(|s| s.has_hand(hand)) {
                self.hands = hands;
            }
        }
        self.reset();
    }

    /// Changes the practised part of the song, None selects all of it.
    fn choose_section(&mut self, section: Option<usize>) {
        self.section = section;
        self.paused_section = None;
        self.reset();
    }

    /// Removes a single file from the list. The file itself is kept.
    fn forget_file(&mut self, path: &Path) {
        self.saved.imported.retain(|p| p != path);
        self.saved.voices.remove(path);
        let key = path.display().to_string();
        self.saved.transpositions.remove(&key);
        self.files.retain(|f| f.root.is_some() || f.path != path);
        self.close_file(|open| open == path);
    }

    /// Removes a folder from the list. Its files are kept.
    fn forget_folder(&mut self, root: &Path) {
        self.saved.folders.retain(|f| f != root);
        self.saved.voices.retain(|path, _| !path.starts_with(root));
        let transpositions = &mut self.saved.transpositions;
        transpositions.retain(|path, _| !Path::new(path).starts_with(root));
        self.files.retain(|f| f.root.as_deref() != Some(root));
        self.close_file(|open| open.starts_with(root));
        self.read_folders();
    }

    fn close_file(&mut self, matches: impl Fn(&Path) -> bool) {
        if self.open_file.as_ref().is_some_and(|f| matches(&f.path)) {
            self.open_file = None;
            self.open_song();
        }
    }

    /// Removes a piece made from a recording.
    fn remove_entry(&mut self, index: usize) {
        // These pieces follow all built-in entries, so lesson indices stay valid.
        self.entries.remove(index);
        self.piece = self
            .entries
            .iter()
            .position(|e| !e.is_lesson())
            .unwrap_or(0);
        self.open_song();
    }

    fn tap_tempo(&mut self, now: Instant) {
        const MAX_GAP: Duration = Duration::from_secs(2);
        if self.taps.last().is_some_and(|last| now - *last > MAX_GAP) {
            self.taps.clear();
        }
        self.taps.push(now);
        if self.taps.len() > 6 {
            self.taps.remove(0);
        }
        if let [first, .., last] = self.taps[..] {
            let gaps = (self.taps.len() - 1) as f64;
            let seconds = last.duration_since(first).as_secs_f64().max(0.01);
            let bpm = (60.0 * gaps / seconds).round() as u32;
            let (low, high) = (*Metronome::BPM.start(), *Metronome::BPM.end());
            self.saved.metronome.bpm = bpm.clamp(low, high);
        }
    }

    fn collect_input(&mut self, ctx: &egui::Context) {
        if self.use_devices {
            let wake = ctx.clone();
            self.keyboard.rescan(move || wake.request_repaint());
        }
        for event in self.keyboard.drain() {
            match event {
                InputEvent::Key(key) => self.handle_key(key, self.saved.midi_sound),
                InputEvent::Pedal { down, at } => self.handle_pedal(down, at),
            }
        }
        if self.keyboard.connected().is_none() && self.pc_held.is_empty() {
            // An unplugged keyboard never sends its releases.
            let mouse = self.mouse_key;
            self.held.retain(|pitch, _| Some(*pitch) == mouse);
        }
        self.collect_pc_keys(ctx);

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|f| f.path).collect();
        if !paths.is_empty() {
            self.import(&paths);
        }
    }

    /// True if only the PC keyboard is available and it lacks keys for the exercise.
    fn exceeds_pc_keys(&self) -> bool {
        let is_missing = |pitch: u8| !(PC_LOWEST..=PC_HIGHEST).contains(&pitch);
        if self.keyboard.connected().is_some() {
            return false;
        }
        if self.page == Page::Reading {
            let pitch = self.trainer.question().note.pitch();
            return pitch.is_some_and(is_missing);
        }
        let targets = &self.practice.targets;
        self.song().is_some()
            && self.mode != Mode::Listen
            && targets.iter().any(|t| is_missing(t.note.pitch))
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
                let Some(pitch) = (PC_LOWEST..)
                    .zip(PC_KEYS)
                    .find(|(_, k)| *k == key)
                    .map(|(p, _)| p)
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
        self.poll_export();
        self.poll_scan();
        let now = Instant::now();
        self.tick(now);
        if let Some(run) = self.run.as_ref().filter(|_| self.song().is_some()) {
            let target = self.practice.position(run.time(now));
            self.shown_position = if self.mode == Mode::Wait {
                let dt = f64::from(ctx.input(|i| i.stable_dt)).min(0.1);
                self.shown_position + (target - self.shown_position) * (dt * 12.0).min(1.0)
            } else {
                target
            };
        }
        self.show(ctx);
        if self.run.is_some() || self.player.is_some() {
            ctx.request_repaint();
        } else if self.recorder.is_some() || self.export.is_some() || self.scan.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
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

fn load_file(path: &Path, voices: Option<&[usize]>) -> Result<Song> {
    /// Real MIDI files are far smaller; anything larger is something else.
    const MAX_BYTES: u64 = 32 * 1024 * 1024;
    let title = library::title_of(path);
    let open = || format!("\"{title}\" lässt sich nicht öffnen");
    let size = std::fs::metadata(path).with_context(open)?.len();
    anyhow::ensure!(
        size <= MAX_BYTES,
        "\"{title}\" ist zu groß für eine MIDI-Datei"
    );
    let bytes = std::fs::read(path).with_context(open)?;
    song::import_midi(&title, &bytes, voices)
        .with_context(|| format!("\"{title}\" lässt sich nicht importieren"))
}

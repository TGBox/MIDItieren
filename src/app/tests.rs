use super::*;
use crate::lessons;
use egui_kittest::Harness;

fn app() -> MiditierenApp {
    MiditierenApp::without_devices(lessons::built_in().unwrap(), Saved::default())
}

fn index_of(app: &MiditierenApp, title: &str) -> usize {
    let found = app.entries.iter().position(|e| e.song.title == title);
    found.unwrap_or_else(|| panic!("no entry {title}"))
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
    assert_eq!(app.mastered(app.song().unwrap()), 0);

    app.start();
    for pitch in [60, 62, 64, 65, 67] {
        tap(&mut app, pitch);
    }
    app.tick(Instant::now());
    assert_eq!(app.mastered(app.song().unwrap()), 1);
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
fn every_song_can_be_completed_in_wait_mode() {
    let mut app = app();
    for index in 0..app.entries.len() {
        app.select(index);
        app.section = None;
        app.start();
        while app.run.is_some() {
            let next: Vec<u8> = app.practice.next_targets().map(|t| t.note.pitch).collect();
            for pitch in next {
                tap(&mut app, pitch);
            }
            app.tick(Instant::now());
        }
        let summary = app.summary.as_ref().unwrap();
        assert_eq!(summary.percent(), 100, "{}", app.song().unwrap().title);
    }
}

#[test]
fn metronome_judges_free_playing() {
    let mut app = app();
    app.open_page(Page::Metronome);
    app.saved.metronome.bpm = 60;
    app.start();
    let started = app.run.as_ref().unwrap().started;
    // The clock moves on in small steps like in the running app.
    for step in 0..52 {
        app.tick(started + Duration::from_millis(step * 100));
    }
    app.press(60, started + Duration::from_millis(5_030));
    let Some(Verdict::Timed(ms)) = app.verdict else {
        panic!("expected a timed note");
    };
    assert!((ms - 30.0).abs() < 0.01, "{ms}");
}

/// Plays the first section in tempo: one exact note, one late, one wrong, the rest missed.
fn play_recorded_section(app: &mut MiditierenApp) {
    app.saved.auto_record = true;
    app.mode = Mode::Tempo;
    app.start();
    let started = app.run.as_ref().unwrap().started;
    let due: Vec<f64> = (0..3)
        .map(|beat| app.practice.time_of(f64::from(beat)))
        .collect();
    for (time, pitch) in [(due[0], 60), (due[1] + 0.09, 62), (due[2], 65)] {
        let at = started + Duration::from_secs_f64(time);
        app.press(pitch, at);
        app.release(pitch, at);
    }
    let end = app.practice.time_of(app.practice.end_beat) + 1.0;
    app.tick(started + Duration::from_secs_f64(end));
}

#[test]
fn run_in_tempo_is_recorded_and_analysed() {
    let mut app = app();
    play_recorded_section(&mut app);
    assert!(app.recorder.is_none() && !app.auto_recording);
    let analysis = app.takes[0].analysis.as_ref().unwrap();
    let counts = analysis.counts(50.0);
    assert_eq!((counts.on_time, counts.early, counts.late), (1, 0, 1));
    assert_eq!((counts.wrong, counts.missed), (1, 3));
    assert!(analysis.marks.windows(2).all(|m| m[0].time <= m[1].time));
    // Hits are placed where they were played, missed notes where they were due.
    let missed = analysis.marks.iter().find(|m| m.outcome == Outcome::Missed);
    let due = app.practice.time_of(2.0) - app.practice.time_of(0.0);
    assert!((missed.unwrap().time - due).abs() < 1e-6);

    app.open_analysis(app.takes[0].name.clone());
    assert!(app.analysed_take().is_some());
    app.takes.clear();
    assert!(app.analysed_take().is_none());
}

#[test]
fn metronome_recording_is_analysed_and_waiting_is_not() {
    let mut app = app();
    app.toggle_recording();
    tap(&mut app, 60);
    app.stop();
    app.toggle_recording();
    assert!(app.takes[0].analysis.is_none(), "waiting has no timing");

    app.open_page(Page::Metronome);
    app.saved.auto_record = true;
    app.start();
    let started = app.run.as_ref().unwrap().started;
    app.tick(started);
    app.press(60, started + Duration::from_millis(10));
    app.stop();
    let counts = app.takes[1].analysis.as_ref().unwrap().counts(50.0);
    assert_eq!((counts.on_time, counts.total()), (1, 1));

    app.start();
    app.stop();
    assert_eq!(app.takes.len(), 2, "silent runs leave no recording");
}

#[test]
fn recording_can_be_exported_and_practised() {
    let mut app = app();
    app.open_page(Page::Record);
    app.toggle_recording();
    let start = Instant::now();
    for (index, pitch) in [60, 64, 67, 72].into_iter().enumerate() {
        let at = start + Duration::from_millis(index as u64 * 400);
        app.press(pitch, at);
        app.release(pitch, at + Duration::from_millis(300));
    }
    app.toggle_recording();
    assert_eq!(app.takes[0].note_count(), 4);

    let dir = std::env::temp_dir().join(format!("miditieren-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, as_wav, magic) in [("take.mid", false, b"MThd"), ("take.wav", true, b"RIFF")] {
        let path = dir.join(name);
        app.export_take(0, path.clone(), as_wav);
        let receiver = app.export.take().unwrap();
        let result = receiver.recv_timeout(Duration::from_secs(30)).unwrap();
        assert_eq!(result.unwrap(), "Aufnahme 1");
        assert_eq!(&std::fs::read(&path).unwrap()[..4], magic);
    }
    std::fs::remove_dir_all(&dir).unwrap();

    app.practise_take(0);
    assert_eq!(app.page, Page::Songs);
    assert_eq!(app.song().unwrap().notes.len(), 4);
}

#[cfg(windows)]
#[test]
fn sheet_music_is_saved_as_pdf() {
    let mut app = app();
    let path = std::env::temp_dir().join(format!("miditieren-{}.pdf", std::process::id()));
    app.export_sheet(path.clone());
    while app.export.is_some() {
        app.poll_export();
        std::thread::sleep(Duration::from_millis(5));
    }
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(matches!(&app.notice, Some((text, false)) if text.starts_with("Das Notenblatt")));
}

#[test]
fn analyses_are_kept_in_the_history() {
    let mut app = app();
    for _ in 0..2 {
        play_recorded_section(&mut app);
    }
    assert_eq!(app.history.sessions.len(), 2);
    let exercise = app.shown_exercise().unwrap();
    assert!(
        exercise.starts_with("1. Fünf Finger, fünf Töne, "),
        "{exercise}"
    );
    assert_eq!(app.history.of(&exercise).count(), 2);

    app.open_page(Page::History);
    assert!(app.shown_analysis().is_none());
    let latest = app.history.sessions[1].at;
    app.history_session = Some(latest);
    assert_eq!(app.shown_analysis().unwrap().marks.len(), 6);
    app.history.remove(latest).unwrap();
    assert!(app.shown_analysis().is_none());

    // Another tempo is the same exercise, a single hand is not.
    app.open_page(Page::Lessons);
    app.saved.tempo_percent = 90;
    assert_eq!(app.run_context().exercise, exercise);
    app.hands = HandFilter::Only(Hand::Right);
    assert_ne!(app.run_context().exercise, exercise);
}

/// A file with a melody of eight bars, a bass in the last four and a low second melody.
fn three_voices() -> Vec<u8> {
    use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(1.into())));
    for (channel, pitch, bars) in [(0u8, 72u8, 0..8u32), (1, 40, 4..8), (2, 50, 0..8)] {
        let mut track = Vec::new();
        for bar in bars.clone() {
            let wait = if bar == bars.start { bar * 4 } else { 0 };
            for (delta, vel) in [(wait, 90u8), (4, 0)] {
                track.push(TrackEvent {
                    delta: delta.into(),
                    kind: TrackEventKind::Midi {
                        channel: channel.into(),
                        message: MidiMessage::NoteOn {
                            key: pitch.into(),
                            vel: vel.into(),
                        },
                    },
                });
            }
        }
        smf.tracks.push(track);
    }
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes).unwrap();
    bytes
}

#[test]
fn changing_voices_keeps_the_settings() {
    let mut app = app();
    let collection = Collection::new("voices", &[]);
    std::fs::create_dir_all(&collection.0).unwrap();
    let path = collection.0.join("Trio.mid");
    std::fs::write(&path, three_voices()).unwrap();
    assert!(app.open_path(&path));
    app.choose_voices(vec![0, 2]);
    app.choose_section(Some(1));
    app.hands = HandFilter::Only(Hand::Left);
    app.mode = Mode::Tempo;
    app.sheet = true;
    app.transpose(2);
    let settings = |app: &MiditierenApp| {
        let transposed = app.song().unwrap().transposed;
        (app.section, app.hands, app.mode, app.sheet, transposed)
    };
    let before = settings(&app);

    app.choose_voices(vec![0, 1, 2]);
    assert_eq!(settings(&app), before);
    // The bass has a single section, which is the second one of the song.
    app.choose_voices(vec![1]);
    assert_eq!((app.section, app.practice.start_beat), (Some(0), 16.0));

    app.choose_voices(vec![0, 2]);
    app.choose_section(Some(0));
    app.choose_voices(vec![1]);
    assert_eq!(app.practice.start_beat, 16.0);
    app.choose_voices(vec![0, 1]);
    assert_eq!(app.practice.start_beat, 0.0, "the chosen bars come back");

    app.choose_section(None);
    app.choose_voices(vec![0]);
    assert_eq!(app.section, None);
}

#[test]
fn songs_are_transposed_and_respelled() {
    let mut app = app();
    let (elise, tannenbaum) = (
        index_of(&app, "Für Elise (Anfang)"),
        index_of(&app, "O Tannenbaum"),
    );
    app.select(tannenbaum);
    let first = app.practice.targets[0].note.pitch;
    app.choose_accidentals(Accidentals::Sharps);
    assert_eq!(app.names().class(70), "Ais");
    app.transpose(3);
    assert_eq!(app.practice.targets[0].note.pitch, first + 3);
    assert!(app.score_key().unwrap().starts_with("O Tannenbaum (+3) | "));
    app.choose_accidentals(Accidentals::Key);
    assert_eq!(app.names().class(70), "B");

    // Every song keeps its own key, lessons are not changed.
    app.select(elise);
    assert_eq!(app.song().unwrap().transposed, 0);
    app.select(tannenbaum);
    assert_eq!(app.song().unwrap().transposed, 3);
    app.open_page(Page::Lessons);
    assert_eq!(app.song().unwrap().transposed, 0);
    app.open_page(Page::Songs);
    app.transpose(0);
    assert!(app.variant.is_none() && app.saved.transpositions.is_empty());
}

#[test]
fn own_pieces_can_be_removed() {
    let mut app = app();
    let count = app.entries.len();
    let song = app.entries[0].song.clone();
    app.entries.push(Entry {
        category: None,
        song,
    });
    app.select(count);
    app.remove_entry(count);
    assert_eq!(app.entries.len(), count);
    assert!(app.song().is_some());
}

#[test]
fn broken_file_shows_a_notice_and_keeps_the_song() {
    let mut app = app();
    app.import(&[PathBuf::from("does-not-exist.mid")]);
    assert!(app.notice.is_some());
    assert!(app.files.is_empty() && app.saved.imported.is_empty());
    assert_eq!((app.page, app.lesson), (Page::Lessons, 0));
}

/// Temporary collection with one playable file per entry, removed when dropped.
struct Collection(PathBuf);

/// MIDI file that repeats a four-note bar.
fn melody(bars: u64) -> Vec<u8> {
    let mut recorder = Recorder::new(false);
    let start = Instant::now();
    for (index, pitch) in (0..bars * 4).zip([48, 60, 64, 67].into_iter().cycle()) {
        let at = start + Duration::from_millis(index * 500);
        let velocity = 90;
        recorder.push(Action::Press { pitch, velocity }, at);
        recorder.push(Action::Release { pitch }, at + Duration::from_millis(400));
    }
    let take = recorder.finish("x".to_owned(), start + Duration::from_secs(bars * 2));
    let take = take.unwrap();
    take.to_midi(120, Instrument::Piano).unwrap()
}

impl Collection {
    fn new(name: &str, files: &[&str]) -> Self {
        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("miditieren-{name}-{id}"));
        let bytes = melody(1);
        for file in files {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, &bytes).unwrap();
        }
        Self(root)
    }
}

impl Drop for Collection {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn wait_for_scan(app: &mut MiditierenApp) {
    let start = Instant::now();
    while app.scan.is_some() {
        app.poll_scan();
        assert!(start.elapsed() < Duration::from_secs(30), "scan hangs");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn folders_are_grouped_opened_and_forgotten() {
    let files = ["Jazz/Blue.mid", "Rock/Anna.mid", "Rock/Zoo.mid"];
    let collection = Collection::new("folders", &files);
    let root = collection.0.clone();
    let mut app = app();
    app.import(&[root.join("Rock"), root.clone()]);
    let folders = std::slice::from_ref(&root);
    assert_eq!(app.saved.folders, folders, "parent replaces child");
    wait_for_scan(&mut app);
    let found: Vec<(&str, &str)> = app
        .files
        .iter()
        .map(|f| (f.group.as_str(), f.title.as_str()))
        .collect();
    assert_eq!(found, [("Jazz", "Blue"), ("Rock", "Anna"), ("Rock", "Zoo")]);

    app.open_piece(Piece::File(1));
    assert_eq!(app.page, Page::Songs);
    assert_eq!(app.song().unwrap().title, "Anna");
    app.start();
    for pitch in [48, 60, 64, 67] {
        tap(&mut app, pitch);
    }
    app.tick(Instant::now());
    assert_eq!(app.mastered_sections("Anna"), 1);

    app.forget_folder(&root);
    assert!(app.files.is_empty() && app.open_file.is_none());
    assert!(root.join("Rock/Anna.mid").exists(), "files are kept");
}

#[test]
fn removed_files_report_a_problem_and_keep_the_piece() {
    let collection = Collection::new("gone", &["Pop/A.mid", "Pop/B.mid"]);
    let mut app = app();
    app.import(std::slice::from_ref(&collection.0));
    wait_for_scan(&mut app);
    app.open_piece(Piece::File(0));
    std::fs::remove_file(collection.0.join("Pop/B.mid")).unwrap();
    app.open_piece(Piece::File(1));
    assert!(app.notice.as_ref().is_some_and(|(_, problem)| *problem));
    assert_eq!(app.song().unwrap().title, "A");
}

/// Drawing must stay quick for a collection of this size.
#[test]
fn large_collections_stay_responsive() {
    let names: Vec<String> = (0..3000)
        .map(|i| format!("Genre {:02}/Lied_{i}.mid", i % 30))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let collection = Collection::new("large", &names);
    let mut app = app();
    app.import(std::slice::from_ref(&collection.0));
    wait_for_scan(&mut app);
    assert_eq!(app.files.len(), 3000);
    app.search = "lied".to_owned();
    let mut harness = harness(app);
    let start = Instant::now();
    harness.run_steps(20);
    let frame = start.elapsed() / 20;
    println!("average frame: {frame:?}");
    assert!(frame < Duration::from_millis(100), "{frame:?}");
}

#[test]
fn tapping_sets_the_tempo() {
    let mut app = app();
    let start = Instant::now();
    for index in 0..4 {
        app.tap_tempo(start + Duration::from_millis(index * 500));
    }
    assert_eq!(app.saved.metronome.bpm, 120);
}

fn harness(app: MiditierenApp) -> Harness<'static, MiditierenApp> {
    let mut harness = Harness::builder()
        .with_size([1360.0, 860.0])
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

#[test]
fn first_lessons_work_on_the_pc_keyboard() {
    let mut app = app();
    for index in 0..3 {
        app.select(index);
        for section in 0..app.song().unwrap().sections.len() {
            app.choose_section(Some(section));
            let title = app.song().unwrap().title.clone();
            assert!(!app.exceeds_pc_keys(), "{title}, {section}");
            for (percent, delay) in [(70, 0.2), (115, 0.2), (115, -0.1)] {
                app.saved.tempo_percent = percent;
                app.mode = Mode::Tempo;
                app.start();
                let started = app.run.as_ref().unwrap().started;
                let notes = app.practice.targets.iter().map(|t| t.note.clone());
                for note in notes.collect::<Vec<_>>() {
                    let time = app.practice.time_of(note.start) + delay;
                    let at = started + Duration::from_secs_f64(time);
                    app.tick(at);
                    app.press(note.pitch, at);
                    app.release(note.pitch, at);
                }
                app.tick(started + Duration::from_secs(300));
                let summary = app.summary.as_ref().unwrap();
                assert_eq!(summary.percent(), 100, "{title}, {section}, {delay}");
            }
        }
    }
}

#[test]
fn missing_pc_keys_are_announced() {
    let mut app = app();
    let index = index_of(&app, "7. Beide Hände zusammen");
    app.select(index);
    assert!(app.exceeds_pc_keys());
    app.hands = HandFilter::Only(Hand::Right);
    app.reset();
    assert!(!app.exceeds_pc_keys(), "the right hand fits");
    app.hands = HandFilter::Both;
    app.mode = Mode::Listen;
    app.reset();
    assert!(!app.exceeds_pc_keys(), "nothing has to be played");
    app.open_page(Page::Metronome);
    assert!(!app.exceeds_pc_keys());
}

#[test]
fn every_page_and_sheet_can_be_drawn() {
    let mut harness = harness(app());
    for page in Page::ALL {
        harness.state_mut().open_page(page);
        harness.run_steps(2);
    }
    harness.state_mut().saved.sheet_view = true;
    for index in 0..harness.state().entries.len() {
        harness.state_mut().select(index);
        harness.state_mut().section = None;
        harness.state_mut().reset();
        harness.run_steps(1);
    }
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
    save("lessons", &mut h);
    let app = h.state_mut();
    let index = index_of(app, "7. Beide Hände zusammen");
    app.select(index);
    app.mode = Mode::Tempo;
    app.reset();
    save("pc_keys_warning", &mut h);
    h.state_mut().mode = Mode::Wait;

    for (name, title, section) in [
        ("sheet_minuet", "Menuett in {G major} (Petzold)", 0),
        ("sheet_elise", "Für Elise (Anfang)", 0),
        ("sheet_values", "4. Notenwerte lesen", 2),
        ("sheet_tannenbaum", "O Tannenbaum", 0),
        ("sheet_funk", "Funk", 0),
        ("sheet_triplets", "Triolen", 1),
    ] {
        let app = h.state_mut();
        let index = index_of(app, title);
        app.select(index);
        app.section = Some(section);
        app.sheet = true;
        app.reset();
        save(name, &mut h);
    }

    let app = h.state_mut();
    let day = chrono::Duration::days(1);
    for index in 0..14u32 {
        let marks = (0..40).map(|note| crate::analysis::Mark {
            time: f64::from(note) * 0.6,
            pitch: 60 + (note % 5) as u8,
            outcome: Outcome::Timed(
                f64::from((note * 37 + index * 11) % 130) - f64::from(index) * 4.0,
            ),
        });
        let analysis = Analysis {
            exercise: "Menuett in {G major} (Petzold), Takte 1 bis 4".to_owned(),
            tempo: format!("{} % Tempo", 60 + index * 2),
            spelling: 1,
            marks: marks.collect(),
        };
        let at = chrono::Local::now() - day * (20 - index as i32);
        app.history.add(analysis, at).unwrap();
    }
    app.open_page(Page::History);
    save("history", &mut h);
    let app = h.state_mut();
    app.history_session = app.history.sessions.last().map(|s| s.at);
    save("history_notes", &mut h);

    let app = h.state_mut();
    let index = index_of(app, "Menuett in {G major} (Petzold)");
    app.select(index);
    let mut song = (**app.original_song().unwrap()).clone();
    song.timeline = Timeline::new(
        vec![
            (0.0, Meter::THREE_FOUR),
            (3.0, Meter::TWO_FOUR),
            (5.0, Meter::FOUR_FOUR),
        ],
        vec![(0.0, 90.0), (3.0, 60.0)],
    );
    app.variant = Some(Arc::new(song));
    app.section = None;
    app.mode = Mode::Tempo;
    app.sheet = true;
    app.reset();
    save("changes_sheet", &mut h);
    h.state_mut().sheet = false;
    save("changes_falling", &mut h);
    h.state_mut().mode = Mode::Wait;

    let app = h.state_mut();
    app.select(index_of(app, "O Tannenbaum"));
    app.choose_accidentals(Accidentals::Sharps);
    save("sheet_sharps", &mut h);
    h.state_mut().transpose(4);
    save("sheet_transposed", &mut h);
    h.state_mut().transpose(0);
    h.state_mut().choose_accidentals(Accidentals::Key);

    let app = h.state_mut();
    let index = index_of(app, "Blues: zwölf Takte");
    app.select(index);
    app.mode = Mode::Tempo;
    app.reset();
    save("blues", &mut h);

    let files = [
        "Blues/Crossroad Shuffle.mid",
        "Filmmusik/Abspann.mid",
        "Jazz/Blue Evening.mid",
        "Jazz/Late Night Walk.mid",
        "Jazz/Ein sehr langer Titel, der nicht in die Liste passt.mid",
        "Rock/80er/Neon Lights.mid",
        "Rock/90er/Garage Days.mid",
    ];
    let collection = Collection::new("screens", &files);
    std::fs::write(collection.0.join("Jazz/Blue Evening.mid"), melody(60)).unwrap();
    let app = h.state_mut();
    app.mode = Mode::Wait;
    app.import(std::slice::from_ref(&collection.0));
    wait_for_scan(app);
    let closed = Category::SONGS.map(|c| c.label().to_owned());
    app.saved.toggled_groups.extend(closed);
    app.saved.toggled_groups.insert("Jazz".to_owned());
    let index = app.files.iter().position(|f| f.title == "Blue Evening");
    app.open_piece(Piece::File(index.unwrap()));
    save("library", &mut h);
    h.state_mut().search = "night".to_owned();
    save("library_search", &mut h);
    h.state_mut().search.clear();
    h.state_mut().forget_folder(&collection.0);

    let app = h.state_mut();
    app.mode = Mode::Wait;
    app.saved.scale.root = 3;
    app.saved.notation = Notation::English;
    app.update_scale();
    app.open_page(Page::Scales);
    save("scales_english", &mut h);

    let app = h.state_mut();
    app.saved.notation = Notation::German;
    app.open_page(Page::Reading);
    tap(app, 61);
    save("reading", &mut h);

    let app = h.state_mut();
    app.open_page(Page::Metronome);
    app.saved.metronome.set_groove(Groove::SevenEight);
    app.saved.metronome.silent_bars = 1;
    app.start();
    app.run.as_mut().unwrap().started = Instant::now() - Duration::from_millis(1600);
    save("metronome", &mut h);

    let app = h.state_mut();
    app.open_page(Page::Record);
    app.toggle_recording();
    tap(app, 60);
    app.toggle_recording();
    app.toggle_recording();
    save("record", &mut h);

    let app = h.state_mut();
    app.toggle_recording();
    let index = index_of(app, "Ode an die Freude (Beethoven)");
    app.select(index);
    app.section = None;
    app.saved.auto_record = true;
    app.mode = Mode::Tempo;
    app.start();
    let started = app.run.as_ref().unwrap().started;
    let notes: Vec<_> = app
        .practice
        .targets
        .iter()
        .map(|t| t.note.clone())
        .collect();
    for (index, note) in notes.iter().enumerate().filter(|(i, _)| i % 13 != 12) {
        let wobble = ((index * 37) % 100) as f64 / 1000.0 - 0.045 - index as f64 * 0.0008;
        let time = app.practice.time_of(note.start) + wobble;
        let at = started + Duration::from_secs_f64(time);
        app.tick(at);
        let pitch = if index % 17 == 16 {
            note.pitch + 1
        } else {
            note.pitch
        };
        app.press(pitch, at);
        app.release(pitch, at + Duration::from_millis(200));
    }
    app.tick(started + Duration::from_secs(300));
    save("song_result", &mut h);
    let app = h.state_mut();
    let name = app.takes.last().unwrap().name.clone();
    app.open_analysis(name);
    save("analysis", &mut h);
}

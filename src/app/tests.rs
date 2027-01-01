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

#[test]
fn own_pieces_can_be_removed() {
    let mut app = app();
    let count = app.entries.len();
    let song = app.entries[0].song.clone();
    app.entries.push(Entry {
        category: None,
        path: None,
        song,
    });
    app.select(count);
    app.remove(count);
    assert_eq!(app.entries.len(), count);
    assert!(app.song().is_some());
}

#[test]
fn broken_file_shows_a_notice_and_keeps_the_song() {
    let mut app = app();
    app.import(Path::new("does-not-exist.mid"));
    assert!(app.notice.is_some());
    assert_eq!((app.page, app.lesson), (Page::Lessons, 0));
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
    let index = index_of(app, "Blues: zwölf Takte");
    app.select(index);
    app.mode = Mode::Tempo;
    app.reset();
    save("blues", &mut h);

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
}

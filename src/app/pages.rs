//! Contents of the individual pages: library, exercises, scales, reading, metronome, takes.

use super::view::{clock, muted, percent_color, section_title};
use super::{HandFilter, MiditierenApp, Page};
use crate::analysis::Tolerance;
use crate::lessons::Category;
use crate::music::Names;
use crate::practice::{timing_text, Mode};
use crate::reading::{ClefChoice, Level, Trainer};
use crate::rhythm::{Groove, Meter, Metronome, Subdivision};
use crate::scales::{Hands, Pattern, ScaleKind, ScaleSetup};
use crate::song::{Hand, Song};
use crate::theme;
use egui::{Align, Button, DragValue, Layout, RichText, ScrollArea, Slider, TextEdit, Ui};
use std::path::PathBuf;
use std::time::Instant;

/// Drop-down list for a fixed set of options. Returns true after a change.
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    options: impl IntoIterator<Item = T>,
    label: impl Fn(T) -> String,
) -> bool {
    let before = *value;
    egui::ComboBox::from_id_salt(id)
        .selected_text(label(before))
        .height(420.0)
        .show_ui(ui, |ui| {
            for option in options {
                ui.selectable_value(value, option, label(option));
            }
        });
    *value != before
}

enum LibraryAction {
    Open(usize),
    Remove(usize),
}

impl MiditierenApp {
    pub(super) fn library(&mut self, ui: &mut Ui) {
        ui.add(
            TextEdit::singleline(&mut self.search)
                .hint_text("Suchen")
                .margin(egui::Margin::symmetric(8, 6))
                .desired_width(f32::INFINITY),
        );
        // The import button stays visible below the scrolling list.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if self.page == Page::Songs {
                let button = ui
                    .button("MIDI-Datei öffnen …")
                    .on_hover_text("Du kannst .mid-Dateien auch ins Fenster ziehen.");
                if button.clicked() {
                    self.stop();
                    let file = rfd::FileDialog::new()
                        .add_filter("MIDI-Dateien", &["mid", "midi"])
                        .pick_file();
                    if let Some(path) = file {
                        self.import(&path);
                    }
                }
            }
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                ScrollArea::vertical().show(ui, |ui| self.library_list(ui));
            });
        });
    }

    fn library_list(&mut self, ui: &mut Ui) {
        let (current, groups) = if self.page == Page::Lessons {
            (self.lesson, Category::LESSONS)
        } else {
            (self.piece, Category::SONGS)
        };
        let names = Names {
            notation: self.saved.notation,
            fifths: 0,
        };
        let search = self.search.trim().to_lowercase();
        let mut action = None;
        let mut found = false;
        let own = (self.page == Page::Songs).then_some(None);
        for category in groups.into_iter().map(Some).chain(own) {
            let matching: Vec<usize> = (0..self.entries.len())
                .filter(|i| {
                    let entry = &self.entries[*i];
                    let title = names.text(&entry.song.title).to_lowercase();
                    entry.category == category && title.contains(&search)
                })
                .collect();
            if matching.is_empty() {
                continue;
            }
            found = true;
            section_title(ui, category.map_or("Eigene Stücke", Category::label));
            for index in matching {
                let entry = &self.entries[index];
                let title = names.text(&entry.song.title);
                let response = ui.selectable_label(index == current, title);
                self.progress_badge(ui, &response, &entry.song);
                if response.clicked() {
                    action = Some(LibraryAction::Open(index));
                }
                if category.is_none() {
                    response.context_menu(|ui| {
                        if ui.button("Aus der Liste entfernen").clicked() {
                            action = Some(LibraryAction::Remove(index));
                            ui.close_menu();
                        }
                    });
                }
            }
        }
        if !found {
            ui.add_space(10.0);
            ui.label(muted("Nichts gefunden."));
        }
        match action {
            Some(LibraryAction::Open(index)) => self.select(index),
            Some(LibraryAction::Remove(index)) => self.remove(index),
            None => {}
        }
    }

    /// Shows how many sections are learned at the right edge of a list entry.
    fn progress_badge(&self, ui: &Ui, response: &egui::Response, song: &Song) {
        let done = self.mastered(song);
        if done == 0 {
            return;
        }
        let total = song.sections.len();
        let color = if done == total {
            theme::GOOD
        } else {
            theme::RIGHT_HAND
        };
        ui.painter().text(
            response.rect.right_center() - egui::vec2(6.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            format!("{done}/{total}"),
            egui::FontId::proportional(13.0),
            color,
        );
    }

    pub(super) fn page_header(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Lessons | Page::Songs => self.song_header(ui),
            Page::Scales => self.scale_header(ui),
            Page::Reading => self.reading_header(ui),
            Page::Metronome => self.metronome_header(ui),
            Page::Record => self.record_header(ui),
        }
    }

    fn song_header(&mut self, ui: &mut Ui) {
        let Some(song) = self.song().cloned() else {
            ui.label(muted("Noch kein Stück ausgewählt."));
            return;
        };
        let names = self.names();
        ui.horizontal(|ui| {
            ui.heading(names.text(&song.title));
            ui.label(muted(format!("{}-Takt", song.meter.label())));
        });
        ui.label(muted(names.text(&song.intro)));
        ui.add_space(4.0);
        self.exercise_controls(ui, &song);
    }

    fn scale_header(&mut self, ui: &mut Ui) {
        let song = self.scale_song.clone();
        let names = self.names();
        ui.heading(names.text(&song.title));
        ui.label(muted(&song.intro));
        let mut scale = self.saved.scale;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for root in 0..12 {
                let name = ScaleSetup { root, ..scale }.root_name(names);
                ui.selectable_value(&mut scale.root, root, name);
            }
        });
        ui.horizontal_wrapped(|ui| {
            choice(ui, "kind", &mut scale.kind, ScaleKind::ALL, |k| {
                k.label().to_owned()
            });
            choice(ui, "pattern", &mut scale.pattern, Pattern::ALL, |p| {
                p.label().to_owned()
            });
            choice(ui, "scale_hands", &mut scale.hands, Hands::ALL, |h| {
                h.label().to_owned()
            });
            choice(ui, "octaves", &mut scale.octaves, [1, 2], |n| match n {
                1 => "1 Oktave".to_owned(),
                n => format!("{n} Oktaven"),
            });
            ui.checkbox(&mut scale.eighths, "In Achteln");
        });
        if scale != self.saved.scale {
            self.saved.scale = scale;
            self.update_scale();
            return;
        }
        ui.add_space(4.0);
        self.exercise_controls(ui, &song);
    }

    /// Section, mode, tempo and display controls shared by all exercises.
    fn exercise_controls(&mut self, ui: &mut Ui, song: &Song) {
        let names = self.names();
        let mut section = self.section;
        ui.horizontal_wrapped(|ui| {
            for (index, part) in song.sections.iter().enumerate() {
                ui.selectable_value(&mut section, Some(index), names.text(&part.name));
            }
            if song.sections.len() > 1 {
                ui.selectable_value(&mut section, None, "Ganzes Stück");
            }
        });
        if section != self.section {
            self.section = section;
            self.reset();
        }
        if let Some(part) = section.and_then(|i| song.sections.get(i)) {
            ui.label(names.text(&part.explanation));
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            self.mode_controls(ui);
            self.hand_choice(ui, song);
            let mut sheet = self.sheet;
            ui.separator();
            ui.selectable_value(&mut sheet, false, "Notenbahn");
            ui.selectable_value(&mut sheet, true, "Notenblatt");
            if sheet != self.sheet {
                self.sheet = sheet;
                self.saved.sheet_view = sheet;
            }
            if sheet {
                ui.checkbox(&mut self.saved.sheet_names, "Notennamen");
            }
        });
        if self.mode != Mode::Wait {
            ui.horizontal_wrapped(|ui| self.tempo_controls(ui, song));
        }
    }

    fn mode_controls(&mut self, ui: &mut Ui) {
        let label = if self.run.is_some() { "Stopp" } else { "Start" };
        let start = Button::new(RichText::new(label).strong());
        if ui
            .add_sized([84.0, 30.0], start)
            .on_hover_text("Leertaste")
            .clicked()
        {
            self.toggle();
        }
        let mut mode = self.mode;
        for (value, label, hint) in [
            (Mode::Listen, "Anhören", "Die App spielt den Abschnitt vor."),
            (
                Mode::Wait,
                "Warten",
                "Das Stück wartet, bis du die richtige Taste drückst.",
            ),
            (
                Mode::Tempo,
                "Im Takt",
                "Mit Metronom. Töne und Timing werden bewertet.",
            ),
        ] {
            ui.selectable_value(&mut mode, value, label)
                .on_hover_text(hint);
        }
        if mode != self.mode {
            self.mode = mode;
            self.reset();
        }
    }

    fn hand_choice(&mut self, ui: &mut Ui, song: &Song) {
        if !(song.has_hand(Hand::Left) && song.has_hand(Hand::Right)) {
            return;
        }
        let options = [
            HandFilter::Both,
            HandFilter::Only(Hand::Right),
            HandFilter::Only(Hand::Left),
        ];
        if choice(ui, "hands", &mut self.hands, options, |h| {
            h.label().to_owned()
        }) {
            self.reset();
        }
    }

    fn tempo_controls(&mut self, ui: &mut Ui, song: &Song) {
        let bpm = song.bpm * f64::from(self.saved.tempo_percent) / 100.0;
        let slider = Slider::new(&mut self.saved.tempo_percent, 30..=130)
            .suffix(" %")
            .text(format!("Tempo ({bpm:.0} Viertel pro Minute)"));
        if ui.add(slider).changed() {
            self.reset();
        }
        if self.mode != Mode::Tempo {
            return;
        }
        if song.groove != Groove::Click {
            let label = format!("Schlagzeug: {}", song.groove.label());
            ui.checkbox(&mut self.saved.use_groove, label);
        }
        self.auto_record_option(ui);
        let plain = song.groove == Groove::Click || !self.saved.use_groove;
        if plain && song.meter.pulse_len >= 1.0 {
            let value = &mut self.saved.practice_subdivision;
            choice(ui, "practice_subdivision", value, Subdivision::ALL, |s| {
                s.label().to_owned()
            });
        }
    }

    fn auto_record_option(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.saved.auto_record, "Mitschneiden")
            .on_hover_text(
                "Nimmt jeden Durchgang automatisch auf. Danach siehst du, wie viele Töne du genau \
                 auf dem Takt getroffen hast.",
            );
    }

    fn reading_header(&mut self, ui: &mut Ui) {
        ui.heading("Noten lesen");
        ui.label(muted(
            "Sieh dir die Note an und spiel die passende Taste. Falsch beantwortete Noten kommen \
             später noch einmal.",
        ));
        let (mut clef, mut level) = (self.saved.clef, self.saved.level);
        ui.horizontal_wrapped(|ui| {
            for option in ClefChoice::ALL {
                ui.selectable_value(&mut clef, option, option.label());
            }
        });
        ui.horizontal_wrapped(|ui| {
            for option in Level::ALL {
                ui.selectable_value(&mut level, option, option.label());
            }
        });
        if (clef, level) != (self.saved.clef, self.saved.level) {
            (self.saved.clef, self.saved.level) = (clef, level);
            self.restart_trainer();
        }
        ui.label(self.names().text(level.explanation(clef)));
        ui.horizontal(|ui| {
            if ui.button("Lösung zeigen").clicked() {
                let names = self.names();
                self.trainer.reveal(names);
            }
            if ui.button("Zähler zurücksetzen").clicked() {
                self.restart_trainer();
            }
        });
    }

    fn restart_trainer(&mut self) {
        let seed = self.trainer.next_seed();
        self.trainer = Trainer::new(self.saved.clef, self.saved.level, seed);
    }

    pub(super) fn reading_feedback(&self, ui: &mut Ui) {
        section_title(ui, "Rückmeldung");
        match &self.trainer.feedback {
            Some((good, text)) => {
                let (title, color) = if *good {
                    ("Richtig", theme::GOOD)
                } else {
                    ("Noch nicht", theme::BAD)
                };
                ui.label(RichText::new(title).size(20.0).color(color));
                ui.label(text);
            }
            None => {
                ui.label(muted("Welche Taste gehört zu dieser Note?"));
            }
        }
        let stats = self.trainer.stats;
        let Some(percent) = stats.percent() else {
            return;
        };
        section_title(ui, "Deine Runde");
        let text = RichText::new(format!("{percent} %"));
        ui.label(text.size(40.0).color(percent_color(percent)));
        let total = stats.correct + stats.wrong;
        ui.label(format!("{} von {total} auf Anhieb richtig", stats.correct));
        ui.label(format!(
            "Serie: {} (längste: {})",
            stats.streak, stats.best_streak
        ));
        if let Some(seconds) = stats.seconds_per_note() {
            let seconds = format!("{seconds:.1}").replace('.', ",");
            ui.label(format!("Im Schnitt {seconds} Sekunden pro Note"));
        }
    }

    fn metronome_header(&mut self, ui: &mut Ui) {
        ui.heading("Metronom");
        ui.label(muted(
            "Spiel auf deinem Keyboard mit. Rechts siehst du, wie genau du die Schläge und \
             Unterteilungen triffst.",
        ));
        self.metronome_basics(ui);

        let metronome = &mut self.saved.metronome;
        ui.horizontal_wrapped(|ui| {
            let mut quiet = metronome.silent_bars > 0;
            if ui
                .checkbox(&mut quiet, "Stille Takte")
                .on_hover_text("Trainiert dein inneres Tempo: Das Metronom setzt zeitweise aus.")
                .changed()
            {
                metronome.silent_bars = u32::from(quiet);
            }
            if quiet {
                ui.add(DragValue::new(&mut metronome.sounding_bars).range(1..=16));
                ui.label("Takte hörbar, dann");
                ui.add(DragValue::new(&mut metronome.silent_bars).range(1..=16));
                ui.label("still");
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut ramp = metronome.ramp_bpm > 0;
            if ui
                .checkbox(&mut ramp, "Tempo steigern")
                .on_hover_text("Wird Schritt für Schritt schneller, bis das Ziel erreicht ist.")
                .changed()
            {
                metronome.ramp_bpm = if ramp { 5 } else { 0 };
                metronome.ramp_target = metronome.ramp_target.max(metronome.bpm + 20);
            }
            if ramp {
                ui.label("um");
                ui.add(DragValue::new(&mut metronome.ramp_bpm).range(1..=20));
                ui.label("alle");
                ui.add(DragValue::new(&mut metronome.ramp_bars).range(1..=32));
                ui.label("Takte, bis");
                ui.add(DragValue::new(&mut metronome.ramp_target).range(Metronome::BPM));
            }
        });
    }

    /// Start button, tempo, meter and rhythm of the free metronome.
    fn metronome_basics(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let label = if self.run.is_some() { "Stopp" } else { "Start" };
            let start = Button::new(RichText::new(label).strong());
            if ui
                .add_sized([84.0, 30.0], start)
                .on_hover_text("Leertaste")
                .clicked()
            {
                self.toggle();
            }
            let bpm = &mut self.saved.metronome.bpm;
            ui.add(Slider::new(bpm, Metronome::BPM).text("Viertel pro Minute"));
            if ui
                .button("Tempo tippen")
                .on_hover_text("Klick mehrmals im gewünschten Tempo.")
                .clicked()
            {
                self.tap_tempo(Instant::now());
            }
            self.auto_record_option(ui);
        });
        let before = self.saved.metronome.clone();
        ui.horizontal_wrapped(|ui| {
            let metronome = &mut self.saved.metronome;
            let mut meter = metronome.meter;
            ui.label("Takt");
            if choice(ui, "meter", &mut meter, 0..Meter::ALL.len(), |index| {
                Meter::ALL.get(index).map(|m| m.label()).unwrap_or_default()
            }) {
                metronome.set_meter(meter);
            }
            let mut groove = metronome.groove;
            ui.label("Rhythmus");
            if choice(ui, "groove", &mut groove, Groove::ALL, |g| {
                match g.meter() {
                    Some(meter) => format!("{} ({})", g.label(), meter.label()),
                    None => g.label().to_owned(),
                }
            }) {
                metronome.set_groove(groove);
            }
            if metronome.groove == Groove::Click && metronome.meter().pulse_len >= 1.0 {
                ui.label("Unterteilung");
                let value = &mut metronome.subdivision;
                choice(ui, "subdivision", value, Subdivision::ALL, |s| {
                    s.label().to_owned()
                });
            }
        });
        let changed = self.saved.metronome.meter != before.meter
            || self.saved.metronome.groove != before.groove;
        if changed && self.run.is_some() {
            // A new pattern starts on a fresh bar.
            self.start();
        }
    }

    fn record_header(&mut self, ui: &mut Ui) {
        ui.heading("Spielen & Aufnehmen");
        ui.label(muted(
            "Spiel frei und nimm dich mit dem Knopf oben rechts auf. Läuft dabei das Metronom oder \
             ein Stück im Modus \"Im Takt\", gibt es eine Taktanalyse. Ungespeicherte Aufnahmen \
             gehen beim Schließen der App verloren.",
        ));
        self.metronome_basics(ui);
        if self.takes.is_empty() {
            return;
        }
        ui.separator();
        ScrollArea::vertical()
            .max_height(132.0)
            .show(ui, |ui| self.take_list(ui));
        self.analysis_header(ui);
    }

    fn analysis_header(&mut self, ui: &mut Ui) {
        let Some((_, take)) = self.analysed_take() else {
            return;
        };
        let Some(analysis) = &take.analysis else {
            return;
        };
        let names = Names {
            notation: self.saved.notation,
            fifths: analysis.spelling,
        };
        let title = format!("Taktanalyse: {}", take.name);
        let context = names.text(&analysis.context);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).strong());
            ui.label(muted(context));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Wertung");
            for option in Tolerance::ALL {
                ui.selectable_value(&mut self.saved.tolerance, option, option.label());
            }
            if ui.button("Analyse schließen").clicked() {
                self.analysed = None;
            }
        });
    }

    pub(super) fn analysis_feedback(&self, ui: &mut Ui) {
        let analysis = self.analysed_take().and_then(|(_, t)| t.analysis.as_ref());
        let Some(analysis) = analysis else {
            return;
        };
        let tolerance = self.saved.tolerance.ms();
        let counts = analysis.counts(tolerance);
        let percent = counts.percent();
        section_title(ui, "Genau im Takt");
        let text = RichText::new(format!("{percent} %"));
        ui.label(text.size(40.0).color(percent_color(percent)));
        ui.label(format!("{} von {} Tönen", counts.on_time, counts.total()));
        ui.add_space(4.0);
        for (label, count) in [
            ("Zu früh", counts.early),
            ("Zu spät", counts.late),
            ("Falsche Tasten", counts.wrong),
            ("Ausgelassen", counts.missed),
        ] {
            ui.horizontal(|ui| {
                ui.label(muted(label));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(count.to_string());
                });
            });
        }
        if let (Some(mean), Some(spread)) = (analysis.mean_ms(), analysis.spread_ms()) {
            section_title(ui, "Durchschnitt");
            ui.label(timing_text(mean));
            ui.label(muted(format!("Schwankung: {spread:.0} ms")));
        }
        let trouble = analysis.trouble(tolerance);
        if !trouble.is_empty() {
            let names = Names {
                notation: self.saved.notation,
                fifths: analysis.spelling,
            };
            section_title(ui, "Die schwierigsten Töne");
            ui.label(names.list(trouble));
        }
        ui.add_space(6.0);
        ui.label(RichText::new(analysis.advice(tolerance)).strong());
    }

    fn take_list(&mut self, ui: &mut Ui) {
        enum TakeAction {
            Analyse,
            Play,
            Stop,
            Midi,
            Wav,
            Practise,
            Delete,
        }
        let mut action = None;
        let exporting = self.export.is_some();
        for (index, take) in self.takes.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&take.name).strong());
                let length = clock(take.length().as_secs_f64().ceil() as u64);
                let info = match take.note_count() {
                    1 => format!("{length}, 1 Ton"),
                    count => format!("{length}, {count} Töne"),
                };
                ui.label(muted(info));
                let playing = self.player.as_ref().is_some_and(|p| p.take == index);
                let mut button = |label: &str, enabled: bool, result: TakeAction| {
                    if ui.add_enabled(enabled, Button::new(label)).clicked() {
                        action = Some((index, result));
                    }
                };
                if playing {
                    button("Stopp", true, TakeAction::Stop);
                } else {
                    button("Anhören", true, TakeAction::Play);
                }
                if take.analysis.is_some() {
                    button("Taktanalyse", true, TakeAction::Analyse);
                }
                button("Als MIDI speichern", !exporting, TakeAction::Midi);
                button("Als WAV speichern", !exporting, TakeAction::Wav);
                button("Als Übung öffnen", true, TakeAction::Practise);
                button("Löschen", !exporting, TakeAction::Delete);
                if take.saved {
                    ui.label(RichText::new("gespeichert").color(theme::GOOD));
                }
            });
        }
        let Some((index, action)) = action else {
            return;
        };
        match action {
            TakeAction::Analyse => {
                let name = self.takes[index].name.clone();
                self.open_analysis(name);
            }
            TakeAction::Play => self.play_take(index),
            TakeAction::Stop => self.stop(),
            TakeAction::Midi => self.save_take(index, false),
            TakeAction::Wav => self.save_take(index, true),
            TakeAction::Practise => self.practise_take(index),
            TakeAction::Delete => {
                self.player = None;
                self.takes.remove(index);
            }
        }
    }

    fn save_take(&mut self, index: usize, as_wav: bool) {
        let Some(name) = self.takes.get(index).map(|t| t.name.clone()) else {
            return;
        };
        self.stop();
        let (label, extension) = if as_wav {
            ("WAV-Sounddatei", "wav")
        } else {
            ("MIDI-Datei", "mid")
        };
        let path: Option<PathBuf> = rfd::FileDialog::new()
            .add_filter(label, &[extension])
            .set_file_name(format!("{name}.{extension}"))
            .save_file();
        if let Some(path) = path {
            self.export_take(index, path, as_wav);
        }
    }
}

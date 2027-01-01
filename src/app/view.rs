//! User interface of the main window.

use super::{HandFilter, MiditierenApp};
use crate::lessons::Category;
use crate::music;
use crate::practice::{self, Mode, Verdict};
use crate::song::{Hand, Meter};
use crate::stage::{self, StageView};
use crate::theme;
use egui::{Align, Button, Frame, Layout, Margin, RichText, ScrollArea, Slider, Ui};

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::MUTED)
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(text).strong());
}

impl MiditierenApp {
    pub(super) fn show(&mut self, ctx: &egui::Context) {
        let side = Frame::new()
            .fill(theme::PANEL)
            .inner_margin(Margin::same(14));
        egui::SidePanel::left("songs")
            .exact_width(260.0)
            .resizable(false)
            .frame(side)
            .show(ctx, |ui| self.song_list(ui));
        egui::SidePanel::right("feedback")
            .exact_width(280.0)
            .resizable(false)
            .frame(side)
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    self.feedback(ui);
                    self.settings(ui);
                });
            });
        let header = egui::TopBottomPanel::top("lesson")
            .frame(side)
            .show(ctx, |ui| {
                if self.selected.is_some() {
                    self.lesson_header(ui);
                } else {
                    self.free_play_header(ui);
                }
            });
        let height = header.response.rect.height();
        if (height - self.header_height).abs() > 0.5 {
            // The panel reaches its new size one frame late.
            self.header_height = height;
            ctx.request_repaint();
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme::STAGE))
            .show(ctx, |ui| self.stage(ui));
    }

    fn song_list(&mut self, ui: &mut Ui) {
        ui.heading("MIDItieren");
        self.device_status(ui);
        ui.separator();

        // The import button stays visible below the scrolling list.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if let Some(notice) = self.notice.clone() {
                ui.label(RichText::new(notice).color(theme::BAD));
            }
            if ui
                .button("MIDI-Datei öffnen …")
                .on_hover_text("Du kannst .mid-Dateien auch ins Fenster ziehen.")
                .clicked()
            {
                self.stop();
                let file = rfd::FileDialog::new()
                    .add_filter("MIDI-Dateien", &["mid", "midi"])
                    .pick_file();
                if let Some(path) = file {
                    self.import(&path);
                }
            }
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                ScrollArea::vertical().show(ui, |ui| self.song_buttons(ui));
            });
        });
    }

    fn song_buttons(&mut self, ui: &mut Ui) {
        let mut choice = None;
        let mut removed = None;
        if ui
            .selectable_label(self.selected.is_none(), "Freies Spiel")
            .clicked()
        {
            choice = Some(None);
        }
        for (category, title) in [
            (Some(Category::Basics), "Grundlagen"),
            (Some(Category::Songs), "Lieder"),
            (None, "Eigene Stücke"),
        ] {
            let mut entries = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.category == category)
                .peekable();
            if entries.peek().is_none() {
                continue;
            }
            section_title(ui, title);
            for (index, entry) in entries {
                let selected = self.selected == Some(index);
                let response = ui.selectable_label(selected, &entry.song.title);
                if response.clicked() {
                    choice = Some(Some(index));
                }
                if category.is_none() {
                    response.context_menu(|ui| {
                        if ui.button("Aus der Liste entfernen").clicked() {
                            removed = Some(index);
                            ui.close_menu();
                        }
                    });
                }
            }
        }
        if let Some(index) = removed {
            self.remove(index);
        } else if let Some(choice) = choice {
            self.select(choice);
        }
    }

    fn device_status(&mut self, ui: &mut Ui) {
        let connected = self.keyboard.connected().map(str::to_owned);
        match &connected {
            Some(name) => ui.label(RichText::new(format!("Verbunden: {name}")).color(theme::GOOD)),
            None => ui.label(muted(
                "Kein Keyboard gefunden. Verbinde es per USB-Kabel mit dem PC und schalte es ein.",
            )),
        };
        if let Some(error) = self.keyboard.error() {
            ui.label(RichText::new(error).color(theme::BAD));
        }
        let ports = self.keyboard.ports().to_vec();
        if ports.len() > 1 || (connected.is_none() && !ports.is_empty()) {
            egui::ComboBox::from_id_salt("port")
                .width(220.0)
                .truncate()
                .selected_text(connected.as_deref().unwrap_or("Anschluss wählen"))
                .show_ui(ui, |ui| {
                    for port in ports {
                        let selected = connected.as_ref() == Some(&port);
                        if ui.selectable_label(selected, &port).clicked() {
                            self.keyboard.select(port);
                        }
                    }
                });
        }
    }

    fn lesson_header(&mut self, ui: &mut Ui) {
        let Some(song) = self.song().cloned() else {
            return;
        };
        ui.heading(&song.title);
        ui.label(muted(&song.intro));
        ui.add_space(4.0);

        let mut section = self.section;
        ui.horizontal_wrapped(|ui| {
            for (index, part) in song.sections.iter().enumerate() {
                ui.selectable_value(&mut section, Some(index), &part.name);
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
            ui.label(&part.explanation);
        }
        ui.add_space(4.0);

        ui.horizontal_wrapped(|ui| {
            let label = if self.run.is_some() { "Stopp" } else { "Start" };
            if ui
                .add_sized([84.0, 32.0], Button::new(RichText::new(label).strong()))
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

            if song.has_hand(Hand::Left) && song.has_hand(Hand::Right) {
                let mut hands = self.hands;
                egui::ComboBox::from_id_salt("hands")
                    .selected_text(hands.label())
                    .show_ui(ui, |ui| {
                        for option in [
                            HandFilter::Both,
                            HandFilter::Only(Hand::Right),
                            HandFilter::Only(Hand::Left),
                        ] {
                            ui.selectable_value(&mut hands, option, option.label());
                        }
                    });
                if hands != self.hands {
                    self.hands = hands;
                    self.reset();
                }
            }

            if self.mode != Mode::Wait {
                let bpm = song.bpm * f64::from(self.saved.tempo_percent) / 100.0;
                let slider = Slider::new(&mut self.saved.tempo_percent, 30..=130)
                    .suffix(" %")
                    .text(format!("Tempo ({bpm:.0} Schläge/min)"));
                if ui.add(slider).changed() {
                    self.reset();
                }
            }
        });
    }

    fn free_play_header(&mut self, ui: &mut Ui) {
        ui.heading("Freies Spiel");
        ui.label(muted(
            "Spiel, was du möchtest. Rechts siehst du, welche Töne und Akkorde du greifst. Mit \
             Metronom zeigt die App, wie genau du Schläge und Achtel triffst.",
        ));
        ui.horizontal(|ui| {
            let label = if self.run.is_some() {
                "Metronom aus"
            } else {
                "Metronom an"
            };
            if ui.button(label).on_hover_text("Leertaste").clicked() {
                self.toggle();
            }
            let slider = Slider::new(&mut self.saved.free_bpm, 40..=200).text("Schläge pro Minute");
            if ui.add(slider).changed() {
                self.reset();
            }
        });
    }

    fn feedback(&mut self, ui: &mut Ui) {
        if let Some(summary) = self.summary.clone() {
            self.result(ui, &summary);
        } else {
            self.live_feedback(ui);
        }

        let held: Vec<u8> = self.held.keys().copied().collect();
        section_title(ui, "Du spielst");
        if held.is_empty() {
            ui.label(muted("Keine Taste gedrückt"));
        } else {
            let names: Vec<String> = held.iter().map(|p| music::note_name(*p)).collect();
            ui.label(names.join("  "));
            if let Some(chord) = music::chord_name(&held) {
                ui.label(RichText::new(chord).size(20.0).color(theme::RIGHT_HAND));
            } else if let [low, high] = held[..] {
                ui.label(music::interval_name(low, high));
            }
        }

        let timed = self.mode == Mode::Tempo || self.selected.is_none();
        if timed && !self.offsets.is_empty() {
            section_title(ui, "Takt der letzten Töne");
            self.offsets.make_contiguous();
            stage::timing_meter(ui, self.offsets.as_slices().0);
        }
    }

    fn live_feedback(&self, ui: &mut Ui) {
        section_title(ui, "Rückmeldung");
        match &self.verdict {
            Some(verdict) => {
                let on_time = match verdict {
                    Verdict::Correct => true,
                    Verdict::Timed(ms) => ms.abs() <= practice::PERFECT_MS,
                    Verdict::Wrong { .. } => false,
                };
                let color = match (verdict.is_good(), on_time) {
                    (true, true) => theme::GOOD,
                    (true, false) => theme::RIGHT_HAND,
                    (false, _) => theme::BAD,
                };
                ui.label(RichText::new(verdict.text()).size(20.0).color(color));
            }
            None if self.run.is_some() => {
                ui.label(muted("Warte auf deinen ersten Ton"));
            }
            None => {
                let waiting = self.selected.is_some() && self.mode == Mode::Wait;
                ui.label(muted(if waiting {
                    "Spiel einfach die markierte Taste."
                } else {
                    "Drück Start oder die Leertaste."
                }));
            }
        }
        if self.selected.is_some() && self.mode == Mode::Wait {
            section_title(ui, "Als Nächstes");
            ui.label(self.next_hint());
        }
    }

    /// Explains the next note relative to the previous one.
    fn next_hint(&self) -> String {
        let next: Vec<_> = self.practice.next_targets().map(|t| &t.note).collect();
        let [note] = next[..] else {
            let pitches: Vec<u8> = next.iter().map(|n| n.pitch).collect();
            let names: Vec<String> = pitches.iter().map(|p| music::note_name(*p)).collect();
            let chord = music::chord_name(&pitches)
                .map(|c| format!("{c}: "))
                .unwrap_or_default();
            return format!("{chord}{} zusammen", names.join(", "));
        };
        let mut text = music::note_name(note.pitch);
        if let Some(finger) = note.finger {
            text.push_str(&format!(" mit Finger {finger}"));
        }
        if note.hand == Hand::Left {
            text.push_str(" (linke Hand)");
        }
        let previous = self
            .practice
            .targets
            .iter()
            .map(|t| &t.note)
            .rfind(|n| n.hand == note.hand && n.start < note.start);
        if let Some(previous) = previous {
            let interval = music::interval_name(previous.pitch, note.pitch);
            let direction = match note.pitch.cmp(&previous.pitch) {
                std::cmp::Ordering::Greater => "aufwärts",
                std::cmp::Ordering::Less => "abwärts",
                std::cmp::Ordering::Equal => return format!("{text}, derselbe Ton noch einmal"),
            };
            text.push_str(&format!(", {interval} {direction}"));
        }
        text
    }

    fn result(&mut self, ui: &mut Ui, summary: &practice::Summary) {
        section_title(ui, "Ergebnis");
        let percent = summary.percent();
        let color = if percent >= 90 {
            theme::GOOD
        } else {
            theme::RIGHT_HAND
        };
        ui.label(
            RichText::new(format!("{percent} %"))
                .size(40.0)
                .color(color),
        );
        ui.label(format!(
            "{} von {} Tönen richtig",
            summary.hits, summary.total
        ));
        if summary.wrong > 0 {
            ui.label(format!("{} falsch gedrückte Tasten", summary.wrong));
        }
        if summary.missed > 0 {
            ui.label(format!("{} Töne ausgelassen", summary.missed));
        }
        if let Some(mean) = summary.mean_ms {
            ui.label(format!("Im Schnitt: {}", practice::timing_text(mean)));
        }
        ui.add_space(4.0);
        ui.label(RichText::new(summary.advice()).strong());
        let best = self.score_key().and_then(|key| self.saved.best.get(&key));
        if let Some(best) = best {
            ui.label(muted(format!("Bestwert für diesen Abschnitt: {best} %")));
        }
        ui.add_space(4.0);

        let sections = self.song().map_or(0, |song| song.sections.len());
        let next = self.section.map(|i| i + 1).filter(|i| *i < sections);
        ui.horizontal(|ui| {
            if ui.button("Nochmal").clicked() {
                self.start();
            }
            if let Some(next) = next {
                if ui.button("Nächster Abschnitt").clicked() {
                    self.section = Some(next);
                    self.reset();
                }
            }
        });
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui.add_space(14.0);
        ui.collapsing("Ton und Timing", |ui| {
            let volume = Slider::new(&mut self.saved.volume, 0.0..=1.0)
                .show_value(false)
                .text("Lautstärke");
            if ui.add(volume).changed() {
                if let Some(synth) = &self.synth {
                    synth.set_volume(self.saved.volume);
                }
            }
            ui.checkbox(
                &mut self.saved.midi_sound,
                "Keyboard auch über den PC hören",
            );
            ui.add(
                Slider::new(&mut self.saved.latency_ms, -100.0..=300.0)
                    .step_by(5.0)
                    .suffix(" ms")
                    .text("Ausgleich"),
            );
            ui.label(muted(
                "Zeigt die App dich ständig um denselben Wert zu spät, trag ihn hier ein. Vor \
                 allem Bluetooth-Kopfhörer verzögern den Klick.",
            ));
        });
        ui.collapsing("Ohne Keyboard ausprobieren", |ui| {
            ui.label(muted(
                "Die Tasten A S D F G H J K spielen C4 bis C5, die Reihe darüber die schwarzen \
                 Tasten. Die Klaviatur lässt sich auch anklicken.",
            ));
        });
    }

    fn stage(&mut self, ui: &mut Ui) {
        let song = self.song();
        let range = match song {
            Some(song) => stage::key_range(song.notes.iter().map(|n| n.pitch)),
            // All 88 keys of a piano.
            None => 21..=108,
        };
        let next = match (&self.run, self.mode) {
            (Some(_), Mode::Listen) => self
                .practice
                .targets
                .iter()
                .map(|t| &t.note)
                .filter(|n| (n.start..n.start + n.duration * 0.92).contains(&self.shown_position))
                .map(|n| (n.pitch, n.hand))
                .collect(),
            (_, Mode::Wait) if song.is_some() => self
                .practice
                .next_targets()
                .map(|t| (t.note.pitch, t.note.hand))
                .collect(),
            _ => Vec::new(),
        };
        let view = StageView {
            range,
            held: &self.held,
            targets: &self.practice.targets,
            next,
            position: song.map(|_| self.shown_position),
            meter: song.map_or(Meter::FOUR_FOUR, |s| s.meter),
            end_beat: self.practice.end_beat,
            empty_hint: "Spiel einfach los",
        };
        let key = view.show(ui);
        self.mouse_input(key);
    }
}

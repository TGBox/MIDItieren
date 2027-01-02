//! Window frame: navigation, status bar, feedback panel and stage.

use super::{MiditierenApp, Page, Piece};
use crate::chart::{ProgressChart, ProgressPoint, TimingChart};
use crate::music;
use crate::music::Notation;
use crate::practice::{self, Mode, Verdict};
use crate::song::Hand;
use crate::stage::{self, BeatDisplay, KeyLabels, Lane, StageView};
use crate::synth::Instrument;
use crate::theme;
use egui::{Align, Button, Color32, Frame, Layout, Margin, RichText, ScrollArea, Slider, Ui};
use std::time::Instant;

pub(super) fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::MUTED)
}

pub(super) fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(text).strong());
}

pub(super) fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl MiditierenApp {
    pub(super) fn show(&mut self, ctx: &egui::Context) {
        let bar = Frame::new()
            .fill(theme::STAGE)
            .inner_margin(Margin::symmetric(14, 8));
        let side = Frame::new()
            .fill(theme::PANEL)
            .inner_margin(Margin::same(14));
        egui::TopBottomPanel::top("navigation")
            .frame(bar)
            .show(ctx, |ui| self.navigation(ui));
        egui::TopBottomPanel::bottom("status")
            .frame(bar.inner_margin(Margin::symmetric(14, 4)))
            .show(ctx, |ui| self.status_bar(ui));
        if matches!(self.page, Page::Lessons | Page::Songs) {
            egui::SidePanel::left("library")
                .exact_width(270.0)
                .resizable(false)
                .frame(side)
                .show(ctx, |ui| self.library(ui));
        }
        egui::SidePanel::right("feedback")
            .exact_width(290.0)
            .resizable(false)
            .frame(side)
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| self.feedback(ui));
            });
        let header = egui::TopBottomPanel::top("header")
            .frame(side)
            .show(ctx, |ui| self.page_header(ui));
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

    fn navigation(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("MIDItieren").size(20.0).strong());
            ui.add_space(12.0);
            for page in Page::ALL {
                let selected = self.page == page;
                if ui.selectable_label(selected, page.label()).clicked() && !selected {
                    self.open_page(page);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("Einstellungen", |ui| self.settings(ui));
                self.instrument_choice(ui);
                self.record_button(ui);
            });
        });
    }

    fn record_button(&mut self, ui: &mut Ui) {
        let (text, color, hint) = match &self.recorder {
            Some(recorder) => {
                let time = clock(recorder.elapsed(Instant::now()).as_secs());
                (format!("⏹ Stopp {time}"), theme::BAD, "Aufnahme beenden")
            }
            None => (
                "⏺ Aufnehmen".to_owned(),
                theme::TEXT,
                "Nimmt alles auf, was du spielst. Beginnt mit dem ersten Ton.",
            ),
        };
        let button = Button::new(RichText::new(text).color(color));
        if ui.add(button).on_hover_text(hint).clicked() {
            self.toggle_recording();
        }
    }

    fn instrument_choice(&mut self, ui: &mut Ui) {
        let mut instrument = self.saved.instrument;
        egui::ComboBox::from_id_salt("instrument")
            .selected_text(format!("Klang: {}", instrument.label()))
            .width(165.0)
            .height(330.0)
            .show_ui(ui, |ui| {
                for option in Instrument::ALL {
                    ui.selectable_value(&mut instrument, option, option.label());
                }
            });
        if instrument != self.saved.instrument {
            self.saved.instrument = instrument;
            if let Some(synth) = &self.synth {
                synth.set_instrument(instrument);
            }
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui.set_min_width(330.0);
        ui.label(RichText::new("Notennamen").strong());
        ui.horizontal(|ui| {
            let notation = &mut self.saved.notation;
            ui.selectable_value(notation, Notation::German, "Deutsch (H, B, Fis)");
            ui.selectable_value(notation, Notation::English, "Englisch (B, Bb, F#)");
        });
        section_title(ui, "Namen auf der Klaviatur");
        ui.horizontal(|ui| {
            let labels = &mut self.saved.key_labels;
            ui.selectable_value(labels, KeyLabels::All, "Alle");
            ui.selectable_value(labels, KeyLabels::OnlyC, "Nur C");
            ui.selectable_value(labels, KeyLabels::Hidden, "Keine");
        });
        section_title(ui, "Ton");
        let volume = Slider::new(&mut self.saved.volume, 0.0..=1.0)
            .show_value(false)
            .text("Lautstärke");
        if ui.add(volume).changed() {
            if let Some(synth) = &self.synth {
                synth.set_volume(self.saved.volume);
            }
        }
        let midi_sound = ui.checkbox(
            &mut self.saved.midi_sound,
            "Mein Keyboard mit dem gewählten Klang am PC hören",
        );
        if midi_sound.changed() {
            if let Some(synth) = &self.synth {
                // Keys held during the change would never be released.
                synth.pedal(false);
                synth.silence();
            }
        }
        ui.label(muted(
            "Dreh dann die Lautstärke am Keyboard zurück, sonst hörst du beides.",
        ));
        section_title(ui, "Timing-Ausgleich");
        ui.add(
            Slider::new(&mut self.saved.latency_ms, -100.0..=300.0)
                .step_by(5.0)
                .suffix(" ms"),
        );
        ui.label(muted(
            "Zeigt die App dich ständig um denselben Wert zu spät, trag ihn hier ein. Vor allem \
             Bluetooth-Kopfhörer verzögern den Klick.",
        ));
        section_title(ui, "Ohne Keyboard ausprobieren");
        ui.label(muted(
            "Die Tasten A S D F G H J K L Ö Ä spielen C4 bis F5, die Reihe darüber die \
             schwarzen Tasten. Die Klaviatur lässt sich auch anklicken. Die Leertaste startet und stoppt.",
        ));
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let connected = self.keyboard.connected().map(str::to_owned);
            if let Some(error) = self.keyboard.error() {
                ui.label(RichText::new(error).color(theme::BAD));
            } else if let Some(name) = &connected {
                ui.label(RichText::new(format!("Verbunden: {name}")).color(theme::GOOD));
            } else {
                ui.label(muted(
                    "Kein Keyboard gefunden. Verbinde es per USB mit dem PC und schalte es ein.",
                ));
            }
            let ports = self.keyboard.ports().to_vec();
            if ports.len() > 1 || (connected.is_none() && !ports.is_empty()) {
                egui::ComboBox::from_id_salt("port")
                    .selected_text("Anschluss wählen")
                    .show_ui(ui, |ui| {
                        for port in ports {
                            let selected = connected.as_ref() == Some(&port);
                            if ui.selectable_label(selected, &port).clicked() {
                                self.keyboard.select(port);
                            }
                        }
                    });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let Some((text, is_problem)) = self.notice.clone() else {
                    return;
                };
                if ui.small_button("Ausblenden").clicked() {
                    self.notice = None;
                }
                let color = if is_problem { theme::BAD } else { theme::GOOD };
                ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
            });
        });
    }

    fn feedback(&mut self, ui: &mut Ui) {
        if self.page == Page::Reading {
            self.reading_feedback(ui);
        } else if self.shows_analysis() {
            self.analysis_feedback(ui);
        } else if self.page == Page::History {
            self.history_feedback(ui);
        } else if let Some(summary) = self.summary.clone() {
            self.result(ui, &summary);
        } else {
            self.live_feedback(ui);
        }

        self.analysis_link(ui);

        let names = self.names();
        let held: Vec<u8> = self.held.keys().copied().collect();
        section_title(ui, "Du spielst");
        if held.is_empty() {
            ui.label(muted("Keine Taste gedrückt"));
        } else {
            ui.label(names.list(held.iter().copied()));
            if let Some(chord) = names.chord(&held) {
                ui.label(RichText::new(chord).size(20.0).color(theme::RIGHT_HAND));
            } else if let [low, high] = held[..] {
                ui.label(music::interval_name(low, high));
            }
        }

        if self.is_timed() && !self.shows_analysis() && !self.offsets.is_empty() {
            section_title(ui, "Takt der letzten Töne");
            self.offsets.make_contiguous();
            stage::timing_meter(ui, self.offsets.as_slices().0);
        }
    }

    fn live_feedback(&self, ui: &mut Ui) {
        let has_song = self.song().is_some();
        let waiting = has_song && self.mode == Mode::Wait;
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
                let text = verdict.text(self.names());
                ui.label(RichText::new(text).size(20.0).color(color));
            }
            None => {
                let hint = match (waiting, self.run.is_some(), has_song) {
                    (true, ..) => "Spiel einfach die markierte Taste.",
                    (_, true, _) => "Warte auf deinen ersten Ton.",
                    (_, _, true) => "Drück Start oder die Leertaste.",
                    _ => "Schalte das Metronom ein, dann zeige ich dir, wie genau du triffst.",
                };
                ui.label(muted(hint));
            }
        }
        if waiting {
            section_title(ui, "Als Nächstes");
            ui.label(self.next_hint());
        }
    }

    /// Explains the next note relative to the previous one.
    fn next_hint(&self) -> String {
        let names = self.names();
        let next: Vec<_> = self.practice.next_targets().map(|t| &t.note).collect();
        let [note] = next[..] else {
            let pitches: Vec<u8> = next.iter().map(|n| n.pitch).collect();
            let chord = names
                .chord(&pitches)
                .map(|c| format!("{c}: "))
                .unwrap_or_default();
            return format!("{chord}{} zusammen", names.list(pitches));
        };
        let mut text = names.note(note.pitch);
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
        ui.label(
            RichText::new(format!("{percent} %"))
                .size(40.0)
                .color(percent_color(percent)),
        );
        ui.label(format!(
            "{} von {} Tönen richtig",
            summary.hits, summary.total
        ));
        if summary.off_beat > 0 {
            ui.label(format!(
                "Davon deutlich neben dem Takt: {}",
                summary.off_beat
            ));
        }
        if summary.wrong > 0 {
            ui.label(format!("Falsch gedrückte Tasten: {}", summary.wrong));
        }
        if summary.missed > 0 {
            ui.label(format!("Ausgelassene Töne: {}", summary.missed));
        }
        if let Some(mean) = summary.mean_ms {
            ui.label(format!("Im Schnitt: {}", practice::timing_text(mean)));
        }
        ui.add_space(4.0);
        ui.label(RichText::new(summary.advice(self.names())).strong());
        let best = self.score_key().and_then(|key| self.saved.best.get(&key));
        if let Some(best) = best {
            ui.label(muted(format!("Bestwert für diesen Abschnitt: {best} %")));
        }
        ui.add_space(4.0);

        let sections = self.song().map_or(0, |song| song.sections.len());
        let next = self.section.map(|i| i + 1).filter(|i| *i < sections);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Nochmal").clicked() {
                self.start();
            }
            if let Some(next) = next {
                if ui.button("Nächster Abschnitt").clicked() {
                    self.choose_section(Some(next));
                }
            } else if let Some(next) = self.next_entry() {
                if ui.button("Nächstes Stück").clicked() {
                    self.open_piece(next);
                }
            }
        });
    }

    /// Following library entry of the same kind.
    fn next_entry(&self) -> Option<Piece> {
        if let Some(open) = self.open_file.as_ref().filter(|_| self.page == Page::Songs) {
            let index = self.files.iter().position(|f| f.path == open.path)?;
            let next = self.files.get(index + 1)?;
            return (next.group == self.files[index].group).then_some(Piece::File(index + 1));
        }
        let (index, lessons) = match self.page {
            Page::Lessons => (self.lesson + 1, true),
            Page::Songs => (self.piece + 1, false),
            _ => return None,
        };
        let entry = self.entries.get(index)?;
        (entry.is_lesson() == lessons).then_some(Piece::Entry(index))
    }

    fn stage(&mut self, ui: &mut Ui) {
        let song = self.song();
        let range = match (song, self.page) {
            (Some(song), _) => stage::key_range(song.notes.iter().map(|n| n.pitch)),
            (None, Page::Reading) => 36..=95,
            // All 88 keys of a piano.
            _ => 21..=108,
        };
        let position = self.shown_position;
        let lane = match self.page {
            Page::Lessons | Page::Songs | Page::Scales if self.sheet => Lane::Sheet {
                position,
                show_names: self.saved.sheet_names,
            },
            Page::Lessons | Page::Songs | Page::Scales => Lane::Falling { position },
            Page::Reading => Lane::Question(self.trainer.question()),
            Page::Metronome => Lane::Metronome(self.beat_display()),
            Page::Record if self.run.is_some() => Lane::Metronome(self.beat_display()),
            Page::Record => match self.analysis_chart() {
                Some(chart) => Lane::Analysis(chart),
                None => Lane::Hint("Spiel einfach los"),
            },
            Page::History => match (self.analysis_chart(), self.shown_exercise()) {
                (Some(chart), _) => Lane::Analysis(chart),
                (None, Some(exercise)) => Lane::Progress(self.progress_chart(&exercise)),
                (None, None) => Lane::Hint("Noch keine Taktanalysen"),
            },
        };
        let labels = match (self.page, self.saved.key_labels) {
            // Names on the keys would give the answer away.
            (Page::Reading, KeyLabels::All) => KeyLabels::OnlyC,
            (_, labels) => labels,
        };
        let view = StageView {
            lane,
            range,
            held: &self.held,
            targets: &self.practice.targets,
            next: self.highlighted_keys(),
            timeline: self.practice.timeline(),
            fifths: song.map_or(0, |s| s.fifths),
            start_beat: self.practice.start_beat,
            end_beat: self.practice.end_beat,
            names: self.names(),
            labels,
        };
        let key = view.show(ui);
        self.mouse_input(key);
    }

    fn shows_analysis(&self) -> bool {
        self.run.is_none() && self.shown_analysis().is_some()
    }

    fn analysis_chart(&self) -> Option<TimingChart<'_>> {
        let analysis = self.shown_analysis()?;
        let take = self.analysed_take().filter(|_| self.page == Page::Record);
        let player = self.player.as_ref();
        let player = player.filter(|p| take.is_some_and(|(index, _)| p.take == index));
        Some(TimingChart {
            analysis,
            tolerance: self.saved.tolerance.ms(),
            names: music::Names {
                notation: self.saved.notation,
                fifths: analysis.spelling,
            },
            playhead: player.map(|p| super::signed_seconds(p.started, Instant::now())),
        })
    }

    fn progress_chart(&self, exercise: &str) -> ProgressChart {
        let tolerance = self.saved.tolerance.ms();
        let points = self.history.of(exercise).map(|session| ProgressPoint {
            percent: session.analysis.counts(tolerance).percent(),
            label: session.short_date(),
            details: format!("{}\n{}", session.date(), session.analysis.tempo),
        });
        ProgressChart {
            points: points.collect(),
        }
    }

    /// Offers the analysis of the latest recording after a run.
    fn analysis_link(&mut self, ui: &mut Ui) {
        if !self.is_timed() || self.run.is_some() || self.shows_analysis() {
            return;
        }
        let latest = self.takes.last().filter(|t| t.analysis.is_some());
        let Some(name) = latest.map(|t| t.name.clone()) else {
            return;
        };
        ui.add_space(6.0);
        if ui.button(format!("Taktanalyse: {name}")).clicked() {
            self.open_analysis(name);
        }
    }

    /// Keys to press next, or the ones sounding during playback.
    fn highlighted_keys(&self) -> Vec<(u8, Hand)> {
        if let Some(player) = &self.player {
            let time = super::signed_seconds(player.started, Instant::now());
            return player
                .tones
                .iter()
                .filter(|t| (t.start..t.start + t.length).contains(&time))
                .map(|t| (t.pitch, Hand::Right))
                .collect();
        }
        if self.song().is_none() {
            return Vec::new();
        }
        match (&self.run, self.mode) {
            (Some(_), Mode::Listen) => self
                .practice
                .targets
                .iter()
                .map(|t| &t.note)
                .filter(|n| (n.start..n.start + n.duration * 0.92).contains(&self.shown_position))
                .map(|n| (n.pitch, n.hand))
                .collect(),
            (_, Mode::Wait) => self
                .practice
                .next_targets()
                .map(|t| (t.note.pitch, t.note.hand))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn beat_display(&self) -> BeatDisplay {
        let metronome = &self.saved.metronome;
        let meter = metronome.meter();
        let now = Instant::now();
        let current = self.run.as_ref().and_then(|run| {
            let time = run.time(now);
            let bar = run.bar_at(time).filter(|b| b.start <= time)?;
            let quarters = (time - bar.start) / bar.seconds_per_quarter;
            let pulse = (quarters / meter.pulse_len) as u32;
            Some((bar.index, pulse.min(meter.pulses - 1)))
        });
        let bar = current.map_or(0, |(bar, _)| bar);
        BeatDisplay {
            meter,
            pulse: current.map(|(_, pulse)| pulse),
            bpm: metronome.bpm_in_bar(bar),
            silent: current.is_some() && metronome.is_silent(bar),
        }
    }
}

pub(super) fn percent_color(percent: u32) -> Color32 {
    if percent >= super::MASTERED_PERCENT {
        theme::GOOD
    } else {
        theme::RIGHT_HAND
    }
}

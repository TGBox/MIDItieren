//! Contents of the individual pages: library, exercises, scales, reading, metronome, takes.

use super::view::{clock, muted, percent_color, section_title};
use super::{HandFilter, MiditierenApp, Page, Piece};
use crate::analysis::{Analysis, Tolerance};
use crate::lessons::Category;
use crate::library::SINGLE_FILES;
use crate::music::{self, Accidentals, Names};
use crate::practice::{timing_text, Mode};
use crate::reading::{ClefChoice, Level, Trainer};
use crate::rhythm::{Groove, Meter, Metronome, Subdivision};
use crate::scales::{Hands, Pattern, ScaleKind, ScaleSetup};
use crate::song::{transposition_text, Hand, Song, Voice};
use crate::theme;
use egui::{Align, Button, Color32, DragValue, Layout, RichText, ScrollArea, Slider, TextEdit, Ui};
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

/// Replaces characters that Windows does not allow in file names.
fn file_name(title: &str) -> String {
    title.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "-")
}

/// Longer songs get a drop-down list instead of one button per section.
const MAX_SECTION_TABS: usize = 9;

fn section_list(ui: &mut Ui, song: &Song, section: &mut Option<usize>, names: Names) {
    let count = song.sections.len();
    let label = |index: Option<usize>| match index.and_then(|i| song.sections.get(i)) {
        Some(part) => names.text(&part.name),
        None => "Ganzes Stück".to_owned(),
    };
    ui.horizontal(|ui| {
        let previous = section.and_then(|i| i.checked_sub(1));
        if ui
            .add_enabled(previous.is_some(), Button::new("Zurück"))
            .clicked()
        {
            *section = previous;
        }
        let options = std::iter::once(None).chain((0..count).map(Some));
        choice(ui, "section", section, options, label);
        let next = section.map(|i| i + 1).filter(|i| *i < count);
        if ui
            .add_enabled(next.is_some(), Button::new("Weiter"))
            .clicked()
        {
            *section = next;
        }
        if let Some(index) = section {
            ui.label(muted(format!("Abschnitt {} von {count}", *index + 1)));
        }
    });
}

/// Draws a list line of fixed height; long titles are cut off and shown on hover.
fn list_row(
    ui: &mut Ui,
    title: &str,
    selected: bool,
    indent: f32,
    badge: Option<(String, Color32)>,
) -> egui::Response {
    let size = egui::vec2(ui.available_width(), ROW_HEIGHT);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, title)
    });
    let fill = match (selected, response.hovered()) {
        (true, _) => ui.visuals().selection.bg_fill,
        (false, true) => theme::RAISED,
        (false, false) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 4.0, fill);
    let mut right = rect.right() - 6.0;
    if let Some((text, color)) = badge {
        let drawn = ui.painter().text(
            egui::pos2(right, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            text,
            egui::FontId::proportional(13.0),
            color,
        );
        right = drawn.left() - 8.0;
    }
    let left = rect.left() + indent;
    let text = egui::WidgetText::from(title).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        right - left,
        egui::TextStyle::Body,
    );
    if text.elided {
        response = response.on_hover_text(title);
    }
    let y = rect.center().y - text.size().y / 2.0;
    ui.painter().galley(egui::pos2(left, y), text, theme::TEXT);
    response
}

fn group_row(
    ui: &mut Ui,
    name: &str,
    count: usize,
    is_open: bool,
    roots: &[PathBuf],
) -> Option<LibraryAction> {
    let badge = Some((count.to_string(), theme::MUTED));
    let response = list_row(ui, name, false, 20.0, badge);
    // A small triangle shows whether the group is open.
    let center = response.rect.left_center() + egui::vec2(9.0, 0.0);
    let corners = if is_open {
        [(-4.5, -2.5), (4.5, -2.5), (0.0, 3.5)]
    } else {
        [(-2.5, -4.5), (3.5, 0.0), (-2.5, 4.5)]
    };
    let points = corners.map(|(x, y)| center + egui::vec2(x, y)).to_vec();
    let triangle = egui::Shape::convex_polygon(points, theme::MUTED, egui::Stroke::NONE);
    ui.painter().add(triangle);
    if response.clicked() {
        return Some(LibraryAction::Toggle(name.to_owned()));
    }
    let mut action = None;
    if !roots.is_empty() {
        response.context_menu(|ui| {
            if ui.button("Ordner neu einlesen").clicked() {
                action = Some(LibraryAction::Refresh);
                ui.close_menu();
            }
            for root in roots {
                let label = format!("Aus der Liste entfernen: {}", root.display());
                if ui.button(label).clicked() {
                    action = Some(LibraryAction::RemoveFolder(root.clone()));
                    ui.close_menu();
                }
            }
        });
    }
    action
}

/// Line of the library list. Only visible lines are drawn, so large collections stay fast.
enum Row {
    Group {
        name: String,
        count: usize,
        is_open: bool,
        /// Chosen folders that contribute to the group.
        roots: Vec<PathBuf>,
    },
    Piece(Piece),
}

enum LibraryAction {
    Open(Piece),
    Toggle(String),
    RemoveEntry(usize),
    RemoveFile(PathBuf),
    RemoveFolder(PathBuf),
    Refresh,
}

const ROW_HEIGHT: f32 = 30.0;

impl MiditierenApp {
    pub(super) fn library(&mut self, ui: &mut Ui) {
        ui.add(
            TextEdit::singleline(&mut self.search)
                .hint_text("Titel oder Ordner suchen")
                .margin(egui::Margin::symmetric(8, 6))
                .desired_width(f32::INFINITY),
        );
        // The import buttons stay visible below the scrolling list.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if self.page == Page::Songs {
                self.import_buttons(ui);
            }
            ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
                self.library_list(ui);
            });
        });
    }

    fn import_buttons(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let folder = ui
                .button("+ Ordner")
                .on_hover_text("Alle MIDI-Dateien darin, nach Unterordnern gruppiert.");
            if folder.clicked() {
                self.stop();
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.import(&[path]);
                }
            }
            let files = ui
                .button("+ Dateien")
                .on_hover_text("Du kannst Dateien und Ordner auch ins Fenster ziehen.");
            if files.clicked() {
                self.stop();
                let paths = rfd::FileDialog::new()
                    .add_filter("MIDI-Dateien", &["mid", "midi", "kar"])
                    .pick_files();
                if let Some(paths) = paths {
                    self.import(&paths);
                }
            }
        });
        if self.scan.is_some() {
            ui.label(muted("Ordner werden gelesen …"));
        }
    }

    fn is_group_open(&self, name: &str, open_by_default: bool) -> bool {
        open_by_default != self.saved.toggled_groups.contains(name)
    }

    /// Lines of the list for the current page, search text and folded groups.
    fn library_rows(&self, names: Names) -> Vec<Row> {
        let search = self.search.trim().to_lowercase();
        let searching = !search.is_empty();
        let songs = self.page == Page::Songs;
        let categories = if songs {
            Category::SONGS
        } else {
            Category::LESSONS
        };
        let mut rows = Vec::new();
        let mut add_group = |name: &str, default_open: bool, roots, pieces: Vec<Piece>| {
            if pieces.is_empty() {
                return;
            }
            // Search results are always visible.
            let is_open = searching || self.is_group_open(name, default_open);
            rows.push(Row::Group {
                name: name.to_owned(),
                count: pieces.len(),
                is_open,
                roots,
            });
            if is_open {
                rows.extend(pieces.into_iter().map(Row::Piece));
            }
        };

        for category in categories
            .into_iter()
            .map(Some)
            .chain(songs.then_some(None))
        {
            let name = category.map_or("Aus Aufnahmen", Category::label);
            let whole_group = name.to_lowercase().contains(&search);
            let pieces = self.entries.iter().enumerate().filter(|(_, entry)| {
                entry.category == category
                    && (whole_group
                        || names
                            .text(&entry.song.title)
                            .to_lowercase()
                            .contains(&search))
            });
            let pieces = pieces.map(|(index, _)| Piece::Entry(index)).collect();
            add_group(name, true, Vec::new(), pieces);
        }
        if songs {
            let mut start = 0;
            // Files are sorted, so equal groups are next to each other.
            for files in self.files.chunk_by(|a, b| a.group == b.group) {
                let name = &files[0].group;
                let whole_group = name.to_lowercase().contains(&search);
                let pieces = files
                    .iter()
                    .enumerate()
                    .filter(|(_, file)| whole_group || file.matches(&search))
                    .map(|(offset, _)| Piece::File(start + offset))
                    .collect();
                let mut roots: Vec<PathBuf> = Vec::new();
                for root in files.iter().filter_map(|f| f.root.as_ref()) {
                    if !roots.contains(root) {
                        roots.push(root.clone());
                    }
                }
                add_group(name, name == SINGLE_FILES, roots, pieces);
                start += files.len();
            }
        }
        rows
    }

    fn library_list(&mut self, ui: &mut Ui) {
        let names = Names {
            notation: self.saved.notation,
            fifths: 0,
        };
        let rows = self.library_rows(names);
        if rows.is_empty() {
            ui.label(muted("Nichts gefunden."));
            return;
        }
        let mut action = None;
        ui.spacing_mut().item_spacing.y = 4.0;
        ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            ROW_HEIGHT,
            rows.len(),
            |ui, visible| {
                for row in &rows[visible] {
                    let clicked = match row {
                        Row::Group {
                            name,
                            count,
                            is_open,
                            roots,
                        } => group_row(ui, name, *count, *is_open, roots),
                        Row::Piece(piece) => self.piece_row(ui, *piece, names),
                    };
                    action = clicked.or(action.take());
                }
            },
        );
        match action {
            Some(LibraryAction::Open(piece)) => self.open_piece(piece),
            Some(LibraryAction::Toggle(name)) => {
                let toggled = &mut self.saved.toggled_groups;
                if !toggled.remove(&name) {
                    toggled.insert(name);
                }
            }
            Some(LibraryAction::RemoveEntry(index)) => self.remove_entry(index),
            Some(LibraryAction::RemoveFile(path)) => self.forget_file(&path),
            Some(LibraryAction::RemoveFolder(root)) => self.forget_folder(&root),
            Some(LibraryAction::Refresh) => self.read_folders(),
            None => {}
        }
    }

    fn piece_row(&self, ui: &mut Ui, piece: Piece, names: Names) -> Option<LibraryAction> {
        let open_path = self.open_file.as_ref().map(|f| &f.path);
        let (title, selected, badge, removal) = match piece {
            Piece::Entry(index) => {
                let entry = &self.entries[index];
                let selected = if self.page == Page::Lessons {
                    index == self.lesson
                } else {
                    index == self.piece && open_path.is_none()
                };
                let removal = entry
                    .category
                    .is_none()
                    .then_some(LibraryAction::RemoveEntry(index));
                let badge = self.progress_badge(&entry.song);
                (names.text(&entry.song.title), selected, badge, removal)
            }
            Piece::File(index) => {
                let file = &self.files[index];
                let done = self.mastered_sections(&file.title);
                let badge = (done > 0).then(|| (format!("{done} geschafft"), theme::RIGHT_HAND));
                let removal = file
                    .root
                    .is_none()
                    .then(|| LibraryAction::RemoveFile(file.path.clone()));
                let selected = open_path == Some(&file.path);
                (file.title.clone(), selected, badge, removal)
            }
        };
        let response = list_row(ui, &title, selected, 20.0, badge);
        if response.clicked() {
            return Some(LibraryAction::Open(piece));
        }
        let mut action = None;
        if let Some(removal) = removal {
            response.context_menu(|ui| {
                if ui.button("Aus der Liste entfernen").clicked() {
                    action = Some(removal);
                    ui.close_menu();
                }
            });
        }
        action
    }

    /// Learned sections of a song, None before the first success.
    fn progress_badge(&self, song: &Song) -> Option<(String, Color32)> {
        let done = self.mastered(song);
        let total = song.sections.len();
        let color = if done == total {
            theme::GOOD
        } else {
            theme::RIGHT_HAND
        };
        (done > 0).then(|| (format!("{done}/{total}"), color))
    }

    pub(super) fn page_header(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Lessons | Page::Songs => self.song_header(ui),
            Page::Scales => self.scale_header(ui),
            Page::Reading => self.reading_header(ui),
            Page::Metronome => self.metronome_header(ui),
            Page::Record => self.record_header(ui),
            Page::History => self.history_header(ui),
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
            ui.label(muted(song.meter_text()));
        });
        ui.label(muted(names.text(&song.intro)));
        self.voice_choice(ui, &song);
        self.key_choice(ui, &song);
        ui.add_space(4.0);
        self.exercise_controls(ui, &song);
    }

    /// Lets the user pick the instruments of a file with several voices.
    fn voice_choice(&mut self, ui: &mut Ui, song: &Song) {
        if song.voices.len() < 2 || self.open_file.is_none() {
            return;
        }
        let selected = |voices: &[Voice]| -> Vec<usize> {
            let voices = voices.iter().enumerate();
            voices.filter(|(_, v)| v.selected).map(|(i, _)| i).collect()
        };
        let before = selected(&song.voices);
        let mut voices = song.voices.clone();
        ui.horizontal(|ui| {
            ui.label("Gespielte Stimmen");
            let label = format!("{} von {}", before.len(), voices.len());
            ui.menu_button(label, |ui| {
                ui.label(muted("Welche Instrumente der Datei möchtest du spielen?"));
                ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                    for voice in &mut voices {
                        ui.checkbox(&mut voice.selected, &voice.label);
                    }
                });
            });
        });
        let after = selected(&voices);
        // At least one voice has to remain.
        if after != before && !after.is_empty() {
            self.choose_voices(after);
        }
    }

    /// Transposition and the way black keys are written.
    fn key_choice(&mut self, ui: &mut Ui, song: &Song) {
        if self.page != Page::Songs {
            return;
        }
        let Some(original) = self.original_song().cloned() else {
            return;
        };
        let names = self.names();
        // The key is only named if the tones clearly match the signature.
        let pitches = original.notes.iter().map(|n| (n.pitch, n.duration));
        let key = music::estimate_key(pitches).filter(|k| k.fifths == original.fifths);
        let accidentals = self.saved.accidentals;
        let label = |semitones: i32| {
            let text = match semitones {
                0 => "Original".to_owned(),
                n => transposition_text(n),
            };
            let Some(key) = &key else {
                return text;
            };
            let moved = key.transposed(semitones);
            let (_, spelling) = accidentals.apply(moved.fifths, moved.fifths);
            format!("{text} ({})", names.text(&moved.name(spelling)))
        };
        ui.horizontal(|ui| {
            ui.label("Tonart");
            let mut semitones = song.transposed;
            let options = original.transpositions().rev();
            if choice(ui, "transposition", &mut semitones, options, label) {
                self.transpose(semitones);
            }
            ui.label("Vorzeichen");
            let mut accidentals = accidentals;
            if choice(ui, "accidentals", &mut accidentals, Accidentals::ALL, |a| {
                a.label().to_owned()
            }) {
                self.choose_accidentals(accidentals);
            }
        });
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
        if song.sections.len() > MAX_SECTION_TABS {
            section_list(ui, song, &mut section, names);
        } else {
            ui.horizontal_wrapped(|ui| {
                for (index, part) in song.sections.iter().enumerate() {
                    ui.selectable_value(&mut section, Some(index), names.text(&part.name));
                }
                if song.sections.len() > 1 {
                    ui.selectable_value(&mut section, None, "Ganzes Stück");
                }
            });
        }
        if section != self.section {
            self.choose_section(section);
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
            self.print_menu(ui);
        });
        if self.mode != Mode::Wait {
            ui.horizontal_wrapped(|ui| self.tempo_controls(ui, song));
        }
        self.pc_keys_warning(ui, "Dieser Abschnitt enthält Töne");
    }

    /// Explains why an exercise cannot be played completely without a MIDI keyboard.
    fn pc_keys_warning(&self, ui: &mut Ui, subject: &str) {
        if !self.exceeds_pc_keys() {
            return;
        }
        let names = self.names();
        let text = format!(
            "Kein MIDI-Keyboard gefunden. {subject} außerhalb der Computertastatur, die nur von \
             {} bis {} reicht. Fehlende Töne kannst du unten auf der Klaviatur anklicken.",
            names.note(super::PC_LOWEST),
            names.note(super::PC_HIGHEST)
        );
        ui.label(RichText::new(text).color(theme::RIGHT_HAND));
    }

    /// Options and button for sheet music on paper.
    fn print_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("Als PDF", |ui| {
            ui.label(muted("Das ganze Stück als Notenblatt zum Drucken."));
            ui.checkbox(&mut self.saved.print.names, "Notennamen unter den Noten");
            ui.checkbox(&mut self.saved.print.fingers, "Fingersatz über den Noten");
            let save = Button::new("PDF speichern …");
            if ui.add_enabled(self.export.is_none(), save).clicked() {
                ui.close_menu();
                self.save_sheet();
            }
        });
    }

    fn save_sheet(&mut self) {
        let Some(song) = self.song() else {
            return;
        };
        let mut name = file_name(&self.names().text(&song.title));
        if song.transposed != 0 {
            name.push_str(&format!(" ({})", transposition_text(song.transposed)));
        }
        self.stop();
        let path = rfd::FileDialog::new()
            .add_filter("PDF-Datei", &["pdf"])
            .set_file_name(format!("{name}.pdf"))
            .save_file();
        if let Some(path) = path {
            self.export_sheet(path);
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
        let start = self.practice.start_beat;
        let bpm = song.timeline.bpm_at(start) * f64::from(self.saved.tempo_percent) / 100.0;
        let changes = if song.timeline.changes_tempo() {
            " am Anfang"
        } else {
            ""
        };
        let slider = Slider::new(&mut self.saved.tempo_percent, 30..=130)
            .suffix(" %")
            .text(format!("Tempo ({bpm:.0} Viertel pro Minute{changes})"));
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
        if plain && song.timeline.first_meter().pulse_len >= 1.0 {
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
        self.pc_keys_warning(ui, "Diese Note liegt");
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
             ein Stück im Modus \"Im Takt\", gibt es eine Taktanalyse. Sie bleibt unter \"Verlauf\" \
             erhalten. Ungespeicherte Aufnahmen gehen beim Schließen der App verloren.",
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
        let context = names.text(&format!("{}, {}", analysis.exercise, analysis.tempo));
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(title).strong());
            ui.label(muted(context));
        });
        ui.horizontal_wrapped(|ui| {
            self.tolerance_choice(ui);
            if ui.button("Analyse schließen").clicked() {
                self.analysed = None;
            }
        });
    }

    fn tolerance_choice(&mut self, ui: &mut Ui) {
        ui.label("Wertung");
        for option in Tolerance::ALL {
            ui.selectable_value(&mut self.saved.tolerance, option, option.label());
        }
    }

    fn exercise_name(&self, analysis: &Analysis) -> String {
        let names = Names {
            notation: self.saved.notation,
            fifths: analysis.spelling,
        };
        names.text(&analysis.exercise)
    }

    /// Choice of exercise and list of its sessions.
    fn history_header(&mut self, ui: &mut Ui) {
        ui.heading("Verlauf");
        ui.label(muted(
            "Hier bleiben deine Taktanalysen erhalten. Schalte beim Metronom oder im Modus \
             \"Im Takt\" den Haken \"Mitschneiden\" ein, dann kommt jeder Durchgang dazu.",
        ));
        let Some(mut exercise) = self.shown_exercise() else {
            return;
        };
        let options: Vec<(String, String)> = self
            .history
            .exercises()
            .into_iter()
            .map(|a| (a.exercise.clone(), self.exercise_name(a)))
            .collect();
        let selected = options.iter().find(|(key, _)| *key == exercise);
        let selected = selected.map_or_else(String::new, |(_, name)| name.clone());
        let before = exercise.clone();
        ui.horizontal(|ui| {
            ui.label("Übung");
            egui::ComboBox::from_id_salt("exercise")
                .selected_text(selected)
                .width(420.0)
                .height(420.0)
                .truncate()
                .show_ui(ui, |ui| {
                    for (key, name) in options {
                        ui.selectable_value(&mut exercise, key, name);
                    }
                });
        });
        if exercise != before {
            self.history_session = None;
        }
        self.history_exercise = Some(exercise.clone());
        ui.horizontal_wrapped(|ui| {
            self.tolerance_choice(ui);
            if self.history_session.is_some() && ui.button("Zurück zum Verlauf").clicked() {
                self.history_session = None;
            }
        });
        ui.separator();
        ScrollArea::vertical()
            .max_height(150.0)
            .min_scrolled_height(150.0)
            .auto_shrink([false, true])
            .show(ui, |ui| self.session_list(ui, &exercise));
    }

    fn session_list(&mut self, ui: &mut Ui, exercise: &str) {
        let tolerance = self.saved.tolerance.ms();
        let mut opened = None;
        let mut removed = None;
        let mut sessions: Vec<_> = self.history.of(exercise).collect();
        sessions.reverse();
        egui::Grid::new("sessions")
            .num_columns(5)
            .spacing([18.0, 6.0])
            .show(ui, |ui| {
                for session in sessions {
                    let percent = session.analysis.counts(tolerance).percent();
                    let is_open = self.history_session == Some(session.at);
                    ui.label(session.date());
                    ui.label(muted(&session.analysis.tempo));
                    let text = RichText::new(format!("{percent} % im Takt"));
                    ui.label(text.color(percent_color(percent)));
                    if ui.selectable_label(is_open, "Töne ansehen").clicked() {
                        opened = Some(session.at);
                    }
                    if ui.button("Löschen").clicked() {
                        removed = Some(session.at);
                    }
                    ui.end_row();
                }
            });
        if opened.is_some() {
            self.history_session = opened;
        }
        if let Some(at) = removed {
            if let Err(error) = self.history.remove(at) {
                self.warn(format!("{error:#}"));
            }
        }
    }

    /// Compares the latest session with the earlier ones.
    pub(super) fn history_feedback(&self, ui: &mut Ui) {
        let Some(exercise) = self.shown_exercise() else {
            return;
        };
        let tolerance = self.saved.tolerance.ms();
        let sessions = self.history.of(&exercise);
        let percents: Vec<u32> = sessions
            .map(|s| s.analysis.counts(tolerance).percent())
            .collect();
        let Some((latest, earlier)) = percents.split_last() else {
            return;
        };
        section_title(ui, "Letzter Durchgang");
        let text = RichText::new(format!("{latest} %"));
        ui.label(text.size(40.0).color(percent_color(*latest)));
        let (Some(first), Some(best)) = (earlier.first(), percents.iter().max()) else {
            ui.label(muted(
                "Ab dem zweiten Durchgang siehst du hier den Vergleich.",
            ));
            return;
        };
        for (label, value) in [
            ("Erster Durchgang", format!("{first} %")),
            ("Bester Durchgang", format!("{best} %")),
            ("Durchgänge", percents.len().to_string()),
        ] {
            ui.horizontal(|ui| {
                ui.label(muted(label));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(value);
                });
            });
        }
    }

    pub(super) fn analysis_feedback(&self, ui: &mut Ui) {
        let Some(analysis) = self.shown_analysis() else {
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

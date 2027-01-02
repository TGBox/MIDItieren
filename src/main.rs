// Release builds run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod app;
mod chart;
mod engrave;
mod fingering;
mod history;
mod lessons;
mod library;
mod midi_input;
mod music;
mod pdf;
mod practice;
mod reading;
mod recording;
mod rhythm;
mod scales;
mod score;
mod sheet;
mod song;
mod stage;
mod synth;
mod theme;
mod timeline;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([1250.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        app::APP_NAME,
        options,
        Box::new(|cc| {
            let songs = lessons::built_in()?;
            Ok(Box::new(app::MiditierenApp::new(cc, songs)))
        }),
    )
}

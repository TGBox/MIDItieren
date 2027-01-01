// Release builds run without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod lessons;
mod midi_input;
mod music;
mod practice;
mod song;
mod stage;
mod synth;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "MIDItieren",
        options,
        Box::new(|cc| {
            let songs = lessons::built_in()?;
            Ok(Box::new(app::MiditierenApp::new(cc, songs)))
        }),
    )
}

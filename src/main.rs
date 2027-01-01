fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "MIDItieren",
        options,
        Box::new(|_cc| Ok(Box::new(MiditierenApp::default()))),
    )
}

#[derive(Default)]
struct MiditierenApp;

impl eframe::App for MiditierenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("MIDItieren");
            ui.label("Hallo aus MIDItieren!");
        });
    }
}

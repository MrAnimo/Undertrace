use undertrace::gui::app::UndertraceApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Undertrace",
        options,
        Box::new(|_cc| Ok(Box::new(UndertraceApp::default()))),
    )
}

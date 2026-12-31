mod algorithms;
mod app;
mod export;
mod file_handler;
mod hashing;
mod ui;
mod verification;
mod workers;
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HashLab — калькулятор хешів")
            .with_inner_size([1120.0, 820.0])
            .with_min_inner_size([760.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "HashLab",
        options,
        Box::new(|cc| Ok(Box::new(app::HashLabApp::new(cc)))),
    )
}

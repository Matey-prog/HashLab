use crate::{
    app::{HashLabApp, Mode},
    file_handler,
};
pub fn show(ui: &mut egui::Ui, app: &mut HashLabApp) {
    ui.horizontal(|ui| {
        ui.selectable_value(&mut app.mode, Mode::Text, "Текст");
        ui.selectable_value(&mut app.mode, Mode::File, "Файл");
    });
    match app.mode {
        Mode::Text => {
            ui.add(
                egui::TextEdit::multiline(&mut app.text)
                    .hint_text("Введіть або вставте текст…")
                    .desired_rows(7)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} символів · {} байт UTF-8",
                    app.text.chars().count(),
                    app.text.len()
                ));
                if ui.button("Очистити").clicked() {
                    app.text.clear();
                }
            });
        }
        Mode::File => {
            if ui.button("Вибрати файл…").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    app.set_file(p)
                }
            }
            if let Some(f) = &app.file {
                ui.label(format!(
                    "{} · {}",
                    f.name,
                    file_handler::format_size(f.size)
                ));
                ui.label(f.path.display().to_string());
                ui.label(format!("Змінено: {}", f.modified));
            }
        }
    }
}

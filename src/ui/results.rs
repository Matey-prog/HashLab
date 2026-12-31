use crate::app::HashLabApp;
pub fn show(ui: &mut egui::Ui, app: &mut HashLabApp) {
    ui.heading("Результати");
    if app.results.is_empty() {
        ui.label("Результатів ще немає.");
        return;
    }
    ui.horizontal(|ui| {
        if ui.button("Копіювати всі").clicked() {
            ui.ctx().copy_text(
                app.results
                    .iter()
                    .map(|r| format!("{}  {}", r.algorithm.name(), r.hash))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        if ui.button("Експорт TXT…").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .set_file_name("hashlab-results.txt")
                .save_file()
            {
                if let Err(e) = crate::export::save(&p, &app.results, false) {
                    app.status = format!("Помилка експорту: {e}")
                }
            }
        }
        if ui.button("Експорт JSON…").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .set_file_name("hashlab-results.json")
                .save_file()
            {
                if let Err(e) = crate::export::save(&p, &app.results, true) {
                    app.status = format!("Помилка експорту: {e}")
                }
            }
        }
    });
    egui::ScrollArea::vertical()
        .max_height(240.)
        .show(ui, |ui| {
            egui::Grid::new("results").striped(true).show(ui, |ui| {
                ui.strong("Алгоритм");
                ui.strong("Хеш");
                ui.strong("Довжина");
                ui.strong("Час");
                ui.end_row();
                for r in &app.results {
                    ui.label(r.algorithm.name());
                    ui.monospace(&r.hash);
                    ui.label(format!("{} Б", r.bytes));
                    ui.label(format!("{} мс", r.elapsed_ms));
                    if ui.small_button("Копіювати").clicked() {
                        ui.ctx().copy_text(r.hash.clone())
                    }
                    ui.end_row();
                }
            })
        });
}

pub fn show(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.heading("HashLab");
        ui.label("Локальний калькулятор хешів");
    });
    ui.label("Обчислюйте контрольні суми та перевіряйте цілісність даних");
    ui.separator();
}

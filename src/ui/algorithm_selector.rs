use crate::{algorithms::Algorithm, app::HashLabApp};
pub fn show(ui: &mut egui::Ui, app: &mut HashLabApp) {
    ui.horizontal(|ui| {
        ui.label("Алгоритми");
        ui.text_edit_singleline(&mut app.search)
            .on_hover_text("Пошук алгоритму");
        if ui.button("Усі").clicked() {
            app.selected = Algorithm::ALL.into_iter().collect()
        }
        if ui.button("Жодного").clicked() {
            app.selected.clear()
        }
    });
    for group in [
        "MD",
        "SHA-1",
        "SHA-2",
        "SHA-3",
        "BLAKE2",
        "SHAKE",
        "Контрольні суми",
    ] {
        let items: Vec<_> = Algorithm::ALL
            .into_iter()
            .filter(|a| {
                a.group() == group && a.name().to_lowercase().contains(&app.search.to_lowercase())
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        ui.collapsing(group, |ui| {
            ui.horizontal_wrapped(|ui| {
                for a in items {
                    let mut on = app.selected.contains(&a);
                    if ui.checkbox(&mut on, a.name()).changed() {
                        if on {
                            app.selected.insert(a);
                        } else {
                            app.selected.remove(&a);
                        }
                    }
                    if matches!(a, Algorithm::Md5 | Algorithm::Sha1) {
                        ui.small("не для безпекових цілей");
                    }
                }
            });
        });
    }
    if app.selected.contains(&Algorithm::Shake128) || app.selected.contains(&Algorithm::Shake256) {
        ui.horizontal(|ui| {
            ui.label("SHAKE: байтів на виході");
            ui.add(egui::DragValue::new(&mut app.shake_len).range(1..=4096));
        });
    }
}

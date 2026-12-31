use crate::{
    algorithms::Algorithm,
    file_handler::{self, FileInfo},
    hashing::HashResult,
    workers::{self, Input, Worker},
};
use std::{collections::HashSet, path::PathBuf};
#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Text,
    File,
}
pub struct HashLabApp {
    pub mode: Mode,
    pub text: String,
    pub file: Option<FileInfo>,
    pub selected: HashSet<Algorithm>,
    pub search: String,
    pub shake_len: usize,
    pub buffer: usize,
    pub results: Vec<HashResult>,
    pub status: String,
    pub expected: String,
    pub dark: bool,
    pub worker: Option<Worker>,
    pub busy: bool,
}
impl HashLabApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::ui::settings::theme(&cc.egui_ctx, false);
        let mut selected = HashSet::new();
        selected.insert(Algorithm::Sha256);
        Self {
            mode: Mode::Text,
            text: String::new(),
            file: None,
            selected,
            search: String::new(),
            shake_len: 32,
            buffer: 1024 * 1024,
            results: Vec::new(),
            status: String::new(),
            expected: String::new(),
            dark: false,
            worker: None,
            busy: false,
        }
    }
    pub fn set_file(&mut self, p: PathBuf) {
        match file_handler::inspect(&p) {
            Ok(f) => {
                self.file = Some(f);
                self.mode = Mode::File;
                self.status.clear()
            }
            Err(e) => self.status = format!("Не вдалося відкрити файл: {e}"),
        }
    }
    fn calculate(&mut self) {
        if self.selected.is_empty() {
            self.status = "Виберіть хоча б один алгоритм.".into();
            return;
        }
        let input = match self.mode {
            Mode::Text => Input::Text(self.text.clone()),
            Mode::File => match &self.file {
                Some(f) => Input::File(f.path.clone()),
                None => {
                    self.status = "Спочатку виберіть файл.".into();
                    return;
                }
            },
        };
        self.worker = Some(workers::start(
            input,
            self.selected.iter().copied().collect(),
            self.shake_len,
            self.buffer,
        ));
        self.busy = true;
        self.status = "Обчислення…".into();
        self.results.clear()
    }
}
impl eframe::App for HashLabApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dropped = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .next()
        });
        if let Some(p) = dropped {
            self.set_file(p)
        }
        if let Some(w) = &self.worker {
            if let Ok(msg) = w.rx.try_recv() {
                match msg {
                    Ok(v) => {
                        self.results = v;
                        self.status = "Готово".into()
                    }
                    Err(e) => self.status = e,
                }
                self.worker = None;
                self.busy = false
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                crate::ui::header::show(ui);
                if ui
                    .button(if self.dark {
                        "Світла тема"
                    } else {
                        "Темна тема"
                    })
                    .clicked()
                {
                    self.dark = !self.dark;
                    crate::ui::settings::theme(ctx, self.dark)
                }
            })
        });
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{ui.heading("Джерело даних");crate::ui::input::show(ui,self);ui.separator();crate::ui::algorithm_selector::show(ui,self);ui.horizontal(|ui|{ui.label("Буфер читання");ui.add(egui::DragValue::new(&mut self.buffer).range(4096..=16*1024*1024).speed(4096));ui.label("байт");});ui.add_enabled_ui(!self.busy,|ui|{if ui.button("Обчислити хеші").clicked(){self.calculate()}});if self.busy{ui.spinner();}ui.label(&self.status);ui.separator();crate::ui::results::show(ui,self);ui.separator();ui.heading("Перевірка хешу");ui.label("Очікуване значення (порівняння без урахування регістру)");ui.text_edit_singleline(&mut self.expected);if !self.expected.trim().is_empty(){if let Some(r)=self.results.first(){let ok=crate::verification::compare(&self.expected,&r.hash);ui.colored_label(if ok{egui::Color32::DARK_GREEN}else{egui::Color32::RED},if ok{"Збіг — значення відповідає першому результату"}else{"Немає збігу з першим результатом"});}}ui.small("Усі операції виконуються локально. MD5 і SHA-1 не призначені для безпекових застосувань.");});});
    }
}

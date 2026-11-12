mod challenges;
pub mod overview;
pub mod strings;

use crate::app::AppContext;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("memory");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Memoria y ownership",
    title: "Memory & Ownership",
    tabs: &[("Overview", 0), ("String vs &str", 1)],
    code_lab_tab: 2,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Memory {
    tab: usize,
    code_lab: CodeLab,
}

impl Session for Memory {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if self.in_code_lab() {
            self.code_lab.show(ui, app, ID.0, CHALLENGES);
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => strings::mostrar_teoria_string_y_str(ui, app),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

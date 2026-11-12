//! Sesión 1 — Rust Foundations: ecosistema, Cargo y crates.io.

mod code_lab;
mod entorno;

use eframe::egui;

use crate::app::AppContext;
use crate::app::layout::navigation;
use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use crate::tools::crates_explorer::CratesExplorer;

pub const ID: SessionId = SessionId("foundations");

const TAB_ECOSYSTEM: usize = 0;
const TAB_CODE_LAB: usize = 1;
const TAB_CRATES: usize = 2;

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Rust Foundations",
    title: "Rust Foundations",
    tabs: &[("Rust Ecosystem", TAB_ECOSYSTEM), ("Crates", TAB_CRATES)],
    code_lab_tab: TAB_CODE_LAB,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Foundations {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
    crates: CratesExplorer,
}

impl Session for Foundations {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn always_dark(&self) -> bool {
        // El explorador de crates.io conserva su estilo oscuro de herramienta.
        self.in_code_lab() || self.tab == TAB_CRATES
    }

    fn show_top_nav(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if let Some(tab) = navigation::session_top_nav(ui, app, &META, self.tab) {
            self.tab = tab;
            // Las pestañas de esta sesión animan su entrada: se reinicia el reloj.
            app.ui.anim_trigger = ui.input(|i| i.time);
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        match self.tab {
            TAB_CODE_LAB => code_lab::show(ui, app, &mut self.code_lab, &mut self.quiz),
            TAB_CRATES => self.crates.show(ui, app),
            _ => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    entorno::mostrar_pilares_entorno_contenido(ui, app);
                });
            }
        }
    }
}

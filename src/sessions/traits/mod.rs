mod challenges;
pub mod estandar;
pub mod info;
pub mod polimorfismo;

use crate::app::AppContext;
use crate::ui::Colors;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("traits");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Traits",
    title: "Traits y Polimorfismo",
    tabs: &[
        ("Traits Estándar & derive", 0),
        ("Polimorfismo (dyn Trait)", 1),
        ("Info & Guía de Traits", 2),
    ],
    code_lab_tab: 3,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Traits {
    tab: usize,
    code_lab: CodeLab,
}

impl Session for Traits {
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
                let orange = Colors::accent();
                let cyan = Colors::accent_alt();
                let texto = Colors::text();
                ui.add_space(10.0);
                match self.tab {
                    0 => estandar::mostrar_tab_estandar(ui, app, orange, cyan, texto),
                    1 => polimorfismo::mostrar_tab_polimorfismo(ui, app, orange, cyan, texto),
                    _ => info::mostrar_traits_info(ui, app, orange, cyan, texto),
                }
                ui.add_space(20.0);
            });
    }
}

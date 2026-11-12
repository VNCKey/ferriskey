mod manifiesto;
mod perfiles;
mod resumen;
mod toolchain;
mod verificacion;

use crate::app::AppContext;
use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::foundations::code_lab::manifiesto::mostrar_reto_2_cargotoml;
use crate::sessions::foundations::code_lab::perfiles::{
    mostrar_reto_3_debug_release, mostrar_reto_4_optimizacion,
};
use crate::sessions::foundations::code_lab::resumen::mostrar_reto_6_resumen;
use crate::sessions::foundations::code_lab::toolchain::mostrar_reto_5_toolchain;
use crate::sessions::foundations::code_lab::verificacion::mostrar_reto_1_verificacion;
use crate::ui::TextSize;
use eframe::egui;

/// Número de retos del Code Lab de esta sesión.
const TOTAL_RETOS: usize = 6;

/// Code Lab de Foundations: cada reto tiene instrucciones interactivas propias.
pub fn show(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    code_lab: &mut CodeLab,
    quiz: &mut [Option<usize>; 5],
) {
    code_lab.show_custom(
        ui,
        app,
        super::ID.0,
        TOTAL_RETOS,
        |ui, app, step, orange, cyan| {
            let text_col = egui::Color32::from_rgb(205, 215, 230);
            let bullet_col = egui::Color32::from_rgb(140, 160, 190);

            ui.add_space(4.0);
            match step {
                0 => mostrar_reto_1_verificacion(ui, app, orange, cyan, text_col, bullet_col),
                1 => mostrar_reto_2_cargotoml(ui, app, orange, cyan, text_col, bullet_col),
                2 => mostrar_reto_3_debug_release(ui, app, orange, cyan, text_col, bullet_col),
                3 => mostrar_reto_4_optimizacion(ui, app, orange, cyan, text_col, bullet_col),
                4 => mostrar_reto_5_toolchain(ui, app, orange, cyan, text_col, bullet_col),
                _ => mostrar_reto_6_resumen(ui, quiz, orange, cyan, text_col, bullet_col),
            }
        },
    );
}

pub(crate) fn boton_archivo_codelab(
    ui: &mut egui::Ui,
    habilitado: bool,
    activo: bool,
    cyan: egui::Color32,
    archivo: &str,
) -> egui::Response {
    let label = format!("Mostrar archivo {archivo}");
    let label_galley = ui.painter().layout_no_wrap(
        label.clone(),
        egui::FontId::proportional(TextSize::CAPTION),
        egui::Color32::WHITE,
    );
    let button_width = (label_galley.size().x + 44.0)
        .max(196.0)
        .min(ui.available_width());
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(button_width, 28.0),
        if habilitado {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let fill = if !habilitado {
        egui::Color32::from_rgb(18, 22, 30)
    } else if pressed {
        egui::Color32::from_rgb(25, 64, 78)
    } else if hovered || activo {
        egui::Color32::from_rgb(22, 52, 68)
    } else {
        egui::Color32::from_rgb(16, 28, 40)
    };
    let stroke = if !habilitado {
        egui::Color32::from_rgb(31, 39, 53)
    } else if hovered || activo {
        cyan
    } else {
        egui::Color32::from_rgb(48, 92, 112)
    };
    let text_color = if !habilitado {
        egui::Color32::from_rgb(75, 88, 108)
    } else if hovered || activo {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(205, 225, 235)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(5),
        fill,
        egui::Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    );

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 17.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    let img_file = egui::Image::new(crate::assets::icons::FILE)
        .fit_to_exact_size(egui::vec2(14.0, 14.0))
        .tint(if habilitado {
            cyan
        } else {
            egui::Color32::from_rgb(75, 88, 108)
        });
    img_file.paint_at(ui, icon_rect);

    ui.painter().text(
        egui::pos2(rect.left() + 30.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(TextSize::CAPTION),
        text_color,
    );

    response.on_hover_text(if habilitado {
        format!("Seleccionar {archivo} y cargarlo en el editor")
    } else {
        "Selecciona un proyecto Cargo para habilitar esta acción".to_string()
    })
}

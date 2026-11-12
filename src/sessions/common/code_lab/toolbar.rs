use crate::ui::TextSize;
use eframe::egui;

pub fn boton_guardar_toolbar(
    ui: &mut egui::Ui,
    habilitado: bool,
    accent: egui::Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(70.0, 26.0),
        if habilitado {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let fill = if !habilitado {
        egui::Color32::from_rgb(16, 21, 29)
    } else if pressed {
        egui::Color32::from_rgb(105, 62, 25)
    } else if hovered {
        egui::Color32::from_rgb(62, 43, 24)
    } else {
        egui::Color32::from_rgb(32, 27, 21)
    };
    let border = if !habilitado {
        egui::Color32::from_rgb(38, 48, 62)
    } else if hovered || pressed {
        accent
    } else {
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 105)
    };
    let text_color = if !habilitado {
        egui::Color32::from_rgb(85, 98, 115)
    } else if hovered || pressed {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(255, 190, 90)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(4),
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "Guardar",
        egui::FontId::proportional(TextSize::CAPTION),
        text_color,
    );

    response
}

pub fn boton_icono_toolbar(
    ui: &mut egui::Ui,
    img: egui::Image,
    activo: bool,
    color_activo: egui::Color32,
    tooltip: &str,
) -> egui::Response {
    boton_icono_toolbar_estado(ui, img, activo, color_activo, true, tooltip)
}

pub fn boton_icono_toolbar_estado(
    ui: &mut egui::Ui,
    img: egui::Image,
    activo: bool,
    color_activo: egui::Color32,
    habilitado: bool,
    tooltip: &str,
) -> egui::Response {
    let sense = if habilitado {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 26.0), sense);
    let is_hovered = response.hovered();
    let is_down = response.is_pointer_button_down_on();

    // Fondo interactivo
    let bg_color = if !habilitado {
        egui::Color32::from_rgb(14, 19, 28)
    } else if is_down {
        egui::Color32::from_rgb(34, 46, 68)
    } else if activo {
        egui::Color32::from_rgb(26, 36, 54)
    } else if is_hovered {
        egui::Color32::from_rgb(24, 32, 48)
    } else {
        egui::Color32::from_rgb(16, 22, 32)
    };

    // Borde interactivo
    let border_stroke = if !habilitado {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 39, 53))
    } else if activo {
        egui::Stroke::new(1.0, color_activo)
    } else if is_hovered {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 95, 135))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 54, 80))
    };

    // Color del icono SVG (se ilumina suavemente en hover o activo)
    let icon_tint = if !habilitado {
        egui::Color32::from_rgb(75, 88, 106)
    } else if activo || is_hovered {
        color_activo
    } else {
        egui::Color32::from_rgb(160, 180, 205)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(4),
        bg_color,
        border_stroke,
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0));
    img.tint(icon_tint).paint_at(ui, icon_rect);

    response.on_hover_text(tooltip)
}

pub fn boton_guia_destacado(
    ui: &mut egui::Ui,
    img: egui::Image,
    accent_color: egui::Color32,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 26.0), egui::Sense::click());
    let is_hovered = response.hovered();
    let is_down = response.is_pointer_button_down_on();

    // Pulso de resalte suave basado en el tiempo
    let time = ui.input(|i| i.time);
    let pulse = ((time * 3.0).sin() * 0.5 + 0.5) as f32; // oscila suavemente entre 0.0 y 1.0

    let bg_color = if is_down {
        egui::Color32::from_rgb(45, 35, 20)
    } else if is_hovered {
        egui::Color32::from_rgb(40, 30, 15)
    } else {
        egui::Color32::from_rgb(26, 22, 16)
    };

    // Borde ámbar/dorado con brillo sutil
    let border_color = if is_hovered {
        accent_color
    } else {
        egui::Color32::from_rgb(
            (180.0 + 75.0 * pulse) as u8,
            (120.0 + 50.0 * pulse) as u8,
            (30.0 + 30.0 * pulse) as u8,
        )
    };

    let border_stroke = egui::Stroke::new(if is_hovered { 1.5 } else { 1.2 }, border_color);

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(4),
        bg_color,
        border_stroke,
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0));
    img.tint(if is_hovered {
        accent_color
    } else {
        egui::Color32::from_rgb(255, 200, 120)
    })
    .paint_at(ui, icon_rect);

    // Circulito badge posicionado justo en la esquina superior derecha del borde, con efecto de
    // parpadeo (blink)
    // oscilación de parpadeo entre 0.0 y 1.0
    let blink_alpha = ((time * 4.5).sin() * 0.5 + 0.5) as f32;
    let badge_center = egui::pos2(rect.max.x - 1.0, rect.min.y + 1.0);

    // Halo exterior tenue que se expande al parpadear
    let halo_alpha = (blink_alpha * 90.0) as u8;
    ui.painter().circle_filled(
        badge_center,
        4.5 + 1.5 * blink_alpha,
        egui::Color32::from_rgba_unmultiplied(
            accent_color.r(),
            accent_color.g(),
            accent_color.b(),
            halo_alpha,
        ),
    );

    // Núcleo brillante que parpadea
    let core_alpha = (140.0 + 115.0 * blink_alpha) as u8;
    ui.painter().circle_filled(
        badge_center,
        3.5,
        egui::Color32::from_rgba_unmultiplied(
            accent_color.r(),
            accent_color.g(),
            accent_color.b(),
            core_alpha,
        ),
    );

    // Borde fino oscuro alrededor del punto para que destaque sobre cualquier fondo
    ui.painter().circle_stroke(
        badge_center,
        3.5,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(10, 14, 22)),
    );

    // Forzar repaint mientras este botón esté visible para mantener el parpadeo en vivo
    ui.ctx().request_repaint();

    response.on_hover_text(tooltip)
}

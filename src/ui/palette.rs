//! Paletas de color y modo de apariencia (oscuro / claro).
//!
//! Cada color de la interfaz es un **rol** (fondo, superficie, texto, acento…)
//! con un valor por paleta. Las vistas piden el rol con `Colors::text()` y
//! obtienen el valor del modo activo, así que cambiar de modo no obliga a
//! tocar ninguna vista.
//!
//! Algunas zonas (Code Lab, terminal, portada) se dibujan siempre con la
//! paleta oscura mediante [`always_dark`]: son áreas de código cuyo resaltado
//! de sintaxis está pensado para fondo oscuro.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

pub use crate::core::preferences::ThemeMode;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

/// Paleta que corresponde a un modo.
pub fn palette_for(mode: ThemeMode) -> &'static Palette {
    match mode {
        ThemeMode::NocheRust => &NOCHE_RUST,
        ThemeMode::Papel => &PAPEL,
    }
}

/// Valor de cada rol de color en una paleta.
#[derive(Debug)]
pub struct Palette {
    pub is_dark: bool,
    /// Barra lateral, superior y de estado.
    pub bg_app: Color32,
    /// Fondo del panel central.
    pub bg_canvas: Color32,
    /// Tarjetas, tablas y campos.
    pub surface: Color32,
    /// Superficie hundida, más profunda que el lienzo.
    pub surface_sunken: Color32,
    /// Superficie elevada: chips, etiquetas, filas alternas.
    pub surface_alt: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub nav_hover: Color32,
    pub nav_selected: Color32,
    pub nav_pressed: Color32,
    /// Títulos y texto destacado.
    pub text_strong: Color32,
    /// Texto corrido.
    pub text: Color32,
    /// Texto de apoyo.
    pub text_muted: Color32,
    /// Pistas, metadatos y texto deshabilitado.
    pub text_dim: Color32,
    /// Acento principal: lo activo y la acción principal.
    pub accent: Color32,
    /// Acento atenuado para resaltados secundarios.
    pub accent_soft: Color32,
    /// Acento secundario: código en línea, enlaces e información.
    pub accent_alt: Color32,
    /// Texto sobre un fondo de color `accent`.
    pub on_accent: Color32,
    /// Fondo de bloques de código, a juego con [`syntax_theme`].
    pub code_bg: Color32,
    /// Fondo de los chips de código en línea.
    pub code_inline_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub const NOCHE_RUST: Palette = Palette {
    is_dark: true,
    bg_app: hex(0x0C1016),
    bg_canvas: hex(0x10151D),
    surface: hex(0x161D28),
    surface_sunken: hex(0x0B0F15),
    surface_alt: hex(0x1A2433),
    border: hex(0x1F2937),
    border_strong: hex(0x2A3646),
    nav_hover: hex(0x151C26),
    nav_selected: hex(0x1A2330),
    nav_pressed: hex(0x202B3A),
    text_strong: hex(0xFFFFFF),
    text: hex(0xDCE3EC),
    text_muted: hex(0xA3B1C4),
    text_dim: hex(0x8392A7),
    accent: hex(0xFF9D42),
    accent_soft: hex(0xE8A15C),
    accent_alt: hex(0x8CCBF2),
    on_accent: hex(0x1B1206),
    code_bg: hex(0x0B0F15),
    code_inline_bg: hex(0x1A2433),
    success: hex(0x4CC38A),
    warning: hex(0xF2B84B),
    danger: hex(0xF2706B),
    info: hex(0x6AB0F3),
};

pub const PAPEL: Palette = Palette {
    is_dark: false,
    bg_app: hex(0xF2EEE7),
    bg_canvas: hex(0xFAF8F4),
    surface: hex(0xFFFFFF),
    surface_sunken: hex(0xF4F0E9),
    surface_alt: hex(0xEDE7DD),
    border: hex(0xE4DED4),
    border_strong: hex(0xD3CABB),
    nav_hover: hex(0xE9E3D9),
    nav_selected: hex(0xFFFFFF),
    nav_pressed: hex(0xE2DBCF),
    text_strong: hex(0x1B1915),
    text: hex(0x2E2A25),
    text_muted: hex(0x5A544C),
    text_dim: hex(0x6E675E),
    accent: hex(0xA8400E),
    accent_soft: hex(0xA8400E),
    accent_alt: hex(0x1A6396),
    on_accent: hex(0xFFFFFF),
    code_bg: hex(0xF4F0E9),
    code_inline_bg: hex(0xF3EBE1),
    success: hex(0x1E7A4C),
    warning: hex(0x8A5A00),
    danger: hex(0xB42318),
    info: hex(0x1D5FA0),
};

static MODE: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// Profundidad de anidamiento de [`always_dark`] en el hilo de la interfaz.
    static FORCED_DARK: Cell<u32> = const { Cell::new(0) };
}

/// Modo elegido por el usuario.
pub fn mode() -> ThemeMode {
    match MODE.load(Ordering::Relaxed) {
        1 => ThemeMode::Papel,
        _ => ThemeMode::NocheRust,
    }
}

/// Paleta con la que se debe dibujar ahora mismo.
pub fn current() -> &'static Palette {
    if FORCED_DARK.with(Cell::get) > 0 {
        &NOCHE_RUST
    } else {
        palette_for(mode())
    }
}

/// Nombre del tema de resaltado del modo oscuro (Brasa), sea cual sea el modo activo.
pub fn syntax_theme_dark() -> &'static str {
    "brasa"
}

/// Nombre del tema de resaltado de syntect (de los que trae por defecto)
/// que corresponde a la paleta activa.
pub fn syntax_theme() -> &'static str {
    if current().is_dark {
        syntax_theme_dark()
    } else {
        "base16-ocean.light"
    }
}

/// Cambia el modo y actualiza los estilos de egui.
pub fn set_mode(ctx: &egui::Context, mode: ThemeMode) {
    MODE.store(
        match mode {
            ThemeMode::NocheRust => 0,
            ThemeMode::Papel => 1,
        },
        Ordering::Relaxed,
    );
    let visuals = visuals(palette_for(mode));
    ctx.all_styles_mut(|style| style.visuals = visuals.clone());
    ctx.request_repaint();
}

/// Dibuja `add_contents` con la paleta oscura, sea cual sea el modo.
pub fn always_dark<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            FORCED_DARK.with(|depth| depth.set(depth.get().saturating_sub(1)));
        }
    }

    FORCED_DARK.with(|depth| depth.set(depth.get() + 1));
    let _guard = Guard;
    ui.scope(|ui| {
        ui.style_mut().visuals = visuals(&NOCHE_RUST);
        add_contents(ui)
    })
    .inner
}

/// Estilo de los widgets estándar de egui (botones, campos, scroll, ventanas)
/// construido a partir de una paleta.
pub fn visuals(p: &Palette) -> egui::Visuals {
    let mut v = if p.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.bg_canvas;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border_strong);
    v.extreme_bg_color = p.surface_sunken;
    v.faint_bg_color = p.surface_alt;
    v.code_bg_color = p.code_inline_bg;
    v.hyperlink_color = p.accent_alt;
    v.warn_fg_color = p.warning;
    v.error_fg_color = p.danger;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent);

    let radius = CornerRadius::same(8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.surface;
    w.noninteractive.weak_bg_fill = p.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.bg_fill = p.surface_alt;
    w.inactive.weak_bg_fill = p.surface_alt;
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.bg_fill = p.nav_pressed;
    w.hovered.weak_bg_fill = p.nav_pressed;
    w.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text_strong);
    w.active.bg_fill = p.nav_selected;
    w.active.weak_bg_fill = p.nav_selected;
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.0, p.text_strong);
    w.open.weak_bg_fill = p.surface_alt;
    for state in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        state.corner_radius = radius;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.039_28 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Todo texto debe leerse sobre cualquier fondo de su paleta (WCAG AA, 4.5:1).
    #[test]
    fn text_roles_meet_contrast_on_every_background() {
        for (nombre, p) in [("Noche Rust", &NOCHE_RUST), ("Papel", &PAPEL)] {
            let textos = [
                ("text_strong", p.text_strong),
                ("text", p.text),
                ("text_muted", p.text_muted),
                ("text_dim", p.text_dim),
                ("accent", p.accent),
                ("accent_alt", p.accent_alt),
            ];
            let fondos = [
                ("bg_app", p.bg_app),
                ("bg_canvas", p.bg_canvas),
                ("surface", p.surface),
                ("surface_alt", p.surface_alt),
                ("code_inline_bg", p.code_inline_bg),
            ];
            for (t, tc) in textos {
                for (f, fc) in fondos {
                    let ratio = contrast(tc, fc);
                    assert!(ratio >= 4.5, "{nombre}: {t} sobre {f} = {ratio:.2}:1");
                }
            }
            let sobre_acento = contrast(p.on_accent, p.accent);
            assert!(
                sobre_acento >= 4.5,
                "{nombre}: on_accent = {sobre_acento:.2}:1"
            );
        }
    }
}

#[cfg(test)]
mod syntax_tests {
    #[test]
    fn syntax_themes_exist_in_syntect_defaults() {
        let themes = crate::ui::code_editor::cargar_temas();
        for name in ["brasa", "base16-ocean.light"] {
            assert!(themes.themes.contains_key(name), "falta el tema {name}");
        }
    }
}

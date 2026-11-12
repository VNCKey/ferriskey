//! Fuentes de la aplicación y pesos tipográficos.
//!
//! egui trae por defecto Ubuntu **Light** y ninguna negrita: `RichText::strong()`
//! solo cambia el color. Aquí se registran tres pesos reales de Ubuntu (Regular
//! para el texto corrido, Medium para énfasis y Bold para títulos) y una
//! fuente de respaldo del sistema para símbolos Unicode.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, RichText};

const REGULAR: &str = "Ubuntu-Regular";
const MEDIUM: &str = "Ubuntu-Medium";
const BOLD: &str = "Ubuntu-Bold";
const FALLBACK: &str = "unicode_fallback";

/// Familia para énfasis: etiquetas, pestañas, títulos de tarjeta.
pub fn medium() -> FontFamily {
    FontFamily::Name(MEDIUM.into())
}

/// Familia para títulos.
pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Pesos tipográficos sobre `RichText`.
///
/// Llámalos **después** de `.font(...)`, porque `.font` también fija la familia.
pub trait RichTextExt {
    /// Peso Bold.
    fn bold(self) -> Self;
    /// Lo que se esperaba de `.emphasis()`: peso Medium y color destacado.
    fn emphasis(self) -> Self;
}

impl RichTextExt for RichText {
    fn bold(self) -> Self {
        self.family(bold())
    }

    fn emphasis(self) -> Self {
        self.family(medium()).strong()
    }
}

/// Registra las fuentes en el contexto. Se llama una vez al arrancar.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (nombre, bytes) in [
        (REGULAR, crate::assets::fonts::UBUNTU_REGULAR),
        (MEDIUM, crate::assets::fonts::UBUNTU_MEDIUM),
        (BOLD, crate::assets::fonts::UBUNTU_BOLD),
    ] {
        fonts
            .font_data
            .insert(nombre.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    // Respaldo de egui (emojis e iconos) tras la fuente principal de cada familia.
    let respaldo = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    // Regular pasa a ser la fuente por defecto, por delante de Ubuntu Light.
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, REGULAR.to_owned());
    for nombre in [MEDIUM, BOLD] {
        let mut lista = vec![nombre.to_owned()];
        lista.extend(respaldo.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(nombre.into()), lista);
    }

    if let Some(bytes) = fuente_de_respaldo_del_sistema() {
        fonts
            .font_data
            .insert(FALLBACK.to_owned(), Arc::new(FontData::from_owned(bytes)));
        for lista in fonts.families.values_mut() {
            lista.push(FALLBACK.to_owned());
        }
    } else {
        tracing::warn!("No se encontró una fuente de respaldo para símbolos Unicode");
    }

    ctx.set_fonts(fonts);
}

/// Fuente del sistema con símbolos que no incluyen las de egui (p. ej. 🦀).
fn fuente_de_respaldo_del_sistema() -> Option<Vec<u8>> {
    let candidatos: &[&str] = if cfg!(target_os = "windows") {
        &[
            "C:\\Windows\\Fonts\\seguiemj.ttf",
            "C:\\Windows\\Fonts\\seguisym.ttf",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/System/Library/Fonts/Apple Color Emoji.ttc",
            "/System/Library/Fonts/Apple Symbols.ttf",
        ]
    } else {
        &[
            "/usr/share/fonts/truetype/ancient-scripts/Symbola_hint.ttf",
            "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
        ]
    };
    candidatos.iter().find_map(|ruta| std::fs::read(ruta).ok())
}

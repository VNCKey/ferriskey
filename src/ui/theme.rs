use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, TextStyle};

use super::{fonts, palette};

/// Colores de la interfaz, por rol. Cada función devuelve el valor del modo
/// de apariencia activo (ver [`palette`]).
pub struct Colors;

#[allow(
    dead_code,
    reason = "la paleta se define completa aunque no todos los roles se usen todavía"
)]
impl Colors {
    pub fn bg_app() -> Color32 {
        palette::current().bg_app
    }
    pub fn bg_canvas() -> Color32 {
        palette::current().bg_canvas
    }
    pub fn surface() -> Color32 {
        palette::current().surface
    }
    pub fn surface_sunken() -> Color32 {
        palette::current().surface_sunken
    }
    pub fn surface_alt() -> Color32 {
        palette::current().surface_alt
    }
    pub fn border() -> Color32 {
        palette::current().border
    }
    pub fn border_strong() -> Color32 {
        palette::current().border_strong
    }
    pub fn nav_hover() -> Color32 {
        palette::current().nav_hover
    }
    pub fn nav_selected() -> Color32 {
        palette::current().nav_selected
    }
    pub fn nav_pressed() -> Color32 {
        palette::current().nav_pressed
    }
    pub fn text_strong() -> Color32 {
        palette::current().text_strong
    }
    pub fn text() -> Color32 {
        palette::current().text
    }
    pub fn text_muted() -> Color32 {
        palette::current().text_muted
    }
    pub fn text_dim() -> Color32 {
        palette::current().text_dim
    }
    pub fn accent() -> Color32 {
        palette::current().accent
    }
    pub fn accent_soft() -> Color32 {
        palette::current().accent_soft
    }
    pub fn accent_alt() -> Color32 {
        palette::current().accent_alt
    }
    pub fn on_accent() -> Color32 {
        palette::current().on_accent
    }
    pub fn code_bg() -> Color32 {
        palette::current().code_bg
    }
    pub fn code_inline_bg() -> Color32 {
        palette::current().code_inline_bg
    }
    pub fn success() -> Color32 {
        palette::current().success
    }
    pub fn warning() -> Color32 {
        palette::current().warning
    }
    pub fn danger() -> Color32 {
        palette::current().danger
    }
    pub fn info() -> Color32 {
        palette::current().info
    }

    /// `color` con opacidad `alpha` (0-255), sin premultiplicar.
    pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    }
}

/// Escala tipográfica: los únicos tamaños de texto de la aplicación.
///
/// Cada paso tiene un uso. Un salto de medio píxel no crea jerarquía; para
/// distinguir niveles cambia de paso y, si hace falta, de peso o de color.
/// Antes había 19 tamaños distintos repartidos por las vistas.
pub struct TextSize;

impl TextSize {
    /// Pies, metadatos, etiquetas de chips y badges.
    pub const CAPTION: f32 = 11.5;
    /// Texto de apoyo, celdas de tabla, código en línea.
    pub const SMALL: f32 = 12.5;
    /// Texto corrido.
    pub const BODY: f32 = 13.5;
    /// Entradilla, título de tarjeta, título de la barra superior.
    pub const LEAD: f32 = 15.0;
    /// Subtítulos de sección.
    pub const SUBHEADING: f32 = 17.0;
    /// Títulos de sección y de reto.
    pub const HEADING: f32 = 20.0;
    /// Título de sesión y logotipo.
    pub const TITLE: f32 = 24.0;
    /// Títulos destacados; título de la portada en ventanas estrechas.
    pub const DISPLAY: f32 = 28.0;
    /// Título principal de la portada. Solo aparece una vez en toda la app.
    pub const HERO: f32 = 44.0;
}

/// Fuentes con nombre para los usos más comunes de la escala.
pub struct Typography;

impl Typography {
    pub fn session_title() -> FontId {
        FontId::proportional(TextSize::TITLE)
    }
    pub fn heading() -> FontId {
        FontId::proportional(TextSize::HEADING)
    }
    pub fn card_title() -> FontId {
        FontId::proportional(TextSize::LEAD)
    }
    pub fn body() -> FontId {
        FontId::proportional(TextSize::BODY)
    }
    pub fn body_small() -> FontId {
        FontId::proportional(TextSize::SMALL)
    }
    pub fn code() -> FontId {
        FontId::monospace(TextSize::SMALL)
    }
    pub fn code_small() -> FontId {
        FontId::monospace(TextSize::CAPTION)
    }
}

/// Constantes de geometría y espaciado
pub struct Spacing;

impl Spacing {
    pub const ROUND_SM: u8 = 4;
    pub const ROUND_MD: u8 = 8;

    pub fn card_margin() -> Margin {
        Margin::same(12)
    }

    pub fn card_rounding() -> CornerRadius {
        CornerRadius::same(Self::ROUND_MD)
    }

    pub fn card_stroke() -> Stroke {
        Stroke::new(1.0, Colors::border())
    }
}

/// Aplica la escala tipográfica a los estilos de texto de egui.
///
/// Así `ui.heading()`, `ui.label()` y los botones estándar usan la escala y
/// los pesos de la app sin que cada vista lo repita.
pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(TextSize::CAPTION)),
            (TextStyle::Body, FontId::proportional(TextSize::BODY)),
            (
                TextStyle::Button,
                FontId::new(TextSize::BODY, fonts::medium()),
            ),
            (TextStyle::Monospace, FontId::monospace(TextSize::SMALL)),
            (
                TextStyle::Heading,
                FontId::new(TextSize::HEADING, fonts::bold()),
            ),
        ]
        .into();
    });
}

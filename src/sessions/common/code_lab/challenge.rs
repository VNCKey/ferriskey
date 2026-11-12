//! Retos del Code Lab: los datos que describen un reto y cómo se dibujan.

use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;
use syntect::highlighting::Theme;
use syntect::parsing::SyntaxSet;

use crate::app::AppContext;
use crate::app::state::Verdict;
use crate::ui::Colors;
use crate::ui::text::codigo_resaltado_bloque;

/// Un paso práctico del Code Lab.
#[derive(Debug)]
pub struct Challenge {
    pub title: &'static str,
    pub category: &'static str,
    pub subtitle: &'static str,
    /// Explicación del reto. Si hay [`Guide`], cada párrafo (separado por una
    /// línea en blanco) acompaña al paso que ocupa la misma posición.
    pub explanation: &'static str,
    /// Lo que el estudiante debe hacer en el editor.
    pub task: &'static str,
    /// Código de referencia que se muestra bajo la práctica.
    pub example: &'static str,
    /// Etiquetas temáticas; si está vacío se muestra el subtítulo.
    pub tags: &'static [&'static str],
    /// Ayudas opcionales: pistas, solución, criterios y código inicial.
    pub support: Support,
    pub kind: ChallengeKind,
}

/// Dibujo adicional que un reto puede añadir bajo su enunciado.
pub type ChallengeExtra = fn(&mut egui::Ui, &mut AppContext);

/// Ayudas de un reto. Todo es opcional: un reto sin pistas ni solución
/// simplemente no muestra esas pestañas, así que cada sesión puede ampliarse
/// a su ritmo con `Support { hints: &[..], ..Support::NONE }`.
#[derive(Debug, Clone, Copy)]
pub struct Support {
    /// Pistas graduales, de la más vaga a la más concreta.
    pub hints: &'static [&'static str],
    /// Solución de referencia; se desbloquea tras usar las pistas.
    pub solution: Option<&'static str>,
    /// Lo que debe cumplirse para dar el reto por superado.
    pub criteria: &'static [&'static str],
    /// Código con el que arranca el editor; vacío deja el archivo como está.
    pub starter_code: &'static str,
    /// Texto que debe aparecer en la salida del programa para superar el reto.
    pub expects: Option<&'static str>,
    /// Contenido propio de la sesión (por ejemplo, un analizador de binarios).
    pub extra: Option<ChallengeExtra>,
}

impl Support {
    /// `true` si el reto se puede comprobar compilando su código.
    pub fn is_checkable(&self) -> bool {
        !self.criteria.is_empty() || self.expects.is_some()
    }

    /// Sin ayudas.
    pub const NONE: Self = Self {
        hints: &[],
        solution: None,
        criteria: &[],
        starter_code: "",
        expects: None,
        extra: None,
    };
}

#[derive(Debug)]
pub enum ChallengeKind {
    /// Explicación libre seguida de la práctica.
    Practice,
    /// Explicación guiada paso a paso seguida de la práctica.
    Guided(Guide),
    /// Evaluación final: la dibuja la propia sesión.
    Quiz,
}

/// Recorrido guiado de un reto: una introducción y varios pasos.
#[derive(Debug)]
pub struct Guide {
    pub intro: &'static str,
    pub steps: &'static [GuideStep],
}

#[derive(Debug)]
pub struct GuideStep {
    pub heading: &'static str,
    pub example: Option<&'static str>,
}

/// Dibuja el enunciado completo de un reto en el panel derecho del Code Lab.
pub fn show_challenge(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    key: &str,
    number: usize,
    total: usize,
    challenge: &Challenge,
) {
    let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();
    let syntax_set = app.editor.syntax_set.clone();
    let text_color = Colors::text();

    let tags = if challenge.tags.is_empty() {
        std::slice::from_ref(&challenge.subtitle)
    } else {
        challenge.tags
    };
    reto_header(ui, number, total, challenge.title, challenge.category, tags);

    if let ChallengeKind::Guided(guide) = &challenge.kind {
        texto_codelab_con_codigo(ui, guide.intro, text_color, &syntax_set, &theme);
        ui.add_space(14.0);

        let mut paragraphs = challenge.explanation.split("\n\n");
        for step in guide.steps {
            ui.label(
                egui::RichText::new(step.heading)
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(4.0);
            if let Some(paragraph) = paragraphs.next() {
                texto_codelab_con_codigo(ui, paragraph, text_color, &syntax_set, &theme);
            }
            if let Some(example) = step.example {
                ui.add_space(6.0);
                codigo_resaltado_bloque(ui, example, &syntax_set, &theme, "rs");
            }
            ui.add_space(14.0);
        }
    } else {
        texto_codelab_con_codigo(ui, challenge.explanation, text_color, &syntax_set, &theme);
        ui.add_space(14.0);
    }

    let verdict = app.check.verdict_for(key, number - 1).cloned();
    practice_box(ui, challenge, verdict.as_ref(), &syntax_set, &theme);

    if !challenge.example.is_empty() {
        ui.add_space(12.0);
        codigo_resaltado_bloque(ui, challenge.example, &syntax_set, &theme, "rs");
    }
    if let Some(extra) = challenge.support.extra {
        ui.add_space(14.0);
        extra(ui, app);
    }
}

/// Cabecera de un reto: "RETO N DE M", título y etiquetas.
pub fn reto_header(
    ui: &mut egui::Ui,
    number: usize,
    total: usize,
    title: &str,
    category: &str,
    tags: &[&str],
) {
    ui.label(
        egui::RichText::new(format!("RETO {number} DE {total}"))
            .size(TextSize::CAPTION)
            .emphasis()
            .color(Colors::accent()),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(title)
            .size(TextSize::HEADING)
            .emphasis()
            .color(Colors::text_strong()),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        chip(ui, category, Colors::success());
        for tag in tags {
            chip(ui, tag, Colors::accent_alt());
        }
    });
    ui.add_space(14.0);
}

/// Recuadro "Tu práctica" con la tarea, los criterios y, si ya se comprobó,
/// el resultado.
fn practice_box(
    ui: &mut egui::Ui,
    challenge: &Challenge,
    verdict: Option<&Verdict>,
    syntax_set: &SyntaxSet,
    theme: &Theme,
) {
    let accent = Colors::accent();
    let passed = verdict.is_some_and(|verdict| verdict.passed);
    egui::Frame::new()
        .fill(Colors::with_alpha(accent, 20))
        .stroke(egui::Stroke::new(1.0, Colors::with_alpha(accent, 90)))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("TU PRÁCTICA")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(accent),
            );
            ui.add_space(6.0);
            texto_codelab_con_codigo(ui, challenge.task, Colors::text(), syntax_set, theme);

            if !challenge.support.criteria.is_empty() {
                ui.add_space(10.0);
                for criterion in challenge.support.criteria {
                    criterion_row(ui, criterion, passed);
                }
            }
            if let Some(verdict) = verdict {
                ui.add_space(10.0);
                let color = if verdict.passed {
                    Colors::success()
                } else {
                    Colors::danger()
                };
                ui.label(
                    egui::RichText::new(&verdict.message)
                        .size(TextSize::SMALL)
                        .emphasis()
                        .color(color),
                );
            }
        });
}

/// Una casilla con el criterio al lado; marcada cuando el reto está superado.
fn criterion_row(ui: &mut egui::Ui, text: &str, done: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        if done {
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(4), Colors::success());
            let stroke = egui::Stroke::new(2.0, Colors::bg_app());
            let c = rect.center();
            ui.painter().line_segment(
                [c + egui::vec2(-3.5, 0.0), c + egui::vec2(-1.0, 2.8)],
                stroke,
            );
            ui.painter().line_segment(
                [c + egui::vec2(-1.0, 2.8), c + egui::vec2(3.5, -2.8)],
                stroke,
            );
        } else {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(4),
                egui::Stroke::new(2.0, Colors::border_strong()),
                egui::StrokeKind::Inside,
            );
        }
        ui.label(
            egui::RichText::new(text)
                .size(TextSize::SMALL)
                .color(Colors::text_muted()),
        );
    });
}

/// Etiqueta redondeada de una sola línea.
fn chip(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(Colors::surface_alt())
        .inner_margin(egui::Margin::symmetric(8, 3))
        .corner_radius(egui::CornerRadius::same(6))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .size(TextSize::CAPTION)
                    .color(color),
            );
        });
}

/// Renderiza una explicación del Code Lab y convierte los fragmentos entre
/// backticks en chips de código inline. Así los términos Rust conservan el
/// mismo borde, fondo y resaltado que el resto de la aplicación.
pub(super) fn texto_codelab_con_codigo(
    ui: &mut egui::Ui,
    texto: &str,
    text_col: egui::Color32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
) {
    for (indice_parrafo, parrafo) in texto.split("\n\n").enumerate() {
        if indice_parrafo > 0 {
            ui.add_space(4.0);
        }

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;

            for (indice_fragmento, fragmento) in parrafo.split('`').enumerate() {
                if fragmento.is_empty() {
                    continue;
                }

                if indice_fragmento % 2 == 1 {
                    crate::ui::inline_highlighted_code(ui, fragmento, syntax_set, theme, "rs");
                } else {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(fragmento)
                                .size(TextSize::BODY)
                                .color(text_col)
                                .line_height(Some(21.0)),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                }
            }
        });
    }
}

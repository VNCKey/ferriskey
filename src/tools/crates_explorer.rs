//! Explorador de crates.io integrado: portada, búsqueda y ficha de cada crate.

use crate::ui::RichTextExt;
use crate::ui::TextSize;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use eframe::egui;

use crate::app::AppContext;
use crate::app::layout::navigation::underline_tab;
use crate::core::crate_registry::*;
use crate::core::format::formatear_tamano_bytes;
use crate::services::crates_api::{self, CratesApiError};
use crate::ui::{CardSlot, CrateCardBadge, crate_item_card, taxonomy_item_card};

/// Resultado de una petición a crates.io que termina en segundo plano.
#[derive(Debug)]
enum CratesEvent {
    Summary(Result<SummaryApiResponse, CratesApiError>),
    Search(Result<Vec<CrateApiItem>, CratesApiError>),
    Detail(Result<CrateFullDetailResponse, CratesApiError>),
}

/// Estado del explorador. Vive dentro de la sesión que lo muestra.
#[derive(Debug)]
pub struct CratesExplorer {
    view: CratesIoViewState,
    events: Receiver<CratesEvent>,
}

impl Default for CratesExplorer {
    fn default() -> Self {
        let (sender, events) = channel();
        Self {
            view: CratesIoViewState::new(sender),
            events,
        }
    }
}

impl CratesExplorer {
    pub fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        while let Ok(event) = self.events.try_recv() {
            self.view.apply(event);
        }

        if let Some(selected) = self.view.selected_crate.clone() {
            mostrar_detalle_crate(ui, &selected, &mut self.view, app);
        } else {
            mostrar_lista_crates(ui, &mut self.view, app);
        }
    }
}

#[derive(Debug)]
struct CratesIoViewState {
    search_query: String,
    is_search_active: bool,
    is_loading: bool,
    results: Vec<CrateApiItem>,
    error_msg: Option<String>,
    copied_feedback: Option<String>,
    selected_crate: Option<CrateApiItem>,
    full_detail: Option<CrateFullDetailResponse>,
    is_loading_detail: bool,
    detail_tab: usize,
    anim_needs_restart: bool,
    anim_start_time: f64,
    last_anim_trigger: f64,
    summary_data: Option<SummaryApiResponse>,
    is_loading_summary: bool,
    /// Por aquí devuelven su resultado los hilos de red.
    sender: Sender<CratesEvent>,
}

impl CratesIoViewState {
    fn new(sender: Sender<CratesEvent>) -> Self {
        Self {
            search_query: String::new(),
            is_search_active: false,
            is_loading: false,
            results: Vec::new(),
            error_msg: None,
            copied_feedback: None,
            selected_crate: None,
            full_detail: None,
            is_loading_detail: false,
            detail_tab: 0,
            anim_needs_restart: true,
            anim_start_time: 0.0,
            last_anim_trigger: 0.0,
            summary_data: None,
            is_loading_summary: false,
            sender,
        }
    }

    /// Incorpora al estado el resultado de una petición terminada.
    fn apply(&mut self, event: CratesEvent) {
        match event {
            CratesEvent::Summary(result) => {
                if let Ok(summary) = result {
                    self.summary_data = Some(summary);
                    self.anim_needs_restart = true;
                }
                self.is_loading_summary = false;
            }
            CratesEvent::Search(result) => {
                match result {
                    Ok(crates) => {
                        self.results = crates;
                        self.error_msg = None;
                        self.anim_needs_restart = true;
                    }
                    Err(error) => self.error_msg = Some(error.to_string()),
                }
                self.is_loading = false;
            }
            CratesEvent::Detail(result) => {
                if let Ok(detail) = result {
                    self.full_detail = Some(detail);
                }
                self.is_loading_detail = false;
            }
        }
    }

    /// Ejecuta `request` en otro hilo y avisa a la interfaz cuando termina.
    fn spawn(&self, ctx: &egui::Context, request: impl FnOnce() -> CratesEvent + Send + 'static) {
        let sender = self.sender.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            // Si el explorador ya no existe, nadie espera el resultado.
            let _ = sender.send(request());
            ctx.request_repaint();
        });
    }

    fn lanzar_resumen(&mut self, ctx: &egui::Context) {
        if self.is_loading_summary || self.summary_data.is_some() {
            return;
        }
        self.is_loading_summary = true;
        self.spawn(ctx, || CratesEvent::Summary(crates_api::summary()));
    }

    fn lanzar_busqueda(&mut self, query: &str, ctx: &egui::Context) {
        let query = query.trim().to_owned();
        if query.is_empty() || self.is_loading {
            return;
        }
        self.is_search_active = true;
        self.is_loading = true;
        self.error_msg = None;
        self.spawn(ctx, move || CratesEvent::Search(crates_api::search(&query)));
    }

    fn lanzar_detalle(&mut self, crate_id: &str, ctx: &egui::Context) {
        let ya_cargado = self
            .full_detail
            .as_ref()
            .is_some_and(|detail| detail.krate.id == crate_id);
        if self.is_loading_detail || ya_cargado {
            return;
        }
        self.is_loading_detail = true;
        let crate_id = crate_id.to_owned();
        self.spawn(ctx, move || {
            CratesEvent::Detail(crates_api::detail(&crate_id))
        });
    }
}

fn mostrar_lista_crates(ui: &mut egui::Ui, vs: &mut CratesIoViewState, app: &mut AppContext) {
    let now = ui.input(|i| i.time);
    if vs.anim_needs_restart || vs.last_anim_trigger != app.ui.anim_trigger {
        vs.anim_start_time = now;
        vs.last_anim_trigger = app.ui.anim_trigger;
        vs.anim_needs_restart = false;
    }

    let elapsed = (now - vs.anim_start_time).max(0.0);
    if elapsed < 2.0 {
        ui.ctx().request_repaint();
    }

    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let green = egui::Color32::from_rgb(100, 220, 150);
    let text_color = egui::Color32::from_rgb(200, 210, 225);

    let mut card_frame = egui::Frame::new();
    card_frame.fill = egui::Color32::from_rgb(14, 18, 26);
    card_frame.inner_margin = egui::Margin::same(12);
    card_frame.corner_radius = egui::CornerRadius::same(8);
    card_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 60, 90));

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let card_w: f32 = 285.0;
            let col_spacing: f32 = 14.0;
            let total_grid_w: f32 = 3.0 * card_w + 2.0 * col_spacing;
            let available_w = ui.available_width();
            let content_w = total_grid_w.min(available_w);
            let left_margin = ((available_w - content_w) / 2.0).max(0.0);

            ui.add_space(8.0);

            // --- BARRA DE BÚSQUEDA (CARD COMPACTO Y CENTRADO) ---
            let is_loading = vs.is_loading || (vs.is_loading_summary && !vs.is_search_active);
            let spinner_w = if is_loading { 18.0 + 8.0 } else { 0.0 };
            let btn_w: f32 = 88.0;
            let input_w: f32 = 300.0;
            let inner_search_w = input_w + 10.0 + btn_w + spinner_w;
            // 24.0 = margin de 12px a cada lado
            let search_card_w = (inner_search_w + 24.0).min(available_w);
            let search_card_margin = ((available_w - search_card_w) / 2.0).max(0.0);

            ui.horizontal_top(|ui| {
                if search_card_margin > 0.0 {
                    ui.add_space(search_card_margin);
                }
                ui.vertical(|ui| {
                    ui.set_width(search_card_w);

                    card_frame.show(ui, |ui| {
                        ui.allocate_ui_with_layout(
                            egui::vec2(ui.available_width(), 28.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;

                                let search_resp = ui.add_sized(
                                    egui::vec2(input_w, 24.0),
                                    egui::TextEdit::singleline(&mut vs.search_query)
                                        .hint_text("Ingrese nombre del paquete...")
                                        .font(egui::FontId::proportional(TextSize::BODY))
                                        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 2))),
                                );

                                let text_rect = search_resp.rect;
                                let bottom_y = text_rect.bottom() + 1.0;
                                let is_focused = search_resp.has_focus();
                                let line_color = if is_focused {
                                    cyan
                                } else {
                                    egui::Color32::from_rgb(55, 125, 155)
                                };
                                let line_width = if is_focused { 2.0 } else { 1.0 };

                                ui.painter().line_segment(
                                    [
                                        egui::pos2(text_rect.left(), bottom_y),
                                        egui::pos2(text_rect.right(), bottom_y),
                                    ],
                                    egui::Stroke::new(line_width, line_color),
                                );

                                let enter_pressed = search_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                                if search_resp.changed()
                                    && vs.search_query.trim().is_empty() {
                                        vs.is_search_active = false;
                                        vs.results.clear();
                                        vs.anim_start_time = now;
                                        if vs.summary_data.is_none() && !vs.is_loading_summary {
                                            vs.lanzar_resumen(ui.ctx());
                                        }
                                    }

                                ui.add_space(10.0);

                                if boton_custom_cyan_buscar(ui, btn_w).clicked() || enter_pressed {
                                    let clean = vs.search_query.trim().to_string();
                                    if !clean.is_empty() {
                                        vs.is_search_active = true;
                                        vs.results.clear();
                                        vs.anim_start_time = now;
                                        vs.lanzar_busqueda(&clean, ui.ctx());
                                    } else {
                                        vs.is_search_active = false;
                                        vs.results.clear();
                                        vs.anim_start_time = now;
                                        if vs.summary_data.is_none() && !vs.is_loading_summary {
                                            vs.lanzar_resumen(ui.ctx());
                                        }
                                    }
                                }

                                if is_loading {
                                    ui.add_space(8.0);
                                    ui.add(egui::Spinner::new().size(TextSize::HEADING).color(cyan));
                                }
                            },
                        );

                        if let Some(err) = &vs.error_msg {
                            ui.add_space(8.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("Error de conexión: {}", err))
                                        .size(TextSize::BODY)
                                        .color(egui::Color32::from_rgb(255, 100, 100)),
                                );
                            });
                        }
                    });

                    // --- NOTIFICACIÓN DE COPIADO ---
                    if let Some(msg) = &vs.copied_feedback {
                        ui.add_space(8.0);
                        let mut notify_frame = egui::Frame::new();
                        notify_frame.fill = egui::Color32::from_rgb(18, 44, 30);
                        notify_frame.stroke = egui::Stroke::new(1.0, green);
                        notify_frame.corner_radius = egui::CornerRadius::same(6);
                        notify_frame.inner_margin = egui::Margin::symmetric(12, 6);

                        ui.vertical_centered(|ui| {
                            notify_frame.show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(msg)
                                        .size(TextSize::SMALL)
                                        .emphasis()
                                        .color(green),
                                );
                            });
                        });
                    }
                });
            });

            ui.add_space(10.0);

            // --- DECISIÓN DE VISTA: RESUMEN DE CRATES.IO VS RESULTADOS DE BÚSQUEDA ---
            if vs.is_search_active {
                if !vs.is_loading && vs.results.is_empty() {
                    ui.add_space(16.0);
                    ui.horizontal_top(|ui| {
                        if left_margin > 0.0 {
                            ui.add_space(left_margin);
                        }
                        ui.vertical(|ui| {
                            ui.set_width(content_w);
                            card_frame.show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("No se encontraron paquetes registrados en crates.io para el término ingresado.")
                                        .size(TextSize::BODY)
                                        .color(text_color),
                                );
                            });
                        });
                    });
                } else if !vs.results.is_empty() {
                    render_search_results_grid(ui, vs, elapsed);
                }
            } else {
                // Modo catálogo principal (Dashboard de Crates.io: 2 Grids de 3 Columnas)
                if vs.summary_data.is_none() && !vs.is_loading_summary {
                    vs.lanzar_resumen(ui.ctx());
                }

                if let Some(summary) = vs.summary_data.clone() {
                    render_dashboard_summary(ui, &summary, vs, elapsed);
                }
            }

            ui.add_space(20.0);
        });
}

fn render_dashboard_summary(
    ui: &mut egui::Ui,
    summary: &SummaryApiResponse,
    vs: &mut CratesIoViewState,
    elapsed: f64,
) {
    let title_color = egui::Color32::from_rgb(255, 160, 50);
    let available_w = ui.available_width();
    let card_w = 285.0;
    let card_h = 72.0;
    let col_spacing = 14.0;
    let total_grid_w = 3.0 * card_w + 2.0 * col_spacing;
    let is_wide = available_w >= total_grid_w;
    let left_margin = ((available_w - total_grid_w) / 2.0).max(0.0);

    // --- GRID 1: 3 Columnas (New Crates, Most Downloaded, Just Updated) ---
    if is_wide {
        ui.horizontal_top(|ui| {
            if left_margin > 0.0 {
                ui.add_space(left_margin);
            }

            // Columna 0: New Crates
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("New Crates")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.new_crates.iter().take(10).enumerate() {
                    let delay = idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_crate_version_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                    );
                    col.add_space(5.0);
                }
            });

            ui.add_space(col_spacing);

            // Columna 1: Most Downloaded
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("Most Downloaded")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.most_downloaded.iter().take(10).enumerate() {
                    let delay = idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_crate_download_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                        false,
                    );
                    col.add_space(5.0);
                }
            });

            ui.add_space(col_spacing);

            // Columna 2: Just Updated
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("Just Updated")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.just_updated.iter().take(10).enumerate() {
                    let delay = idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_crate_version_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                    );
                    col.add_space(5.0);
                }
            });
        });
    } else {
        render_summary_column(
            ui,
            "New Crates",
            &summary.new_crates,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.0,
                card_size: egui::vec2(card_w, card_h),
            },
            render_crate_version_card,
        );
        ui.add_space(12.0);
        render_summary_column(
            ui,
            "Most Downloaded",
            &summary.most_downloaded,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.1,
                card_size: egui::vec2(card_w, card_h),
            },
            |ui, item, vs, slot| render_crate_download_card(ui, item, vs, slot, false),
        );
        ui.add_space(12.0);
        render_summary_column(
            ui,
            "Just Updated",
            &summary.just_updated,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.2,
                card_size: egui::vec2(card_w, card_h),
            },
            render_crate_version_card,
        );
    }

    ui.add_space(16.0);

    // --- GRID 2: 3 Columnas (Most Recent Downloads, Popular Keywords, Popular Categories) ---
    if is_wide {
        ui.horizontal_top(|ui| {
            if left_margin > 0.0 {
                ui.add_space(left_margin);
            }

            // Columna 0: Most Recent Downloads
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("Most Recent Downloads")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.most_recently_downloaded.iter().take(10).enumerate() {
                    let delay = 0.15 + idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_crate_download_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                        true,
                    );
                    col.add_space(5.0);
                }
            });

            ui.add_space(col_spacing);

            // Columna 1: Popular Keywords
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("Popular Keywords")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.popular_keywords.iter().take(10).enumerate() {
                    let delay = 0.15 + idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_keyword_compact_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                    );
                    col.add_space(5.0);
                }
            });

            ui.add_space(col_spacing);

            // Columna 2: Popular Categories
            ui.vertical(|col| {
                col.set_width(card_w);
                col.label(
                    egui::RichText::new("Popular Categories")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(title_color),
                );
                col.add_space(6.0);

                for (idx, item) in summary.popular_categories.iter().take(10).enumerate() {
                    let delay = 0.15 + idx as f64 * 0.04;
                    let local_time = (elapsed - delay).max(0.0);
                    let progress = (local_time / 0.35).clamp(0.0, 1.0) as f32;
                    let ease_out = 1.0 - (1.0 - progress).powi(4);
                    let alpha = ease_out;
                    let y_offset = (1.0 - ease_out) * 12.0;

                    render_category_compact_card(
                        col,
                        item,
                        vs,
                        CardSlot {
                            size: egui::vec2(card_w, card_h),
                            alpha,
                            y_offset,
                        },
                    );
                    col.add_space(5.0);
                }
            });
        });
    } else {
        render_summary_column(
            ui,
            "Most Recent Downloads",
            &summary.most_recently_downloaded,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.3,
                card_size: egui::vec2(card_w, card_h),
            },
            |ui, item, vs, slot| render_crate_download_card(ui, item, vs, slot, true),
        );
        ui.add_space(12.0);
        render_summary_column(
            ui,
            "Popular Keywords",
            &summary.popular_keywords,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.4,
                card_size: egui::vec2(card_w, card_h),
            },
            render_keyword_compact_card,
        );
        ui.add_space(12.0);
        render_summary_column(
            ui,
            "Popular Categories",
            &summary.popular_categories,
            vs,
            ColumnTiming {
                elapsed,
                base_delay: 0.5,
                card_size: egui::vec2(card_w, card_h),
            },
            render_category_compact_card,
        );
    }
}

/// Pinta una columna del resumen cuando no hay ancho para la rejilla: título
/// y hasta diez tarjetas que entran escalonadas a partir de `base_delay`.
fn render_summary_column<T>(
    ui: &mut egui::Ui,
    title: &str,
    items: &[T],
    vs: &mut CratesIoViewState,
    timing: ColumnTiming,
    mut card: impl FnMut(&mut egui::Ui, &T, &mut CratesIoViewState, CardSlot),
) {
    let left_margin = ((ui.available_width() - timing.card_size.x) / 2.0).max(0.0);
    ui.horizontal_top(|ui| {
        if left_margin > 0.0 {
            ui.add_space(left_margin);
        }
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(title)
                    .size(TextSize::SUBHEADING)
                    .emphasis()
                    .color(egui::Color32::from_rgb(255, 160, 50)),
            );
            ui.add_space(6.0);
            for (idx, item) in items.iter().take(10).enumerate() {
                card(ui, item, vs, timing.slot(idx, 0.03));
                ui.add_space(5.0);
            }
        });
    });
}

/// Reloj de la animación de entrada de una columna de tarjetas.
#[derive(Clone, Copy)]
struct ColumnTiming {
    /// Segundos transcurridos desde que arrancó la animación de la vista.
    elapsed: f64,
    /// Retraso de la primera tarjeta de la columna.
    base_delay: f64,
    card_size: egui::Vec2,
}

impl ColumnTiming {
    /// Segundos que tarda una tarjeta en completar su entrada.
    const DURACION: f64 = 0.35;

    /// Hueco de la tarjeta `idx`, que arranca `stagger` segundos tras la anterior.
    fn slot(self, idx: usize, stagger: f64) -> CardSlot {
        let delay = self.base_delay + idx as f64 * stagger;
        let local_time = (self.elapsed - delay).max(0.0);
        CardSlot::entering(self.card_size, (local_time / Self::DURACION) as f32)
    }
}

/// Abre la ficha de `item` en la vista de detalle.
fn seleccionar_crate(vs: &mut CratesIoViewState, item: &CrateApiItem) {
    vs.selected_crate = Some(item.clone());
    vs.full_detail = None;
    vs.detail_tab = 0;
}

fn render_crate_version_card(
    ui: &mut egui::Ui,
    item: &CrateApiItem,
    vs: &mut CratesIoViewState,
    slot: CardSlot,
) {
    let badge = CrateCardBadge::Version(&item.max_version);
    if crate_item_card(ui, &item.name, item.description.as_deref(), badge, slot) {
        seleccionar_crate(vs, item);
    }
}

fn render_crate_download_card(
    ui: &mut egui::Ui,
    item: &CrateApiItem,
    vs: &mut CratesIoViewState,
    slot: CardSlot,
    use_recent: bool,
) {
    let downloads = if use_recent {
        item.recent_downloads.unwrap_or(item.downloads)
    } else {
        item.downloads
    };
    let badge = CrateCardBadge::Downloads(downloads);
    if crate_item_card(ui, &item.name, item.description.as_deref(), badge, slot) {
        seleccionar_crate(vs, item);
    }
}

/// Lanza una búsqueda con `termino` como si el usuario lo hubiera escrito.
fn buscar_termino(ui: &egui::Ui, vs: &mut CratesIoViewState, termino: &str) {
    vs.search_query = termino.to_owned();
    vs.is_search_active = true;
    vs.results.clear();
    vs.anim_start_time = ui.input(|i| i.time);
    vs.lanzar_busqueda(termino, ui.ctx());
}

fn render_keyword_compact_card(
    ui: &mut egui::Ui,
    item: &KeywordItem,
    vs: &mut CratesIoViewState,
    slot: CardSlot,
) {
    let subtitle = format!("{} paquetes", formatear_numero(item.crates_cnt));
    if taxonomy_item_card(ui, &item.keyword, &subtitle, slot) {
        buscar_termino(ui, vs, &item.keyword);
    }
}

fn render_category_compact_card(
    ui: &mut egui::Ui,
    item: &CategoryItem,
    vs: &mut CratesIoViewState,
    slot: CardSlot,
) {
    let subtitle = match item.description.as_deref().map(str::trim) {
        Some(description) if !description.is_empty() => description.to_owned(),
        _ => format!("{} paquetes registrados", formatear_numero(item.crates_cnt)),
    };
    if taxonomy_item_card(ui, &item.category, &subtitle, slot) {
        buscar_termino(ui, vs, &item.category);
    }
}

fn render_search_results_grid(ui: &mut egui::Ui, vs: &mut CratesIoViewState, elapsed: f64) {
    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let text_color = egui::Color32::from_rgb(200, 210, 225);

    let available_w = ui.available_width();
    let col_spacing: f32 = 14.0;
    let card_w: f32 = 285.0;
    let total_grid_w: f32 = 3.0 * card_w + 2.0 * col_spacing;
    let content_w = total_grid_w.min(available_w);
    let left_margin = ((available_w - content_w) / 2.0).max(0.0);
    let is_two_col = content_w >= 600.0;

    if is_two_col {
        let col_w = ((content_w - col_spacing) / 2.0).max(280.0);

        for (idx, pair) in vs.results.chunks(2).enumerate() {
            let card_delay = idx as f64 * 0.08;
            let local_time = (elapsed - card_delay).max(0.0);
            let progress = (local_time / 0.40).clamp(0.0, 1.0) as f32;
            let ease_out = 1.0 - (1.0 - progress).powi(4);

            let alpha = ease_out;
            let alpha_u8 = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
            let y_offset = (1.0 - ease_out) * 16.0;

            ui.horizontal(|ui| {
                if left_margin > 0.0 {
                    ui.add_space(left_margin);
                }
                for item in pair {
                    let item_clone = item.clone();

                    let (rect, _response) =
                        ui.allocate_exact_size(egui::vec2(col_w, 134.0), egui::Sense::hover());

                    let card_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.left(), rect.top() + y_offset),
                        rect.size(),
                    );

                    let bg_card = egui::Color32::from_rgba_unmultiplied(14, 18, 26, alpha_u8);
                    let stroke_card = egui::Color32::from_rgba_unmultiplied(45, 60, 90, alpha_u8);

                    // 1. Dibujar el fondo y borde de la tarjeta animada
                    ui.painter().rect(
                        card_rect,
                        egui::CornerRadius::same(8),
                        bg_card,
                        egui::Stroke::new(1.0, stroke_card),
                        egui::StrokeKind::Inside,
                    );

                    // 2. Zona Superior (Header y Descripción dentro de la tarjeta)
                    let top_rect = egui::Rect::from_min_max(
                        egui::pos2(card_rect.left() + 12.0, card_rect.top() + 10.0),
                        egui::pos2(card_rect.right() - 12.0, card_rect.bottom() - 34.0),
                    );

                    let mut top_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(top_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );

                    top_ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&item_clone.name)
                                .size(TextSize::LEAD)
                                .emphasis()
                                .color(cyan),
                        );

                        ui.add_space(4.0);

                        crate::ui::tag_chip(ui, &format!("v{}", item_clone.max_version));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if boton_custom_cyan(ui, "Ver Detalle", 82.0).clicked() {
                                vs.selected_crate = Some(item_clone.clone());
                                vs.full_detail = None;
                                vs.detail_tab = 0;
                            }

                            let cmd = format!("cargo add {}", item_clone.name);
                            if boton_custom_orange(ui, "Copiar", 55.0).clicked() {
                                ui.ctx().copy_text(cmd.clone());
                                vs.copied_feedback = Some(format!("Comando `{}` copiado", cmd));
                            }
                        });
                    });

                    top_ui.add_space(5.0);

                    let desc_raw = item_clone
                        .description
                        .as_deref()
                        .unwrap_or("Sin descripción proporcionada.");
                    let desc_clean = desc_raw.replace('\n', " ").replace('\r', "");
                    let desc_trunc = if desc_clean.chars().count() > 110 {
                        let s: String = desc_clean.chars().take(107).collect();
                        format!("{}...", s)
                    } else {
                        desc_clean
                    };

                    top_ui.label(
                        egui::RichText::new(desc_trunc)
                            .size(TextSize::SMALL)
                            .color(text_color)
                            .line_height(Some(16.0)),
                    );

                    // 3. Línea Separadora dentro de la tarjeta
                    let sep_y = card_rect.bottom() - 30.0;
                    ui.painter().line_segment(
                        [
                            egui::pos2(card_rect.left() + 10.0, sep_y),
                            egui::pos2(card_rect.right() - 10.0, sep_y),
                        ],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 42, 62)),
                    );

                    // 4. Zona Inferior (Pie de tarjeta: Descargas y Repositorio estrictamente
                    // dentro)
                    let footer_rect = egui::Rect::from_min_max(
                        egui::pos2(card_rect.left() + 12.0, sep_y + 3.0),
                        egui::pos2(card_rect.right() - 12.0, card_rect.bottom() - 5.0),
                    );

                    let mut footer_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(footer_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );

                    let img_dl = egui::Image::new(crate::assets::icons::DOWNLOAD)
                        .fit_to_exact_size(egui::vec2(13.0, 13.0))
                        .tint(egui::Color32::from_rgb(130, 150, 175));
                    let (_id, dl_rect) = footer_ui.allocate_space(egui::vec2(13.0, 13.0));
                    img_dl.paint_at(&footer_ui, dl_rect);
                    footer_ui.add_space(2.0);

                    footer_ui.label(
                        egui::RichText::new(format!(
                            "{} descargas",
                            formatear_numero_compacto(item_clone.downloads)
                        ))
                        .size(TextSize::CAPTION)
                        .color(egui::Color32::from_rgb(130, 150, 175)),
                    );

                    if let Some(repo) = &item_clone.repository {
                        let repo_url = repo.clone();
                        footer_ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui
                                    .link(
                                        egui::RichText::new("Repositorio")
                                            .size(TextSize::CAPTION)
                                            .color(cyan),
                                    )
                                    .clicked()
                                {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(repo_url));
                                }
                            },
                        );
                    }

                    ui.add_space(col_spacing);
                }
            });

            ui.add_space(10.0);
        }
    } else {
        for (idx, item) in vs.results.iter().enumerate() {
            let card_delay = idx as f64 * 0.05;
            let local_time = (elapsed - card_delay).max(0.0);
            let progress = (local_time / 0.40).clamp(0.0, 1.0) as f32;
            let ease_out = 1.0 - (1.0 - progress).powi(4);

            let alpha = ease_out;
            let alpha_u8 = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
            let y_offset = (1.0 - ease_out) * 16.0;
            let item_clone = item.clone();

            ui.horizontal(|ui| {
                if left_margin > 0.0 {
                    ui.add_space(left_margin);
                }

                let (rect, _response) =
                    ui.allocate_exact_size(egui::vec2(content_w, 134.0), egui::Sense::hover());

                let card_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left(), rect.top() + y_offset),
                    rect.size(),
                );

                let bg_card = egui::Color32::from_rgba_unmultiplied(14, 18, 26, alpha_u8);
                let stroke_card = egui::Color32::from_rgba_unmultiplied(45, 60, 90, alpha_u8);

                ui.painter().rect(
                    card_rect,
                    egui::CornerRadius::same(8),
                    bg_card,
                    egui::Stroke::new(1.0, stroke_card),
                    egui::StrokeKind::Inside,
                );

                let top_rect = egui::Rect::from_min_max(
                    egui::pos2(card_rect.left() + 12.0, card_rect.top() + 10.0),
                    egui::pos2(card_rect.right() - 12.0, card_rect.bottom() - 34.0),
                );

                let mut top_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(top_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );

                top_ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&item_clone.name)
                            .size(TextSize::LEAD)
                            .emphasis()
                            .color(cyan),
                    );

                    ui.add_space(4.0);

                    crate::ui::tag_chip(ui, &format!("v{}", item_clone.max_version));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if boton_custom_cyan(ui, "Ver Detalle", 82.0).clicked() {
                            vs.selected_crate = Some(item_clone.clone());
                            vs.full_detail = None;
                            vs.detail_tab = 0;
                        }

                        let cmd = format!("cargo add {}", item_clone.name);
                        if boton_custom_orange(ui, "Copiar", 55.0).clicked() {
                            ui.ctx().copy_text(cmd.clone());
                            vs.copied_feedback = Some(format!("Comando `{}` copiado", cmd));
                        }
                    });
                });

                top_ui.add_space(5.0);

                let desc_raw = item_clone
                    .description
                    .as_deref()
                    .unwrap_or("Sin descripción proporcionada.");
                let desc_clean = desc_raw.replace('\n', " ").replace('\r', "");
                let desc_trunc = if desc_clean.chars().count() > 110 {
                    let s: String = desc_clean.chars().take(107).collect();
                    format!("{}...", s)
                } else {
                    desc_clean
                };

                top_ui.label(
                    egui::RichText::new(desc_trunc)
                        .size(TextSize::SMALL)
                        .color(text_color)
                        .line_height(Some(16.0)),
                );

                let sep_y = card_rect.bottom() - 30.0;
                ui.painter().line_segment(
                    [
                        egui::pos2(card_rect.left() + 10.0, sep_y),
                        egui::pos2(card_rect.right() - 10.0, sep_y),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 42, 62)),
                );

                let footer_rect = egui::Rect::from_min_max(
                    egui::pos2(card_rect.left() + 12.0, sep_y + 3.0),
                    egui::pos2(card_rect.right() - 12.0, card_rect.bottom() - 5.0),
                );

                let mut footer_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(footer_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );

                let img_dl = egui::Image::new(crate::assets::icons::DOWNLOAD)
                    .fit_to_exact_size(egui::vec2(13.0, 13.0))
                    .tint(egui::Color32::from_rgb(130, 150, 175));
                let (_id, dl_rect) = footer_ui.allocate_space(egui::vec2(13.0, 13.0));
                img_dl.paint_at(&footer_ui, dl_rect);
                footer_ui.add_space(2.0);

                footer_ui.label(
                    egui::RichText::new(format!(
                        "{} descargas",
                        formatear_numero_compacto(item_clone.downloads)
                    ))
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(130, 150, 175)),
                );

                if let Some(repo) = &item_clone.repository {
                    let repo_url = repo.clone();
                    footer_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .link(
                                egui::RichText::new("Repositorio")
                                    .size(TextSize::CAPTION)
                                    .color(cyan),
                            )
                            .clicked()
                        {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(repo_url));
                        }
                    });
                }
            });

            ui.add_space(10.0);
        }
    }
}

// --- VISTA DETALLADA DEL CRATE SELECCIONADO (100% DATOS EN VIVO DE LA API) ---

fn mostrar_detalle_crate(
    ui: &mut egui::Ui,
    item: &CrateApiItem,
    vs: &mut CratesIoViewState,
    _state: &mut AppContext,
) {
    vs.lanzar_detalle(&item.id, ui.ctx());

    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let green = egui::Color32::from_rgb(100, 220, 150);
    let text_color = egui::Color32::from_rgb(200, 210, 225);

    let mut card_frame = egui::Frame::new();
    card_frame.fill = egui::Color32::from_rgb(14, 18, 26);
    card_frame.inner_margin = egui::Margin::same(12);
    card_frame.corner_radius = egui::CornerRadius::same(8);
    card_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 60, 90));

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(6.0);

            // --- BOTÓN DE REGRESO Y BREADCRUMB ---
            ui.horizontal(|ui| {
                if boton_custom_cyan(ui, "Volver a la lista de crates", 175.0).clicked() {
                    vs.selected_crate = None;
                    vs.full_detail = None;
                    vs.anim_needs_restart = true;
                }

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!("crates.io / {}", item.name))
                        .size(TextSize::BODY)
                        .color(egui::Color32::from_rgb(120, 140, 165)),
                );
            });

            if vs.selected_crate.is_none() {
                return;
            }

            ui.add_space(8.0);

            let latest_ver = vs.full_detail.as_ref().and_then(|d| d.versions.first());
            let lic_str = latest_ver
                .and_then(|v| v.license.as_deref())
                .unwrap_or("Consultando licencia...");
            let edition_str = latest_ver
                .and_then(|v| v.edition.as_deref())
                .map(|e| format!("Rust Edition {}", e))
                .unwrap_or_else(|| "Ecosistema Rust".to_string());

            // --- HERO HEADER CARD ---
            card_frame.show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.heading(
                        egui::RichText::new(&item.name)
                            .size(TextSize::TITLE)
                            .emphasis()
                            .color(cyan),
                    );

                    ui.add_space(8.0);

                    // Badge de Versión
                    crate::ui::tag_chip(ui, &format!("v{}", item.max_version));

                    ui.add_space(6.0);

                    // Badge Oficial
                    crate::ui::tag_chip(ui, "crates.io oficial");

                    ui.add_space(6.0);

                    // Badge Licencia (Real de la API)
                    crate::ui::tag_chip(ui, &format!("Licencia: {}", lic_str));
                });

                ui.add_space(8.0);

                // Descripción real del autor
                let desc_texto = item
                    .description
                    .as_deref()
                    .unwrap_or("Paquete publicado en el registro oficial de Rust crates.io.");
                ui.label(
                    egui::RichText::new(desc_texto)
                        .size(TextSize::BODY)
                        .color(text_color)
                        .line_height(Some(20.0)),
                );

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                // Quick stats strip
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} descargas acumuladas",
                            formatear_numero(item.downloads)
                        ))
                        .size(TextSize::SMALL)
                        .emphasis()
                        .color(egui::Color32::from_rgb(150, 175, 205)),
                    );

                    ui.add_space(14.0);

                    ui.label(
                        egui::RichText::new(format!("Versión: v{}", item.max_version))
                            .size(TextSize::SMALL)
                            .color(egui::Color32::from_rgb(150, 175, 205)),
                    );

                    ui.add_space(14.0);

                    ui.label(
                        egui::RichText::new(&edition_str)
                            .size(TextSize::SMALL)
                            .color(egui::Color32::from_rgb(150, 175, 205)),
                    );
                });
            });

            ui.add_space(12.0);

            // --- NOTIFICACIÓN DE COPIADO ---
            if let Some(msg) = &vs.copied_feedback {
                let mut notify_frame = egui::Frame::new();
                notify_frame.fill = egui::Color32::from_rgb(18, 44, 30);
                notify_frame.stroke = egui::Stroke::new(1.0, green);
                notify_frame.corner_radius = egui::CornerRadius::same(6);
                notify_frame.inner_margin = egui::Margin::symmetric(12, 6);

                notify_frame.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(msg)
                            .size(TextSize::SMALL)
                            .emphasis()
                            .color(green),
                    );
                });
                ui.add_space(10.0);
            }

            // --- CONTENIDO PRINCIPAL DE LA PESTAÑA SELECCIONADA (100% DE ANCHO) ---
            render_detalle_contenido_principal(ui, item, vs, &card_frame);

            ui.add_space(14.0);

            // --- SECCIÓN DE UTILIDADES (INSTALACIÓN, ENLACES Y METADATOS UBICADOS ABAJO) ---
            render_detalle_utilidades_inferiores(ui, item, vs, &card_frame);

            ui.add_space(20.0);
        });
}

fn render_detalle_contenido_principal(
    ui: &mut egui::Ui,
    item: &CrateApiItem,
    vs: &mut CratesIoViewState,
    card_frame: &egui::Frame,
) {
    let title_color = egui::Color32::from_rgb(255, 160, 50);
    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let green = egui::Color32::from_rgb(100, 220, 150);
    let text_color = egui::Color32::from_rgb(200, 210, 225);

    // --- UNDERLINE TABS NATIVOS (SIN ICONOS) ---
    ui.horizontal_wrapped(|ui| {
        let tabs = [
            (0, "Resumen"),
            (1, "Cargo.toml"),
            (2, "Características (Features)"),
            (3, "Versiones"),
        ];

        for (idx, label) in tabs {
            let es_activo = vs.detail_tab == idx;
            if underline_tab(ui, label, es_activo, cyan).clicked() {
                vs.detail_tab = idx;
            }
        }
    });

    ui.add_space(10.0);

    // --- TAB 0: RESUMEN (DATOS REALES DE CRATES.IO) ---
    if vs.detail_tab == 0 {
        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("Acerca de {}", item.name))
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(6.0);

            let desc = item
                .description
                .as_deref()
                .unwrap_or("Sin descripción proporcionada en el registro de crates.io.");
            ui.label(
                egui::RichText::new(desc)
                    .size(TextSize::BODY)
                    .color(text_color)
                    .line_height(Some(20.0)),
            );

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("Ficha Técnica del Paquete")
                    .size(TextSize::BODY)
                    .emphasis()
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(6.0);

            let latest_ver = vs.full_detail.as_ref().and_then(|d| d.versions.first());

            let edition_str = latest_ver
                .and_then(|v| v.edition.as_deref())
                .map(|e| format!("Rust Edition {}", e))
                .unwrap_or_else(|| "Rust Edition 2021".to_string());

            let msrv_str = latest_ver
                .and_then(|v| v.rust_version.as_deref())
                .map(|rv| format!("Rust {} o superior (MSRV)", rv))
                .unwrap_or_else(|| "Compatible con versión estándar".to_string());

            let size_str = latest_ver
                .and_then(|v| v.crate_size)
                .map(formatear_tamano_bytes)
                .unwrap_or_else(|| "No informado".to_string());

            let lic_str = latest_ver
                .and_then(|v| v.license.as_deref())
                .unwrap_or("No especificada");

            let pub_date_str = latest_ver
                .and_then(|v| v.created_at.as_deref())
                .map(|d| if d.len() >= 10 { &d[..10] } else { d })
                .unwrap_or("-");

            let tech_specs = [
                ("Edición del Lenguaje", edition_str.as_str()),
                ("Versión Mínima Requerida", msrv_str.as_str()),
                ("Tamaño del Paquete", size_str.as_str()),
                ("Licencia del Código", lic_str),
                ("Fecha de Publicación", pub_date_str),
            ];

            for (titulo, valor) in tech_specs {
                let mut spec_box = egui::Frame::new();
                spec_box.fill = egui::Color32::from_rgb(10, 14, 22);
                spec_box.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                spec_box.corner_radius = egui::CornerRadius::same(5);
                spec_box.inner_margin = egui::Margin::symmetric(10, 8);

                spec_box.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(titulo)
                                .size(TextSize::SMALL)
                                .color(egui::Color32::from_rgb(140, 160, 185)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(valor)
                                    .size(TextSize::SMALL)
                                    .emphasis()
                                    .color(cyan),
                            );
                        });
                    });
                });
                ui.add_space(4.0);
            }

            // Categorías oficiales de Crates.io
            if let Some(detail) = &vs.full_detail
                && !detail.categories.is_empty()
            {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new("Categorías Oficiales en Crates.io")
                        .size(TextSize::BODY)
                        .emphasis()
                        .color(title_color),
                );
                ui.add_space(6.0);

                for cat in &detail.categories {
                    let mut cat_box = egui::Frame::new();
                    cat_box.fill = egui::Color32::from_rgb(10, 14, 22);
                    cat_box.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                    cat_box.corner_radius = egui::CornerRadius::same(5);
                    cat_box.inner_margin = egui::Margin::same(10);

                    cat_box.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&cat.category)
                                    .size(TextSize::BODY)
                                    .emphasis()
                                    .color(green),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} crates",
                                            formatear_numero(cat.crates_cnt)
                                        ))
                                        .size(TextSize::CAPTION)
                                        .color(egui::Color32::from_rgb(130, 150, 175)),
                                    );
                                },
                            );
                        });

                        if let Some(cat_desc) = &cat.description
                            && !cat_desc.is_empty()
                        {
                            ui.add_space(3.0);
                            ui.label(
                                egui::RichText::new(cat_desc)
                                    .size(TextSize::SMALL)
                                    .color(text_color)
                                    .line_height(Some(16.0)),
                            );
                        }
                    });
                    ui.add_space(4.0);
                }
            }
        });
    }

    // --- TAB 1: CARGO.TOML (REAL) ---
    if vs.detail_tab == 1 {
        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Instalación y Configuración en Cargo.toml")
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(6.0);

            ui.label(
                egui::RichText::new("Añade la siguiente dependencia dentro de la sección [dependencies] de tu archivo Cargo.toml:")
                    .size(TextSize::BODY)
                    .color(text_color),
            );
            ui.add_space(8.0);

            // 1. Dependencia estándar
            ui.label(egui::RichText::new("1. Instalación estándar:").emphasis().color(egui::Color32::WHITE).size(TextSize::BODY));
            ui.add_space(4.0);
            let snippet_base = format!("[dependencies]\n{} = \"{}\"", item.name, item.max_version);

            let mut code_box1 = egui::Frame::new();
            code_box1.fill = egui::Color32::from_rgb(10, 14, 22);
            code_box1.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
            code_box1.corner_radius = egui::CornerRadius::same(6);
            code_box1.inner_margin = egui::Margin::same(10);

            code_box1.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&snippet_base)
                            .font(egui::FontId::monospace(TextSize::BODY))
                            .color(green),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if boton_custom_cyan(ui, "Copiar", 65.0).clicked() {
                            ui.ctx().copy_text(snippet_base.clone());
                            vs.copied_feedback = Some("Bloque estándar copiado".to_string());
                        }
                    });
                });
            });

            ui.add_space(10.0);

            // 2. Línea de comando CLI
            ui.label(egui::RichText::new("2. Línea de comando con Cargo CLI:").emphasis().color(egui::Color32::WHITE).size(TextSize::BODY));
            ui.add_space(4.0);
            let cmd_add = format!("cargo add {}", item.name);

            let mut code_box2 = egui::Frame::new();
            code_box2.fill = egui::Color32::from_rgb(10, 14, 22);
            code_box2.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
            code_box2.corner_radius = egui::CornerRadius::same(6);
            code_box2.inner_margin = egui::Margin::same(10);

            code_box2.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&cmd_add)
                            .font(egui::FontId::monospace(TextSize::BODY))
                            .color(cyan),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if boton_custom_orange(ui, "Copiar", 65.0).clicked() {
                            ui.ctx().copy_text(cmd_add.clone());
                            vs.copied_feedback = Some(format!("Comando `{}` copiado", cmd_add));
                        }
                    });
                });
            });
        });
    }

    // --- TAB 2: CARACTERÍSTICAS / FEATURES (100% REAL DE LA API) ---
    if vs.detail_tab == 2 {
        let latest_ver = vs.full_detail.as_ref().and_then(|d| d.versions.first());
        let features_map = latest_ver.map(|v| &v.features);

        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("Características (Features) de {}", item.name))
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Lista oficial de banderas de compilación condicional extraídas directamente del manifest Cargo.toml registrado en crates.io:")
                    .size(TextSize::SMALL)
                    .color(text_color),
            );
            ui.add_space(10.0);

            if let Some(features) = features_map {
                if features.is_empty() {
                    ui.label(
                        egui::RichText::new("Este paquete no declara features opcionales adicionales en su manifest Cargo.toml.")
                            .size(TextSize::BODY)
                            .color(egui::Color32::from_rgb(140, 160, 185)),
                    );
                } else {
                    for (feat_name, sub_deps) in features {
                        let mut feat_box = egui::Frame::new();
                        feat_box.fill = egui::Color32::from_rgb(10, 14, 22);
                        feat_box.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                        feat_box.corner_radius = egui::CornerRadius::same(6);
                        feat_box.inner_margin = egui::Margin::symmetric(10, 8);

                        feat_box.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let mut tag_f = egui::Frame::new();
                                tag_f.fill = egui::Color32::from_rgb(18, 40, 28);
                                tag_f.corner_radius = egui::CornerRadius::same(4);
                                tag_f.inner_margin = egui::Margin::symmetric(7, 3);
                                tag_f.show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(feat_name)
                                            .font(egui::FontId::monospace(TextSize::SMALL))
                                            .emphasis()
                                            .color(green),
                                    );
                                });

                                ui.add_space(6.0);

                                if sub_deps.is_empty() {
                                    ui.label(
                                        egui::RichText::new("Bandera condicional independiente")
                                            .size(TextSize::SMALL)
                                            .color(egui::Color32::from_rgb(130, 150, 175)),
                                    );
                                } else {
                                    let deps_str = format!("Habilita: {}", sub_deps.join(", "));
                                    ui.label(
                                        egui::RichText::new(deps_str)
                                            .size(TextSize::SMALL)
                                            .color(text_color),
                                    );
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                }
            } else if vs.is_loading_detail {
                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Spinner::new().size(TextSize::DISPLAY).color(cyan));
                });
                ui.add_space(10.0);
            } else {
                ui.label(
                    egui::RichText::new("No se pudieron obtener las características de la API.")
                        .size(TextSize::BODY)
                        .color(egui::Color32::from_rgb(180, 120, 120)),
                );
            }
        });
    }

    // --- TAB 3: HISTORIAL DE VERSIONES (100% REAL DE LA API) ---
    if vs.detail_tab == 3 {
        let versions_list = vs
            .full_detail
            .as_ref()
            .map(|d| &d.versions[..])
            .unwrap_or(&[]);

        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!("Historial de Versiones de {}", item.name))
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Registro oficial de todas las versiones publicadas en crates.io:",
                )
                .size(TextSize::SMALL)
                .color(text_color),
            );
            ui.add_space(10.0);

            if versions_list.is_empty() {
                if vs.is_loading_detail {
                    ui.add_space(10.0);
                    ui.vertical_centered(|ui| {
                        ui.add(egui::Spinner::new().size(TextSize::DISPLAY).color(cyan));
                    });
                    ui.add_space(10.0);
                } else {
                    ui.label(
                        egui::RichText::new("No hay versiones registradas.")
                            .size(TextSize::BODY)
                            .color(egui::Color32::from_rgb(140, 160, 185)),
                    );
                }
            } else {
                for v in versions_list {
                    let mut v_box = egui::Frame::new();
                    v_box.fill = egui::Color32::from_rgb(10, 14, 22);
                    v_box.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                    v_box.corner_radius = egui::CornerRadius::same(5);
                    v_box.inner_margin = egui::Margin::symmetric(10, 8);

                    v_box.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Versión
                            ui.label(
                                egui::RichText::new(format!("v{}", v.num))
                                    .font(egui::FontId::monospace(TextSize::BODY))
                                    .emphasis()
                                    .color(green),
                            );

                            if v.yanked == Some(true) {
                                ui.add_space(4.0);
                                let mut yank_tag = egui::Frame::new();
                                yank_tag.fill = egui::Color32::from_rgb(50, 20, 20);
                                yank_tag.corner_radius = egui::CornerRadius::same(3);
                                yank_tag.inner_margin = egui::Margin::symmetric(5, 2);
                                yank_tag.show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("YANKED")
                                            .size(TextSize::CAPTION)
                                            .emphasis()
                                            .color(egui::Color32::from_rgb(255, 100, 100)),
                                    );
                                });
                            }

                            if let Some(lic) = &v.license {
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(lic)
                                        .size(TextSize::CAPTION)
                                        .color(egui::Color32::from_rgb(130, 150, 175)),
                                );
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} descargas",
                                            formatear_numero(v.downloads)
                                        ))
                                        .size(TextSize::SMALL)
                                        .color(egui::Color32::WHITE),
                                    );

                                    if let Some(date) = &v.created_at {
                                        let date_short =
                                            if date.len() >= 10 { &date[..10] } else { date };
                                        ui.label(
                                            egui::RichText::new(date_short)
                                                .size(TextSize::CAPTION)
                                                .color(egui::Color32::from_rgb(120, 140, 165)),
                                        );
                                        ui.add_space(10.0);
                                    }
                                },
                            );
                        });
                    });
                    ui.add_space(4.0);
                }
            }
        });
    }
}

fn render_detalle_utilidades_inferiores(
    ui: &mut egui::Ui,
    item: &CrateApiItem,
    vs: &mut CratesIoViewState,
    card_frame: &egui::Frame,
) {
    let title_color = egui::Color32::from_rgb(255, 160, 50);
    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let green = egui::Color32::from_rgb(100, 220, 150);

    let total_w = ui.available_width();
    let es_pantalla_amplia = total_w >= 650.0;

    let latest_ver = vs.full_detail.as_ref().and_then(|d| d.versions.first());
    let lic_str = latest_ver
        .and_then(|v| v.license.as_deref())
        .unwrap_or("No especificada");
    let keywords_list = vs
        .full_detail
        .as_ref()
        .map(|d| &d.keywords[..])
        .unwrap_or(&[]);

    // --- CARD 1: INSTALACIÓN RÁPIDA ---
    card_frame.show(ui, |ui| {
        ui.label(
            egui::RichText::new("Instalación")
                .size(TextSize::LEAD)
                .emphasis()
                .color(title_color),
        );
        ui.add_space(8.0);

        let cmd = format!("cargo add {}", item.name);
        let toml_line = format!("{} = \"{}\"", item.name, item.max_version);

        if es_pantalla_amplia {
            let col_w = (ui.available_width() - 16.0) / 2.0;

            ui.horizontal(|ui| {
                // Columna 1: CLI
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 64.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.label(
                            egui::RichText::new("Línea de comando (CLI):")
                                .size(TextSize::SMALL)
                                .emphasis()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add_space(3.0);

                        let mut box_cli = egui::Frame::new();
                        box_cli.fill = egui::Color32::from_rgb(10, 14, 22);
                        box_cli.stroke =
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                        box_cli.corner_radius = egui::CornerRadius::same(5);
                        box_cli.inner_margin = egui::Margin::symmetric(8, 6);

                        box_cli.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&cmd)
                                        .font(egui::FontId::monospace(TextSize::SMALL))
                                        .color(cyan),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if boton_custom_orange(ui, "Copiar", 55.0).clicked() {
                                            ui.ctx().copy_text(cmd.clone());
                                            vs.copied_feedback =
                                                Some(format!("Comando `{}` copiado", cmd));
                                        }
                                    },
                                );
                            });
                        });
                    },
                );

                ui.add_space(16.0);

                // Columna 2: Cargo.toml
                ui.allocate_ui_with_layout(
                    egui::vec2(col_w, 64.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.label(
                            egui::RichText::new("En Cargo.toml:")
                                .size(TextSize::SMALL)
                                .emphasis()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add_space(3.0);

                        let mut box_toml = egui::Frame::new();
                        box_toml.fill = egui::Color32::from_rgb(10, 14, 22);
                        box_toml.stroke =
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
                        box_toml.corner_radius = egui::CornerRadius::same(5);
                        box_toml.inner_margin = egui::Margin::symmetric(8, 6);

                        box_toml.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(&toml_line)
                                        .font(egui::FontId::monospace(TextSize::SMALL))
                                        .color(green),
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if boton_custom_cyan(ui, "Copiar", 55.0).clicked() {
                                            ui.ctx().copy_text(toml_line.clone());
                                            vs.copied_feedback =
                                                Some(format!("Línea `{}` copiada", toml_line));
                                        }
                                    },
                                );
                            });
                        });
                    },
                );
            });
        } else {
            // Modo pantalla angosta: apilado
            ui.label(
                egui::RichText::new("Línea de comando (CLI):")
                    .size(TextSize::SMALL)
                    .emphasis()
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(3.0);

            let mut box_cli = egui::Frame::new();
            box_cli.fill = egui::Color32::from_rgb(10, 14, 22);
            box_cli.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
            box_cli.corner_radius = egui::CornerRadius::same(5);
            box_cli.inner_margin = egui::Margin::symmetric(8, 6);

            box_cli.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&cmd)
                            .font(egui::FontId::monospace(TextSize::SMALL))
                            .color(cyan),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if boton_custom_orange(ui, "Copiar", 55.0).clicked() {
                            ui.ctx().copy_text(cmd.clone());
                            vs.copied_feedback = Some(format!("Comando `{}` copiado", cmd));
                        }
                    });
                });
            });

            ui.add_space(8.0);

            ui.label(
                egui::RichText::new("En Cargo.toml:")
                    .size(TextSize::SMALL)
                    .emphasis()
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(3.0);

            let mut box_toml = egui::Frame::new();
            box_toml.fill = egui::Color32::from_rgb(10, 14, 22);
            box_toml.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70));
            box_toml.corner_radius = egui::CornerRadius::same(5);
            box_toml.inner_margin = egui::Margin::symmetric(8, 6);

            box_toml.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&toml_line)
                            .font(egui::FontId::monospace(TextSize::SMALL))
                            .color(green),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if boton_custom_cyan(ui, "Copiar", 55.0).clicked() {
                            ui.ctx().copy_text(toml_line.clone());
                            vs.copied_feedback = Some(format!("Línea `{}` copiada", toml_line));
                        }
                    });
                });
            });
        }
    });

    ui.add_space(10.0);

    // --- CARD 2 & 3: ENLACES OFICIALES Y METADATOS ---
    if es_pantalla_amplia {
        let col_w = (ui.available_width() - 16.0) / 2.0;

        ui.horizontal(|ui| {
            // Columna Izquierda: Enlaces Oficiales
            ui.allocate_ui_with_layout(
                egui::vec2(col_w, 180.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    card_frame.show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Enlaces Oficiales")
                                .size(TextSize::LEAD)
                                .emphasis()
                                .color(title_color),
                        );
                        ui.add_space(8.0);

                        let btn_w = ui.available_width();

                        let docs_url = item
                            .documentation
                            .clone()
                            .unwrap_or_else(|| format!("https://docs.rs/{}", item.id));
                        if boton_custom_cyan(ui, "Abrir Docs.rs", btn_w).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(docs_url));
                        }

                        ui.add_space(6.0);

                        if let Some(repo) = &item.repository {
                            if boton_custom_cyan(ui, "Repositorio de Código", btn_w).clicked() {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(repo.clone()));
                            }
                            ui.add_space(6.0);
                        }

                        let crates_url = format!("https://crates.io/crates/{}", item.id);
                        if boton_custom_cyan(ui, "Ver en Crates.io", btn_w).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(crates_url));
                        }
                    });
                },
            );

            ui.add_space(16.0);

            // Columna Derecha: Metadatos del Paquete
            ui.allocate_ui_with_layout(
                egui::vec2(col_w, 180.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    card_frame.show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Metadatos del Paquete")
                                .size(TextSize::LEAD)
                                .emphasis()
                                .color(title_color),
                        );
                        ui.add_space(8.0);

                        // Descargas
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Descargas totales:")
                                    .size(TextSize::SMALL)
                                    .color(egui::Color32::from_rgb(140, 160, 185)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(formatear_numero(item.downloads))
                                            .size(TextSize::SMALL)
                                            .emphasis()
                                            .color(egui::Color32::WHITE),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);

                        // Versión
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Última versión:")
                                    .size(TextSize::SMALL)
                                    .color(egui::Color32::from_rgb(140, 160, 185)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("v{}", item.max_version))
                                            .size(TextSize::SMALL)
                                            .emphasis()
                                            .color(green),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);

                        // Licencia
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Licencia:")
                                    .size(TextSize::SMALL)
                                    .color(egui::Color32::from_rgb(140, 160, 185)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(lic_str)
                                            .size(TextSize::SMALL)
                                            .color(egui::Color32::WHITE),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);

                        // Registro
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Registro:")
                                    .size(TextSize::SMALL)
                                    .color(egui::Color32::from_rgb(140, 160, 185)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new("crates.io")
                                            .size(TextSize::SMALL)
                                            .color(cyan),
                                    );
                                },
                            );
                        });

                        if !keywords_list.is_empty() {
                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(6.0);

                            ui.label(
                                egui::RichText::new("Palabras Clave (Keywords):")
                                    .size(TextSize::SMALL)
                                    .emphasis()
                                    .color(egui::Color32::WHITE),
                            );
                            ui.add_space(4.0);

                            ui.horizontal_wrapped(|ui| {
                                for kw in keywords_list {
                                    let mut tag_kw = egui::Frame::new();
                                    tag_kw.fill = egui::Color32::from_rgb(18, 24, 36);
                                    tag_kw.corner_radius = egui::CornerRadius::same(3);
                                    tag_kw.inner_margin = egui::Margin::symmetric(5, 2);
                                    tag_kw.show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(format!("#{}", kw.keyword))
                                                .size(TextSize::CAPTION)
                                                .color(cyan),
                                        );
                                    });
                                    ui.add_space(3.0);
                                }
                            });
                        }
                    });
                },
            );
        });
    } else {
        // Enlaces Oficiales (Apilado vertical)
        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Enlaces Oficiales")
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(8.0);

            let btn_w = ui.available_width();

            let docs_url = item
                .documentation
                .clone()
                .unwrap_or_else(|| format!("https://docs.rs/{}", item.id));
            if boton_custom_cyan(ui, "Abrir Docs.rs", btn_w).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(docs_url));
            }

            ui.add_space(6.0);

            if let Some(repo) = &item.repository {
                if boton_custom_cyan(ui, "Repositorio de Código", btn_w).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(repo.clone()));
                }
                ui.add_space(6.0);
            }

            let crates_url = format!("https://crates.io/crates/{}", item.id);
            if boton_custom_cyan(ui, "Ver en Crates.io", btn_w).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(crates_url));
            }
        });

        ui.add_space(10.0);

        // Metadatos (Apilado vertical)
        card_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Metadatos del Paquete")
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(title_color),
            );
            ui.add_space(8.0);

            // Descargas
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Descargas totales:")
                        .size(TextSize::SMALL)
                        .color(egui::Color32::from_rgb(140, 160, 185)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(formatear_numero(item.downloads))
                            .size(TextSize::SMALL)
                            .emphasis()
                            .color(egui::Color32::WHITE),
                    );
                });
            });
            ui.add_space(4.0);

            // Versión
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Última versión:")
                        .size(TextSize::SMALL)
                        .color(egui::Color32::from_rgb(140, 160, 185)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("v{}", item.max_version))
                            .size(TextSize::SMALL)
                            .emphasis()
                            .color(green),
                    );
                });
            });
            ui.add_space(4.0);

            // Licencia
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Licencia:")
                        .size(TextSize::SMALL)
                        .color(egui::Color32::from_rgb(140, 160, 185)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(lic_str)
                            .size(TextSize::SMALL)
                            .color(egui::Color32::WHITE),
                    );
                });
            });
            ui.add_space(4.0);

            // Registro
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Registro:")
                        .size(TextSize::SMALL)
                        .color(egui::Color32::from_rgb(140, 160, 185)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("crates.io")
                            .size(TextSize::SMALL)
                            .color(cyan),
                    );
                });
            });

            if !keywords_list.is_empty() {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);

                ui.label(
                    egui::RichText::new("Palabras Clave (Keywords):")
                        .size(TextSize::SMALL)
                        .emphasis()
                        .color(egui::Color32::WHITE),
                );
                ui.add_space(4.0);

                ui.horizontal_wrapped(|ui| {
                    for kw in keywords_list {
                        let mut tag_kw = egui::Frame::new();
                        tag_kw.fill = egui::Color32::from_rgb(18, 24, 36);
                        tag_kw.corner_radius = egui::CornerRadius::same(3);
                        tag_kw.inner_margin = egui::Margin::symmetric(5, 2);
                        tag_kw.show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("#{}", kw.keyword))
                                    .size(TextSize::CAPTION)
                                    .color(cyan),
                            );
                        });
                        ui.add_space(3.0);
                    }
                });
            }
        });
    }
}

// --- BOTONES PERSONALIZADOS PINTADOS CON ILUMINACIÓN HOVER ESTILO FERRISPE ---

fn boton_custom_cyan_buscar(ui: &mut egui::Ui, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());

    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let cyan = egui::Color32::from_rgb(100, 200, 255);

    let button_fill = if pressed {
        egui::Color32::from_rgb(22, 60, 80)
    } else if hovered {
        egui::Color32::from_rgb(28, 75, 100)
    } else {
        egui::Color32::from_rgb(18, 48, 65)
    };
    let button_stroke = if hovered || pressed {
        cyan
    } else {
        egui::Color32::from_rgb(45, 110, 140)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(5),
        button_fill,
        egui::Stroke::new(1.0, button_stroke),
        egui::StrokeKind::Inside,
    );

    let icon_color = if hovered || pressed {
        egui::Color32::WHITE
    } else {
        cyan
    };
    let text_color = if hovered || pressed {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(190, 225, 255)
    };

    let text = "Buscar";
    let font_id = egui::FontId::proportional(TextSize::SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id.clone(), text_color);
    let text_w = galley.size().x;
    let icon_size = 14.0;
    let gap = 5.0;
    let total_content_w = icon_size + gap + text_w;

    let start_x = rect.center().x - total_content_w / 2.0;
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(start_x, rect.center().y - icon_size / 2.0),
        egui::vec2(icon_size, icon_size),
    );

    let img_search = egui::Image::new(crate::assets::icons::SEARCH_ALT_2)
        .fit_to_exact_size(egui::vec2(icon_size, icon_size))
        .tint(icon_color);
    img_search.paint_at(ui, icon_rect);

    let text_pos = egui::pos2(start_x + icon_size + gap, rect.center().y);
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_CENTER,
        text,
        font_id,
        text_color,
    );

    response
}

fn boton_custom_cyan(ui: &mut egui::Ui, texto: &str, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());

    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let cyan = egui::Color32::from_rgb(100, 200, 255);

    let button_fill = if pressed {
        egui::Color32::from_rgb(22, 60, 80)
    } else if hovered {
        egui::Color32::from_rgb(28, 75, 100)
    } else {
        egui::Color32::from_rgb(18, 48, 65)
    };
    let button_stroke = if hovered || pressed {
        cyan
    } else {
        egui::Color32::from_rgb(45, 110, 140)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(5),
        button_fill,
        egui::Stroke::new(1.0, button_stroke),
        egui::StrokeKind::Inside,
    );

    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        egui::FontId::proportional(TextSize::SMALL),
        if hovered || pressed {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_rgb(190, 225, 255)
        },
    );

    response
}

fn boton_custom_orange(ui: &mut egui::Ui, texto: &str, width: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());

    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let orange = egui::Color32::from_rgb(255, 160, 50);

    let button_fill = if pressed {
        egui::Color32::from_rgb(60, 38, 18)
    } else if hovered {
        egui::Color32::from_rgb(72, 46, 20)
    } else {
        egui::Color32::from_rgb(50, 32, 16)
    };
    let button_stroke = if hovered || pressed {
        orange
    } else {
        egui::Color32::from_rgb(140, 85, 35)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(5),
        button_fill,
        egui::Stroke::new(1.0, button_stroke),
        egui::StrokeKind::Inside,
    );

    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        egui::FontId::proportional(TextSize::SMALL),
        if hovered || pressed {
            egui::Color32::WHITE
        } else {
            egui::Color32::from_rgb(255, 225, 195)
        },
    );

    response
}

fn formatear_numero(n: u64) -> String {
    let s = n.to_string();
    let mut resultado = String::new();
    let len = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            resultado.push('.');
        }
        resultado.push(c);
    }
    resultado
}

fn formatear_numero_compacto(n: u64) -> String {
    if n >= 1_000_000_000_000 {
        format!("{:.1}T", n as f64 / 1_000_000_000_000.0)
    } else if n >= 1_000_000_000 {
        format!("{:.1}B", n as f64 / 1_000_000_000.0)
    } else if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        format!("{}", n)
    }
}

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::app::router::Route;
use crate::core::preferences::ThemeMode;

/// Pestaña activa del panel inferior del Code Lab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OutputTab {
    #[default]
    Output,
    Problems,
}

pub struct UiState {
    pub ruta_actual: Route,
    /// La sesión activa está mostrando su Code Lab (lo actualiza el shell en cada frame).
    pub in_code_lab: bool,
    /// Número y nombre de la sesión abierta (lo actualiza el shell en cada frame).
    pub sesion_actual: Option<(usize, &'static str)>,
    /// El Code Lab pidió volver a la teoría de su sesión.
    pub volver_a_teoria: bool,
    /// Pide al Code Lab que muestre la pestaña del profesor.
    pub abrir_profesor: bool,
    /// Modo de apariencia elegido; el shell lo aplica al dibujar.
    pub theme: ThemeMode,
    pub mostrar_sidebar: bool,
    pub mostrar_nav_superior: bool,
    pub mostrar_status_bar: bool,
    pub tutorial_time: f64,
    pub anim_trigger: f64,
    pub show_code_modal: Option<(String, String)>,
    pub mostrar_explorer_drawer: bool,
    pub mostrar_console_drawer: bool,
    pub output_tab: OutputTab,
    pub show_cargo_output_modal: Arc<AtomicBool>,
    pub show_rustc_compilador_modal: bool,
    pub show_terminal_modal: bool,
    pub show_settings_modal: bool,
    pub settings_tab: usize,
    pub codelab_drawer_tab: usize,
    pub show_railroad_modal: Option<usize>,
    pub bool_sim_a: bool,
    pub bool_sim_b: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            ruta_actual: Route::Landing,
            in_code_lab: false,
            sesion_actual: None,
            volver_a_teoria: false,
            abrir_profesor: false,
            theme: ThemeMode::default(),
            mostrar_sidebar: true,
            mostrar_nav_superior: true,
            mostrar_status_bar: true,
            tutorial_time: 0.0,
            anim_trigger: 0.0,
            show_code_modal: None,
            mostrar_explorer_drawer: true,
            mostrar_console_drawer: false,
            output_tab: OutputTab::default(),
            show_cargo_output_modal: Arc::new(AtomicBool::new(false)),
            show_rustc_compilador_modal: false,
            show_terminal_modal: false,
            show_settings_modal: false,
            settings_tab: 0,
            codelab_drawer_tab: 0,
            show_railroad_modal: None,
            bool_sim_a: true,
            bool_sim_b: false,
        }
    }
}

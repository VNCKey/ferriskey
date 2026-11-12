//! FerrisPE: aplicación de escritorio para aprender Rust.

mod app;
mod assets;
mod core;
mod services;
mod sessions;
mod tools;
mod ui;

use app::App;
use eframe::egui;
use tracing_subscriber::EnvFilter;

/// Configura el registro, la ventana y arranca la aplicación.
pub fn run() -> eframe::Result {
    // Configura el registro de información, advertencias y errores.
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .compact()
        .init();

    tracing::info!("Iniciando FerrisPE Desktop");
    services::platform::migrate_legacy_projects();

    // Muestra los errores críticos en la terminal antes de delegarlos al hook original.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        eprintln!("\nError crítico en FerrisPE:");
        eprintln!("{panic_info}");
        eprintln!("Usa RUST_BACKTRACE=1 para ver la traza completa.\n");
        default_hook(panic_info);
    }));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            // Maximizada en lugar de pantalla completa: en GNOME/Wayland con NVIDIA
            // una ventana que arranca a pantalla completa puede mostrarse congelada
            // hasta salir de ella. F11 sigue activando la pantalla completa.
            .with_maximized(true)
            .with_inner_size(app::DEFAULT_WINDOW_SIZE)
            .with_min_inner_size(app::MIN_WINDOW_SIZE)
            .with_title("FerrisPE - El Ecosistema Interactivo de Rust"),
        ..Default::default()
    };

    eframe::run_native(
        "FerrisPE - El Ecosistema Interactivo de Rust",
        options,
        Box::new(|cc| {
            preparar_contexto(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

/// Instala cargadores de imágenes y fuentes. Lo usan la app y las capturas de
/// las pruebas, para que ambas se vean igual.
pub(crate) fn preparar_contexto(ctx: &egui::Context) {
    // Cargadores estándar de imágenes y el de SVG con fuentes del sistema.
    egui_extras::install_image_loaders(ctx);
    ui::svg_loader::SystemFontSvgLoader::install(ctx);
    ui::fonts::install(ctx);
    ui::theme::apply(ctx);
}

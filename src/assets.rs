//! Recursos embebidos en el binario.
//!
//! Todas las rutas a `assets/` viven aquí para que el resto del código no
//! dependa de la profundidad del módulo desde el que se usan.

/// Iconos SVG de la interfaz.
pub mod icons {
    use eframe::egui::{self, ImageSource};

    pub const ARROW_UP: ImageSource<'static> =
        egui::include_image!("../assets/icons/arrow-up-svgrepo-com.svg");
    pub const BOOK_LINE: ImageSource<'static> =
        egui::include_image!("../assets/icons/book-line.svg");
    pub const CLEAN: ImageSource<'static> = egui::include_image!("../assets/icons/clean.svg");
    pub const CLOSE_BOLD: ImageSource<'static> =
        egui::include_image!("../assets/icons/close-bold-svgrepo-com.svg");
    pub const CLOSE_CIRCLE: ImageSource<'static> =
        egui::include_image!("../assets/icons/close-circle-svgrepo-com.svg");
    pub const COFFEE: ImageSource<'static> =
        egui::include_image!("../assets/icons/coffee-svgrepo-com.svg");
    pub const COPY: ImageSource<'static> =
        egui::include_image!("../assets/icons/copy-svgrepo-com.svg");
    pub const COPY_DOCUMENT: ImageSource<'static> =
        egui::include_image!("../assets/icons/copy-document-svgrepo-com.svg");
    pub const DESIGN_DISTRIBUTION_OF_ELEMENTS_OF_AN_ARTICLE: ImageSource<'static> = egui::include_image!(
        "../assets/icons/design-distribution-of-elements-of-an-article-svgrepo-com.svg"
    );
    pub const DOWNLOAD: ImageSource<'static> =
        egui::include_image!("../assets/icons/download-svgrepo-com.svg");
    pub const FILE: ImageSource<'static> =
        egui::include_image!("../assets/icons/file-svgrepo-com.svg");
    pub const FLAG_PIN_NAVIGATION_DIRECTION: ImageSource<'static> =
        egui::include_image!("../assets/icons/flag-pin-navigation-direction-svgrepo-com.svg");
    pub const FOLDER_OFF: ImageSource<'static> =
        egui::include_image!("../assets/icons/folder-off-svgrepo-com.svg");
    pub const LAYOUT_TOP: ImageSource<'static> =
        egui::include_image!("../assets/icons/layout-top.svg");
    pub const MONITOR_CODE_LINE: ImageSource<'static> =
        egui::include_image!("../assets/icons/monitor-code-line.svg");
    pub const PLAY: ImageSource<'static> =
        egui::include_image!("../assets/icons/play-svgrepo-com.svg");
    pub const SEARCH_ALT_2: ImageSource<'static> =
        egui::include_image!("../assets/icons/search-alt-2-svgrepo-com.svg");
    pub const SEMI_SELECT: ImageSource<'static> =
        egui::include_image!("../assets/icons/semi-select-svgrepo-com.svg");
    pub const SIDEBAR_LEFT: ImageSource<'static> =
        egui::include_image!("../assets/icons/sidebar-left.svg");
    pub const TERMINAL: ImageSource<'static> =
        egui::include_image!("../assets/icons/terminal-svgrepo-com.svg");
}

/// Diagramas SVG usados por las sesiones.
pub mod diagrams {
    pub const ANALYZER: &[u8] = include_bytes!("../assets/diagramas/analyzer.svg");
    pub const CARGO2: &[u8] = include_bytes!("../assets/diagramas/cargo2.svg");
    pub const CLIPPY: &[u8] = include_bytes!("../assets/diagramas/clippy.svg");
    pub const COMPILACION_RUSTC: &[u8] =
        include_bytes!("../assets/diagramas/compilacion_rustc.svg");
    pub const COMPILE_TIME: &[u8] = include_bytes!("../assets/diagramas/compile_time.svg");
    pub const CONFIG: &[u8] = include_bytes!("../assets/diagramas/config.svg");
    pub const CRATES: &[u8] = include_bytes!("../assets/diagramas/crates.svg");
    pub const DOC: &[u8] = include_bytes!("../assets/diagramas/doc.svg");
    pub const ERROR: &[u8] = include_bytes!("../assets/diagramas/error.svg");
    pub const FN_MAIN: &[u8] = include_bytes!("../assets/diagramas/diagrama_fn_main.svg");
    pub const FORMAT2: &[u8] = include_bytes!("../assets/diagramas/format2.svg");
    pub const HEAP: &[u8] = include_bytes!("../assets/diagramas/diagrama_heap.svg");
    pub const LET_IMMUT: &[u8] = include_bytes!("../assets/diagramas/diagrama_let_immut.svg");
    pub const LET_MUT: &[u8] = include_bytes!("../assets/diagramas/diagrama_let_mut.svg");
    pub const LIB: &[u8] = include_bytes!("../assets/diagramas/diagrama_lib.svg");
    pub const RUN_TIME: &[u8] = include_bytes!("../assets/diagramas/run_time.svg");
    pub const RUSTC: &[u8] = include_bytes!("../assets/diagramas/rustc.svg");
    pub const RUSTUP: &[u8] = include_bytes!("../assets/diagramas/rustup.svg");
    pub const STACK: &[u8] = include_bytes!("../assets/diagramas/diagrama_stack.svg");
    pub const VIEW: &[u8] = include_bytes!("../assets/diagramas/view.svg");
}

/// Imágenes rasterizadas.
pub mod images {}

/// Definiciones de sintaxis adicionales para `syntect`.
pub mod syntaxes {
    pub const TOML: &str = include_str!("../assets/syntaxes/TOML.sublime-syntax");
}

/// Fuentes Ubuntu (Ubuntu Font Licence, ver `assets/fonts/UFL.txt`).
pub mod fonts {
    pub const UBUNTU_REGULAR: &[u8] = include_bytes!("../assets/fonts/Ubuntu-Regular.ttf");
    pub const UBUNTU_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Ubuntu-Medium.ttf");
    pub const UBUNTU_BOLD: &[u8] = include_bytes!("../assets/fonts/Ubuntu-Bold.ttf");
}

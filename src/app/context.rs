//! Estado que comparten el shell, las sesiones y las herramientas.

use crate::app::state::{
    ChatState, CheckState, EditorState, ProjectState, ScratchBuffers, Target, TerminalState,
    UiState,
};
use crate::core::ai::{AiSettings, ApiProvider, ChatContext, Connection};
use crate::core::progress::Progress;
use crate::services::persistence::{SessionSnapshot, load_session, save_session};
use crate::services::projects::ProjectService;
use crate::sessions::SessionMeta;
use crate::sessions::common::SharedOutput;

/// Banco de trabajo compartido: navegación, proyecto abierto, editor y terminal.
///
/// Es lo único que una sesión recibe del exterior. El estado propio de cada
/// sesión vive dentro de la sesión, no aquí.
pub struct AppContext {
    pub ui: UiState,
    pub project: ProjectState,
    pub editor: EditorState,
    pub terminal: TerminalState,
    pub buffers: ScratchBuffers,
    /// Retos superados; se guarda junto con la sesión.
    pub progress: Progress,
    /// Última comprobación con `cargo check`.
    pub check: CheckState,
    /// Ajustes del profesor IA.
    pub ai: AiSettings,
    pub chat: ChatState,
}

impl AppContext {
    pub fn new(metas: impl IntoIterator<Item = &'static SessionMeta>) -> Self {
        Self {
            ui: UiState::default(),
            project: ProjectState::default(),
            editor: EditorState::default(),
            terminal: TerminalState::default(),
            buffers: ScratchBuffers::new(metas),
            progress: Progress::default(),
            check: CheckState::default(),
            ai: AiSettings::default(),
            chat: ChatState::default(),
        }
    }

    /// Reabre el proyecto y el archivo con los que se cerró la aplicación.
    pub fn restaurar_sesion(&mut self) {
        let Ok(snapshot) = load_session() else {
            return;
        };
        self.ui.theme = snapshot.theme;
        self.progress = snapshot.progress;
        self.editor.options = snapshot.editor;
        self.ai = snapshot.ai;
        let Some(project) = snapshot.selected_project else {
            return;
        };

        self.project.selected_project = Some(project);
        self.project.selected_file = snapshot.selected_file;
        self.cargar_archivo_proyecto_activo();
    }

    /// Código que muestra el editor: el archivo del proyecto abierto o, si no
    /// hay proyecto, el búfer de práctica de la sesión activa.
    pub fn obtener_codigo_activo(&self) -> &str {
        if self.project.selected_project.is_some() {
            &self.project.shared_project_code
        } else {
            &self.buffers.get(self.ui.ruta_actual).code
        }
    }

    pub fn obtener_editor_activo_mut(&mut self) -> (&mut String, SharedOutput) {
        if self.project.selected_project.is_some() {
            (
                &mut self.project.shared_project_code,
                SharedOutput::clone(&self.project.shared_project_output),
            )
        } else {
            let buffer = self.buffers.get_mut(self.ui.ruta_actual);
            let output = SharedOutput::clone(&buffer.output);
            (&mut buffer.code, output)
        }
    }

    pub fn obtener_output_activo(&self) -> SharedOutput {
        if self.project.selected_project.is_some() {
            SharedOutput::clone(&self.project.shared_project_output)
        } else {
            SharedOutput::clone(&self.buffers.get(self.ui.ruta_actual).output)
        }
    }

    /// Ruta del archivo `target` relativa al proyecto `project`, con `/`.
    fn ruta_relativa_al_proyecto(&self, project: &str, target: &std::path::Path) -> String {
        let project_dir = ProjectService::resolve_project_dir(&self.terminal.term_cwd, project);
        target
            .strip_prefix(project_dir)
            .unwrap_or(target)
            .to_string_lossy()
            .replace('\\', "/")
    }

    pub fn cargar_archivo_proyecto_activo(&mut self) {
        let Some(project) = self.project.selected_project.clone() else {
            return;
        };

        match ProjectService::load_selected_file(
            &self.terminal.term_cwd,
            &project,
            self.project.selected_file.as_deref(),
        ) {
            Ok((target_file, content)) => {
                let relative = self.ruta_relativa_al_proyecto(&project, &target_file);
                let (code, _) = self.obtener_editor_activo_mut();
                *code = content;
                self.editor.project_editor_status = format!("Cargado · {relative}");
                self.editor.project_editor_path = Some(relative);
            }
            Err(error) => {
                self.editor.project_editor_status = error.to_string();
            }
        }
    }

    /// Aplica lo que la terminal dejó pendiente: un proyecto recién creado con
    /// `cargo new` o un `Cargo.toml` modificado por un comando.
    pub fn sincronizar_proyecto_terminal(&mut self) {
        let pending = self
            .terminal
            .term_pending_project
            .lock()
            .ok()
            .and_then(|mut event| event.take());

        if let Some((project_dir, project_name, is_lib)) = pending {
            let entrypoint = if is_lib { "src/lib.rs" } else { "src/main.rs" };
            let target_file = project_dir.join(entrypoint);

            // La ruta entregada por el evento es la que Cargo acaba de crear.
            // Mantenerla directamente evita perder proyectos anidados cuando
            // la terminal ya estaba dentro de otro proyecto.
            self.terminal.term_cwd = project_dir;
            self.project.selected_project = Some(project_name);
            self.project.selected_file = Some(entrypoint.to_owned());

            match ProjectService::read_file(&target_file) {
                Ok(content) => self.project.shared_project_code = content,
                Err(error) => {
                    self.project.shared_project_code.clear();
                    self.editor.project_editor_status = error.to_string();
                }
            }
        }

        let pending_manifest = self
            .terminal
            .term_pending_manifest
            .lock()
            .ok()
            .and_then(|mut manifest| manifest.take());

        if self.project.selected_file.as_deref() == Some("Cargo.toml")
            && let Some(manifest_path) = pending_manifest
        {
            match ProjectService::read_file(&manifest_path) {
                Ok(content) => self.project.shared_project_code = content,
                Err(error) => self.editor.project_editor_status = error.to_string(),
            }
        }
    }

    /// Cambia entre modo oscuro y claro y lo recuerda para la próxima vez.
    pub fn alternar_tema(&mut self) {
        self.establecer_tema(self.ui.theme.toggled());
    }

    /// Fija el modo de apariencia y lo recuerda para la próxima vez.
    pub fn establecer_tema(&mut self, theme: crate::core::preferences::ThemeMode) {
        if self.ui.theme != theme {
            self.ui.theme = theme;
            self.guardar_preferencias();
        }
    }

    /// Guarda el proyecto abierto y el modo de apariencia.
    ///
    /// Es una comodidad: si falla, basta con dejar constancia en el registro.
    fn guardar_preferencias(&self) {
        if let Err(error) = save_session(&SessionSnapshot {
            selected_project: self.project.selected_project.clone(),
            selected_file: self.project.selected_file.clone(),
            theme: self.ui.theme,
            progress: self.progress.clone(),
            editor: self.editor.options,
            ai: self.ai.clone(),
        }) {
            tracing::warn!(%error, "No se pudo guardar la sesión");
        }
    }

    /// Lanza `cargo check` en segundo plano. Con `target`, además decide si el
    /// reto queda superado (y ejecuta el programa si el reto espera una salida).
    pub fn lanzar_comprobacion(&mut self, ctx: &eframe::egui::Context, target: Option<Target>) {
        if self.check.running {
            return;
        }
        let code = self.obtener_codigo_activo().to_owned();
        let project_dir = self.project.selected_project.as_deref().map(|project| {
            crate::tools::project_explorer::selector::buscar_ruta_proyecto(
                &self.terminal.term_cwd,
                project,
            )
        });
        let run_program = target.is_some_and(|target| target.expects.is_some());
        let slot = self.check.start(code.clone(), target);
        let ctx = ctx.clone();

        let task = self
            .terminal
            .task_manager
            .spawn("cargo-check-codelab", move || {
                let report =
                    crate::services::check::check_code(&code, project_dir.as_deref(), run_program);
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(report);
                }
                ctx.request_repaint();
            });
        if let Err(error) = task {
            tracing::warn!(%error, "No se pudo lanzar cargo check");
            self.check.abort();
        }
    }

    /// Recoge el resultado de la comprobación si ya terminó. Un reto superado
    /// queda guardado en el progreso.
    pub fn recoger_comprobacion(&mut self) {
        let Some(outcome) = self.check.collect() else {
            return;
        };
        self.ui.mostrar_console_drawer = true;
        self.ui.output_tab = if self.check.diagnostics.is_empty() {
            crate::app::state::OutputTab::Output
        } else {
            crate::app::state::OutputTab::Problems
        };
        if let Some(verdict) = outcome
            && verdict.passed
            && self
                .progress
                .mark_done(verdict.session, verdict.step, verdict.total)
        {
            self.guardar_progreso();
        }
    }

    /// Cambia las ayudas del editor y las recuerda para la próxima vez.
    pub fn establecer_opciones_editor(&mut self, options: crate::core::preferences::EditorOptions) {
        if self.editor.options != options {
            self.editor.options = options;
            self.guardar_preferencias();
        }
    }

    /// Cambia los ajustes del profesor y los recuerda.
    pub fn establecer_ai(&mut self, settings: AiSettings) {
        if self.ai != settings {
            self.ai = settings;
            self.chat.test_result = None;
            self.guardar_preferencias();
        }
    }

    /// Clave guardada para la conexión actual, si usa una.
    fn clave_actual(&self) -> Option<String> {
        match self.ai.connection {
            Some(Connection::Api(provider)) => crate::services::secrets::load_key(provider),
            _ => None,
        }
    }

    /// Guarda la clave que el estudiante escribió para `provider`.
    pub fn guardar_clave(&mut self, provider: ApiProvider) {
        let key = std::mem::take(&mut self.chat.key_draft);
        if key.trim().is_empty() {
            return;
        }
        if let Err(error) = crate::services::secrets::save_key(provider, &key) {
            tracing::warn!(%error, "No se pudo guardar la clave API");
            self.chat.test_result = Some(Err(format!("No se pudo guardar la clave: {error}")));
        } else {
            self.chat.test_result = None;
        }
    }

    pub fn borrar_clave(&mut self, provider: ApiProvider) {
        crate::services::secrets::delete_key(provider);
        self.chat.test_result = None;
    }

    /// Prueba la conexión elegida en segundo plano.
    pub fn probar_conexion(&mut self, ctx: &eframe::egui::Context) {
        if self.chat.test_pending.is_some() {
            return;
        }
        let settings = self.ai.clone();
        let key = self.clave_actual();
        let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
        self.chat.test_pending = Some(std::sync::Arc::clone(&slot));
        self.chat.test_result = None;
        let ctx = ctx.clone();
        let task = self
            .terminal
            .task_manager
            .spawn("probar-profesor", move || {
                let result = crate::services::ai::test(&settings, key);
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(result);
                }
                ctx.request_repaint();
            });
        if let Err(error) = task {
            self.chat.test_pending = None;
            self.chat.test_result = Some(Err(error.to_string()));
        }
    }

    /// Envía una pregunta al profesor en segundo plano.
    pub fn preguntar(&mut self, ctx: &eframe::egui::Context, text: String, context: ChatContext) {
        if self.chat.is_waiting() || !self.ai.is_ready() || text.trim().is_empty() {
            return;
        }
        self.chat.push_student(text);
        let request = crate::services::ai::Request {
            settings: self.ai.clone(),
            api_key: self.clave_actual(),
            context,
            history: self.chat.messages.clone(),
        };
        let slot = std::sync::Arc::new(std::sync::Mutex::new(None));
        self.chat.pending = Some(std::sync::Arc::clone(&slot));
        let ctx = ctx.clone();
        let task = self.terminal.task_manager.spawn("profesor-ia", move || {
            let result = crate::services::ai::ask(&request);
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(result);
            }
            ctx.request_repaint();
        });
        if let Err(error) = task {
            self.chat.pending = None;
            self.chat.error = Some(error.to_string());
        }
    }

    /// Recoge la respuesta del profesor y el resultado de la prueba, si llegaron.
    pub fn recoger_profesor(&mut self) {
        self.chat.collect();
        self.chat.collect_test();
    }

    /// Contexto para el profesor según lo que el estudiante permitió compartir.
    pub fn contexto_profesor(&self, place: String, with_code: bool) -> ChatContext {
        let code = (with_code && self.ai.share_code)
            .then(|| self.obtener_codigo_activo().to_owned())
            .filter(|code| !code.trim().is_empty());
        let errors = if with_code && self.ai.share_errors {
            self.check
                .fresh_diagnostics(self.obtener_codigo_activo())
                .iter()
                .map(|d| {
                    format!(
                        "{} (línea {}): {}",
                        d.code.as_deref().unwrap_or("aviso"),
                        d.line,
                        d.message
                    )
                })
                .take(8)
                .collect()
        } else {
            Vec::new()
        };
        ChatContext {
            place,
            code,
            errors,
        }
    }

    /// Olvida los retos superados.
    pub fn borrar_progreso(&mut self) {
        self.progress.reset();
        self.check.verdict = None;
        self.guardar_preferencias();
    }

    /// Guarda el progreso tras superar un reto.
    pub fn guardar_progreso(&self) {
        self.guardar_preferencias();
    }

    pub fn guardar_proyecto_activo(&mut self) {
        let Some(project) = self.project.selected_project.clone() else {
            return;
        };

        let content = self.project.shared_project_code.clone();
        match ProjectService::save_selected_file(
            &self.terminal.term_cwd,
            &project,
            self.project.selected_file.as_deref(),
            &content,
        ) {
            Ok(target_file) => {
                let relative = self.ruta_relativa_al_proyecto(&project, &target_file);
                self.editor.project_editor_status = format!("Guardado · {relative}");
                self.editor.project_editor_path = Some(relative);
                self.editor.project_editor_code = content;
                // La sesión guardada es una comodidad: si falla, el archivo ya
                // está en disco y basta con dejar constancia en el registro.
                self.guardar_preferencias();
            }
            Err(error) => {
                self.editor.project_editor_status = format!("No se pudo guardar: {error}");
            }
        }
    }
}

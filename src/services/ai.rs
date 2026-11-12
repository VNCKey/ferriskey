//! Conexión con el profesor: CLI instalada, API de Anthropic/OpenAI u Ollama.
//! Todo es bloqueante; se llama siempre desde un hilo en segundo plano.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::core::ai::{
    AiSettings, ApiProvider, ChatContext, ChatMessage, CliTool, Connection, Role, system_prompt,
};

const TIMEOUT: Duration = Duration::from_secs(120);

/// Una pregunta lista para enviar.
pub struct Request {
    pub settings: AiSettings,
    pub api_key: Option<String>,
    pub context: ChatContext,
    pub history: Vec<ChatMessage>,
}

/// Envía la conversación y devuelve la respuesta del profesor.
pub fn ask(request: &Request) -> Result<String, String> {
    let system = system_prompt(request.settings.style, &request.context);
    match request.settings.connection {
        None => Err("El profesor no tiene ninguna conexión elegida.".into()),
        Some(Connection::Cli(tool)) => ask_cli(tool, &system, &request.history),
        Some(Connection::Api(provider)) => {
            let key = request
                .api_key
                .as_deref()
                .ok_or("Falta la clave API. Añádela en Configuración › Profesor IA.")?;
            ask_api(provider, key, &request.settings, &system, &request.history)
        }
        Some(Connection::Ollama) => ask_ollama(&request.settings, &system, &request.history),
    }
}

/// Comprueba la conexión con una pregunta mínima.
pub fn test(settings: &AiSettings, api_key: Option<String>) -> Result<(), String> {
    let request = Request {
        settings: settings.clone(),
        api_key,
        context: ChatContext::default(),
        history: vec![ChatMessage {
            role: Role::Student,
            text: "Responde solo con la palabra OK.".into(),
        }],
    };
    ask(&request).map(|_| ())
}

// ── CLI ──────────────────────────────────────────────────────────────────

/// ¿Está `tool` en el PATH?
pub fn cli_installed(tool: CliTool) -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|dir| dir.join(tool.command()).is_file())
    })
}

fn transcript(system: &str, history: &[ChatMessage]) -> String {
    let mut text = format!("{system}\n--- Conversación ---\n");
    for message in history {
        let who = match message.role {
            Role::Student => "Estudiante",
            Role::Teacher => "Profesor",
        };
        text.push_str(&format!("{who}: {}\n\n", message.text));
    }
    text.push_str("Profesor:");
    text
}

fn ask_cli(tool: CliTool, system: &str, history: &[ChatMessage]) -> Result<String, String> {
    if !cli_installed(tool) {
        return Err(format!(
            "No encuentro «{}» en tu PATH. Instálalo e inicia sesión, o elige otra conexión.",
            tool.command()
        ));
    }
    let prompt = transcript(system, history);
    // Directorio vacío y sin herramientas: el profesor solo habla, no toca archivos.
    let dir = std::env::temp_dir().join("ferrispe-profesor");
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;

    match tool {
        CliTool::Claude => {
            let mut command = Command::new("claude");
            command
                .args(["-p", "--tools", "", "--no-session-persistence"])
                .current_dir(&dir);
            run_with_stdin(command, &prompt)
        }
        CliTool::Codex => {
            let out = dir.join("respuesta.txt");
            let _ = std::fs::remove_file(&out);
            let mut command = Command::new("codex");
            command
                .args([
                    "exec",
                    "--skip-git-repo-check",
                    "--ephemeral",
                    "-s",
                    "read-only",
                    "-C",
                ])
                .arg(&dir)
                .arg("-o")
                .arg(&out)
                .arg("-");
            run_with_stdin(command, &prompt)?;
            read_nonempty(&out)
        }
    }
}

fn read_nonempty(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let text = text.trim();
    if text.is_empty() {
        Err("La herramienta no devolvió ninguna respuesta.".into())
    } else {
        Ok(text.to_owned())
    }
}

/// Ejecuta `command` con `input` por la entrada estándar y un tiempo máximo.
fn run_with_stdin(mut command: Command, input: &str) -> Result<String, String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("No se pudo lanzar la herramienta: {error}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let reader = |stream: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut buffer = String::new();
            if let Some(mut stream) = stream {
                let _ = stream.read_to_string(&mut buffer);
            }
            buffer
        })
    };
    let stdout = reader(child.stdout.take().map(|s| Box::new(s) as _));
    let stderr = reader(child.stderr.take().map(|s| Box::new(s) as _));

    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("El profesor tardó demasiado en responder.".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(error) => return Err(error.to_string()),
        }
    };
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    if !status.success() {
        let detail = err.trim();
        return Err(if detail.is_empty() {
            "La herramienta terminó con un error. ¿Has iniciado sesión en ella?".into()
        } else {
            detail.lines().last().unwrap_or(detail).to_owned()
        });
    }
    let out = out.trim();
    if out.is_empty() {
        Err("La herramienta no devolvió ninguna respuesta.".into())
    } else {
        Ok(out.to_owned())
    }
}

// ── HTTP ─────────────────────────────────────────────────────────────────

fn messages_json(history: &[ChatMessage]) -> Vec<Value> {
    history
        .iter()
        .map(|message| {
            let role = match message.role {
                Role::Student => "user",
                Role::Teacher => "assistant",
            };
            json!({ "role": role, "content": message.text })
        })
        .collect()
}

fn post(url: &str, headers: &[(&str, &str)], body: &Value) -> Result<Value, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let mut request = agent.post(url).header("User-Agent", "FerrisPE-Desktop/0.1");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut response = request.send_json(body).map_err(describe_http_error)?;
    response
        .body_mut()
        .read_json::<Value>()
        .map_err(|_| "La respuesta del proveedor no tiene el formato esperado.".to_owned())
}

fn describe_http_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(401 | 403) => {
            "El proveedor rechazó la clave. Revísala en Configuración › Profesor IA.".into()
        }
        ureq::Error::StatusCode(429) => {
            "Demasiadas peticiones o sin saldo en la cuenta del proveedor.".into()
        }
        ureq::Error::StatusCode(code) => format!("El proveedor respondió con el error {code}."),
        other => format!("No se pudo conectar: {other}"),
    }
}

fn ask_api(
    provider: ApiProvider,
    key: &str,
    settings: &AiSettings,
    system: &str,
    history: &[ChatMessage],
) -> Result<String, String> {
    let model = provider.model(settings.tier);
    let answer = match provider {
        ApiProvider::Anthropic => {
            let body = json!({
                "model": model,
                "max_tokens": 1024,
                "system": system,
                "messages": messages_json(history),
            });
            let value = post(
                "https://api.anthropic.com/v1/messages",
                &[("x-api-key", key), ("anthropic-version", "2023-06-01")],
                &body,
            )?;
            value["content"][0]["text"].as_str().map(str::to_owned)
        }
        ApiProvider::OpenAi => {
            let mut messages = vec![json!({ "role": "system", "content": system })];
            messages.extend(messages_json(history));
            let body = json!({ "model": model, "messages": messages });
            let bearer = format!("Bearer {key}");
            let value = post(
                "https://api.openai.com/v1/chat/completions",
                &[("Authorization", bearer.as_str())],
                &body,
            )?;
            value["choices"][0]["message"]["content"]
                .as_str()
                .map(str::to_owned)
        }
    };
    answer.ok_or_else(|| "El proveedor no devolvió texto.".to_owned())
}

fn ask_ollama(
    settings: &AiSettings,
    system: &str,
    history: &[ChatMessage],
) -> Result<String, String> {
    let mut messages = vec![json!({ "role": "system", "content": system })];
    messages.extend(messages_json(history));
    let body = json!({ "model": settings.ollama_model, "messages": messages, "stream": false });
    let url = format!("{}/api/chat", settings.ollama_url.trim_end_matches('/'));
    let value = post(&url, &[], &body)
        .map_err(|error| format!("{error} ¿Está Ollama en marcha y el modelo descargado?"))?;
    value["message"]["content"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "Ollama no devolvió texto.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Usa la CLI real del equipo y consume una consulta mínima de su plan.
    #[test]
    #[ignore = "necesita claude instalado y con sesión iniciada"]
    fn claude_cli_answers() {
        let settings = AiSettings {
            connection: Some(Connection::Cli(CliTool::Claude)),
            ..AiSettings::default()
        };
        let answer = test(&settings, None);
        assert!(answer.is_ok(), "{answer:?}");
    }

    #[test]
    #[ignore = "necesita codex instalado y con sesión iniciada"]
    fn codex_cli_answers() {
        let settings = AiSettings {
            connection: Some(Connection::Cli(CliTool::Codex)),
            ..AiSettings::default()
        };
        let answer = test(&settings, None);
        assert!(answer.is_ok(), "{answer:?}");
    }

    #[test]
    fn missing_key_and_connection_give_clear_errors() {
        let mut request = Request {
            settings: AiSettings::default(),
            api_key: None,
            context: ChatContext::default(),
            history: Vec::new(),
        };
        assert!(ask(&request).unwrap_err().contains("conexión"));
        request.settings.connection = Some(Connection::Api(ApiProvider::Anthropic));
        assert!(ask(&request).unwrap_err().contains("clave"));
    }
}

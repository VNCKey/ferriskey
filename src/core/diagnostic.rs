//! Avisos y errores del compilador, leídos del JSON de `cargo check`.

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// Un aviso o error con su posición en el archivo (líneas y columnas desde 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// `E0382`, `unused_variables`…
    pub code: Option<String>,
    /// Mensaje para el estudiante, en español cuando se conoce el código.
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    /// Columna donde termina el fragmento marcado (en la misma línea).
    pub end_column: usize,
    /// Sesión del curso que explica este error.
    pub session: Option<&'static str>,
    /// El código sobra (variable, `mut` o importación sin usar).
    pub unused: bool,
}

/// Lee los mensajes de `cargo check --message-format=json`. Cada línea de la
/// salida es un objeto JSON; solo interesan los avisos y errores con posición.
pub fn parse_cargo_json(output: &str) -> Vec<Diagnostic> {
    let mut found: Vec<Diagnostic> = Vec::new();

    for line in output.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if value["reason"] != "compiler-message" {
            continue;
        }
        let message = &value["message"];
        let severity = match message["level"].as_str() {
            Some("error") => Severity::Error,
            Some("warning") => Severity::Warning,
            _ => continue,
        };
        let Some(span) = message["spans"]
            .as_array()
            .and_then(|spans| spans.iter().find(|span| span["is_primary"] == true))
        else {
            continue;
        };

        let code = message["code"]["code"].as_str().map(str::to_owned);
        let original = message["message"].as_str().unwrap_or_default();
        let (text, session, unused) = translate(code.as_deref(), original);

        let line_start = span["line_start"].as_u64().unwrap_or(1) as usize;
        let column = span["column_start"].as_u64().unwrap_or(1) as usize;
        let end_column = if span["line_end"].as_u64() == span["line_start"].as_u64() {
            (span["column_end"].as_u64().unwrap_or(0) as usize).max(column + 1)
        } else {
            column + 1
        };

        let diagnostic = Diagnostic {
            severity,
            code,
            message: text,
            file: span["file_name"].as_str().unwrap_or_default().to_owned(),
            line: line_start,
            column,
            end_column,
            session,
            unused,
        };
        if !found.contains(&diagnostic) {
            found.push(diagnostic);
        }
    }

    found
}

/// Mensaje en español, sesión que lo explica y si marca código que sobra.
fn translate(code: Option<&str>, original: &str) -> (String, Option<&'static str>, bool) {
    let known = |text: &str, session: Option<&'static str>, unused: bool| {
        (text.to_owned(), session, unused)
    };
    match code {
        Some("unused_variables") => known(
            "Variable sin usar. Si es a propósito, empieza su nombre con `_`.",
            None,
            true,
        ),
        Some("unused_mut") => known(
            "Este `mut` no hace falta: la variable nunca cambia.",
            None,
            true,
        ),
        Some("unused_imports") => known("Importación que no se usa.", None, true),
        Some("unused_assignments") => known("Este valor se asigna pero nunca se lee.", None, true),
        Some("dead_code") => known("Código que nunca se usa.", None, true),
        Some("E0382") => known(
            "Valor usado después de moverse. Ya no es suyo: préstalo con `&` o clónalo.",
            Some("memory"),
            false,
        ),
        Some("E0499") => known(
            "Dos préstamos mutables a la vez del mismo valor.",
            Some("memory"),
            false,
        ),
        Some("E0502") => known(
            "No se puede prestar como mutable mientras hay préstamos compartidos.",
            Some("memory"),
            false,
        ),
        Some("E0505") => known(
            "Se movió un valor que todavía está prestado.",
            Some("memory"),
            false,
        ),
        Some("E0384") => known(
            "No se puede asignar dos veces a una variable inmutable. Usa `let mut`.",
            Some("concepts"),
            false,
        ),
        Some("E0596") => known(
            "Para modificar este valor hay que declararlo o prestarlo como `mut`.",
            Some("concepts"),
            false,
        ),
        Some("E0308") => known(
            "Los tipos no coinciden: se esperaba otro tipo.",
            Some("concepts"),
            false,
        ),
        Some("E0425") => known(
            "No se encuentra ese nombre. ¿Lo declaraste antes de usarlo?",
            Some("concepts"),
            false,
        ),
        Some("E0282") => known(
            "El compilador no puede deducir el tipo: indícalo con `: Tipo`.",
            Some("concepts"),
            false,
        ),
        Some("E0432" | "E0433") => known(
            "No se encuentra ese crate o módulo. Si es un crate externo, añádelo con `cargo add`.",
            Some("foundations"),
            false,
        ),
        Some("E0106") => known(
            "Falta indicar el lifetime de esta referencia.",
            Some("lifetimes"),
            false,
        ),
        Some("E0597") => known(
            "La referencia vive más que el valor al que apunta.",
            Some("lifetimes"),
            false,
        ),
        Some("E0515") => known(
            "No puedes devolver una referencia a un valor local de la función.",
            Some("lifetimes"),
            false,
        ),
        Some("E0277") => known(
            "Este tipo no implementa el trait que se necesita.",
            Some("traits"),
            false,
        ),
        Some("E0599") => known("Este tipo no tiene ese método.", Some("traits"), false),
        _ => (original.to_owned(), None, false),
    }
}

#[cfg(test)]
mod tests {
    use super::{Severity, parse_cargo_json};

    fn message(level: &str, code: Option<&str>, text: &str, line: u32, c0: u32, c1: u32) -> String {
        let code = code.map_or("null".to_owned(), |c| format!(r#"{{"code":"{c}"}}"#));
        format!(
            r#"{{"reason":"compiler-message","message":{{"level":"{level}","message":"{text}","code":{code},"spans":[{{"file_name":"src/main.rs","is_primary":true,"line_start":{line},"line_end":{line},"column_start":{c0},"column_end":{c1}}}]}}}}"#
        )
    }

    #[test]
    fn reads_an_error_and_translates_it() {
        let json = message("error", Some("E0382"), "borrow of moved value", 10, 5, 13);
        let found = parse_cargo_json(&json);
        assert_eq!(found.len(), 1);
        let d = &found[0];
        assert_eq!(
            (d.severity, d.line, d.column, d.end_column),
            (Severity::Error, 10, 5, 13)
        );
        assert_eq!(d.session, Some("memory"));
        assert!(d.message.starts_with("Valor usado después de moverse"));
        assert!(!d.unused);
    }

    #[test]
    fn unused_code_is_flagged() {
        let json = message(
            "warning",
            Some("unused_variables"),
            "unused variable: `x`",
            3,
            9,
            10,
        );
        let d = &parse_cargo_json(&json)[0];
        assert_eq!(d.severity, Severity::Warning);
        assert!(d.unused);
    }

    #[test]
    fn unknown_codes_keep_the_original_message() {
        let json = message("error", Some("E9999"), "something odd", 1, 1, 2);
        assert_eq!(parse_cargo_json(&json)[0].message, "something odd");
    }

    #[test]
    fn ignores_noise_and_duplicates() {
        let one = message("warning", Some("dead_code"), "unused", 2, 1, 5);
        let output = format!(
            "not json\n{{\"reason\":\"build-finished\",\"success\":true}}\n{one}\n{one}\n{}",
            r#"{"reason":"compiler-message","message":{"level":"warning","message":"1 warning emitted","code":null,"spans":[]}}"#
        );
        assert_eq!(parse_cargo_json(&output).len(), 1);
    }
}

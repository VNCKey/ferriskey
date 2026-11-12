use eframe::egui;
use std::collections::{HashMap, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, Theme};
use syntect::parsing::{SyntaxDefinition, SyntaxSet};
use syntect::util::LinesWithEndings;

const MAX_HIGHLIGHT_CACHE_ENTRIES: usize = 512;

#[derive(Clone)]
struct CachedHighlight {
    source: String,
    extension: String,
    font_size_bits: u32,
    theme_signature: u64,
    rainbow: bool,
    job: egui::text::LayoutJob,
}

#[derive(Default)]
struct HighlightCache {
    entries: HashMap<u64, CachedHighlight>,
    computations: usize,
}

static HIGHLIGHT_CACHE: OnceLock<Mutex<HighlightCache>> = OnceLock::new();

fn highlight_cache() -> &'static Mutex<HighlightCache> {
    HIGHLIGHT_CACHE.get_or_init(|| Mutex::new(HighlightCache::default()))
}

fn theme_signature(theme: &Theme) -> u64 {
    let mut hasher = DefaultHasher::new();
    theme.name.hash(&mut hasher);
    theme.author.hash(&mut hasher);
    theme.scopes.len().hash(&mut hasher);
    theme.settings.foreground.hash(&mut hasher);
    theme.settings.background.hash(&mut hasher);
    hasher.finish()
}

fn highlight_key(
    source: &str,
    extension: &str,
    font_size: f32,
    theme_signature: u64,
    rainbow: bool,
) -> u64 {
    let mut hasher = DefaultHasher::new();
    rainbow.hash(&mut hasher);
    source.hash(&mut hasher);
    extension.hash(&mut hasher);
    font_size.to_bits().hash(&mut hasher);
    theme_signature.hash(&mut hasher);
    hasher.finish()
}

/// Temas de resaltado de la aplicación: los de syntect más **Brasa**, el del
/// modo oscuro.
pub fn cargar_temas() -> syntect::highlighting::ThemeSet {
    let mut themes = syntect::highlighting::ThemeSet::load_defaults();
    match syntect::highlighting::ThemeSet::load_from_reader(&mut std::io::Cursor::new(
        crate::assets::syntaxes::BRASA,
    )) {
        Ok(brasa) => {
            themes.themes.insert("brasa".to_owned(), brasa);
        }
        Err(error) => tracing::warn!(%error, "No se pudo cargar el tema Brasa"),
    }
    themes
}

/// Carga la paleta de sintaxis de la aplicación y añade TOML a los lenguajes
/// predeterminados de syntect, que no lo incluye en su dump estándar.
pub fn cargar_syntax_set() -> SyntaxSet {
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();

    if let Ok(toml) = SyntaxDefinition::load_from_str(crate::assets::syntaxes::TOML, true, None) {
        builder.add(toml);
    }

    builder.build()
}

pub fn rust_layouter(
    ui: &egui::Ui,
    string: &str,
    wrap_width: f32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
) -> std::sync::Arc<egui::Galley> {
    syntax_layouter(ui, string, wrap_width, syntax_set, theme, "rs")
}

pub fn syntax_layouter(
    ui: &egui::Ui,
    string: &str,
    wrap_width: f32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
) -> std::sync::Arc<egui::Galley> {
    syntax_layouter_with_font_size(ui, string, wrap_width, syntax_set, theme, extension, 14.0)
}

pub fn syntax_layouter_with_font_size(
    ui: &egui::Ui,
    string: &str,
    wrap_width: f32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
    font_size: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = cached_highlight_job(string, syntax_set, theme, extension, font_size, false);
    job.wrap.max_width = wrap_width;
    ui.painter().layout_job(job)
}

/// Tamaño de letra del editor del Code Lab.
pub const EDITOR_FONT_SIZE: f32 = 14.0;

/// Igual que [`syntax_layouter`], para el editor del Code Lab: puede pintar
/// cada nivel de paréntesis, corchetes y llaves de un color.
pub fn editor_layouter(
    ui: &egui::Ui,
    string: &str,
    wrap_width: f32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
    rainbow: bool,
) -> std::sync::Arc<egui::Galley> {
    let mut job = cached_highlight_job(
        string,
        syntax_set,
        theme,
        extension,
        EDITOR_FONT_SIZE,
        rainbow,
    );
    job.wrap.max_width = wrap_width;
    ui.painter().layout_job(job)
}

fn cached_highlight_job(
    string: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
    font_size: f32,
    rainbow: bool,
) -> egui::text::LayoutJob {
    let theme_signature = theme_signature(theme);
    let key = highlight_key(string, extension, font_size, theme_signature, rainbow);
    let font_size_bits = font_size.to_bits();
    let mut cache = highlight_cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    if let Some(cached) = cache.entries.get(&key)
        && cached.source == string
        && cached.extension == extension
        && cached.font_size_bits == font_size_bits
        && cached.theme_signature == theme_signature
        && cached.rainbow == rainbow
    {
        return cached.job.clone();
    }

    let job = build_highlight_job(string, syntax_set, theme, extension, font_size, rainbow);
    cache.computations += 1;

    if cache.entries.len() >= MAX_HIGHLIGHT_CACHE_ENTRIES {
        cache.entries.clear();
    }

    cache.entries.insert(
        key,
        CachedHighlight {
            source: string.to_owned(),
            extension: extension.to_owned(),
            font_size_bits,
            theme_signature,
            rainbow,
            job: job.clone(),
        },
    );

    job
}

fn build_highlight_job(
    string: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
    font_size: f32,
    rainbow: bool,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();

    let syntax = syntax_set
        .find_syntax_by_extension(extension)
        .unwrap_or_else(|| syntax_set.find_syntax_plain_text());
    let mut h = HighlightLines::new(syntax, theme);
    let font_id = egui::FontId::monospace(font_size);
    let brackets = if rainbow {
        bracket_depths(string)
    } else {
        Vec::new()
    };
    let mut next_bracket = 0;
    let mut offset = 0;

    for line in LinesWithEndings::from(string) {
        let ranges: Vec<(Style, &str)> = h.highlight_line(line, syntax_set).unwrap_or_default();
        for (style, text) in ranges {
            let color =
                egui::Color32::from_rgb(style.foreground.r, style.foreground.g, style.foreground.b);
            let format = egui::TextFormat::simple(font_id.clone(), color);

            // Sin paréntesis de colores el trozo se añade tal cual.
            if next_bracket >= brackets.len() {
                job.append(text, 0.0, format);
                offset += text.len();
                continue;
            }

            let mut run_start = 0;
            for (index, _) in text.char_indices() {
                let Some(&(position, depth)) = brackets.get(next_bracket) else {
                    break;
                };
                if position != offset + index {
                    continue;
                }
                if run_start < index {
                    job.append(&text[run_start..index], 0.0, format.clone());
                }
                let mut bracket_format = format.clone();
                bracket_format.color = RAINBOW[depth % RAINBOW.len()];
                job.append(&text[index..=index], 0.0, bracket_format);
                run_start = index + 1;
                next_bracket += 1;
            }
            job.append(&text[run_start..], 0.0, format);
            offset += text.len();
        }
    }

    if !string.ends_with('\n') && job.text.ends_with('\n') {
        job.text.pop();
    }

    job
}

/// Colores de los niveles de anidamiento, de fuera hacia dentro.
const RAINBOW: [egui::Color32; 3] = [
    egui::Color32::from_rgb(245, 196, 106),
    egui::Color32::from_rgb(199, 162, 255),
    egui::Color32::from_rgb(127, 209, 232),
];

/// Posición (en bytes) y nivel de cada `(`, `)`, `[`, `]`, `{` y `}` del
/// código, sin contar los que están dentro de textos o comentarios.
pub fn bracket_depths(source: &str) -> Vec<(usize, usize)> {
    let bytes = source.as_bytes();
    let mut result = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let mut nesting = 1;
                i += 2;
                while i < bytes.len() && nesting > 0 {
                    if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                        nesting += 1;
                        i += 2;
                    } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                        nesting -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            // `'a'` y `'\n'` son caracteres; `'a` es un lifetime.
            b'\'' => {
                if bytes.get(i + 1) == Some(&b'\\') {
                    i += 2;
                    while i < bytes.len() && bytes[i] != b'\'' && bytes[i] != b'\n' {
                        i += 1;
                    }
                    i += 1;
                } else if bytes.get(i + 2) == Some(&b'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => {
                result.push((i, depth));
                depth += 1;
                i += 1;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                result.push((i, depth));
                i += 1;
            }
            _ => i += 1,
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syntect_reconoce_toml_con_la_sintaxis_de_ferrispe() {
        let syntax_set = cargar_syntax_set();
        let syntax = syntax_set
            .find_syntax_by_extension("toml")
            .expect("FerrisPE debe incluir resaltado TOML");

        assert_eq!(syntax.name, "TOML");
    }

    #[test]
    fn toml_aplica_varios_colores_de_la_paleta_del_editor() {
        use std::collections::HashSet;
        use syntect::easy::HighlightLines;
        let syntax_set = cargar_syntax_set();
        let syntax = syntax_set
            .find_syntax_by_extension("toml")
            .expect("FerrisPE debe incluir resaltado TOML");
        let theme_set = cargar_temas();
        let theme = &theme_set.themes[crate::ui::palette::syntax_theme()];
        let mut highlighter = HighlightLines::new(syntax, theme);
        let ranges = highlighter
            .highlight_line(
                "[profile.release]\nopt-level = 3\nstrip = \"symbols\"\n",
                &syntax_set,
            )
            .expect("el resaltado TOML debe ser válido");
        let colores: HashSet<_> = ranges.iter().map(|(style, _)| style.foreground).collect();

        assert!(colores.len() >= 3, "TOML debe mostrar colores semánticos");
    }

    #[test]
    fn cache_reutiliza_el_resaltado_estatico_entre_frames() {
        let syntax_set = cargar_syntax_set();
        let theme_set = cargar_temas();
        let theme = &theme_set.themes[crate::ui::palette::syntax_theme()];
        let source = "let ferrispe_cache_test: u32 = 42;";

        {
            let mut cache = highlight_cache()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cache.entries.clear();
            cache.computations = 0;
        }

        for _ in 0..120 {
            let job = cached_highlight_job(source, &syntax_set, theme, "rs", 12.0, false);
            assert_eq!(job.text, source);
        }

        let cache = highlight_cache()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        assert_eq!(cache.computations, 1);
        assert_eq!(cache.entries.len(), 1);
    }

    #[test]
    fn los_parentesis_se_colorean_por_nivel() {
        let source = "fn f(a: (u8, u8)) { [1] }";
        let niveles: Vec<usize> = bracket_depths(source).iter().map(|&(_, d)| d).collect();
        // ( ( ) ) { [ ] }
        assert_eq!(niveles, [0, 1, 1, 0, 0, 1, 1, 0]);
    }

    #[test]
    fn textos_comentarios_y_lifetimes_no_cuentan_como_parentesis() {
        let source = "// (\nlet s = \"(\\\")\"; let c = '('; let r: &'a str; /* ( */ f()";
        let posiciones: Vec<usize> = bracket_depths(source).iter().map(|&(p, _)| p).collect();
        assert_eq!(
            posiciones.len(),
            2,
            "solo cuenta el f() final: {posiciones:?}"
        );
    }

    #[test]
    fn el_resaltado_con_parentesis_de_colores_conserva_el_texto() {
        let syntax_set = cargar_syntax_set();
        let theme_set = cargar_temas();
        let theme = &theme_set.themes[crate::ui::palette::syntax_theme()];
        let source = "fn main() {\n    println!(\"{}\", (1 + 2));\n}\n";
        let normal = build_highlight_job(source, &syntax_set, theme, "rs", 14.0, false);
        let colorido = build_highlight_job(source, &syntax_set, theme, "rs", 14.0, true);
        assert_eq!(normal.text, colorido.text);
        assert!(colorido.sections.len() > normal.sections.len());
    }
}

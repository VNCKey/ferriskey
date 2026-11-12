//! Detector de diseño: colores y tamaños de texto solo se definen en `src/ui/theme.rs`.
//!
//! Escribir `Color32::from_rgb(10, 20, 30)` en una vista hace que cada pantalla
//! se desvíe un poco de las demás y que cambiar el aspecto de la app obligue a
//! buscar por todo el código. Este test protege las zonas ya migradas a tokens;
//! añade una ruta a `MIGRADAS` cada vez que termines de migrar otra.
//!
//! Los colores calculados (animaciones, transparencias a partir de un token)
//! no cuentan: solo se detectan literales con tres números.

use std::fs;
use std::path::{Path, PathBuf};

/// Zonas que siguen al modo claro/oscuro: todos sus colores deben ser roles
/// del tema (`ui::Colors`), o en modo claro aparecería texto ilegible.
const MIGRADAS: &[&str] = &["src/app", "src/ui", "src/sessions"];

/// Dentro de `MIGRADAS`, partes que se dibujan siempre oscuras
/// (`palette::always_dark`) y pueden conservar colores propios.
const SIEMPRE_OSCURAS: &[&str] = &[
    "src/ui/theme.rs",
    "src/ui/palette.rs",
    "src/ui/code_editor.rs",
    "src/ui/console.rs",
    "code_lab",
];

fn es_siempre_oscura(ruta: &Path) -> bool {
    let ruta = ruta.to_string_lossy().replace('\\', "/");
    SIEMPRE_OSCURAS.iter().any(|zona| ruta.contains(zona))
}

fn archivos_rs(ruta: &Path) -> Vec<PathBuf> {
    if ruta.is_file() {
        return vec![ruta.to_path_buf()];
    }
    let mut archivos = Vec::new();
    for entrada in fs::read_dir(ruta)
        .expect("la ruta migrada existe")
        .flatten()
    {
        archivos.extend(archivos_rs(&entrada.path()));
    }
    archivos.retain(|path| path.extension().is_some_and(|ext| ext == "rs"));
    archivos
}

fn literales_en(codigo: &str) -> Vec<(usize, String)> {
    const FIJOS: [&str; 3] = [
        "Color32::from_rgb(",
        "Color32::from_rgba_unmultiplied(",
        "Color32::from_rgba_premultiplied(",
    ];
    codigo
        .lines()
        .enumerate()
        .filter(|(_, linea)| !linea.trim_start().starts_with("//"))
        .filter(|(_, linea)| {
            // Blanco fijo como color de texto: en modo claro desaparece.
            linea.contains("Color32::WHITE")
                || FIJOS.iter().any(|patron| {
                    linea
                        .split_once(patron)
                        .is_some_and(|(_, resto)| es_literal_con_alfa(resto))
                })
        })
        .map(|(i, linea)| (i + 1, linea.trim().to_owned()))
        .collect()
}

/// `true` si `resto` (lo que sigue a `from_rgb(`/`from_rgba_*(`) son 3 o 4 enteros literales.
fn es_literal_con_alfa(resto: &str) -> bool {
    let Some(args) = resto.split(')').next() else {
        return false;
    };
    let numeros: Vec<&str> = args.split(',').map(str::trim).collect();
    (3..=4).contains(&numeros.len())
        && numeros
            .iter()
            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

#[test]
fn las_zonas_migradas_solo_usan_colores_del_tema() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut infracciones = Vec::new();

    for zona in MIGRADAS {
        for archivo in archivos_rs(&raiz.join(zona)) {
            if es_siempre_oscura(&archivo) {
                continue;
            }
            let codigo = fs::read_to_string(&archivo).expect("archivo legible");
            for (linea, texto) in literales_en(&codigo) {
                let ruta = archivo.strip_prefix(raiz).unwrap_or(&archivo);
                infracciones.push(format!("{}:{linea}: {texto}", ruta.display()));
            }
        }
    }

    assert!(
        infracciones.is_empty(),
        "Colores escritos a mano en zonas migradas; usa un token de `ui::Colors`:\n{}",
        infracciones.join("\n")
    );
}

#[test]
fn el_detector_distingue_literales_de_colores_calculados() {
    assert_eq!(literales_en("let c = Color32::from_rgb(1, 2, 3);").len(), 1);
    assert!(literales_en("let c = Color32::from_rgb(r, g, (b * 2.0) as u8);").is_empty());
    assert!(literales_en("// Color32::from_rgb(1, 2, 3)").is_empty());
    assert_eq!(
        literales_en("Color32::from_rgba_unmultiplied(1, 2, 3, 40)").len(),
        1
    );
    assert_eq!(literales_en(".color(egui::Color32::WHITE)").len(), 1);
}

/// Devuelve `true` si `resto` empieza por un número literal seguido de `)` o `,`.
fn empieza_por_numero(resto: &str) -> bool {
    let numero: String = resto
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    !numero.is_empty()
        && resto.trim_start()[numero.len()..]
            .trim_start()
            .starts_with([')', ','])
}

fn tamanos_literales_en(codigo: &str) -> Vec<(usize, String)> {
    const PATRONES: [&str; 4] = [
        ".size(",
        "FontId::proportional(",
        "FontId::monospace(",
        "FontId::new(",
    ];
    codigo
        .lines()
        .enumerate()
        .filter(|(_, linea)| !linea.trim_start().starts_with("//"))
        .filter(|(_, linea)| {
            PATRONES.iter().any(|patron| {
                linea
                    .match_indices(patron)
                    .any(|(i, _)| empieza_por_numero(&linea[i + patron.len()..]))
            })
        })
        .map(|(i, linea)| (i + 1, linea.trim().to_owned()))
        .collect()
}

/// Toda la app usa ya la escala `ui::TextSize`, así que esto vigila `src/` entero.
#[test]
fn los_tamanos_de_texto_salen_de_la_escala() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tema = raiz.join("src/ui/theme.rs");
    let mut infracciones = Vec::new();

    for archivo in archivos_rs(&raiz.join("src")) {
        if archivo == tema || archivo.components().any(|c| c.as_os_str() == "bin") {
            continue;
        }
        let codigo = fs::read_to_string(&archivo).expect("archivo legible");
        for (linea, texto) in tamanos_literales_en(&codigo) {
            let ruta = archivo.strip_prefix(raiz).unwrap_or(&archivo);
            infracciones.push(format!("{}:{linea}: {texto}", ruta.display()));
        }
    }

    assert!(
        infracciones.is_empty(),
        "Tamaños de texto escritos a mano; usa un paso de `ui::TextSize`:\n{}",
        infracciones.join("\n")
    );
}

#[test]
fn el_detector_de_tamanos_ignora_tokens() {
    assert_eq!(tamanos_literales_en("RichText::new(t).size(13.0)").len(), 1);
    assert_eq!(tamanos_literales_en("FontId::new(24.0, family)").len(), 1);
    assert!(tamanos_literales_en("RichText::new(t).size(TextSize::BODY)").is_empty());
    assert!(tamanos_literales_en("let n = lista.size();").is_empty());
}

use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::codigo_resaltado_bloque;
use crate::ui::{EducationalTable, cell_centered, inline_code_chip_color, table_code_snippet};

pub fn mostrar_contenido_macros(ui: &mut egui::Ui, app: &AppContext) {
    let orange = Colors::accent();
    let text_col = Colors::text();
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    ui.heading(
        egui::RichText::new("Macros")
            .size(TextSize::HEADING)
            .emphasis()
            .color(orange),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(
            "Las macros permiten escribir una sintaxis que Rust transforma en código durante la compilación. Esta tabla reúne las Declarative Macros más utilizadas de la biblioteca estándar.",
        )
        .size(TextSize::BODY)
        .color(text_col),
    );
    ui.add_space(10.0);

    ui.heading(
        egui::RichText::new("Format Strings")
            .size(TextSize::HEADING)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Los Format Strings indican cómo mostrar un valor dentro de macros como println!, print!, format! y write!. El tipo debe ser compatible con el formato elegido.",
        )
        .size(TextSize::BODY)
        .color(text_col),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "tabla_format_strings",
        &["Sintaxis", "Nombre", "Ejemplo de Código", "Uso"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let formatos = [
            (
                "{}",
                "Display",
                "println!(\"{}\", valor);",
                "Salida legible para usuarios.",
            ),
            (
                "{:?}",
                "Debug",
                "println!(\"{:?}\", valor);",
                "Inspección técnica en una línea.",
            ),
            (
                "{:#?}",
                "Pretty Debug",
                "println!(\"{:#?}\", datos);",
                "Debug con formato expandido.",
            ),
            (
                "{0}",
                "Positional argument",
                "println!(\"{0} - {0}\", valor);",
                "Reutiliza el argumento en una posición.",
            ),
            (
                "{nombre}",
                "Named argument",
                "println!(\"Hola, {nombre}\");",
                "Inserta un argumento por nombre.",
            ),
            (
                "{:b}",
                "Binary",
                "println!(\"{:b}\", numero);",
                "Muestra un entero en base 2.",
            ),
            (
                "{:o}",
                "Octal",
                "println!(\"{:o}\", numero);",
                "Muestra un entero en base 8.",
            ),
            (
                "{:x}",
                "Hexadecimal",
                "println!(\"{:x}\", numero);",
                "Muestra un entero en hexadecimal minúsculo.",
            ),
            (
                "{:X}",
                "Hexadecimal uppercase",
                "println!(\"{:X}\", numero);",
                "Muestra un entero en hexadecimal mayúsculo.",
            ),
            (
                "{:e}",
                "Scientific",
                "println!(\"{:e}\", decimal);",
                "Muestra un decimal en notación científica.",
            ),
            (
                "{:E}",
                "Scientific uppercase",
                "println!(\"{:E}\", decimal);",
                "Usa la notación científica con E mayúscula.",
            ),
            (
                "{:.2}",
                "Precision",
                "println!(\"{:.2}\", precio);",
                "Muestra dos cifras decimales.",
            ),
            (
                "{:>10}",
                "Right alignment",
                "println!(\"{:>10}\", texto);",
                "Alinea el valor a la derecha.",
            ),
            (
                "{:<10}",
                "Left alignment",
                "println!(\"{:<10}\", texto);",
                "Alinea el valor a la izquierda.",
            ),
            (
                "{:^10}",
                "Center alignment",
                "println!(\"{:^10}\", texto);",
                "Centra el valor dentro del ancho.",
            ),
            (
                "{:0>8}",
                "Fill and width",
                "println!(\"{:0>8}\", numero);",
                "Rellena con ceros hasta ocho posiciones.",
            ),
            (
                "{:+}",
                "Explicit sign",
                "println!(\"{:+}\", numero);",
                "Muestra también el signo positivo.",
            ),
            (
                "{:#x}",
                "Alternate form",
                "println!(\"{:#x}\", numero);",
                "Añade el prefijo 0x al hexadecimal.",
            ),
            (
                "{:p}",
                "Pointer",
                "println!(\"{:p}\", &valor);",
                "Muestra la dirección de una referencia.",
            ),
            (
                "{{ }}",
                "Literal braces",
                "println!(\"{{{{}}}}\");",
                "Muestra llaves como texto literal.",
            ),
            (
                "{:width$}",
                "Dynamic width",
                "println!(\"{:width$}\", texto, width = 10);",
                "Recibe el ancho desde otro argumento.",
            ),
            (
                "{:.precision$}",
                "Dynamic precision",
                "println!(\"{:.precision$}\", valor, precision = 2);",
                "Recibe la precisión desde otro argumento.",
            ),
        ];

        for (sintaxis, nombre, ejemplo, uso) in formatos {
            body.row(|ui| {
                cell_centered(ui, |ui| inline_code_chip_color(ui, sintaxis, orange));
                ui.label(
                    egui::RichText::new(nombre)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
                table_code_snippet(ui, ejemplo, &app.editor.syntax_set, theme, "rs");
                ui.label(
                    egui::RichText::new(uso)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
            });
        }
    });

    ui.add_space(18.0);
    ui.heading(
        egui::RichText::new("Declarative Macros")
            .size(TextSize::HEADING)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Estas macros utilizan patrones para generar código. Las macros de salida de la tabla anterior usan este mismo sistema de invocación con el signo !.",
        )
        .size(TextSize::BODY)
        .color(text_col),
    );
    ui.add_space(8.0);

    let declarative_max_col_width = ((ui.available_width() - 120.0) / 4.0).max(140.0);
    EducationalTable::new(
        "tabla_macros_declarativas",
        &["Macro", "Propósito", "Ejemplo de Código", "Comportamiento"],
    )
    .min_col_width(90.0)
    .max_col_width(declarative_max_col_width)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let macros = [
            (
                "print!",
                "Escritura en stdout",
                "print!(\"Cargando...\");",
                "Escribe sin salto de línea.",
            ),
            (
                "println!",
                "Escritura en stdout",
                "println!(\"Hola, Rust!\");",
                "Escribe y añade un salto de línea.",
            ),
            (
                "eprint!",
                "Escritura en stderr",
                "eprint!(\"Error\");",
                "Escribe errores sin salto de línea.",
            ),
            (
                "eprintln!",
                "Escritura en stderr",
                "eprintln!(\"Error\");",
                "Escribe errores con salto de línea.",
            ),
            (
                "format!",
                "Crear texto formateado",
                "let s = format!(\"x = {}\", 10);",
                "Devuelve un String sin imprimirlo.",
            ),
            (
                "write!",
                "Escribir texto formateado",
                "write!(salida, \"x = {}\", 10);",
                "Escribe en un destino que acepta formato.",
            ),
            (
                "writeln!",
                "Escribir con salto",
                "writeln!(salida, \"Listo\");",
                "Escribe texto y añade un salto de línea.",
            ),
            (
                "dbg!",
                "Inspección de valores",
                "let y = dbg!(x * 2);",
                "Muestra información de depuración y devuelve el valor.",
            ),
            (
                "vec!",
                "Crear un vector",
                "let valores = vec![1, 2, 3];",
                "Construye un Vec<T> con los valores indicados.",
            ),
            (
                "assert!",
                "Comprobar una condición",
                "assert!(edad >= 18);",
                "Continúa si es true y genera un panic si es false.",
            ),
            (
                "assert_eq!",
                "Comparar igualdad",
                "assert_eq!(actual, esperado);",
                "Comprueba que dos valores sean iguales.",
            ),
            (
                "assert_ne!",
                "Comparar diferencia",
                "assert_ne!(a, b);",
                "Comprueba que dos valores sean diferentes.",
            ),
            (
                "panic!",
                "Interrumpir la ejecución",
                "panic!(\"Fallo crítico\");",
                "Detiene el hilo actual con un mensaje.",
            ),
            (
                "todo!",
                "Marcar una tarea pendiente",
                "todo!(\"Implementar\");",
                "Indica código pendiente y genera un panic al ejecutarse.",
            ),
            (
                "unimplemented!",
                "Marcar una función pendiente",
                "unimplemented!();",
                "Indica que todavía no existe una implementación.",
            ),
            (
                "unreachable!",
                "Marcar un camino imposible",
                "unreachable!();",
                "Indica que esa parte del código no debería alcanzarse.",
            ),
            (
                "matches!",
                "Comprobar un patrón",
                "matches!(valor, Some(_));",
                "Devuelve true si el valor coincide con el patrón.",
            ),
            (
                "concat!",
                "Unir literales",
                "concat!(\"Rust\", \"!\");",
                "Concatena textos conocidos durante la compilación.",
            ),
            (
                "stringify!",
                "Convertir código en texto",
                "stringify!(a + b);",
                "Convierte los tokens recibidos en un String literal.",
            ),
            (
                "env!",
                "Leer una variable de entorno",
                "env!(\"CARGO_PKG_NAME\");",
                "Obtiene su valor durante la compilación.",
            ),
            (
                "option_env!",
                "Leer una variable opcional",
                "option_env!(\"MI_VALOR\");",
                "Devuelve un Option según exista la variable.",
            ),
            (
                "include_str!",
                "Incluir texto",
                "include_str!(\"datos.txt\");",
                "Incluye un archivo como texto durante la compilación.",
            ),
            (
                "include_bytes!",
                "Incluir bytes",
                "include_bytes!(\"datos.bin\");",
                "Incluye un archivo como bytes durante la compilación.",
            ),
            (
                "line!",
                "Consultar la línea",
                "line!();",
                "Devuelve la línea del código fuente.",
            ),
            (
                "column!",
                "Consultar la columna",
                "column!();",
                "Devuelve la columna del código fuente.",
            ),
            (
                "file!",
                "Consultar el archivo",
                "file!();",
                "Devuelve la ruta del archivo fuente.",
            ),
            (
                "module_path!",
                "Consultar el módulo",
                "module_path!();",
                "Devuelve la ruta del módulo actual.",
            ),
            (
                "cfg!",
                "Consultar configuración",
                "cfg!(debug_assertions);",
                "Evalúa una condición de compilación y devuelve bool.",
            ),
            (
                "compile_error!",
                "Detener la compilación",
                "compile_error!(\"Configuración inválida\");",
                "Genera un error de compilación personalizado.",
            ),
            (
                "macro_rules!",
                "Definir una macro",
                "macro_rules! repetir { ($x:expr) => { $x }; }",
                "Define una Declarative Macro basada en patrones.",
            ),
        ];

        for (nombre, proposito, ejemplo, comportamiento) in macros {
            body.row(|ui| {
                cell_centered(ui, |ui| inline_code_chip_color(ui, nombre, orange));
                ui.label(
                    egui::RichText::new(proposito)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
                table_code_snippet(ui, ejemplo, &app.editor.syntax_set, theme, "rs");
                ui.label(
                    egui::RichText::new(comportamiento)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
            });
        }
    });

    ui.add_space(18.0);
    ui.heading(
        egui::RichText::new("Compiler Attributes (Lint Attributes)")
            .size(TextSize::HEADING)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Los Compiler Attributes utilizan la sintaxis #[...] para dar instrucciones al compilador. Los Lint Attributes controlan advertencias del código; se escriben encima del elemento al que afectan y no son macros.")
            .size(TextSize::BODY)
            .color(text_col),
    );
    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("allow: permitir una situación concreta")
            .size(TextSize::LEAD)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Evita una advertencia específica cuando sabes que el código es intencional.",
        )
        .size(TextSize::BODY)
        .color(text_col),
    );
    ui.add_space(6.0);
    codigo_resaltado_bloque(
        ui,
        "#[allow(unused_variables)]\nfn ejemplo() {\n    let resultado = 10;\n}",
        &app.editor.syntax_set,
        theme,
        "rs",
    );

    ui.add_space(14.0);
    ui.label(
        egui::RichText::new("warn: solicitar una advertencia")
            .size(TextSize::LEAD)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Activa una advertencia para el elemento indicado cuando se detecta ese lint.",
        )
        .size(TextSize::BODY)
        .color(text_col),
    );
    ui.add_space(6.0);
    codigo_resaltado_bloque(
        ui,
        "#[warn(dead_code)]\nfn auxiliar() {}",
        &app.editor.syntax_set,
        theme,
        "rs",
    );

    ui.add_space(14.0);
    ui.label(
        egui::RichText::new("deny: convertir una advertencia en error")
            .size(TextSize::LEAD)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Impide compilar cuando aparece el lint indicado.")
            .size(TextSize::BODY)
            .color(text_col),
    );
    ui.add_space(6.0);
    codigo_resaltado_bloque(
        ui,
        "#[deny(unused_imports)]\nuse std::fmt::Debug;",
        &app.editor.syntax_set,
        theme,
        "rs",
    );

    ui.add_space(14.0);
    ui.label(
        egui::RichText::new("forbid: impedir que el lint se relaje")
            .size(TextSize::LEAD)
            .emphasis()
            .color(orange),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Bloquea ese lint de forma más estricta y no permite cambiarlo posteriormente con allow.")
            .size(TextSize::BODY)
            .color(text_col),
    );
    ui.add_space(6.0);
    codigo_resaltado_bloque(
        ui,
        "#[forbid(unsafe_code)]\nfn seguro() {\n    println!(\"Código sin unsafe\");\n}",
        &app.editor.syntax_set,
        theme,
        "rs",
    );
}

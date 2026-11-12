use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::*;
use eframe::egui::{self, RichText};

fn grupo_match(
    ui: &mut egui::Ui,
    izquierda: (&str, &str, &str),
    derecha: (&str, &str, &str),
    app: &AppContext,
) {
    let syntax_set = &app.editor.syntax_set;
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    crate::ui::columns(ui, 2, |columns| {
        columns[0].label(
            RichText::new(izquierda.0)
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        columns[0].add_space(6.0);
        columns[0].label(
            RichText::new(izquierda.1)
                .font(Typography::body_small())
                .color(Colors::text())
                .line_height(Some(19.0)),
        );

        columns[1].label(
            RichText::new(derecha.0)
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        columns[1].add_space(6.0);
        columns[1].label(
            RichText::new(derecha.1)
                .font(Typography::body_small())
                .color(Colors::text())
                .line_height(Some(19.0)),
        );
    });
    ui.add_space(10.0);

    crate::ui::columns(ui, 2, |columns| {
        highlighted_code_block(&mut columns[0], izquierda.2, syntax_set, theme, "rs");
        highlighted_code_block(&mut columns[1], derecha.2, syntax_set, theme, "rs");
    });
}

pub fn mostrar_tab_match(ui: &mut egui::Ui, app: &mut AppContext) {
    ui.label(
        RichText::new(
            "match compara un valor con varios patrones y ejecuta el primer brazo que coincide. Rust exige que el conjunto de patrones cubra todos los casos posibles.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(16.0);

    section_heading(ui, "Patrones frecuentes");
    ui.label(
        RichText::new(
            "Cada brazo tiene un patrón, el operador => y una expresión. El brazo final suele usar _ para cubrir los casos restantes.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(10.0);

    grupo_match(
        ui,
        (
            "Literal",
            "Compara el valor con un dato exacto, como un número o un texto.",
            "match dado {\n    1 => \"uno\",\n    _ => \"otro\",\n}",
        ),
        (
            "Rango",
            "Coincide con cualquier valor incluido dentro del rango indicado.",
            "match edad {\n    0..=17 => \"menor\",\n    _ => \"adulto\",\n}",
        ),
        app,
    );

    ui.add_space(12.0);
    grupo_match(
        ui,
        (
            "Alternativas",
            "El operador | permite asociar varios patrones al mismo brazo.",
            "match tecla {\n    'q' | 'Q' => \"salir\",\n    _ => \"continuar\",\n}",
        ),
        (
            "Comodín _",
            "Cubre cualquier caso que no haya coincidido con los brazos anteriores.",
            "match valor {\n    0 => \"cero\",\n    _ => \"otro\",\n}",
        ),
        app,
    );

    ui.add_space(12.0);
    grupo_match(
        ui,
        (
            "Match guard",
            "Añade una condición if después del patrón para decidir si el brazo puede ejecutarse.",
            "match numero {\n    n if n % 2 == 0 => \"par\",\n    _ => \"impar\",\n}",
        ),
        (
            "Orden de los brazos",
            "Rust prueba los brazos de arriba abajo y utiliza el primero que coincide.",
            "match estado {\n    \"listo\" => \"continuar\",\n    _ => \"esperar\",\n}",
        ),
        app,
    );

    divider(ui);
    section_heading(ui, "match como expresión");
    ui.label(
        RichText::new(
            "Al igual que if, match puede devolver un valor. Todas sus ramas deben producir el mismo tipo para que la asignación sea válida.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(10.0);

    grupo_match(
        ui,
        (
            "Asignación",
            "El brazo elegido produce directamente el valor que se guarda en una variable.",
            "let nota = 85;\nlet letra = match nota {\n    90..=100 => 'A',\n    70..=89 => 'B',\n    _ => 'F',\n};",
        ),
        (
            "Tuple Pattern",
            "El patrón puede separar los elementos de una Tuple y decidir qué valor devolver.",
            "let punto = (0, 5);\n\nmatch punto {\n    (0, y) => y,\n    (x, 0) => x,\n    (x, y) => x + y,\n}",
        ),
        app,
    );

    divider(ui);
    section_heading(ui, "Exhaustividad");
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Rust comprueba que")
                .font(Typography::body())
                .color(Colors::text()),
        );
        inline_code_chip_color(ui, "match", Colors::accent_alt());
        ui.label(
            RichText::new("cubra todos los valores posibles. El patrón")
                .font(Typography::body())
                .color(Colors::text()),
        );
        inline_code_chip_color(ui, "_", Colors::accent_alt());
        ui.label(
            RichText::new("es una forma sencilla de cubrir los casos restantes.")
                .font(Typography::body())
                .color(Colors::text()),
        );
    });
}

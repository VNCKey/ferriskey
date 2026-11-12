//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Condicionales",
        category: "Control de Flujo",
        subtitle: "if · else · else if",
        explanation: "Las condicionales permiten elegir qué bloque se ejecuta según una condición booleana. En Rust no necesitas paréntesis alrededor de la condición.\n\n`else if` permite revisar varias alternativas de forma ordenada.\n\n`if` también es una expresión: puede producir un valor cuando todas sus ramas devuelven el mismo tipo.\n\nLos operadores `&&`, `||` y `!` ayudan a combinar o invertir condiciones.",
        task: "Construye una decisión que indique si una persona puede acceder. Después cambia la condición y observa cómo cambia el valor obtenido.",
        example: "let edad = 20;\nlet tiene_permiso = true;\nlet acceso = if edad >= 18 && tiene_permiso {\n    \"permitido\"\n} else {\n    \"denegado\"\n};",
        tags: &["if", "else if", "bool"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a elegir entre caminos y a obtener valores mediante condiciones booleanas.",
            steps: &[
                GuideStep {
                    heading: "1. if y else",
                    example: Some(
                        "let edad = 20;\nlet acceso = if edad >= 18 {\n    \"permitido\"\n} else {\n    \"denegado\"\n};",
                    ),
                },
                GuideStep {
                    heading: "2. else if",
                    example: Some(
                        "let nota = 85;\nlet nivel = if nota >= 90 {\n    \"alto\"\n} else if nota >= 70 {\n    \"medio\"\n} else {\n    \"bajo\"\n};",
                    ),
                },
                GuideStep {
                    heading: "3. if como expresión",
                    example: Some(
                        "let activo = true;\nlet estado = if activo { \"listo\" } else { \"inactivo\" };",
                    ),
                },
                GuideStep {
                    heading: "4. Operadores lógicos",
                    example: Some(
                        "let edad = 20;\nlet permiso = true;\nlet puede_entrar = edad >= 18 && permiso;",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Bucles",
        category: "Control de Flujo",
        subtitle: "loop · while · for",
        explanation: "Los bucles repiten un bloque de código. `loop` repite indefinidamente hasta encontrar un `break`.\n\n`while` repite mientras una condición sea verdadera y vuelve a comprobarla antes de cada vuelta.\n\n`for` recorre un rango o una colección. Los rangos pueden ser exclusivos (`1..5`) o inclusivos (`1..=5`).\n\n`break` termina el bucle y `continue` salta a la siguiente vuelta. Una etiqueta permite controlar un bucle externo cuando existen bucles anidados.",
        task: "Practica las tres formas de repetición: cuenta con `for`, usa `while` con una condición y termina un `loop` mediante `break`.",
        example: "let mut contador = 0;\nwhile contador < 3 {\n    contador += 1;\n}\n\nfor numero in 1..=3 {\n    let _ = numero;\n}\n\nlet resultado = loop {\n    break 42;\n};",
        tags: &["loop", "while", "for"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a repetir acciones con la construcción adecuada y a controlar cada vuelta.",
            steps: &[
                GuideStep {
                    heading: "1. loop",
                    example: Some("let resultado = loop {\n    break 42;\n};"),
                },
                GuideStep {
                    heading: "2. while",
                    example: Some(
                        "let mut contador = 0;\nwhile contador < 3 {\n    contador += 1;\n}",
                    ),
                },
                GuideStep {
                    heading: "3. for y rangos",
                    example: Some("for numero in 1..=3 {\n    let _ = numero;\n}"),
                },
                GuideStep {
                    heading: "4. break y continue",
                    example: Some(
                        "for numero in 1..=5 {\n    if numero == 3 { continue; }\n    if numero == 5 { break; }\n}",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Match",
        category: "Control de Flujo",
        subtitle: "Pattern Matching",
        explanation: "`match` compara un valor con varios patrones y ejecuta el primer patrón que coincide. Cada brazo usa la forma patrón => expresión.\n\nRust exige que el conjunto de brazos sea exhaustivo; debes cubrir todos los casos posibles.\n\nPuedes usar literales y rangos para describir coincidencias concretas o grupos de valores.\n\nLas alternativas con `|`, el comodín `_` y un `match guard` con `if` permiten expresar casos más flexibles.\n\nComo `match` es una expresión, también puede devolver un valor para asignarlo a una variable.",
        task: "Clasifica una puntuación con rangos y devuelve una letra. Añade un patrón `_` para cubrir todos los valores restantes.",
        example: "let nota = 85;\nlet resultado = match nota {\n    90..=100 => 'A',\n    70..=89 => 'B',\n    _ => 'F',\n};",
        tags: &["match", "_", "Pattern Matching"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a comparar valores con patrones y a cubrir todos los casos posibles.",
            steps: &[
                GuideStep {
                    heading: "1. match y exhaustividad",
                    example: Some("match valor {\n    0 => \"cero\",\n    _ => \"otro\",\n}"),
                },
                GuideStep {
                    heading: "2. Literales y rangos",
                    example: Some(
                        "match edad {\n    0..=17 => \"menor\",\n    _ => \"adulto\",\n}",
                    ),
                },
                GuideStep {
                    heading: "3. _ y alternativas",
                    example: Some(
                        "match tecla {\n    'q' | 'Q' => \"salir\",\n    _ => \"continuar\",\n}",
                    ),
                },
                GuideStep {
                    heading: "4. Match guard",
                    example: Some(
                        "match numero {\n    n if n % 2 == 0 => \"par\",\n    _ => \"impar\",\n}",
                    ),
                },
                GuideStep {
                    heading: "5. match como expresión",
                    example: Some(
                        "let nivel = match nota {\n    90..=100 => 'A',\n    _ => 'F',\n};",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "10 Questions",
        explanation: "Esta evaluación repasa decisiones, bucles, rangos, `break`, `continue` y `Pattern Matching`.",
        task: "Responde correctamente las diez preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];

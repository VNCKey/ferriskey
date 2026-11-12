//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Array",
        category: "Tipos Compuestos",
        subtitle: "Tamaño fijo",
        explanation: "Un Array contiene elementos del mismo tipo y tiene una cantidad fija conocida en compilación. Sus elementos se almacenan en posiciones consecutivas.\n\nLa forma `[T; N]` expresa el tipo de elemento y la cantidad de posiciones. En esta etapa aprenderás a crearlo, inicializarlo, consultarlo, modificarlo y separarlo con un Destructuring Pattern.\n\nPuedes escribir valores individuales o repetir un valor con `[valor; cantidad]`.\n\nLos índices empiezan en cero. Para modificar una posición, el Array debe ser mutable con `let mut`.\n\nUn Destructuring Pattern conserva las posiciones y puede ignorar datos con `_` o `..`.",
        task: "Recorre el Array completo: crea cuatro valores, consulta un índice, modifica una posición y extrae el primero y el último elemento con un Destructuring Pattern.",
        example: "let mut notas: [u8; 4] = [10, 12, 15, 18];\nlet ceros = [0; 4];\nlet segunda = notas[1];\nnotas[0] = 20;\nlet [primera, _, .., ultima] = notas;",
        tags: &["[T; N]", "Index", "Destructuring Pattern"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a trabajar con un Array paso a paso: desde su creación hasta su Destructuring Pattern.",
            steps: &[
                GuideStep {
                    heading: "1. Crear un Array",
                    example: Some("let notas: [u8; 4] = [10, 12, 15, 18];"),
                },
                GuideStep {
                    heading: "2. Inicializar valores",
                    example: Some("let ceros = [0; 4];"),
                },
                GuideStep {
                    heading: "3. Acceder y modificar",
                    example: Some(
                        "let mut notas = [10, 12, 15, 18];\nlet segunda = notas[1];\nnotas[0] = 20;",
                    ),
                },
                GuideStep {
                    heading: "4. Destructuring Pattern",
                    example: Some("let [primera, _, .., ultima] = notas;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Tuplas",
        category: "Tipos Compuestos",
        subtitle: "Valores heterogéneos",
        explanation: "Una Tuple agrupa varios valores en una sola estructura. Sus elementos pueden tener tipos diferentes, pero la cantidad y el tipo de cada posición quedan definidos desde el principio.\n\nPuedes consultar cada posición con `.0`, `.1` y `.2`. El índice empieza en cero y cada posición conserva su propio tipo.\n\nUna Tuple puede ser mutable con `let mut`, lo que permite cambiar un elemento sin cambiar la cantidad de posiciones.\n\nUn Destructuring Pattern separa la Tuple en variables nuevas. `_` ignora una posición y `..` permite omitir varias posiciones.",
        task: "Crea una Tuple, accede a una posición, modifica una Tuple mutable y termina separando sus valores con un Destructuring Pattern.",
        example: "let datos = (\"Alicia\", 26, true);\nlet nombre = datos.0;\n\nlet mut punto = (10, 20);\npunto.0 = 15;\n\nlet (nombre, edad, activo) = datos;\nlet (primero, .., ultimo) = (10, 20, 30);",
        tags: &["Tuple", ".0", "Destructuring Pattern"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a agrupar valores diferentes en una Tuple y a separar sus elementos de forma clara.",
            steps: &[
                GuideStep {
                    heading: "1. Crear una Tuple",
                    example: Some("let datos = (\"Alicia\", 26, true);"),
                },
                GuideStep {
                    heading: "2. Acceder por índice",
                    example: Some("let nombre = datos.0;\nlet edad = datos.1;"),
                },
                GuideStep {
                    heading: "3. Mutabilidad",
                    example: Some("let mut punto = (10, 20);\npunto.0 = 15;"),
                },
                GuideStep {
                    heading: "4. Destructuring Pattern",
                    example: Some("let (nombre, edad, activo) = datos;"),
                },
                GuideStep {
                    heading: "5. Ignorar posiciones",
                    example: Some(
                        "let (_, edad, _) = datos;\nlet (primero, .., ultimo) = (10, 20, 30);",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Collections",
        category: "Tipos Compuestos",
        subtitle: "Vec y HashMap",
        explanation: "Las Collections reúnen varios valores para trabajar con ellos como un conjunto. En esta etapa conocerás `Vec`, una secuencia que puede crecer, y `HashMap`, una colección que relaciona una clave con un valor.\n\nUn `Vec<T>` almacena elementos del mismo tipo y permite agregar o quitar posiciones durante la ejecución. `push`, `pop`, `insert` y `remove` cambian su contenido.\n\n`HashMap` organiza datos mediante pares clave-valor. Puedes insertar una relación, comprobar si existe una clave y eliminarla.\n\nLa cantidad de una Collection se consulta con `len`; su tamaño dinámico no funciona igual que el tamaño fijo de un Array.",
        task: "Crea un `Vec`, agrega y quita elementos, y después crea un `HashMap` sencillo para relacionar una palabra con un número.",
        example: "let mut niveles = vec![1, 2, 4];\nniveles.push(8);\nniveles.insert(1, 3);\nniveles.remove(0);\n\nuse std::collections::HashMap;\nlet mut puntos = HashMap::new();\npuntos.insert(\"Rust\", 100);\nlet existe = puntos.contains_key(\"Rust\");",
        tags: &["Vec", "HashMap", "len"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cómo guardar varios valores cuando una colección necesita crecer, reducirse o relacionar claves con valores.",
            steps: &[
                GuideStep {
                    heading: "1. Vec: tamaño dinámico",
                    example: Some("let mut niveles: Vec<u32> = Vec::new();"),
                },
                GuideStep {
                    heading: "2. Crear y reservar espacio",
                    example: Some("let mut valores = Vec::with_capacity(3);\nvalores.push(10);"),
                },
                GuideStep {
                    heading: "3. Agregar y quitar",
                    example: Some(
                        "valores.push(20);\nvalores.insert(1, 15);\nvalores.remove(0);\nvalores.pop();",
                    ),
                },
                GuideStep {
                    heading: "4. HashMap: clave y valor",
                    example: Some(
                        "use std::collections::HashMap;\nlet mut puntos = HashMap::new();\npuntos.insert(\"Rust\", 100);\nlet existe = puntos.contains_key(\"Rust\");",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Slices",
        category: "Tipos Compuestos",
        subtitle: "Vistas prestadas",
        explanation: "Un Slice es una vista sobre una parte de un Array, un `Vec` o un texto. No crea una colección nueva ni copia los elementos; solo indica qué rango puede leerse.\n\nLa expresión `&datos[inicio..fin]` incluye el inicio y deja fuera el final. También puedes tomar todo el contenido con `&datos[..]`.\n\nUn Slice puede ser inmutable (`&[T]`) o mutable (`&mut [T]`). El mutable permite cambiar una parte del propietario original.\n\nEn texto, `&str` es un Slice prestado de una `String`. Los rangos deben respetar los límites de los caracteres Unicode.",
        task: "Crea una vista de un Array, modifica otra vista mutable y termina tomando un `&str` desde una `String`.",
        example: "let datos = [10, 20, 30, 40, 50];\nlet vista = &datos[1..4];\n\nlet mut valores = [10, 20, 30, 40];\nlet parte = &mut valores[1..3];\nparte[0] = 99;\n\nlet texto = String::from(\"Rust\");\nlet palabra: &str = &texto[..];",
        tags: &["&[T]", "&mut [T]", "Range"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a crear vistas sobre datos existentes sin copiar la colección original.",
            steps: &[
                GuideStep {
                    heading: "1. Una vista prestada",
                    example: Some(
                        "let datos = [10, 20, 30, 40, 50];\nlet vista: &[i32] = &datos[..];",
                    ),
                },
                GuideStep {
                    heading: "2. Rangos",
                    example: Some("let parte = &datos[1..4];"),
                },
                GuideStep {
                    heading: "3. Slice mutable",
                    example: Some(
                        "let mut valores = [10, 20, 30, 40];\nlet parte = &mut valores[1..3];\nparte[0] = 99;",
                    ),
                },
                GuideStep {
                    heading: "4. Slices de texto",
                    example: Some(
                        "let texto = String::from(\"Rust\");\nlet palabra: &str = &texto[..];",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "10 Questions",
        explanation: "Esta evaluación repasa los conceptos principales de Array, Tuples, Collections y Slices. Lee cada pregunta y elige una respuesta.",
        task: "Responde correctamente las diez preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];

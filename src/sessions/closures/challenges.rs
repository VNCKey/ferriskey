//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
Challenge {
title: "Closure básico",
category: "Closures",
subtitle: "|parámetros| cuerpo",
explanation: "Un closure es una función anónima que se escribe entre barras verticales. Puede recibir parámetros, ejecutar una expresión y devolver su resultado.

A diferencia de una función con nombre, un closure puede guardarse en una variable y utilizarse como un valor.",
task: "Crea un closure que reciba un número y devuelva su doble. Después ejecútalo con un valor distinto.",
example: "let doble = |numero: i32| numero * 2;
let resultado = doble(5);",
tags: &["Closure", "| |", "Expression"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás qué es un Closure, cómo se escribe y cómo se guarda para ejecutarlo después.", steps: &[GuideStep { heading: "1. Sintaxis", example: Some("let doble = |numero: i32| numero * 2;") },
GuideStep { heading: "2. Parámetros", example: Some("let sumar = |a: i32, b: i32| a + b;") },
GuideStep { heading: "3. Resultado", example: Some("let resultado = doble(5);") }] }),
},
Challenge {
title: "Captura del entorno",
category: "Closures",
subtitle: "Lectura y modificación de variables externas",
explanation: "Un closure puede utilizar variables declaradas fuera de su propio cuerpo. Rust determina cómo capturarlas según la forma en que las utiliza.

Cuando solo lee una variable, normalmente la toma mediante un préstamo inmutable. Con `FnMut`, también puede modificar una variable capturada de forma mutable.",
task: "Declara un factor fuera del closure y úsalo para calcular un resultado. Después crea un contador mutable que el closure pueda incrementar.",
example: "let factor = 10;
let multiplicar = |numero| numero * factor;
let resultado = multiplicar(5);",
tags: &["Capture", "Fn", "FnMut"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás cómo un Closure utiliza variables externas y cómo cambia la captura cuando necesita modificarlas.", steps: &[GuideStep { heading: "1. Captura inmutable", example: Some("let factor = 10;\nlet multiplicar = |numero| numero * factor;") },
GuideStep { heading: "2. Captura mutable", example: Some("let mut contador = 0;\nlet mut avanzar = || {\n    contador += 1;\n};") }] }),
},
Challenge {
title: "move y Ownership",
category: "Closures",
subtitle: "Transferir valores al closure",
explanation: "La palabra clave `move` obliga al closure a tomar la propiedad de las variables capturadas.

Esto resulta útil cuando el closure debe conservar los datos por más tiempo o ejecutarse en otro contexto. Después del movimiento, el código exterior ya no puede usar el valor que fue transferido.",
task: "Mueve una `String` dentro de un closure y ejecútalo. Observa qué uso de la variable original dejaría de ser válido.",
example: "let mensaje = String::from(\"Hola desde Rust\");
let imprimir = move || println!(\"{mensaje}\");

imprimir();",
tags: &["move", "Ownership", "Capture"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás cómo move transfiere el Ownership de los valores capturados al Closure.", steps: &[GuideStep { heading: "1. move", example: Some("let mensaje = String::from(\"Rust\");\nlet imprimir = move || println!(\"{mensaje}\");") },
GuideStep { heading: "2. Transferencia de Ownership", example: Some("imprimir();\n// println!(\"{mensaje}\"); // value moved") }] }),
},
Challenge {
title: "Closures como parámetros",
category: "Higher-Order Functions",
subtitle: "impl Fn",
explanation: "Una función puede recibir un closure como parámetro. `impl Fn(i32) -> i32` expresa que recibirá una operación que toma un `i32` y devuelve otro `i32`.

Así puedes separar la estructura de una función de la operación concreta que debe ejecutar.",
task: "Crea una función que reciba un número y un closure, y usa ese closure para transformar el número.",
example: "fn aplicar(valor: i32, operacion: impl Fn(i32) -> i32) -> i32 {
    operacion(valor)
}

let resultado = aplicar(7, |numero| numero * numero);",
tags: &["impl Fn", "Parameter", "Closure"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a pasar un Closure a una función para separar la operación de la estructura que la ejecuta.", steps: &[GuideStep { heading: "1. impl Fn", example: Some("fn aplicar(valor: i32, op: impl Fn(i32) -> i32) -> i32 {\n    op(valor)\n}") },
GuideStep { heading: "2. Higher-Order Function", example: Some("let resultado = aplicar(7, |numero| numero * numero);") }] }),
},
Challenge {
title: "Evaluación",
category: "Evaluación",
subtitle: "5 preguntas",
explanation: "Esta evaluación repasa la sintaxis, la captura del entorno, `move`, `Fn` y el uso de closures como parámetros.",
task: "Responde correctamente las cinco preguntas para completar la sesión.",
example: "",
tags: &[],
support: Support::NONE,
kind: ChallengeKind::Quiz,
}
];

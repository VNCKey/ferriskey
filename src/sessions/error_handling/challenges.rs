//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
Challenge {
title: "panic!",
category: "Error Handling",
subtitle: "Fallo irrecuperable",
explanation: "`panic!` detiene la ejecución cuando el programa llega a un estado que no puede continuar.

No es la respuesta habitual para un dato que el usuario puede corregir. Para esos casos normalmente conviene devolver un error recuperable.

Las macros `assert!` y `debug_assert!` también pueden detener el programa cuando una condición que debía cumplirse resulta falsa.",
task: "Provoca un `panic!` de forma intencional y observa que la ejecución se detiene en ese punto.",
example: "panic!(\"El estado no puede continuar\");",
tags: &["panic!", "assert!", "Unrecoverable"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás cuándo un fallo debe detener el programa y cómo reconocer un estado irrecuperable.", steps: &[GuideStep { heading: "1. panic!", example: Some("panic!(\"El estado no puede continuar\");") },
GuideStep { heading: "2. assert!", example: Some("let edad = 20;\nassert!(edad >= 18, \"La edad no permite continuar\");") },
GuideStep { heading: "3. Fallo irrecuperable", example: Some("// Un estado imposible detiene el programa\npanic!(\"Estado inválido\");") }] }),
},
Challenge {
title: "Result",
category: "Error Handling",
subtitle: "Éxito o error recuperable",
explanation: "`Result` representa una operación que puede terminar correctamente o fallar de una forma que el programa puede tratar.

Su camino de éxito se representa con `Ok` y su camino de error con `Err`.

Muchas operaciones de la biblioteca estándar devuelven un `Result`, como leer un archivo que quizá no exista.

El error no se oculta: queda en el valor y el código debe decidir qué hacer con él.",
task: "Lee un archivo y conserva el resultado para decidir después si la operación terminó con `Ok` o con `Err`.",
example: "let lectura = std::fs::read_to_string(\"config.txt\");

match lectura {
    Ok(contenido) => println!(\"{contenido}\"),
    Err(error) => println!(\"No se pudo leer: {error}\"),
}",
tags: &["Result", "Ok", "Err"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a representar una operación que puede terminar con éxito o con un error recuperable.", steps: &[GuideStep { heading: "1. Result", example: Some("let lectura = std::fs::read_to_string(\"config.txt\");") },
GuideStep { heading: "2. Ok", example: Some("match lectura {\n    Ok(contenido) => println!(\"{contenido}\"),\n    Err(error) => println!(\"{error}\"),\n}") },
GuideStep { heading: "3. Err", example: Some("match lectura {\n    Ok(contenido) => println!(\"{contenido}\"),\n    Err(error) => println!(\"No se pudo leer: {error}\"),\n}") },
GuideStep { heading: "4. Error recuperable", example: Some("let alternativa = match lectura {\n    Ok(contenido) => contenido,\n    Err(_) => String::from(\"configuración local\"),\n};") }] }),
},
Challenge {
title: "Match de Result",
category: "Error Handling",
subtitle: "Decidir según el resultado",
explanation: "`match` permite separar claramente el camino de éxito y el camino de error.

En la rama `Ok`, el patrón recibe el valor que la operación produjo.

En la rama `Err`, el patrón recibe la información del fallo y puedes mostrarla, registrarla o elegir una alternativa.",
task: "Escribe una rama para `Ok` y otra para `Err`. Comprueba que ambos caminos tengan una respuesta clara.",
example: "let resultado = std::fs::read_to_string(\"config.txt\");

match resultado {
    Ok(texto) => println!(\"Archivo: {texto}\"),
    Err(error) => println!(\"Usaremos una configuración alternativa: {error}\"),
}",
tags: &["match", "Ok", "Err"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a separar el camino Ok del camino Err y a responder de forma explícita.", steps: &[GuideStep { heading: "1. Revisar el resultado", example: Some("let resultado = std::fs::read_to_string(\"config.txt\");\nmatch resultado {\n    Ok(texto) => println!(\"{texto}\"),\n    Err(error) => println!(\"{error}\"),\n}") },
GuideStep { heading: "2. Camino Ok", example: Some("match resultado {\n    Ok(texto) => println!(\"Archivo: {texto}\"),\n    Err(error) => println!(\"Se usará una alternativa: {error}\"),\n}") },
GuideStep { heading: "3. Camino Err", example: Some("match resultado {\n    Ok(_) => println!(\"La lectura terminó correctamente\"),\n    Err(error) => println!(\"Debemos tratar el error: {error}\"),\n}") }] }),
},
Challenge {
title: "Operador ?",
category: "Error Handling",
subtitle: "Propagación temprana",
explanation: "El operador `?` comprueba un `Result` sin escribir un `match` completo.

Si encuentra `Ok`, extrae su valor y permite continuar con la siguiente línea.

Si encuentra `Err`, termina pronto la función actual y entrega ese error a quien la llamó.

La función que utiliza `?` debe estar preparada para devolver un resultado compatible. En este paso nos concentramos en el recorrido del error.",
task: "Coloca esta línea dentro de una función que devuelva un resultado. Si el archivo falla, `?` propaga el error automáticamente.",
example: "let contenido = std::fs::read_to_string(\"config.txt\")?;
println!(\"{contenido}\");",
tags: &["?", "Propagation", "Early return"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás cómo propagar un error temprano sin repetir un match completo en cada operación.", steps: &[GuideStep { heading: "1. Comprobar con ?", example: Some("let contenido = std::fs::read_to_string(\"config.txt\")?;") },
GuideStep { heading: "2. Propagar Err", example: Some("let contenido = std::fs::read_to_string(\"config.txt\")?;\nprintln!(\"{contenido}\");") },
GuideStep { heading: "3. Continuar con Ok", example: Some("let primera = std::fs::read_to_string(\"primero.txt\")?;\nlet segunda = std::fs::read_to_string(\"segundo.txt\")?;") },
GuideStep { heading: "4. Requisito de la función", example: Some("// La función debe devolver un resultado compatible\nlet contenido = std::fs::read_to_string(\"config.txt\")?;") }] }),
},
Challenge {
title: "Evaluación",
category: "Evaluación",
subtitle: "5 preguntas",
explanation: "Esta evaluación repasa `panic!`, `Result`, `Ok`, `Err`, `match` y el operador `?`.",
task: "Responde correctamente las cinco preguntas para completar la sesión.",
example: "",
tags: &[],
support: Support::NONE,
kind: ChallengeKind::Quiz,
}
];

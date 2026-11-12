//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
Challenge {
title: "Modos de iteración",
category: "Iteradores",
subtitle: ".iter · .iter_mut · .into_iter",
explanation: "Una colección puede recorrerse prestando referencias, permitiendo modificar sus elementos o transfiriendo su propiedad.

`iter` conserva la colección, `iter_mut` permite modificarla y `into_iter` consume la colección para entregar sus valores.",
task: "Recorre una lista con `iter`, cambia sus valores con `iter_mut` y observa cómo `into_iter` consume la colección.",
example: "let mut numeros = vec![1, 2, 3];

for numero in numeros.iter() {
    let _ = numero;
}

for numero in numeros.iter_mut() {
    *numero *= 2;
}",
tags: &[".iter()", ".iter_mut()", ".into_iter()"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a elegir entre prestar referencias, modificar elementos o consumir una colección completa.", steps: &[GuideStep { heading: "1. iter", example: Some("let valores = vec![1, 2, 3];\nfor valor in valores.iter() {\n    let _ = valor;\n}") },
GuideStep { heading: "2. iter_mut", example: Some("let mut valores = vec![1, 2, 3];\nfor valor in valores.iter_mut() {\n    *valor *= 2;\n}") },
GuideStep { heading: "3. into_iter", example: Some("let valores = vec![1, 2, 3];\nfor valor in valores.into_iter() {\n    let _ = valor;\n}") }] }),
},
Challenge {
title: "Adaptadores perezosos",
category: "Pipelines",
subtitle: ".filter · .map",
explanation: "Los adaptadores transforman un iterador y construyen un pipeline. Son perezosos: describen el trabajo, pero no lo ejecutan hasta que aparece un consumidor.",
task: "Filtra los números pares, multiplícalos por diez y reúne el resultado en un nuevo `Vec`.",
example: "let datos = vec![1, 2, 3, 4, 5, 6];
let resultado: Vec<i32> = datos
    .iter()
    .filter(|&&numero| numero % 2 == 0)
    .map(|&numero| numero * 10)
    .collect();",
tags: &[".filter()", ".map()", "Lazy"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a construir transformaciones encadenadas que esperan a un consumidor para ejecutarse.", steps: &[GuideStep { heading: "1. filter", example: Some("let pares = datos.iter().filter(|n| **n % 2 == 0);") },
GuideStep { heading: "2. map", example: Some("let dobles = datos.iter().map(|n| n * 2);") },
GuideStep { heading: "3. Lazy Evaluation", example: Some("let resultado: Vec<_> = datos.iter().map(|n| n * 2).collect();") }] }),
},
Challenge {
title: "Consumidores",
category: "Iteradores",
subtitle: ".collect · .sum · .find",
explanation: "Un consumidor avanza el iterador y produce un resultado final. Puede crear una colección, calcular un valor o buscar un elemento.",
task: "Calcula una suma y después utiliza `collect` para materializar un nuevo `Vec` a partir de un pipeline.",
example: "let numeros = vec![1, 2, 3, 4];
let suma: i32 = numeros.iter().sum();

let dobles: Vec<i32> = numeros
    .iter()
    .map(|numero| numero * 2)
    .collect();",
tags: &[".collect()", ".sum()", ".find()"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a convertir un pipeline en un resultado final mediante consumidores como collect, sum y find.", steps: &[GuideStep { heading: "1. collect", example: Some("let valores: Vec<_> = datos.iter().collect();") },
GuideStep { heading: "2. sum", example: Some("let total: i32 = datos.iter().sum();") },
GuideStep { heading: "3. find", example: Some("let encontrado = datos.iter().find(|n| **n > 5);") }] }),
},
Challenge {
title: "Pipeline y tipos de salida",
category: "Colecciones",
subtitle: "collect::<T>()",
explanation: "`collect` necesita saber qué colección debe construir. Puedes dejar que el tipo de la variable lo indique o usar Turbofish para escribirlo de forma explícita.",
task: "Elimina duplicados y recolecta los valores en un `HashSet` usando `collect::<HashSet<_>>()`.",
example: "use std::collections::HashSet;

let nombres = vec![\"Alice\", \"Bob\", \"Alice\"];
let unicos = nombres
    .into_iter()
    .collect::<HashSet<_>>();",
tags: &["collect::<T>()", "HashSet", "Type"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a indicar qué colección debe construir collect y cómo utilizar Turbofish para aclarar el tipo.", steps: &[GuideStep { heading: "1. Tipo de salida", example: Some("let valores: Vec<i32> = datos.iter().copied().collect();") },
GuideStep { heading: "2. Turbofish", example: Some("let valores = datos.iter().copied().collect::<Vec<_>>();") }] }),
},
Challenge {
title: "Evaluación",
category: "Evaluación",
subtitle: "5 preguntas",
explanation: "Esta evaluación repasa los modos de iteración, los adaptadores perezosos, los consumidores y los pipelines.",
task: "Responde correctamente las cinco preguntas para completar la sesión.",
example: "",
tags: &[],
support: Support::NONE,
kind: ChallengeKind::Quiz,
}
];

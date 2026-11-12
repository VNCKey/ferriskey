//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
Challenge {
title: "Generic Functions",
category: "Generics",
subtitle: "Una función, varios tipos",
explanation: "Una función genérica puede trabajar con distintos tipos sin escribir una función separada para cada uno.

El parámetro de tipo se escribe entre `<` y `>` y funciona como un nombre temporal para el tipo que llegará después.

La función conserva la seguridad de tipos: cada llamada concreta utiliza un tipo definido por el valor que recibe.

En esta primera etapa usaremos funciones que reciben un valor y devuelven ese mismo valor, sin agregar restricciones avanzadas.",
task: "Crea una función genérica que reciba un valor y lo devuelva. Llámala con un entero y con un texto.",
example: "fn identidad<T>(valor: T) -> T {
    valor
}

let numero = identidad(5);
let texto = identidad(\"Rust\");",
tags: &["<T>", "Function", "Type"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a crear una función que pueda utilizarse con distintos tipos mediante un parámetro de tipo.", steps: &[GuideStep { heading: "1. Parámetro de tipo", example: Some("fn identidad<T>(valor: T) -> T {\n    valor\n}") },
GuideStep { heading: "2. Entrada y salida", example: Some("fn identidad<T>(valor: T) -> T {\n    valor\n}") },
GuideStep { heading: "3. Llamada concreta", example: Some("let numero = identidad(5);") },
GuideStep { heading: "4. Reutilización", example: Some("let numero = identidad(5);\nlet texto = identidad(\"Rust\");") }] }),
},
Challenge {
title: "Generic Structs",
category: "Generics",
subtitle: "Un tipo para distintos valores",
explanation: "Una `Struct` genérica puede guardar distintos tipos sin duplicar la definición de sus campos.

El parámetro de tipo se declara junto al nombre de la `Struct` y se utiliza en el campo que debe adaptarse.

Cada instancia concreta conoce el tipo que contiene. Una `Caja` puede guardar un entero en una instancia y un texto en otra.

Primero aprenderemos a declarar e instanciar el tipo. Los métodos genéricos y las restricciones se verán después, cuando sean necesarios.",
task: "Define una `Struct` Caja<T> y crea una instancia para un entero y otra para un texto.",
example: "struct Caja<T> {
    valor: T,
}

let numero = Caja { valor: 10 };
let texto = Caja { valor: \"Rust\" };",
tags: &["Struct<T>", "Field", "Instance"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a declarar una Struct adaptable y a crear instancias concretas con distintos tipos.", steps: &[GuideStep { heading: "1. Declarar Struct<T>", example: Some("struct Caja<T> {\n    valor: T,\n}") },
GuideStep { heading: "2. Campo adaptable", example: Some("struct Caja<T> {\n    valor: T,\n}") },
GuideStep { heading: "3. Crear instancias", example: Some("let numero = Caja { valor: 10 };\nlet texto = Caja { valor: \"Rust\" };") },
GuideStep { heading: "4. Tipo concreto", example: Some("let numero: Caja<i32> = Caja { valor: 10 };") }] }),
},
Challenge {
title: "impl Trait",
category: "Generics",
subtitle: "Una forma sencilla de aceptar comportamiento",
explanation: "`impl Trait` permite indicar que una función acepta un valor que cumple un comportamiento, sin escribir el nombre del tipo concreto.

En esta introducción lo utilizaremos como parámetro de una función. El lector se concentra en el comportamiento que necesita la función.

El `Trait` sigue definiendo el contrato y `impl Trait` solo ofrece una forma más breve de expresar el parámetro.

No veremos todavía `Trait Bounds` combinados, cláusulas `where` ni múltiples restricciones. Esas formas se estudiarán más adelante.",
task: "Crea un `Trait` Describible, implementa su comportamiento para una `Struct` y recibe esa `Struct` mediante `impl Trait`.",
example: "trait Describible {
    fn describir(&self);
}

struct Mensaje;

impl Describible for Mensaje {
    fn describir(&self) {
        println!(\"Mensaje de Rust\");
    }
}

fn mostrar(item: impl Describible) {
    item.describir();
}",
tags: &["impl Trait", "Behavior", "Parameter"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás una forma breve de recibir un valor que cumple un comportamiento conocido.", steps: &[GuideStep { heading: "1. Trait como contrato", example: Some("trait Describible {\n    fn describir(&self);\n}") },
GuideStep { heading: "2. Implementar comportamiento", example: Some("impl Describible for Mensaje {\n    fn describir(&self) {\n        println!(\"Mensaje\");\n    }\n}") },
GuideStep { heading: "3. Parámetro impl Trait", example: Some("fn mostrar(item: impl Describible) {\n    item.describir();\n}") },
GuideStep { heading: "4. Alcance de la forma corta", example: Some("// La forma corta pide un comportamiento,\n// no un tipo concreto específico.") }] }),
},
Challenge {
title: "Type Inference",
category: "Generics",
subtitle: "El compilador completa el tipo",
explanation: "Rust suele inferir el tipo genérico a partir del valor que entregas a la función o a la `Struct`.

No necesitas escribir `<i32>` en cada llamada cuando el compilador puede deducirlo.

La inferencia no elimina la comprobación de tipos: solo evita repetir información que ya está clara.",
task: "Llama a la misma función genérica con valores de tipos distintos y observa que Rust infiere cada caso.",
example: "fn identidad<T>(valor: T) -> T {
    valor
}

let numero = identidad(5);
let texto = identidad(\"Rust\");",
tags: &["Inference", "<T>", "Concrete Type"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás cómo Rust deduce el tipo concreto de una llamada genérica cuando la información es suficiente.", steps: &[GuideStep { heading: "1. Tipo temporal", example: Some("fn identidad<T>(valor: T) -> T {\n    valor\n}") },
GuideStep { heading: "2. Inferir la llamada", example: Some("let numero = identidad(5);") },
GuideStep { heading: "3. Mismo código, otro tipo", example: Some("let numero = identidad(5);\nlet texto = identidad(\"Rust\");") }] }),
},
Challenge {
title: "Evaluación",
category: "Evaluación",
subtitle: "5 preguntas",
explanation: "Esta evaluación repasa funciones genéricas, `Structs` genéricas, `impl Trait` e inferencia de tipos.",
task: "Responde correctamente las cinco preguntas para completar la sesión.",
example: "",
tags: &[],
support: Support::NONE,
kind: ChallengeKind::Quiz,
}
];

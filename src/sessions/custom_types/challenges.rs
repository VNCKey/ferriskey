//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
Challenge {
title: "Structs",
category: "Custom Types",
subtitle: "Campos nombrados y construcción",
explanation: "Un `Struct` agrupa datos relacionados bajo un tipo propio. Sus campos tienen nombre y cada instancia puede conservar un estado diferente.

Para crear una instancia escribes el nombre del tipo y asignas un valor a cada campo. Todos los campos deben inicializarse, aunque el orden en que los escribas no importa.

Después puedes acceder a los campos con el operador `.` y leer sus valores desde la instancia.

Si la instancia se declara con `let mut`, puedes modificar sus campos sin cambiar la forma del tipo.

La `Struct Update Syntax` usa `..` para reutilizar los campos restantes de otra instancia. Si esos campos contienen valores que se mueven, la instancia original puede dejar de ser válida para ellos.

Una `Tuple Struct` usa posiciones en lugar de nombres para sus campos. Es útil cuando el significado del tipo es importante y la estructura es pequeña.

Una `Unit-like Struct` no tiene campos. Puede servir como una marca o como un tipo que representa una idea sin datos internos.

También puedes extraer los campos mediante un `Destructuring Pattern` y convertirlos en variables independientes.

Con `#[derive(...)]` puedes pedirle a Rust que genere comportamientos comunes para una Struct, como imprimirla con `Debug` o clonarla con `Clone`.

El bloque `impl` reúne el comportamiento relacionado con el tipo: funciones asociadas y métodos.

Una función asociada como `nuevo` no recibe `self`; se llama con `Usuario::nuevo(...)` y suele construir una instancia.

Dentro de `impl`, `Self` representa el tipo actual. `Self { nombre, edad }` equivale a `Usuario { nombre: nombre, edad: edad }` cuando los nombres coinciden.

Un método con `&self` presta la instancia para leer sus campos sin consumirla.

Un método con `&mut self` presta la instancia con permiso para modificarla. La variable original debe ser mutable.

Un método con `self` toma el `Ownership` de la instancia. Después de llamarlo, el valor original ya no puede utilizarse.

Un método puede devolver `Self` para permitir `Method Chaining`: llamar varias operaciones una después de otra sobre la misma instancia.",
task: "Define un `Struct` Usuario con nombre y edad. Después crea una instancia y consulta sus campos.",
example: "struct Usuario {
    nombre: String,
    edad: u32,
}

let usuario = Usuario {
    nombre: String::from(\"Ferris\"),
    edad: 5,
};",
tags: &["Struct", "Fields", "impl"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a agrupar datos relacionados mediante campos nombrados y a construir instancias de una Struct.", steps: &[GuideStep { heading: "1. Declarar una Struct", example: Some("struct Usuario {\n    nombre: String,\n    edad: u32,\n}") },
GuideStep { heading: "2. Crear una instancia", example: Some("let usuario = Usuario {\n    nombre: String::from(\"Ana\"),\n    edad: 25,\n};") },
GuideStep { heading: "3. Acceder a los campos", example: Some("let nombre = usuario.nombre;\nlet edad = usuario.edad;") },
GuideStep { heading: "4. Modificar una instancia", example: Some("let mut usuario = Usuario {\n    nombre: String::from(\"Ana\"),\n    edad: 25,\n};\n\nusuario.edad = 26;") },
GuideStep { heading: "5. Struct Update Syntax", example: Some("let usuario2 = Usuario {\n    nombre: String::from(\"Luis\"),\n    ..usuario\n};") },
GuideStep { heading: "6. Tuple Struct", example: Some("struct Color(u8, u8, u8);\n\nlet rojo = Color(255, 0, 0);\nlet primer_canal = rojo.0;") },
GuideStep { heading: "7. Unit-like Struct", example: Some("struct Marcador;\n\nlet _marcador = Marcador;") },
GuideStep { heading: "8. Destructuring Pattern", example: Some("let usuario = Usuario {\n    nombre: String::from(\"Ana\"),\n    edad: 25,\n};\n\nlet Usuario { nombre, edad } = usuario;") },
GuideStep { heading: "9. Derive básico", example: Some("#[derive(Debug, Clone)]\nstruct Usuario {\n    nombre: String,\n    edad: u32,\n}") },
GuideStep { heading: "10. Bloque impl", example: Some("impl Usuario {\n    // Aquí viven sus funciones y métodos\n}") },
GuideStep { heading: "11. Función asociada", example: Some("impl Usuario {\n    fn nuevo(nombre: String, edad: u32) -> Usuario {\n        Usuario { nombre, edad }\n    }\n}") },
GuideStep { heading: "12. Self y shorthand", example: Some("impl Usuario {\n    fn nuevo(nombre: String, edad: u32) -> Self {\n        Self { nombre, edad }\n    }\n}") },
GuideStep { heading: "13. Método con &self", example: Some("impl Usuario {\n    fn es_adulto(&self) -> bool {\n        self.edad >= 18\n    }\n}") },
GuideStep { heading: "14. Método con &mut self", example: Some("impl Usuario {\n    fn cumplir_anio(&mut self) {\n        self.edad += 1;\n    }\n}") },
GuideStep { heading: "15. Método con self", example: Some("impl Usuario {\n    fn extraer_nombre(self) -> String {\n        self.nombre\n    }\n}") },
GuideStep { heading: "16. Method Chaining", example: Some("impl Usuario {\n    fn sumar_edad(mut self, cantidad: u32) -> Self {\n        self.edad += cantidad;\n        self\n    }\n}\n\nlet usuario = Usuario::nuevo(String::from(\"Ana\"), 25)\n    .sumar_edad(1);") }] }),
},
Challenge {
title: "Enums",
category: "Custom Types",
subtitle: "Variantes y datos asociados",
explanation: "Un `Enum` representa un valor que puede adoptar una variante entre varias posibilidades.

Un `Enum` solo tiene una `Variant` activa a la vez. Cada variante representa una posibilidad distinta del mismo tipo.

Una variante simple no guarda datos. Es útil para estados como activo, apagado o finalizado.

Para crear un valor utilizas el nombre del `Enum`, seguido de `::` y el nombre de la variante.

Una variante también puede guardar un dato, como un texto o un número. El dato forma parte del valor creado.

Una variante con campos nombrados permite describir mejor datos relacionados, como la posición de un evento.

Con `match` puedes revisar qué variante contiene el valor. Rust exige cubrir todas las posibilidades del `Enum`.

El patrón de cada rama puede extraer los datos guardados por una variante y convertirlos en variables locales.

Un `match` también puede producir un valor. Todas sus ramas deben devolver el mismo tipo.

Cuando solo te interesa una variante, `if let` permite comprobarla y extraer sus datos sin escribir todas las demás ramas.

Un `Enum` también puede tener comportamiento propio dentro de un bloque `impl`, igual que una `Struct`.",
task: "Crea un `Enum` Estado con variantes simples y utiliza una variante que transporte un dato.",
example: "enum Estado {
    Activo,
    Apagado,
}

enum Mensaje {
    Texto(String),
    Fin,
}

let estado = Estado::Activo;
let mensaje = Mensaje::Texto(String::from(\"Hola\"));",
tags: &["Enum", "Variants", "Pattern"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a representar alternativas con variantes simples o con datos asociados.", steps: &[GuideStep { heading: "1. Declarar un Enum", example: Some("enum Estado {\n    Activo,\n    Apagado,\n}") },
GuideStep { heading: "2. Variantes simples", example: Some("enum Estado {\n    Activo,\n    Apagado,\n}") },
GuideStep { heading: "3. Crear una Variant", example: Some("let estado = Estado::Activo;") },
GuideStep { heading: "4. Datos asociados", example: Some("enum Mensaje {\n    Texto(String),\n    Codigo(u16),\n    Fin,\n}\n\nlet mensaje = Mensaje::Texto(String::from(\"Hola\"));") },
GuideStep { heading: "5. Variantes con campos", example: Some("enum Evento {\n    Mover { x: i32, y: i32 },\n    Cerrar,\n}\n\nlet evento = Evento::Mover { x: 10, y: 20 };") },
GuideStep { heading: "6. Revisar con match", example: Some("match estado {\n    Estado::Activo => println!(\"activo\"),\n    Estado::Apagado => println!(\"apagado\"),\n}") },
GuideStep { heading: "7. Extraer datos", example: Some("match mensaje {\n    Mensaje::Texto(texto) => println!(\"{texto}\"),\n    Mensaje::Codigo(codigo) => println!(\"{codigo}\"),\n    Mensaje::Fin => println!(\"fin\"),\n}") },
GuideStep { heading: "8. match como expresión", example: Some("let etiqueta = match estado {\n    Estado::Activo => \"activo\",\n    Estado::Apagado => \"apagado\",\n};") },
GuideStep { heading: "9. if let", example: Some("if let Estado::Activo = estado {\n    println!(\"puede continuar\");\n}") },
GuideStep { heading: "10. impl para un Enum", example: Some("impl Estado {\n    fn esta_activo(&self) -> bool {\n        match self {\n            Estado::Activo => true,\n            Estado::Apagado => false,\n        }\n    }\n}") },
GuideStep { heading: "11. Método del Enum", example: Some("impl Estado {\n    fn descripcion(&self) {\n        match self {\n            Estado::Activo => println!(\"activo\"),\n            Estado::Apagado => println!(\"apagado\"),\n        }\n    }\n}") }] }),
},
Challenge {
title: "Traits",
category: "Custom Types",
subtitle: "Comportamiento compartido",
explanation: "Un `Trait` define un comportamiento que distintos tipos pueden implementar.

La declaración del `Trait` indica qué comportamiento debe existir, pero no decide cómo lo realiza cada tipo.

Un método requerido dentro del `Trait` debe implementarse en cada tipo que adopte ese contrato.

Una `Struct` puede implementar un `Trait` con `impl Trait for Tipo` y escribir allí el comportamiento concreto.

Después de implementarlo, puedes llamar al método desde una instancia del tipo.

Un método con cuerpo dentro del `Trait` es un método por defecto. La implementación puede utilizarlo directamente.

Si un tipo necesita un comportamiento diferente, puede sobrescribir el método por defecto dentro de su propio `impl`.

El mismo `Trait` puede implementarse para un `Enum`; dentro de la implementación puedes usar `match` para responder según su variante.",
task: "Declara un `Trait` Describible e impleméntalo para una `Struct` Usuario.",
example: "trait Describible {
    fn describir(&self);
}

struct Usuario {
    nombre: String,
}

impl Describible for Usuario {
    fn describir(&self) {
        println!(\"Usuario: {}\", self.nombre);
    }
}

let usuario = Usuario {
    nombre: String::from(\"Ana\"),
};
usuario.describir();",
tags: &["Trait", "impl", "Behavior"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a definir comportamiento compartido y a implementarlo para tus tipos propios.", steps: &[GuideStep { heading: "1. Declarar un Trait", example: Some("trait Describible {\n    fn describir(&self);\n}") },
GuideStep { heading: "2. Método requerido", example: Some("trait Describible {\n    fn describir(&self);\n}") },
GuideStep { heading: "3. Preparar una Struct", example: Some("struct Usuario {\n    nombre: String,\n}") },
GuideStep { heading: "4. Implementar el Trait", example: Some("impl Describible for Usuario {\n    fn describir(&self) {\n        println!(\"Usuario: {}\", self.nombre);\n    }\n}") },
GuideStep { heading: "5. Usar el comportamiento", example: Some("let usuario = Usuario {\n    nombre: String::from(\"Ana\"),\n};\nusuario.describir();") },
GuideStep { heading: "6. Método por defecto", example: Some("trait Saludable {\n    fn saludar(&self) {\n        println!(\"Hola\");\n    }\n}") },
GuideStep { heading: "7. Sobrescribir un método", example: Some("impl Saludable for Usuario {\n    fn saludar(&self) {\n        println!(\"Hola, {}\", self.nombre);\n    }\n}") },
GuideStep { heading: "8. Implementar para un Enum", example: Some("enum Estado {\n    Activo,\n    Apagado,\n}\n\ntrait EstadoTexto {\n    fn mostrar(&self);\n}\n\nimpl EstadoTexto for Estado {\n    fn mostrar(&self) {\n        match self {\n            Estado::Activo => println!(\"activo\"),\n            Estado::Apagado => println!(\"apagado\"),\n        }\n    }\n}") }] }),
},
Challenge {
title: "Pattern Matching",
category: "Custom Types",
subtitle: "if let y while let",
explanation: "Los patrones permiten comprobar la variante de un `Enum` y extraer sus datos.

Un `Pattern` describe la forma que debe tener un valor para coincidir.

`match` compara el valor con varias ramas y cada rama contiene el código que corresponde a una posibilidad.

Un `match` debe ser exhaustivo: tiene que cubrir todas las variantes o utilizar un patrón general como `_`.

Los patrones pueden entrar en una variante con datos y extraer sus valores en nuevas variables.

También pueden revisar variantes con campos nombrados y comprobar solo los campos que interesan.

El operador `|` permite atender varias posibilidades con la misma rama.

Un `match guard` añade una condición después del patrón para hacer la comprobación más precisa.

Como `match` es una expresión, su resultado puede guardarse en una variable.

`if let` sirve cuando solo necesitas una coincidencia. `while let` repite una acción mientras el patrón siga coincidiendo.",
task: "Comprueba una variante con `if let` y procesa valores sucesivos con `while let`.",
example: "enum Mensaje {
    Texto(String),
    Fin,
}

let mensaje = Mensaje::Texto(String::from(\"Hola\"));
if let Mensaje::Texto(texto) = mensaje {
    let _ = texto;
}",
tags: &["if let", "while let", "Variant"],
support: Support::NONE,
kind: ChallengeKind::Guided(Guide { intro: "En esta parte aprenderás a comprobar variantes y extraer sus datos mediante if let y while let.", steps: &[GuideStep { heading: "1. Pattern", example: Some("enum Estado {\n    Activo,\n    Apagado,\n}") },
GuideStep { heading: "2. match", example: Some("match estado {\n    Estado::Activo => println!(\"activo\"),\n    Estado::Apagado => println!(\"apagado\"),\n}") },
GuideStep { heading: "3. Exhaustiveness", example: Some("match estado {\n    Estado::Activo => println!(\"activo\"),\n    Estado::Apagado => println!(\"apagado\"),\n}") },
GuideStep { heading: "4. Wildcard _", example: Some("match estado {\n    Estado::Activo => println!(\"activo\"),\n    _ => println!(\"otro estado\"),\n}") },
GuideStep { heading: "5. Tuple Pattern", example: Some("enum Mensaje {\n    Texto(String),\n    Fin,\n}\n\nmatch mensaje {\n    Mensaje::Texto(texto) => println!(\"{texto}\"),\n    Mensaje::Fin => println!(\"fin\"),\n}") },
GuideStep { heading: "6. Struct Pattern", example: Some("struct Punto {\n    x: i32,\n    y: i32,\n}\n\nmatch punto {\n    Punto { x, y: 0 } => println!(\"x = {x}\"),\n    _ => println!(\"otro punto\"),\n}") },
GuideStep { heading: "7. Alternativas |", example: Some("match estado {\n    Estado::Activo | Estado::Apagado => println!(\"estado conocido\"),\n}") },
GuideStep { heading: "8. Match guard", example: Some("match edad {\n    edad if edad >= 18 => println!(\"adulto\"),\n    _ => println!(\"menor\"),\n}") },
GuideStep { heading: "9. match como expresión", example: Some("let etiqueta = match estado {\n    Estado::Activo => \"activo\",\n    Estado::Apagado => \"apagado\",\n};") },
GuideStep { heading: "10. if let", example: Some("if let Estado::Activo = estado {\n    println!(\"puede continuar\");\n}") },
GuideStep { heading: "11. while let", example: Some("let mut activo = true;\nwhile let true = activo {\n    println!(\"continúa\");\n    activo = false;\n}") }] }),
},
Challenge {
title: "Evaluación",
category: "Evaluación",
subtitle: "5 preguntas",
explanation: "Esta evaluación repasa Structs, Enums, Traits y Pattern Matching.",
task: "Responde correctamente las cinco preguntas para completar la sesión.",
example: "",
tags: &[],
support: Support::NONE,
kind: ChallengeKind::Quiz,
}
];

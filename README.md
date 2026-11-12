# FerrisPE (v0.1.0-alpha)

> **Cross-platform desktop app to learn Rust regardless of your programming level. FerrisPE helps you master core concepts to build robust software using best practices.**

FerrisPE es una aplicación de escritorio multiplataforma desarrollada en Rust con `egui`/`eframe` diseñada para ayudarte a comprender conceptos clave y desarrollar habilidades para construir software robusto siguiendo las mejores prácticas del lenguaje.

---

## Plan de Estudios Integrado

FerrisPE incluye 18 sesiones en tres niveles. Cada una tiene teoría, un Code Lab con retos (pistas, solución y, en algunos, comprobación automática del código) y una evaluación.

**Fundamentos**
1. **Rust Foundations**: qué es Rust, rustup, Cargo, tu primer programa, `Cargo.toml`, `debug` vs `release` y toolchains.
2. **Conceptos**: variables, mutabilidad, tipos, macros, scopes, expresiones, comentarios y funciones.
3. **Memoria y ownership**: Stack y Heap, Copy y Move, Borrowing y `String` vs `&str`.
4. **Módulos y visibilidad**: `mod`, `pub`, rutas y el patrón Facade.
5. **Tipos compuestos**: arrays, tuplas, colecciones (`Vec`, `HashMap`) y slices.
6. **Control de flujo**: `if`, bucles y `match`.

**Intermedio**

7. **Funciones y closures**: captura del entorno y `move`.
8. **Iteradores**: `.iter()`, `.iter_mut()`, `.into_iter()`, adaptadores y consumidores.
9. **Tipos personalizados**: structs, enums, traits e `impl`.
10. **Manejo de errores**: `Option`, `Result` y el operador `?`.
11. **Genéricos**: funciones y estructuras genéricas y *trait bounds*.
12. **Traits**: `#[derive]`, traits estándar (`Display`) y `dyn Trait`.

**Avanzado**

13. **Lifetimes**: referencias válidas, `'a`, elisión y `'static`.
14. **Testing**: pruebas unitarias, de integración, doc-tests y comandos de `cargo test`.
15. **Cargo y workspaces**: paquetes, features, workspaces y perfiles de compilación.
16. **Smart pointers**: `Box<T>`, `Rc`/`Arc`, `RefCell<T>`, `Deref` y `Drop`.
17. **Concurrencia**: hilos, paso de mensajes, estado compartido, `Send` y `Sync`.
18. **Async / await**: futuros y `.await`, el runtime Tokio, `join!`/`select!` y código bloqueante.

---

## Requisitos Previos

Para compilar y ejecutar FerrisPE necesitas tener instalado Rust y Cargo en tu sistema.

### 1. Instalar Rust Toolchain
Si aún no tienes Rust instalado, ejecuta el instalador oficial:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. Dependencias del Sistema (solo para Linux / Ubuntu / Debian)
En Linux se requieren las librerías gráficas X11 / Wayland para GUI con `egui`:

```bash
sudo apt update
sudo apt install -y build-essential libx11-dev libxcb1-dev libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev libgl1-mesa-dev
```

---

## Instalación y Ejecución

Sigue estos sencillos pasos para clonar y correr la aplicación localmente:

### 1. Clonar el Repositorio
```bash
git clone https://github.com/VNCKey/ferriskey.git
cd ferriskey
```

### 2. Ejecutar en Modo Desarrollo
```bash
cargo run
```

### 3. Compilar en Modo Producción (Recomendado para Máximo Rendimiento)
```bash
cargo run --release
```

---

## Estructura del Código Fuente

```text
src/
├── main.rs        # Arranca la aplicación
├── lib.rs         # Registro, ventana y fuentes
├── assets.rs      # Iconos, diagramas e imágenes embebidos
├── app/           # Shell: contexto compartido, router, paneles y modales
├── sessions/      # El currículo: una carpeta por sesión + piezas comunes (Code Lab)
├── tools/         # Terminal, explorador de proyectos, crates.io, analizador de binarios
├── ui/            # Sistema de diseño: tema, tarjetas, tablas, editor de código
├── core/          # Tipos y validaciones sin interfaz ni E/S
└── services/      # Disco, procesos y red
```

El detalle de cada capa y sus reglas de dependencia está en
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).
Para saber cómo se construyó la interfaz y por qué, lee [`docs/GUIA_UI_EGUI.md`](docs/GUIA_UI_EGUI.md).

---

## Licencia

Este proyecto está bajo la Licencia MIT. Consulta el archivo `LICENSE` para más detalles.

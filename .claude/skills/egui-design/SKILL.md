---
name: egui-design
description: Diseño visual para aplicaciones de escritorio hechas con egui/eframe. Úsala siempre que el usuario pida mejorar, revisar, pulir o "dar mejor aspecto" a la interfaz de una app egui; cuando hable de colores, tipografía, espaciado, jerarquía, contraste, tema, animaciones o consistencia visual; cuando algo se vea cortado, se salga de la ventana o no se adapte al tamaño o al zoom (responsive, adaptativo); cuando añada pantallas, tarjetas, botones, paneles o modales nuevos; o cuando mencione los comandos audit, typeset, color, polish o critique. También para decidir tokens de diseño (paleta, escala de texto) en src/ui/theme.rs, aunque no diga la palabra "diseño".
---

# Diseño para egui

Inspirada en Impeccable (Paul Bakaus), pero escrita para egui: allí el diseño vive en CSS y aquí vive en código Rust inmediato. Eso cambia dos cosas que esta skill tiene muy en cuenta: **no hay hoja de estilos**, así que la consistencia solo existe si se centraliza en tokens; y **no ves la ventana**, así que te apoyas en reglas medibles y en capturas renderizadas sin ventana.

## Principio rector

Una interfaz se siente cuidada cuando cada valor visual **responde a una decisión**, no a un "se veía bien en ese momento". Tres colores casi iguales o cinco tamaños de texto casi iguales no son riqueza: son señal de que nadie decidió. Antes de añadir un valor nuevo, busca el token que ya lo cubre; si no existe, créalo con nombre y razón.

## Flujo de trabajo

1. **Lee `src/ui/theme.rs`** (o el equivalente del proyecto). Es la fuente de verdad. Si no existe, el primer trabajo es crearlo (ver `references/tokens.md`).
2. **Mide antes de opinar:** `python3 .claude/skills/egui-design/scripts/audit.py` cuenta colores y tamaños sueltos, casi duplicados y emojis usados como iconos. Es el equivalente al detector automático de Impeccable.
3. **Elige el comando** que encaja con la petición (abajo) y aplícalo a un alcance pequeño: una pantalla, un componente o un módulo. Los cambios de diseño repartidos por 80 archivos no se pueden revisar.
4. **Mira la pantalla:** `cargo test capturas -- --ignored` renderiza con la GPU (egui_kittest + wgpu) las pantallas listadas en `src/app/screenshots.rs` y las guarda en `target/capturas/*.png`. Ábrelas con la herramienta de lectura de imágenes **antes** de opinar y **después** de cambiar, y guarda una copia "antes" para comparar. Si la pantalla que necesitas no está en la lista, añádela. No describas como "mejor" algo que no has visto.
5. **Verifica:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test`. Los tests de humo dibujan cada pantalla sin ventana y detectan pánicos.
6. **Comprueba que se adapta:** `cargo test no_text_is_clipped` dibuja todas las pantallas a varios tamaños y falla si un texto queda cortado. Tras cualquier cambio de layout o tipografía, ejecútalo. Para investigar, `cargo test overflow_report -- --ignored --nocapture` lista cada corte con su tamaño de ventana y su pestaña.
7. **Protege lo migrado:** cuando una carpeta o archivo ya no tenga colores sueltos, añádelo a `MIGRADAS` en `tests/design_tokens.rs`. Desde ese momento `cargo test` falla si alguien vuelve a escribir un `Color32::from_rgb(r, g, b)` allí. Es lo que convierte la auditoría en una garantía.

## Comandos

Son formas de pedir una revisión concreta. El usuario puede escribirlos con o sin barra.

- **audit**: informe sin tocar código. Ejecuta el script, revisa contraste y consistencia y devuelve una lista priorizada (qué rompe la coherencia, qué es solo gusto).
- **typeset**: escala tipográfica. Reduce los tamaños a un conjunto corto con nombre (ver `references/tokens.md`), define qué se usa para título, cuerpo, apoyo y código, y migra los `.size(N)` sueltos.
- **color**: paleta. Fusiona casi duplicados, asigna roles semánticos (fondo, superficie, borde, texto, acento, estados) y comprueba contraste.
- **layout**: espaciado y jerarquía. Escala de espaciado (4, 8, 12, 16, 24), alineación, qué merece una tarjeta y qué no, anchos máximos de lectura.
- **adapt**: comportamiento al cambiar el tamaño de la ventana o el zoom. Ver la sección "Diseño adaptativo".
- **motion**: animaciones. Duraciones cortas, una curva coherente, nada que bloquee, y `request_repaint` solo mientras algo se mueve.
- **polish**: pase final antes de dar algo por terminado: estados de hover/activo/deshabilitado, foco por teclado, alineación al píxel, textos truncados, ventana pequeña y grande.
- **critique**: revisión de experiencia, no técnica: ¿qué mira el ojo primero?, ¿está clara la siguiente acción?, ¿hay ruido? Necesita captura.

## Anti-patrones (lo que delata una interfaz sin criterio)

Cada regla explica su porqué para que puedas aplicarla con juicio, no a ciegas.

- **Literales de color o tamaño fuera del tema.** Si `Color32::from_rgb(...)` o `.size(13.5)` aparece en una vista, cambiar el aspecto de la app obliga a buscar en todo el código. Los tokens son lo que permite rediseñar en un solo archivo.
- **Casi duplicados.** Dos grises que difieren en 5 unidades no se perciben como distintos, pero hacen que cada pantalla parezca un poco desalineada de la anterior.
- **Emojis como iconos de interfaz** (💻, ℹ️, ❌). Se dibujan con una fuente de respaldo que cambia según el sistema, no heredan el color del tema y desentonan con el resto. Usa SVG del proyecto (`assets/icons`) tintados con el color del token.
- **Todo en tarjeta.** Si cada bloque tiene borde y fondo, nada destaca. Reserva la tarjeta para contenido que el usuario pueda comparar, mover o abrir.
- **Jerarquía plana.** Si título, subtítulo y cuerpo se distinguen solo por 1 px de tamaño, el ojo no sabe por dónde empezar. Diferencia por tamaño **y** peso **y** color.
- **Texto con bajo contraste.** El gris sobre fondo oscuro suele fallar. Cuerpo: relación mínima 4.5:1; texto grande o decorativo: 3:1. El script la calcula.
- **Color como único portador de significado** (verde/rojo sin icono ni texto). No lo distinguen todas las personas.
- **Acento en todas partes.** Con naranja y cian a la vez en cada pantalla, ninguno guía. Un acento principal por vista; el otro solo para estados o enlaces.
- **Animación gratuita.** Si no comunica un cambio de estado, es ruido y mantiene la CPU despierta.
- **Espaciado a ojo.** `add_space(7.0)` y `add_space(9.0)` en la misma pantalla. Usa la escala.

## Diseño adaptativo

Es el fallo más frecuente cuando una IA cambia una interfaz: el cambio se ve bien en el tamaño en que se pensó y se corta en otro. En egui se manifiesta así y se resuelve así:

- **El zoom es una ventana más pequeña.** Ctrl + / Ctrl − cambian los puntos por píxel: 1440×900 al 125 % son 1152×720 puntos. Si la app funciona en tamaños lógicos pequeños, funciona con zoom. No escales fuentes según el ancho: eso ya lo hace el zoom.
- **Hay un contrato explícito:** `MIN_WINDOW_SIZE` en `src/app/mod.rs` es el tamaño mínimo de la ventana y el mínimo que el test garantiza. No lo subas para esconder un problema: arregla el componente.
- **Los widgets dentro de `push_id` o de un `Frame` no participan en el salto de línea** de `horizontal_wrapped`: se colocan donde está el cursor y empujan la fila fuera de la ventana. Antes de dibujarlos, comprueba `ui.available_size_before_wrap()` y llama a `ui.end_row()` si no caben (ver `reservar_linea_para_chip` en `ui/code.rs`).
- **`egui::Grid` no ajusta el texto de sus celdas** y crece más allá del panel. Usa `ui::responsive_grid` o `EducationalTable`, que limitan cada columna a su parte del ancho.
- **Barras de una sola fila:** mide lo que ocupa su contenido y degrada por niveles (completa → compacta → en varias filas). `NavDensity` en `app/layout/navigation.rs` es el patrón.
- **`ui.add_sized` también justifica:** coloca el widget con un layout centrado y justificado. Para texto centrado con ancho máximo, usa un `ui.scope` con `set_max_width` y una etiqueta normal.
- **Revisa todas las pantallas que toca un cambio global**, no solo las que motivaron el cambio. Al pasar a negrita, la portada se rompió sin que ningún test lo detectara: solo se vio en su captura.
- **Para fijar algo al pie de un área con scroll, usa `egui::Panel::bottom(...).show(ui, …)`**, no `Layout::bottom_up` con un `top_down` anidado: así el `ScrollArea` del contenido se quedó con la altura de dos líneas. Los tests no lo detectaron (no se cortaba texto, faltaba contenido); solo la captura.
- **`ui.new_child(...)` hereda el layout del padre:** dentro de un `horizontal`, una columna creada así coloca sus elementos en fila. Indica siempre `.layout(Layout::top_down(...))` en el `UiBuilder`.
- **`ui.set_min_height(h)` reserva `h` desde el cursor, no desde arriba:** llamado después del contenido, añade `h` píxeles debajo. Para igualar el alto de tarjetas de una fila, llámalo al principio con el alto del frame anterior (guardado en `ui.data`) y mide el alto natural con el `rect` del último widget.
- **Para ventanas modales usa `egui::Modal`:** oscurece el fondo y se cierra con Esc o con un clic fuera (`should_close()`). `egui::Window` es para paneles flotantes que conviven con la app.
- **Comprueba que un glifo existe antes de usarlo:** `ctx.fonts_mut(|f| f.has_glyph(&font_id, '→'))`. La fuente de la app no tiene "→" ni "▾" (sí "⏷").
- **`ui.columns()` justifica el texto:** crea columnas con `top_down_justified` y las etiquetas de varias líneas salen con huecos entre palabras. Usa `crate::ui::columns`, que no justifica.
- **Arregla el componente, no la pantalla.** Los nueve cortes que tenía la app venían de dos componentes; corregirlos arregló todas las pantallas a la vez.

## Modos claro y oscuro

La app tiene dos paletas por roles en `ui/palette.rs`: **Noche Rust** (oscura, por defecto) y **Papel** (clara). Reglas:

- **Pide colores por rol** (`Colors::text()`, `Colors::surface()`, `Colors::accent()`…), nunca por tono. El mismo rol cambia de valor según el modo.
- **Nunca `Color32::WHITE` como color de texto:** en modo claro desaparece. Usa `Colors::text_strong()`.
- **Las zonas de código son siempre oscuras** (Code Lab, terminal, explorador de crates, portada): se dibujan con `palette::always_dark`, y una sesión declara las suyas con `Session::always_dark`.
- **El resaltado de sintaxis sigue al modo:** usa `palette::syntax_theme()`, nunca el nombre de un tema de syntect escrito a mano.
- **Cada color que distingue un estado necesita su rol:** correcto → `success`, incorrecto → `danger`. Al migrar se descubrió que "correcto" e "incorrecto" eran dos naranjas casi iguales.
- **Compruébalo en los dos modos:** las capturas se generan como `*_oscuro.png` y `*_claro.png`. El test de contraste de `palette.rs` exige 4.5:1 para cada texto sobre cada fondo de ambas paletas.

## Reglas específicas de egui

Los detalles de API (Style, Visuals, Frame, fuentes, animación) están en `references/egui-patterns.md`. Léelo cuando vayas a escribir código de tema o componentes. Lo esencial:

- **`RichText::strong()` no pone negrita**, solo un color más intenso. Para negrita real hace falta registrar una familia con una fuente en negrita (`FontFamily::Name`) y usarla con `.family(...)`.
- **La fuente por defecto de egui es Ubuntu Light**, un peso fino que se lee peor a tamaño pequeño sobre fondo oscuro. Este proyecto registra Ubuntu Regular, Medium y Bold en `ui/fonts.rs`: usa `.bold()` para títulos y `.emphasis()` (Medium + color destacado) donde antes se escribía `.strong()`. Llámalos después de `.font(...)`, que también fija la familia.
- **Toda prueba que dibuje la app necesita `crate::preparar_contexto`:** sin las fuentes de la app, una familia con nombre provoca un pánico ("FontFamily … is not bound to any fonts").
- Los tamaños salen de `ui::TextSize` (8 pasos). `tests/design_tokens.rs` falla si aparece un `.size(13.0)` o un `FontId::proportional(13.0)` en cualquier parte de `src/`.
- Define el tema **una vez** con `ctx.set_style` / `Visuals` al arrancar; los widgets estándar (botones, campos, scroll) heredarán el aspecto sin que cada vista lo repita.
- Los componentes reutilizables viven en `src/ui/`; las sesiones y herramientas solo los componen.
- Un componente recibe datos y devuelve `Response`; no decide colores por su cuenta.

## Cómo informar

Resume en el idioma del usuario. Para `audit` y `critique` entrega: (1) lo que más pesa, (2) lo que es opcional, (3) el siguiente paso concreto. Si dependes de ver la ventana, dilo y pide la captura en lugar de suponer.

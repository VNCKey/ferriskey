# Patrones de diseño en egui

Contenido pensado para egui 0.3x. Comprueba firmas concretas en el código o en la documentación de la versión instalada antes de copiar: la API de estilo cambia entre versiones.

## Un solo punto para el tema

Aplica el aspecto global una vez, al crear la app (`eframe::run_native`, en el closure de creación), en lugar de personalizar cada widget:

```rust
pub fn apply(ctx: &egui::Context) {
    ctx.set_visuals(visuals());          // colores de widgets, fondos, selección
    ctx.style_mut(|style| {              // espaciado y estilos de texto
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(TextSize::BODY));
    });
}
```

Para `Visuals`, parte de `egui::Visuals::dark()` y sobrescribe lo que cambia (`panel_fill`, `window_fill`, `widgets.inactive/hovered/active`, `selection`). Los botones, campos y barras de desplazamiento heredan el resultado.

## Texto

- Declara los estilos con `TextStyle` y úsalos con `RichText::new(..).text_style(..)` o `ui.heading(..)`. Evita `.size(N)` en las vistas.
- Para código, `FontId::monospace`. Para texto mixto con fragmentos de código, un `LayoutJob`.
- Cambiar el tamaño del texto no cambia el alto de la fila de forma automática: reserva con `allocate_exact_size` cuando necesites estabilidad (un botón que se encoge al hacer hover es un defecto de pulido).

## Componentes

- Un componente = una función en `src/ui/` que recibe datos y devuelve `egui::Response`. No lee el estado global.
- Para contenedores, `egui::Frame` con los tokens: `Frame::new().fill(SURFACE).stroke(..).corner_radius(..).inner_margin(..)`. Un único `fn card()` evita 12 variantes ligeramente distintas.
- Los estados (`hovered`, `is_pointer_button_down_on`, `enabled`) se resuelven dentro del componente, con colores del tema.

## Iconos

Usa los SVG de `assets/icons` mediante `crate::assets::icons::*` y `egui::Image::new(..).tint(color_del_token)`. Un icono SVG tintado respeta el tema y se ve igual en todos los sistemas; un emoji no.

## Movimiento

- `ctx.animate_bool(id, valor)` interpola entre 0 y 1 y pide repintado solo mientras dura. Úsalo para paneles que se abren y estados de hover.
- Duraciones: 100-150 ms para respuestas a la entrada, 200-300 ms para paneles. Una curva coherente (ease-out) en toda la app.
- No llames a `request_repaint()` de forma incondicional: mantiene la CPU al 100 %. Pídelo mientras haya algo animándose.

## Teclado y accesibilidad

- Todo lo accionable debe poder alcanzarse con Tab; `Response::has_focus()` permite dibujar un anillo de foco visible.
- Añade `on_hover_text` a los botones que solo tienen icono.
- Contraste mínimo 4.5:1 para texto; no uses solo el color para distinguir estados.

## Comprobación visual

No puedes ver la ventana. Pide al usuario una captura en claro y oscuro, a la ventana mínima y a pantalla completa. La prueba de humo de `src/app/mod.rs` solo garantiza que no hay pánicos, no que el resultado sea bonito.

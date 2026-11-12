# legacy/

Código que existía en el proyecto pero al que **no se podía llegar desde la
aplicación**: pestañas sustituidas por versiones nuevas, archivos que ningún
`mod` declaraba y un modelo de dominio que solo usaban sus propios tests.

Se apartó aquí durante la reorganización de `src/` en lugar de borrarlo, por si
parte del contenido merece volver a una sesión. **Esta carpeta no se compila**:
los archivos conservan las rutas e imports de cuando se apartaron.

| Carpeta | Qué contiene |
|---|---|
| `sessions/memory/` | Pestañas antiguas: Stack & Copy, Heap & Move, Ownership, Borrowing |
| `sessions/error_handling/enums/` | Antigua sesión de Enums (`Option`, `Result`, desempaquetado) |
| `sessions/foundations/` | Pilares antiguos: estructura y tiempos, pipeline de compilación, toolchains |
| `sessions/concepts/` | Pestañas antiguas: funciones, globales, scopes, statements |
| `sessions/compound_types/` | Comparativa, info y simulador de vectores |
| `sessions/custom_types/`, `sessions/iterators/` | Pattern matching y simulador de pipeline |
| `tools/playground.rs` | Playground local y en la nube (ninguna ruta lo abría) |
| `core/` | Modelo de dominio sin usar: `Lesson`, `Exercise`, `UserProgress`, `Project` |
| `ui/`, `app/modals/` | Componentes de interfaz sin uso |

Para recuperar algo, muévelo a su módulo en `src/`, decláralo con `mod` y
adapta sus funciones a `AppContext`. Si nada de esto hace falta, la carpeta
puede borrarse: todo sigue en el historial de git.

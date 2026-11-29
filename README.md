# lite-editor

Editor de código ligero para Windows y Linux (tipo Geany), hecho con HTML/JS sobre [vspk](https://github.com/unoudos/vspk).
Resaltado de sintaxis, pestañas, buscar/reemplazar, consola integrada, panel de salida y botón **Run** para muchos lenguajes
(Python, JS/TS, Go, Rust, V, C/C++, Julia, PHP, Fortran, Java, Kotlin…), con LSP opcional (autocompletar, errores en vivo).

## Atajos
| | |
|---|---|
| F5 | Ejecutar |
| Mayús+F5 | Ejecutar en consola externa (Windows) |
| F9 | Compilar y dejar el `.exe` junto al fuente (C, C++, Go, Rust, V) |
| Ctrl+E · Ctrl+F · F3 · Ctrl+H · Ctrl+L | comentar · buscar · siguiente · reemplazar · ir a línea |

## Requisitos
- `spork.exe` + `vspk.dll` (o `vspk.exe`) en `C:\spork` — ver [vspk](https://github.com/unoudos/vspk).
- Los compiladores/intérpretes de los lenguajes que quieras ejecutar (Go, Rust, V, gcc, Python…) en el `PATH`.
- Servidores LSP opcionales: `gopls`, `clangd`, `rust-analyzer`, `v-analyzer`, `pylsp` (`pipx inject python-lsp-server pyflakes pycodestyle`), `typescript-language-server`.

## Uso
**Windows:** compila el lanzador (lleva el editor incrustado) con
```
build_le\compila.cmd
```
que sincroniza los fuentes, compila `lite-editor.exe`, lo copia aquí y ejecuta `instalar.cmd` (copia a `C:\opt\lite-editor`).
`lite-editor.reg` añade «Editar con lite-editor» al menú contextual (ajusta la ruta).

**Directamente, sin compilar:** `C:\spork\spork.exe lite_editor.htv [archivos]`

**Linux:** `spork lite_editor.htv [archivos]` (Run, LSP vía `lsp-bridge.py` y consola bash soportados).

## Archivos
- `lite_editor.htv` — el editor entero (HTML + JS).
- `lite-editor-launcher.rs` — lanzador nativo que incrusta el editor y abre vspk con tus archivos.
- `lsp-bridge.rs` / `lsp-bridge.py` — puente entre el editor y los servidores LSP (Windows / Linux).
- `build_le/` — proyecto Cargo del lanzador; `compila.cmd` lo construye.

MIT · Victor ([@uno_u_dos](https://github.com/unoudos))

# lite-editor

> **Beta 0.5.1-beta.1** — en desarrollo activo: puede haber fallos y cambios. Cualquier comentario o error, en los *issues* del repositorio.

Editor de código ligero para Windows y Linux (tipo Geany), hecho con HTML/JS sobre [spkui](https://github.com/unoudos/spkui).
Resaltado de sintaxis, pestañas, buscar/reemplazar, consola integrada, panel de salida y botón **Run** para muchos lenguajes
(Python, JS/TS, Go, Rust, V, C/C++, C#, Julia, PHP, Fortran, NASM, Java, Kotlin…), con LSP opcional (autocompletar, errores en vivo).

## Atajos
| | |
|---|---|
| F5 | Ejecutar |
| Mayús+F5 | Ejecutar en consola externa (Windows) |
| ⚙ (barra) / Construir ▸ Configurar Run… | Comando y carpeta de ejecución por lenguaje (variables `%f %n %e %d %p`), como en Geany |
| F9 | Compilar y dejar el `.exe` junto al fuente (C, C++, Go, Rust, V, C#, NASM y Spork Basic, este último a través de Rust con `spk rs --build`). En C#, la casilla *Construir ▸ C#: compilar con AOT* elige un `.exe` nativo sin .NET (necesita las herramientas de C++ de Visual Studio) o el build normal (`nombre_net\`) |
| Ctrl+E · Ctrl+F · F3 · Ctrl+H · Ctrl+L | comentar · buscar · siguiente · reemplazar · ir a línea |
| Ctrl+Shift+E | ir al explorador de archivos; allí ↑ ↓ Inicio Fin AvPág RePág navegan, → / ← abren y cierran carpetas, Intro abre, Esc vuelve al editor |
| Imágenes | rueda = zoom hacia el puntero · `+` `−` · `0` ajustar · `1` tamaño real · flechas o arrastrar para mover · doble clic ajusta |
| PDF | se abre en el panel de vista previa, con el visor del WebView |
| Archivos grandes | a partir de unos 400.000 caracteres y 5.000 líneas se editan por bloques (◀ ▶); Buscar salta entre bloques |

## Requisitos
- Windows 10/11 (WebView2 ya viene) o Linux con WebKitGTK. **No hace falta nada más para abrir el editor**: `lite-editor.exe` lleva dentro la ventana ([spkui](https://github.com/unoudos/spkui), enlazado como librería) y el puente LSP.
- Los compiladores/intérpretes de los lenguajes que quieras ejecutar (Go, Rust, V, gcc, Python…) en el `PATH`. Para `.js`/`.ts`, Bun (o Node) si lo tienes.
- Servidores LSP opcionales: `gopls`, `clangd`, `rust-analyzer`, `v-analyzer`, `pylsp` (`pipx inject python-lsp-server pyflakes pycodestyle`), `typescript-language-server`.
- Arduino (opcional): `arduino-cli` — menú **Arduino › Instalar arduino-cli**, o `instalar-arduino.cmd` / `instalar-arduino.sh`. No hace falta el Arduino IDE.

## Arduino
Botón **ARD** (o menú Arduino): cambia la estética y activa verificar (Ctrl+R) y subir (Ctrl+U) con `arduino-cli`, selector de placa y puerto con detección automática, buscar e instalar placas y librerías,
y URLs de ESP32, ESP8266 y RP2040. Los `.ino` tienen sintaxis propia. `arduino-cli` se busca en `%LOCALAPPDATA%\lite\bin`, en el `PATH` y, si no, en el Arduino IDE 2.

## Uso
**Windows:** compila el lanzador (lleva el editor incrustado) con
```
build_le\compila.cmd
```
que sincroniza los fuentes, compila `lite-editor.exe`, lo copia aquí y ejecuta `instalar.cmd` (copia a `C:\opt\lite-editor`).
Necesita el repositorio de [spkui](https://github.com/unoudos/spkui) en `..\spork\spkui` (ruta en `build_le/Cargo.toml`).
`lite-editor.reg` añade «Editar con lite-editor» al menú contextual (ajusta la ruta).
Los ajustes (fuente, tema…) se guardan en `%LOCALAPPDATA%\lite-editor\settings.db`.

**Linux:** compila e instala en `~/.local/bin` con
```sh
sh build_le/compila.sh
lite-editor [archivos]
```
Necesita Rust; GTK 3 y WebKitGTK 4.1 los instala el script si faltan. El LSP usa `lsp-bridge.py` (python3) y la consola es bash.

## Archivos
- `lite_editor.htv` — el editor entero (HTML + JS).
- `lite-editor-launcher.rs` — lanzador nativo que incrusta el editor y abre la ventana (spkui) con tus archivos.
- `instalar-arduino.cmd/.ps1/.sh` — instalan `arduino-cli` sin el Arduino IDE.
- `lsp-bridge.rs` / `lsp-bridge.py` — puente entre el editor y los servidores LSP (Windows / Linux).
- `build_le/` — proyecto Cargo del lanzador; `compila.cmd` lo construye.

MIT · Victor ([@uno_u_dos](https://github.com/unoudos))

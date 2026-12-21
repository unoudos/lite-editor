# lite-editor para IAs (lite-mcp)

`lite-mcp` es un servidor [MCP](https://modelcontextprotocol.io) (Model Context Protocol) por stdio. Permite que una IA vea y,
si tú lo permites, edite las pestañas abiertas en lite-editor. Sirve con cualquier cliente MCP (Claude, Cursor, VS Code, Zed,
Continue, Gemini CLI, `mcphost` con Ollama…).

```
IA ──stdio──> lite-mcp(.exe) ──WebSocket 127.0.0.1:47653──> lite-editor
```

## Activarlo
1. Compila con `build_le\compila.cmd` (también genera `lite-mcp.exe`) o a mano: `rustc -O lite-mcp.rs -o lite-mcp.exe` (sin dependencias).
2. En lite-editor: **Herramientas ▸ Conexión con IAs (lite-mcp)**. Por defecto está apagado.
3. Para que la IA pueda **modificar** el texto: **Herramientas ▸ IAs: permitir editar**. Para que pueda **ejecutar** el código de las pestañas: **Herramientas ▸ IAs: permitir ejecutar**. Ambos están apagados por defecto (solo lectura). Ojo: con las dos activas, la IA puede escribir código y ejecutarlo en tu PC.
4. Añade `lite-mcp.exe` a tu cliente MCP, por ejemplo:

```json
{ "mcpServers": { "lite-editor": { "command": "C:\\opt\\lite-editor\\lite-mcp.exe" } } }
```

Solo debe haber un `lite-mcp` en marcha a la vez (usa el puerto 47653; cámbialo con la variable `LITE_MCP_PORT` en el
servidor y en el editor `MCP.port`).

## Seguridad
- Solo escucha en `127.0.0.1`.
- Cada vez que arranca, `lite-mcp` crea un token aleatorio y lo guarda en `%LOCALAPPDATA%\lite-editor\mcp-token.txt`
  (Linux: `~/.local/share/lite-editor/mcp-token.txt`); el editor lo lee y lo manda al conectar. Sin token, se cierra la conexión.
- Ejecutar corre en tu PC con tus permisos, igual que F5; actívalo solo con IAs de confianza.
- Las ediciones no guardan en disco: la pestaña queda marcada como modificada y decides tú si guardar.

## Herramientas
| herramienta | qué hace |
|---|---|
| `list_tabs` | pestañas abiertas: índice, nombre, ruta, lenguaje, modificada, activa, nº de líneas |
| `get_text` | texto de una pestaña (`tab`, `from_line`, `to_line`; líneas desde 1) |
| `get_diagnostics` | errores y avisos (sintaxis, LSP y última ejecución) de una pestaña |
| `get_output` | últimos caracteres del panel de salida |
| `goto` | activa una pestaña y coloca el cursor (`line`, `col`) |
| `run` | ejecuta una pestaña (como F5) y devuelve la salida; `timeout_s` (por defecto 30, máx. 120). Requiere «permitir ejecutar» |
| `stop_run` | detiene el proceso lanzado con `run` |
| `replace_lines` | reemplaza `from_line..to_line` por `text` (`to_line = from_line-1` inserta; `text` vacío borra). Requiere «permitir editar» |

## Ollama y otros modelos locales
Ollama no es un cliente MCP por sí mismo: usa un cliente intermedio como `mcphost` o Open WebUI (con `mcpo`) apuntando a `lite-mcp.exe`.
El modelo debe soportar herramientas (tool calling).

## Panel de chat integrado (sin MCP)
La pestaña **IA** del panel inferior (o Herramientas ▸ Panel IA) es un chat dentro del propio editor, con las mismas herramientas.
- **Ollama (local):** `http://127.0.0.1:11434`; elige modelo en la lista (necesita soporte de herramientas).
- **Claude (API):** pide tu clave de API; solo se guarda si marcas «recordar» (en `settings.db`, en texto plano).
- Casillas **editar** y **ejecutar**: los mismos permisos que en el menú.

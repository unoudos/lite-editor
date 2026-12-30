#![windows_subsystem = "windows"]
// lite-editor.exe — abre el editor en su propia ventana (spkui enlazado como librería): un solo exe, sin spork.exe ni spkui.dll.
// Archivos a abrir ("Abrir con", doble clic, línea de comandos): se pasan a la página en window.__spkui_args y en open.txt.
use std::path::PathBuf;

#[cfg(windows)]
#[link(name = "user32")]
extern "system" { fn MessageBoxW(h: usize, t: *const u16, c: *const u16, f: u32) -> i32; }
#[cfg(windows)]
fn msg(t: &str) {
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, w(t).as_ptr(), w("lite-editor").as_ptr(), 0x10); }
}
#[cfg(not(windows))]
fn msg(t: &str) { eprintln!("lite-editor: {t}"); }

// El editor va incrustado en el exe.
static HTV: &[u8] = include_bytes!("lite_editor.htv");
static ICO: &[u8] = include_bytes!("icon.ico");
// puente LSP: el editor lo usa para hablar con gopls, clangd, rust-analyzer… (.exe en Windows, Python en Linux)
#[cfg(windows)]
static BRIDGE: (&str, &[u8]) = ("lsp-bridge.exe", include_bytes!("lsp-bridge.exe"));
#[cfg(not(windows))]
static BRIDGE: (&str, &[u8]) = ("lsp-bridge.py", include_bytes!("lsp-bridge.py"));

/// Carpeta de datos: %LOCALAPPDATA% en Windows; ~/.local/share (o XDG_DATA_HOME) en Linux.
fn datos() -> PathBuf {
    let var = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty()).map(PathBuf::from);
    var("LOCALAPPDATA").or_else(|| var("XDG_DATA_HOME")).or_else(|| var("HOME").map(|h| h.join(".local/share"))).unwrap_or_else(std::env::temp_dir)
}

fn put(p: &PathBuf, data: &[u8]) {
    if std::fs::read(p).map(|b| b != data).unwrap_or(true) {
        let _ = std::fs::write(p, data);
    }
}

fn main() {
    // Carpeta donde se extrae el editor (procOpen solo ejecuta archivos de la carpeta de la app).
    let base = datos().join("lite-editor");
    let _ = std::fs::create_dir_all(&base);
    let htv = base.join("lite_editor.htv");
    if std::fs::read(&htv).map(|b| b != HTV).unwrap_or(true) {
        if let Err(e) = std::fs::write(&htv, HTV) { msg(&format!("No se pudo preparar el editor: {e}")); return; }
    }
    put(&base.join(BRIDGE.0), BRIDGE.1);
    put(&base.join("icon.ico"), ICO);

    // Archivos a abrir: también por fichero (open.txt), como siempre.
    let abiertos: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('@')).collect();
    let _ = std::fs::write(base.join("open.txt"), abiertos.join("\n"));

    // Lo que antes inyectaba spork.exe: [htv, @dir=carpeta, archivos…]. Sin archivos, un marcador que el editor ignora.
    let mut args: Vec<String> = vec![htv.display().to_string(), format!("@dir={}", base.display())];
    let extra: Vec<String> = std::env::args().skip(1).collect();
    if extra.is_empty() { args.push("@lite".into()); } else { args.extend(extra); }
    let o = spkui::Options {
        title: "lite-editor".into(),
        width: 1200,
        height: 780,
        min_size: Some((640, 400)),
        icon: Some(base.join("icon.ico")),
        base_dir: Some(base.clone()),
        args,
        ..Default::default()
    };
    let html = String::from_utf8_lossy(HTV).to_string();
    // al soltar archivos, spkui manda sus rutas a la página (window.__spkuiDrop); solo Windows
    std::env::set_var("SPKUI_DROP_PATHS", "1");
    // Sin aceleración gráfica (xrdp) Mesa llena la consola de avisos «libEGL warning»; los programas de Run heredan esto
    #[cfg(target_os = "linux")]
    if std::env::var_os("EGL_LOG_LEVEL").is_none() { std::env::set_var("EGL_LOG_LEVEL", "fatal"); }
    if let Err(e) = spkui::run_html(&html, &o) {
        msg(&format!("No se pudo abrir la ventana: {e:?}\n(hace falta WebView2 en Windows o WebKitGTK en Linux)"));
    }
}

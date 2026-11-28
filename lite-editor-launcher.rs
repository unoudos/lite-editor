#![windows_subsystem = "windows"]
// lite-editor.exe — lanzador: abre vspk con lite_editor.htv y los archivos recibidos ("Abrir con", doble clic, línea de comandos).
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[link(name = "user32")]
extern "system" { fn MessageBoxW(h: usize, t: *const u16, c: *const u16, f: u32) -> i32; }
fn msg(t: &str) {
    let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    unsafe { MessageBoxW(0, w(t).as_ptr(), w("lite-editor").as_ptr(), 0x10); }
}
fn first(c: Vec<PathBuf>) -> Option<PathBuf> { c.into_iter().find(|p| p.is_file()) }

// El editor va incrustado en el exe: ya no se busca lite_editor.htv.
static HTV: &[u8] = include_bytes!("lite_editor.htv");
static ICO: &[u8] = include_bytes!("icon.ico");
static BRIDGE: &[u8] = include_bytes!("lsp-bridge.exe");   // puente LSP: el editor lo usa para hablar con gopls, clangd, rust-analyzer…   // vspk usa icon.ico junto al .htv como icono de la ventana

fn main() {
    let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default();
    let env_vspk = std::env::var("VSPK_EXE").map(PathBuf::from).unwrap_or_default();
    // vspk como librería: spork.exe con vspk.dll al lado abre el .htv en su proceso (`spork archivo.htv [archivos…]`), sin vspk.exe.
    // VSPK_EXE manda si está definida; VSPK_NO_DLL=1 fuerza el vspk.exe de siempre.
    let con_dll = |d: PathBuf| -> Option<PathBuf> { let s = d.join("spork.exe"); if s.is_file() && d.join("vspk.dll").is_file() { Some(s) } else { None } };
    let spork_dll = if std::env::var_os("VSPK_NO_DLL").is_some() || env_vspk.is_file() { None } else {
        std::env::var("SPORK_DIR").ok().and_then(|d| con_dll(PathBuf::from(d)))
            .or_else(|| con_dll(PathBuf::from(r"C:\spork")))
            .or_else(|| con_dll(dir.clone()))
    };
    let vspk = spork_dll.or_else(|| first(vec![
        env_vspk,
        PathBuf::from(r"C:\spork\vspk.exe"),
        dir.join("vspk.exe"),
        PathBuf::from(r"C:\00\spork\vspk\spkgui\target\release\vspk.exe"),
    ]));
    let Some(vspk) = vspk else {
        msg("No encuentro spork.exe + vspk.dll ni vspk.exe en C:\\spork\\ (ni en VSPK_EXE ni junto a lite-editor.exe).");
        return;
    };
    // Extrae el editor a una carpeta fija (procOpen solo ejecuta archivos de la carpeta del .htv).
    let base = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir()).join("lite-editor");
    let _ = std::fs::create_dir_all(&base);
    let htv = base.join("lite_editor.htv");
    if std::fs::read(&htv).map(|b| b != HTV).unwrap_or(true) {
        if let Err(e) = std::fs::write(&htv, HTV) { msg(&format!("No se pudo preparar el editor: {e}")); return; }
    }
    // Archivos a abrir: también por fichero, porque vspk no siempre entrega los argumentos (__vspk_args).
    let abiertos: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with('@')).collect();
    let _ = std::fs::write(base.join("open.txt"), abiertos.join("\n"));
    let br = base.join("lsp-bridge.exe");
    if std::fs::read(&br).map(|b| b != BRIDGE).unwrap_or(true) { let _ = std::fs::write(&br, BRIDGE); }
    let ico = base.join("icon.ico");
    if std::fs::read(&ico).map(|b| b != ICO).unwrap_or(true) { let _ = std::fs::write(&ico, ICO); }
    let mut c = Command::new(&vspk);
    let mut extra: Vec<String> = std::env::args().skip(1).collect();
    // Marcador con la carpeta del editor: vspk no escapa args[0] (pierde las «\») y solo inyecta __vspk_args si hay argumentos.
    // vspk solo inyecta __vspk_args si hay algún argumento; sin archivos pasamos un marcador (el editor ignora los que empiezan por «@»).
    if extra.is_empty() { extra.push("@lite".into()); }
    let _ = std::fs::write(base.join("launcher.cmdline.txt"), format!("{}\n{}\n{:?}\n", vspk.display(), htv.display(), extra));
    c.arg(&htv).args(&extra).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .creation_flags(0x0800_0000 | 0x0000_0008);
    match c.spawn() {
        Err(e) => msg(&format!("No se pudo lanzar vspk:\n{}\n{e}", vspk.display())),
        Ok(mut ch) => {
            std::thread::sleep(std::time::Duration::from_millis(2500));
            if let Ok(Some(st)) = ch.try_wait() { if !st.success() {
                msg(&format!("vspk se cerró al arrancar ({st}).\n{}", vspk.display())); }
            }
        }
    }
}

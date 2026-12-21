// lite-mcp: servidor MCP (Model Context Protocol, JSON-RPC por stdio) para que una IA use lite-editor.
//
//   IA (Claude, Cursor, mcphost…) --stdio--> lite-mcp --WebSocket 127.0.0.1:47653--> lite-editor (menú Herramientas ▸ Conexión con IAs)
//
// Sin dependencias (solo std): compílalo con  rustc -O lite-mcp.rs -o lite-mcp.exe
// Seguridad: escucha solo en 127.0.0.1; el editor se identifica con un token aleatorio que lite-mcp escribe en
//   %LOCALAPPDATA%\lite-editor\mcp-token.txt  (Linux: ~/.local/share/lite-editor/mcp-token.txt).
// Puerto: variable de entorno LITE_MCP_PORT (por defecto 47653).
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

// ───────────────────────── JSON mínimo ─────────────────────────
#[derive(Clone, Debug)]
enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }

impl J {
    fn get(&self, k: &str) -> Option<&J> {
        if let J::Obj(v) = self { v.iter().find(|(a, _)| a == k).map(|(_, b)| b) } else { None }
    }
    fn s(&self) -> Option<&str> { if let J::Str(s) = self { Some(s) } else { None } }
    fn ser(&self, o: &mut String) {
        match self {
            J::Null => o.push_str("null"),
            J::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            J::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 { o.push_str(&format!("{}", *n as i64)) } else { o.push_str(&format!("{}", n)) }
            }
            J::Str(s) => esc(s, o),
            J::Arr(v) => { o.push('['); for (i, x) in v.iter().enumerate() { if i > 0 { o.push(',') } x.ser(o) } o.push(']') }
            J::Obj(v) => {
                o.push('{');
                for (i, (k, x)) in v.iter().enumerate() { if i > 0 { o.push(',') } esc(k, o); o.push(':'); x.ser(o) }
                o.push('}')
            }
        }
    }
    fn to_s(&self) -> String { let mut o = String::new(); self.ser(&mut o); o }
}

fn esc(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

fn obj(v: Vec<(&str, J)>) -> J { J::Obj(v.into_iter().map(|(k, x)| (k.to_string(), x)).collect()) }
fn st(s: &str) -> J { J::Str(s.to_string()) }

struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') { self.i += 1 } }
    fn val(&mut self, depth: u32) -> Option<J> {
        if depth > 64 { return None }
        self.ws();
        match *self.b.get(self.i)? {
            b'{' => {
                self.i += 1; let mut v = Vec::new(); self.ws();
                if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Some(J::Obj(v)) }
                loop {
                    self.ws(); let k = self.string()?; self.ws();
                    if self.b.get(self.i) != Some(&b':') { return None } self.i += 1;
                    let x = self.val(depth + 1)?; v.push((k, x)); self.ws();
                    match self.b.get(self.i)? { b',' => self.i += 1, b'}' => { self.i += 1; return Some(J::Obj(v)) } _ => return None }
                }
            }
            b'[' => {
                self.i += 1; let mut v = Vec::new(); self.ws();
                if self.b.get(self.i) == Some(&b']') { self.i += 1; return Some(J::Arr(v)) }
                loop {
                    let x = self.val(depth + 1)?; v.push(x); self.ws();
                    match self.b.get(self.i)? { b',' => self.i += 1, b']' => { self.i += 1; return Some(J::Arr(v)) } _ => return None }
                }
            }
            b'"' => Some(J::Str(self.string()?)),
            b't' if self.b[self.i..].starts_with(b"true") => { self.i += 4; Some(J::Bool(true)) }
            b'f' if self.b[self.i..].starts_with(b"false") => { self.i += 5; Some(J::Bool(false)) }
            b'n' if self.b[self.i..].starts_with(b"null") => { self.i += 4; Some(J::Null) }
            _ => {
                let a = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1 }
                std::str::from_utf8(&self.b[a..self.i]).ok()?.parse::<f64>().ok().map(J::Num)
            }
        }
    }
    fn hex4(&mut self) -> Option<u32> {
        let h = std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?;
        self.i += 4; u32::from_str_radix(h, 16).ok()
    }
    fn string(&mut self) -> Option<String> {
        if self.b.get(self.i) != Some(&b'"') { return None } self.i += 1;
        let mut o: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i)?; self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&o).into_owned()),
                b'\\' => {
                    let e = *self.b.get(self.i)?; self.i += 1;
                    match e {
                        b'n' => o.push(b'\n'), b't' => o.push(b'\t'), b'r' => o.push(b'\r'),
                        b'b' => o.push(8), b'f' => o.push(12),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) && self.b.get(self.i) == Some(&b'\\') && self.b.get(self.i + 1) == Some(&b'u') {
                                self.i += 2; let lo = self.hex4()?;
                                cp = 0x10000 + ((cp - 0xD800) << 10) + (lo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                            let mut t = [0u8; 4]; o.extend_from_slice(ch.encode_utf8(&mut t).as_bytes());
                        }
                        x => o.push(x),
                    }
                }
                x => o.push(x),
            }
        }
    }
}
fn parse(s: &str) -> Option<J> { let mut p = P { b: s.as_bytes(), i: 0 }; let v = p.val(0)?; p.ws(); if p.i == p.b.len() { Some(v) } else { None } }

// ───────────────────────── SHA-1 y base64 (para el handshake WebSocket) ─────────────────────────
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut m = data.to_vec(); let bl = (data.len() as u64) * 8;
    m.push(0x80); while m.len() % 64 != 56 { m.push(0) } m.extend_from_slice(&bl.to_be_bytes());
    for ch in m.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 { w[i] = u32::from_be_bytes([ch[4 * i], ch[4 * i + 1], ch[4 * i + 2], ch[4 * i + 3]]) }
        for i in 16..80 { w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1) }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i { 0..=19 => ((b & c) | (!b & d), 0x5A827999), 20..=39 => (b ^ c ^ d, 0x6ED9EBA1), 40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC), _ => (b ^ c ^ d, 0xCA62C1D6) };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[i]);
            e = d; d = c; c = b.rotate_left(30); b = a; a = t;
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b); h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d); h[4] = h[4].wrapping_add(e);
    }
    let mut o = [0u8; 20]; for i in 0..5 { o[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes()) } o
}
fn b64(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char); o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        o.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    o
}

// ───────────────────────── WebSocket (servidor, solo texto) ─────────────────────────
fn ws_send(s: &mut TcpStream, msg: &str) -> std::io::Result<()> {
    let p = msg.as_bytes(); let mut f = vec![0x81u8];
    if p.len() < 126 { f.push(p.len() as u8) } else if p.len() < 65536 { f.push(126); f.extend_from_slice(&(p.len() as u16).to_be_bytes()) } else { f.push(127); f.extend_from_slice(&(p.len() as u64).to_be_bytes()) }
    f.extend_from_slice(p); s.write_all(&f)?; s.flush()
}
fn ws_ctl(s: &mut TcpStream, op: u8, payload: &[u8]) { let mut f = vec![0x80 | op, payload.len().min(125) as u8]; f.extend_from_slice(&payload[..payload.len().min(125)]); let _ = s.write_all(&f); }

// Lee un mensaje de texto completo (une fragmentos, responde a ping). None = cerrado o error.
fn ws_read(r: &mut TcpStream, w: &Mutex<TcpStream>) -> Option<String> {
    let mut msg: Vec<u8> = Vec::new();
    loop {
        let mut h = [0u8; 2]; r.read_exact(&mut h).ok()?;
        let fin = h[0] & 0x80 != 0; let op = h[0] & 0x0F; let masked = h[1] & 0x80 != 0;
        let mut len = (h[1] & 0x7F) as u64;
        if len == 126 { let mut b = [0u8; 2]; r.read_exact(&mut b).ok()?; len = u16::from_be_bytes(b) as u64 }
        else if len == 127 { let mut b = [0u8; 8]; r.read_exact(&mut b).ok()?; len = u64::from_be_bytes(b) }
        if len > 32 * 1024 * 1024 || !masked { return None }   // el navegador siempre enmascara; mensajes enormes: fuera
        let mut mk = [0u8; 4]; r.read_exact(&mut mk).ok()?;
        let mut p = vec![0u8; len as usize]; r.read_exact(&mut p).ok()?;
        for (i, b) in p.iter_mut().enumerate() { *b ^= mk[i % 4] }
        match op {
            8 => return None,
            9 => { let mut g = w.lock().ok()?; ws_ctl(&mut g, 0xA, &p); }
            0xA => {}
            0 | 1 => { msg.extend_from_slice(&p); if fin { return Some(String::from_utf8_lossy(&msg).into_owned()) } }
            _ => {}
        }
    }
}

// ───────────────────────── estado compartido ─────────────────────────
struct Shared {
    ed: Mutex<Option<(u64, Arc<Mutex<TcpStream>>)>>,      // editor conectado (id de conexión, escritor)
    pend: Mutex<HashMap<u64, mpsc::Sender<J>>>,           // peticiones esperando respuesta del editor
    next: AtomicU64,
    token: String,
    out: Mutex<()>,                                       // un solo escritor en stdout
    bound: AtomicBool,                                    // true: este proceso tiene el puerto; false: reenvía al que lo tiene
    port: u16,
}

fn say(sh: &Shared, v: &J) { let _g = sh.out.lock().unwrap(); let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{}", v.to_s()); let _ = o.flush(); }

fn rand_hex() -> String {
    let rs = RandomState::new(); let mut s = String::new();
    for i in 0..4u32 { let mut h = rs.build_hasher(); h.write_u32(i); h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)); s.push_str(&format!("{:016x}", h.finish())) }
    s
}

fn token_path() -> std::path::PathBuf {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let base = if let Some(la) = var("LOCALAPPDATA") { std::path::PathBuf::from(la) }
    else { std::path::PathBuf::from(var("HOME").unwrap_or_else(|| ".".into())).join(".local/share") };
    base.join("lite-editor").join("mcp-token.txt")
}

fn ws_conn(mut s: TcpStream, sh: Arc<Shared>) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    // cabeceras HTTP
    let mut buf: Vec<u8> = Vec::new(); let mut b = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        let max = if buf.starts_with(b"PROXY ") { 32 * 1024 * 1024 } else { 16384 };
        if s.read_exact(&mut b).is_err() || buf.len() > max { return }
        buf.push(b[0])
    }
    let head = String::from_utf8_lossy(&buf).to_string();
    if let Some(rest) = head.strip_prefix("PROXY ") { proxy_conn(s, rest, &sh); return }
    let key = head.lines().find_map(|l| { let (k, v) = l.split_once(':')?; if k.trim().eq_ignore_ascii_case("sec-websocket-key") { Some(v.trim().to_string()) } else { None } });
    let Some(key) = key else { let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n"); return };
    let acc = b64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()));
    if s.write_all(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {acc}\r\n\r\n").as_bytes()).is_err() { return }
    let Ok(wc) = s.try_clone() else { return };
    let w = Arc::new(Mutex::new(wc));
    // el primer mensaje debe ser {"hello": token} (10 s)
    let Some(first) = ws_read(&mut s, &w) else { return };
    let ok = parse(&first).and_then(|j| j.get("hello").and_then(|t| t.s().map(|t| t == sh.token))).unwrap_or(false);
    if !ok { ws_ctl(&mut w.lock().unwrap(), 8, &[]); return }
    let _ = s.set_read_timeout(None);
    let cid = sh.next.fetch_add(1, Ordering::SeqCst);
    { let mut g = sh.ed.lock().unwrap(); if let Some((_, old)) = g.take() { ws_ctl(&mut old.lock().unwrap(), 8, &[]); } *g = Some((cid, w.clone())); }
    let _ = ws_send(&mut w.lock().unwrap(), "{\"hello\":\"ok\"}");
    while let Some(m) = ws_read(&mut s, &w) {
        let Some(j) = parse(&m) else { continue };
        if let Some(J::Num(id)) = j.get("id") { if let Some(tx) = sh.pend.lock().unwrap().remove(&(*id as u64)) { let _ = tx.send(j.clone()); } }
    }
    let mut g = sh.ed.lock().unwrap(); if matches!(&*g, Some((c, _)) if *c == cid) { *g = None }
}

// ───────────────────────── MCP ─────────────────────────
const TOOLS: &str = r#"[
{"name":"read_messages","description":"Lee (y vacía) los mensajes que el usuario ha escrito en el panel IA de lite-editor con el proveedor «Chat externo (MCP)». wait_s: segundos a esperar si no hay ninguno (máximo 25). Responde con say.","inputSchema":{"type":"object","properties":{"wait_s":{"type":"integer"}}}},
{"name":"say","description":"Escribe un mensaje en el chat del panel IA de lite-editor para que lo lea el usuario.","inputSchema":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}},
{"name":"list_tabs","description":"Lista las pestañas abiertas en lite-editor (índice, nombre, ruta, lenguaje, si tiene cambios sin guardar, cuál está activa y su número de líneas).","inputSchema":{"type":"object","properties":{}}},
{"name":"get_text","description":"Devuelve el texto de una pestaña (por defecto la activa), opcionalmente solo un rango de líneas (numeradas desde 1, ambas incluidas).","inputSchema":{"type":"object","properties":{"tab":{"type":"integer","description":"índice de pestaña (por defecto la activa)"},"from_line":{"type":"integer"},"to_line":{"type":"integer"}}}},
{"name":"get_diagnostics","description":"Errores y avisos actuales de una pestaña (comprobación de sintaxis, LSP o salida de la última ejecución).","inputSchema":{"type":"object","properties":{"tab":{"type":"integer"}}}},
{"name":"get_output","description":"Últimos caracteres del panel de salida (compilación y ejecución).","inputSchema":{"type":"object","properties":{"max_chars":{"type":"integer","description":"por defecto 20000"}}}},
{"name":"goto","description":"Activa una pestaña y coloca el cursor en una línea (y columna) dadas.","inputSchema":{"type":"object","properties":{"tab":{"type":"integer"},"line":{"type":"integer"},"col":{"type":"integer"}},"required":["line"]}},
{"name":"run","description":"Ejecuta una pestaña (como F5) y devuelve la salida. Espera hasta timeout_s segundos (por defecto 30, máximo 120); si el programa sigue en marcha lo indica y puede pararse con stop_run. Solo funciona si el usuario ha activado «IAs: permitir ejecutar» en lite-editor.","inputSchema":{"type":"object","properties":{"tab":{"type":"integer"},"timeout_s":{"type":"integer"}}}},
{"name":"stop_run","description":"Detiene el proceso lanzado con run. Requiere «IAs: permitir ejecutar».","inputSchema":{"type":"object","properties":{}}},
{"name":"replace_lines","description":"Reemplaza las líneas from_line..to_line (incluidas) por text. Con to_line = from_line-1 inserta antes de from_line; con text vacío borra ese rango. Solo funciona si el usuario ha activado «IAs: permitir editar» en lite-editor. No guarda en disco: la pestaña queda marcada como modificada.","inputSchema":{"type":"object","properties":{"tab":{"type":"integer"},"from_line":{"type":"integer"},"to_line":{"type":"integer"},"text":{"type":"string"}},"required":["from_line","to_line","text"]}}
]"#;

// Intenta quedarse con el puerto. Si lo consigue, publica el token y atiende al editor y a los otros lite-mcp.
fn try_listen(sh: &Arc<Shared>) -> bool {
    static LOCK: Mutex<()> = Mutex::new(());
    let _g = LOCK.lock().unwrap();
    if sh.bound.load(Ordering::SeqCst) { return true }
    let Ok(l) = TcpListener::bind(("127.0.0.1", sh.port)) else { return false };
    let tp = token_path();
    if let Some(d) = tp.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(&tp, &sh.token);
    sh.bound.store(true, Ordering::SeqCst);
    let s2 = sh.clone();
    std::thread::spawn(move || { for c in l.incoming().flatten() { let s3 = s2.clone(); std::thread::spawn(move || ws_conn(c, s3)); } });
    true
}

// Lado principal: petición de otro lite-mcp ("<token>\r\n<json>\r\n\r\n"); responde con una línea JSON y cierra.
fn proxy_conn(mut s: TcpStream, rest: &str, sh: &Arc<Shared>) {
    let mut lines = rest.lines();
    if lines.next() != Some(sh.token.as_str()) { return }
    let Some(j) = lines.next().and_then(parse) else { return };
    let name = j.get("tool").and_then(|x| x.s()).unwrap_or("").to_string();
    let args = j.get("args").cloned().unwrap_or_else(|| obj(vec![]));
    let (err, text) = call(sh, &name, args);
    let r = obj(vec![("err", J::Bool(err)), ("text", J::Str(text))]).to_s();
    let _ = writeln!(s, "{r}");
}

// Lado secundario: reenvía la petición al lite-mcp que tiene el puerto. None = no se pudo.
fn forward(sh: &Shared, name: &str, args: &J) -> Option<(bool, String)> {
    let token = std::fs::read_to_string(token_path()).ok()?;
    let mut s = TcpStream::connect(("127.0.0.1", sh.port)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(160))).ok()?;
    let req = obj(vec![("tool", st(name)), ("args", args.clone())]).to_s();
    s.write_all(format!("PROXY {}\r\n{req}\r\n\r\n", token.trim()).as_bytes()).ok()?;
    let mut r = String::new(); s.read_to_string(&mut r).ok()?;
    let j = parse(r.trim())?;
    Some((matches!(j.get("err"), Some(J::Bool(true))), j.get("text").and_then(|x| x.s())?.to_string()))
}

fn editor(sh: &Shared) -> Option<Arc<Mutex<TcpStream>>> { sh.ed.lock().unwrap().as_ref().map(|(_, w)| w.clone()) }

fn call(sh: &Arc<Shared>, name: &str, args: J) -> (bool, String) {
    if !sh.bound.load(Ordering::SeqCst) {
        // si el principal se ha cerrado, este proceso toma el relevo
        if !try_listen(sh) {
            return forward(sh, name, &args).unwrap_or_else(|| (true, format!("el puerto {} está ocupado y quien lo tiene no responde: cierra los lite-mcp antiguos", sh.port)));
        }
    }
    // el editor reintenta cada 3 s: darle tiempo a conectar
    for _ in 0..50 { if editor(sh).is_some() { break } std::thread::sleep(Duration::from_millis(100)) }
    let Some(w) = editor(sh) else {
        return (true, "lite-editor no está conectado. Abre lite-editor y activa Herramientas ▸ Conexión con IAs.".into());
    };
    let id = sh.next.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = mpsc::channel(); sh.pend.lock().unwrap().insert(id, tx);
    let req = obj(vec![("id", J::Num(id as f64)), ("tool", st(name)), ("args", args)]).to_s();
    if ws_send(&mut w.lock().unwrap(), &req).is_err() { sh.pend.lock().unwrap().remove(&id); return (true, "se perdió la conexión con lite-editor".into()) }
    match rx.recv_timeout(Duration::from_secs(if name == "run" { 150 } else { 30 })) {
        Ok(r) => {
            if matches!(r.get("ok"), Some(J::Bool(true))) { (false, r.get("result").map(|x| x.to_s()).unwrap_or_else(|| "null".into())) }
            else { (true, r.get("error").and_then(|e| e.s()).unwrap_or("error desconocido").to_string()) }
        }
        Err(_) => { sh.pend.lock().unwrap().remove(&id); (true, "lite-editor no respondió a tiempo".into()) }
    }
}

fn handle(sh: &Arc<Shared>, m: J) {
    let method = m.get("method").and_then(|x| x.s()).unwrap_or("").to_string();
    let id = m.get("id").cloned();
    let Some(id) = id else { return };                        // notificaciones: sin respuesta
    let reply = |result: J| say(sh, &obj(vec![("jsonrpc", st("2.0")), ("id", id.clone()), ("result", result)]));
    match method.as_str() {
        "initialize" => {
            let pv = m.get("params").and_then(|p| p.get("protocolVersion")).and_then(|x| x.s()).unwrap_or("2024-11-05").to_string();
            reply(obj(vec![("protocolVersion", st(&pv)), ("capabilities", obj(vec![("tools", obj(vec![]))])), ("serverInfo", obj(vec![("name", st("lite-mcp")), ("version", st("0.1.0"))]))]));
        }
        "ping" => reply(obj(vec![])),
        "tools/list" => reply(obj(vec![("tools", parse(TOOLS).unwrap())])),
        "tools/call" => {
            let p = m.get("params").cloned().unwrap_or(J::Null);
            let name = p.get("name").and_then(|x| x.s()).unwrap_or("").to_string();
            let args = p.get("arguments").cloned().unwrap_or_else(|| obj(vec![]));
            let sh2 = sh.clone();
            std::thread::spawn(move || {
                let (err, text) = call(&sh2, &name, args);
                say(&sh2, &obj(vec![("jsonrpc", st("2.0")), ("id", id), ("result", obj(vec![
                    ("content", J::Arr(vec![obj(vec![("type", st("text")), ("text", J::Str(text))])])), ("isError", J::Bool(err))]))]));
            });
        }
        _ => say(sh, &obj(vec![("jsonrpc", st("2.0")), ("id", id), ("error", obj(vec![("code", J::Num(-32601.0)), ("message", st("método no soportado"))]))])),
    }
}

fn main() {
    let port: u16 = std::env::var("LITE_MCP_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(47653);
    let token = rand_hex();
    let sh = Arc::new(Shared { ed: Mutex::new(None), pend: Mutex::new(HashMap::new()), next: AtomicU64::new(1), token, out: Mutex::new(()), bound: AtomicBool::new(false), port });
    if !try_listen(&sh) { eprintln!("lite-mcp: 127.0.0.1:{port} ocupado; se reenviará al lite-mcp que lo tiene"); }
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(l) = line else { break };
        let l = l.trim(); if l.is_empty() { continue }
        if let Some(j) = parse(l) { handle(&sh, j) }
    }
}

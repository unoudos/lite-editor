// lsp-bridge: puente entre el editor (spkui procOpen: una línea = un mensaje JSON) y un servidor de lenguaje (LSP: cabeceras Content-Length).
// uso: lsp-bridge servidor [argumentos…]
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() { eprintln!("uso: lsp-bridge servidor [args]"); std::process::exit(2); }
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd");
        c.arg("/c").args(&args).creation_flags(0x0800_0000);
        c
    };
    #[cfg(not(windows))]
    let mut c = { let mut c = Command::new(&args[0]); c.args(&args[1..]); c };
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = match c.spawn() {
        Ok(ch) => ch,
        Err(e) => {
            let m = format!("{e}").replace('\\', "\\\\").replace('"', "'");
            println!("{{\"__bridge\":\"error\",\"msg\":\"{m}\"}}");
            std::process::exit(3);
        }
    };
    let mut cin = child.stdin.take().unwrap();
    let cout = child.stdout.take().unwrap();
    // editor → servidor: cada línea de nuestra stdin es un mensaje JSON
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(l) = line else { break };
            let l = l.trim();
            if l.is_empty() { continue }
            if cin.write_all(format!("Content-Length: {}\r\n\r\n", l.as_bytes().len()).as_bytes()).is_err() { break }
            if cin.write_all(l.as_bytes()).is_err() { break }
            if cin.flush().is_err() { break }
        }
        // el editor cerró: cerrar stdin del servidor y salir
        drop(cin);
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::process::exit(0);
    });
    // servidor → editor: quitar la cabecera y emitir el JSON en una sola línea
    let mut r = BufReader::new(cout);
    let out = std::io::stdout();
    loop {
        let mut len: usize = 0;
        let mut got = false;
        loop {
            let mut h = String::new();
            match r.read_line(&mut h) { Ok(0) | Err(_) => { finish(&mut child); return }, Ok(_) => {} }
            let t = h.trim();
            if t.is_empty() { if got { break } else { continue } }
            if let Some(v) = t.to_ascii_lowercase().strip_prefix("content-length:") { len = v.trim().parse().unwrap_or(0); got = true; }
        }
        let mut body = vec![0u8; len];
        if r.read_exact(&mut body).is_err() { finish(&mut child); return }
        for b in body.iter_mut() { if *b == b'\n' || *b == b'\r' { *b = b' ' } }   // en JSON válido los saltos de línea solo pueden ser espacio entre símbolos
        let mut o = out.lock();
        let _ = o.write_all(&body); let _ = o.write_all(b"\n"); let _ = o.flush();
    }
}

fn finish(child: &mut std::process::Child) {
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
    println!("{{\"__bridge\":\"exit\",\"code\":{code}}}");
    let _ = std::io::stdout().flush();
}

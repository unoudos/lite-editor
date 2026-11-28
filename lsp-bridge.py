#!/usr/bin/env python3
# lsp-bridge (Linux/macOS): puente entre el editor (una línea = un mensaje JSON) y un servidor LSP (cabeceras Content-Length).
# uso: lsp-bridge.py servidor [argumentos…]   (equivalente a lsp-bridge.exe)
import sys, subprocess, threading, json, os, shutil
args = sys.argv[1:]
if not args:
    sys.stderr.write("uso: lsp-bridge.py servidor [args]\n"); sys.exit(2)
def emit(o):
    sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
exe = shutil.which(args[0])
if not exe:
    emit({"__bridge": "error", "msg": "no se encuentra «%s» en el PATH" % args[0]}); sys.exit(3)
try:
    p = subprocess.Popen([exe] + args[1:], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
except Exception as e:
    emit({"__bridge": "error", "msg": str(e).replace('"', "'")}); sys.exit(3)
def pump_in():
    try:
        for line in sys.stdin.buffer:
            l = line.strip()
            if not l: continue
            p.stdin.write(b"Content-Length: %d\r\n\r\n" % len(l) + l); p.stdin.flush()
    except Exception:
        pass
    try: p.stdin.close()
    except Exception: pass
    threading.Timer(0.3, lambda: os._exit(0)).start()
threading.Thread(target=pump_in, daemon=True).start()
r = p.stdout
while True:
    n = None
    while True:
        h = r.readline()
        if not h:
            p.wait(); emit({"__bridge": "exit", "code": p.returncode if p.returncode is not None else -1}); sys.exit(0)
        t = h.strip()
        if not t:
            if n is not None: break
            continue
        if t.lower().startswith(b"content-length:"): n = int(t.split(b":", 1)[1])
    body = r.read(n)
    if len(body) < n:
        p.wait(); emit({"__bridge": "exit", "code": p.returncode if p.returncode is not None else -1}); sys.exit(0)
    sys.stdout.buffer.write(body.replace(b"\n", b" ").replace(b"\r", b" ") + b"\n"); sys.stdout.buffer.flush()

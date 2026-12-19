#!/usr/bin/env python3
"""LenaOS Userspace, slice 1 host shim.

Hurd-style LenaOS on Linux: session supervisor spawns server
subprocesses (files, settings, todo), each on its own Unix socket,
line-delimited JSON IPC, capability token checked on every request.
Desktop shell + real LenaOS HTML apps served on localhost.

Policy (grant rules, restart limits) mirrors supervisor/src/lib.rt
exactly; when the Rattle supervisor is built, this mirror is replaced
by calls into it. Stdlib only. Binds localhost; no outbound calls.

Usage:
  lenaos_user.py [--port 8765] [--home DIR] [--system DIR]
  lenaos_user.py --server files|settings|todo --socket PATH --home DIR
"""
import argparse, json, os, secrets, socket, subprocess, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlparse

MAX_RESTARTS, RESTART_WINDOW = 5, 60  # mirrors lib.rt
NEVER_GRANTABLE = {"system_files", "other_app_folder"}

# ---- policy mirror of supervisor/src/lib.rt -------------------------

def grant_allowed(kind, scope, user_consented):
    if scope in NEVER_GRANTABLE:
        return kind == "system"
    if scope == "collection":
        return bool(user_consented) or kind == "system"
    return scope in {"own_folder", "settings", "todo", "inference"}

class Supervisor:
    """Session supervisor: owns capability table + server lifecycle."""
    def __init__(self, home, system):
        self.home, self.system = Path(home), Path(system)
        self.caps = {}          # token -> {principal, kind, server, scope}
        self.servers = {}       # name -> {proc, socket, restarts, window}
        self.lock = threading.Lock()

    def grant(self, principal, kind, server, scope, user_consented=False):
        if not grant_allowed(kind, scope, user_consented):
            return None
        token = secrets.token_hex(16)
        with self.lock:
            self.caps[token] = dict(principal=principal, kind=kind,
                                    server=server, scope=scope)
        return token

    def revoke_principal(self, principal):
        with self.lock:
            self.caps = {t: c for t, c in self.caps.items()
                         if c["principal"] != principal}

    def check(self, token, server):
        c = self.caps.get(token or "")
        return c if c and c["server"] == server else None

    def start_server(self, name):
        sock = self.home / "run" / f"{name}.sock"
        sock.parent.mkdir(parents=True, exist_ok=True)
        if sock.exists():
            sock.unlink()
        proc = subprocess.Popen(
            [sys.executable, __file__, "--server", name,
             "--socket", str(sock), "--home", str(self.home)],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        st = self.servers.setdefault(name, dict(restarts=0, window=0.0))
        st.update(proc=proc, socket=str(sock))
        for _ in range(100):
            if sock.exists():
                return True
            time.sleep(0.02)
        return False

    def ensure_server(self, name):
        """Restart a crashed server, with the lib.rt crash-loop limit."""
        st = self.servers.get(name)
        if st and st["proc"].poll() is None:
            return True
        now = time.time()
        if st is None or now - st["window"] > RESTART_WINDOW:
            restarts, window = 0, now
        else:
            restarts, window = st["restarts"] + 1, st["window"]
        if restarts > MAX_RESTARTS:
            return False  # given up; desktop survives, server stays down
        ok = self.start_server(name)
        self.servers[name].update(restarts=restarts, window=window)
        return ok

    def call(self, token, server, op, args):
        cap = self.check(token, server)
        if cap is None:
            return {"ok": False, "error": "no capability for this server"}
        if not self.ensure_server(server):
            return {"ok": False, "error": f"{server} server is down (crash loop)"}
        req = json.dumps({"op": op, "args": args, "cap": cap}) + "\n"
        try:
            with socket.socket(socket.AF_UNIX) as s:
                s.settimeout(5)
                s.connect(self.servers[server]["socket"])
                s.sendall(req.encode())
                data = b""
                while not data.endswith(b"\n"):
                    chunk = s.recv(65536)
                    if not chunk:
                        break
                    data += chunk
            return json.loads(data or b'{"ok":false,"error":"empty reply"}')
        except OSError as e:
            return {"ok": False, "error": f"ipc: {e}"}

# ---- servers (each runs as its own subprocess) ----------------------

def serve(name, sock_path, home):
    home = Path(home)
    handlers = {"files": files_op, "settings": settings_op, "todo": todo_op}
    if os.path.exists(sock_path):
        os.unlink(sock_path)
    srv = socket.socket(socket.AF_UNIX)
    srv.bind(sock_path)
    srv.listen(16)
    while True:
        conn, _ = srv.accept()
        with conn:
            data = b""
            while not data.endswith(b"\n"):
                chunk = conn.recv(65536)
                if not chunk:
                    break
                data += chunk
            try:
                req = json.loads(data)
                reply = handlers[name](home, req["cap"], req["op"], req["args"])
            except Exception as e:  # a bad request must not kill the server
                reply = {"ok": False, "error": str(e)}
            conn.sendall((json.dumps(reply) + "\n").encode())

def _sandbox(home, cap):
    """The folder this capability may touch. App = own folder only."""
    if cap["kind"] == "system":
        return home
    return home / "apps" / cap["principal"]

def files_op(home, cap, op, args):
    base = _sandbox(home, cap).resolve()
    base.mkdir(parents=True, exist_ok=True)
    target = (base / args.get("path", "")).resolve()
    if base != target and base not in target.parents:
        return {"ok": False, "error": "outside your folder"}
    if op == "list":
        return {"ok": True, "entries": sorted(p.name for p in target.iterdir())} \
            if target.is_dir() else {"ok": False, "error": "not a folder"}
    if op == "read":
        return {"ok": True, "text": target.read_text()} if target.is_file() \
            else {"ok": False, "error": "no such file"}
    if op == "write":
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(args.get("text", ""))
        return {"ok": True}
    return {"ok": False, "error": f"unknown op {op}"}

def settings_op(home, cap, op, args):
    path = home / "settings.json"
    data = json.loads(path.read_text()) if path.exists() else \
        {"locale": "en-GB", "gguf_autoload": False, "listen": "off"}
    if op == "get":
        return {"ok": True, "settings": data}
    if op == "set":
        if cap["kind"] != "system":
            return {"ok": False, "error": "only the desktop changes settings"}
        data.update(args.get("settings", {}))
        path.write_text(json.dumps(data, indent=1))
        return {"ok": True, "settings": data}
    return {"ok": False, "error": f"unknown op {op}"}

def todo_op(home, cap, op, args):
    path = home / "TODO.txt"
    items = path.read_text().splitlines() if path.exists() else []
    if op == "list_todo":
        return {"ok": True, "items": items}
    if op == "add_todo":
        items.append(args["item"])
    elif op == "remove_todo":
        items = [i for i in items if args["item"] not in i]
    else:
        return {"ok": False, "error": f"unknown op {op}"}
    path.write_text("\n".join(items) + ("\n" if items else ""))
    return {"ok": True, "items": items}

# ---- desktop shell ---------------------------------------------------

DESKTOP = """<!DOCTYPE html><html><head><meta charset=utf-8>
<title>LenaOS</title><style>
body{margin:0;font-family:system-ui;background:linear-gradient(160deg,#0d3b4c,#17708c);height:100vh;overflow:hidden}
#dock{position:fixed;left:50%;transform:translateX(-50%);bottom:14px;background:rgba(10,30,40,.75);
border-radius:16px;padding:8px 12px;display:flex;gap:10px}
#dock button{font-size:15px;padding:8px 12px;border:0;border-radius:10px;background:#e8f4f8;cursor:pointer}
.win{position:absolute;background:#fff;border-radius:12px;box-shadow:0 12px 40px #0008;overflow:hidden}
.win header{background:#0d3b4c;color:#fff;padding:7px 12px;cursor:move;display:flex;justify-content:space-between}
.win iframe{border:0;width:760px;height:520px;display:block}
#bar{position:fixed;top:0;left:0;right:0;color:#fff;padding:8px 16px;display:flex;justify-content:space-between}
</style></head><body>
<div id=bar><b>LenaOS</b><span id=clock></span></div><div id=desk></div>
<nav id=dock></nav><script>
const APPS=__APPS__;
setInterval(()=>clock.textContent=new Date().toLocaleTimeString(),500);
for(const a of APPS){const b=document.createElement('button');b.textContent=a;
 b.onclick=()=>openApp(a);dock.append(b);}
let z=1;
function openApp(a){const w=document.createElement('section');w.className='win';
 w.style.left=(60+Math.random()*160)+'px';w.style.top=(60+Math.random()*80)+'px';w.style.zIndex=++z;
 w.innerHTML=`<header><span>${a}</span><button>✕</button></header><iframe src="/apps/${a}.html"></iframe>`;
 w.querySelector('button').onclick=()=>w.remove();
 const h=w.querySelector('header');h.onpointerdown=e=>{const dx=e.clientX-w.offsetLeft,dy=e.clientY-w.offsetTop;
  const mv=ev=>{w.style.left=ev.clientX-dx+'px';w.style.top=ev.clientY-dy+'px'};
  addEventListener('pointermove',mv);addEventListener('pointerup',()=>removeEventListener('pointermove',mv),{once:true});};
 desk.append(w);}
</script></body></html>"""

def make_handler(sup):
    class H(BaseHTTPRequestHandler):
        def log_message(self, *a):
            pass

        def _send(self, body, ctype="text/html"):
            if isinstance(body, str):
                body = body.encode()
            self.send_response(200)
            self.send_header("Content-Type", ctype)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_GET(self):
            path = unquote(urlparse(self.path).path)
            if path == "/":
                apps = sorted(p.stem for p in (sup.system / "apps").glob("*.html")
                              if "test" not in p.stem)
                return self._send(DESKTOP.replace("__APPS__", json.dumps(apps)))
            if path.startswith("/apps/") or path.startswith("/games/"):
                f = (sup.system / path.lstrip("/")).resolve()
                if sup.system.resolve() in f.parents and f.is_file():
                    return self._send(f.read_bytes())
            self.send_error(404)

        def do_POST(self):
            """The LenaOS.* door: {cap, server, op, args} -> IPC."""
            if urlparse(self.path).path != "/ipc":
                return self.send_error(404)
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            reply = sup.call(body.get("cap"), body["server"],
                             body["op"], body.get("args", {}))
            self._send(json.dumps(reply), "application/json")
    return H

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=8765)
    ap.add_argument("--home", default=str(Path.home() / ".lenaos-user"))
    ap.add_argument("--system", default="")
    ap.add_argument("--server", choices=["files", "settings", "todo"])
    ap.add_argument("--socket")
    a = ap.parse_args()
    if a.server:
        return serve(a.server, a.socket, a.home)
    system = a.system or str(Path(__file__).resolve().parents[3] /
                             "lenaos-beta/repo/system")
    sup = Supervisor(a.home, system)
    Path(a.home).mkdir(parents=True, exist_ok=True)
    for name in ("files", "settings", "todo"):
        sup.start_server(name)
    # Desktop principal capabilities, printed for the shell/tests.
    caps = {s: sup.grant("desktop", "system", s, "own_folder")
            for s in ("files", "settings", "todo")}
    print("LenaOS Userspace on http://127.0.0.1:%d" % a.port, flush=True)
    print("desktop caps:", json.dumps(caps), flush=True)
    ThreadingHTTPServer(("127.0.0.1", a.port), make_handler(sup)).serve_forever()

if __name__ == "__main__":
    main()

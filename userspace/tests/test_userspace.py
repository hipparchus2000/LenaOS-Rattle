#!/usr/bin/env python3
"""Slice-1 tests: policy mirror, sandbox, IPC, restart, desktop HTTP."""
import json, sys, tempfile, threading, time, urllib.request
from http.server import ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "host"))
import lenaos_user as lu

SYSTEM = Path(__file__).resolve().parents[3] / "lenaos-beta/repo/system"
fails = []
def check(name, cond):
    print(("PASS " if cond else "FAIL ") + name)
    if not cond:
        fails.append(name)

# Policy mirror == lib.rt grant rules
check("app cannot get system_files", not lu.grant_allowed("app", "system_files", True))
check("agent cannot get other_app_folder", not lu.grant_allowed("agent", "other_app_folder", True))
check("collection needs consent", not lu.grant_allowed("app", "collection", False)
      and lu.grant_allowed("app", "collection", True))
check("app own_folder allowed", lu.grant_allowed("app", "own_folder", False))

with tempfile.TemporaryDirectory() as td:
    sup = lu.Supervisor(td, SYSTEM)
    for name in ("files", "settings", "todo"):
        check(f"{name} server starts", sup.start_server(name))

    app_cap = sup.grant("notes", "app", "files", "own_folder")
    check("grant issued", bool(app_cap))
    check("system_files grant refused",
          sup.grant("notes", "app", "files", "system_files", True) is None)

    r = sup.call(app_cap, "files", "write", {"path": "hello.txt", "text": "hi"})
    check("app writes own folder", r["ok"])
    r = sup.call(app_cap, "files", "read", {"path": "hello.txt"})
    check("app reads it back", r.get("text") == "hi")
    r = sup.call(app_cap, "files", "read", {"path": "../settings.json"})
    check("sandbox escape refused", not r["ok"])
    r = sup.call(app_cap, "files", "read", {"path": "/etc/passwd"})
    check("absolute path refused", not r["ok"])
    r = sup.call("forged-token", "files", "list", {"path": ""})
    check("forged capability refused", not r["ok"])
    r = sup.call(app_cap, "todo", "list_todo", {})
    check("capability is per-server", not r["ok"])

    desk = sup.grant("desktop", "system", "settings", "settings")
    r = sup.call(desk, "settings", "get", {})
    check("settings default locale", r["settings"]["locale"] == "en-GB")
    app_set = sup.grant("notes", "app", "settings", "settings")
    r = sup.call(app_set, "settings", "set", {"settings": {"locale": "es-ES"}})
    check("app cannot change settings", not r["ok"])

    todo = sup.grant("agent", "agent", "todo", "todo")
    sup.call(todo, "todo", "add_todo", {"item": "test userspace"})
    r = sup.call(todo, "todo", "list_todo", {})
    check("todo round-trip", "test userspace" in r["items"])

    # Crash + supervisor restart (Hurd point: one server dies, rest live)
    sup.servers["todo"]["proc"].kill()
    sup.servers["todo"]["proc"].wait()
    r = sup.call(todo, "todo", "list_todo", {})
    check("crashed server restarted by supervisor",
          r["ok"] and "test userspace" in r["items"])

    sup.revoke_principal("notes")
    r = sup.call(app_cap, "files", "list", {"path": ""})
    check("revoked principal loses capability", not r["ok"])

    # Desktop HTTP serves shell + a real LenaOS app
    httpd = ThreadingHTTPServer(("127.0.0.1", 0), lu.make_handler(sup))
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{httpd.server_address[1]}"
    html = urllib.request.urlopen(base + "/").read().decode()
    check("desktop shell served with dock", "dock" in html and "clock" in html)
    app = urllib.request.urlopen(base + "/apps/clock.html").read().decode()
    check("real LenaOS app served", "<html" in app.lower())
    req = urllib.request.Request(base + "/ipc", method="POST",
        data=json.dumps({"cap": todo, "server": "todo",
                         "op": "list_todo", "args": {}}).encode(),
        headers={"Content-Type": "application/json"})
    r = json.loads(urllib.request.urlopen(req).read())
    check("IPC door over HTTP", r["ok"])
    httpd.shutdown()
    for st in sup.servers.values():
        st["proc"].kill()

print(f"\n{len(fails)} failures" if fails else "\nALL PASS")
sys.exit(1 if fails else 0)

import json, os, pathlib, sys, tempfile, threading, time, http.server, subprocess
from e2e import Browser, Handler, tab
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler); server.ads = 0
threading.Thread(target=server.serve_forever, daemon=True).start()
site = f"http://127.0.0.1:{server.server_port}"
for name in ("pref only", "caught"):
    os.environ.pop("INGUN_NO_CATCH", None)
    if name == "pref only": os.environ["INGUN_NO_CATCH"] = "1"
    profile = pathlib.Path(tempfile.mkdtemp()) / "profile"
    b = Browser(os.path.abspath(sys.argv[1]), profile)
    b.wait("start", lambda d: True)
    prefs = profile / "engine" / "EBWebView" / "Default" / "Preferences"
    print(name, "files", [str(p.relative_to(profile)) for p in profile.glob("engine/*/*")][:40])
    b.send("go", text=site + "/links"); time.sleep(3)
    b.eval("document.getElementById('pdf').click(),1"); time.sleep(6)
    d = b.dump()
    print(name, "pdf", d["dump"]["pdf"], "url", d["dump"]["url"], tab(d), "downloads", d["downloads"])
    try: print(name, "plugins", json.loads(prefs.read_text("utf-8")).get("plugins"))
    except Exception as e: print(name, "prefs", e)
    b.quit()

"""Temporary: downloads that go through a redirect, opened in every way."""
import http.server, os, pathlib, sys, tempfile, threading, time
from e2e import Browser, press, screenshot, tab

binary, shots = os.path.abspath(sys.argv[1]), os.path.abspath("shots")
os.makedirs(shots, exist_ok=True)
root = pathlib.Path(tempfile.mkdtemp())
REAL = "https://github.com/cli/cli/releases/download/v2.60.0/gh_2.60.0_windows_amd64.zip"

USER = "https://github.com/erkawit/ingun-browser/actions/runs/51511669632/artifacts/17738089821"

class Site(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path.startswith("/artifacts"):
            self.send_response(302)
            self.send_header("Location", f"http://127.0.0.1:{port}/blob/{'a' * 900}?sig={'b' * 900}&rscd=attachment%3B+filename%3D%22windows.zip%22")
            self.send_header("Content-Length", "0")
            return self.end_headers()
        self.send_response(200)
        if self.path.startswith("/blob"):
            self.send_header("Content-Type", "application/zip")
            self.send_header("Content-Disposition", 'attachment; filename="windows.zip"; filename*=UTF-8\'\'windows.zip')
            self.send_header("Content-Length", str(11 << 20))
            self.end_headers()
            for _ in range(11):
                self.wfile.write(b"x" * (1 << 20))
                time.sleep(0.15)
            return
        page = b'''<title>Run</title><a id=same href=/artifacts/1>same</a> <a id=blank target=_blank href=/artifacts/1>blank</a> <a id=opener target=_blank rel=opener href=/artifacts/1>o</a> <a id=real target=_blank href="REAL">r</a> <a id=realsame href="REAL">r</a> <a id=user target=_blank href="USER">u</a>'''.replace(b'REAL', REAL.encode()).replace(b'USER', USER.encode())
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(page)))
        self.end_headers()
        self.wfile.write(page)
    def log_message(self, *_):
        pass

server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
port = server.server_port
site = f"http://127.0.0.1:{port}"
threading.Thread(target=server.serve_forever, daemon=True).start()

def click(b, name):
    b.send("go", text=site + "/run")
    b.wait("run", lambda d: tab(d)["title"] == "Run")
    b.eval(f"document.getElementById('{name}').focus(),1")
    b.send("focusPage")
    time.sleep(0.5)
    press("enter")

ways = {
    "address bar, only tab": lambda b, u: b.send("go", text=u),
    "new tab": lambda b, u: b.send("open", url=u),
    "link in the same tab": lambda b, u: click(b, "same"),
    "link to a new tab": lambda b, u: click(b, "blank"),
    "after a page": lambda b, u: (b.send("go", text=site + "/run"), b.wait("run", lambda d: tab(d)["title"] == "Run"), b.send("go", text=u)),
}
def attempt(label, url, act=None, *args):
    b = Browser(binary, root / label.replace(" ", "-").replace(",", ""), *args)
    try:
        b.wait("start", lambda d: True)
        b.send("set", key="download_dir", value=str(root / "files"))
        if act:
            time.sleep(0.5)
            act(b, url)
        for _ in range(12):
            time.sleep(1)
            if b.process.poll() is not None:
                break
        code = b.process.poll()
        if code is None:
            d = b.dump()
            print(label, "| alive |", [(t["title"], t["url"][:60]) for t in d["dump"]["tabs"]], [(x["state"], x["path"][-20:]) for x in d["downloads"]], flush=True)
            screenshot(shots, label.replace(" ", "-").replace(",", ""))
            b.send("quit")
            print("   exit", b.process.wait(15))
        else:
            print(label, "| ENDED BY ITSELF, code", hex(code & 0xFFFFFFFF), flush=True)
    except Exception as e:
        print(label, "| ERROR", type(e).__name__, str(e)[:600], "| process", b.process.poll(), flush=True)
        b.process.kill()

ways.update({f"link {n}": (lambda n: lambda b, u: click(b, n))(n) for n in ("opener", "real", "realsame", "user")})
def twice(b, u):
    click(b, "blank"); time.sleep(4); click(b, "blank"); time.sleep(1); click(b, "same")
ways["several"] = twice
def private(b, u):
    b.send("newPrivateWindow"); time.sleep(3); b.send("go", text=u)
ways["private"] = private
for label, act in ways.items():
    attempt(label, site + "/artifacts/1", act)
attempt("command line", None, None, site + "/artifacts/1")
import subprocess
print(subprocess.run(["powershell", "-Command", "Get-WinEvent -FilterHashtable @{LogName='Application';ProviderName='Application Error'} -MaxEvents 8 -ErrorAction SilentlyContinue | % { $_.Message.Substring(0,[Math]::Min(500,$_.Message.Length)) }; dir (Join-Path $env:TEMP 'tmp*\\files')"], capture_output=True, text=True).stdout)

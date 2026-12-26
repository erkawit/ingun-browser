"""One-time check: hands files to the released IngUn Explorer and IngUn Compress. Usage: real_apps.py BINARY SHOTS"""
import http.server, io, os, pathlib, subprocess, sys, tempfile, threading, time, zipfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from e2e import Browser, MAC, screenshot

data = io.BytesIO()
with zipfile.ZipFile(data, "w") as z:
    z.writestr("hello.txt", "hello from the browser")


class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        for k, v in {"Content-Type": "application/zip", "Content-Length": len(data.getvalue()), "Content-Disposition": 'attachment; filename="photos.zip"'}.items():
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(data.getvalue())


s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=s.serve_forever, daemon=True).start()
shots = os.path.abspath(sys.argv[2])
os.makedirs(shots, exist_ok=True)
root = pathlib.Path(tempfile.mkdtemp())
(root / "dl").mkdir()
b = Browser(os.path.abspath(sys.argv[1]), root / "profile")
b.wait("start", lambda d: True)
b.send("consent", do="no")
b.eval("$('consentNo')?.click(),1", ui=True)
b.send("set", key="download_dir", value=str(root / "dl"))
b.send("open", url=f"http://127.0.0.1:{s.server_port}/photos.zip")
b.wait("file", lambda d: any(x["state"] == "done" for x in d["downloads"]))
b.send("open", url="ingun:downloads")
time.sleep(2)
print("tasks:", b.eval("[...document.querySelectorAll('.group .file .act use')].map(u=>u.getAttribute('href')).join()", ui=True), flush=True)
screenshot(shots, "real-list")
i = b.dump()["downloads"][0]["id"]
b.send("downloadGive", id=i, do="extract")
time.sleep(12)
screenshot(shots, "real-compress")
b.send("downloadShow", id=i)
time.sleep(12)
screenshot(shots, "real-explorer")
out = subprocess.run(["ps", "axo", "command"] if MAC else ["powershell", "-c", "Get-CimInstance Win32_Process -Filter \"Name like 'IngUn%'\" | select -exp CommandLine"], capture_output=True, text=True).stdout
print("\n".join(l for l in out.splitlines() if "IngUn" in l), flush=True)
b.process.kill()
for name in ('real-list', 'real-compress', 'real-explorer'):
    subprocess.run([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'show.py'), os.path.join(shots, name + '.png')])

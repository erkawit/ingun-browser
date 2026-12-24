"""Temporary: how the app deals with internal sites."""
import http.server, os, pathlib, ssl, subprocess, sys, tempfile, threading, time
from e2e import Browser, press, screenshot, tab

binary, shots = os.path.abspath(sys.argv[1]), os.path.abspath("shots")
os.makedirs(shots, exist_ok=True)
folder = pathlib.Path(tempfile.mkdtemp())
name = "ecourt4.coj.intra"
with open(r"C:\Windows\System32\drivers\etc\hosts", "a") as f:
    f.write(f"\n127.0.0.1 {name}\n")
openssl = r"C:\Program Files\Git\usr\bin\openssl.exe"
subprocess.run([openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "90", "-subj", f"/CN={name}", "-addext", f"subjectAltName=DNS:{name}",
                "-keyout", str(folder / "key.pem"), "-out", str(folder / "cert.pem")], check=True, capture_output=True, env={**os.environ, "MSYS_NO_PATHCONV": "1"})

class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        data = b"<title>Inside</title><h1>Internal site</h1>"
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    def log_message(self, *_):
        pass

def serve(port, tune=None):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Page)
    if tune:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(folder / "cert.pem", folder / "key.pem")
        tune(context)
        server.socket = context.wrap_socket(server.socket, server_side=True)
    threading.Thread(target=server.serve_forever, daemon=True).start()

def old(context):
    context.maximum_version = ssl.TLSVersion.TLSv1_2
    context.set_ciphers("AES128-SHA:AES256-SHA:@SECLEVEL=0")
serve(8443, lambda c: None)
serve(8444, old)
serve(8080)
b = Browser(binary, folder / "profile")
b.wait("start", lambda d: True)
b.send("set", key="lang", value="en")
def show(label, address):
    b.send("go", text=address)
    time.sleep(7)
    d = b.dump()["dump"]
    print(label, "|", tab({"dump": d})["title"], "|", d["url"], "|", d["problem"], "|", repr(b.eval("document.body.innerText.slice(0,500)")), flush=True)
    screenshot(shots, label)
show("private-certificate", f"https://{name}:8443/eCourtv4-web/login")
b.eval("document.getElementById('details-button')?.click(),1")
time.sleep(1)
print("details", repr(b.eval("document.body.innerText.slice(0,900)")))
screenshot(shots, "private-certificate-details")
b.eval("document.getElementById('proceed-link')?.click(),1")
time.sleep(4)
print("after going on:", tab(b.dump())["title"], flush=True)
show("rsa-key-exchange", f"https://{name}:8444/")
show("http-only-typed-without-scheme", f"{name}:8080/eCourtv4-web/login")
show("http-only", f"http://{name}:8080/eCourtv4-web/login")
show("unknown-name", "https://ecourt3.coj.th/eCourt/#/login")
b.quit()
subprocess.run(["certutil", "-addstore", "-f", "Root", str(folder / "cert.pem")], check=True)
b = Browser(binary, folder / "profile2")
b.wait("start", lambda d: True)
show("trusted-by-windows", f"https://{name}:8443/eCourtv4-web/login")
b.quit()

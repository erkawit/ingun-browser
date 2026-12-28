#!/usr/bin/env python3
"""End-to-end test: drives a real browser build over stdin against a local web server.

    cargo build --release --features testing
    python3 tests/e2e.py target/release/ingun-browser [screenshot folder]

Works the same on Windows, macOS and Linux. Needs no packages.
"""
import base64
import http.server
import json
import os
import pathlib
import plistlib
import queue
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import zlib

WINDOWS, MAC = sys.platform == "win32", sys.platform == "darwin"

PAGES = {
    "/": "<title>หน้าแรกทดสอบ</title><link rel=icon href=/icon.svg><h1>แมว</h1><a id=next href=/two>two</a>",
    "/scan-bet": "<title>เว็บตรง สล็อต บาคาร่า</title><meta name=description content='สมัครรับเครดิตฟรี ฝากถอนออโต้'><p>ยินดีต้อนรับ</p>",
    "/scan-bet-news": "<title>ตำรวจบุกจับเว็บพนัน</title><meta name=description content='สล็อต บาคาร่า เว็บตรง เครดิตฟรี สมัครง่าย'><p>ข่าว</p>",
    "/scan-shop": "<title>Shop</title><p>Follow us on Facebook</p><form><input name=q><input type=password style='display:none'></form>",
    "/scan-login": "<title>Facebook</title><form><input name=user><input type=password></form>",
    "/scan-password": "<title>Old forum</title><form><input name=user><input type=password></form>",
    "/scan-robot": "<title>Just a moment...</title><p>Verify you are human</p><ol style='display:none'><li>Press <b>Windows</b> + <b>R</b><li>Press <b>Ctrl</b> + <b>V</b><li>Press Enter</ol>",
    "/two": "<title>Two</title><p>second page</p>",
    "/tall": "<title>Tall</title><div style='height:5000px'>tall</div>",
    "/form": "<title>Form</title><input id=name>",
    "/popup": "<title>Popup</title><button id=b onclick=\"window.w=open('/child','_blank')\">open</button>",
    "/child": "<title>Child</title><script>document.title='Child '+(opener?'has opener':'alone')</script>",
    "/spa": "<title>Spa</title><script>setTimeout(()=>history.pushState({},'','/spa/inner'),300)</script>",
    # Uses Ctrl+K itself, as GitHub and Vercel do.
    "/keys": """<title>Keys</title><textarea id=t></textarea><script>window.seen = [];
        addEventListener('keydown', e => { seen.push(e.key); if (e.key.toLowerCase() === 'k' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); document.title = 'Palette'; } })</script>""",
    "/login": """<title>Login</title><form action=/welcome><input name=login autocomplete=username><input type=password name=p><button id=go>Sign in</button></form>""",
    "/welcome": "<title>Welcome</title><p>signed in</p>",
    "/links": "<title>Links</title><a id=pdf href=/doc.pdf>pdf</a><a id=saved href=/saved.pdf>saved</a><a id=blank target=_blank href=/paper>new tab</a><a id=file target=_blank href=/moved>file</a>",
    # What catching PDF files leaves to the engine's viewer: files in a page, from a form in a new tab, and made by the page.
    "/preview": """<title>Preview</title><iframe id=f src=/doc.pdf width=900 height=400></iframe><form id=form method=post action=/doc.pdf target=_blank></form>
        <script>const made = () => fetch('/doc.pdf').then(r => r.blob()).then(b => { location = URL.createObjectURL(b) })</script>""",
    "/report": "<title>Report</title><iframe src=/report.pdf width=900 height=400></iframe>",
    "/limits": "<title>Limits</title><iframe id=f src=/locked.pdf width=900 height=400></iframe>",
    "/across": "<title>Across</title><iframe src=http://127.0.0.2:%PORT%/doc.pdf width=900 height=400></iframe>",
    "/dialog": "<title>Dialog</title>",
    "/auto": "<title>Auto</title><script>window.w=open('/child')</script>",
    # Builds with the testing feature treat localhost as a tracker.
    "/watch": "<title>Watch</title><video src=/clip.mp4></video><iframe src=/player></iframe>",
    # The player of another site often sits in a frame inside a frame. The second list is one quality of the first.
    "/player": "<title>Player</title><iframe src=/inner></iframe>",
    "/inner": "<title>Inner</title><script>fetch('/live/master.m3u8').then(() => fetch('/live/720/index.m3u8'))</script>",
    "/ads": """<title>Ads</title><script>
        window.result = 'waiting';
        const s = document.createElement('script');
        s.src = 'http://localhost:%PORT%/ad.js';
        s.onerror = () => window.result = 'failed'; s.onload = () => window.result = 'loaded';
        document.head.append(s);</script>""",
    "/news": """<title>News</title><p id=text>ข่าววันนี้</p><a id=plain href=https://ufa168.example/>แหล่งข่าว</a>
        <a id=other href=https://shop.example/><img src=/icon.svg width=90 height=30></a>
        <div id=box><a href=https://ufa168.example/><img src=/icon.svg width=90 height=30></a><button>ปิด</button></div>
        <div id=wrap><a id=counted href="https://count.example/go?to=https%3A%2F%2Fpgslot99.example%2F"><img src=/icon.svg width=90 height=30></a><div id=root></div></div>
        <a id=short rel=nofollow href=https://short.example/x><img src=/icon.svg alt="สมัคร บาคาร่า" width=90 height=30></a>
        <div id=wall><a href=https://word888.example/><img src=/icon.svg width=90 height=30></a><a href=https://name199.example/><img src=/icon.svg width=90 height=30></a><a href=https://other355.example/><img src=/icon.svg width=90 height=30></a></div>
        <a id=talk href=https://ufa168.example/>เว็บตรง เครดิตฟรี</a>
        <iframe id=frame src=https://casino.example/ width=90 height=30></iframe>
        <iframe id=scam src=https://crime.ingun.example/frame width=90 height=30></iframe>
        <script>addEventListener('load', () => setTimeout(() => {
            document.body.insertAdjacentHTML('beforeend', '<div id=late><a href=https://www.lsm99.example/><img src=/icon.svg width=90 height=30></a></div>');
        }, 500));
        window.shown = () => ['text', 'plain', 'other', 'box', 'wrap', 'counted', 'short', 'wall', 'talk', 'frame', 'late'].filter(i => { const e = document.getElementById(i); return e && e.getClientRects().length > 0; }).join();</script>""",
}


def make_pdf(pages, size="612 792"):
    """A PDF with one line of text per page and a link from the first page to the last."""
    objects = ["<</Type/Catalog/Pages 2 0 R>>", ""]
    kids = []
    for i, text in enumerate(pages):
        page, content = len(objects) + 1, f"BT /F 24 Tf 72 700 Td ({text}) Tj ET 1 0 0 rg 72 100 200 200 re f"
        kids.append(f"{page} 0 R")
        link = f"/Annots[<</Type/Annot/Subtype/Link/Rect[72 690 300 730]/Border[0 0 0]/Dest[{len(pages) * 2 + 1} 0 R/Fit]>>]" if i == 0 else ""
        objects += [
            f"<</Type/Page/Parent 2 0 R/MediaBox[0 0 {size}]/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>/Contents {page + 1} 0 R{link}>>",
            f"<</Length {len(content)}>>\nstream\n{content}\nendstream",
        ]
    objects[1] = f"<</Type/Pages/Kids[{' '.join(kids)}]/Count {len(pages)}>>"
    out, places = b"%PDF-1.7\n", []
    for i, body in enumerate(objects):
        places.append(len(out))
        out += f"{i + 1} 0 obj\n{body}\nendobj\n".encode()
    table = "".join(f"{p:010} 00000 n \n" for p in places)
    return out + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<</Size {len(objects) + 1}/Root 1 0 R>>\nstartxref\n{len(out)}\n%%EOF\n".encode()


def pdf_text(path):
    """Everything in a file, with its compressed parts unpacked."""
    data = path.read_bytes()
    for part in re.findall(rb"stream\r?\n(.*?)\r?\nendstream", data, re.S):
        try:
            data += zlib.decompress(part)
        except zlib.error:
            pass
    return data


STEP = 100_000
OFFICE = {
    "docx": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "xlsx": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "xls": "application/vnd.ms-excel",
}
PDF = make_pdf([f"Page number {n}" for n in range(1, 41)])


def make_report(edition):
    """A file whose second edition has another text and another shape."""
    return make_pdf([f"Edition {edition}"], "612 792" if edition % 2 else "792 612")


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.split("?")[0]
        kind, extra = "text/html; charset=utf-8", {}
        if path == "/icon.svg":
            kind, body = "image/svg+xml", "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><circle cx='4.5' cy='4.5' r='4' fill='#f5147a'/></svg>"
        elif path == "/ad.js":
            kind, body = "text/javascript", "1"
            self.server.ads += 1
        elif path == "/clip.mp4":
            kind, body = "video/mp4", "x" * 100
        elif path.endswith(".m3u8"):
            kind, body = "application/vnd.apple.mpegurl", "#EXTM3U\n"
        elif path == "/moved":
            self.send_response(302)
            self.send_header("Location", "/file.bin")
            self.send_header("Content-Length", "0")
            return self.end_headers()
        elif path == "/file.bin":
            kind, body, extra = "application/octet-stream", "x" * 5000, {"Content-Disposition": 'attachment; filename="file.bin"'}
        elif path.startswith("/once/"):
            # Gives a file a single time, only to the page with the link, and without saying that it is one to save.
            allowed = path not in self.server.given and "/two" in (self.headers.get("Referer") or "")
            self.server.given.add(path)
            if not allowed:
                return self.send_error(403)
            kind, body = OFFICE[path.rsplit(".", 1)[1]], "x" * 5000
        elif path == "/broken.xlsx":
            # The connection breaks in the middle, and the engine asks for the rest, which it does only with HTTP/1.1.
            self.protocol_version, self.close_connection = "HTTP/1.1", True
            start = int((self.headers.get("Range") or "bytes=0-")[6:].split("-")[0])
            self.send_response(206 if start else 200)
            for name, value in {"Content-Type": OFFICE["xlsx"], "Content-Length": 4 * STEP - start, "Accept-Ranges": "bytes", "Connection": "close", "ETag": '"one"',
                                "Content-Disposition": "attachment", **({"Content-Range": f"bytes {start}-{4 * STEP - 1}/{4 * STEP}"} if start else {})}.items():
                self.send_header(name, value)
            self.end_headers()
            self.wfile.write(b"x" * (4 * STEP - start if start else 2 * STEP))
            return
        elif path.startswith("/files/"):
            kind, body, extra = "application/octet-stream", path[7:] + "x" * 100, {"Content-Disposition": f'attachment; filename="{path[7:]}"'}
        elif path == "/slow.bin":
            # A megabyte in ten steps, each when the test asks for it.
            self.send_response(200)
            for name, value in {"Content-Type": "application/octet-stream", "Content-Length": 10 * STEP, "Content-Disposition": 'attachment; filename="slow.bin"'}.items():
                self.send_header(name, value)
            self.end_headers()
            try:
                for _ in range(10):
                    self.server.steps.acquire(timeout=30)
                    self.wfile.write(b"x" * STEP)
            except OSError:
                pass
            return
        elif path == "/report.pdf":
            # The engine may keep it for an hour, but the file on the server changes before that.
            self.server.reports += 1
            kind, body, extra = "application/pdf", make_report(self.server.edition), {"Cache-Control": "max-age=3600"}
        elif path in ("/doc.pdf", "/saved.pdf", "/paper", "/locked.pdf"):
            # The mark of a file with limits, which the engine itself does not see in a comment.
            kind, body = "application/pdf", PDF + (b"%/Encrypt\n" if path == "/locked.pdf" else b"")
            if path == "/saved.pdf":
                extra = {"Content-Disposition": 'attachment; filename="saved.pdf"'}
        elif path in PAGES or path == "/spa/inner":
            body = "<!doctype html>" + PAGES.get(path, PAGES["/two"]).replace("%PORT%", str(self.server.server_port))
            if path == "/watch":
                extra = {"Set-Cookie": "ticket=yes; HttpOnly"}
        else:
            self.send_error(404)
            return
        data = body if isinstance(body, bytes) else body.encode()
        self.send_response(200)
        for name, value in {"Content-Type": kind, "Content-Length": len(data), "Cache-Control": "no-store", **extra}.items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(data)

    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length") or 0))
        self.do_GET()

    def log_message(self, *_):
        pass


class Browser:
    def __init__(self, binary, profile, *args):
        env = {**os.environ, "INGUN_PROFILE": str(profile), "INGUN_ADDONS": str(profile.parent / "apps")}
        self.process = subprocess.Popen([binary, *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env)
        self.lines = queue.Queue()
        threading.Thread(target=lambda: [self.lines.put(l) for l in self.process.stdout], daemon=True).start()

    def send(self, c, **more):
        self.write({"c": c, **more})

    def write(self, message):
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()

    def ask(self, message, timeout=60):
        while not self.lines.empty():
            self.lines.get()
        self.write(message)
        return json.loads(self.lines.get(timeout=timeout))

    def dump(self):
        return self.ask({"dump": True})

    def eval(self, script, ui=False, viewer=False):
        return self.ask({"eval": script, "ui": ui, "viewer": viewer})["eval"]

    def wait(self, what, check, timeout=25):
        end, last = time.time() + timeout, None
        while time.time() < end:
            last = self.dump()
            if last["ready"] and last["dump"] and check(last):
                return last
            time.sleep(0.15)
        raise AssertionError(f"timed out waiting for {what}: {json.dumps([last["dump"], last["downloads"][-1:]], ensure_ascii=False)[-1800:]}")

    def wait_eval(self, what, script, want, ui=False, timeout=15):
        end, got = time.time() + timeout, None
        while time.time() < end:
            got = self.eval(script, ui)
            if got == want:
                return
            time.sleep(0.15)
        raise AssertionError(f"timed out waiting for {what}: {got!r}")

    def open(self, url, title):
        self.send("go", text=url)
        return self.wait(title, lambda d: tab(d)["title"] == title and not tab(d)["loading"])

    def quit(self):
        self.send("quit")
        assert self.process.wait(15) == 0, "clean exit"


def tab(dump):
    return next(t for t in dump["dump"]["tabs"] if t["id"] == dump["dump"]["active"])


def titles(dump):
    return [t["title"] for t in dump["dump"]["tabs"]]


def screenshot(folder, name):
    if not folder:
        return
    time.sleep(1.2)
    path = str(pathlib.Path(folder) / f"{name}.png")
    if WINDOWS:
        script = (
            "Add-Type -AssemblyName System.Windows.Forms,System.Drawing;"
            "$b=[System.Windows.Forms.SystemInformation]::VirtualScreen;"
            "$i=New-Object System.Drawing.Bitmap $b.Width,$b.Height;"
            "[System.Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size);"
            f"$i.Save('{path}')"
        )
        return powershell(script)
    elif MAC:
        command = ["screencapture", "-x", path]
    else:
        command = ["import", "-window", "root", path]
    subprocess.run(command, timeout=60, check=False)


def powershell(script):
    subprocess.run(["powershell", "-NoProfile", "-Command", script], timeout=60, check=False)


def press(*keys):
    """Presses keys as a person would, for example press("ctrl", "k")."""
    if WINDOWS:
        import ctypes

        codes = {"ctrl": 0x11, "shift": 0x10, "enter": 0x0D, "escape": 0x1B}
        codes = [codes.get(k) or ord(k.upper()) for k in keys]
        for code in codes:
            ctypes.windll.user32.keybd_event(code, 0, 0, 0)
        for code in reversed(codes):
            ctypes.windll.user32.keybd_event(code, 0, 2, 0)
    elif MAC:
        special = {"enter": "key code 36", "escape": "key code 53"}
        action = special.get(keys[-1]) or f'keystroke "{keys[-1]}"' + (" using command down" if keys[0] == "ctrl" else "")
        subprocess.run(["osascript", "-e", f'tell application "System Events" to {action}'], check=True, timeout=30, capture_output=True)
    else:
        subprocess.run(["xdotool", "key", "+".join({"enter": "Return", "escape": "Escape"}.get(k, k) for k in keys)], check=True)


APPS = {
    "antivirus": ("IngUnAntivirus.exe", "IngUn Antivirus_is1"),
    "explorer": ("IngUnExplorer.exe", "{6E1E2B57-3C0C-4E0B-9C53-1A6E0F2D7A41}_is1"),
    "compress": ("IngUnCompress.exe", "{2F0B6C1E-8D3A-4B57-9E43-7C51D0A9E6B2}_is1"),
    "media": ("IngUnMedia.exe", "{199D62D2-1FC2-4553-AC06-5BADB55EDD5D}_is1"),
}
UNINSTALL = r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
REGISTER = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"


def stand_ins(folder):
    """Installs a small program in the place of each IngUn app, the way the system knows them. They write down what they get."""
    folder.mkdir()
    log = folder / "log.txt"
    if WINDOWS:
        import winreg
        source = folder / "log.cs"
        source.write_text('class P { static void Main(string[] a) { if (a[0] == "--check") { bool bad = System.IO.File.ReadAllText(a[2]).Contains("DANGER"); if (bad) System.IO.File.Delete(a[2]); System.Console.WriteLine(bad ? "{\\"result\\":\\"threat\\",\\"name\\":\\"Test.Danger\\",\\"taken\\":true}" : "{\\"result\\":\\"clean\\"}"); return; } System.IO.File.AppendAllText(@"%s", System.AppDomain.CurrentDomain.FriendlyName + " " + string.Join(" ", a) + "\\n"); } }' % log, "utf-8")
        for name, (exe, key) in APPS.items():
            place = folder / name
            place.mkdir()
            subprocess.run([r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe", "/nologo", f"/out:{place / exe}", str(source)], check=True)
            with winreg.CreateKey(winreg.HKEY_CURRENT_USER, UNINSTALL + "\\" + key) as k:
                winreg.SetValueEx(k, "InstallLocation", 0, winreg.REG_SZ, str(place) + "\\")
        log = CaseBlind(log)
    elif MAC:
        for name in APPS:
            app = folder / f"{name}.app"
            script = f"""on open these
                repeat with f in these
                    do shell script "echo {name} " & quoted form of POSIX path of f & " >> " & quoted form of "{log}"
                end repeat
            end open"""
            subprocess.run(["osacompile", "-o", str(app), "-e", script], check=True)
            subprocess.run(["plutil", "-replace", "CFBundleIdentifier", "-string", f"com.ingun.{name}", str(app / "Contents/Info.plist")], check=True)
            # Without a window of its own, so that the browser keeps the keyboard for the steps that type.
            subprocess.run(["plutil", "-replace", "LSBackgroundOnly", "-bool", "true", str(app / "Contents/Info.plist")], check=True)
            subprocess.run(["codesign", "--force", "--sign", "-", str(app)], check=True)
            subprocess.run([REGISTER, "-f", str(app)], check=True)
    else:
        for name in APPS:
            (folder / name).write_text(f'#!/bin/sh\necho {name} "$@" >> "{log}"\n')
            (folder / name).chmod(0o755)
    return log


DOWNLOADER = "{A3D5B0F4-6E0C-4C1B-8B57-2F9D61C7E48A}_is1"


class Downloader:
    """Stands in for IngUn Downloader: writes down each job and answers when the test says how."""

    def __init__(self, folder):
        self.folder, self.jobs, self.answer = folder, folder / "jobs.txt", folder / "answer.txt"
        folder.mkdir(parents=True, exist_ok=True)
        if WINDOWS:
            import winreg
            source = folder / "downloader.cs"
            source.write_text(r'''using System; using System.IO; using System.Text; using System.Threading;
class P { static void Main(string[] a) {
  string job = new StreamReader(Console.OpenStandardInput(), new UTF8Encoding(false)).ReadLine();
  using (var one = new Mutex(false, "ingun-e2e-jobs")) { one.WaitOne(); File.AppendAllText(@"JOBS", string.Join(" ", a) + "\n" + job + "\n"); one.ReleaseMutex(); }
  if (job.Contains("\"kind\":\"state\"")) { Console.WriteLine("{\"v\":1,\"state\":\"accepted\"}"); return; }
  Console.WriteLine("{\"v\":1,\"state\":\"asking\"}"); Console.Out.Flush();
  while (!File.Exists(@"ANSWER")) Thread.Sleep(100);
  Thread.Sleep(100); string said = File.ReadAllText(@"ANSWER"); File.Delete(@"ANSWER"); Console.WriteLine(said);
} }'''.replace("JOBS", str(self.jobs)).replace("ANSWER", str(self.answer)), "utf-8")
            subprocess.run([r"C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe", "/nologo", f"/out:{folder / 'IngUnDownloader.exe'}", str(source)], check=True)
            with winreg.CreateKey(winreg.HKEY_CURRENT_USER, UNINSTALL + "\\" + DOWNLOADER) as k:
                winreg.SetValueEx(k, "InstallLocation", 0, winreg.REG_SZ, str(folder) + "\\")
            return
        self.app = folder / "downloader.app" if MAC else folder / "downloader"
        program = self.app / "Contents/MacOS/ingun-downloader" if MAC else self.app
        program.parent.mkdir(parents=True, exist_ok=True)
        program.write_text(f"""#!/bin/sh
IFS= read -r job
printf '%s\\n%s\\n' "$*" "$job" >> "{self.jobs}"
case "$job" in *'"kind":"state"'*) echo '{{"v":1,"state":"accepted"}}'; exit;; esac
echo '{{"v":1,"state":"asking"}}'
while [ ! -f "{self.answer}" ]; do sleep 0.1; done
sleep 0.1; cat "{self.answer}"; rm "{self.answer}"
""")
        program.chmod(0o755)
        if MAC:
            (self.app / "Contents/Info.plist").write_bytes(plistlib.dumps({"CFBundleIdentifier": "com.ingun.downloader", "CFBundleExecutable": "ingun-downloader", "CFBundlePackageType": "APPL", "CFBundleName": "downloader"}))
            subprocess.run([REGISTER, "-f", str(self.app)], check=True)

    def heard(self, count):
        """Waits for this many jobs in all and returns the last."""
        end, lines = time.time() + 30, []
        while time.time() < end:
            lines = self.jobs.read_text("utf-8").splitlines() if self.jobs.exists() else []
            if len(lines) >= 2 * count:
                assert len(lines) == 2 * count and lines[-2] == "--add -", lines[-4:]
                return json.loads(lines[-1])
            time.sleep(0.2)
        raise AssertionError(f"{count} jobs expected: {lines[-4:]}")

    def say(self, state, **more):
        self.answer.write_text(json.dumps({"v": 1, "state": state, **more}))

    def remove(self):
        if WINDOWS:
            import winreg
            winreg.DeleteKey(winreg.HKEY_CURRENT_USER, UNINSTALL + "\\" + DOWNLOADER)
        elif MAC:
            subprocess.run([REGISTER, "-u", str(self.app)])
        else:
            self.app.unlink()


def protect(folder):
    """What IngUn Antivirus leaves for the browser: its address and a newer list of dangerous sites."""
    home = folder / "antivirus-home"
    (home / "defs").mkdir(parents=True)
    program = folder / "antivirus" / APPS["antivirus"][0] if WINDOWS else folder / "checker"
    if not WINDOWS:
        program.write_text('''#!/bin/sh
if grep -q DANGER "$3"; then rm "$3"; echo '{"result":"threat","name":"Test.Danger","taken":true}'; else echo '{"result":"clean"}'; fi
''')
        program.chmod(0o755)
    marks = []
    for host in ("threat.ingun.example", "one.example", "two.example"):
        mark = 0xCBF29CE484222325
        for byte in host.encode():
            mark = (mark ^ byte) * 0x100000001B3 % 2**64
        marks.append(mark.to_bytes(8, "big")[:5])
    (home / "defs/sites.bin").write_bytes(b"".join(sorted(marks)))
    (home / "app.json").write_text(json.dumps({"path": str(program), "browser": True}), "utf-8")
    rules(folder, False)


def rules(folder, strict):
    """What IngUn Antivirus wants sites to be scanned for."""
    all_rules = json.loads((pathlib.Path(__file__).resolve().parents[2] / "shared/lookalike.json").read_text("utf-8"))["rules"]
    # The server of this test takes the place of a site somewhere else.
    file = folder / "antivirus-home/web.json"
    file.with_suffix(".new").write_text(json.dumps({**all_rules, "strict": strict}), "utf-8")
    file.with_suffix(".new").replace(file)


class CaseBlind(type(pathlib.Path())):
    """On Windows the programs write their own names, such as IngUnMedia.exe."""

    def read_text(self, *how):
        return super().read_text(*how).replace("IngUn", "").lower()


def remove_stand_ins(folder):
    if WINDOWS:
        import winreg
        for _, key in APPS.values():
            winreg.DeleteKey(winreg.HKEY_CURRENT_USER, UNINSTALL + "\\" + key)
    elif MAC:
        for name in APPS:
            subprocess.run([REGISTER, "-u", str(folder / f"{name}.app")])
    else:
        for name in APPS:
            (folder / name).unlink()


def main():
    binary = os.path.abspath(sys.argv[1])
    shots = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else None
    if shots:
        os.makedirs(shots, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.ads = 0
    server.given = set()
    server.reports, server.edition = 0, 1
    server.steps = threading.Semaphore(0)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"
    root = pathlib.Path(tempfile.mkdtemp(prefix="ingun-e2e-"))
    downloads = root / "downloads"
    downloads.mkdir()
    profile = root / "profile"
    failures = []

    # Names after the screenshot folder limit the test to those steps and the ones that everything needs.
    only = {"ask before keeping passwords", "start page", *sys.argv[3:]} if len(sys.argv) > 3 else None

    def step(name, run):
        if only and name not in only:
            return
        start = time.time()
        try:
            run()
            print(f"ok    {name} ({time.time() - start:.1f}s)", flush=True)
        except Exception as error:  # keep going to report everything that is broken
            failures.append(name)
            print(f"FAIL  {name}: {error}", flush=True)
            screenshot(shots, "fail-" + name.replace(" ", "-"))

    b = Browser(binary, profile)

    def resize(on):
        b.write({"maximize": on})
        b.wait("the other size", lambda d: d["maximized"] == on)
        time.sleep(1)

    def first_window():
        # The engine starts for the first time on this computer, which took over 40 seconds once on Windows.
        d = b.wait("a maximized window", lambda d: d["maximized"], 90)
        b.wait_eval("an interface as large as the window", f"Math.abs(innerWidth-{d['size'][0]})<2&&Math.abs(innerHeight-{d['size'][1]})<2", True, ui=True)

    def leave_smaller():
        large = b.dump()["size"]
        resize(False)
        small = b.dump()["size"]
        assert small[0] * small[1] < large[0] * large[1], (small, large)

    def opens_smaller():
        time.sleep(1)
        assert not b.dump()["maximized"], "the size the user chose was forgotten"
        resize(True)

    def opens_maximized():
        b.wait("maximized again", lambda d: d["maximized"])

    def consent():
        b.wait("the question", lambda d: d["dump"]["consent"]["asks"])
        b.wait_eval("a window for it", "!$('consent').hidden&&$('chrome').inert&&$('page').inert", True, ui=True)
        b.send("set", key="consent", value="yes")
        b.send("account", do="create", name="x", password="correct horse")
        time.sleep(1)
        d = b.dump()["dump"]
        assert d["consent"]["asks"] and not d["consent"]["account"], "nothing may be kept before the answer"
        screenshot(shots, "consent")
        b.eval("$('consentNo').click(),1", ui=True)
        b.wait("answered", lambda d: d["dump"]["consent"]["value"] == "no")
        b.wait_eval("closed", "$('consent').hidden&&!$('chrome').inert&&!$('page').inert", True, ui=True)

    def start_page():
        d = b.wait("start page", lambda d: d["dump"]["url"] == "ingun:home")
        assert d["awake"] == 0, "the start page must not use a web view"
        b.send("set", key="download_dir", value=str(downloads))
        b.send("set", key="lang", value="th")
        b.wait("Thai", lambda d: d["dump"]["settings"]["thai"])
        b.wait_eval("translated tooltip", "document.getElementById('newtab').title", "แท็บใหม่", ui=True)
        screenshot(shots, "home-light")

    def navigate():
        d = b.open(site + "/", "หน้าแรกทดสอบ")
        assert d["dump"]["back"] and d["awake"] == 1, d
        assert b.eval("innerHeight") > 300 and b.eval("innerWidth") > 400
        b.wait("icon", lambda d: tab(d)["icon"].endswith("/icon.svg"))
        b.eval("document.getElementById('next').click()")
        b.wait("page two", lambda d: tab(d)["title"] == "Two" and not tab(d)["loading"])
        b.send("back")
        b.wait("back", lambda d: tab(d)["title"] == "หน้าแรกทดสอบ" and d["dump"]["forward"])
        b.send("fwd")
        b.wait("forward", lambda d: tab(d)["title"] == "Two")
        b.send("back")
        b.wait("back again", lambda d: tab(d)["title"] == "หน้าแรกทดสอบ")
        b.send("back")
        b.wait("start page through back", lambda d: d["dump"]["url"] == "ingun:home" and d["awake"] == 0)

    def toolbar_buttons():
        b.open(site + "/two", "Two")
        b.wait_eval("both buttons", "['reload','home'].every(i=>$(i).offsetWidth>0&&!$(i).disabled)", True, ui=True)
        b.eval("window.old=1")
        b.eval("$('reload').click(),1", ui=True)
        b.wait_eval("loaded again", "typeof window.old+document.title", "undefinedTwo")
        b.wait("done", lambda d: not tab(d)["loading"])
        b.eval("$('home').click(),1", ui=True)
        b.wait("home", lambda d: d["dump"]["url"] == "ingun:home" and len(d["dump"]["tabs"]) == 1)

    def in_page_address():
        b.open(site + "/spa", "Spa")
        b.wait("pushState address", lambda d: d["dump"]["url"].endswith("/spa/inner"))

    def tabs():
        b.send("new")
        b.wait("second tab", lambda d: len(d["dump"]["tabs"]) == 2)
        b.open(site + "/two", "Two")
        b.send("duplicate")
        d = b.wait("duplicate", lambda d: titles(d)[-2:] == ["Two", "Two"])
        first = d["dump"]["tabs"][0]["id"]
        b.send("pin", id=d["dump"]["tabs"][2]["id"])
        d = b.wait("pinned first", lambda d: d["dump"]["tabs"][0]["pinned"])
        b.send("pin", id=d["dump"]["tabs"][0]["id"])
        b.send("move", id=first, to=0)
        d = b.wait("moved", lambda d: d["dump"]["tabs"][0]["id"] == first)
        b.send("close")
        b.wait("closed", lambda d: len(d["dump"]["tabs"]) == 2)
        b.send("reopen")
        d = b.wait("reopened", lambda d: len(d["dump"]["tabs"]) == 3 and tab(d)["title"] == "Two")
        b.send("next")
        b.wait("next tab", lambda e: e["dump"]["active"] != d["dump"]["active"])
        b.send("nth", n=1)
        b.wait("first tab", lambda d: d["dump"]["active"] == first)
        b.send("closeOthers", id=first)
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def sleeping():
        b.open(site + "/tall", "Tall")
        b.eval("scrollTo(0,1500)")
        tall = b.dump()["dump"]["active"]
        b.send("new")
        b.open(site + "/form", "Form")
        b.send("focusPage")
        b.eval("document.getElementById('name').focus(),1")
        time.sleep(0.5)
        press("a")
        b.wait_eval("typed text", "document.getElementById('name').value", "a")
        b.send("new")
        b.wait("three tabs", lambda d: len(d["dump"]["tabs"]) == 3 and d["awake"] == 2)
        b.write({"sweep": True})
        d = b.wait("one asleep", lambda d: d["awake"] == 1)
        asleep = {t["title"]: t["asleep"] for t in d["dump"]["tabs"]}
        assert asleep["Tall"] and not asleep["Form"], f"a tab with typed text must stay awake: {asleep}"
        screenshot(shots, "sleeping-tab")
        b.send("select", id=tall)
        b.wait("awake again", lambda d: d["dump"]["active"] == tall and not tab(d)["loading"] and d["awake"] == 2)
        b.wait_eval("scroll position", "Math.round(scrollY)", 1500)
        assert b.dump()["dump"]["back"], "history from before the sleep"
        b.send("closeOthers", id=tall)
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def popups():
        b.open(site + "/auto", "Auto")
        time.sleep(1)
        d = b.dump()
        assert len(d["dump"]["tabs"]) == 1, f"a popup nobody asked for must not open: {titles(d)}"

    def bookmarks():
        b.open(site + "/", "หน้าแรกทดสอบ")
        b.send("bookmark")
        b.wait("bookmarked", lambda d: d["dump"]["bookmarked"] and d["dump"]["bookmarks"][0]["title"] == "หน้าแรกทดสอบ")
        b.wait_eval("bookmarks bar", "document.getElementById('marks').hidden", False, ui=True)
        b.wait("toolbar height", lambda d: d["top"] > 100)

    def address_bar():
        b.eval("$('url').focus(),$('url').value='แรก',$('url').dispatchEvent(new Event('input')),1", ui=True)
        b.wait_eval("suggestions", "hints.length>1&&hints[1].title", "หน้าแรกทดสอบ", ui=True)
        screenshot(shots, "suggestions")
        b.eval("$('url').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'})),$('url').blur(),1", ui=True)
        b.wait_eval("suggestions closed", "$('suggest').hidden", True, ui=True)

    def shortcuts():
        b.open(site + "/keys", "Keys")
        b.send("focusPage")
        b.eval("document.getElementById('t').focus(),1")
        time.sleep(0.5)
        press("ctrl", "k")
        b.wait("the page's own Ctrl+K", lambda d: tab(d)["title"] == "Palette")
        time.sleep(0.5)
        assert b.eval("document.activeElement===$('url')", ui=True) is False, "the address bar must not take Ctrl+K from the page"
        press("ctrl", "f")
        b.wait_eval("find bar", "$('findbar').hidden", False, ui=True)
        b.eval("closeFind(),1", ui=True)

    def edit_menu():
        b.send("focusUrl")
        time.sleep(0.5)
        b.eval("edited=$('url'),edited.value='one two',edited.setSelectionRange(0,3),1", ui=True)
        b.send("edit", do="copy")
        time.sleep(0.3)
        b.eval("edited.setSelectionRange(7,7),1", ui=True)
        b.send("edit", do="paste")
        b.wait_eval("copied and pasted", "edited.value", "one twoone", ui=True)
        b.send("edit", do="selectAll")
        b.send("edit", do="cut")
        b.wait_eval("cut", "edited.value", "", ui=True)
        b.eval(f"edited.value='{site}/two',edited.select(),1", ui=True)
        b.send("edit", do="cut")
        time.sleep(0.3)
        b.send("edit", do="pasteGo")
        b.wait("paste and go", lambda d: tab(d)["title"] == "Two")

    def printing():
        """The print page shows the page as sheets, and changes them when the options change."""
        if MAC:
            return
        if WINDOWS:
            b.open(site + "/tall", "Tall")
            b.send("print")
            b.wait_eval("sheets", "job?.nodes.length>2&&job.go.disabled===false", True, ui=True)
            b.wait_eval("picture of a sheet", "document.querySelector('.sheet img')?.naturalWidth>300", True, ui=True)
            screenshot(shots, "print")
            sheets = b.eval("job.nodes.length", ui=True)
            b.eval("job.f.turn.value='wide',job.f.turn.dispatchEvent(new Event('change')),1", ui=True)
            b.wait_eval("wide sheets", f"job.nodes.length>{sheets}&&job.nodes[0].clientWidth>job.nodes[0].clientHeight", True, ui=True)
            b.eval("job.f.which.value='some',job.f.range.value='2-3',planSheets(),job.f.printer.value=PDF_FILE,choosePrinter(),1", ui=True)
            b.wait_eval("two chosen", "job.nodes.length===2&&!job.go.disabled", True, ui=True)
            saved = root / "page.pdf"
            b.send("printing", do="save", pages=[1, 2], path=str(saved))
            b.wait("page saved as a PDF", lambda d: saved.exists() and not d["dump"]["print"])
            assert saved.read_bytes().startswith(b"%PDF")
            b.eval("drawAsk({}),1", ui=True)
            b.send("print")
            b.wait_eval("print page again", "!!job&&job.go.disabled===false", True, ui=True)
            b.send("printing", do="system")
            print_dialog("print-system")
        book = root / "book.pdf"
        book.write_bytes(make_pdf([f"Sheet {n}" for n in range(1, 13)]))
        b.send("open", url=book.as_uri())
        b.wait_eval("a PDF", "pdf&&pdf.pages.length", 12, ui=True)
        b.send("print")
        b.wait_eval("its sheets", "job?.nodes.length===12&&job.go.disabled===false", True, ui=True)
        b.wait_eval("only sheets near the screen", "document.querySelectorAll('.sheet img').length>0&&document.querySelectorAll('.sheet img').length<9", True, ui=True)
        b.eval("job.f.which.value='some',job.f.range.value='2-4, 9',job.f.range.hidden=false,planSheets(),1", ui=True)
        assert b.eval("job.chosen.join()", ui=True) == "1,2,3,8"
        screenshot(shots, "print-pdf")
        if not WINDOWS:
            press("enter")
            b.wait("printed", lambda d: not d["dump"]["print"] and d["dump"]["pdf"])
            b.wait_eval("message", "asking&&asking.kind", "note", ui=True)
            b.eval("drawAsk({}),1", ui=True)
        b.send("print")
        b.wait_eval("print page once more", "!!job", True, ui=True)
        b.send("go", text=site + "/two")
        b.wait("a new address closes it", lambda d: not d["dump"]["print"] and tab(d)["title"] == "Two")
        b.send("close")

    def printing_previews():
        """The print button of the engine's own PDF viewer opens the app's print page."""
        if not WINDOWS:
            return
        import ctypes

        press_button = """(()=>{const find=r=>{for(const n of r.querySelectorAll('*')){if(n.id==='print')return n;const f=n.shadowRoot&&find(n.shadowRoot);if(f)return f}};
            const b=self.ingunSystem&&document.querySelector('embed')&&find(document);b?.click();return !!b})()"""
        place = press_button.replace("b?.click();return !!b", "const r=b?.getBoundingClientRect();return r&&r.y>=0&&[screenX+r.x+r.width/2,screenY+r.y+r.height/2]")

        def click():
            """Clicks the button with the mouse, which only works where the tool bar is always there."""
            spot = b.eval(place, viewer=True)
            if spot:
                ctypes.windll.user32.SetCursorPos(*map(int, spot))
                time.sleep(0.5)
                for step in (2, 4):
                    ctypes.windll.user32.mouse_event(step, 0, 0, 0, 0)
                time.sleep(1)
            return spot

        across = http.server.ThreadingHTTPServer(("127.0.0.2", server.server_port), Handler)
        threading.Thread(target=across.serve_forever, daemon=True).start()

        def button(what, press_it=lambda: b.eval(press_button, viewer=True), pages=40, as_is=True):
            end = time.time() + 20
            while not press_it() and time.time() < end:
                time.sleep(0.5)
            b.wait(f"print page for {what}", lambda d: d["dump"]["print"] and d["dump"]["printsFile"] == as_is)
            b.wait_eval(f"sheets of {what}", "job?.nodes.length", pages, ui=True)
            b.wait_eval(f"picture of {what}", "document.querySelector('.sheet img')?.naturalWidth>300", True, ui=True)
            screenshot(shots, "print-" + what.replace(" ", "-"))
            b.send("printing", do="close")
            b.wait("the page again", lambda d: not d["dump"]["print"])

        b.open(site + "/preview", "Preview")
        button("a file in a page")
        button("a script", lambda: b.eval("document.getElementById('f').contentWindow.print(),1"))
        b.eval("document.getElementById('form').submit(),1")
        b.wait("a new tab", lambda d: tab(d)["title"] == "doc.pdf" and not tab(d)["loading"])
        button("a file for a form", click, as_is=False)
        b.send("close")
        b.wait("the preview", lambda d: tab(d)["title"] == "Preview")
        b.eval("made(),1")
        b.wait("a file the page made", lambda d: d["dump"]["url"].startswith("blob:") and not tab(d)["loading"])
        button("a file the page made", as_is=False)
        b.open(site + "/across", "Across")
        button("a file from another site")
        across.shutdown()
        b.open(site + "/limits", "Limits")
        time.sleep(3)
        assert b.eval(press_button, viewer=True), "no print button"
        print_dialog("print-limits")
        b.eval("document.getElementById('f').contentWindow.print(),1")
        print_dialog("print-limits-script")
        assert not b.dump()["dump"]["print"]
        b.open(site + "/two", "Two")

    def print_dialog(name, target=None):
        """The system's print dialog must open, or with a target the question of its PDF printer for a file name."""
        import ctypes

        def dialog():
            window, kind, title = ctypes.windll.user32.GetForegroundWindow(), ctypes.create_unicode_buffer(99), ctypes.create_unicode_buffer(99)
            ctypes.windll.user32.GetClassNameW(window, kind, 99)
            ctypes.windll.user32.GetWindowTextW(window, title, 99)
            return window if kind.value == "#32770" else 0, title.value

        def wait_for(what):
            end = time.time() + 15
            while not dialog()[0] and time.time() < end:
                time.sleep(0.3)
            assert dialog()[0], f"no {what}: {dialog()}"

        try:
            wait_for("dialog")
            time.sleep(1)
        finally:
            screenshot(shots, name)
        if not target:
            press("escape")
            return time.sleep(1)
        # Typed keys can get lost, a pasted name cannot.
        powershell(f"Add-Type -AssemblyName System.Windows.Forms;[System.Windows.Forms.Clipboard]::SetText('{target}');[System.Windows.Forms.SendKeys]::SendWait('^a^v{{ENTER}}')")

    def find():
        b.open(site + "/two", "Two")
        b.send("search", text="SECOND", fresh=True)
        b.wait_eval("found text", "String(getSelection())", "second")

    def zoom():
        before = b.eval("innerWidth")
        b.send("zoomIn")
        b.send("zoomIn")
        b.wait("zoom", lambda d: d["dump"]["zoom"] == 1.2)
        end = time.time() + 5
        while b.eval("innerWidth") >= before and time.time() < end:
            time.sleep(0.1)
        assert b.eval("innerWidth") < before
        b.send("zoomReset")
        b.wait("zoom reset", lambda d: d["dump"]["zoom"] == 1)

    def download():
        for name in ("file.bin", "file (1).bin"):
            b.send("open", url=site + "/file.bin")
            b.wait(name, lambda d: any(x["path"].endswith(name) and x["state"] == "done" for x in d["downloads"]))
            assert (downloads / name).stat().st_size == 5000
            b.wait("empty tab closed", lambda d: len(d["dump"]["tabs"]) == 1)
        # As on GitHub: a link that opens a new tab, which is sent on to a file.
        b.open(site + "/links", "Links")
        b.eval("document.getElementById('file').click(),1")
        b.wait("file from a new tab", lambda d: any(x["path"].endswith("file (2).bin") and x["state"] == "done" for x in d["downloads"]))
        assert (downloads / "file (2).bin").stat().st_size == 5000
        b.wait("back at the link", lambda d: len(d["dump"]["tabs"]) == 1 and tab(d)["title"] == "Links")
        # The only tab of a window: the window stays.
        b.send("new")
        b.send("closeOthers", id=b.wait("two tabs", lambda d: len(d["dump"]["tabs"]) == 2)["dump"]["active"])
        b.send("go", text=site + "/file.bin")
        b.wait("fourth file", lambda d: any(x["path"].endswith("file (3).bin") and x["state"] == "done" for x in d["downloads"]))
        b.wait("one tab stays", lambda d: len(d["dump"]["tabs"]) == 1)
        b.send("open", url="ingun:downloads")
        count = 5 if WINDOWS else 4
        b.wait_eval("download list", "document.querySelectorAll('.group .file').length", count, ui=True)
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        # The ring, the menu under the button and its row follow a download.
        b.open(site + "/two", "Two")
        b.send("open", url=site + "/slow.bin")
        server.steps.release(1)
        b.wait("slow download", lambda d: d["dump"]["downloads"] == 1)
        server.steps.release(3)
        ring = "Math.round(getComputedStyle(document.querySelector('#downloads .ring')).getPropertyValue('--turn')*10)"
        b.wait_eval("ring", ring, 4, ui=True)
        # The menu opens by itself and stays while the pointer is on it.
        b.wait_eval("menu", "document.querySelectorAll('#shelf .file').length", 5, ui=True)
        b.eval("document.getElementById('shelf').dispatchEvent(new PointerEvent('pointerenter')),1", ui=True)
        time.sleep(0.6)
        screenshot(shots, "downloads-menu")
        server.steps.release(3)
        b.wait_eval("row", "document.querySelector('#shelf .meter').style.getPropertyValue('--p')", "0.7", ui=True)
        server.steps.release(3)
        b.wait("slow file", lambda d: d["dump"]["downloads"] == 0 and d["downloads"][-1]["state"] == "done")
        assert (downloads / "slow.bin").stat().st_size == 10 * STEP
        b.wait_eval("ring gone", "document.querySelector('#downloads .ring').hidden", True, ui=True)
        # Stopping one in the middle leaves no file.
        b.send("open", url=site + "/slow.bin")
        server.steps.release(1)
        b.wait("second slow download", lambda d: d["dump"]["downloads"] == 1)
        server.steps.release(1)
        b.wait_eval("second row", "document.querySelector('#shelf .meter')?.style.getPropertyValue('--p')", "0.2", ui=True)
        b.eval("document.querySelector('#shelf .act').click(),1", ui=True)
        b.wait("stopped", lambda d: d["dump"]["downloads"] == 0 and d["downloads"][-1]["state"] == "stopped")
        server.steps.release(20)
        time.sleep(1)
        assert b.dump()["downloads"][-1]["state"] == "stopped"
        assert not (downloads / "slow (1).bin").exists()
        b.eval("document.querySelector('#shelf > button').click(),1", ui=True)
        b.wait_eval("whole list", "document.querySelectorAll('.group .file').length", count + 2, ui=True)
        assert b.eval("document.getElementById('shelf').hidden", ui=True)
        time.sleep(0.4)
        screenshot(shots, "downloads")
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def office_files():
        """Documents from links that open a tab, a connection that breaks and a program that SmartScreen does not know."""

        def fresh(n):
            # The engine asks before a page saves a second file without a click of a person.
            b.send("go", text=f"{site}/two?{n}")
            b.wait("a new page", lambda d: tab(d)["url"].endswith(f"/two?{n}") and tab(d)["title"] == "Two" and not tab(d)["loading"])

        entries = lambda d, name: [x for x in d["downloads"] if pathlib.Path(x["path"]).name == name]
        done = lambda name: b.wait(name, lambda d: [x["state"] for x in entries(d, name)] == ["done"])
        link = lambda path, more="": b.eval(f"(()=>{{const a=document.createElement('a');a.href='{path}';{more}document.body.append(a);a.click()}})(),1")
        form = lambda path: b.eval(f"(()=>{{const f=document.createElement('form');f.method='post';f.target='_blank';f.action='{path}';document.body.append(f);f.submit()}})(),1")
        for name, get in (("letter.docx", lambda p: link(p, "a.target='_blank';")), ("sheet.xlsx", link), ("old.xls", lambda p: link(p, "a.target='_blank';")), ("report.xlsx", form)):
            fresh(name)
            get("/once/" + name)
            done(name)
            assert (downloads / name).stat().st_size == 5000
            b.wait("back at the page", lambda d: len(d["dump"]["tabs"]) == 1 and tab(d)["title"] == "Two" and d["dump"]["downloads"] == 0)
        if not WINDOWS:
            return
        fresh("broken")
        link("/broken.xlsx")
        done("broken.xlsx")
        assert (downloads / "broken.xlsx").stat().st_size == 4 * STEP
        assert not entries(b.dump(), "broken (1).xlsx"), "it stays one download"
        b.send("open", url="ingun:downloads")
        row = lambda name: f"[...document.querySelectorAll('.group .file')].find(f=>f.querySelector('b').textContent==='{name}')"
        page, files = (t["id"] for t in b.wait("the list in a second tab", lambda d: len(d["dump"]["tabs"]) == 2)["dump"]["tabs"])
        for name, more in (("setup.exe", ""), ("tool.exe", "a.target='_blank';"), ("bad.exe", "")):
            b.send("select", id=page)
            b.wait("the page", lambda d: d["dump"]["active"] == page)
            fresh(name)
            link("/files/" + name, more)
            time.sleep(1.5)
            b.send("select", id=files)
            b.wait_eval(name + " waits for an answer", f"{row(name)}?.className", "file held", ui=True, timeout=30)
            screenshot(shots, "download-held-" + name[:-4])
            b.eval(f"{row(name)}.querySelectorAll('.choice')[{int(name == 'bad.exe')}].click(),1", ui=True)
            if name == "bad.exe":
                b.wait("deleted", lambda d: entries(d, name)[0]["state"] == "stopped")
                continue
            # The engine deletes the old name of this one when it ends.
            kept = "tool (1).exe" if name == "tool.exe" else name
            done(kept)
            assert (downloads / kept).read_text().startswith(name)
            assert "ZoneId=3" in open(f"{downloads / kept}:Zone.Identifier").read(), "Windows still checks it before it runs"
        time.sleep(3)
        assert not (downloads / "bad.exe").exists()
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def addons():
        # macOS does not find apps in the folder for temporary files.
        place = (pathlib.Path(tempfile.mkdtemp(prefix="ingun-e2e-", dir=pathlib.Path.home())) if MAC else root) / "apps"
        other = stand_ins(place)

        def given(what, target):
            end = time.time() + 30
            while time.time() < end:
                if other.exists() and any(target in line and what in line for line in other.read_text("utf-8").splitlines()):
                    return
                time.sleep(0.3)
            raise AssertionError(f"{what} did not get {target}: {other.read_text('utf-8') if other.exists() else 'nothing started'}")

        try:
            b.send("open", url="ingun:settings")
            b.wait_eval("the apps in the settings", "[...document.querySelectorAll('#set-apps .set')].map(r=>r.querySelector('input')?'here':'link').join()", "here,here,here,here,link", ui=True)
            b.eval("$('set-apps').scrollIntoView(),1", ui=True)
            time.sleep(0.5)
            screenshot(shots, "addons-settings")
            for name in ("song.mp3", "photos.zip"):
                b.send("open", url=site + "/files/" + name)
                b.wait(name, lambda d: any(x["path"].endswith(name) and x["state"] == "done" for x in d["downloads"]))
            b.send("open", url="ingun:downloads")
            row = lambda name: f"[...document.querySelectorAll('.group .file')].find(f=>f.textContent.includes('{name}'))"
            uses = lambda name: f"[...{row(name)}.querySelectorAll('.act use')].map(u=>u.getAttribute('href').slice(3)).join()"
            b.wait_eval("a song", uses("song.mp3"), "shield,play,pack,folder,x", ui=True)
            b.wait_eval("an archive", uses("photos.zip"), "shield,unpack,folder,x", ui=True)
            screenshot(shots, "addons-downloads")
            press = lambda name, sign: b.eval(f"{row(name)}.querySelector('[href=\"#i-{sign}\"]').closest('button').click(),1", ui=True)
            press("song.mp3", "play")
            given("media", "song.mp3")
            press("photos.zip", "unpack")
            given("compress", "photos.zip")
            press("photos.zip", "shield")
            given("antivirus", "photos.zip")
            press("song.mp3", "folder")
            given("explorer", downloads.name)
            # One that is turned off is no longer offered.
            b.send("set", key="addons_off", value=["media"])
            b.send("downloadRemove", id=next(x["id"] for x in b.dump()["downloads"] if x["path"].endswith("photos.zip")))
            b.wait_eval("without IngUn Media", uses("song.mp3"), "shield,pack,folder,x", ui=True)
            b.send("set", key="addons_off", value=[])
            # IngUn Antivirus also works by itself.
            protect(root / "apps")
            for name in ("letter.txt", "DANGER.txt"):
                b.send("open", url=site + "/files/" + name)
            verdict = lambda name: next((x["verdict"] for x in b.dump()["downloads"] if x["path"].endswith(name)), "")
            b.wait("a clean file", lambda d: verdict("letter.txt") == "clean")
            b.wait("a threat", lambda d: verdict("DANGER.txt") == "taken Test.Danger")
            assert (downloads / "letter.txt").exists() and not (downloads / "DANGER.txt").exists()
            b.wait_eval("the verdict in the list", f"{row('DANGER.txt')}.querySelector('em')?.className", "taken", ui=True)
            screenshot(shots, "addons-checked")
            b.send("go", text="https://www.threat.ingun.example/")
            b.wait("a site on the newer list", lambda d: d["dump"]["problem"] == "crime")
            # It scans sites that no list knows, by their names and by what their pages ask for.
            why = lambda d: d["dump"]["problem"] == "crime" and d["dump"]["why"]
            b.open(site + "/two", "Two")
            b.send("go", text="https://kasikornbank-login.example/")
            b.wait("a name that pretends", lambda d: why(d) == {"why": "fake", "name": "Kasikorn", "site": "kasikornbank.com"})
            b.wait_eval("the real one", "document.querySelector('.real b')?.textContent", "kasikornbank.com", ui=True)
            screenshot(shots, "scan-name")
            b.eval("$('leaveCrime').click(),1", ui=True)
            b.wait("back from it", lambda d: tab(d)["title"] == "Two" and not d["dump"]["problem"] and not tab(d)["loading"])
            for page, want in [("shop", None), ("login", {"why": "fake", "name": "Facebook", "site": "facebook.com"}), ("robot", {"why": "command"}), ("password", {"why": "open"})]:
                b.send("go", text=f"{site}/scan-{page}")
                if not want:
                    b.wait("an honest page", lambda d: tab(d)["title"] == "Shop" and not tab(d)["loading"])
                    time.sleep(1)
                    assert not b.dump()["dump"]["problem"]
                    continue
                b.wait("the page about " + page, lambda d: why(d) == want)
                if page == "robot":
                    screenshot(shots, "scan-page")
                if page != "password":
                    b.wait_eval("a way out", "!!$('leaveCrime')", True, ui=True)
                    b.eval("$('leaveCrime').click(),1", ui=True)
                    b.wait("back from " + page, lambda d: not d["dump"]["problem"] and tab(d)["title"] == "Shop" and not tab(d)["loading"])
            b.wait_eval("a way past it", "$('passCrime')?.offsetWidth>0", True, ui=True)
            b.eval("$('passCrime').click(),1", ui=True)
            b.wait("the page after all", lambda d: not d["dump"]["problem"] and tab(d)["title"] == "Old forum" and not tab(d)["loading"])
            time.sleep(1)
            assert not b.dump()["dump"]["problem"]
            rules(root / "apps", True)
            b.send("go", text="https://93.184.216.34/")
            b.wait("a number", lambda d: why(d) == {"why": "number"})
            b.send("go", text="https://www.threat.ingun.example/")
            b.wait("no way past with strict protection", lambda d: why(d) == {"why": "listed", "strict": True})
            b.wait_eval("only one way out", "[!!$('leaveCrime'),!!$('passCrime')].join()", "true,false", ui=True)
            b.send("passCrime")
            time.sleep(1)
            assert b.dump()["dump"]["problem"] == "crime"
            rules(root / "apps", False)
            b.send("set", key="addons_off", value=["antivirus"])
            b.eval("$('leaveCrime').click(),1", ui=True)
            b.wait("back", lambda d: not d["dump"]["problem"])
            b.send("go", text="https://two.example/")
            time.sleep(1)
            assert b.dump()["dump"]["problem"] != "crime"
            b.send("set", key="addons_off", value=[])
            for x in b.dump()["downloads"]:
                if x["path"].endswith(("letter.txt", "DANGER.txt")):
                    b.send("downloadRemove", id=x["id"])
            if WINDOWS:
                # It also decides about programs that SmartScreen holds back, in the same tab and from one that the engine closes.
                blank = "a.target='_blank';"
                last = lambda d: (pathlib.Path(d["downloads"][-1]["path"]), d["downloads"][-1]["state"], d["downloads"][-1]["verdict"])
                for name, more, ask, end in (("safe.exe", "", False, "done"), ("safe2.exe", blank, False, "done"), ("DANGER.exe", "", False, "done"), ("DANGER2.exe", blank, False, "done"), ("asked.exe", "", True, "active")):
                    b.send("set", key="ask_programs", value=ask)
                    b.send("go", text=f"{site}/two?{name}")
                    b.wait("a new page", lambda d: tab(d)["url"].endswith("/two?" + name) and tab(d)["title"] == "Two" and not tab(d)["loading"])
                    count = len(b.dump()["downloads"])
                    b.eval(f"(()=>{{const a=document.createElement('a');a.href='/files/{name}';{more}document.body.append(a);a.click()}})(),1")
                    d = b.wait(name + " starts", lambda d: len(d["downloads"]) == count + 1)
                    if ask:
                        b.send("open", url="ingun:downloads")
                        b.wait_eval("the question", f"{row(name)}?.className", "file held", ui=True, timeout=30)
                        b.eval(f"{row(name)}.querySelectorAll('.choice')[1].click(),1", ui=True)
                        b.wait("deleted", lambda d: last(d)[1] == "stopped")
                    else:
                        want = "taken Test.Danger" if "DANGER" in name else "clean"
                        d = b.wait(name + " is decided", lambda d: last(d)[1:] == (end, want))
                        assert last(d)[0].exists() == (want == "clean"), last(d)
                    b.send("downloadRemove", id=d["downloads"][-1]["id"])
                    b.wait("removed", lambda d: len(d["downloads"]) == count)
                b.send("set", key="ask_programs", value=False)
        finally:
            remove_stand_ins(place)
            if MAC:
                shutil.rmtree(place.parent, ignore_errors=True)
                subprocess.run(["osascript", "-e", f'tell application "System Events" to set frontmost of (first process whose unix id is {b.process.pid}) to true'], check=True, timeout=30)
        b.send("downloadRemove", id=next(x["id"] for x in b.dump()["downloads"] if x["path"].endswith("song.mp3")))
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def downloader():
        # macOS does not find apps in the folder for temporary files.
        place = (pathlib.Path(tempfile.mkdtemp(prefix="ingun-e2e-", dir=pathlib.Path.home())) if MAC else root) / "apps"
        app = Downloader(place)
        earlier = set(downloads.iterdir())
        last = lambda d: d["downloads"][-1]
        waiting = "document.querySelectorAll('.group .file.asking').length"

        def rest():
            # What is left of the slow files, and none of it for the next one.
            server.steps.release(20)
            time.sleep(1)
            while server.steps.acquire(blocking=False):
                pass

        def fetch(path="/slow.bin"):
            count = len(b.dump()["downloads"])
            if path == "/slow.bin":
                server.steps.release(1)
            b.eval(f"(()=>{{const a=document.createElement('a');a.href='{path}';document.body.append(a);a.click()}})(),1")
            return b.wait(path, lambda d: len(d["downloads"]) == count + 1)

        def page(n):
            b.send("go", text=f"{site}/two?{n}")
            b.wait(n, lambda d: tab(d)["url"] == f"{site}/two?{n}" and tab(d)["title"] == "Two" and not tab(d)["loading"])

        try:
            # The first download raises the question and goes on meanwhile. With "always" it goes to the app.
            rest()
            page("ask")
            b.send("select", id=b.dump()["dump"]["active"])
            fetch()
            b.wait_eval("the question", "$('ask').hidden?0:$('ask').querySelectorAll('button').length", 3, ui=True)
            time.sleep(0.5)
            screenshot(shots, "downloader-question")
            assert not app.jobs.exists(), "nothing goes to the app before the answer"
            b.eval("$('ask').querySelectorAll('button')[0].click(),1", ui=True)
            b.wait_eval("no question", "$('ask').hidden", True, ui=True)
            end = time.time() + 20
            while time.time() < end and (not app.jobs.exists() or len(app.jobs.read_text("utf-8").splitlines()) < 4):
                time.sleep(0.2)
            jobs = [json.loads(l) for l in app.jobs.read_text("utf-8").splitlines()[1::2]]
            assert sorted(j["kind"] for j in jobs) == ["file", "state"], jobs
            job = next(j for j in jobs if j["kind"] == "file")
            assert job["url"] == site + "/slow.bin" and job["page"] == site + "/two?ask" and job["referrer"] == site + "/two?ask", job
            assert job["name"].startswith("slow") and job["size"] == 10 * STEP and "Mozilla" in job["userAgent"] and not job["private"] and not job["token"], job
            assert next(j for j in jobs if j["kind"] == "state")["default"] is True
            app.say("accepted", token="t0ken")
            b.wait("given", lambda d: last(d)["state"] == "given" and d["dump"]["downloads"] == 0)
            assert not pathlib.Path(last(b.dump())["path"]).exists()
            rest()
            # The next one waits for the app, with the token and the cookies that scripts cannot see.
            b.open(site + "/watch", "Watch")
            fetch("/file.bin")
            job = app.heard(3)
            assert job["token"] == "t0ken" and "ticket=yes" in job["cookie"] and job["title"] == "Watch", job
            time.sleep(6 if WINDOWS else 1)
            b.send("open", url="ingun:downloads")
            b.wait_eval("a row that waits", waiting, 1, ui=True)
            screenshot(shots, "downloader-waiting")
            assert not list(downloads.glob("file*.bin")) or not pathlib.Path(last(b.dump())["path"]).stat().st_size == 0
            before = {p.name for p in downloads.iterdir()}
            app.say("browser")
            rest()
            d = b.wait("the browser goes on", lambda d: last(d)["state"] == "done")
            saved = pathlib.Path(last(d)["path"])
            assert saved.stat().st_size == 5000 and saved.name not in before, saved
            for t in b.dump()["dump"]["tabs"][1:]:
                b.send("close", id=t["id"])
            # A file that the user does not want after all, from a link that opens a tab.
            b.open(site + "/links", "Links")
            files = {p.name for p in downloads.iterdir()}
            b.eval("document.getElementById('file').click(),1")
            job = app.heard(4)
            assert job["url"].endswith(("/file.bin", "/moved")) and job["page"] == site + "/links", job
            app.say("cancelled")
            b.wait("cancelled", lambda d: last(d)["state"] == "stopped" and len(d["dump"]["tabs"]) == 1)
            b.eval("document.getElementById('file').click(),1")
            app.heard(5)
            app.say("browser")
            d = b.wait("the same link in the browser", lambda d: last(d)["state"] == "done")
            assert pathlib.Path(last(d)["path"]).stat().st_size == 5000 and pathlib.Path(last(d)["path"]).name not in files
            # Forms cannot be asked again, so they stay here.
            count = len(app.jobs.read_text("utf-8").splitlines()) // 2
            page("form")
            b.eval("(()=>{const f=document.createElement('form');f.method='post';f.action='/file.bin';document.body.append(f);f.submit()})(),1")
            size = len(b.dump()["downloads"])
            b.wait("a file from a form", lambda d: len(d["downloads"]) >= size and last(d)["state"] == "done" and last(d)["url"].endswith("/file.bin"))
            app.heard(count)
            # Stopping takes the question back.
            page("stop")
            fetch()
            app.heard(count + 1)
            b.send("downloadStop", id=last(b.dump())["id"])
            b.wait("stopped", lambda d: last(d)["state"] == "stopped")
            rest()
            app.say("accepted")
            time.sleep(1.5)
            assert app.answer.exists(), "the app is still asking"
            app.answer.unlink()
            # Private windows keep their downloads.
            b.send("private")
            b.wait("private window", lambda d: d["windows"] == 2 and d["dump"]["private"])
            page("private")
            fetch("/file.bin")
            b.wait("saved by the browser", lambda d: last(d)["state"] == "done")
            b.send("closeWindow")
            b.wait("one window", lambda d: d["windows"] == 1)
            app.heard(count + 1)
            # Only the user turns it on: the app can do no more than raise the question.
            b.send("set", key="downloader", value="no")
            b.send("downloader", do="choose")
            assert app.heard(count + 2)["default"] is False
            home = root / "apps" / "downloader-home"
            home.mkdir(parents=True)
            (home / "browser.json").write_text(json.dumps({"v": 1, "wants": "default", "at": int(time.time())}))
            b.send("window")
            b.wait("a second window", lambda d: d["windows"] == 2)
            b.wait_eval("the question again", "$('ask').hidden?0:$('ask').querySelectorAll('button').length", 3, ui=True)
            assert not (home / "browser.json").exists()
            b.eval("$('ask').querySelectorAll('button')[1].click(),1", ui=True)
            app.heard(count + 3)
            b.send("closeWindow")
            b.wait("one window", lambda d: d["windows"] == 1)
            # Videos, also in frames inside frames. Nothing goes to the app until the user picks one.
            b.open(site + "/watch", "Watch")
            b.wait("both videos", lambda d: d["dump"]["media"] == 2)
            time.sleep(0.5)
            screenshot(shots, "downloader-videos")
            app.heard(count + 3)
            b.send("mediaGet", url="https://elsewhere.example/a.mp4")
            b.send("mediaGet", url=site + "/live/master.m3u8")
            job = app.heard(count + 4)
            assert (job["kind"], job["page"], job["title"], job["referrer"]) == ("media", site + "/watch", "Watch", site + "/inner"), job
            assert "ticket=yes" in job["cookie"], job
            app.say("browser")
            b.wait_eval("the user hears about it", "$('ask').textContent.includes('IngUn Downloader')", True, ui=True)
            b.eval("$('ask').querySelector('button').click(),1", ui=True)
            b.send("open", url="ingun:settings")
            b.wait_eval("the setting", "$('downloaderSetting')?.value", "choose", ui=True)
            b.eval("$('set-apps').scrollIntoView(),1", ui=True)
            time.sleep(0.5)
            screenshot(shots, "downloader-settings")
            b.send("downloader", do="no")
            b.send("close")
            b.wait("no longer offered", lambda d: d["dump"]["url"] == site + "/watch" and d["dump"]["media"] == 0)
        finally:
            # A failure here must not hold back the downloads of the steps after it.
            b.send("downloader", do="no")
            for x in b.dump()["downloads"]:
                if x["state"] == "active":
                    b.send("downloadStop", id=x["id"])
            time.sleep(1)
            app.remove()
            if MAC:
                shutil.rmtree(place.parent, ignore_errors=True)
        # Later steps count on the names that are taken.
        for file in set(downloads.iterdir()) - earlier:
            file.unlink()
        for x in b.dump()["downloads"]:
            if not pathlib.Path(x["path"]).exists() or x["path"].split("/")[-1].split("\\")[-1].startswith("slow") or x["state"] != "done":
                b.send("downloadRemove", id=x["id"])
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

    def ask_where():
        other = downloads / "other"
        other.mkdir()
        b.send("set", key="ask_where", value=True)

        def fetch(path):
            b.send("open", url=site + "/file.bin")
            b.wait(str(path), lambda d: any(x["path"] == str(path) and x["state"] == "done" for x in d["downloads"]))
            assert path.stat().st_size == 5000
            b.wait("empty tab closed", lambda d: len(d["dump"]["tabs"]) == 1)

        (other / "mine.bin").write_text("old")
        b.send("nextPick", path=str(other / "mine.bin"))
        fetch(other / "mine.bin")
        # The next one starts in the same folder.
        fetch(other / "file.bin")
        # A file that is not wanted after all.
        count = len(b.dump()["downloads"])
        b.send("nextPick", path=None)
        b.send("open", url=site + "/file.bin")
        time.sleep(2)
        d = b.wait("nothing left", lambda d: len(d["dump"]["tabs"]) == 1 and d["dump"]["downloads"] == 0)
        assert len(d["downloads"]) == count, d["downloads"]
        assert not (other / "file (1).bin").exists()
        left = [p.name for p in (pathlib.Path.home() / "Downloads").glob("*") if p.name.startswith("file") or p.suffix == ".crdownload"]
        assert not left, left
        # The download folder is still the old one.
        b.send("set", key="ask_where", value=False)
        fetch(next(p for p in (downloads / f"file ({n}).bin" for n in range(1, 99)) if not p.exists()))

    def blocking():
        b.open(site + "/ads", "Ads")
        b.wait_eval("blocked script", "window.result", "failed")
        assert server.ads == 0, "the request must not leave the browser"
        b.send("blockHere")
        b.wait("allowed here", lambda d: not d["dump"]["blockHere"] and not tab(d)["loading"])
        b.wait_eval("allowed script", "window.result", "loaded")
        b.send("blockHere")
        b.wait("blocked again", lambda d: d["dump"]["blockHere"] and not tab(d)["loading"])
        b.wait_eval("blocked script again", "window.result", "failed")

    def gambling():
        b.open(site + "/news", "News")
        b.wait_eval("only what belongs to the page", "shown()", "text,plain,other,wrap")
        assert b.eval("window.open('https://ufa168.example/')===null") is True, "pages must not open gambling sites"
        assert b.dump()["dump"]["problem"] == "", "a frame of the page is no reason to leave it"
        screenshot(shots, "gambling")
        for name, want in [("everything with blocking off", "text,plain,other,box,wrap,counted,short,wall,talk,frame,late"), ("hidden again", "text,plain,other,wrap")]:
            b.eval("window.old=1")
            b.send("blockHere")
            b.wait_eval(name + " after loading again", "window.old?'':shown()", want)
        b.wait("loaded", lambda d: not tab(d)["loading"])
        # Asked before a gambling site opens, by its name and by what its page says. This has to come before the step
        # that lets the server's address through.
        stopped = lambda d: d["dump"]["problem"] == "crime" and d["dump"]["why"]["why"] == "gambling"
        ways = [f"{site}/scan-bet"]
        if not MAC:
            # Such names lead to this computer, but not on macOS.
            ways.append(site.replace("127.0.0.1", "slot99.localhost") + "/one")
        for way in ways:
            b.open(site + "/two", "Two")
            b.eval(f"location.href='{way}',1")
            b.wait("warning at " + way, stopped)
            b.wait_eval("way past it", "!!$('passCrime')", True, ui=True)
            screenshot(shots, "gambling-warning")
            b.eval("$('leaveCrime').click(),1", ui=True)
            b.wait("back", lambda d: tab(d)["title"] == "Two" and not d["dump"]["problem"] and not tab(d)["loading"])
        b.send("go", text=f"{site}/scan-bet-news")
        b.wait("news", lambda d: tab(d)["title"].startswith("ตำรวจ") and not tab(d)["loading"])
        time.sleep(2)
        assert not b.dump()["dump"]["problem"], "news about gambling is no gambling site"
        b.send("set", key="gambling", value=False)
        b.send("go", text=ways[-1])
        b.wait("open without the question", lambda d: d["dump"]["url"] == ways[-1] and not tab(d)["loading"] and not d["dump"]["problem"])
        time.sleep(2)
        assert not b.dump()["dump"]["problem"]
        b.send("set", key="gambling", value=True)
        b.open(site + "/two", "Two")

    def crime():
        b.open(site + "/two", "Two")
        b.send("go", text="https://crime.ingun.example/login")
        b.wait("warning", lambda d: d["dump"]["problem"] == "crime" and d["dump"]["url"].startswith("https://crime.ingun.example"))
        b.wait_eval("its page", "!!$('leaveCrime')", True, ui=True)
        screenshot(shots, "crime")
        b.eval("$('leaveCrime').click(),1", ui=True)
        b.wait("back", lambda d: tab(d)["title"] == "Two" and not d["dump"]["problem"] and not tab(d)["loading"])
        b.eval("location.href='http://www.crime.ingun.example/',1")
        b.wait("warning after a link", lambda d: d["dump"]["problem"] == "crime")
        b.wait_eval("way past it", "!!$('passCrime')", True, ui=True)
        b.eval("$('passCrime').click(),1", ui=True)
        b.wait("let through", lambda d: d["dump"]["problem"] != "crime" and "crime" in d["dump"]["url"])
        time.sleep(1)
        assert b.dump()["dump"]["problem"] != "crime"
        b.open(site + "/two", "Two")

    def capture():
        b.open(site + "/tall", "Tall")
        width, height, ratio = b.eval("innerWidth"), b.eval("document.documentElement.scrollHeight"), b.eval("devicePixelRatio")
        for full, kind, name in ((True, "png", "Tall.png"), (True, "pdf", "Tall.pdf"), (False, "png", "Tall (1).png")):
            b.send("capture", full=full, **{"as": kind})
            b.wait(name, lambda d: any(x["path"].endswith(name) and x["state"] != "active" for x in d["downloads"]), 40)
            data = (downloads / name).read_bytes()
            if kind == "pdf":
                assert data.startswith(b"%PDF"), data[:20]
                continue
            size = int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")
            print(f"  {name}: {size[0]} x {size[1]} pixels, page {width} x {height} at {ratio}", flush=True)
            assert (size[1] > size[0] * height / width * 0.95) == full and size[0] >= width * 0.95, size
        b.wait_eval("message", "asking&&asking.kind==='saved'&&asking.ok", True, ui=True)
        screenshot(shots, "capture")
        b.eval("drawAsk({}),1", ui=True)

    def pdf():
        file = root / "คู่มือ.pdf"
        file.write_bytes(PDF)
        if MAC:
            b.send("open", url=file.as_uri())
            b.wait("PDF in the system's viewer", lambda d: d["dump"]["url"].endswith(".pdf") and not tab(d)["loading"])
            time.sleep(2)
            screenshot(shots, "pdf")
            return b.send("close")
        awake = b.dump()["awake"]
        b.send("open", url=file.as_uri())
        d = b.wait("PDF tab", lambda d: d["dump"]["pdf"] and tab(d)["title"] == "คู่มือ.pdf")
        assert d["awake"] == awake, "a PDF needs no web view"
        b.wait_eval("pages", "pdf&&pdf.pages.length", 40, ui=True)
        b.wait_eval("first page drawn", "[...document.querySelectorAll('#leaf0 img')].map(i=>i.naturalWidth>300&&i.complete).join()", "true", ui=True)
        b.wait_eval("text", "document.querySelector('#leaf0 .words')?.innerText.trim()", "Page number 1", ui=True)
        assert b.eval("document.querySelectorAll('.leaf img').length", ui=True) < 8, "only pages near the screen are drawn"
        screenshot(shots, "pdf")
        b.eval("$('findbar').hidden=false,$('findtext').value='number 33',find(false,true),1", ui=True)
        b.wait_eval("found", "pdf.found.length===1&&currentLeaf()", 32, ui=True)
        b.wait_eval("marked", "document.querySelectorAll('#leaf32 mark.now').length", 1, ui=True)
        screenshot(shots, "pdf-find")
        b.eval("closeFind(),showPdfPage(0),1", ui=True)
        b.wait_eval("link", "document.querySelectorAll('#leaf0 .words a').length", 1, ui=True)
        b.eval("document.querySelector('#leaf0 .words a').click(),1", ui=True)
        b.wait_eval("link followed", "currentLeaf()>37", True, ui=True)
        edit_pdf(file)
        width = b.eval("$('leaf0').clientWidth", ui=True)
        b.send("zoomIn")
        b.wait_eval("zoomed", f"$('leaf0').clientWidth>{width}", True, ui=True)
        if WINDOWS:
            # Enter alone has to print, here into a new PDF file.
            short, printed = root / "short.pdf", root / "printed.pdf"
            short.write_bytes(make_pdf(["Sheet 1", "Sheet 2"]))
            b.send("open", url=short.as_uri())
            b.wait_eval("two pages", "pdf&&pdf.pages.length", 2, ui=True)
            powershell("(Get-CimInstance Win32_Printer -Filter \"Name='Microsoft Print to PDF'\")|Invoke-CimMethod -MethodName SetDefaultPrinter|Out-Null")
            b.send("print")
            b.wait_eval("ready to print", "job?.nodes.length===2&&job.go.disabled===false&&job.f.printer.value", "Microsoft Print to PDF", ui=True)
            press("enter")
            print_dialog("print-enter", printed)
            end = time.time() + 40
            while not (printed.exists() and printed.stat().st_size > 1000) and time.time() < end:
                time.sleep(0.5)
            assert printed.exists(), "Enter printed nothing"
            time.sleep(2)
            b.send("open", url=printed.as_uri())
            b.wait_eval("printed pages", "pdf&&pdf.pages.length", 2, ui=True)
            screenshot(shots, "printed")
            b.send("close")
            b.send("close")
        b.send("close")
        b.send("open", url=site + "/links")
        b.wait("links", lambda d: tab(d)["title"] == "Links")
        if WINDOWS:
            b.eval("document.getElementById('pdf').click(),1")
            b.wait("PDF from the web", lambda d: d["dump"]["pdf"] and tab(d)["title"] == "doc.pdf" and d["dump"]["url"].endswith("/doc.pdf"))
            b.wait_eval("its pages", "pdf&&pdf.pages.length", 40, ui=True)
            assert not any(x["path"].endswith("doc.pdf") for x in b.dump()["downloads"])
            b.send("back")
            b.wait("back to the page", lambda d: tab(d)["title"] == "Links" and not d["dump"]["pdf"])
            shown = lambda d: d["dump"]["pdf"] and tab(d)["title"] == "doc.pdf"
            b.send("open", url=site + "/doc.pdf")
            b.wait("PDF as the first page of a tab", shown)
            b.send("close")
            b.wait("links again", lambda d: tab(d)["title"] == "Links" and not tab(d)["loading"])
            b.eval("document.getElementById('blank').focus(),1")
            b.send("focusPage")
            time.sleep(0.5)
            press("enter")
            b.wait("PDF from a link to a new tab", lambda d: d["dump"]["pdf"] and "paper" in tab(d)["title"])
            b.send("close")
            b.wait("links once more", lambda d: tab(d)["title"] == "Links")
        b.wait("page ready", lambda d: not tab(d)["loading"])
        b.eval("document.getElementById('saved').click(),1")
        b.wait("PDF download", lambda d: any(x["path"].endswith("saved.pdf") and x["state"] == "done" for x in d["downloads"]))
        b.send("close")

    def pdf_reload():
        """Loading a PDF again shows what is in the file now, not what was there when it was opened."""
        def shows(edition):
            b.wait_eval(f"text of edition {edition}", "document.querySelector('#leaf0 .words')?.innerText.trim()", f"Edition {edition}", ui=True)
            shape = "(i=>i?.complete&&i.naturalWidth>0?i.naturalWidth>i.naturalHeight:null)(document.querySelector('%s img'))"
            for place in ("#leaf0", ".thumb"):
                b.wait_eval(f"picture of edition {edition}", shape % place, edition % 2 == 0, ui=True)

        server.edition = 1
        b.send("open", url=site + "/report.pdf")
        b.wait("report", lambda d: d["dump"]["url"].endswith("/report.pdf") and not tab(d)["loading"])
        for edition, how in enumerate(("reload", "hardReload"), 2):
            if WINDOWS:
                shows(edition - 1)
            before, server.edition = server.reports, edition
            b.send(how)
            b.wait(f"the file asked for again by {how}", lambda d: server.reports > before and not tab(d)["loading"])
            if WINDOWS:
                shows(edition)
        if WINDOWS:
            # WebKit takes its own copy for a frame even then.
            b.open(site + "/report", "Report")
            time.sleep(1)
            before = server.reports
            b.send("hardReload")
            b.wait("the file in a page asked for again", lambda d: server.reports > before)
        b.send("close")
        if not MAC:
            file = root / "report.pdf"
            file.write_bytes(make_report(1))
            b.send("open", url=file.as_uri())
            shows(1)
            file.write_bytes(make_report(2))
            b.send("reload")
            shows(2)
            b.send("close")

    def edit_pdf(file):
        """Pages come in from another file, go, change places and end up in new files."""
        extra = json.dumps(base64.b64encode(make_pdf(["Extra one", "Extra two"])).decode())
        first = "pdf.pages.map(p=>p[1]).join()"
        b.wait_eval("thumbnails", "document.querySelectorAll('.thumb img').length>2&&document.querySelectorAll('.thumb img').length<25", True, ui=True)
        b.eval("pickThumb(3,{}),pickThumb(39,{shiftKey:true}),deletePicked(),1", ui=True)
        b.wait_eval("pages deleted", first, "0,1,2", ui=True)
        # As when files are dragged from the desktop to between the first two thumbnails.
        b.eval(
            f"{{const d=new DataTransfer();d.items.add(new File([Uint8Array.from(atob({extra}),c=>c.charCodeAt(0))],'extra.pdf'));d.items.add(new File(['no'],'no.pdf'));"
            "const r=pdf.side.nodes[1].getBoundingClientRect();pdf.side.nodes[1].dispatchEvent(new DragEvent('drop',{dataTransfer:d,clientY:r.top+4,bubbles:true,cancelable:true}))};1",
            ui=True,
        )
        b.wait_eval("pages added", first, "0,0,1,1,2", ui=True)
        b.wait_eval("a file that is no PDF", "asking&&asking.bad&&pdf.queue.length===0&&!pdf.adding", True, ui=True)
        b.eval("showPdfPage(1),1", ui=True)
        b.wait_eval("text of the added page", "document.querySelector('#leaf1 .words')?.innerText.trim()", "Extra one", ui=True)
        b.eval("drawAsk({}),pickThumb(0,{}),pickThumb(2,{ctrlKey:true}),1", ui=True)
        screenshot(shots, "pdf-edit")
        b.eval("undoPdf(),1", ui=True)
        b.wait_eval("undone", first, "0,1,2", ui=True)
        b.eval("setPages([pdf.pages[2],pdf.pages[0]]),1", ui=True)
        b.wait_eval("moved", first, "2,0", ui=True)
        part, whole = root / "part.pdf", root / "whole.pdf"
        b.send("pdf", do="export", pages=[0], path=str(part))
        b.wait("part saved", lambda d: part.exists())
        # Closing asks first, and saving leads on to what was asked for.
        b.wait("edited", lambda d: d["dump"]["edited"])
        before = len(b.dump()["dump"]["tabs"])
        b.send("close")
        b.wait_eval("question about the changes", "$('modal')?.open", True, ui=True)
        screenshot(shots, "pdf-unsaved")
        assert len(b.dump()["dump"]["tabs"]) == before
        b.eval("$('modal').remove(),1", ui=True)
        b.send("pdf", do="export", path=str(whole))
        b.wait_eval("the new file", "pdf&&pdf.pages.length===2&&!pdf.edited&&state.url.endsWith('whole.pdf')", True, ui=True)
        b.wait_eval("its first page", "document.querySelector('#leaf0 .words')?.innerText.trim()", "Page number 3", ui=True)
        for path, there, gone in ((part, b"number 3)", b"number 1)"), (whole, b"number 1)", b"number 40)")):
            data = pdf_text(path)
            assert there in data and gone not in data, f"{path.name}: a deleted page is still in the file"
        b.send("go", text=file.as_uri())
        b.wait_eval("the old file", "pdf&&pdf.pages.length", 40, ui=True)

    def account():
        """Makes an account, saves a login from a page, fills it in, and brings it back from a backup."""
        ui = lambda script: b.eval(script + ",1", ui=True)
        ask = lambda what, **more: b.send("account", do=what, **more)
        state = lambda want: b.wait_eval(f"account {want}", "account&&!account.busy&&account.state", want, ui=True)
        b.send("open", url="ingun:account")
        state("none")
        b.wait_eval("allow it first", "!$('page').querySelector('form')&&!!$('page').querySelector('.go')", True, ui=True)
        ui("$('page').querySelector('.go').click()")
        b.wait_eval("the question again", "!!$('consentYes')&&!$('consent').hidden", True, ui=True)
        ui("$('consentYes').click()")
        b.wait_eval("a form for a new account", "!!$('page').querySelector('form')&&$('consent').hidden", True, ui=True)
        screenshot(shots, "account-new")
        ui("$('page').querySelector('form').inputs.name.value='แมว'")
        ui("['password','again'].forEach(k=>$('page').querySelector('form').inputs[k].value='correct horse')")
        ui("$('page').querySelector('form button.go').click()")
        b.wait_eval("recovery code", "account&&account.code&&account.code.length", 39, ui=True)
        code = b.eval("account.code", ui=True)
        screenshot(shots, "account-code")
        ui(f"$('page').querySelector('form').inputs.last.value='{code[-4:]}'")
        ui("$('page').querySelector('form button.go').click()")
        b.wait_eval("code confirmed", "account.code", None, ui=True)
        assert "แมว" in (profile / "account.ingun").read_text("utf-8")

        b.open(site + "/login", "Login")
        b.eval("document.querySelector('[name=login]').focus(),1")
        b.send("focusPage")
        time.sleep(0.5)
        for key in ["m", "e"]:
            press(key)
        b.wait_eval("typed name", "document.querySelector('[name=login]').value", "me")
        b.eval("document.querySelector('[name=p]').focus(),1")
        for key in ["s", "3", "c"]:
            press(key)
        b.wait_eval("typed password", "document.querySelector('[name=p]').value", "s3c")
        b.eval("document.getElementById('go').click(),1")
        b.wait("signed in", lambda d: tab(d)["title"] == "Welcome")
        b.wait_eval("offer to save", "asking&&asking.kind+asking.user", "saveme", ui=True)
        screenshot(shots, "save-login")
        ui("$('ask').requestSubmit()")
        b.open(site + "/login", "Login")
        b.wait("key button", lambda d: d["dump"]["login"] == "ready")
        b.send("fill")
        b.wait_eval("filled in", "[...document.querySelectorAll('input')].map(i=>i.value).join()", "me,s3c")
        b.send("account", do="lock")
        b.wait("locked", lambda d: d["dump"]["login"] == "locked")
        b.open(site + "/login?2", "Login")
        b.wait("key button while locked", lambda d: d["dump"]["login"] == "locked")
        b.send("fill")
        b.wait_eval("asks for the password", "asking&&asking.kind", "unlock", ui=True)
        screenshot(shots, "unlock-bar")
        ui("$('ask').querySelector('input').value='wrong horse',$('ask').requestSubmit()")
        b.wait_eval("refused", "!!$('ask').querySelector('.bad')", True, ui=True)
        ui("$('ask').querySelector('input').value='correct horse',$('ask').requestSubmit()")
        b.wait_eval("filled in after unlocking", "[...document.querySelectorAll('input')].map(i=>i.value).join()", "me,s3c")

        b.send("open", url="ingun:account")
        state("open")
        ask("importPasswords", file="name,url,username,password\\nx,https://import.example/login,u,p\\n".replace("\\n", "\n"))
        ask("put", kind="key", site="Vercel API", secret="key-1", note="")
        b.wait_eval("three entries", "account.entries.length", 3, ui=True)
        ask("reveal", entry=1)
        b.wait_eval("shown password", "$('entry1').querySelector('code')&&$('entry1').querySelector('code').textContent", "s3c", ui=True)
        ask("backupTo", folder=str(root))
        b.wait_eval("backup", "!!account.backup&&!account.backupError", True, ui=True)
        screenshot(shots, "account")
        backup = next(root.glob("*.ingun")).read_text("utf-8")
        # Each of these has a character that Base64 lacks. Something short such as "s3c" turns up in it by chance.
        for text in ("key-1", "import.example", "127.0.0.1"):
            assert text not in backup, f"the backup must be encrypted, but shows {text}"
        ask("delete")
        state("none")
        assert not (profile / "account.ingun").exists()
        ask("restore", file=backup, secret="wrong horse")
        time.sleep(1)
        state("none")
        ask("restore", file=backup, secret=code.lower(), **{"with": "code"})
        state("open")
        b.wait_eval("restored entries", "account.entries.length", 3, ui=True)
        ask("backupTo", folder=str(root))
        b.wait_eval("second backup", "!!account.backup&&!account.backupError", True, ui=True)
        b.send("close")

    def stop_keeping():
        def ui(script):
            b.eval(script + ",1", ui=True)

        b.send("open", url="ingun:settings")
        b.wait_eval("setting", "!!$('consentSetting')&&$('consentSetting').checked", True, ui=True)
        b.send("consent", do="no")
        ui("$('consentSetting').click()")
        b.wait_eval("warning", "!$('consent').hidden&&$('consentDelete').disabled", True, ui=True)
        assert (profile / "account.ingun").exists(), "nothing is deleted without the user's word"
        assert "แมว" in b.eval("$('consent').textContent", ui=True)
        screenshot(shots, "stop-keeping")
        ui("$('consentKeep').click()")
        b.wait_eval("nothing changed", "$('consent').hidden&&$('consentSetting').checked", True, ui=True)
        ui("$('consentSetting').click()")
        ui("$('consentAgree').click()")
        b.wait_eval("agreed", "$('consentDelete').disabled", False, ui=True)
        ui("$('consentDelete').click()")
        d = b.wait("off", lambda d: d["dump"]["consent"]["value"] == "no")
        assert not d["dump"]["consent"]["account"] and not (profile / "account.ingun").exists()
        assert len(list(root.glob("*.ingun"))) == 2, "backups are the user's own files"
        b.wait_eval("setting is off", "$('consent').hidden&&!$('consentSetting').checked", True, ui=True)
        b.send("close")

    def theme():
        for name in ("dark", "light"):
            b.send("set", key="theme", value=name)
            b.wait_eval(f"{name} interface", "document.documentElement.classList.contains('dark')", name == "dark", ui=True)
            if name == "dark":
                b.wait_eval("dark pages", "matchMedia('(prefers-color-scheme: dark)').matches", True)
                b.send("open", url="ingun:settings")
                b.wait_eval("settings", "document.querySelectorAll('.set').length>8", True, ui=True)
                screenshot(shots, "settings-dark")
                b.eval("document.querySelectorAll('.prefs nav button')[4].click(),1", ui=True)
                b.wait_eval("last part", "document.querySelectorAll('.prefs nav button')[4].className", "on", ui=True)
                b.eval("document.querySelector('.cards input:not(:checked)').click(),1", ui=True)
                b.wait("theme from its card", lambda d: d["dump"]["settings"]["theme"] == "system")
                screenshot(shots, "settings-system")
                b.send("home")
                b.wait("home", lambda d: d["dump"]["url"] == "ingun:home")
                screenshot(shots, "home-dark")
                b.send("close")

    def private():
        count = len(b.dump()["history"])
        b.open(site + "/", "หน้าแรกทดสอบ")
        b.eval("document.cookie='a=1; max-age=9999',1")
        b.send("private")
        b.wait("private window", lambda d: d["windows"] == 2 and d["dump"]["private"])
        d = b.open(site + "/two", "Two")
        assert b.eval("document.cookie") == "", "private windows must not see normal cookies"
        screenshot(shots, "private")
        assert len(d["history"]) <= count + 1 and d["history"][-1]["title"] != "Two", d["history"]
        b.send("closeWindow")
        b.wait("back to one window", lambda d: d["windows"] == 1 and not d["dump"]["private"])
        assert "a=1" in b.eval("document.cookie")

    def history():
        d = b.dump()
        titles = {v["url"].removeprefix(site): v["title"] for v in d["history"]}
        assert (titles["/two"], titles["/form"], titles["/tall"]) == ("Two", "Form", "Tall"), d["history"]
        b.send("open", url="ingun:history")
        b.wait_eval("history rows", "document.querySelectorAll('.row').length>2", True, ui=True)
        screenshot(shots, "history")
        b.send("close")

    def dead_link():
        b.send("go", text="http://127.0.0.1:9/")
        b.wait("load ends", lambda d: not tab(d)["loading"])
        b.open(site + "/two", "Two")

    def second_launch():
        env = {**os.environ, "INGUN_PROFILE": str(profile), "INGUN_ADDONS": str(profile.parent / "apps")}
        assert subprocess.run([binary, site + "/tall"], env=env, timeout=15).returncode == 0
        b.wait("link from another app", lambda d: tab(d)["title"] == "Tall")
        # The same with a link that is sent on to a file: the file arrives and the menu says so.
        before = len(titles(b.dump()))
        assert subprocess.run([binary, site + "/moved"], env=env, timeout=15).returncode == 0
        b.wait("file from another app", lambda d: d["downloads"] and d["downloads"][-1]["path"].endswith(".bin") and d["downloads"][-1]["state"] == "done")
        b.wait_eval("menu by itself", "document.querySelectorAll('#shelf:not([hidden]) .file').length > 0", True, ui=True)
        b.wait("back at the page", lambda d: tab(d)["title"] == "Tall" and len(titles(d)) == before)
        assert pathlib.Path(b.dump()["downloads"][-1]["path"]).stat().st_size == 5000
        screenshot(shots, "link-from-app")

    for name, run in [
        ("first window", first_window), ("ask before keeping passwords", consent), ("start page", start_page), ("navigate", navigate), ("toolbar buttons", toolbar_buttons), ("in-page address", in_page_address), ("tabs", tabs),
        ("sleeping tabs", sleeping), ("popup blocking", popups), ("bookmarks", bookmarks), ("address bar", address_bar),
        ("shortcuts", shortcuts), ("edit menu", edit_menu), ("printing", printing), ("printing previews", printing_previews), ("find in page", find), ("zoom", zoom), ("downloads", download), ("documents and programs", office_files), ("gambling advertisements", gambling), ("other IngUn apps", addons), ("IngUn Downloader", downloader), ("ask where to save", ask_where), ("ad blocking", blocking), ("fraud sites", crime), ("capture", capture), ("pdf", pdf), ("pdf again", pdf_reload), ("account", account), ("stop keeping passwords", stop_keeping), ("theme", theme),
        ("private window", private), ("history", history), ("dead link", dead_link), ("second launch", second_launch),
    ]:
        step(name, run)

    if only:
        b.quit()
        print("failed: " + ", ".join(failures) if failures else "all passed")
        sys.exit(bool(failures))

    step("leave the window smaller", leave_smaller)
    step("quit", b.quit)
    b = Browser(binary, profile)

    def restored():
        if WINDOWS:
            assert (downloads / "setup.exe").exists() and (downloads / "tool (1).exe").exists(), "the engine deletes files it was not told to keep"
        d = b.wait("restored session", lambda d: tab(d)["title"] == "Tall" and not tab(d)["loading"])
        assert "Two" in titles(d) and d["awake"] == 1, f"other tabs start asleep: {d['awake']}"
        visits = len(b.dump()["history"])
        two = next(t["id"] for t in d["dump"]["tabs"] if t["title"] == "Two")
        b.eval(f"nodes.get({two}).dispatchEvent(new PointerEvent('pointerenter')),1", ui=True)
        b.wait("a tab under the pointer loads", lambda d: d["awake"] == 2 and not d["dump"]["tabs"][0]["loading"])
        assert len(b.dump()["history"]) == visits
        b.send("pin", id=two)
        b.wait("pinned", lambda d: any(t["pinned"] for t in d["dump"]["tabs"]))

    def ready_pins():
        d = b.wait("a pinned tab loads by itself", lambda d: d["awake"] == 2 and not any(t["loading"] for t in d["dump"]["tabs"]))
        pinned = d["dump"]["tabs"][0]
        assert pinned["pinned"] and not pinned["asleep"] and d["dump"]["active"] != pinned["id"], d["dump"]["tabs"]
        b.write({"freeze": True})
        b.wait("frozen", lambda d: d["frozen"] == 1 and d["awake"] == 2)
        time.sleep(2)
        begin = time.time()
        b.send("select", id=pinned["id"])
        b.wait_eval("page of the frozen tab", "document.readyState", "complete")
        print(f"  frozen tab answered after {time.time() - begin:.2f} s")
        assert not tab(b.dump())["loading"], "it must not load again"
        b.send("sleep", id=pinned["id"])
        d = b.wait("put to sleep", lambda d: d["awake"] == 1)
        time.sleep(1)
        assert b.dump()["awake"] == 1, "a tab the user put to sleep stays asleep"
        b.send("clear", history=True, downloads=True, site=True)
        b.wait("cleared", lambda d: not d["history"] and not d["downloads"])
    step("restore session", restored)
    step("window as it was left", opens_smaller)
    step("quit with a pinned tab", b.quit)
    b = Browser(binary, profile)
    step("maximized as it was left", opens_maximized)
    step("pinned tabs ready", ready_pins)
    step("quit again", b.quit)
    b = Browser(binary, profile, site + "/moved")

    def started_by_link():
        b.wait("file from the link", lambda d: d["downloads"] and d["downloads"][-1]["path"].endswith("file (6).bin") and d["downloads"][-1]["state"] == "done")
        b.wait_eval("menu by itself", "document.querySelectorAll('#shelf:not([hidden]) .file').length > 0", True, ui=True)

    step("started by a link to a file", started_by_link)
    b.open(site + "/two", "Two")
    step("quit with a page in front", b.quit)
    started = root / "started.pdf"
    started.write_bytes(make_pdf(["Started"]))
    b = Browser(binary, profile, str(started))

    def started_by_file():
        d = b.wait("the file in front", lambda d: d["dump"]["url"].endswith("/started.pdf") and not tab(d)["loading"])
        assert "Two" in titles(d), titles(d)
        loaded = [t["title"] for t in d["dump"]["tabs"] if t["title"] == "Two" and not t["pinned"] and not t["asleep"]]
        assert not loaded, "the page from last time must not load first"

    step("started by a file", started_by_file)
    step("last quit", b.quit)
    if b.process.poll() is None:
        b.process.kill()
    print("failed: " + ", ".join(failures) if failures else "all passed")
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()

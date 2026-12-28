#!/usr/bin/env python3
"""Updates the app from a server of its own: python3 update.py <app built with testing> [screenshot folder] [Setup.exe, .dmg or .deb]

With the installer, the app is really installed, updated and opened again. Only for test machines.
"""
import hashlib
import http.server
import io
import json
import os
import pathlib
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from e2e import MAC, WINDOWS, Browser, screenshot, tab

binary, shots = pathlib.Path(sys.argv[1]).absolute(), sys.argv[2] if len(sys.argv) > 2 else None
package = pathlib.Path(sys.argv[3]).absolute() if len(sys.argv) > 3 else None
if shots:
    pathlib.Path(shots).mkdir(parents=True, exist_ok=True)
root = pathlib.Path(tempfile.mkdtemp(prefix="ingun-update-"))
LINUX = not (WINDOWS or MAC)
NOTES = json.loads(pathlib.Path(__file__).parent.with_name("package").joinpath("release.json").read_text("utf-8"))["notes"]


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        server = self.server
        if self.path == "/page":
            data = b"<!doctype html><title>Page</title><body style='background:#cfe'>page"
        elif self.path == "/latest/download/update.json":
            asset = {"name": server.name, "size": len(server.file), "sha256": hashlib.sha256(server.file).hexdigest()}
            kinds = (*(f"linux-{kind}-{platform.machine()}" for kind in ("deb", "rpm", "tar")), "macos", "windows", "windows-portable")
            data = json.dumps({"version": server.version, "safe": server.safe, "date": "2026-12-24", "notes": NOTES, "files": dict.fromkeys(kinds, asset)}).encode()
        elif self.path == f"/download/v{server.version}/{server.name}" and not server.broken:
            data = server.file
        else:
            return self.send_error(404)
        self.send_response(200)
        self.send_header("Content-Type", "text/html" if self.path == "/page" else "application/octet-stream")
        self.send_header("Content-Length", len(data))
        self.end_headers()
        half = len(data) // 2
        self.wfile.write(data[:half])
        if data is server.file:
            server.go.wait(30)
        self.wfile.write(data[half:])

    def log_message(self, *_):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
server.version, server.safe, server.broken, server.go = "99.0.0", "0.0.1", False, threading.Event()
server.name, server.file = "update.bin", os.urandom(3_000_000)
threading.Thread(target=server.serve_forever, daemon=True).start()
site = f"http://127.0.0.1:{server.server_port}"
os.environ["INGUN_UPDATES"] = site


def until(what, check, seconds=60):
    end = time.time() + seconds
    while not check():
        assert time.time() < end, f"timed out: {what}"
        time.sleep(0.3)


def step(b, name):
    b.wait(name, lambda d: d["dump"]["update"] and d["dump"]["update"]["step"] == name)


def button(b, text):
    b.wait_eval(f"button {text}", f"[...document.querySelectorAll('#update:not([hidden]) footer button')].some(x=>x.textContent==='{text}')", True, ui=True)
    return b.eval(f"[...document.querySelectorAll('#update footer button')].find(x=>x.textContent==='{text}').click(),1", ui=True)


HIDDEN = "document.getElementById('update').hidden"


def start(app, profile, *more):
    b = Browser(str(app), profile, *more)
    b.wait("start", lambda d: True)
    b.send("consent", do="no")
    b.send("set", key="lang", value="th")
    b.wait("Thai", lambda d: d["dump"]["settings"]["thai"])
    return b


def asks():
    """A new version shows a button, loads when asked, and asks again after a restart."""
    profile = root / "asks"
    b = start(binary, profile, site + "/page")
    b.wait("update", lambda d: d["dump"]["update"] == {"version": "99.0.0", "step": "found", "urgent": False, "blocking": False})
    b.wait_eval("button in the toolbar", "document.getElementById('renew').offsetWidth > 60", True, ui=True)
    assert b.eval(HIDDEN, ui=True), "it must not get in the way by itself"
    b.wait("page", lambda d: tab(d)["title"] == "Page")
    b.eval("document.getElementById('renew').click()", ui=True)
    b.wait_eval("window", HIDDEN, False, ui=True)
    time.sleep(1)
    screenshot(shots, "update-found")
    button(b, "ปิด")
    b.wait_eval("closed", HIDDEN, True, ui=True)
    b.eval("document.getElementById('renew').click()", ui=True)
    button(b, "ดาวน์โหลด")
    step(b, "loading")
    b.wait_eval("half of it", "Math.abs(parseInt(document.querySelector('#update .load b')?.textContent.replace(/\\D/g,''))-50)<5", True, ui=True)
    screenshot(shots, "update-loading")
    button(b, "ปิด")
    server.go.set()
    step(b, "ready")
    b.wait_eval("asks when it is there", HIDDEN, False, ui=True)
    screenshot(shots, "update-ready")
    button(b, "ปิด")
    b.quit()
    for _ in range(2):
        b = start(binary, profile)
        step(b, "ready")
        b.wait_eval("asks at the start", HIDDEN, False, ui=True)
        button(b, "ปิด")
        b.quit()
    # A file that was changed on the disk must not run.
    path = profile / "update" / server.name
    path.write_bytes(b"x" * len(server.file))
    b = start(binary, profile)
    button(b, "อัปเดต")
    step(b, "failed")
    assert not path.exists()
    b.quit()


def urgent():
    """A security update covers the pages until it is in place, unless it does not work."""
    server.safe, server.broken = "99.0.0", True
    server.go.set()
    b = start(binary, root / "urgent", site + "/page")
    step(b, "failed")
    assert b.dump()["dump"]["update"]["blocking"]
    b.eval("closeUpdate(),1", ui=True)
    b.eval("dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'})),1", ui=True)
    b.send("new")
    b.wait("new tab", lambda d: len(d["dump"]["tabs"]) == 2)
    assert not b.eval(HIDDEN, ui=True)
    b.send("select", id=b.dump()["dump"]["tabs"][0]["id"])
    time.sleep(1)
    screenshot(shots, "update-urgent-failed")
    server.broken = False
    button(b, "ลองอีกครั้ง")
    step(b, "ready")
    time.sleep(1)
    screenshot(shots, "update-urgent")
    assert "ปิด" not in b.eval("document.querySelector('#update footer').textContent", ui=True)
    b.quit()
    server.broken = True
    b = start(binary, root / "waived", site + "/page")
    step(b, "failed")
    button(b, "ใช้ต่อโดยไม่อัปเดต")
    b.wait_eval("the page is back", HIDDEN, True, ui=True)
    b.wait("page", lambda d: tab(d)["title"] == "Page" and not d["dump"]["update"]["blocking"])
    time.sleep(1)
    screenshot(shots, "update-waived")
    b.quit()
    server.safe, server.broken = "0.0.1", False


def through(app, profile):
    server.go.set()
    b = start(app, profile)
    b.wait("update", lambda d: d["dump"]["update"])
    b.eval("document.getElementById('renew').click()", ui=True)
    button(b, "ดาวน์โหลด")
    step(b, "ready")
    button(b, "อัปเดต")
    b.process.wait(60)


def alive(app):
    if WINDOWS:
        return app.name.encode() in subprocess.run(["tasklist", "/FI", f"IMAGENAME eq {app.name}"], capture_output=True).stdout
    return subprocess.run(["pgrep", "-f", str(app)], capture_output=True).returncode == 0


def end(app):
    subprocess.run(["taskkill", "/F", "/IM", app.name] if WINDOWS else ["pkill", "-f", str(app)], capture_output=True)
    until("the app ends", lambda: not alive(app))


def archive(program):
    """The program as the archive for Linux has it."""
    data, facts = io.BytesIO(), tarfile.TarInfo("ingun-browser/ingun-browser")
    facts.size, facts.mode = len(program), 0o755
    with tarfile.open(fileobj=data, mode="w:gz", compresslevel=1) as tar:
        tar.addfile(facts, io.BytesIO(program))
    return data.getvalue()


def portable():
    """The portable app takes the place of its own file and opens again."""
    folder = root / "portable"
    folder.mkdir()
    app = folder / "IngUnPortable.exe"
    shutil.copy(binary, app)
    # The same program with a different size stands for the new version.
    new = binary.read_bytes() + b"new version"
    server.file = new if WINDOWS else archive(new)
    through(app, root / "portable-profile")
    until("the new file is there", lambda: app.exists() and app.stat().st_size == len(new))
    until("the new version runs", lambda: alive(app))
    time.sleep(4)
    end(app)
    print("  left:", sorted(p.name for p in folder.iterdir()))


def installed():
    """The app as people install it."""
    server.name, server.file = package.name, package.read_bytes()
    if LINUX:
        app = pathlib.Path("/usr/lib/ingun-browser/ingun-browser")
        subprocess.run(["sudo", "apt-get", "install", "-y", str(package)], check=True, stdout=subprocess.DEVNULL)
    elif WINDOWS:
        subprocess.run([str(package), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER"], check=True)
        app = pathlib.Path(os.environ["LOCALAPPDATA"], "Programs", "IngUn Browser", "IngUnBrowser.exe")
    else:
        folder = root / "Applications"
        folder.mkdir()
        shutil.copytree(binary.parents[2], folder / "IngUn Browser.app", symlinks=True)
        app = folder / "IngUn Browser.app" / "Contents" / "MacOS" / "ingun-browser"
    until("the app is there", app.exists)
    # The test drives its own build in that place, which the update then replaces.
    if LINUX:
        subprocess.run(["sudo", "cp", "--remove-destination", str(binary), str(app)], check=True)
    else:
        shutil.copy(binary, app)
    size = app.stat().st_size
    through(app, root / "installed-profile")
    until("the new version is there", lambda: app.exists() and app.stat().st_size != size, 120)
    until("the new version runs", lambda: alive(app))
    time.sleep(5)
    assert alive(app)
    screenshot(shots, "update-installed")
    end(app)
    if WINDOWS:
        subprocess.run([str(app.with_name("unins000.exe")), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=True)
        until("the app is gone", lambda: not app.exists())
    elif LINUX:
        subprocess.run(["sudo", "apt-get", "remove", "-y", "ingun-browser"], check=True, stdout=subprocess.DEVNULL)
        assert not app.parent.exists() and not pathlib.Path("/etc/apparmor.d/ingun-browser").exists()
    else:
        subprocess.run(["codesign", "--verify", "--strict", str(app.parents[2])], check=True)
        assert [p.name for p in (root / "Applications").iterdir()] == ["IngUn Browser.app"]


tests = [installed] if package else [asks, urgent] + ([] if MAC else [portable])
if only := os.environ.get("ONLY"):
    tests = [test for test in tests if test.__name__ == only]
failed = []
for test in tests:
    begin = time.time()
    try:
        test()
        print(f"ok    {test.__name__} ({time.time() - begin:.1f}s)", flush=True)
    except Exception as error:
        failed.append(test.__name__)
        print(f"FAIL  {test.__name__}: {error!r}", flush=True)
        screenshot(shots, f"fail-update-{test.__name__}")
print("failed: " + ", ".join(failed) if failed else "all passed")
sys.exit(bool(failed))

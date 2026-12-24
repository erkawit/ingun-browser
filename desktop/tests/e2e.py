#!/usr/bin/env python3
"""End-to-end test: drives a real browser build over stdin against a local web server.

    cargo build --release --features testing
    python3 tests/e2e.py target/release/ingun-browser [screenshot folder]

Works the same on Windows, macOS and Linux. Needs no packages.
"""
import http.server
import json
import os
import pathlib
import queue
import subprocess
import sys
import tempfile
import threading
import time

WINDOWS, MAC = sys.platform == "win32", sys.platform == "darwin"

PAGES = {
    "/": "<title>หน้าแรกทดสอบ</title><link rel=icon href=/icon.svg><h1>แมว</h1><a id=next href=/two>two</a>",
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
    "/dialog": "<title>Dialog</title>",
    "/auto": "<title>Auto</title><script>window.w=open('/child')</script>",
    # Builds with the testing feature treat localhost as a tracker.
    "/ads": """<title>Ads</title><script>
        window.result = 'waiting';
        const s = document.createElement('script');
        s.src = 'http://localhost:%PORT%/ad.js';
        s.onerror = () => window.result = 'failed'; s.onload = () => window.result = 'loaded';
        document.head.append(s);</script>""",
}


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.split("?")[0]
        kind, extra = "text/html; charset=utf-8", {}
        if path == "/icon.svg":
            kind, body = "image/svg+xml", "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 9 9'><circle cx='4.5' cy='4.5' r='4' fill='#f5147a'/></svg>"
        elif path == "/ad.js":
            kind, body = "text/javascript", "1"
            self.server.ads += 1
        elif path == "/file.bin":
            kind, body, extra = "application/octet-stream", "x" * 5000, {"Content-Disposition": 'attachment; filename="file.bin"'}
        elif path in PAGES or path == "/spa/inner":
            body = "<!doctype html>" + PAGES.get(path, PAGES["/two"]).replace("%PORT%", str(self.server.server_port))
        else:
            self.send_error(404)
            return
        data = body.encode()
        self.send_response(200)
        for name, value in {"Content-Type": kind, "Content-Length": len(data), "Cache-Control": "no-store", **extra}.items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *_):
        pass


class Browser:
    def __init__(self, binary, profile, *args):
        env = {**os.environ, "INGUN_PROFILE": str(profile)}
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

    def eval(self, script, ui=False):
        return self.ask({"eval": script, "ui": ui})["eval"]

    def wait(self, what, check, timeout=25):
        end, last = time.time() + timeout, None
        while time.time() < end:
            last = self.dump()
            if last["ready"] and last["dump"] and check(last):
                return last
            time.sleep(0.15)
        raise AssertionError(f"timed out waiting for {what}: {json.dumps(last, ensure_ascii=False)[:1500]}")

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
        command = ["powershell", "-NoProfile", "-Command", script]
    elif MAC:
        command = ["screencapture", "-x", path]
    else:
        command = ["import", "-window", "root", path]
    subprocess.run(command, timeout=60, check=False)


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


def main():
    binary = os.path.abspath(sys.argv[1])
    shots = os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else None
    if shots:
        os.makedirs(shots, exist_ok=True)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    server.ads = 0
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"
    root = pathlib.Path(tempfile.mkdtemp(prefix="ingun-e2e-"))
    downloads = root / "downloads"
    downloads.mkdir()
    profile = root / "profile"
    failures = []

    def step(name, run):
        start = time.time()
        try:
            run()
            print(f"ok    {name} ({time.time() - start:.1f}s)", flush=True)
        except Exception as error:  # keep going to report everything that is broken
            failures.append(name)
            print(f"FAIL  {name}: {error}", flush=True)
            screenshot(shots, "fail-" + name.replace(" ", "-"))

    b = Browser(binary, profile)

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
        """The system dialog must open with a default button, so that Enter prints."""
        if not WINDOWS:
            return
        import ctypes

        def dialog():
            name = ctypes.create_unicode_buffer(99)
            ctypes.windll.user32.GetClassNameW(ctypes.windll.user32.GetForegroundWindow(), name, 99)
            return name.value

        b.open(site + "/two", "Two")
        b.send("print")
        end = time.time() + 15
        while dialog() != "#32770" and time.time() < end:
            time.sleep(0.3)
        screenshot(shots, "print")
        assert dialog() == "#32770", f"no print dialog: {dialog()}"
        press("escape")
        time.sleep(1)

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
        b.send("open", url="ingun:downloads")
        b.wait_eval("download list", "document.querySelectorAll('.row').length", 2, ui=True)
        for t in b.dump()["dump"]["tabs"][1:]:
            b.send("close", id=t["id"])
        b.wait("one tab", lambda d: len(d["dump"]["tabs"]) == 1)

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

    def account():
        """Makes an account, saves a login from a page, fills it in, and brings it back from a backup."""
        ui = lambda script: b.eval(script + ",1", ui=True)
        ask = lambda what, **more: b.send("account", do=what, **more)
        state = lambda want: b.wait_eval(f"account {want}", "account&&!account.busy&&account.state", want, ui=True)
        b.send("open", url="ingun:account")
        state("none")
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
        assert "s3c" not in backup and "import.example" not in backup and "127.0.0.1" not in backup, "the backup must be encrypted"
        ask("delete")
        state("none")
        assert not (profile / "account.ingun").exists()
        ask("restore", file=backup, secret="wrong horse")
        time.sleep(1)
        state("none")
        ask("restore", file=backup, secret=code.lower(), **{"with": "code"})
        state("open")
        b.wait_eval("restored entries", "account.entries.length", 3, ui=True)
        ask("delete")
        state("none")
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
        env = {**os.environ, "INGUN_PROFILE": str(profile)}
        assert subprocess.run([binary, site + "/tall"], env=env, timeout=15).returncode == 0
        b.wait("link from another app", lambda d: tab(d)["title"] == "Tall")

    for name, run in [
        ("start page", start_page), ("navigate", navigate), ("in-page address", in_page_address), ("tabs", tabs),
        ("sleeping tabs", sleeping), ("popup blocking", popups), ("bookmarks", bookmarks), ("address bar", address_bar),
        ("shortcuts", shortcuts), ("edit menu", edit_menu), ("printing", printing), ("find in page", find), ("zoom", zoom), ("downloads", download), ("ad blocking", blocking), ("capture", capture), ("account", account), ("theme", theme),
        ("private window", private), ("history", history), ("dead link", dead_link), ("second launch", second_launch),
    ]:
        step(name, run)

    step("quit", b.quit)
    b = Browser(binary, profile)

    def restored():
        d = b.wait("restored session", lambda d: tab(d)["title"] == "Tall" and not tab(d)["loading"])
        assert "Two" in titles(d) and d["awake"] == 1, f"other tabs start asleep: {d['awake']}"
        b.send("clear", history=True, downloads=True, site=True)
        b.wait("cleared", lambda d: not d["history"] and not d["downloads"])

    step("restore session", restored)
    step("quit again", b.quit)
    if b.process.poll() is None:
        b.process.kill()
    print("failed: " + ", ".join(failures) if failures else "all passed")
    sys.exit(bool(failures))


if __name__ == "__main__":
    main()

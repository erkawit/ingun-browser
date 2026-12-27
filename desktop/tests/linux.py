#!/usr/bin/env python3
"""Opens an installed release build and has a page answer: python3 linux.py [--sandbox] [screenshot.png]

It needs a display, for example from xvfb-run. With --sandbox, web pages have to run in one.
"""
import http.server
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import threading
import time

answers = []


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path.startswith("/answer"):
            answers.append(self.path)
        page = "<!doctype html><title>Linux</title><h1>แมว cat</h1><script>addEventListener('load',()=>fetch('/answer?'+document.title+[1,2,3].at(-1)))</script>".encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(page)))
        self.end_headers()
        self.wfile.write(page)

    def log_message(self, *_):
        pass


options = [a for a in sys.argv[1:] if a.startswith("--")]
shots = [a for a in sys.argv[1:] if not a.startswith("--")]
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
profile = tempfile.mkdtemp(prefix="ingun-linux-")
app = shutil.which("ingun-browser") or str(pathlib.Path.home() / ".local/bin/ingun-browser")
process = subprocess.Popen([app, f"http://127.0.0.1:{server.server_port}/"], env={**os.environ, "INGUN_PROFILE": profile})
try:
    end = time.time() + 60
    while not answers:
        assert process.poll() is None, f"the app ended with {process.returncode}"
        assert time.time() < end, "the page did not answer"
        time.sleep(0.3)
    assert answers[0] == "/answer?Linux3", answers
    time.sleep(3)
    assert process.poll() is None, "the app must keep running"
    if shots:
        subprocess.run(["import", "-window", "root", shots[0]], check=False)
    running = subprocess.run(["ps", "-eo", "args"], capture_output=True, text=True).stdout.splitlines()
    pages = [line for line in running if "WebKitWebProcess" in line and "bwrap" in line.split()[0]]
    print("web pages are in a sandbox" if pages else "web pages are not in a sandbox")
    assert pages or "--sandbox" not in options
finally:
    process.terminate()
    process.wait(20)
print("ok")

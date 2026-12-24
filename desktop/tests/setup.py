#!/usr/bin/env python3
"""Installs the app through its window: python3 setup.py <setup built with testing,installer> [screenshot folder]

Installs, updates while the app runs, and on Windows uninstalls. Only for test machines.
"""
import os
import pathlib
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from e2e import MAC, WINDOWS, screenshot

setup, shots = os.path.abspath(sys.argv[1]), sys.argv[2] if len(sys.argv) > 2 else None
if shots:
    pathlib.Path(shots).mkdir(parents=True, exist_ok=True)
if WINDOWS:
    app = pathlib.Path(os.environ["LOCALAPPDATA"], "Programs", "IngUn Browser", "IngUnBrowser.exe")
else:
    app = pathlib.Path("/Applications/IngUn Browser.app/Contents/MacOS/ingun-browser")


def until(what, check, seconds=60):
    end = time.time() + seconds
    while not check():
        assert time.time() < end, f"timed out: {what}"
        time.sleep(0.3)


def through_window(name, *last):
    process = subprocess.Popen([setup], stdin=subprocess.PIPE)
    send = lambda script: (process.stdin.write((script + "\n").encode()), process.stdin.flush())
    time.sleep(5)
    screenshot(shots, f"setup-{name}")
    if name == "first":
        send("$('other').click()")
        screenshot(shots, "setup-options")
        send("$('other').click()")
    before = app.stat().st_mtime_ns if app.exists() else None
    inode = app.stat().st_ino if app.exists() else None
    send("start()")
    time.sleep(0.4)
    screenshot(shots, f"setup-{name}-installing")
    until("the app is there", lambda: app.exists() and (inode is None or MAC and app.stat().st_ino != inode or WINDOWS))
    time.sleep(8)
    screenshot(shots, f"setup-{name}-done")
    assert process.poll() is None
    # The last page has the big logo. A busy machine needs longer to get there; a failure never does.
    send("setInterval(()=>$('ready').hidden||post('" + last[0] + "'),300)")
    assert process.wait(90) == 0
    print(f"ok    {name}: {app.stat().st_size} bytes, changed {before} to {app.stat().st_mtime_ns}", flush=True)


def running():
    if WINDOWS:
        return b"IngUnBrowser.exe" in subprocess.run(["tasklist"], capture_output=True).stdout
    return subprocess.run(["pgrep", "-f", str(app)], capture_output=True).returncode == 0


through_window("first", "open")
until("the app runs", running)
time.sleep(4)
screenshot(shots, "setup-opened")
through_window("update", "close")
until("the old app has quit", lambda: not running())
if WINDOWS:
    subprocess.run([str(app.with_name("unins000.exe")), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=True)
    until("the app is gone", lambda: not app.exists())
    left = list(pathlib.Path(os.environ["TEMP"]).glob("ingun-setup-*"))
    print("left behind:", left)
    assert not left
print("all passed")

#!/usr/bin/env python3
"""Compares memory use on Windows: python memory.py IngUnBrowser.exe

Opens the same pages in every browser found, each with a new profile, and adds up the private
working set of the browser and all its child processes, which is what Task Manager shows.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time

PAGES = [
    "https://en.wikipedia.org/wiki/Thailand",
    "https://github.com/microsoft/vscode",
    "https://www.bbc.com/news",
    "https://developer.mozilla.org/en-US/docs/Web",
    "https://news.ycombinator.com/",
]
PROGRAMS = [os.environ.get(name, "") for name in ("ProgramFiles", "ProgramFiles(x86)")]
QUERY = (
    "$m=@{};Get-CimInstance Win32_PerfRawData_PerfProc_Process|%{$m[[int]$_.IDProcess]=$_.WorkingSetPrivate};"
    "Get-CimInstance Win32_Process|%{[pscustomobject]@{p=$_.ProcessId;q=$_.ParentProcessId;m=[long]$m[[int]$_.ProcessId]}}|ConvertTo-Json -Compress"
)


def find(path):
    return next((p for p in (os.path.join(root, path) for root in PROGRAMS) if os.path.exists(p)), None)


def measure(root):
    """Megabytes and process count of the tree that starts at a process."""
    rows = json.loads(subprocess.check_output(["powershell", "-NoProfile", "-Command", QUERY]))
    tree, grew = {root}, True
    while grew:
        more = {r["p"] for r in rows if r["q"] in tree} - tree
        tree |= more
        grew = bool(more)
    found = [r["m"] for r in rows if r["p"] in tree]
    return sum(found) / 2**20, len(found)


def run(name, command, waits, env=None):
    process = subprocess.Popen(command, env={**os.environ, **(env or {})})
    results = []
    for seconds in waits:
        time.sleep(seconds)
        results.append(measure(process.pid))
    subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True)
    time.sleep(3)
    for label, (size, count) in zip(name, results):
        print(f"| {label} | {size:.0f} MB | {count} |", flush=True)


def profile(settings=None):
    folder = tempfile.mkdtemp(prefix="memory-")
    if settings:
        pathlib.Path(folder, "settings.json").write_text(json.dumps(settings))
    return folder


def main():
    ours = os.path.abspath(sys.argv[1])
    print(f"| {len(PAGES)} tabs | Memory | Processes |\n|---|---|---|")
    run(["IngUn, all tabs awake"], [ours, *PAGES], [45], {"INGUN_PROFILE": profile({"memory": "off"})})
    run(["IngUn, most saving, after 2 minutes"], [ours, *PAGES], [130], {"INGUN_PROFILE": profile({"memory": "max"})})
    chromium = ["--no-first-run", "--no-default-browser-check"]
    if chrome := find(r"Google\Chrome\Application\chrome.exe"):
        run(["Chrome"], [chrome, f"--user-data-dir={profile()}", *chromium, *PAGES], [45])
    if edge := find(r"Microsoft\Edge\Application\msedge.exe"):
        run(["Edge"], [edge, f"--user-data-dir={profile()}", *chromium, *PAGES], [45])
    if firefox := find(r"Mozilla Firefox\firefox.exe"):
        run(["Firefox"], [firefox, "-no-remote", "-profile", profile(), *PAGES], [45])
    print("| Start page only | Memory | Processes |\n|---|---|---|")
    run(["IngUn"], [ours], [20], {"INGUN_PROFILE": profile()})
    if chrome:
        run(["Chrome"], [chrome, f"--user-data-dir={profile()}", *chromium], [20])
    if edge:
        run(["Edge"], [edge, f"--user-data-dir={profile()}", *chromium], [20])
    if firefox:
        run(["Firefox"], [firefox, "-no-remote", "-profile", profile()], [20])


if __name__ == "__main__":
    main()

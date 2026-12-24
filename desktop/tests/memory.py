#!/usr/bin/env python3
"""Compares memory use on Windows: python memory.py IngUnBrowser.exe

Opens the same pages in every browser found, each with a new profile, and adds up the private
working set of all its processes, which is what Task Manager shows.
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
DETAIL = "--detail" in sys.argv
PROGRAMS = [os.environ.get(name, "") for name in ("ProgramFiles", "ProgramFiles(x86)")]
QUERY = (
    "$m=@{};Get-CimInstance Win32_PerfRawData_PerfProc_Process|%{$m[[int]$_.IDProcess]=$_.WorkingSetPrivate};"
    "Get-CimInstance Win32_Process|%{[pscustomobject]@{p=$_.ProcessId;n=$_.Name;c=$_.CommandLine;m=[long]$m[[int]$_.ProcessId]}}"
    "|ConvertTo-Json -Compress"
)


def find(path):
    return next((p for p in (os.path.join(root, path) for root in PROGRAMS) if os.path.exists(p)), None)


def processes():
    # Other programs' command lines can hold characters the console cannot show.
    return json.loads(subprocess.check_output(["powershell", "-NoProfile", "-Command", QUERY]).decode("utf-8", "replace"))


def is_page(command):
    """Whether a process draws web pages: Chromium and Firefox mark them differently."""
    return "--type=renderer" in command and "--extension-process" not in command or command.endswith(" tab")


def run(label, command, seconds, env=None):
    """Prints the memory of the processes with the browser's names that were not there before."""
    names = {os.path.basename(command[0]).lower()}
    if env:
        names.add("msedgewebview2.exe")
    before = {r["p"] for r in processes()}
    pipes = {"stdin": subprocess.PIPE, "stdout": subprocess.PIPE} if DETAIL else {}
    process = subprocess.Popen(command, env={**os.environ, **(env or {})}, **pipes)
    time.sleep(seconds)
    ours = [r for r in processes() if r["n"].lower() in names and r["p"] not in before]
    pages = sum(is_page((r["c"] or "").strip()) for r in ours)
    print(f"| {label} | {sum(r['m'] for r in ours) / 2**20:.0f} MB | {len(ours)} | {pages} |", flush=True)
    if DETAIL:
        process.stdin.write(b'{"dump":true}\n')
        process.stdin.flush()
        for tab in json.loads(process.stdout.readline())["dump"]["tabs"]:
            print("    ", "asleep" if tab["asleep"] else "awake ", "loading" if tab["loading"] else "       ", tab["url"], flush=True)
        for r in sorted(ours, key=lambda r: -r["m"]):
            words = (r["c"] or "").split()
            kind = next((w[7:] for w in words if w.startswith("--type=")), "main")
            extra = next((w for w in words if w.startswith("--utility-sub-type=")), "")
            print(f"    {r['m'] / 2**20:6.1f} MB  {r['n']} {kind} {extra}", flush=True)
    for r in ours:
        subprocess.run(["taskkill", "/F", "/PID", str(r["p"])], capture_output=True)
    time.sleep(3)


def profile(settings=None):
    folder = tempfile.mkdtemp(prefix="memory-")
    # The question about keeping passwords would cover the pages.
    pathlib.Path(folder, "settings.json").write_text(json.dumps({"consent": "no", **(settings or {})}))
    return folder


def pdf():
    """A file with 100 pages of text."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from e2e import make_pdf

    path = pathlib.Path(tempfile.mkdtemp(), "book.pdf")
    path.write_bytes(make_pdf([f"Page {n}" for n in range(1, 101)]))
    return str(path)


def main():
    ours = os.path.abspath(sys.argv[1])
    if DETAIL:
        # python memory.py <testing build> --detail [browser arguments]: where the memory of IngUn itself goes.
        extra = {"INGUN_ARGUMENTS": sys.argv[-1]} if sys.argv[-1].startswith("--disable") else {}
        run("start page", [ours], 20, {"INGUN_PROFILE": profile(), **extra})
        run("a PDF of 100 pages", [ours, pdf()], 20, {"INGUN_PROFILE": profile(), **extra})
        run("5 tabs, most saving", [ours, *PAGES], 130, {"INGUN_PROFILE": profile({"memory": "max"}), **extra})
        return
    print(f"| {len(PAGES)} tabs | Memory | Processes | Of them for pages |\n|---|---|---|---|")
    run("IngUn, all tabs awake", [ours, *PAGES], 45, {"INGUN_PROFILE": profile({"memory": "off"})})
    run("IngUn, most saving, after 2 minutes", [ours, *PAGES], 130, {"INGUN_PROFILE": profile({"memory": "max"})})
    chromium = ["--no-first-run", "--no-default-browser-check"]
    if chrome := find(r"Google\Chrome\Application\chrome.exe"):
        run("Chrome", [chrome, f"--user-data-dir={profile()}", *chromium, *PAGES], 45)
    if edge := find(r"Microsoft\Edge\Application\msedge.exe"):
        run("Edge", [edge, f"--user-data-dir={profile()}", *chromium, *PAGES], 45)
    if firefox := find(r"Mozilla Firefox\firefox.exe"):
        run("Firefox", [firefox, "-no-remote", "-profile", profile(), *PAGES], 45)
    print("| A PDF of 100 pages | Memory | Processes | Of them for pages |\n|---|---|---|---|")
    book = pdf()
    run("IngUn", [ours, book], 20, {"INGUN_PROFILE": profile()})
    if chrome:
        run("Chrome", [chrome, f"--user-data-dir={profile()}", *chromium, pathlib.Path(book).as_uri()], 20)
    if edge:
        run("Edge", [edge, f"--user-data-dir={profile()}", *chromium, pathlib.Path(book).as_uri()], 20)
    if firefox:
        run("Firefox", [firefox, "-no-remote", "-profile", profile(), pathlib.Path(book).as_uri()], 20)
    print("| Start page only | Memory | Processes | Of them for pages |\n|---|---|---|---|")
    run("IngUn", [ours], 20, {"INGUN_PROFILE": profile()})
    if chrome:
        run("Chrome", [chrome, f"--user-data-dir={profile()}", *chromium], 20)
    if edge:
        run("Edge", [edge, f"--user-data-dir={profile()}", *chromium], 20)
    if firefox:
        run("Firefox", [firefox, "-no-remote", "-profile", profile()], 20)


if __name__ == "__main__":
    main()

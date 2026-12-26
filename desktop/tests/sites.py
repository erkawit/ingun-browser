#!/usr/bin/env python3
"""Opens real sites and reports what goes wrong: python3 sites.py <testing build> [screenshot folder] [url...]"""
import json
import os
import pathlib
import sys
import tempfile
import time

from e2e import Browser, press, screenshot, tab

SITES = [
    "https://github.com/login",
    "https://github.com/erkawit/ingun-browser",
    "https://github.com/microsoft/vscode/blob/main/package.json",
    "https://github.com/microsoft/vscode/issues",
    "https://vercel.com/login",
    "https://vercel.com/docs",
    "https://vercel.com/templates",
]
FACTS = """({title:document.title,url:location.href,errors:(window.__errors||[]).slice(0,12),text:document.body?document.body.innerText.length:0,
unsupported:/(browser|เบราว์เซอร์)[^.]{0,60}(not supported|unsupported|no longer support|not be secure)|update your browser/i.test(document.body?document.body.innerText:''),
passkeys:!!window.PublicKeyCredential,clipboard:!!(navigator.clipboard&&navigator.clipboard.writeText),worker:!!navigator.serviceWorker,
notifications:window.Notification?Notification.permission:null,agent:navigator.userAgent})"""


def main():
    binary, shots = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]) if len(sys.argv) > 2 else None
    if shots:
        os.makedirs(shots, exist_ok=True)
    b = Browser(binary, pathlib.Path(tempfile.mkdtemp(prefix="ingun-sites-")) / "profile")
    b.wait("start", lambda d: True)
    b.send("consent", do="no")
    b.send("set", key="lang", value="en")
    for i, url in enumerate(sys.argv[3:] or SITES):
        b.send("go", text=url)
        start = time.time()
        try:
            b.wait(url, lambda d: not tab(d)["loading"] and tab(d)["title"], 45)
        except AssertionError as error:
            print("SLOW", error)
        took = time.time() - start
        time.sleep(4)
        print(f"{url} loaded in {took:.1f}s\n  " + json.dumps(b.eval(FACTS), ensure_ascii=False), flush=True)
        if url.endswith("/docs"):
            b.send("focusPage")
            time.sleep(0.5)
            press("ctrl", "k")
            time.sleep(2)
            print("  after Ctrl+K:", b.eval("(document.activeElement.placeholder||document.activeElement.tagName)+'|'+document.querySelectorAll('[role=dialog]').length"))
        screenshot(shots, f"site-{i}")
    b.quit()


if __name__ == "__main__":
    main()

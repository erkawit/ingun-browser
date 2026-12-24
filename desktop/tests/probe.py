"""Temporary: what pinned tabs cost and how fast they come back."""
import json, os, pathlib, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from e2e import Browser
from memory import PAGES, processes, profile

binary = os.path.abspath(sys.argv[1])


def total(before):
    return sum(r["m"] for r in processes() if r["p"] not in before and r["n"].lower() in ("ingun-browser.exe", "msedgewebview2.exe")) / 2**20


for ready in (True, False):
    before = {r["p"] for r in processes()}
    folder = pathlib.Path(profile({"memory": "max", "ready_pins": ready}))
    tabs = [{"url": "ingun:home", "title": "", "pinned": False}] + [{"url": u, "title": u, "pinned": True} for u in PAGES]
    (folder / "session.json").write_text(json.dumps([{"tabs": tabs, "active": 0}]))
    start = time.time()
    b = Browser(binary, folder)
    if ready:
        b.wait("all loaded", lambda d: d["awake"] == 5 and not any(t["loading"] for t in d["dump"]["tabs"]), 120)
        print(f"all five loaded after {time.time() - start:.1f} s", flush=True)
        time.sleep(10)
        print(f"ready, working: {total(before):.0f} MB", flush=True)
        b.write({"freeze": True})
        time.sleep(30)
        print(f"ready, frozen {b.dump()['frozen']}: {total(before):.0f} MB", flush=True)
    else:
        time.sleep(15)
        print(f"asleep: {total(before):.0f} MB", flush=True)
    ids = {t["url"]: t["id"] for t in b.dump()["dump"]["tabs"]}
    for url in PAGES:
        d = b.dump()
        id = next(t["id"] for t in d["dump"]["tabs"] if t["url"].startswith(url[:22]))
        begin = time.time()
        b.send("select", id=id)
        b.wait_eval("drawn", "new URL(location.href).hostname!==''&&document.readyState==='complete'&&document.body.innerText.length>200", True, timeout=60)
        print(f"  {url}: {time.time() - begin:.2f} s", flush=True)
    b.quit()
    time.sleep(4)

#!/usr/bin/env python3
"""Makes crime.bin, the list of sites known for scams, fraud and phishing that the browsers stop at.

    python3 shared/crime.py FOLDER

Lists: https://github.com/blocklistproject/Lists (public domain, Unlicense).
Popular sites, which are left out because such lists hold mistakes: https://github.com/zakird/crux-top-lists.
Files that are not in FOLDER yet are fetched into it.

The result holds the first 5 bytes of a 64-bit FNV-1a hash of each host, sorted, so that the browsers can
search the file where it lies and never load it.
"""
import gzip
import pathlib
import re
import sys
import urllib.request

LISTS = "https://raw.githubusercontent.com/blocklistproject/Lists/master/"
POPULAR = "https://raw.githubusercontent.com/zakird/crux-top-lists/main/data/global/current.csv.gz"
HOST = re.compile(r"[a-z0-9_-]+(\.[a-z0-9_-]+)+")


def mark(host):
    value = 0xCBF29CE484222325
    for byte in host.encode():
        value = (value ^ byte) * 0x100000001B3 % 2**64
    return value.to_bytes(8, "big")[:5]


def parents(host):
    """The host itself and what it belongs to, without the last part alone."""
    parts = host.split(".")
    return [".".join(parts[i:]) for i in range(len(parts) - 1)]


def fetch(folder, name, url):
    path = folder / name
    if not path.exists():
        with urllib.request.urlopen(url, timeout=300) as answer:
            path.write_bytes(answer.read())
    return path.read_bytes()


def main():
    folder = pathlib.Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    listed = set()
    for name in ("scam", "fraud", "phishing"):
        for line in fetch(folder, name + ".txt", LISTS + name + ".txt").decode("utf-8", "replace").splitlines():
            host = line.split("#")[0].strip().lower().split(" ")[-1].removeprefix("www.")
            if HOST.fullmatch(host) and not host.replace(".", "").isdigit():
                listed.add(host)
    popular = set()
    for line in gzip.decompress(fetch(folder, "popular.csv.gz", POPULAR)).decode().splitlines()[1:]:
        host = line.split("//")[1].split(",")[0].split(":")[0]
        # A popular site also clears what it belongs to, which is often a service that hosts many sites.
        popular.update(parents(host.removeprefix("www.")))
    kept = {host for host in listed if host not in popular}
    kept = {host for host in kept if not any(up in kept for up in parents(host)[1:])}
    marks = sorted({mark(host) for host in kept | {"crime.ingun.example"}})
    out = pathlib.Path(__file__).with_name("crime.bin")
    out.write_bytes(b"".join(marks))
    print(f"{len(listed)} listed, {len(kept)} kept, {out.stat().st_size} bytes")


if __name__ == "__main__":
    main()

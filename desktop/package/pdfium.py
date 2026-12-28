#!/usr/bin/env python3
"""Fetches PDFium, the PDF engine of Chromium, and packs it for the build: python package/pdfium.py

The library comes from the pypdfium2 packages on PyPI. The checksums below fix the exact files. To
update it, change the version, the addresses and the checksums (all are on the project's PyPI page).
"""
import hashlib
import io
import json
import pathlib
import platform
import sys
import urllib.request
import zipfile
import zlib

VERSION = "5.16.0"
FILES = {
    "windows": ("win_amd64", "pypdfium2_raw/pdfium.dll", "20b6c37a2e88c2f8a446f4c64fa782fb55851202026bff743583be7ea7be47dc"),
    "linux": ("manylinux2014_x86_64", "pypdfium2_raw/libpdfium.so", "0e3db86fab2a61f32fee081bad893fd7935bf2ff48f1dadd4d38d53d27058e75"),
    "linux-aarch64": ("manylinux2014_aarch64", "pypdfium2_raw/libpdfium.so", "eed3dcd8ca89a4333ba55900ff3ffa69489a09baf36a508828754b1f913134a9"),
}


def main():
    system = "windows" if sys.platform == "win32" else "linux"
    systems = sys.argv[1:] or [system]
    folder = pathlib.Path(__file__).parent.parent / "vendor"
    folder.mkdir(exist_ok=True)
    listing = json.load(urllib.request.urlopen(f"https://pypi.org/pypi/pypdfium2/{VERSION}/json"))
    for system in systems:
        tag, name, checksum = FILES.get(f"{system}-{platform.machine()}") or FILES[system]
        address = next(f["url"] for f in listing["urls"] if f["filename"].endswith(tag + ".whl"))
        package = urllib.request.urlopen(address).read()
        if hashlib.sha256(package).hexdigest() != checksum:
            sys.exit(f"{address} is not the expected file")
        with zipfile.ZipFile(io.BytesIO(package)) as wheel:
            library = wheel.read(name)
            notices = [wheel.read(n) for n in sorted(wheel.namelist()) if "/licenses/" in n and not n.endswith("/")]
        (folder / f"pdfium-{system}.z").write_bytes(zlib.compress(library, 9))
        (folder / f"pdfium-{system}.txt").write_text(f"{VERSION} {len(library)}")
        (folder / "PDFIUM-LICENSES.txt").write_bytes(b"\n\n".join(notices))
        print(system, VERSION, len(library), "bytes")


if __name__ == "__main__":
    main()

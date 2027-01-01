#!/usr/bin/env python3
"""Checks that Windows programs start without the Visual C++ runtime: python imports.py <.exe, .dll or PDFium .z> ...

A computer without the Visual C++ Redistributable has no VCRUNTIME140.dll or VCRUNTIME140_1.dll, and a
program that needs them does not start at all. The test machines have them, so only this check sees it.
"""
import struct
import sys
import zlib

# The Visual C++ runtime, which Windows itself does not bring.
RUNTIME = ("vcruntime", "msvcp", "concrt", "vccorlib", "ucrtbased")


def imports(data):
    """The libraries that a program loads at start, and those it loads when first used."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    assert data[pe:pe + 4] == b"PE\0\0", "not a Windows program"
    count, optional = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    header = pe + 24
    directories = header + (112 if struct.unpack_from("<H", data, header)[0] == 0x20B else 96)
    sections = []
    for i in range(count):
        size, address, raw_size, raw = struct.unpack_from("<IIII", data, header + optional + 40 * i + 8)
        sections.append((address, max(size, raw_size), raw))

    def offset(address):
        return next(address - start + raw for start, size, raw in sections if start <= address < start + size)

    names = []
    # Entry 1 is the import table, entry 13 the table of libraries loaded when first used.
    for entry, name_at, step in ((1, 12, 20), (13, 4, 32)):
        table = struct.unpack_from("<I", data, directories + 8 * entry)[0]
        if not table:
            continue
        at = offset(table)
        while name := struct.unpack_from("<I", data, at + name_at)[0]:
            start = offset(name)
            names.append(data[start:data.index(b"\0", start)].decode("ascii"))
            at += step
    return names


def main():
    needs = []
    for path in sys.argv[1:]:
        data = open(path, "rb").read()
        if path.endswith(".z"):
            data = zlib.decompress(data)
        found = imports(data)
        runtime = [n for n in found if n.lower().startswith(RUNTIME)]
        print(f"{path}: {', '.join(found)}")
        needs += [f"{path} needs {', '.join(runtime)}"] if runtime else []
    if needs:
        sys.exit("\n".join(needs) + "\nLink the C runtime statically (.cargo/config.toml) so the program starts on every computer.")
    print("no program needs the Visual C++ runtime")


if __name__ == "__main__":
    main()

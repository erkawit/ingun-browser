"""Describes a release for the apps that look for updates: python3 update.py <folder with the files> <version> <notes.md>

Writes update.json into the folder, from release.json and the files there, and the text for the release page.
The Android file may be missing, because it is left out when there is no key to sign it.
"""
import datetime
import hashlib
import json
import pathlib
import re
import sys

FILES = {"windows": "IngUn-Browser-Setup-x64.exe", "windows-portable": "IngUn-Browser-Portable-x64.exe", "macos": "IngUn-Browser-macOS-universal.dmg"}
for machine, short in (("x86_64", "x64"), ("aarch64", "arm64")):
    FILES |= {f"linux-{kind}-{machine}": f"IngUn-Browser-Linux-{short}.{ending}" for kind, ending in (("deb", "deb"), ("rpm", "rpm"), ("tar", "tar.gz"))}

ANDROID = "IngUn-Browser-Android.apk"

folder, version = pathlib.Path(sys.argv[1]), sys.argv[2]
release = json.loads(pathlib.Path(__file__).with_name("release.json").read_text("utf-8"))
assert release["version"] == version, f"release.json is about {release['version']}, not {version}"
if (folder / ANDROID).exists():
    # With another version inside, the app would offer the same update again and again.
    gradle = (pathlib.Path(__file__).parents[2] / "android/app/build.gradle").read_text("utf-8")
    inside = re.search(r"versionName '(.+?)'", gradle)[1]
    assert inside == version, f"the Android app is {inside}, not {version}"
    FILES["android"] = ANDROID
release["date"] = datetime.date.today().isoformat()
release["files"] = {}
for kind, name in FILES.items():
    data = (folder / name).read_bytes()
    release["files"][kind] = {"name": name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}
(folder / "update.json").write_text(json.dumps(release, ensure_ascii=False, indent=1), "utf-8")
lines = []
for parts in (release["notes"]["th"], release["notes"]["en"]):
    lines += [f"### {part['title']}\n" + "\n".join(f"- {item}" for item in part["items"]) for part in parts]
pathlib.Path(sys.argv[3]).write_text("\n\n".join(lines) + "\n", "utf-8")
print(json.dumps(release["files"], indent=1))

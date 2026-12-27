#!/bin/sh
# Installs IngUn Browser for the current user, without a password: ./install.sh
# To remove it again: ./install.sh --remove
set -eu
here=$(cd "$(dirname "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$data/ingun-browser-app
entry=$data/applications/ingun-browser.desktop
icon=$data/icons/hicolor/256x256/apps/ingun-browser.png
link=$HOME/.local/bin/ingun-browser

refresh() {
    if command -v update-desktop-database > /dev/null; then update-desktop-database -q "$data/applications" || true; fi
}

if [ "${1:-}" = --remove ]; then
    rm -rf "$app"
    rm -f "$entry" "$icon" "$link"
    refresh
    echo "ลบ IngUn Browser แล้ว ข้อมูลผู้ใช้ยังอยู่ที่ $data/IngUn Browser"
    echo "IngUn Browser is removed. Your data is still in $data/IngUn Browser"
    exit
fi

missing=$(ldd "$here/ingun-browser" 2>&1 | grep 'not found' || true)
if [ -n "$missing" ]; then
    echo "ยังขาดไลบรารีของระบบ ติดตั้ง WebKitGTK 4.1 ก่อน / Some system libraries are missing. Install WebKitGTK 4.1 first:" >&2
    echo "  Arch, Manjaro:   sudo pacman -S webkit2gtk-4.1" >&2
    echo "  Debian, Ubuntu:  sudo apt install libwebkit2gtk-4.1-0" >&2
    echo "  Fedora:          sudo dnf install webkit2gtk4.1" >&2
    echo "  openSUSE:        sudo zypper install libwebkit2gtk-4_1-0" >&2
    echo "$missing" >&2
    exit 1
fi

mkdir -p "$app" "$(dirname "$entry")" "$(dirname "$icon")" "$(dirname "$link")"
# A running app keeps its old file.
cp "$here/ingun-browser" "$app/new"
chmod 755 "$app/new"
mv -f "$app/new" "$app/ingun-browser"
cp "$here/ingun-browser.png" "$icon"
sed "s|^Exec=ingun-browser|Exec=\"$app/ingun-browser\"|" "$here/ingun-browser.desktop" > "$entry"
ln -sf "$app/ingun-browser" "$link"
refresh
echo "ติดตั้ง IngUn Browser แล้ว เปิดได้จากเมนูแอป / IngUn Browser is installed. Open it from the app menu."

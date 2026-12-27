#!/bin/bash
# Packs a built app for Linux: package/linux.sh <app> <folder for the files>
# Needs dpkg-deb and rpmbuild. The app has to be built on the oldest system it should run on.
set -euo pipefail
cd "$(dirname "$0")/.."
app=$(realpath "$1") out=$(realpath -m "$2")
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $(uname -m) in
x86_64) name=x64 deb=amd64 rpm=x86_64 ;;
aarch64) name=arm64 deb=arm64 rpm=aarch64 ;;
*) echo "no package for $(uname -m)" >&2; exit 1 ;;
esac
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
umask 022

# For every distribution, installed by hand or by its script.
tar=$work/tar/ingun-browser
mkdir -p "$tar"
install -m 755 "$app" package/linux/install.sh "$tar"
install -m 644 package/linux/ingun-browser.desktop vendor/PDFIUM-LICENSES.txt "$tar"
install -m 644 ../assets/icon-256.png "$tar/ingun-browser.png"
tar -C "$work/tar" --owner=0 --group=0 --numeric-owner -czf "$out/IngUn-Browser-Linux-$name.tar.gz" ingun-browser

# What both kinds of packages hold.
root=$work/root lib=$work/root/usr/lib/ingun-browser
mkdir -p "$root/usr/bin"
install -D -m 755 "$app" "$lib/ingun-browser"
install -m 755 package/linux/update "$lib"
ln -s ../lib/ingun-browser/ingun-browser "$root/usr/bin/ingun-browser"
install -D -m 644 package/linux/ingun-browser.desktop "$root/usr/share/applications/ingun-browser.desktop"
install -D -m 644 package/linux/com.ingun.browser.policy "$root/usr/share/polkit-1/actions/com.ingun.browser.policy"
install -D -m 644 ../assets/icon-256.png "$root/usr/share/icons/hicolor/256x256/apps/ingun-browser.png"
install -D -m 644 vendor/PDFIUM-LICENSES.txt "$root/usr/share/doc/ingun-browser/PDFIUM-LICENSES.txt"

cp -a "$root" "$work/rpm"
echo rpm > "$work/rpm/usr/lib/ingun-browser/format"
cat > "$work/ingun-browser.spec" <<SPEC
Name: ingun-browser
Version: $version
Release: 1
Summary: A lightweight web browser
License: LicenseRef-IngUn
URL: https://ingun-browser.vercel.app/
Requires: curl
Recommends: polkit, xdg-utils, bubblewrap, xdg-dbus-proxy
%define _build_id_links none
%define __strip /bin/true
%define _binary_payload w9.gzdio
%description
IngUn Browser is a web browser on the WebKitGTK engine of the system, made to be small and to use little memory.
%files
/usr/bin/ingun-browser
/usr/lib/ingun-browser
/usr/share/applications/ingun-browser.desktop
/usr/share/polkit-1/actions/com.ingun.browser.policy
/usr/share/icons/hicolor/256x256/apps/ingun-browser.png
/usr/share/doc/ingun-browser
SPEC
rpmbuild -bb --quiet --target "$rpm" --define "_topdir $work/rpmbuild" --define "_rpmdir $work" --buildroot "$work/rpm" --noclean "$work/ingun-browser.spec"
mv "$work/$rpm/ingun-browser-$version-1.$rpm.rpm" "$out/IngUn-Browser-Linux-$name.rpm"

echo deb > "$lib/format"
install -m 644 package/linux/apparmor "$lib"
mkdir "$root/DEBIAN"
install -m 755 package/linux/postinst package/linux/prerm "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CONTROL
Package: ingun-browser
Version: $version
Architecture: $deb
Maintainer: IngUn <https://github.com/erkawit/ingun-browser>
Installed-Size: $(du -ks "$root/usr" | cut -f1)
Depends: libc6 (>= 2.35), libwebkit2gtk-4.1-0 (>= 2.40), libgtk-3-0 | libgtk-3-0t64, libsoup-3.0-0, libsqlite3-0, libdbus-1-3, curl
Recommends: pkexec | policykit-1, xdg-utils, bubblewrap, xdg-dbus-proxy, gstreamer1.0-libav, gstreamer1.0-plugins-good
Provides: www-browser
Section: web
Priority: optional
Homepage: https://ingun-browser.vercel.app/
Description: Lightweight web browser
 IngUn Browser uses the WebKitGTK engine of the system, and is made to be
 small and to use little memory.
CONTROL
dpkg-deb --root-owner-group -Zxz --build "$root" "$out/IngUn-Browser-Linux-$name.deb" > /dev/null
ls -l "$out"

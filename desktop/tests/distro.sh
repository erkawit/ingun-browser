#!/bin/sh
# Installs a release build in a fresh container of a distribution and opens it: distro.sh <folder with the files>. Runs as root.
set -eux
files=$1
here=$(cd "$(dirname "$0")" && pwd)
name=x64
[ "$(uname -m)" = x86_64 ] || name=arm64
. /etc/os-release
case "$ID ${ID_LIKE:-}" in
*debian*)
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -qy "$files/IngUn-Browser-Linux-$name.deb" python3 xvfb xauth procps imagemagick
    package=$files/IngUn-Browser-Linux-$name.deb ;;
fedora*)
    package=$files/IngUn-Browser-Linux-$name.rpm
    dnf install -qy "$package" python3 xorg-x11-server-Xvfb xorg-x11-xauth procps-ng ImageMagick ;;
*suse*)
    package=$files/IngUn-Browser-Linux-$name.rpm
    zypper --non-interactive install --allow-unsigned-rpm "$package" python3 xvfb-run procps ImageMagick ;;
*arch*)
    # No package: the archive with its own script.
    pacman -Syu --noconfirm --needed webkit2gtk-4.1 python xorg-server-xvfb xorg-xauth procps-ng imagemagick
    mkdir /tmp/archive
    tar -xzf "$files/IngUn-Browser-Linux-$name.tar.gz" -C /tmp/archive
    /tmp/archive/ingun-browser/install.sh
    package= ;;
esac
if [ -n "$package" ]; then
    /usr/lib/ingun-browser/update "$package" "$(sha256sum "$package" | cut -d' ' -f1)"
    if /usr/lib/ingun-browser/update "$package" 00; then exit 1; fi
fi
xvfb-run -a python3 "$here/linux.py"

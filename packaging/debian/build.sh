#!/usr/bin/env bash
# Make a .deb package for Ubuntu and Debian from an unpacked release archive.
# Usage: build.sh <folder of the archive> <version> <folder for the package>
#
# Run this on the system that built the program, because the versions of its libraries become the
# lowest ones that the package accepts.
set -euo pipefail

archive=$(realpath "$1")
version=$2
mkdir -p "$3"
output=$(realpath "$3")
root=$(realpath "$(dirname "$0")/../..")
architecture=$(dpkg --print-architecture)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
package=$work/package

install -Dm755 "$archive/lumenark" "$package/usr/bin/lumenark"
install -Dm644 -t "$package/usr/share/lumenark/locales" "$archive"/locales/*.ftl
install -Dm644 -t "$package/usr/share/doc/lumenark" "$archive/LICENSE" "$archive/NOTICE"
install -Dm644 "$root/packaging/debian/copyright" "$package/usr/share/doc/lumenark/copyright"
install -Dm644 -t "$package/usr/share/applications" "$root/assets/icons/linux/lumenark.desktop"
install -Dm644 -t "$package/usr/share/icons/hicolor/scalable/apps" "$root/assets/icons/lumenark.svg"
cp -r "$root/assets/icons/linux/hicolor" "$package/usr/share/icons/"
# Files keep their permissions when copied, and these must be readable for everybody.
chmod -R u=rwX,go=rX "$package"

# Finds the libraries that the program is linked with, such as libc6 and its lowest version.
mkdir "$work/debian"
touch "$work/debian/control"
linked=$(cd "$work" && dpkg-shlibdeps -O package/usr/bin/lumenark | sed -n 's/^shlibs:Depends=//p')
if [ -z "$linked" ]; then
  echo "dpkg-shlibdeps found no libraries" >&2
  exit 1
fi

# The program loads all others while running, so they are listed here:
# - Depends: the window, its graphics, and fonts
# - Recommends: graphics drivers, tethering, and decoders for HEIC, WebP, and JPEG XL. A name differs
#   between versions of Ubuntu and Debian where there is a "|"
mkdir "$package/DEBIAN"
cat > "$package/DEBIAN/control" << EOF
Package: lumenark
Version: ${version//-/\~}-1
Architecture: $architecture
Maintainer: Apertune Dev <dev@apertune.dev>
Installed-Size: $(du -k -s --apparent-size "$package/usr" | cut -f1)
Section: graphics
Priority: optional
Homepage: https://github.com/Apertune-Dev/Lumenark
Depends: $linked, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libvulkan1, libfontconfig1, hicolor-icon-theme
Recommends: mesa-vulkan-drivers, libgphoto2-6t64 | libgphoto2-6, libheif1, libheif-plugin-libde265 | libde265-0, libwebp7, libwebpmux3, libjxl0.11 | libjxl0.10 | libjxl0.9 | libjxl0.8 | libjxl0.7
Description: Open-source RAW photo editor and photo library
 Lumenark edits RAW photos with layers and masks, without changing the
 original files, and manages them in a library with folders, keywords, and
 ratings.
EOF

# "~" sorts before the final version, but GitHub would change it in the name of a file. Without xz,
# Ubuntu uses a compression that older versions of Debian cannot read.
dpkg-deb --root-owner-group -Zxz --build "$package" "$output/lumenark_${version}_$architecture.deb"

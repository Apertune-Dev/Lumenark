#!/usr/bin/env bash
# Package the Lumenark binary as a macOS app in a zip file.
# Usage: bundle.sh <binary> <version> <output.zip>
set -euo pipefail

binary=$1
version=$2
output=$3
here=$(cd "$(dirname "$0")" && pwd)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Lumenark.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

install -m 755 "$binary" "$app/Contents/MacOS/lumenark"
cp "$here/../../assets/icons/macos/lumenark.icns" "$app/Contents/Resources/"
# These versions may only contain numbers and dots.
sed "s/@VERSION@/${version%%-*}/" "$here/Info.plist" > "$app/Contents/Info.plist"
cp "$here/../../LICENSE" "$app/Contents/Resources/LICENSE"
cp "$here/../../NOTICE" "$app/Contents/Resources/NOTICE"

# Apple Silicon runs only signed programs. "-" signs without a developer
# certificate, so users must still confirm the first start in System Settings.
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$output"

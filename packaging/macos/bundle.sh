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
cp -R "$here/../../crates/lumenark-app/src/locales" "$app/Contents/Resources/locales"

# Apple Silicon requires signed programs. "-" creates an ad-hoc signature without an
# Apple account or developer certificate. This is not Developer ID signing or notarization,
# so Gatekeeper can still ask users to confirm the first start. The current bundle has no
# nested frameworks or helpers, so "--deep" is not needed. If nested code is added, sign each
# nested bundle before signing the enclosing app.
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$output"

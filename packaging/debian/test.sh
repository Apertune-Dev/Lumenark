#!/usr/bin/env bash
# Install a .deb package on a clean Ubuntu or Debian, check its files, and start the app.
# Run this as root in a container, because it changes the system.
# Usage: test.sh <package.deb>
set -euo pipefail

package=$(realpath "$1")
packaging=$(realpath "$(dirname "$0")/..")
export DEBIAN_FRONTEND=noninteractive

# The images of containers leave out documents, which also hides the licenses.
rm -f /etc/dpkg/dpkg.cfg.d/excludes
apt-get update -q
# Without recommended packages, this shows whether the required ones are enough.
apt-get install -y -q --no-install-recommends "$package"
if ldd /usr/bin/lumenark | grep "not found"; then exit 1; fi
test -f /usr/share/lumenark/locales/de.ftl
test -f /usr/share/icons/hicolor/256x256/apps/lumenark.png

# These belong to every desktop, but not to the container.
apt-get install -y -q --no-install-recommends python3 desktop-file-utils xvfb xauth mesa-vulkan-drivers
python3 "$packaging/check_package_notices.py" /usr/share/doc/lumenark
desktop-file-validate /usr/share/applications/lumenark.desktop
xvfb-run -a "$packaging/smoke-test.sh" /usr/bin/lumenark

# Most users have Wayland. What GNOME's Mutter needs for this depends on its version.
try_app=$packaging/../scripts/try_app.py
apt-get install -y -q --no-install-recommends mutter
read -ra missing <<< "$(python3 "$try_app" packages)"
apt-get install -y -q --no-install-recommends "${missing[@]}"
python3 "$try_app" check "$packaging/smoke-test.sh" /usr/bin/lumenark

# Every recommended package must exist in one of its versions.
recommended=$(dpkg-deb -f "$package" Recommends)
IFS=',' read -ra groups <<< "$recommended"
for group in "${groups[@]}"; do
  found=
  for name in ${group//|/ }; do
    if apt-cache show "$name" > /dev/null 2>&1; then found=$name; fi
  done
  if [ -z "$found" ]; then
    echo "::error::No package for: $group"
    exit 1
  fi
done

# Removing it leaves nothing behind.
apt-get remove -y -q lumenark
test ! -e /usr/bin/lumenark
test ! -e /usr/share/lumenark

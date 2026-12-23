#!/bin/sh
# Rebuild lensfun.xml.gz from a checkout of https://github.com/lensfun/lensfun.
# Usage: assets/lensfun/update.sh path/to/lensfun
set -eu
source=$1
target=$(cd "$(dirname "$0")" && pwd)
commit=$(git -C "$source" rev-parse --short=12 HEAD)
date=$(git -C "$source" log -1 --format=%cs)
{
    echo "<lensdatabase version=\"2\" date=\"$date\" commit=\"$commit\">"
    # Every file has the same root element. One is enough. Indentation is not needed.
    for file in "$source"/data/db/*.xml; do
        sed -e 's/<?xml[^>]*?>//' -e 's/<!DOCTYPE[^>]*>//' \
            -e 's/<lensdatabase[^>]*>//' -e 's/<\/lensdatabase>//' \
            -e 's/^[[:space:]]*//' "$file"
        echo
    done
    echo "</lensdatabase>"
} | gzip -9n >"$target/lensfun.xml.gz"
cp "$source/data/COPYING.CC_BY-SA_3.0" "$target/" 2>/dev/null ||
    cp "$source/docs/cc-by-sa-3.0.txt" "$target/COPYING.CC_BY-SA_3.0"
echo "Database of $date ($commit)"

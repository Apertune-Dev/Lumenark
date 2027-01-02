#!/bin/sh
# Download the C2PA trust lists for a release.
# Usage: assets/c2pa/update.sh
# After running it, note the new list issue date in README.md and in
# crates/lumenark-services/src/credentials.rs, then run the tests.
set -eu
target=$(cd "$(dirname "$0")" && pwd)
base=https://raw.githubusercontent.com/c2pa-org/conformance-public/main/trust-list
curl -fsSL -o "$target/C2PA-TRUST-LIST.pem" "$base/C2PA-TRUST-LIST.pem"
curl -fsSL -o "$target/C2PA-TSA-TRUST-LIST.pem" "$base/C2PA-TSA-TRUST-LIST.pem"
curl -fsSL -o "$target/LICENSE-CC-BY-4.0.txt" \
    https://raw.githubusercontent.com/c2pa-org/conformance-public/main/LICENSE
# The issue date of each list, from its JSON companion.
for list in C2PA-TRUST-LIST C2PA-TSA-TRUST-LIST; do
    curl -fsSL "$base/$list.json" | grep -o '"ListIssueDateTime": "[^"]*"' | head -1
done

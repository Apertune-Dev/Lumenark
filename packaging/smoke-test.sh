#!/usr/bin/env bash
# Check that a packaged program starts, opens its window and catalog, and keeps running.
# Usage: smoke-test.sh <program>
set -euo pipefail

program=$1
log=$(mktemp)
"$program" > "$log" 2>&1 &
pid=$!

fail() {
  echo "::error::$program: $1"
  cat "$log"
  kill "$pid" 2> /dev/null || true
  exit 1
}

for _ in $(seq 60); do
  kill -0 "$pid" 2> /dev/null || fail "ended while starting"
  # The window and the graphics exist before the catalog is opened.
  if grep -q "Opened catalog" "$log"; then
    # The first pictures are drawn after that.
    sleep 5
    kill -0 "$pid" 2> /dev/null || fail "ended after starting"
    if grep -q "panicked at" "$log"; then fail "panicked"; fi
    kill "$pid"
    cat "$log"
    echo "$program works"
    exit 0
  fi
  sleep 1
done
fail "did not open its catalog within a minute"

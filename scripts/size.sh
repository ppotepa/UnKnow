#!/bin/sh
# Builds the release game and headless binary and reports their sizes. The game is the
# package: its size is checked against the 500,000-byte target of decision 38 (advisory).
# The headless binary is reported for information. CARGO_TARGET_DIR is honoured, so a build
# can go outside the repository.
set -e
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
cargo build --release -p app-game -p app-headless -q
for name in uknown uknown-headless; do
  exe="$target/release/$name.exe"
  [ -f "$exe" ] || exe="$target/release/$name"
  bytes=$(wc -c < "$exe" | tr -d ' ')
  echo "$name: $bytes bytes ($exe)"
  if [ "$name" = uknown ] && [ "$bytes" -gt 500000 ]; then
    echo "warning: above the 500,000 byte target"
  fi
done

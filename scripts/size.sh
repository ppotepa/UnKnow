#!/bin/sh
# Builds the release game and headless binary and reports their sizes, for information: there
# is no limit (decision 403). CARGO_TARGET_DIR is honoured, so a build can go outside the
# repository.
set -e
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
cargo build --release -p app-game -p app-headless -q
for name in uknown uknown-headless; do
  exe="$target/release/$name.exe"
  [ -f "$exe" ] || exe="$target/release/$name"
  bytes=$(wc -c < "$exe" | tr -d ' ')
  echo "$name: $bytes bytes ($exe)"
done

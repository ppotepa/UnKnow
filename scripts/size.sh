#!/bin/sh
# Builds the release game and reports the package size against the target.
set -e
cd "$(dirname "$0")/.."
cargo build --release -p app-game -q
exe=target/release/uknown.exe
[ -f "$exe" ] || exe=target/release/uknown
bytes=$(wc -c < "$exe" | tr -d ' ')
echo "package: $bytes bytes ($exe)"
if [ "$bytes" -gt 500000 ]; then
  echo "warning: above the 500,000 byte target"
fi

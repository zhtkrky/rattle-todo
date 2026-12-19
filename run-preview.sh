#!/usr/bin/env bash
# Native Rust preview only: deliberately strips Rattle's proof annotations.
set -euo pipefail

root=$(cd -- "$(dirname -- "$0")" && pwd)
build=$(mktemp -d)
trap 'rm -rf -- "$build"' EXIT

cp "$root/src/main.rs" "$build/main.rs"
grep -v -e '^#\[total\]$' -e '^    ensures {' "$root/src/rules.rt" > "$build/rules.rs"
rustc --edition=2024 "$build/main.rs" -o "$build/todo"
"$build/todo"

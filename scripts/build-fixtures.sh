#!/usr/bin/env bash
# Rebuilds fixtures/*.wasm from the example contracts under examples/.
#
# The test suite runs against the committed wasm so that `cargo test` needs no
# wasm target, no stellar-cli and no network. Building needs stellar-cli
# v25.2+ (soroban-sdk refuses plain `cargo build` for contracts). Run this after changing an example contract and
# commit the result together with the change.
set -euo pipefail
cd "$(dirname "$0")/.."

for dir in examples/*/; do
  name=$(basename "$dir")
  echo "building examples/$name"
  (cd "$dir" && stellar contract build --quiet >/dev/null)
  crate=$(sed -n 's/^name *= *"\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1 | tr '-' '_')
  cp "$dir/target/wasm32v1-none/release/$crate.wasm" "fixtures/$name.wasm"
  echo "  -> fixtures/$name.wasm ($(wc -c < "fixtures/$name.wasm" | tr -d ' ') bytes)"
done

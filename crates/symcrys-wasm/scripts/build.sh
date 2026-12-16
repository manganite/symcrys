#!/bin/sh
# Builds the WebAssembly module in release and its glue for the target `web` into `pkg/`. Needs
# the Rust target `wasm32-unknown-unknown` and the `wasm-bindgen` of the version that
# `Cargo.lock` holds for the crate `wasm-bindgen`.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
workspace=$(cd "$package/../.." && pwd)

cargo build --manifest-path "$workspace/Cargo.toml" --locked --release \
  --target wasm32-unknown-unknown -p symcrys-wasm
rm -rf "$package/pkg"
wasm-bindgen --target web --out-dir "$package/pkg" \
  "${CARGO_TARGET_DIR:-$workspace/target}/wasm32-unknown-unknown/release/symcrys_wasm.wasm"

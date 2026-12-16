#!/bin/sh
# Builds the package: the WebAssembly module in release and its glue for the target `web` into
# `pkg/`, then the layer in TypeScript (`ts/`) into `dist/`, typed against the declarations that
# wasm-bindgen generates. Needs the Rust target `wasm32-unknown-unknown`, the `wasm-bindgen` of
# the version that `Cargo.lock` holds for the crate `wasm-bindgen`, and the tools of `npm ci`.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
workspace=$(cd "$package/../.." && pwd)
tsc="$package/node_modules/.bin/tsc"

cargo build --manifest-path "$workspace/Cargo.toml" --locked --release \
  --target wasm32-unknown-unknown -p symcrys-wasm
rm -rf "$package/pkg" "$package/dist"
wasm-bindgen --target web --out-dir "$package/pkg" \
  "${CARGO_TARGET_DIR:-$workspace/target}/wasm32-unknown-unknown/release/symcrys_wasm.wasm"
"$tsc" -p "$package/tsconfig.json"
"$tsc" -p "$package/tsconfig.web.json"

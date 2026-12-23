#!/bin/sh
# Builds the package: the WebAssembly module in the profile `wasm` of the workspace (optimised for
# size, Cargo.toml) and its glue for the target `web` into `pkg/`, then the members of the
# enumerations of the crate into `ts/members.ts`, checking that the unions the modules declare are
# those of `crates/members.txt` (`scripts/members.mjs --check`; `npm run members` writes them), and
# the layer in TypeScript (`ts/`) into `dist/`, typed against the declarations that wasm-bindgen
# generates, and copies the licence of the repository, which `npm pack` takes from beside
# `package.json`. Needs the Rust target `wasm32-unknown-unknown`, the
# `wasm-bindgen` of the version that `Cargo.lock` holds for the crate `wasm-bindgen`, and the tools
# of `npm ci`.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
workspace=$(cd "$package/../.." && pwd)
tsc="$package/node_modules/.bin/tsc"

cargo build --manifest-path "$workspace/Cargo.toml" --locked --profile wasm \
  --target wasm32-unknown-unknown -p symcrys-wasm
rm -rf "$package/pkg" "$package/dist"
wasm-bindgen --target web --out-dir "$package/pkg" \
  "${CARGO_TARGET_DIR:-$workspace/target}/wasm32-unknown-unknown/wasm/symcrys_wasm.wasm"
node "$package/scripts/members.mjs" --check
"$tsc" -p "$package/tsconfig.json"
"$tsc" -p "$package/tsconfig.web.json"
cp "$workspace/LICENSE" "$package/LICENSE"

#!/bin/sh
# Packs the built package, or takes the tarball given as the argument, installs it and the
# TypeScript of `devDependencies` into an empty project, and runs the tests there: `tsc` on the
# usage file and the tests of Node, which import the package by its name, as a caller of the
# published package does, the usage files also with `exactOptionalPropertyTypes`. The project lies
# at `crates/symcrys-wasm` of a temporary directory, beside a copy of `crates/MAPPING.md`,
# `crates/members.txt`, the TypeScript examples of the guide (`docs/examples/*.ts`), their options
# (`docs/tsconfig.json`), its pages (`docs/*.md`) and the README of the repository, so that the
# tests of the mapping, of the guide, of the links to it and of the examples find them and
# `tests/missing.txt` where they find them in the checkout.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
project="$root/crates/symcrys-wasm"
mkdir -p "$project/tests" "$root/docs/examples"
cp "$package/../MAPPING.md" "$package/../members.txt" "$root/crates/"
cp "$package/../../docs/tsconfig.json" "$package"/../../docs/*.md "$root/docs/"
cp "$package"/../../docs/examples/*.ts "$root/docs/examples/"
cp "$package/../../README.md" "$root/"

typescript=$(node -p "require('$package/package.json').devDependencies.typescript")
if [ $# -gt 0 ]; then
  cp "$1" "$project/symcrys.tgz"
else
  tarball=$(cd "$package" && npm pack --silent --pack-destination "$project")
  mv "$project/$tarball" "$project/symcrys.tgz"
fi
cd "$project"
printf '{ "private": true, "type": "module" }\n' > package.json
npm install --silent --no-audit --no-fund ./symcrys.tgz "typescript@$typescript"
cp "$package"/tests/*.js "$package"/tests/*.ts "$package"/tests/tsconfig*.json \
  "$package/tests/missing.txt" tests/
npx --no-install tsc -p tests/tsconfig.json
npx --no-install tsc -p tests/tsconfig.exact.json
node --test "tests/*.test.js"

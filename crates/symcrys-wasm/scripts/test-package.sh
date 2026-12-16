#!/bin/sh
# Packs the built package, installs the tarball into an empty project and runs the tests that
# import the package by its name there, as a caller of the published package does.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
project=$(mktemp -d)
trap 'rm -rf "$project"' EXIT

tarball=$(cd "$package" && npm pack --silent --pack-destination "$project")
cd "$project"
printf '{ "private": true, "type": "module" }\n' > package.json
npm install --silent --no-audit --no-fund "./$tarball"
cp "$package/tests/package.test.js" .
node --test package.test.js

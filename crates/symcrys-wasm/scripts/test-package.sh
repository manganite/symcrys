#!/bin/sh
# Packs the built package, installs the tarball and the TypeScript of `devDependencies` into an
# empty project, and runs the tests there: `tsc` on the usage file and the tests of Node, which
# import the package by its name, as a caller of the published package does.
set -eu

package=$(cd "$(dirname "$0")/.." && pwd)
project=$(mktemp -d)
trap 'rm -rf "$project"' EXIT

typescript=$(node -p "require('$package/package.json').devDependencies.typescript")
tarball=$(cd "$package" && npm pack --silent --pack-destination "$project")
cd "$project"
printf '{ "private": true, "type": "module" }\n' > package.json
npm install --silent --no-audit --no-fund "./$tarball" "typescript@$typescript"
mkdir tests
cp "$package"/tests/*.test.js "$package/tests/usage.ts" tests/
cat > tsconfig.json <<'EOF'
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "target": "es2022",
    "types": []
  },
  "include": ["tests/usage.ts"]
}
EOF
npx --no-install tsc -p tsconfig.json
node --test "tests/*.test.js"

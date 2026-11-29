// Bundles the built TypeScript package (packages/ts/dist/, npm run build first) into one script for
// the Python package (npm run bundle:python). The script runs in the JavaScript engine of the
// Python package (quickjs-ng) and defines one global object, `__symcrys`, the whole boundary
// between the two languages:
//
//   __symcrys.call(name, argsJson) → resultJson   calls an exported function with JSON arguments;
//                                                  the result is {"result": …} or {"error": {name, message}}
//   __symcrys.value(name) → json                   an exported constant
//   __symcrys.exports() → json                     names and kinds ("function", "value") of all exports
//
// A plain name (`tensorForm`) is an export of the crystallographic API (dist/index.js), a name with
// the prefix `magnetic.` (`magnetic.tensorForm`) one of the magnetic API (dist/magnetic.js), a name
// with the prefix `plane.` (`plane.operations`) one of the plane API (dist/plane.js).
//
// Writes packages/python/src/symcrys/_bundle.js (not committed; built for every Python build and
// test). Checks that dist/ reports the version of packages/ts/package.json and of
// packages/python/pyproject.toml, so the Python package always carries the TypeScript code of its
// own version.

import { readFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'esbuild';

const root = fileURLToPath(new URL('..', import.meta.url));
const tsPackage = JSON.parse(readFileSync(`${root}packages/ts/package.json`, 'utf8'));
const pyproject = readFileSync(`${root}packages/python/pyproject.toml`, 'utf8');
const pyVersion = pyproject.match(/^version = "([^"]+)"$/m)?.[1];
const dist = `${root}packages/ts/dist/index.js`;
const { VERSION } = await import(pathToFileURL(dist).href);

const errors = [];
if (VERSION !== tsPackage.version)
  errors.push(`dist/ reports ${VERSION}, packages/ts/package.json ${tsPackage.version}`);
if (pyVersion !== tsPackage.version)
  errors.push(`pyproject.toml has ${pyVersion}, packages/ts/package.json ${tsPackage.version}`);
if (errors.length > 0) {
  console.error(errors.map((e) => `bundle:python: ${e}; run npm run build, keep the versions equal`).join('\n'));
  process.exit(1);
}

const entry = `
import * as classes from ${JSON.stringify(dist.replaceAll('\\', '/'))};
import * as magnetic from ${JSON.stringify(dist.replaceAll('\\', '/').replace(/index\.js$/, 'magnetic.js'))};
import * as plane from ${JSON.stringify(dist.replaceAll('\\', '/').replace(/index\.js$/, 'plane.js'))};
import { resultJson } from ${JSON.stringify(fileURLToPath(new URL('./python-result.mjs', import.meta.url)).replaceAll('\\', '/'))};
const failure = (e) => ({ error: { name: (e && e.name) || 'Error', message: String((e && e.message) || e) } });
const entries = { '': classes, 'magnetic.': magnetic, 'plane.': plane };
const find = (name) => {
  const prefix = name.slice(0, name.indexOf('.') + 1);
  const entry = Object.hasOwn(entries, prefix) ? entries[prefix] : undefined;
  const key = name.slice(prefix.length);
  return entry && Object.hasOwn(entry, key) ? entry[key] : undefined;
};
globalThis.__symcrys = {
  call(name, argsJson) {
    try {
      const f = find(name);
      if (typeof f !== 'function') throw new TypeError(name + ' is not a function of symcrys');
      return resultJson(name, f(...JSON.parse(argsJson)));
    } catch (e) {
      return JSON.stringify(failure(e));
    }
  },
  value(name) {
    const v = find(name);
    if (v === undefined || typeof v === 'function') throw new TypeError(name + ' is not a value of symcrys');
    return JSON.stringify(v);
  },
  exports() {
    return JSON.stringify(
      Object.entries(entries).flatMap(([prefix, entry]) =>
        Object.keys(entry).map((name) => [prefix + name, typeof entry[name] === 'function' ? 'function' : 'value']),
      ),
    );
  },
};
`;

await build({
  stdin: { contents: entry, resolveDir: root, sourcefile: 'python-entry.js', loader: 'js' },
  bundle: true,
  format: 'iife',
  target: 'es2022',
  platform: 'neutral',
  legalComments: 'none',
  banner: { js: `// symcrys ${VERSION}, bundled for the Python package by scripts/bundle-python.mjs. MIT licence.` },
  outfile: `${root}packages/python/src/symcrys/_bundle.js`,
  logLevel: 'warning',
});
console.log(`bundle:python: symcrys ${VERSION} → packages/python/src/symcrys/_bundle.js`);

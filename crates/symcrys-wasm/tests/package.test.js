// The package as a caller in Node imports it, by its name: from this checkout, and from the
// packed tarball installed into an empty project (`scripts/test-package.sh`).

import assert from 'node:assert/strict';
import { readdir, readFile, stat } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import ts from 'typescript';
import * as symcrys from 'symcrys';
import { version } from 'symcrys';
import manifest from 'symcrys/package.json' with { type: 'json' };

test('the version of the crate is that of the package', () => {
  assert.equal(version(), manifest.version);
});

test('the package holds its licence', async () => {
  assert.equal(manifest.license, 'MIT');
  const licence = await readFile(new URL('LICENSE', import.meta.resolve('symcrys/package.json')), 'utf8');
  assert.match(licence, /^MIT License\n\nCopyright/);
});

test('require loads the entry for Node, which has no top-level await', () => {
  const required = createRequire(import.meta.url)('symcrys');
  assert.equal(required.version(), manifest.version);
  assert.deepEqual(Object.keys(required).sort(), Object.keys(symcrys).sort());
});

test('bundlers keep the initialisation of the module', () => {
  // The web entry initialises the module as a side effect of its import; a bundler told that the
  // package, or that entry, has none would drop it.
  assert.ok([undefined, true].includes(manifest.sideEffects), 'no `sideEffects` in package.json');
});

test('the modules keep to the syntax of the browsers that the README names', async () => {
  // The two parts of ES2022 and before that Safari has from 16.4 on only, where the rest of what the
  // package uses runs from 15.4: a `static` block of a class, and a look behind in a regular
  // expression. The compiler lowers neither for the target of the package.
  const directory = new URL('./', import.meta.resolve('symcrys/package.json'));
  const layer = (await readdir(new URL('dist/', directory))).filter((n) => n.endsWith('.js'));
  assert.ok(layer.length > 0, 'the modules of `dist/`');
  const found = [];
  for (const name of [...layer.map((n) => `dist/${n}`), 'pkg/symcrys_wasm.js']) {
    const source = ts.createSourceFile(name, await readFile(new URL(name, directory), 'utf8'), ts.ScriptTarget.ES2022);
    const visit = (node) => {
      if (ts.isClassStaticBlockDeclaration(node)) found.push(`${name}: a static block`);
      if (ts.isRegularExpressionLiteral(node) && /\(\?<[=!]/.test(node.text)) found.push(`${name}: ${node.text}`);
      ts.forEachChild(node, visit);
    };
    visit(source);
  }
  assert.deepEqual(found, []);
});

test('the module stays within its budget of size', async () => {
  // `crates/MAPPING.md`, decision 18, which records what the module measures in the profile
  // `wasm`: the budget of 4 MiB holds while the bindings are built, and is measured again and
  // fixed once the package binds the whole API. It changes with that decision only.
  const budget = 4 * 1024 * 1024;
  const module = new URL('pkg/symcrys_wasm_bg.wasm', import.meta.resolve('symcrys/package.json'));
  const { size } = await stat(module);
  assert.ok(size <= budget, `the module has ${size} bytes, beyond its budget of ${budget}`);
});

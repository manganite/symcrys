// The package as a caller in Node imports it, by its name: from this checkout, and from the
// packed tarball installed into an empty project (`scripts/test-package.sh`).

import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import * as symcrys from 'symcrys';
import { version } from 'symcrys';
import manifest from 'symcrys/package.json' with { type: 'json' };

test('the version of the crate is that of the package', () => {
  assert.equal(version(), manifest.version);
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

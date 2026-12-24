// The entry for browsers, bundlers and CDNs (the condition `default` of `exports`), imported in Node
// by its path, as by an application that serves copies of `dist/` and `pkg/` without a bundler and
// runs its tests in Node.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

test('the glue alone names the module as a file for a bundler', async () => {
  // A bundler that follows `new URL('<path>', import.meta.url)` would take the file twice from two of
  // them; one that does not leaves both as they are, and the glue looks for it beside the bundle.
  const literal = /new URL\(\s*(['"`])[^'"`]*\.wasm\1/g;
  const glue = await readFile(new URL('pkg/symcrys_wasm.js', packageDirectory), 'utf8');
  assert.equal(glue.match(literal)?.length, 1);
  const entry = await readFile(new URL(manifest.exports['.'].default, packageDirectory), 'utf8');
  assert.equal(entry.match(literal), null);
});

test('the web entry loads in Node by its path', async () => {
  const web = await import(new URL(manifest.exports['.'].default, packageDirectory).href);
  assert.equal(web.version(), manifest.version);
  assert.equal(web.CrystalClass.of('m-3m').order(), 48);
});

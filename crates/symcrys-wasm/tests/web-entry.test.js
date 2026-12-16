// The entry for browsers, bundlers and CDNs (the condition `default` of `exports`), run in Node
// with a `fetch` that serves the files of the package as a web server serves them.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

test('the web entry initialises the module before its import resolves', async () => {
  const fetches = [];
  const nodeFetch = globalThis.fetch;
  globalThis.fetch = async (url) => {
    fetches.push(new URL(url));
    return new Response(await readFile(new URL(url)), {
      headers: { 'Content-Type': 'application/wasm' },
    });
  };
  try {
    const web = await import(new URL(manifest.exports['.'].default, packageDirectory).href);
    assert.equal(web.version(), manifest.version);
    assert.equal(fetches.length, 1);
    assert.ok(fetches[0].href.startsWith(packageDirectory.href));
    assert.ok(fetches[0].pathname.endsWith('.wasm'));
    const node = await import('symcrys');
    assert.deepEqual(Object.keys(web).sort(), Object.keys(node).sort());
  } finally {
    globalThis.fetch = nodeFetch;
  }
});

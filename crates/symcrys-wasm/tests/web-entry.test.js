// The entry for browsers, bundlers and CDNs (the condition `default` of `exports`), run in Node
// as in a browser: without the modules of Node that a program finds by `process`, and with a `fetch`
// that serves the files of the package as a web server serves them. How it loads in Node itself is
// in `web-entry-in-node.test.js`, a process of its own, since a process holds the module once.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

test('the web entry initialises the module before its import resolves', async () => {
  const fetches = [];
  const nodeFetch = globalThis.fetch;
  const { getBuiltinModule } = process;
  process.getBuiltinModule = undefined;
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
    process.getBuiltinModule = getBuiltinModule;
  }
});

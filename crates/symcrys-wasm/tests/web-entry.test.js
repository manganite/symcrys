// The entry for browsers, bundlers and CDNs (`js/index.js`), run in Node with a `fetch` that
// serves the files of this checkout as a web server serves them.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

test('the web entry initialises the module before its import resolves', async () => {
  const fetches = [];
  const nodeFetch = globalThis.fetch;
  globalThis.fetch = async (url) => {
    fetches.push(String(url));
    return new Response(await readFile(new URL(url)), {
      headers: { 'Content-Type': 'application/wasm' },
    });
  };
  try {
    const { version } = await import('../js/index.js');
    const manifest = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'));
    assert.equal(version(), manifest.version);
    assert.deepEqual(fetches, [new URL('../pkg/symcrys_wasm_bg.wasm', import.meta.url).href]);
  } finally {
    globalThis.fetch = nodeFetch;
  }
});

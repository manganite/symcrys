// The package as a caller in Node imports it, by its name: from this checkout, and from the
// packed tarball installed into an empty project (`scripts/test-package.sh`).

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { version } from 'symcrys';
import manifest from 'symcrys/package.json' with { type: 'json' };

test('the version of the crate is that of the package', () => {
  assert.equal(version(), manifest.version);
});

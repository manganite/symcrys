// The installed package loaded by require in Node (scripts/check-package.mjs): the entries of
// `exports` have the condition `default`, so that require('symcrys') loads the ES modules.
const { check } = require('./checks.js');

const failures = check(
  require('symcrys'),
  require('symcrys/magnetic'),
  require('symcrys/plane'),
  require('symcrys/package.json').version,
);
for (const failure of failures) console.error(failure);
process.exitCode = failures.length === 0 ? 0 : 1;

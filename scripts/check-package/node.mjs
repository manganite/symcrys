// The installed package imported as ES modules in Node (scripts/check-package.mjs).
import * as classes from 'symcrys';
import * as magnetic from 'symcrys/magnetic';
import * as plane from 'symcrys/plane';
import pkg from 'symcrys/package.json' with { type: 'json' };
import { check } from './checks.js';

const failures = check(classes, magnetic, plane, pkg.version);
for (const failure of failures) console.error(failure);
process.exitCode = failures.length === 0 ? 0 : 1;

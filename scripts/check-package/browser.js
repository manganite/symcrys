// The installed package in the browser (scripts/check-package.mjs): bundled by esbuild for the
// browser and loaded in headless Chrome, which prints the page; the result is the text of #result.
import * as classes from 'symcrys';
import * as magnetic from 'symcrys/magnetic';
import * as plane from 'symcrys/plane';
import pkg from 'symcrys/package.json' with { type: 'json' };
import { check } from './checks.js';

const result = /** @type {HTMLElement} */ (document.getElementById('result'));
try {
  result.textContent = JSON.stringify({ failures: check(classes, magnetic, plane, pkg.version) });
} catch (error) {
  result.textContent = JSON.stringify({ failures: [`${error instanceof Error ? error.stack : String(error)}`] });
}

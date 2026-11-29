import js from '@eslint/js';
import { defineConfig } from 'eslint/config';
import globals from 'globals';
import tseslint from 'typescript-eslint';

// Environment APIs the library must not use (GUIDE.md, "Library code"). Most of them already
// fail the type check of the library code (no DOM, no Node types); this list also catches access
// through globalThis or self.
const RESTRICTED_GLOBALS = [
  'globalThis',
  'self',
  'window',
  'document',
  'navigator',
  'localStorage',
  'sessionStorage',
  'fetch',
  'console',
  'process',
  'Buffer',
  'require',
  '__dirname',
  '__filename',
].map((name) => ({ name, message: 'symcrys runs in browsers and in Node: no environment APIs in library code.' }));

// BigInt in library code (GUIDE.md, "Library code"): only for an exact decision that the rounding of
// doubles would hide, in the one module that makes such decisions.
const BIGINT_MESSAGE = 'BigInt only for an exact decision, in metricCheck.ts (GUIDE.md, "Library code").';
const RESTRICTED_BIGINT = [
  { selector: 'Literal[bigint]', message: BIGINT_MESSAGE },
  // Every reference: a call, BigInt.asIntN, BigInt passed as a value, the BigInt arrays.
  { selector: 'Identifier[name=/^(BigInt|BigInt64Array|BigUint64Array)$/]', message: BIGINT_MESSAGE },
  { selector: 'TSBigIntKeyword', message: BIGINT_MESSAGE },
];
const BIGINT_ALLOWED = ['packages/ts/src/metricCheck.ts'];

// Test-only code (GUIDE.md, "Correctness and tests"): not shipped, may use Node.
const TEST_ONLY = ['packages/ts/src/**/*.test.ts', 'packages/ts/src/**/testUtils/**'];

export default defineConfig([
  { ignores: ['**/dist/', '**/node_modules/', 'references/', 'packages/python/', 'build/'] },
  { linterOptions: { reportUnusedDisableDirectives: 'error' } },
  js.configs.recommended,
  tseslint.configs.recommended,
  {
    rules: {
      '@typescript-eslint/no-unused-vars': [
        'error',
        { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrors: 'none' },
      ],
    },
  },
  {
    // Library code: relative imports only (no runtime dependencies), no environment APIs.
    files: ['packages/ts/src/**/*.ts'],
    ignores: TEST_ONLY,
    rules: {
      'no-restricted-globals': ['error', ...RESTRICTED_GLOBALS],
      'no-restricted-syntax': ['error', ...RESTRICTED_BIGINT],
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              regex: '^(?!\\.{1,2}/)',
              message: 'symcrys has no runtime dependencies: import only relative modules.',
            },
          ],
        },
      ],
    },
  },
  {
    files: BIGINT_ALLOWED,
    rules: { 'no-restricted-syntax': 'off' },
  },
  {
    files: [...TEST_ONLY, 'scripts/**', 'audit/**', 'docs/examples/**', '*.config.{js,ts}'],
    ignores: ['docs/examples/browser/**'],
    languageOptions: { globals: globals.node },
  },
  {
    // The browser example of the site (docs/browser.md): a page script, with the browser's globals.
    files: ['docs/examples/browser/**'],
    languageOptions: { globals: globals.browser },
  },
  {
    // The checks of the installed package (scripts/check-package.mjs): browser.js runs in a page, and
    // require.cjs loads the package by require, as a CommonJS user does.
    files: ['scripts/check-package/browser.js'],
    languageOptions: { globals: globals.browser },
  },
  {
    files: ['scripts/check-package/require.cjs'],
    rules: { '@typescript-eslint/no-require-imports': 'off' },
  },
]);

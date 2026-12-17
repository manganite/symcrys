// The families of the keys are listed once in the layer in TypeScript: `FAMILIES` of
// `ts/keys.ts`, of which the families of the point groups and of the groups with translations,
// the dimensions, the classes and the keys of an ordinal are made (as `every_family!` is the one
// list of the native module, held by its unit test). A list is code that names several families,
// by their classes or their names; types (the unions of the key types, which the declarations
// write out and `ts/keys.ts` checks against `FAMILIES` when it is compiled), imports and the
// exports of the entry are no lists of the layer.

import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readdir, readFile } from 'node:fs/promises';
import { test } from 'node:test';
import ts from 'typescript';
import * as symcrys from 'symcrys';

const SOURCES = new URL('../ts/', import.meta.url);

/** The families of the keys: the classes of the package with keys (`of`, `ALL`). */
const FAMILIES = Object.entries(symcrys)
  .filter(([, value]) => typeof value === 'function' && typeof value.of === 'function' && Array.isArray(value.ALL))
  .map(([name]) => name);

/** The parts of a module whose code is checked one by one: each statement, each member of a
 * class; no import and no export of other modules. */
function parts(source) {
  return source.statements.flatMap((statement) => {
    if (ts.isImportDeclaration(statement) || ts.isExportDeclaration(statement)) return [];
    if (ts.isClassDeclaration(statement)) return [...statement.members];
    return [statement];
  });
}

/** The families that the code of `node`, but its types, names by a class or a name. */
function named(node, found = new Set()) {
  if (ts.isTypeNode(node)) return found;
  if ((ts.isIdentifier(node) || ts.isStringLiteral(node)) && FAMILIES.includes(node.text)) found.add(node.text);
  ts.forEachChild(node, (child) => {
    named(child, found);
  });
  return found;
}

test('the families of the keys are listed once in the layer', { skip: !existsSync(SOURCES) && 'an installed package has no sources' }, async () => {
  assert.equal(FAMILIES.length, 8, 'the key types the package binds');
  const lists = [];
  for (const file of (await readdir(SOURCES)).filter((f) => f.endsWith('.ts') && f !== 'members.ts').sort()) {
    const text = await readFile(new URL(file, SOURCES), 'utf8');
    const source = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true);
    for (const part of parts(source)) {
      if (named(part).size > 1) {
        const { line } = source.getLineAndCharacterOfPosition(part.getStart(source));
        lists.push(`ts/${file}:${line + 1}: ${part.getText(source).split('\n')[0]}`);
      }
    }
  }
  assert.equal(lists.length, 1, `the code that names several families: ${lists.join('\n')}`);
  assert.match(lists[0], /^ts\/keys\.ts:\d+: const FAMILIES = /, 'the one list is FAMILIES of ts/keys.ts');
});

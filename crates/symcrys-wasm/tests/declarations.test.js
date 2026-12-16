// The declarations of the package against its module: every value that `types` of the entry
// declares is exported at run time, and every export at run time is declared.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

/** The names of the values that the declarations of the entry export, sorted. */
function declaredValues() {
  const file = fileURLToPath(new URL(manifest.exports['.'].types, packageDirectory));
  const program = ts.createProgram([file], {
    strict: true,
    noEmit: true,
    types: [],
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
  });
  assert.deepEqual(
    ts.getPreEmitDiagnostics(program).map((d) => ts.flattenDiagnosticMessageText(d.messageText, '\n')),
    [],
  );
  const checker = program.getTypeChecker();
  const module = checker.getSymbolAtLocation(program.getSourceFile(file));
  assert.ok(module, 'the declarations are a module');
  return checker
    .getExportsOfModule(module)
    .filter((symbol) => {
      const target = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
      return (target.flags & ts.SymbolFlags.Value) !== 0;
    })
    .map((symbol) => symbol.getName())
    .sort();
}

test('the declared values are the exports of the module', async () => {
  const exported = Object.keys(await import('symcrys')).sort();
  assert.ok(exported.length > 0);
  assert.deepEqual(declaredValues(), exported);
});

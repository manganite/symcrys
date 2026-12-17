// The declarations of the package against its module: every value that `types` of the entry
// declares is exported at run time, and every export at run time is declared. And every name that
// a published declaration uses is exported by the package or is a type of TypeScript or of its
// standard library, so that a caller can write every type the declarations give
// (`crates/MAPPING.md`, decision 24).

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

/** The program of the declarations of the entry, checked, its type checker and the symbol of the
 * entry. */
function declarations() {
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
  return { program, checker, module };
}

/** The names of the values that the declarations of the entry export, sorted. */
function declaredValues() {
  const { checker, module } = declarations();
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

test('every name a published declaration uses is exported or a type of the language', () => {
  const { program, checker, module } = declarations();
  const target = (symbol) => (symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol);
  const exported = new Set(checker.getExportsOfModule(module).map(target));
  // A type of the language or of its standard library: declared in a library of TypeScript.
  const ofTheLanguage = (symbol) =>
    (symbol.declarations ?? []).length > 0 &&
    symbol.declarations.every((d) => program.isSourceFileDefaultLibrary(d.getSourceFile()));
  // From the exports, every declaration that they reach through the names their declarations use.
  const unexported = new Map();
  const reached = new Set();
  const queue = [...exported];
  while (queue.length > 0) {
    const symbol = queue.pop();
    if (reached.has(symbol)) continue;
    reached.add(symbol);
    for (const declaration of symbol.declarations ?? []) {
      if (program.isSourceFileDefaultLibrary(declaration.getSourceFile())) continue;
      const visit = (node) => {
        const name = ts.isTypeReferenceNode(node)
          ? node.typeName
          : ts.isTypeQueryNode(node)
            ? node.exprName
            : ts.isExpressionWithTypeArguments(node)
              ? node.expression
              : undefined;
        const found = name === undefined ? undefined : checker.getSymbolAtLocation(name);
        if (found !== undefined) {
          const used = target(checker.getExportSymbolOfSymbol(found));
          if ((used.flags & ts.SymbolFlags.TypeParameter) === 0 && !ofTheLanguage(used)) {
            if (!exported.has(used)) {
              const where = `${symbol.getName()} (${declaration.getSourceFile().fileName.split('/').at(-1)})`;
              unexported.set(name.getText(), [...(unexported.get(name.getText()) ?? []), where]);
            }
            queue.push(used);
          }
        }
        ts.forEachChild(node, visit);
      };
      visit(declaration);
    }
  }
  assert.deepEqual(
    Object.fromEntries([...unexported].map(([name, where]) => [name, [...new Set(where)].sort()])),
    {},
    'names that published declarations use, neither exported nor of the language',
  );
});

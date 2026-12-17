// The declarations of the package against its module: every value that `types` of the entry
// declares is exported at run time, and every export at run time is declared. And every name that
// a published declaration uses is exported by the package or is a type of TypeScript or of its
// standard library, so that a caller can write every type the declarations give
// (`crates/MAPPING.md`, decision 24).

import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));

/** The program of the declarations of the entry `file` (by default the package's), checked, its
 * type checker and the symbol of the entry. */
function declarations(file = fileURLToPath(new URL(manifest.exports['.'].types, packageDirectory))) {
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

/** The names that the declarations reached from the exports of the entry `file` use, neither
 * exported by it nor declared in a library of TypeScript, each with the declarations that use it. */
function unexportedNames(file) {
  const { program, checker, module } = declarations(file);
  const target = (symbol) => (symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol);
  const exported = new Set(checker.getExportsOfModule(module).map(target));
  // A type of the language or of its standard library: declared in a library of TypeScript.
  const ofTheLanguage = (symbol) =>
    (symbol.declarations ?? []).length > 0 &&
    symbol.declarations.every((d) => program.isSourceFileDefaultLibrary(d.getSourceFile()));
  /** The name a node uses: of a type, of a value in a type (`typeof x`), of a base, or the
   * qualifier of a type that `tsc` writes as an import of a module (`import('./x.js').T`). */
  const nameOf = (node) => {
    if (ts.isTypeReferenceNode(node)) return node.typeName;
    if (ts.isTypeQueryNode(node)) return node.exprName;
    if (ts.isExpressionWithTypeArguments(node)) return node.expression;
    if (ts.isImportTypeNode(node) && node.qualifier !== undefined) {
      return ts.isQualifiedName(node.qualifier) ? node.qualifier.right : node.qualifier;
    }
    return undefined;
  };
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
        const name = nameOf(node);
        const found = name === undefined ? undefined : checker.getSymbolAtLocation(name);
        if (found !== undefined) {
          const used = target(checker.getExportSymbolOfSymbol(found));
          if ((used.flags & ts.SymbolFlags.TypeParameter) === 0 && !ofTheLanguage(used)) {
            if (!exported.has(used)) {
              const where = `${symbol.getName()} (${declaration.getSourceFile().fileName.split('/').at(-1)})`;
              unexported.set(used.getName(), [...(unexported.get(used.getName()) ?? []), where]);
            }
            queue.push(used);
          }
        }
        ts.forEachChild(node, visit);
      };
      visit(declaration);
    }
  }
  return Object.fromEntries([...unexported].map(([name, where]) => [name, [...new Set(where)].sort()]));
}

test('every name a published declaration uses is exported or a type of the language', () => {
  assert.deepEqual(
    unexportedNames(),
    {},
    'names that published declarations use, neither exported nor of the language',
  );
});

test('the check of the names finds an unexported name however the declarations write it', async () => {
  // Modules whose declarations `tsc` writes: a type by its name, a base, `typeof` of a value, and
  // the type of a method that `tsc` infers, which it writes as an import of its module
  // (`import("./hidden.js").ByInference`). Each names a type that the entry does not export,
  // beside the exported `Seen` and `Error` of the language.
  const directory = await mkdtemp(join(tmpdir(), 'symcrys-declarations-'));
  try {
    const hidden = join(directory, 'hidden.ts');
    const index = join(directory, 'index.ts');
    await writeFile(
      hidden,
      [
        'export interface ByName { a: number }',
        'export class ByInference { b = 1 }',
        'export const byQuery = { c: 1 };',
        'export class Base {}',
        'export interface Seen { d: number }',
        'export function make(): ByInference { return new ByInference(); }',
      ].join('\n'),
    );
    await writeFile(
      index,
      [
        "import type { ByName, Seen } from './hidden.js';",
        "import { Base, byQuery, make } from './hidden.js';",
        "export type { Seen } from './hidden.js';",
        'export class Api extends Base {',
        '  byName(): ByName { return { a: 1 }; }',
        '  byInference() { return make(); }',
        '  byQuery(): typeof byQuery { return byQuery; }',
        '  seen(): Seen | Error { return { d: 1 }; }',
        '}',
      ].join('\n'),
    );
    const emitted = ts
      .createProgram([index, hidden], {
        strict: true,
        declaration: true,
        emitDeclarationOnly: true,
        types: [],
        module: ts.ModuleKind.NodeNext,
        moduleResolution: ts.ModuleResolutionKind.NodeNext,
      })
      .emit();
    assert.deepEqual(emitted.diagnostics, []);
    assert.match(await readFile(join(directory, 'index.d.ts'), 'utf8'), /import\("\.\/hidden\.js"\)\.ByInference/);
    assert.deepEqual(unexportedNames(join(directory, 'index.d.ts')), {
      Base: ['Api (index.d.ts)'],
      ByInference: ['Api (index.d.ts)'],
      ByName: ['Api (index.d.ts)'],
      byQuery: ['Api (index.d.ts)'],
    });
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

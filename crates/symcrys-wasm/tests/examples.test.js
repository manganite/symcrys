// The examples of the documentation (GUIDE.md §5, "Bindings": every doc comment has an example
// that runs): each `@example` of the declarations of the package is checked by `tsc` under
// `strict` as a caller's module and run, and the results it states are checked: a line
// `expression; // => value` asserts that the expression equals the value (`deepStrictEqual`).
// Every item the declarations export, and every public member of an exported class, namespace or
// constant object, has an example, and every example states a result. The examples of the README
// of the package are checked in the same way (`readmeExamples`).

import assert from 'node:assert/strict';
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
const types = new URL(manifest.exports['.'].types, packageDirectory);
const declarations = new URL('./', types);
/** A line of an example that states its result. */
const RESULT = /^(\s*)(.+?);?\s*\/\/ => (.+)$/;

/** The code of each fenced block that follows an `@example` tag of a doc comment, with the name
 * of the declaration the comment documents. */
async function examples() {
  const found = [];
  for (const name of (await readdir(declarations)).filter((n) => n.endsWith('.d.ts')).sort()) {
    const file = new URL(name, declarations);
    const source = ts.createSourceFile(name, await readFile(file, 'utf8'), ts.ScriptTarget.Latest, true);
    const visit = (node) => {
      for (const doc of ts.getJSDocCommentsAndTags(node).filter(ts.isJSDoc)) {
        for (const tag of (doc.tags ?? []).filter((t) => t.tagName.text === 'example')) {
          const text = ts.getTextOfJSDocComment(tag.comment) ?? '';
          for (const [, code] of text.matchAll(/```(?:ts|typescript)\n([\s\S]*?)```/g)) {
            found.push({ declaration: node.name?.getText() ?? name, code });
          }
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
  }
  return found;
}

/** The code of each fenced block `ts` of the README of the package, as it is published. A block
 * whose info string names a file after the language (```` ```ts vite.config.ts ````) is a file of
 * an application, which imports what the package does not depend on (Vite, its plugins, React),
 * and is not run; a block `sh` is a command. Any other block fails the test, so that no example
 * is left unchecked by being fenced otherwise. */
async function readmeExamples() {
  const readme = await readFile(new URL('README.md', packageDirectory), 'utf8');
  const found = [];
  for (const [, language, file, code] of readme.matchAll(/^```(\S*)(?: (\S+))?\n([\s\S]*?)^```$/gm)) {
    if (language === 'ts' && file === undefined) {
      found.push({ declaration: 'README.md', code });
      continue;
    }
    const fence = file === undefined ? language : `${language} ${file}`;
    assert.ok(
      (['ts', 'tsx'].includes(language) && file !== undefined) || (language === 'sh' && file === undefined),
      `a block of the README is fenced \`${fence}\`: \`ts\` for an example, \`ts <file>\` or \`tsx <file>\` ` +
        'for a file of an application, `sh` for a command',
    );
  }
  assert.ok(found.length > 0, 'the README has examples');
  return found;
}

/** Whether an exported symbol is a class: declared as one, or a constructor whose value merges
 * with the type of its instances, a union told apart by `kind` (the error class of rule X). */
function isClassSymbol(checker, symbol) {
  if ((symbol.flags & ts.SymbolFlags.Class) !== 0) return true;
  return (
    (symbol.flags & ts.SymbolFlags.Variable) !== 0 &&
    (symbol.flags & ts.SymbolFlags.TypeAlias) !== 0 &&
    checker.getTypeOfSymbol(symbol).getConstructSignatures().length > 0
  );
}

/** Whether a symbol is declared in the declarations of the package. */
function isDeclared(symbol) {
  const directory = fileURLToPath(declarations).replaceAll('\\', '/');
  return (symbol.declarations ?? []).some((d) => d.getSourceFile().fileName.startsWith(directory));
}

/** Whether a declared member is part of the API: neither private nor protected, nor keyed by a
 * symbol. */
function isPublic(symbol) {
  return (
    !symbol.getName().startsWith('__@') &&
    !(symbol.declarations ?? []).some(
      (d) =>
        (ts.getCombinedModifierFlags(d) & (ts.ModifierFlags.Private | ts.ModifierFlags.Protected)) !== 0 ||
        (d.name !== undefined && ts.isPrivateIdentifier(d.name)),
    )
  );
}

test('every exported item and member has an example', () => {
  const file = fileURLToPath(types);
  const program = ts.createProgram([file], { strict: true, noEmit: true, types: [] });
  const checker = program.getTypeChecker();
  const module = checker.getSymbolAtLocation(program.getSourceFile(file));
  assert.ok(module, 'the declarations are a module');
  const hasExample = (symbol) => symbol.getJsDocTags(checker).some((t) => t.name === 'example');
  const undocumented = [];
  for (const exported of checker.getExportsOfModule(module)) {
    const symbol = exported.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(exported) : exported;
    const name = exported.getName();
    if (!hasExample(symbol)) undocumented.push(name);
    const isClass = isClassSymbol(checker, symbol);
    // A class, a namespace, or a constant object of functions or constants of a type's name (the
    // functions of a union of rule E or D, `tolerances`): their members declared in the package.
    const isNamespace = (symbol.flags & (ts.SymbolFlags.NamespaceModule | ts.SymbolFlags.ValueModule)) !== 0;
    const isConstant = (symbol.flags & ts.SymbolFlags.Variable) !== 0;
    if (!isClass && !isNamespace && !isConstant) continue;
    const members = [
      ...checker.getPropertiesOfType(checker.getTypeOfSymbol(symbol)).map((p) => [`${name}.${p.getName()}`, p]),
      ...(isClass
        ? checker.getPropertiesOfType(checker.getDeclaredTypeOfSymbol(symbol)).map((p) => [`${name}#${p.getName()}`, p])
        : []),
    ];
    for (const [member, property] of members) {
      if (property.getName() !== 'prototype' && isDeclared(property) && isPublic(property) && !hasExample(property)) {
        undocumented.push(member);
      }
    }
  }
  assert.deepEqual(undocumented.sort(), [], 'without an @example in its doc comment');
});

test('the examples compile, run and give the results they state', async (t) => {
  const declared = await examples();
  assert.ok(declared.length > 0, 'the declarations have examples');
  const all = [...declared, ...(await readmeExamples())];
  // Each example is a module of its own beside this test, so that `symcrys` resolves as it does
  // for this test; all of them are checked by one program, so that the declarations and the
  // libraries are read once.
  const files = all.map((_, i) => new URL(`./.example-${process.pid}-${i}`, import.meta.url));
  try {
    await Promise.all(all.map(({ code }, i) => writeFile(new URL(`${files[i].href}.ts`), code)));
    const program = ts.createProgram(
      files.map((base) => fileURLToPath(`${base.href}.ts`)),
      {
        strict: true,
        noEmit: true,
        types: [],
        lib: ['lib.es2022.d.ts', 'lib.dom.d.ts'],
        module: ts.ModuleKind.NodeNext,
        moduleResolution: ts.ModuleResolutionKind.NodeNext,
        resolveJsonModule: true,
        target: ts.ScriptTarget.ES2022,
        moduleDetection: ts.ModuleDetectionKind.Force,
      },
    );
    const global = [...program.getGlobalDiagnostics(), ...program.getOptionsDiagnostics()].map(
      (d) => ts.flattenDiagnosticMessageText(d.messageText, '\n'),
    );
    assert.deepEqual(global, [], 'the examples compile together');
    for (const [i, { declaration, code }] of all.entries()) {
      await t.test(`the example ${i + 1}, of ${declaration}`, async () => {
        const lines = code.split('\n');
        assert.ok(lines.some((l) => RESULT.test(l)), `the example of ${declaration} states a result (// =>)`);
        const source = program.getSourceFile(fileURLToPath(`${files[i].href}.ts`));
        const diagnostics = [
          ...program.getSyntacticDiagnostics(source),
          ...program.getSemanticDiagnostics(source),
        ].map((d) => ts.flattenDiagnosticMessageText(d.messageText, '\n'));
        assert.deepEqual(diagnostics, [], `the example of ${declaration} compiles:\n${code}`);
        const checked = [
          "import __assert from 'node:assert/strict';",
          ...lines.map((line) => line.replace(RESULT, '$1__assert.deepStrictEqual(($2), ($3));')),
        ].join('\n');
        const { outputText } = ts.transpileModule(checked, {
          compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
        });
        const javascript = new URL(`${files[i].href}.mjs`);
        await writeFile(javascript, outputText);
        await import(javascript.href);
      });
    }
  } finally {
    await Promise.all(
      files.flatMap((base) => [
        rm(new URL(`${base.href}.ts`), { force: true }),
        rm(new URL(`${base.href}.mjs`), { force: true }),
      ]),
    );
  }
});

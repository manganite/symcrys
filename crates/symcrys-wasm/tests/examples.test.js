// The examples of the documentation (GUIDE.md §5, "Bindings": every doc comment has an example
// that runs): each `@example` of the declarations of the package is checked by `tsc` under
// `strict` as a caller's module, and run; every item the declarations export has one.

import assert from 'node:assert/strict';
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
const declarations = new URL('./', new URL(manifest.exports['.'].types, packageDirectory));

/** The code of each fenced block that follows an `@example` tag of a doc comment, by the name of
 * the declaration the comment documents. */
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

test('every exported item has an example', async () => {
  const file = fileURLToPath(new URL(manifest.exports['.'].types, packageDirectory));
  const program = ts.createProgram([file], { strict: true, noEmit: true, types: [] });
  const checker = program.getTypeChecker();
  const module = checker.getSymbolAtLocation(program.getSourceFile(file));
  assert.ok(module, 'the declarations are a module');
  const documented = new Set((await examples()).map((e) => e.declaration));
  const undocumented = checker
    .getExportsOfModule(module)
    .map((symbol) => symbol.getName())
    .filter((name) => !documented.has(name))
    .sort();
  assert.deepEqual(undocumented, [], 'exported without an @example in its doc comment');
});

test('the examples compile and run', async (t) => {
  const all = await examples();
  assert.ok(all.length > 0, 'the declarations have examples');
  for (const [i, { declaration, code }] of all.entries()) {
    await t.test(`the example ${i + 1}, of ${declaration}`, async () => {
      // Beside this test, so that `symcrys` resolves as it does for this test.
      const base = new URL(`./.example-${process.pid}-${i}`, import.meta.url);
      const typescript = new URL(`${base.href}.ts`);
      const javascript = new URL(`${base.href}.mjs`);
      try {
        await writeFile(typescript, code);
        const program = ts.createProgram([fileURLToPath(typescript)], {
          strict: true,
          noEmit: true,
          types: [],
          lib: ['lib.es2022.d.ts', 'lib.dom.d.ts'],
          module: ts.ModuleKind.NodeNext,
          moduleResolution: ts.ModuleResolutionKind.NodeNext,
          target: ts.ScriptTarget.ES2022,
          moduleDetection: ts.ModuleDetectionKind.Force,
        });
        const diagnostics = ts
          .getPreEmitDiagnostics(program)
          .map((d) => ts.flattenDiagnosticMessageText(d.messageText, '\n'));
        assert.deepEqual(diagnostics, [], `the example of ${declaration} compiles:\n${code}`);
        const { outputText } = ts.transpileModule(code, {
          compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
        });
        await writeFile(javascript, outputText);
        await import(javascript.href);
      } finally {
        await rm(typescript, { force: true });
        await rm(javascript, { force: true });
      }
    });
  }
});

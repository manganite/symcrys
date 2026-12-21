// The TypeScript examples of the guide of the documentation site (`docs/examples/*.ts`): each is
// checked by `tsc` under `strict` as a caller's module, with the options of the site
// (`docs/tsconfig.json`), and run by Node, which it leaves without a failure or a word on its
// standard error, as the site runs it for the output it shows. `npm run test:package` runs them
// against the packed package as well.

import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import ts from 'typescript';

const EXAMPLES = new URL('../../../docs/examples/', import.meta.url);

test('the examples of the guide compile under strict and run', async (t) => {
  const names = (await readdir(EXAMPLES)).filter((n) => n.endsWith('.ts')).sort();
  assert.ok(names.length > 0, `TypeScript examples in ${fileURLToPath(EXAMPLES)}`);
  // Each example is a module of its own beside this test, so that `symcrys` resolves as it does
  // for this test.
  const files = names.map((n) => new URL(`./.guide-${process.pid}-${n.replace(/\.ts$/, '')}`, import.meta.url));
  try {
    const sources = await Promise.all(names.map((n) => readFile(new URL(n, EXAMPLES), 'utf8')));
    await Promise.all(sources.map((code, i) => writeFile(new URL(`${files[i].href}.ts`), code)));
    const program = ts.createProgram(
      files.map((base) => fileURLToPath(`${base.href}.ts`)),
      {
        strict: true,
        noEmit: true,
        types: [],
        lib: ['lib.es2022.d.ts', 'lib.dom.d.ts'],
        module: ts.ModuleKind.NodeNext,
        moduleResolution: ts.ModuleResolutionKind.NodeNext,
        target: ts.ScriptTarget.ES2022,
        moduleDetection: ts.ModuleDetectionKind.Force,
      },
    );
    for (const [i, name] of names.entries()) {
      await t.test(name, async () => {
        const source = program.getSourceFile(fileURLToPath(`${files[i].href}.ts`));
        const diagnostics = [
          ...program.getSyntacticDiagnostics(source),
          ...program.getSemanticDiagnostics(source),
        ].map((d) => ts.flattenDiagnosticMessageText(d.messageText, '\n'));
        assert.deepEqual(diagnostics, [], `${name} compiles`);
        const { outputText } = ts.transpileModule(sources[i], {
          compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
        });
        const javascript = new URL(`${files[i].href}.mjs`);
        await writeFile(javascript, outputText);
        const { stderr } = await promisify(execFile)(process.execPath, [fileURLToPath(javascript)]);
        assert.equal(stderr, '', `${name} writes nothing to its standard error`);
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

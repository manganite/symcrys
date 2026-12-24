// The examples of the documentation (GUIDE.md §5, "Bindings": every doc comment has an example
// that runs): each `@example` of the declarations of the package is checked by `tsc` under
// `strict` as a caller's module and run, and the results it states are checked: a line
// `expression; // => value` asserts that the expression equals the value (`deepStrictEqual`).
// Every item the declarations export, and every public member of an exported class, namespace or
// constant object, has an example, and every example states a result. The README of the package,
// that of the repository and the chapter "Getting started" of the guide of the site are checked by
// their fenced blocks
// (`crates/MAPPING.md`, decision 19): their examples as those of the declarations, the files of an
// application in the chapter compiled under `strict` against declarations of what they use of the
// application's dependencies, which `APPLICATION` declares.

import assert from 'node:assert/strict';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
const types = new URL(manifest.exports['.'].types, packageDirectory);
const declarations = new URL('./', types);
/** The chapter of the guide that shows how a web application loads the package. */
const chapter = new URL('../../../docs/getting-started.md', import.meta.url);
/** The README of the repository, which shows one example in the three languages. */
const repositoryReadme = new URL('../../../README.md', import.meta.url);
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

/** The fenced code blocks of a Markdown text, each with its info string and its code: a fence
 * opens at a line of three or more backticks or tildes after any indentation, followed by its info
 * string (one with a backtick after backticks opens none), and closes at a line of as many or more
 * of the same character and nothing else, or at the end of the text. Lines end in LF or CRLF; the
 * indentation of the opening fence is taken off the lines of the code. */
function fences(text) {
  const blocks = [];
  let open;
  const lines = text.split(/\r?\n/);
  // The line break that ends the text opens no further line.
  if (lines.at(-1) === '') lines.pop();
  for (const line of lines) {
    if (open === undefined) {
      const m = /^(\s*)(`{3,}|~{3,})(.*)$/.exec(line);
      if (m === null || (m[2][0] === '`' && m[3].includes('`'))) continue;
      open = { indent: m[1].length, fence: m[2], info: m[3].trim(), lines: [] };
      continue;
    }
    const m = /^\s*(`{3,}|~{3,})\s*$/.exec(line);
    if (m !== null && m[1][0] === open.fence[0] && m[1].length >= open.fence.length) {
      blocks.push({ info: open.info, code: open.lines.join('') });
      open = undefined;
    } else {
      open.lines.push(`${line.replace(new RegExp(`^ {0,${open.indent}}`), '')}\n`);
    }
  }
  if (open !== undefined) blocks.push({ info: open.info, code: open.lines.join('') });
  return blocks;
}

/** What a fenced block of the README is, by its info string: `ts` an example, `sh` a command; any
 * other info string, the empty one included, is refused, so that no example is left unchecked by
 * being fenced otherwise. */
function readmeBlock({ info, code }) {
  if (info === 'ts') return { kind: 'example', code };
  if (info === 'sh') return { kind: 'command', code };
  throw new Error(
    `a block of the README is fenced \`${info}\`: \`ts\` for an example, \`sh\` for a command`,
  );
}

/** What a fenced block of the chapter of the guide is: `ts` an example, `{code-block} ts` or
 * `{code-block} tsx` whose first line is `:caption: <path>` a file of an application at that path;
 * any other block in TypeScript or JavaScript is refused, so that none is left unchecked. A block
 * in another language or of another directive (the tabs, the example in three languages) is none
 * of them; `chapterFences` reads the blocks within a directive. */
function chapterBlock({ info, code }) {
  if (info === 'ts') return { kind: 'example', code };
  if (!/^(\{(code|code-block|sourcecode)\}\s*)?([cm]?[jt]s|[jt]sx|javascript|typescript)\b/i.test(info)) {
    return { kind: 'other', code };
  }
  const language = /^\{code-block\} (tsx?)$/.exec(info)?.[1];
  const file = /^:caption: (\S+)\n\n([^]*)$/.exec(code);
  if (language !== undefined && file !== null && file[1].endsWith(`.${language}`)) {
    return { kind: 'application', file: file[1], code: file[2] };
  }
  throw new Error(
    `a block of the chapter is fenced \`${info}\`: \`ts\` for an example, \`{code-block} ts\` or ` +
      '`{code-block} tsx` with the caption `<file>.ts` or `<file>.tsx` for a file of an application',
  );
}

/** The fenced blocks of a text of the guide, each with what it is, those within a directive (a tab)
 * in the place of the directive. */
function chapterFences(text) {
  return fences(text).flatMap((block) => {
    const read = chapterBlock(block);
    return read.kind === 'other' && block.info.startsWith('{') ? chapterFences(block.code) : [read];
  });
}

/** The fenced blocks of the README of the package, as it is published, each with what it is. */
async function readmeBlocks() {
  return fences(await readFile(new URL('README.md', packageDirectory), 'utf8')).map(readmeBlock);
}

/** The fenced blocks of the chapter of the guide, each with what it is. */
async function chapterBlocks() {
  return chapterFences(await readFile(chapter, 'utf8'));
}

/** The fenced blocks of the README of the repository, each with what it is; those of the other two
 * languages are run by the tests of theirs. */
async function repositoryBlocks() {
  return chapterFences(await readFile(repositoryReadme, 'utf8'));
}

/** The examples of the two READMEs and of the chapter, as `examples` gives those of the
 * declarations. */
async function pageExamples() {
  const found = [];
  for (const [page, blocks] of [
    ['README.md', await readmeBlocks()],
    ['README.md of the repository', await repositoryBlocks()],
    ['docs/getting-started.md', await chapterBlocks()],
  ]) {
    const shown = blocks.filter((b) => b.kind === 'example');
    assert.ok(shown.length > 0, `${page} has examples`);
    found.push(...shown.map(({ code }) => ({ declaration: page, code })));
  }
  return found;
}

/** Declarations of what the files of an application in the guide use of its dependencies, which
 * are no dependencies of the package: Vite, its plugin of progressive web apps, and React with its
 * runtime of JSX. Only their types, so that the files are compiled, not run. */
const APPLICATION = `
declare module 'vite' {
  export interface UserConfig { readonly plugins?: readonly unknown[] }
  export function defineConfig(config: UserConfig): UserConfig;
}
declare module 'vite-plugin-pwa' {
  export interface Precache { readonly maximumFileSizeToCacheInBytes?: number }
  export interface VitePWAOptions { readonly workbox?: Precache; readonly injectManifest?: Precache }
  export function VitePWA(options?: VitePWAOptions): unknown;
}
declare module 'react' {
  export type ReactNode = unknown;
  export type ComponentType = () => ReactNode;
  export function lazy<T extends ComponentType>(load: () => Promise<{ default: T }>): T;
  export function Suspense(props: { fallback?: ReactNode; children?: ReactNode }): ReactNode;
}
declare module 'react/jsx-runtime' {
  export namespace JSX {
    type Element = unknown;
    interface ElementChildrenAttribute { children: {} }
    interface IntrinsicElements { [name: string]: { children?: unknown } }
  }
  export function jsx(type: unknown, props: unknown): unknown;
  export function jsxs(type: unknown, props: unknown): unknown;
  export const Fragment: unknown;
}
`;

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
  const all = [...declared, ...(await pageExamples())];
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

test('the fences of a Markdown text are read as CommonMark opens and closes them', () => {
  const read = (text) => fences(text).map(({ info, code }) => [info, code]);
  assert.deepEqual(read('a\n```ts\nx;\n```\nb\n'), [['ts', 'x;\n']]);
  assert.deepEqual(read('```ts\r\nx;\r\ny;\r\n```\r\n'), [['ts', 'x;\ny;\n']]);
  assert.deepEqual(read('~~~sh\nnpm test\n~~~\n'), [['sh', 'npm test\n']]);
  assert.deepEqual(read('````ts\n```\nx;\n````\n'), [['ts', '```\nx;\n']]);
  assert.deepEqual(read('~~~ts\n```\n~~~\n'), [['ts', '```\n']]);
  assert.deepEqual(read('```ts\n~~~\n```\n'), [['ts', '~~~\n']]);
  assert.deepEqual(read('```ts\n``` x\n```\n'), [['ts', '``` x\n']]);
  assert.deepEqual(read('  ```tsx src/A.tsx\n  x;\n  ```\n'), [['tsx src/A.tsx', 'x;\n']]);
  assert.deepEqual(read('- item\n\n      ```js\n      x;\n      ```\n'), [['js', 'x;\n']]);
  assert.deepEqual(read('```  ts  \nx;\n```\n'), [['ts', 'x;\n']]);
  assert.deepEqual(read('```\nx;\n```\n'), [['', 'x;\n']]);
  assert.deepEqual(read('```ts\nx;\n'), [['ts', 'x;\n']]);
  assert.deepEqual(read('``` a`b\n``\nx\n'), []);
  assert.deepEqual(read('```ts\na\n```\n~~~sh\nb\n~~~~\n'), [['ts', 'a\n'], ['sh', 'b\n']]);
});

test('a block of the README is an example or a command', () => {
  const code = 'x;\n';
  assert.deepEqual(readmeBlock({ info: 'ts', code }), { kind: 'example', code });
  assert.deepEqual(readmeBlock({ info: 'sh', code }), { kind: 'command', code });
  for (const info of ['', 'js', 'bash', 'typescript', 'TS', 'ts a.ts', 'tsx', 'json']) {
    assert.throws(() => readmeBlock({ info, code }), /a block of the README is fenced/, info);
  }
});

test('a block in TypeScript of the chapter is an example or a file of an application', () => {
  const code = 'x;\n';
  const refused = /a block of the chapter is fenced/;
  assert.deepEqual(chapterBlock({ info: 'ts', code }), { kind: 'example', code });
  for (const [language, file, other] of [
    ['ts', 'vite.config.ts', 'src/App.tsx'],
    ['tsx', 'src/App.tsx', 'vite.config.ts'],
  ]) {
    const info = `{code-block} ${language}`;
    assert.deepEqual(
      chapterBlock({ info, code: `:caption: ${file}\n\n${code}` }),
      { kind: 'application', file, code },
    );
    assert.throws(() => chapterBlock({ info, code }), refused, info);
    assert.throws(() => chapterBlock({ info, code: `:caption: ${other}\n\n${code}` }), refused, info);
  }
  for (const info of ['js', 'typescript', 'TS', 'ts a.ts', 'tsx', 'mjs', '{code-block} js', '{code} ts']) {
    assert.throws(() => chapterBlock({ info, code }), refused, info);
  }
  for (const info of ['', 'bash', 'toml', '{tab-set}', '{tab-item} TypeScript', '{example} x']) {
    assert.deepEqual(chapterBlock({ info, code }), { kind: 'other', code }, info);
  }
  const tabs = (info) =>
    `\`\`\`\`\`{tab-set}\n\`\`\`\`{tab-item} TypeScript\n:sync: t\n\n\`\`\`${info}\n${code}\`\`\`\n\`\`\`\`\n\`\`\`\`\`\n`;
  assert.deepEqual(chapterFences(tabs('ts')), [{ kind: 'example', code }]);
  assert.deepEqual(chapterFences(tabs('bash')), [{ kind: 'other', code }]);
  assert.throws(() => chapterFences(tabs('typescript')), refused);
});

test('the files of an application in the guide compile under strict', async () => {
  const files = (await chapterBlocks()).filter((b) => b.kind === 'application');
  assert.ok(files.length > 0, 'the guide has files of an application');
  // The files lie at their paths in a directory beside this test, so that `symcrys` resolves as it
  // does for this test, with the declarations of the dependencies of the application.
  const directory = new URL(`./.application-${process.pid}/`, import.meta.url);
  try {
    const paths = [];
    for (const { file, code } of [...files, { file: 'dependencies.d.ts', code: APPLICATION }]) {
      const url = new URL(file, directory);
      await mkdir(new URL('./', url), { recursive: true });
      await writeFile(url, code);
      paths.push(fileURLToPath(url));
    }
    const program = ts.createProgram(paths, {
      strict: true,
      noEmit: true,
      types: [],
      lib: ['lib.es2022.d.ts', 'lib.dom.d.ts'],
      module: ts.ModuleKind.ESNext,
      moduleResolution: ts.ModuleResolutionKind.Bundler,
      target: ts.ScriptTarget.ES2022,
      jsx: ts.JsxEmit.ReactJSX,
    });
    const diagnostics = ts.getPreEmitDiagnostics(program).map((d) => {
      const where = d.file === undefined ? '' : `${d.file.fileName.slice(fileURLToPath(directory).length)}: `;
      return where + ts.flattenDiagnosticMessageText(d.messageText, '\n');
    });
    assert.deepEqual(diagnostics, [], 'the files of an application compile');
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});

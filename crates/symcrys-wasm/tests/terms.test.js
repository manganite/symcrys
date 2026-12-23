// The texts of the package speak the terms of TypeScript (GUIDE.md §5, "Documentation"): the doc
// comments of its declarations and the texts the package writes itself, in the layer and in the
// native module (its refusals and the sentences after a message of the crate), name no item,
// type or spelling of Rust, and the doc comments no document for the development of the bindings and
// no place in print, whose sources are in the conventions.
// The texts of the crate are held by the crate's own test (`src/error/tests/items_of_rust.rs`).

import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readdir, readFile } from 'node:fs/promises';
import { test } from 'node:test';
import ts from 'typescript';

const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
const declarations = new URL('./', new URL(manifest.exports['.'].types, packageDirectory));

/** The sources of the native module, in the checkout; an installed package has none. */
const SOURCES = new URL('../src/', import.meta.url);

/**
 * The spellings of Rust, each with what it is: a path; the primitive types; the generic types of
 * the standard library and of the crate, and its parameter `N`; references and `self`; items of
 * the language; names in snake case of two letters or more on each side of `_` (`a_c`, an index
 * of a symbol, passes). A link (a URL of docs.rs) is removed before, so that its path is not
 * taken for one.
 */
const RUST = [
  [/::/, 'a path'],
  [/\b(?:[iu](?:8|16|32|64|128|size)|f32|f64)\b/, 'a primitive type'],
  [/\b(?:Vec|Option|Result|Box|Cow|HashMap|BTreeMap|Vector|Matrix)</, 'a generic type of Rust'],
  [/<(?:N|\d)\b|, N>|; N\]/, 'the dimension as a parameter of a type'],
  [/&(?:str|self|mut)\b|\bSelf\b|'static/, 'a reference or self'],
  [/\bimpl\s|\bpub\s|\bfn\s|#\[|\bSome\(|`None`|\.unwrap\(|\.expect\(/, 'an item of the language'],
  [/`(?:NonMagnetic|Magnetic)`/, 'a type of the crate for the kind of an operation'],
  [/\b[a-z]{2,}_[a-z]{2,}\w*\b/, 'a name in snake case'],
];

/** What names a document for the development of the bindings, or a rule or a decision of one. */
const DEVELOPMENT = /\b(?:MAPPING|GUIDE|AGENTS|CLAUDE)\.md\b|\bdocs\/process\/|\brules? [A-Z]\b|\bdecisions? \d/g;

/** A place in print: a table, a page, a chapter, a part, a figure, a section or an equation with its
 * number. In lower case a part is one of an operation ("the translation part 0,0,1/2"). The Python
 * package has the same pattern (`crates/symcrys-py/tests/test_docstring_sections.py`). */
const CITATION =
  /\b(?:[Tt]ables?|[Tt]ab\.|[Pp]p?\.|[Pp]ages?|[Cc]hapters?|[Cc]h\.|[Ss]ections?|Parts?|[Ff]igures?|[Ff]igs?\.|[Vv]ol\.)\s*(?:[A-E]\d?|\d+)(?![\w/])|\b[Ee]qs?\.\s*\(?\d|§|\b[Pp]rinted source\b/g;

/** A message calls the library symcrys, not the crate (GUIDE.md §5, "Documentation"). */
const CRATE = /\bcrates?\b/;

/** The spellings of Rust in `text`, each as what it is and the line where it stands. */
function spellingsOfRust(text) {
  const found = [];
  for (const line of text.replace(/https?:\/\/\S+/g, '').split('\n')) {
    for (const [pattern, what] of RUST) {
      const m = pattern.exec(line);
      if (m !== null) found.push(`${what} (${m[0]}): ${line.trim()}`);
    }
  }
  return found;
}

/** The files of the package's declarations or its JavaScript, by their suffix. */
async function files(suffix) {
  return (await readdir(declarations)).filter((n) => n.endsWith(suffix)).sort();
}

/** The doc comments of the declarations, each with the name of its file. */
async function docComments() {
  const found = [];
  for (const name of await files('.d.ts')) {
    const text = await readFile(new URL(name, declarations), 'utf8');
    for (const comment of text.match(/\/\*\*[\s\S]*?\*\//g) ?? []) found.push([name, comment]);
  }
  return found;
}

test('the doc comments of the declarations name no item of Rust', async () => {
  const found = (await docComments()).flatMap(([name, comment]) =>
    spellingsOfRust(comment).map((s) => `${name}: ${s}`),
  );
  assert.deepEqual(found, []);
});

/** What `pattern` finds in the doc comments of the declarations, each comment as one line. */
async function inDocComments(pattern) {
  return (await docComments()).flatMap(([name, comment]) =>
    (comment.replace(/\s*\n\s*\*\s*/g, ' ').match(pattern) ?? []).map((s) => `${name}: ${s}`),
  );
}

test('the doc comments of the declarations name no document for the development', async () => {
  assert.deepEqual(await inDocComments(DEVELOPMENT), []);
});

test('the doc comments of the declarations cite no place in print', async () => {
  // The sources are in the conventions, which a class links.
  assert.deepEqual(await inDocComments(CITATION), []);
  for (const cited of ['ITA 2016 Table 3.2.3.2', '(pp. 742–769)', 'ITC Vol. D', 'Chapter 2.2', 'Part 2 (', 'Tab. 2.9', 'Eq. (21)', 'eq. (1.5.2.2)', 'its footnote §']) {
    assert.notEqual(cited.match(CITATION), null, cited);
  }
  for (const text of ['the translation part 0,0,1/2', 'the rotation part 3', 'the tables of Litvin']) {
    assert.equal(text.match(CITATION), null, text);
  }
});

test('the texts the layer writes name no item of Rust', async () => {
  // Every string and template of the JavaScript of the layer but the specifiers of modules.
  const found = [];
  for (const name of await files('.js')) {
    const text = await readFile(new URL(name, declarations), 'utf8');
    const source = ts.createSourceFile(name, text, ts.ScriptTarget.Latest, true);
    const visit = (node) => {
      if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) return;
      // A path of a file the layer reads (the WebAssembly module) is no text.
      if (ts.isStringLiteral(node) && /^\.\.?\//.test(node.text)) return;
      if (
        ts.isStringLiteral(node) ||
        ts.isNoSubstitutionTemplateLiteral(node) ||
        ts.isTemplateHead(node) ||
        ts.isTemplateMiddle(node) ||
        ts.isTemplateTail(node)
      ) {
        found.push(...spellingsOfRust(node.text).map((s) => `${name}: ${s}`));
        if (CRATE.test(node.text)) found.push(`${name}: the crate: ${node.text}`);
      }
      ts.forEachChild(node, visit);
    };
    visit(source);
  }
  assert.deepEqual(found, []);
});

/** The texts of a source in Rust before its tests, with the line of each: its plain and raw
 * strings, a line continued by `\\` joined, a parameter of a format (`{name}`) written as the
 * value it stands for, `{}`; comments, characters and the strings of attributes (`#[…]`, names and
 * types of the boundary) skipped. */
function rustStrings(text) {
  const code = text.split('#[cfg(test)]')[0];
  const found = [];
  let line = 1;
  let lineStart = 0;
  const push = (at, value, i) => {
    if (code.slice(lineStart, i).includes('#[')) return;
    found.push([at, value.replace(/\{[A-Za-z_][\w.]*(?::[^}]*)?\}/g, '{}')]);
  };
  for (let i = 0; i < code.length; i++) {
    const c = code[i];
    if (c === '\n') {
      line++;
      lineStart = i + 1;
    } else if (c === '/' && code[i + 1] === '/') {
      while (i + 1 < code.length && code[i + 1] !== '\n') i++;
    } else if (c === "'" && (code[i + 2] === "'" || (code[i + 1] === '\\' && code[i + 3] === "'"))) {
      i += code[i + 1] === '\\' ? 3 : 2;
    } else if (c === 'r' && /^r#*"/.test(code.slice(i, i + 8)) && !/\w/.test(code[i - 1] ?? '')) {
      const hashes = /^r(#*)"/.exec(code.slice(i, i + 8))[1];
      const end = code.indexOf(`"${hashes}`, i + 2 + hashes.length);
      push(line, code.slice(i + 2 + hashes.length, end), i);
      line += code.slice(i, end).split('\n').length - 1;
      i = end + hashes.length;
    } else if (c === '"') {
      let value = '';
      const start = line;
      const opening = i;
      for (i++; code[i] !== '"'; i++) {
        if (code[i] === '\n') line++;
        if (code[i] === '\\') {
          i++;
          if (code[i] === '\n') {
            line++;
            while (/\s/.test(code[i + 1])) i++;
          } else value += code[i] === 'n' ? '\n' : code[i];
        } else value += code[i];
      }
      push(start, value, opening);
    }
  }
  return found;
}

test('the texts the native module writes name no item of Rust', { skip: !existsSync(SOURCES) && 'an installed package has no sources' }, async () => {
  const found = [];
  let read = 0;
  for (const name of (await readdir(SOURCES)).filter((n) => n.endsWith('.rs')).sort()) {
    for (const [line, text] of rustStrings(await readFile(new URL(name, SOURCES), 'utf8'))) {
      read++;
      found.push(...spellingsOfRust(text).map((s) => `src/${name}:${line}: ${s}`));
      // The declarations of TypeScript in the source, whose comments no message holds, pass.
      if (CRATE.test(text) && !text.includes('/**')) found.push(`src/${name}:${line}: the crate: ${text}`);
    }
  }
  // The texts of the refusals of the boundary, some hundreds, are read.
  assert.ok(read > 300, `${read} texts`);
  assert.deepEqual(found, []);
});

test('the patterns find spellings of Rust and pass those of TypeScript', () => {
  for (const rust of [
    'SymOp::from_str',
    'a value of i64',
    'Vec<f64>',
    'Option<bool>',
    'CartesianGroup<3>',
    'Vector<Rational, N>',
    'fn parse(&self)',
    '`None` for none',
    'time_reversal',
    '`Magnetic`',
  ]) {
    assert.notDeepEqual(spellingsOfRust(rust), [], rust);
  }
  for (const typescript of [
    'SymOp.parse(text, { affine: true })',
    'CartesianOp<boolean | undefined>',
    '`undefined` for none',
    'timeReversal',
    'm_10 and 3+_111',
    'https://docs.rs/symcrys/latest/symcrys/struct.SymOp.html',
    'Setting<CrystalClass>',
    'x,y,z [u,v,w]',
  ]) {
    assert.deepEqual(spellingsOfRust(typescript), [], typescript);
  }
  // The texts of a source in Rust: strings, raw strings and continued lines, with the parameters
  // of a format; comments, characters and attributes skipped.
  const source = [
    'let a = "x"; // "a comment"',
    '#[serde(with = "a::b")]',
    'format!("{operation}: a \\',
    '    b {name:?}");',
    "let c = '\"';",
    'const D: &str = r#"raw "q""#;',
  ].join('\n');
  assert.deepEqual(rustStrings(source), [
    [1, 'x'],
    [3, '{}: a b {}'],
    [6, 'raw "q"'],
  ]);
});

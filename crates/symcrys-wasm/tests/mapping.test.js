// The package against the mapping of the API, `crates/MAPPING.md`: every row that the package is
// to bind has its counterpart in the exports of the package and in its declarations, or is listed
// in `tests/missing.txt`, and only then. The head of the mapping says how a row is read: which
// rows a binding is to bind ("How to read it": the marks), and how the name of a counterpart is
// read from the column TypeScript ("Reading a counterpart").

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const MAPPING = new URL('../../MAPPING.md', import.meta.url);
const MISSING = new URL('./missing.txt', import.meta.url);
const HEADER = ['Rust', 'Python', 'TypeScript', 'Note'];
const BINDING = 'TypeScript';
const MARK = /^\*\*(Excluded|Folded|Native|Array):\*\*\s*(?:(Python|TypeScript):)?/;

/** A cell that the rule of the head of the mapping does not read. */
class Unreadable extends Error {}

/** The cells of a row of a table, with `\|` read as `|`. */
function splitRow(line) {
  const inner = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  return inner.split(/(?<!\\)\|/).map((cell) => cell.trim().replaceAll('\\|', '|'));
}

/** The rows of the tables of the mapping, by the path of their column Rust. */
async function readMapping() {
  const rows = new Map();
  let inTable = false;
  for (const line of (await readFile(MAPPING, 'utf8')).split('\n')) {
    if (!line.startsWith('|')) {
      inTable = false;
      continue;
    }
    const cells = splitRow(line);
    if (cells.join('|') === HEADER.join('|')) {
      inTable = true;
      continue;
    }
    if (!inTable || /^[-: ]+$/.test(cells[0])) continue;
    const [rust, , cell, note] = cells;
    assert.ok(rust.startsWith('`') && rust.endsWith('`'), `a path in backticks: ${rust}`);
    const path = rust.slice(1, -1);
    const mark = MARK.exec(note);
    const marked = mark !== null && (mark[2] === undefined || mark[2] === BINDING);
    assert.ok(!rows.has(path), `\`${path}\` has two rows`);
    rows.set(path, { rust: path, cell, marked });
  }
  return rows;
}

/** The path of the type an item belongs to (`B` of `impl From<A> for B`), or of its module;
 * `undefined` at the root of the crate. */
function parent(path) {
  const conversion = /^impl .* for (.+)$/.exec(path);
  if (conversion) return conversion[1];
  const end = path.lastIndexOf('::');
  return end < 0 ? undefined : path.slice(0, end);
}

/** Whether the package is to bind the row: neither the row nor the type it is a member of is
 * marked for TypeScript (a conversion is no member). */
function isToBind(row, rows) {
  if (row.marked) return false;
  if (row.rust.startsWith('impl ') && !row.rust.startsWith('impl Neg for ')) return true;
  const owner = parent(row.rust);
  return owner === undefined || !rows.has(owner) || !rows.get(owner).marked;
}

/** The counterparts a cell names: `{ kind: 'package' }`, `{ kind: 'value', name }` (a class or
 * namespace), `{ kind: 'type', name }` (declarations only), `{ kind: 'member', owner, name,
 * isStatic, isMethod }` with `owner` undefined for the type of the parent row, `{ kind: 'variant',
 * literal }`. */
function readCell(cell) {
  if (!(cell.startsWith('`') && cell.endsWith('`'))) throw new Unreadable(cell);
  const text = cell.slice(1, -1);
  let m;
  if (text === 'symcrys') return [{ kind: 'package' }];
  if ((m = /^namespace (\w+)$/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^class (\w+)\b/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^(?:interface|type) (\w+)\b/.exec(text))) return [{ kind: 'type', name: m[1] }];
  if ((m = /^new (\w+)\(/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^\{? ?kind: '(\w+)'/.exec(text))) return [{ kind: 'variant', literal: m[1] }];
  if ((m = /^([\w.]+(?:, [\w.]+)+)(?:: .*)?$/.exec(text))) {
    return m[1].split(', ').flatMap((name) => readCell(`\`${name}\``));
  }
  if ((m = /^(\w+)\.(\w+)(?=[(:\s]|$)/.exec(text))) {
    return [{ kind: 'member', owner: m[1], name: m[2], isStatic: true, isMethod: false }];
  }
  if ((m = /^(static )?(?:readonly )?(\w+)(\(|<|\??: )/.exec(text))) {
    return [
      { kind: 'member', owner: undefined, name: m[2], isStatic: m[1] !== undefined, isMethod: m[3] === '(' || m[3] === '<' },
    ];
  }
  throw new Unreadable(cell);
}

/** The declarations of the package: its exported symbols and the checker of their types. */
async function declarations() {
  const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
  const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
  const file = fileURLToPath(new URL(manifest.exports['.'].types, packageDirectory));
  const program = ts.createProgram([file], {
    strict: true,
    noEmit: true,
    types: [],
    module: ts.ModuleKind.NodeNext,
    moduleResolution: ts.ModuleResolutionKind.NodeNext,
  });
  const checker = program.getTypeChecker();
  const module = checker.getSymbolAtLocation(program.getSourceFile(file));
  assert.ok(module, 'the declarations are a module');
  const symbols = new Map(
    checker.getExportsOfModule(module).map((symbol) => [
      symbol.getName(),
      symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol,
    ]),
  );
  return { checker, symbols };
}

/** The package, read by the names of the mapping: its exports at run time and its declarations. */
class Package {
  constructor(rows, exports, { checker, symbols }) {
    this.rows = rows;
    this.exports = exports;
    this.checker = checker;
    this.symbols = symbols;
  }

  /** Whether `name` is an exported value, at run time and in the declarations. */
  hasValue(name) {
    const symbol = this.symbols.get(name);
    return name in this.exports && symbol !== undefined && (symbol.flags & ts.SymbolFlags.Value) !== 0;
  }

  /** The declared type of an exported type, class or interface. */
  declaredType(name) {
    const symbol = this.symbols.get(name);
    if (symbol === undefined || (symbol.flags & ts.SymbolFlags.Type) === 0) return undefined;
    return this.checker.getDeclaredTypeOfSymbol(symbol);
  }

  /** The counterpart of the type, or the module, the item of the row belongs to:
   * `{ kind: 'package' }`, or the exported name of a class, namespace or type. */
  owner(row) {
    const path = parent(row.rust);
    if (path === undefined) return { kind: 'package' };
    const owner = this.rows.get(path);
    if (owner === undefined) throw new Unreadable(`the parent \`${path}\` has no row`);
    const specs = readCell(owner.cell);
    if (specs.length !== 1 || !['package', 'value', 'type'].includes(specs[0].kind)) {
      throw new Unreadable(`the parent \`${path}\` is no class, namespace, type or module: ${owner.cell}`);
    }
    return specs[0];
  }

  /** Whether a class, namespace or type has the member, at run time where it exists at run
   * time, and in the declarations; for a union of classes (a sealed trait), each of them. */
  hasMember(owner, name, isStatic, isMethod) {
    const { checker } = this;
    const symbol = this.symbols.get(owner);
    if (symbol === undefined) return false;
    const isValue = (symbol.flags & ts.SymbolFlags.Value) !== 0;
    if (isValue && !(owner in this.exports)) return false;
    if (isValue && (symbol.flags & ts.SymbolFlags.Class) === 0) {
      // A namespace: a property of the object, a function or constant of the namespace.
      return name in this.exports[owner] && checker.getPropertyOfType(checker.getTypeOfSymbol(symbol), name) !== undefined;
    }
    if (isValue) {
      // A class: a static member, or a member of its instances, a method on its prototype.
      const value = this.exports[owner];
      if (isStatic) {
        return name in value && checker.getPropertyOfType(checker.getTypeOfSymbol(symbol), name) !== undefined;
      }
      if (isMethod && !(name in value.prototype)) return false;
      return checker.getPropertyOfType(checker.getDeclaredTypeOfSymbol(symbol), name) !== undefined;
    }
    // A type only: a union of exported classes (a sealed trait), each of which has the member, or
    // any other type, whose declaration has it.
    const type = checker.getDeclaredTypeOfSymbol(symbol);
    const classes = type.isUnion()
      ? type.types.map((t) => t.getSymbol()).filter((s) => s !== undefined && (s.flags & ts.SymbolFlags.Class) !== 0)
      : [];
    if (type.isUnion() && classes.length === type.types.length) {
      return classes.every((c) => this.symbols.get(c.getName()) === c && this.hasMember(c.getName(), name, isStatic, isMethod));
    }
    return checker.getPropertyOfType(type, name) !== undefined;
  }

  /** Whether the type of `owner` has a property `kind` that admits the literal. */
  hasVariant(owner, literal) {
    const type = this.declaredType(owner);
    if (type === undefined) return false;
    const kind = this.checker.getPropertyOfType(type, 'kind');
    if (kind === undefined) return false;
    const kindType = this.checker.getTypeOfSymbol(kind);
    const literals = kindType.isUnion() ? kindType.types : [kindType];
    return literals.some((t) => t.isStringLiteral() && t.value === literal);
  }

  /** Whether every counterpart the cell of the row names is in the package. */
  exists(row) {
    return readCell(row.cell).every((spec) => {
      switch (spec.kind) {
        case 'package':
          return true;
        case 'value':
          return this.hasValue(spec.name);
        case 'type':
          return this.declaredType(spec.name) !== undefined;
        case 'variant': {
          const owner = this.owner(row);
          if (owner.kind === 'package') throw new Unreadable(`a variant of no type: ${row.cell}`);
          return this.hasVariant(owner.name, spec.literal);
        }
        default: {
          if (spec.owner !== undefined) return this.hasMember(spec.owner, spec.name, true, false);
          const owner = this.owner(row);
          if (owner.kind === 'package') return this.hasValue(spec.name);
          return this.hasMember(owner.name, spec.name, spec.isStatic, spec.isMethod);
        }
      }
    });
  }
}

test('the mapping is read', async () => {
  const rows = await readMapping();
  assert.ok(rows.size > 100);
  assert.ok([...rows.values()].some((row) => !isToBind(row, rows)));
});

test('every row to bind is bound or listed as missing', async () => {
  const rows = await readMapping();
  const pkg = new Package(rows, await import('symcrys'), await declarations());
  const errors = [];
  const missing = new Set();
  for (const row of rows.values()) {
    if (!isToBind(row, rows)) continue;
    try {
      if (!pkg.exists(row)) missing.add(row.rust);
    } catch (e) {
      if (!(e instanceof Unreadable)) throw e;
      errors.push(`\`${row.rust}\`: the cell is not read by the rule of the mapping: ${e.message}`);
    }
  }
  const text = await readFile(MISSING, 'utf8');
  const listed = text === '' ? [] : text.replace(/\n$/, '').split('\n');
  if (listed.includes('')) errors.push('tests/missing.txt has no blank lines');
  const sorted = [...new Set(listed)].sort();
  if (listed.join('\n') !== sorted.join('\n')) errors.push('tests/missing.txt is sorted and holds each path once');
  for (const path of sorted.filter((p) => !missing.has(p))) {
    errors.push(
      rows.has(path) && isToBind(rows.get(path), rows)
        ? `\`${path}\` is bound: remove it from tests/missing.txt`
        : `\`${path}\` is no row to bind: remove it from tests/missing.txt`,
    );
  }
  for (const path of [...missing].filter((p) => !listed.includes(p)).sort()) {
    errors.push(`\`${path}\` has no counterpart in the package: bind it, or list it in tests/missing.txt`);
  }
  assert.deepEqual(errors, []);
});

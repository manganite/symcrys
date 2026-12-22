// The package against the mapping of the API, `crates/MAPPING.md`, in both directions.
//
// Every row that the package is to bind has its counterpart in the exports of the package and in
// its declarations, every standard trait that a bound type lists has the counterpart of rule T,
// and every item of the bindings only is in the package, or the line of each is in
// `tests/missing.txt`, and only then; every signature that the cell of a bound row names is
// declared or listed as a missing overload, and every receiver that the declarations type is one
// that the cell names. Every enumeration that is bound has the members of the crate
// (`crates/members.txt`), and every export of the package, and every public member of an exported
// class or namespace, is a counterpart of a row or an item of the bindings only. The head of the
// mapping says how a row is read: which rows a binding is to bind ("How to read it": the marks),
// how the name of a counterpart is read from the column TypeScript ("Reading a counterpart"), and
// what the lines of `tests/missing.txt` are.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const MAPPING = new URL('../../MAPPING.md', import.meta.url);
const MEMBERS = new URL('../../members.txt', import.meta.url);
const MISSING = new URL('./missing.txt', import.meta.url);
const HEADER = ['Rust', 'Python', 'TypeScript', 'Note'];
const ONLY_HEADER = ['Python', 'TypeScript', 'Note'];
const BINDING = 'TypeScript';
const MARK = /^\*\*(Excluded|Folded|Native|Array):\*\*\s*(?:(Python|TypeScript):)?/;
/** The list of traits at the end of a note, and the exclusion of some of them from bindings. */
const TRAITS = /Traits: ([\w, ]+?)(?: \(([\w, ]+): no ([\w, ]+) — [^()]+\))?\.$/;
const KEY = /\bA key \(rule K\)/;
/** The line of an item of the bindings only in `tests/missing.txt`. */
const ONLY = '[only] ';
/** The line of a signature of a bound row that is not declared: `path (overload: label)`. */
const OVERLOAD = /^(.+) \(overload: ([^()]+)\)$/;
/** What a class or a function has of its own at run time that is no member of the API. */
const OWN_OF_A_FUNCTION = new Set(['length', 'name', 'prototype']);
const OWN_OF_A_PROTOTYPE = new Set(['constructor']);
const OWN_OF_AN_ERROR = new Set(['name', 'message', 'stack', 'cause']);

/** A cell that the rule of the head of the mapping does not read. */
class Unreadable extends Error {}

/** The cells of a row of a table, with `\|` read as `|`. */
function splitRow(line) {
  const inner = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  return inner.split(/(?<!\\)\|/).map((cell) => cell.trim().replaceAll('\\|', '|'));
}

/** The rows of the tables of the mapping with the header, as cells. */
async function readTables(header) {
  const found = [];
  let inTable = false;
  for (const line of (await readFile(MAPPING, 'utf8')).split('\n')) {
    if (!line.startsWith('|')) {
      inTable = false;
      continue;
    }
    const cells = splitRow(line);
    if (cells.join('|') === header.join('|')) {
      inTable = true;
      continue;
    }
    if (inTable && !/^[-: ]+$/.test(cells[0])) found.push(cells);
  }
  return found;
}

/** The rows of the tables of the mapping, by the path of their column Rust. */
async function readMapping() {
  const rows = new Map();
  for (const [rust, , cell, note] of await readTables(HEADER)) {
    assert.ok(rust.startsWith('`') && rust.endsWith('`'), `a path in backticks: ${rust}`);
    const path = rust.slice(1, -1);
    const mark = MARK.exec(note);
    const marked = mark !== null && (mark[2] === undefined || mark[2] === BINDING);
    const listed = TRAITS.exec(note);
    const excluded = listed?.[2]?.split(', ').includes(BINDING) ? listed[3].split(', ') : [];
    const traits = (listed?.[1].split(', ') ?? []).filter((t) => !excluded.includes(t));
    assert.ok(!rows.has(path), `\`${path}\` has two rows`);
    rows.set(path, { rust: path, cell, marked, traits, isKey: KEY.test(note) });
  }
  return rows;
}

/** The items of the bindings only that TypeScript has: `{ line, typeOnly, owner, name, isStatic }`,
 * `owner` undefined for an export, `'*'` for a member of every class. */
async function readOnly() {
  const items = [];
  for (const [, cell] of await readTables(ONLY_HEADER)) {
    if (cell === '—') continue;
    const m = /^`(type |interface )?(\*|\w+)(?:([.#])(\w+))?(?=[(:<\s`])/.exec(cell);
    if (m === null) throw new Unreadable(`an item of the bindings only: ${cell}`);
    const [, typeOnly, first, separator, member] = m;
    items.push(
      member === undefined
        ? { line: first, typeOnly: typeOnly !== undefined, owner: undefined, name: first }
        : { line: `${first}${separator}${member}`, owner: first, name: member, isStatic: separator === '.' },
    );
  }
  return items;
}

/** The members of the keys and enumerations of the crate, by the path of their type: the name
 * and the value of each (the symbol of a key), in their order. */
async function readMembers() {
  const members = new Map();
  for (const line of (await readFile(MEMBERS, 'utf8')).split('\n')) {
    if (line === '' || line.startsWith('#')) continue;
    const [path, name, value] = line.split('\t');
    if (!members.has(path)) members.set(path, []);
    members.get(path).push({ name, value });
  }
  return members;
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
  if ((m = /^(?:namespace|const) (\w+)$/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^class (\w+)\b/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^(?:interface|type) (\w+)\b/.exec(text))) return [{ kind: 'type', name: m[1] }];
  if ((m = /^new (\w+)\(/.exec(text))) return [{ kind: 'value', name: m[1] }];
  if ((m = /^\{? ?kind: '(\w+)'(, data: )?/.exec(text))) {
    const variant = { kind: 'variant', literal: m[1] };
    if (m[2] === undefined) return [variant];
    return [variant, { kind: 'member', owner: undefined, name: 'data', isStatic: false, isMethod: false }];
  }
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

/** The number of the signatures that a cell names: its text in backticks, split at each `;`
 * outside brackets (overloads, rule S and decision 3); 1 for a cell of one signature, 0 for that of
 * a field or a constant, which has none. */
function signaturesOf(cell) {
  const text = cell.slice(1, -1);
  if (!/^(?:static |new )?[\w.]+[(<]/.test(text)) return 0;
  let depth = 0;
  let count = 1;
  for (const [i, c] of [...text].entries()) {
    if ('([{<'.includes(c)) depth += 1;
    else if (')]}'.includes(c) || (c === '>' && text[i - 1] !== '=')) depth -= 1;
    else if (c === ';' && depth === 0) count += 1;
  }
  return count;
}

/** The types of the receivers that a cell names, `this: T` (rule G, decision 3), without spaces,
 * one per signature that types its receiver. */
function receiversOf(cell) {
  const text = cell.slice(1, -1);
  const found = [];
  for (let start = text.indexOf('this: '); start >= 0; start = text.indexOf('this: ', start + 1)) {
    let depth = 0;
    let end = start + 'this: '.length;
    for (; end < text.length; end += 1) {
      const c = text[end];
      if ('([{<'.includes(c)) depth += 1;
      else if (')]}'.includes(c) || (c === '>' && text[end - 1] !== '=')) {
        if (depth === 0) break;
        depth -= 1;
      } else if (c === ',' && depth === 0) break;
    }
    found.push(normalised(text.slice(start + 'this: '.length, end)));
  }
  return found;
}

/** The types of the language that a receiver names beside the types of the package. */
const LANGUAGE_TYPES = new Set(['boolean', 'number', 'string', 'undefined', 'Exclude']);

/** A type of a receiver as cells and declarations are compared: without spaces, and an array
 * without `readonly`, as rule N writes the arrays of the mapping. */
function normalised(type) {
  return type.replace(/\breadonly\s+/g, '').replace(/\s+/g, '');
}

/** The parts of `text` separated by `separator` outside angle brackets. */
function splitOutside(text, separator) {
  const parts = [];
  let depth = 0;
  let start = 0;
  for (const [i, c] of [...text].entries()) {
    if (c === '<') depth += 1;
    else if (c === '>') depth -= 1;
    else if (c === separator && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  return [...parts, text.slice(start)];
}

/** The counterparts of the traits of rule T: of a class, members of the class or of its instances
 * (`#`); of a type that is no class, functions of the namespace of its name. */
const CLASS_TRAITS = {
  Display: ['#toString'],
  FromStr: ['.parse'],
  Eq: ['#equals'],
  PartialEq: ['#equals'],
  Hash: [],
  Ord: ['.compare'],
  Default: ['.default', '.identity'],
  Neg: ['#negate'],
  Error: [],
};
const NAMESPACE_TRAITS = {
  Display: ['.format'],
  FromStr: ['.parse'],
  Eq: [],
  PartialEq: [],
  Hash: [],
  Ord: ['.compare'],
  Default: ['.default'],
  Neg: ['.negate'],
  Error: [],
};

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

/** The declarations of the package: its exported symbols, the checker of their types, and the
 * directory of the files the package declares its API in. */
async function declarations() {
  const packageDirectory = new URL('./', import.meta.resolve('symcrys/package.json'));
  const manifest = JSON.parse(await readFile(new URL('package.json', packageDirectory), 'utf8'));
  const types = new URL(manifest.exports['.'].types, packageDirectory);
  const file = fileURLToPath(types);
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
  return { checker, symbols, directory: fileURLToPath(new URL('./', types)) };
}

/** The package, read by the names of the mapping: its exports at run time and its declarations. */
class Package {
  constructor(rows, exports, { checker, symbols, directory }) {
    this.rows = rows;
    this.exports = exports;
    this.checker = checker;
    this.symbols = symbols;
    this.directory = directory.replaceAll('\\', '/');
  }

  /** Whether a symbol is declared in the files of the package, not in those of the language. */
  isDeclared(symbol) {
    return (symbol?.declarations ?? []).some((d) => d.getSourceFile().fileName.startsWith(this.directory));
  }

  /** Whether a declared member is private or protected, no part of the API. */
  static isHidden(symbol) {
    return (symbol.declarations ?? []).some(
      (d) =>
        (ts.getCombinedModifierFlags(d) & (ts.ModifierFlags.Private | ts.ModifierFlags.Protected)) !== 0 ||
        (d.name !== undefined && ts.isPrivateIdentifier(d.name)),
    );
  }

  /** Whether `name` is an exported value, at run time and in the declarations. */
  hasValue(name) {
    const symbol = this.symbols.get(name);
    return name in this.exports && symbol !== undefined && (symbol.flags & ts.SymbolFlags.Value) !== 0;
  }

  /** Whether `name` is an exported class. */
  isClass(name) {
    const symbol = this.symbols.get(name);
    return this.hasValue(name) && isClassSymbol(this.checker, symbol);
  }

  /** The declared type of an exported type, class or interface. */
  declaredType(name) {
    const symbol = this.symbols.get(name);
    if (symbol === undefined || (symbol.flags & ts.SymbolFlags.Type) === 0) return undefined;
    return this.checker.getDeclaredTypeOfSymbol(symbol);
  }

  /** The names of the classes a type stands for: those of a union of exported classes (a sealed
   * trait), or the name itself. */
  classesOf(name) {
    const symbol = this.symbols.get(name);
    if (symbol === undefined || (symbol.flags & ts.SymbolFlags.Value) !== 0) return [name];
    const type = this.checker.getDeclaredTypeOfSymbol(symbol);
    // A union of one class is that class.
    const members = type.isUnion() ? type.types : [type];
    const classes = members.map((t) => t.getSymbol()).filter((s) => s !== undefined && (s.flags & ts.SymbolFlags.Class) !== 0);
    return classes.length === members.length && classes.every((c) => this.symbols.get(c.getName()) === c)
      ? classes.map((c) => c.getName())
      : [name];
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

  /** Whether a class, namespace or type has the member, declared in the package, and at run time
   * where it exists at run time; for a union of classes (a sealed trait), each of them. */
  hasMember(owner, name, isStatic, isMethod) {
    const { checker } = this;
    const symbol = this.symbols.get(owner);
    if (symbol === undefined) return false;
    const isValue = (symbol.flags & ts.SymbolFlags.Value) !== 0;
    if (isValue && !(owner in this.exports)) return false;
    if (isValue && !isClassSymbol(checker, symbol)) {
      // A namespace: a property of the object, a function or constant of the namespace; or, of a
      // type that is no class and has a namespace of its name (an interface with `default`), a
      // property of the type.
      const ofNamespace =
        name in this.exports[owner] && this.isDeclared(checker.getPropertyOfType(checker.getTypeOfSymbol(symbol), name));
      const isType = (symbol.flags & ts.SymbolFlags.Type) !== 0;
      return ofNamespace || (isType && !isStatic && this.isDeclared(checker.getPropertyOfType(checker.getDeclaredTypeOfSymbol(symbol), name)));
    }
    if (isValue) {
      // A class: a static member, or a member of its instances, a method on its prototype.
      const value = this.exports[owner];
      if (isStatic) {
        return name in value && this.isDeclared(checker.getPropertyOfType(checker.getTypeOfSymbol(symbol), name));
      }
      if (isMethod && !(name in value.prototype)) return false;
      return this.isDeclared(checker.getPropertyOfType(checker.getDeclaredTypeOfSymbol(symbol), name));
    }
    // A type only: a union of exported classes (a sealed trait), each of which has the member, or
    // any other type, whose declaration has it.
    const classes = this.classesOf(owner);
    if (classes.length > 1 || classes[0] !== owner) {
      return classes.every((c) => this.hasMember(c, name, isStatic, isMethod));
    }
    return this.isDeclared(checker.getPropertyOfType(checker.getDeclaredTypeOfSymbol(symbol), name));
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

  /** The counterparts of the traits of a type's row: `.name` static members or functions of the
   * namespace, `#name` members of the instances; of a key, `of` reads the text. */
  traitCounterparts(row, trait) {
    const [spec] = readCell(row.cell);
    if (spec.kind === 'type') return NAMESPACE_TRAITS[trait];
    const found = CLASS_TRAITS[trait];
    if (found === undefined) throw new Unreadable(`a trait that rule T does not map: ${trait}`);
    return trait === 'FromStr' && row.isKey ? ['.of'] : found;
  }

  /** The number of the signatures the declarations give the member, function or constructor that
   * the cell of the row names; `undefined` for a cell of no one of these. */
  signatureCount(row) {
    return this.signatures(row)?.length;
  }

  /** A type of a receiver a cell names, of the types the package declares: of each argument of
   * its generic, the members of a union that the package does not declare yet left out
   * (`Setting<CrystalClass|MagneticPointGroup>` before the magnetic point groups are bound); none
   * where an argument keeps no member. */
  bound(receiver) {
    // A union of receivers (`SiteSymmetry<…> | SiteSymmetry<…>`) keeps those the package declares.
    const alternatives = splitOutside(receiver, '|').flatMap((alternative) => {
      const m = /^(\w+)<(.*)>$/.exec(alternative);
      if (m === null) return [alternative];
      const args = splitOutside(m[2], ',').map((arg) =>
        splitOutside(arg, '|')
          .filter((part) => {
            const name = /^\w+/.exec(part)?.[0] ?? '';
            return this.symbols.has(name) || LANGUAGE_TYPES.has(name);
          })
          .join('|'),
      );
      return args.some((arg) => arg === '') ? [] : [`${m[1]}<${args.join(',')}>`];
    });
    return alternatives.length === 0 ? [] : [alternatives.join('|')];
  }

  /** The types of the receivers of the signatures that the declarations give the member that the
   * cell of the row names, without spaces, one per signature that types its receiver. */
  receivers(row) {
    return (this.signatures(row) ?? []).flatMap((signature) => {
      const declaration = signature.getDeclaration();
      const [first] = declaration?.parameters ?? [];
      return first !== undefined && first.name.getText() === 'this' && first.type !== undefined
        ? [normalised(first.type.getText())]
        : [];
    });
  }

  /** The signatures the declarations give the member, function or constructor that the cell of the
   * row names; `undefined` for a cell of no one of these, and for a conversion whose counterpart
   * is one signature of a constructor, whose own row names them all. */
  signatures(row) {
    const constructor = /^`new (\w+)\(/.exec(row.cell);
    if (constructor !== null) {
      const symbol = this.symbols.get(constructor[1]);
      if (symbol === undefined || row.rust.startsWith('impl ')) return undefined;
      return this.checker.getTypeOfSymbol(symbol).getConstructSignatures();
    }
    const specs = readCell(row.cell);
    if (specs.length !== 1 || specs[0].kind !== 'member') return undefined;
    const [spec] = specs;
    const { checker } = this;
    let ownerName = spec.owner;
    let isStatic = spec.isStatic || spec.owner !== undefined;
    if (ownerName === undefined) {
      const owner = this.owner(row);
      if (owner.kind === 'package') {
        const symbol = this.symbols.get(spec.name);
        return symbol === undefined ? undefined : checker.getTypeOfSymbol(symbol).getCallSignatures();
      }
      ownerName = owner.name;
    }
    // A union of classes (a sealed trait): its first class, each having the member.
    const [className] = this.classesOf(ownerName);
    const symbol = this.symbols.get(className);
    if (symbol === undefined) return undefined;
    const isValue = (symbol.flags & ts.SymbolFlags.Value) !== 0;
    if (isValue && !isClassSymbol(checker, symbol)) isStatic = true;
    const type = isValue && isStatic ? checker.getTypeOfSymbol(symbol) : checker.getDeclaredTypeOfSymbol(symbol);
    const property = checker.getPropertyOfType(type, spec.name);
    return property === undefined ? undefined : checker.getTypeOfSymbol(property).getCallSignatures();
  }

  /** Whether the exported class is an error class, a subclass of `Error`. */
  isErrorClass(name) {
    const value = this.exports[name];
    return typeof value === 'function' && (value === Error || value.prototype instanceof Error);
  }

  /** Whether the counterpart of the row of a type has the counterpart of the trait by rule T. */
  hasTrait(row, trait) {
    const [spec] = readCell(row.cell);
    if (spec.kind === 'value' && (trait === 'Error' || trait === 'Display') && this.isErrorClass(spec.name)) return true;
    if (trait === 'Error') return false;
    const counterparts = this.traitCounterparts(row, trait);
    if (counterparts.length === 0) return true;
    if (spec.kind === 'type' && !this.hasValue(spec.name)) return false;
    return counterparts.some((c) => this.hasMember(spec.name, c.slice(1), c[0] === '.', c[0] === '#'));
  }

  /** The exports and members that the package may have: `name`, `Owner.name` (static, or of a
   * namespace) and `Owner#name` (of the instances). */
  allowed(only) {
    const allowed = new Set();
    for (const row of this.rows.values()) {
      if (!isToBind(row, this.rows)) continue;
      let specs;
      let owner;
      try {
        specs = readCell(row.cell);
        owner = this.owner(row);
      } catch (e) {
        if (e instanceof Unreadable) continue;
        throw e;
      }
      for (const spec of specs) {
        if (spec.kind === 'value' || spec.kind === 'type') allowed.add(spec.name);
        if (spec.kind === 'variant' && owner.kind !== 'package') allowed.add(`${owner.name}#kind`);
        if (spec.kind !== 'member') continue;
        if (spec.owner !== undefined) {
          for (const c of this.classesOf(spec.owner)) allowed.add(`${c}.${spec.name}`);
        } else if (owner.kind === 'package') {
          allowed.add(spec.name);
        } else {
          const isStatic = spec.isStatic || (owner.kind === 'type' && this.hasValue(owner.name));
          for (const c of this.classesOf(owner.name)) allowed.add(`${c}${isStatic ? '.' : '#'}${spec.name}`);
        }
      }
      if (row.traits.length > 0 && ['value', 'type'].includes(specs[0].kind)) {
        for (const trait of row.traits) {
          for (const c of this.traitCounterparts(row, trait)) allowed.add(`${specs[0].name}${c}`);
        }
      }
    }
    // The members of a key are no static members of its class (decision 11): `of(symbol)` gives
    // one, so that `members` allows nothing here.
    for (const item of only) allowed.add(item.line);
    return allowed;
  }

  /** The public members of an exported value: `.name` of the value (static members, functions and
   * constants of a namespace) and `#name` of the instances of a class, at run time and declared
   * in the package, but private ones. */
  publicMembers(name) {
    const { checker } = this;
    const value = this.exports[name];
    const symbol = this.symbols.get(name);
    const found = new Set();
    // A member keyed by a symbol (`Symbol.iterator`, Node's `util.inspect.custom`) is a protocol
    // of the language, no member of the API: run-time names are strings only, and a declared one
    // whose name stands for a symbol (`__@iterator@12`) is skipped.
    const isSymbolKeyed = (property) => property.getName().startsWith('__@');
    const declared = (type, prefix, skip) => {
      for (const property of checker.getPropertiesOfType(type)) {
        if (this.isDeclared(property) && !Package.isHidden(property) && !isSymbolKeyed(property) && !skip.has(property.getName())) {
          found.add(`${prefix}${property.getName()}`);
        }
      }
    };
    const hidden = (type) =>
      new Set(checker.getPropertiesOfType(type).filter((p) => Package.isHidden(p)).map((p) => p.getName()));
    const staticType = checker.getTypeOfSymbol(symbol);
    const staticHidden = hidden(staticType);
    const ownStatic = typeof value === 'function' ? OWN_OF_A_FUNCTION : new Set();
    for (const key of Object.getOwnPropertyNames(value)) {
      if (!ownStatic.has(key) && !staticHidden.has(key)) found.add(`.${key}`);
    }
    declared(staticType, '.', OWN_OF_A_FUNCTION);
    if (typeof value === 'function' && isClassSymbol(checker, symbol)) {
      // An error class sets the members of `Error` (its `name` above all) as the language has them.
      const own = this.isErrorClass(name) ? new Set([...OWN_OF_A_PROTOTYPE, ...OWN_OF_AN_ERROR]) : OWN_OF_A_PROTOTYPE;
      const instanceType = checker.getDeclaredTypeOfSymbol(symbol);
      const instanceHidden = hidden(instanceType);
      for (const key of Object.getOwnPropertyNames(value.prototype)) {
        if (!own.has(key) && !instanceHidden.has(key)) found.add(`#${key}`);
      }
      declared(instanceType, '#', own);
    }
    return found;
  }
}

/** The package and its mapping, read once per test. */
async function load() {
  const rows = await readMapping();
  const exports = await import('symcrys');
  return { rows, pkg: new Package(rows, exports, await declarations()), only: await readOnly(), members: await readMembers() };
}

test('the mapping is read', async () => {
  const { rows, only, members } = await load();
  assert.ok(rows.size > 100);
  assert.ok([...rows.values()].some((row) => !isToBind(row, rows)));
  assert.ok([...rows.values()].some((row) => row.traits.length > 0));
  assert.ok(only.length > 0);
  assert.ok(members.size > 30);
});

test('every counterpart is bound or listed as missing', async () => {
  const { rows, pkg, only } = await load();
  const errors = [];
  const missing = new Set();
  const boundTraits = new Set();
  /** The bound rows whose cells name a member, a function or a constructor: the number of the
   * signatures named and declared. */
  const signatures = new Map();
  for (const row of rows.values()) {
    if (!isToBind(row, rows)) continue;
    try {
      if (!pkg.exists(row)) {
        missing.add(row.rust);
        continue;
      }
      const declared = pkg.signatureCount(row);
      if (declared !== undefined) signatures.set(row.rust, { named: signaturesOf(row.cell), declared });
      // Each receiver the package types is one the cell names, so that a receiver of a union of
      // families does not take the calls of a family that has an overload of its own.
      const receivers = receiversOf(row.cell).flatMap((r) => pkg.bound(r));
      for (const receiver of pkg.receivers(row)) {
        if (!receivers.includes(receiver)) {
          errors.push(`\`${row.rust}\`: the package types a receiver ${receiver}, which the cell does not name: ${receivers.join(', ') || 'none'}`);
        }
      }
      if (row.traits.length === 0) continue;
      const [spec] = readCell(row.cell);
      if (!['value', 'type'].includes(spec.kind)) {
        errors.push(`\`${row.rust}\` lists traits, but its counterpart is no class or type`);
        continue;
      }
      boundTraits.add(row.rust);
      for (const trait of row.traits) if (!pkg.hasTrait(row, trait)) missing.add(`${row.rust}: ${trait}`);
    } catch (e) {
      if (!(e instanceof Unreadable)) throw e;
      errors.push(`\`${row.rust}\`: the cell is not read by the rule of the mapping: ${e.message}`);
    }
  }
  for (const item of only) {
    const found =
      item.owner === undefined
        ? item.typeOnly
          ? pkg.declaredType(item.name) !== undefined
          : pkg.hasValue(item.name)
        : item.owner === '*' || pkg.hasMember(item.owner, item.name, item.isStatic, false);
    if (!found) missing.add(ONLY + item.line);
  }
  const text = await readFile(MISSING, 'utf8');
  const listed = text === '' ? [] : text.replace(/\n$/, '').split('\n');
  if (listed.includes('')) errors.push('tests/missing.txt has no blank lines');
  const sorted = [...new Set(listed)].sort();
  if (listed.join('\n') !== sorted.join('\n')) errors.push('tests/missing.txt is sorted and holds each line once');
  const onlyLines = new Set(only.map((item) => item.line));
  // The signatures of a bound row that the package does not declare: one line each, as many as
  // the cell names beyond those declared.
  const listedOverloads = new Map();
  for (const line of sorted) {
    const m = OVERLOAD.exec(line);
    if (m === null) continue;
    if (!(signatures.get(m[1])?.named > 1)) {
      errors.push(`\`${line}\` names a signature of no bound row whose cell names several: remove it from tests/missing.txt`);
    }
    listedOverloads.set(m[1], (listedOverloads.get(m[1]) ?? 0) + 1);
  }
  for (const [path, { named, declared }] of signatures) {
    const listedCount = listedOverloads.get(path) ?? 0;
    if (declared > named) {
      errors.push(`\`${path}\`: the package declares ${declared} signatures, the mapping names ${named}: name each in the mapping`);
    } else if (declared + listedCount !== named) {
      errors.push(
        `\`${path}\`: the mapping names ${named} signatures, the package declares ${declared}, and tests/missing.txt lists ${listedCount}: ` +
          'list each signature that is not declared as `path (overload: …)`, and only those',
      );
    }
  }
  for (const line of sorted.filter((l) => !missing.has(l) && !OVERLOAD.test(l))) {
    const [path, trait] = line.split(': ');
    const row = rows.get(path);
    let reason;
    if (line.startsWith(ONLY)) {
      reason = onlyLines.has(line.slice(ONLY.length)) ? 'is bound' : 'is no item of the bindings only';
    } else if (row === undefined || !isToBind(row, rows) || (trait !== undefined && !row.traits.includes(trait))) {
      reason = 'is no row to bind, nor a trait that one lists';
    } else if (trait !== undefined && !boundTraits.has(path)) {
      reason = `names a trait of \`${path}\`, which is not bound and whose line covers it`;
    } else {
      reason = 'is bound';
    }
    errors.push(`\`${line}\` ${reason}: remove it from tests/missing.txt`);
  }
  for (const line of [...missing].filter((l) => !listed.includes(l)).sort()) {
    errors.push(`\`${line}\` has no counterpart in the package: bind it, or list it in tests/missing.txt`);
  }
  assert.deepEqual(errors, []);
});

/** The values of a declared union of string literals, or `undefined` where the type is none. */
function literalsOf(type) {
  const literals = type === undefined ? [] : type.isUnion() ? type.types : [type];
  return literals.length > 0 && literals.every((t) => t.isStringLiteral()) ? literals.map((t) => t.value) : undefined;
}

/** The difference of two lists of names as an error, or `undefined` where they hold the same. */
function difference(path, found, expected) {
  const extra = found.filter((n) => !expected.includes(n));
  const lacking = expected.filter((n) => !found.includes(n));
  if (extra.length === 0 && lacking.length === 0) return undefined;
  return `\`${path}\`: members not of the crate [${extra}], members missing [${lacking}]`;
}

test('the members of keys and enumerations are those of the crate', async () => {
  // The members of a union of rule E are the names of the variants; those of a key are its
  // symbols: `ALL` in the order of the crate, `of(symbol)` the key that writes the symbol, and the
  // union of its symbols (`CrystalClassSymbol`), where the package has them.
  const { rows, pkg, members } = await load();
  const errors = [];
  for (const [path, listed] of members) {
    const row = rows.get(path);
    if (row === undefined || !isToBind(row, rows) || !pkg.exists(row)) continue;
    const [spec] = readCell(row.cell);
    if (spec.kind === 'value' && row.isKey) {
      const key = pkg.exports[spec.name];
      const symbols = listed.map((m) => m.value);
      if (Array.isArray(key.ALL)) {
        const all = key.ALL.map(String);
        const error = difference(path, all, symbols);
        if (error !== undefined) errors.push(error);
        else if (all.join('\t') !== symbols.join('\t')) errors.push(`\`${path}\`: ALL is not in the order of the crate`);
      }
      if (typeof key.of === 'function') {
        for (const symbol of symbols) {
          if (String(key.of(symbol)) !== symbol) errors.push(`\`${path}\`: of('${symbol}') does not write '${symbol}'`);
        }
      }
      const union = literalsOf(pkg.declaredType(`${spec.name}Symbol`));
      if (pkg.declaredType(`${spec.name}Symbol`) !== undefined) {
        const error = union === undefined ? `\`${path}\`: ${spec.name}Symbol is no union of string literals` : difference(path, union, symbols);
        if (error !== undefined) errors.push(error);
      }
      continue;
    }
    const names = listed.map((m) => m.name);
    const found = spec.kind === 'type' ? literalsOf(pkg.declaredType(spec.name)) : undefined;
    if (found === undefined) {
      errors.push(`\`${path}\` is bound, but its counterpart is no union of string literals`);
      continue;
    }
    const error = difference(path, found, names);
    if (error !== undefined) errors.push(error);
  }
  assert.deepEqual(errors, []);
});

test('every export is a counterpart', async () => {
  // Every export of the package, value or type, and every public member of an exported class or
  // namespace is a counterpart of a row to bind, of a trait it lists or of a member of a key, or
  // an item of the bindings only.
  const { pkg, only } = await load();
  const allowed = pkg.allowed(only);
  // `*` stands for every class but the error class (`toJSON`, `fromJSON`: rule R).
  const isAllowed = (name, member) =>
    allowed.has(`${name}${member}`) || (allowed.has(`*${member}`) && pkg.isClass(name) && !pkg.isErrorClass(name));
  const errors = [];
  const names = new Set([...Object.keys(pkg.exports), ...pkg.symbols.keys()]);
  for (const name of [...names].sort()) {
    if (!allowed.has(name)) errors.push(`${name} is exported but is no counterpart of a row and no item of the bindings only`);
    if (!pkg.hasValue(name) || (typeof pkg.exports[name] !== 'function' && typeof pkg.exports[name] !== 'object')) continue;
    for (const member of [...pkg.publicMembers(name)].sort()) {
      if (!isAllowed(name, member)) {
        errors.push(`${name}${member} is no counterpart of a row and no item of the bindings only`);
      }
    }
  }
  assert.deepEqual(errors, []);
});

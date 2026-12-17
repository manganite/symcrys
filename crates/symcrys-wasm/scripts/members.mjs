// Writes the members of the keys and enumerations of the crate by the names of their variants and
// by their values (the symbol of a key, the text of `Display` or the name), in the order of the
// crate, from `crates/members.txt`, which the crate's test `tests/api_mapping_audit.rs` writes from
// the crate and holds equal to it (`crates/MAPPING.md`, rules K and E; `GUIDE.md` §5, "Bindings",
// "Keys"): the frozen arrays of `ts/members.ts`, a file of the build, which the singletons of the
// keys and `ALL` are made of; and the unions of the modules of `ts/`, written out where they are
// declared (`crates/MAPPING.md`, decision 24): `export type X = …;` of an enumeration `X` holds the
// names of its members, `export type XSymbol = …;` of a key `X` their values, as a union of string
// literals. The unions are part of the sources: `node scripts/members.mjs` writes them, and
// `--check`, which the build runs, refuses unions that are not those of `members.txt`, naming
// them, so that a checkout whose unions are stale fails the build. A union of such a type in
// another form is refused in both modes.

import { readdir, readFile, writeFile } from 'node:fs/promises';

const members = new URL('../../members.txt', import.meta.url);
const sources = new URL('../ts/', import.meta.url);
const output = new URL('members.ts', sources);
/** The width of a line of the sources. */
const WIDTH = 100;

/** The names and values of the members of each type, by the last segment of its path, in the
 * order of the file. */
const types = new Map();
for (const line of (await readFile(members, 'utf8')).split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const [path, name, value] = line.split('\t');
  const type = path.split('::').at(-1);
  if (!/^\w+$/.test(type) || !/^\w+$/.test(name) || value === undefined) {
    throw new Error(`a line of members.txt: ${line}`);
  }
  if (!types.has(type)) types.set(type, { names: [], values: [] });
  types.get(type).names.push(name);
  types.get(type).values.push(value);
}

/** A string as a literal of TypeScript in single quotes. */
const literal = (s) => `'${s.replaceAll('\\', '\\\\').replaceAll("'", "\\'")}'`;

const text = [
  '// The members of the keys and enumerations of the crate by the names of their variants and by',
  '// their values (the symbol of a key), in the order of the crate. Written by',
  "// `scripts/members.mjs` from `crates/members.txt`, which the crate's test writes from the crate",
  '// (`crates/MAPPING.md`, rules K and E): not edited by hand.',
  '',
  ...[...types].map(
    ([type, { names, values }]) =>
      `/** The members of \`${type}\` by their names, frozen. */\n` +
      `export const ${type} = Object.freeze([${names.map(literal).join(', ')}] as const);\n\n` +
      `/** The members of \`${type}\` by their values, in the same order, frozen. */\n` +
      `export const ${type}Values = Object.freeze([${values.map(literal).join(', ')}] as const);\n`,
  ),
].join('\n');
await writeFile(output, text);

/** The members of the union that the alias `alias` declares: the names of the members of the
 * enumeration of its name, or the values of those of the key whose symbols it names. */
function membersOf(alias) {
  if (types.has(alias)) return types.get(alias).names;
  const key = alias.endsWith('Symbol') ? types.get(alias.slice(0, -'Symbol'.length)) : undefined;
  return key?.values;
}

/** The declaration `export type alias = …;` of the union of `literals`: on one line where it fits,
 * else one line of `| …` after another. */
function declaration(alias, literals) {
  const head = `export type ${alias} =`;
  const line = `${head} ${literals.join(' | ')};`;
  if (line.length <= WIDTH) return line;
  const lines = [];
  for (const l of literals) {
    const last = lines.at(-1);
    if (last !== undefined && `${last} | ${l}`.length < WIDTH) lines[lines.length - 1] = `${last} | ${l}`;
    else lines.push(`  | ${l}`);
  }
  return `${head}\n${lines.join('\n')};`;
}

/** The right side of the declaration of a union, from the `=` on: a union of string literals, or
 * the form that reads the array of `ts/members.ts`. */
const UNION = /=((?:\s*\|?\s*'(?:[^'\\\n]|\\.)*')+|\s*\(typeof members\.\w+\)\[number\]);$/my;
/** The head of a declaration of a type alias of a module. */
const ALIAS = /^export type (\w+) /gm;

const check = process.argv.includes('--check');
const stale = [];
const unread = [];
for (const file of (await readdir(sources)).filter((f) => f.endsWith('.ts') && f !== 'members.ts').sort()) {
  const url = new URL(file, sources);
  const source = await readFile(url, 'utf8');
  let written = '';
  let last = 0;
  for (const head of source.matchAll(ALIAS)) {
    const alias = head[1];
    const listed = membersOf(alias);
    if (listed === undefined) continue;
    UNION.lastIndex = head.index + head[0].length;
    const union = UNION.exec(source);
    if (union === null) {
      unread.push(`ts/${file}: ${alias}`);
      continue;
    }
    const expected = declaration(alias, listed.map(literal));
    if (source.slice(head.index, UNION.lastIndex) !== expected) stale.push(`ts/${file}: ${alias}`);
    written += source.slice(last, head.index) + expected;
    last = UNION.lastIndex;
  }
  written += source.slice(last);
  if (!check && written !== source) await writeFile(url, written);
}
if (unread.length > 0) {
  throw new Error(
    "the unions of members.txt are declared as `export type X = 'a' | 'b';`, a union of string " +
      `literals, which these declarations are not: ${unread.join('; ')}`,
  );
}
if (check && stale.length > 0) {
  console.error(
    `the unions of these declarations are not those of crates/members.txt: ${stale.join('; ')}; ` +
      'write them with `node scripts/members.mjs`',
  );
  process.exit(1);
}

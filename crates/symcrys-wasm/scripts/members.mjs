// Writes the members of the keys and enumerations of the crate by the names of their variants and
// by their values (the symbol of a key, the text of `Display` or the name), in the order of the
// crate, from `crates/members.txt`, which the crate's test `tests/api_mapping_audit.rs` writes from
// the crate and holds equal to it (`crates/MAPPING.md`, rules K and E; `GUIDE.md` §5, "Bindings",
// "Keys"): the frozen arrays of `ts/members.ts`, which the singletons of the keys and `ALL` are
// made of, and the unions of the modules of `ts/`, written out where they are declared
// (`crates/MAPPING.md`, decision 24): `export type X = …;` of an enumeration `X` holds the names of
// its members, `export type XSymbol = …;` of a key `X` their values. The build runs it before
// `tsc`, so that the unions of the layer in TypeScript are those of the crate; the test of the
// mapping holds the declared unions to the same file.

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

/** A declaration of a union of a module: its alias and its right side, a union of string literals
 * or the form that reads the array of `ts/members.ts`. */
const UNION =
  /^export type (\w+) =(?:\s*\|?\s*'(?:[^'\\\n]|\\.)*')+;$|^export type (\w+) = \(typeof members\.\w+\)\[number\];$/gm;
for (const file of (await readdir(sources)).filter((f) => f.endsWith('.ts') && f !== 'members.ts')) {
  const url = new URL(file, sources);
  const source = await readFile(url, 'utf8');
  const written = source.replace(UNION, (whole, union, array) => {
    const alias = union ?? array;
    const listed = membersOf(alias);
    if (listed === undefined) {
      if (array !== undefined) throw new Error(`ts/${file}: ${alias} is no type of members.txt`);
      return whole;
    }
    return declaration(alias, listed.map(literal));
  });
  if (written !== source) await writeFile(url, written);
}

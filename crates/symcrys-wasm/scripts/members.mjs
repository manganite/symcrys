// Writes `ts/members.ts`, the members of the keys and enumerations of the crate by the names of
// their variants and by their values (the symbol of a key, the text of `Display` or the name), in
// the order of the crate, from `crates/members.txt`, which the crate's test
// `tests/api_mapping_audit.rs` writes from the crate and holds equal to it (`crates/MAPPING.md`,
// rules K and E; `GUIDE.md` §5, "Bindings", "Keys"). The build runs it before `tsc`, so that the
// unions of the layer in TypeScript are those of the crate; the test of the mapping holds the
// declared unions to the same file.

import { readFile, writeFile } from 'node:fs/promises';

const members = new URL('../../members.txt', import.meta.url);
const output = new URL('../ts/members.ts', import.meta.url);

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

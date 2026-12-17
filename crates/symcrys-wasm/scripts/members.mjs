// Writes `ts/members.ts`, the members of the keys and enumerations of the crate by the names of
// their variants, in the order of the crate, from `crates/members.txt`, which the crate's test
// `tests/api_mapping_audit.rs` writes from the crate and holds equal to it (`crates/MAPPING.md`,
// rules K and E; `GUIDE.md` §5, "Bindings", "Keys"). The build runs it before `tsc`, so that the
// unions of the layer in TypeScript are those of the crate; the test of the mapping holds the
// declared unions to the same file.

import { readFile, writeFile } from 'node:fs/promises';

const members = new URL('../../members.txt', import.meta.url);
const output = new URL('../ts/members.ts', import.meta.url);

/** The members of each type, by the last segment of its path, in the order of the file. */
const types = new Map();
for (const line of (await readFile(members, 'utf8')).split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const [path, name] = line.split('\t');
  const type = path.split('::').at(-1);
  if (!/^\w+$/.test(type) || !/^\w+$/.test(name)) throw new Error(`a line of members.txt: ${line}`);
  if (!types.has(type)) types.set(type, []);
  types.get(type).push(name);
}

const text = [
  '// The members of the keys and enumerations of the crate by the names of their variants, in the',
  '// order of the crate. Written by `scripts/members.mjs` from `crates/members.txt`, which the',
  "// crate's test writes from the crate (`crates/MAPPING.md`, rules K and E): not edited by hand.",
  '',
  ...[...types].map(
    ([type, names]) =>
      `/** The members of \`${type}\`, frozen. */\nexport const ${type} = Object.freeze([${names.map((n) => `'${n}'`).join(', ')}] as const);\n`,
  ),
].join('\n');
await writeFile(output, text);

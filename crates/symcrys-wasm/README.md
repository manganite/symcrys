# symcrys

Crystallographic symmetry in TypeScript and JavaScript, following the _International Tables for
Crystallography_ (ITC). A group read from its Hermann–Mauguin symbol has its settings, operations
and symbols; from these the package computes Wyckoff positions, site symmetry and orbits, symmetry
elements, crystal forms, changes of coordinates and the forms of property tensors. Operations in a
lattice basis are exact: integer matrices with translations of the class `Rational`. The package
runs in browsers and in Node as a WebAssembly module with typed declarations, and every function is
synchronous once the import has resolved.

The families of groups that symcrys reads from their symbols:

- in space, the 32 crystal classes and the 122 magnetic point groups;
- in the plane, the 10 plane point groups, the 17 plane groups and the 7 frieze groups;
- in one dimension, the 2 point groups and the 2 space groups.

A group can also be given by its operations: a line, plane or space group as an `AffineGroup`, which
gives its point group and the site symmetry and orbits of points, and a point group of space in any
orientation as a `CartesianGroup`, which gives the forms of its tensors and the site symmetry and
orbits of directions. The space, rod and layer groups and the magnetic groups with translations have
no symbols, settings or Wyckoff positions here, and a space group given by its operations is not
identified as one of the 230 types.

## Installation

The package is an ES module for browsers, bundlers and Node 22.12 or later, where `require` loads it
as well. It is not yet published: it is built from a clone of the repository, with Rust 1.88 or
later and the other tools that the section
[Development](https://github.com/manganite/symcrys_rust#development) of the README of the repository
names for the npm package.

```sh
git clone https://github.com/manganite/symcrys_rust
cd symcrys_rust/crates/symcrys-wasm
npm ci
npm run build
npm pack
```

The project that uses the package installs the archive that `npm pack` writes:

```sh
npm install <clone>/crates/symcrys-wasm/symcrys-<version>.tgz
```

`npm install symcrys` installs another package: the versions up to 0.17 on npm are the predecessor
of this one and have a different API.

Vite 8 or later needs no configuration. Vite 6 and 7, a progressive web app, and an application
that renders before the module of about 3 MB (1 MB gzipped) has loaded:
[The npm package in a web application](https://github.com/manganite/symcrys_rust/blob/main/docs/getting-started.md#the-npm-package-in-a-web-application).

## Example

The Wyckoff positions of the plane group `p4gm`, computed from its operations: the multiplicity and
letter of each, its site symmetry and the first of its coordinates, as ITC prints them (Vol. A,
2016, p. 187).

```ts
import { PlaneGroup } from 'symcrys';

const setting = PlaneGroup.of('p4gm').standardSetting();
const rows = setting.wyckoffPositions().map((p) => {
  const place = `${p.multiplicity()}${p.letter()}`;
  return `${place} ${p.siteSymmetrySymbol()} ${p.coordinates()[0]}`;
});

rows; // => ['8d 1 x,y', '4c ..m x,x+1/2', '2b 2.mm 1/2,0', '2a 4.. 0,0']
```

## Documentation

- **Guide**: [Getting started](https://github.com/manganite/symcrys_rust/blob/main/docs/getting-started.md)
  and the chapters beside it in
  [`docs/`](https://github.com/manganite/symcrys_rust/tree/main/docs). They are the pages of a
  documentation site that is not published yet; the examples it shows in them are the files of
  [`docs/examples/`](https://github.com/manganite/symcrys_rust/tree/main/docs/examples).
- **Reference**: the doc comments of the declarations, with examples, which an editor shows.
- **Conventions**: [the frames, settings, symbols and tolerances](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md)
  with their print sources.

The library also exists for [Rust and Python](https://github.com/manganite/symcrys_rust), with an
API in the idiom of each language.

## Licence

[MIT](https://github.com/manganite/symcrys_rust/blob/main/LICENSE)

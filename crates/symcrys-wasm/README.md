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

```sh
npm install symcrys
```

The package is an ES module for browsers, bundlers and Node 22.12 or later, where `require` loads it
as well.

The versions up to 0.17 are another library with a different API
([documentation](https://manganite.github.io/symcrys-ts/)); `npm install symcrys@0.17` keeps them.

Vite 8 or later needs no configuration. Vite 6 and 7, a progressive web app, and an application
that renders before the module of about 3.4 MB (1.1 MB gzipped) has loaded:
[The npm package in a web application](https://manganite.github.io/symcrys/getting-started.html#the-npm-package-in-a-web-application).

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

- **Guide**: [the documentation site](https://manganite.github.io/symcrys/), from
  [Getting started](https://manganite.github.io/symcrys/getting-started.html) on.
- **Reference**: [on the site](https://manganite.github.io/symcrys/ts/index.html), and the doc comments of the
  declarations, with examples, which an editor shows.
- **Conventions**: [the frames, settings, symbols and tolerances](https://manganite.github.io/symcrys/conventions.html)
  with their print sources.

The library also exists for [Rust and Python](https://github.com/manganite/symcrys), with an
API in the idiom of each language.

## Licence

[MIT](https://github.com/manganite/symcrys/blob/main/LICENSE)

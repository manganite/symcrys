![symcrys: crystallographic symmetry for Rust, Python and TypeScript](https://raw.githubusercontent.com/manganite/symcrys/main/docs/logo/banner.png)

[![crates.io](https://img.shields.io/crates/v/symcrys)](https://crates.io/crates/symcrys)
[![PyPI](https://img.shields.io/pypi/v/symcrys)](https://pypi.org/project/symcrys/)
[![npm](https://img.shields.io/npm/v/symcrys)](https://www.npmjs.com/package/symcrys)<br>
[![CI](https://github.com/manganite/symcrys/actions/workflows/ci.yml/badge.svg)](https://github.com/manganite/symcrys/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/docs-manganite.github.io%2Fsymcrys-2f7ed0)](https://manganite.github.io/symcrys/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/manganite/symcrys/blob/main/LICENSE)

**symcrys is a library for building applications that work with crystallographic symmetry.** Give it
the symbol of a group, and you get its operations, Wyckoff positions, symmetry elements, crystal
forms and property tensors. The group theory is done for you, and the results come in standard
crystallographic notation. The library is written in Rust and gives the same results in Python and
TypeScript, from the notebook to the browser. Operations in the basis of a lattice are exact,
integer matrices with rational translations.

### [Documentation: manganite.github.io/symcrys](https://manganite.github.io/symcrys/)

## Features

### Groups in the plane and in space

<table>
<tr><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/plane-group.svg" alt="Symmetry elements of p4gm with a flag and its images"></td><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/wyckoff-positions.svg" alt="One point of each Wyckoff position of p6mm with its images"></td><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/crystal-form.svg" alt="The crystal form {321} of m-3m with its 48 faces"></td></tr>
<tr><td><i>p</i>4<i>gm</i>: symmetry elements and a flag<br>with its images, orange where reflected</td><td><i>p</i>6<i>mm</i>: a point of each Wyckoff position</td><td><i>m</i>3̅<i>m</i>: the form {321}, a hexaoctahedron</td></tr>
</table>

- **Groups by their symbols:** the 32 crystal classes and 122 magnetic point groups, the 10 plane
  point groups, 17 plane groups and 7 frieze groups, and the 2 point groups and 2 space groups of
  one dimension, each with its settings, operations, generators and symbols.
- **Wyckoff positions, site symmetry and orbits** of points, directions and faces: letter,
  multiplicity, site symmetry and coordinates, and the distance of a point from each position.
- **Symmetry elements** with their place in the cell: the mirror line `x+1/2,-x` and the glide lines
  of `p4gm` that its symbol does not name.
- **Crystal forms** of the 32 classes with their names, faces and face symmetry.
- **Settings and changes of coordinates**, exact, in fractions: other axes, another origin,
  rhombohedral or hexagonal axes.

### Magnetic groups and property tensors

<table>
<tr><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/stereogram.svg" alt="Stereogram of 4/mmm with the poles of a general direction"></td><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/magnetic-group.svg" alt="Moments of the six Mn atoms around the sixfold axis of YMnO₃, group 6'mm'"></td><td width="33%"><img width="200" src="https://raw.githubusercontent.com/manganite/symcrys/main/docs/readme/tensor.svg" alt="Scheme of the 6 × 6 elastic constants of the class 32"></td></tr>
<tr><td>4/<i>mmm</i>: stereogram with the poles of a general direction</td><td>6′<i>mm</i>′: the moments of Mn in YMnO₃<br>(<i>P</i>6₃′<i>cm</i>′), blue at <i>z</i> = 0, orange at <i>z</i> = <i>c</i>/2</td><td>32 (quartz): the elastic constants <i>c<sub>ij</sub></i>, equal ones<br>in one colour, open with opposite sign,<br>× = (<i>c</i><sub>11</sub> − <i>c</i><sub>12</sub>)/2</td></tr>
</table>

- **Magnetic point groups:** what a magnetic moment becomes under each operation, with time reversal
  or without, and which moments a point may have.
- **Property tensors** up to rank 4, polar and axial, even and odd under time reversal: which
  components vanish, which are independent, and how the others follow. Named properties are the
  piezoelectric, the magnetoelectric and others.
- **Tensors with values:** Voigt's notation in both directions, and rotation into the frame of the
  laboratory.

### Groups of your own

- **From operations to the group:** give Cartesian matrices in any orientation, or operations in the
  basis of a lattice, and symcrys names the point group, in one and two dimensions also the line or
  plane group, with the way to the standard setting.
- **Measured cells and distorted crystals** within a tolerance that you choose; a wrong input is an
  error that says what is wrong, never a silent answer.

Not covered so far: symbols, settings and Wyckoff positions of the space, rod and layer groups and
of magnetic groups with translations. A space group can be given by its operations, which gives its
point group and the site symmetry and orbits of points; it is not identified as one of the 230
types.

Each figure is computed by symcrys itself
([`readme_figures.py`](https://github.com/manganite/symcrys/blob/main/docs/scripts/readme_figures.py)).

## Installation

```sh
cargo add symcrys        # Rust 1.88 or later
pip install symcrys      # Python 3.10 or later, with NumPy
npm install symcrys      # browsers, bundlers and Node 22.12 or later
```

The crate has no required dependencies; its feature `serde` implements `Serialize` and `Deserialize`
for the value types. More on the packages: [Python](crates/symcrys-py/README.md),
[TypeScript](crates/symcrys-wasm/README.md).

## Example

The Wyckoff positions of the plane group `p4gm`, computed from its operations: the multiplicity and
letter of each, its site symmetry and the first of its coordinates, as the International Tables
print them (Vol. A, 2016, p. 187).

In Python:

```pycon
>>> from symcrys.plane_groups import PlaneGroup
>>> setting = PlaneGroup("p4gm").standard_setting()
>>> for p in setting.wyckoff_positions():
...     place = f"{p.multiplicity()}{p.letter()}"
...     print(place, p.site_symmetry_symbol(), p.coordinates()[0])
8d 1 x,y
4c ..m x,x+1/2
2b 2.mm 1/2,0
2a 4.. 0,0
```

In TypeScript:

```ts
import { PlaneGroup } from 'symcrys';

const setting = PlaneGroup.of('p4gm').standardSetting();
const rows = setting.wyckoffPositions().map((p) => {
  const place = `${p.multiplicity()}${p.letter()}`;
  return `${place} ${p.siteSymmetrySymbol()} ${p.coordinates()[0]}`;
});

rows; // => ['8d 1 x,y', '4c ..m x,x+1/2', '2b 2.mm 1/2,0', '2a 4.. 0,0']
```

In Rust:

```rust
use symcrys::plane_groups::PlaneGroup;

fn main() -> Result<(), symcrys::Error> {
    let setting = "p4gm".parse::<PlaneGroup>()?.standard_setting();
    let rows: Vec<String> = setting
        .wyckoff_positions()
        .iter()
        .map(|p| {
            let place = format!("{}{}", p.multiplicity(), p.letter());
            format!("{place} {} {}", p.site_symmetry_symbol(), p.coordinates()[0])
        })
        .collect();
    assert_eq!(
        rows,
        ["8d 1 x,y", "4c ..m x,x+1/2", "2b 2.mm 1/2,0", "2a 4.. 0,0"]
    );
    Ok(())
}
```

## Documentation

- **[Getting started](https://manganite.github.io/symcrys/getting-started.html)** and the guide, with every example in the three
  languages.
- **Reference:** [Rust](https://docs.rs/symcrys), [Python](https://manganite.github.io/symcrys/python/index.html),
  [TypeScript](https://manganite.github.io/symcrys/ts/index.html).
- **[Conventions](https://manganite.github.io/symcrys/conventions.html):** the frames, settings, symbols and tolerances, and
  where symcrys differs from the International Tables.
- **[Changes](CHANGELOG.md)** of each version.

## Citing

The details for a citation are in [`CITATION.cff`](https://github.com/manganite/symcrys/blob/main/CITATION.cff),
which GitHub shows under "Cite this repository". Name the version you used.

## Contributing

Questions, bugs and wishes are welcome as [issues](https://github.com/manganite/symcrys/issues). How
to build and check the crate, the packages and the site:
[`CONTRIBUTING.md`](https://github.com/manganite/symcrys/blob/main/CONTRIBUTING.md).

## Licence

[MIT](LICENSE) © 2026 Thomas Lottermoser

symcrys is developed with the help of [Claude Code](https://claude.com/claude-code) (Anthropic). Its
results are tested against printed tables, above all the International Tables.

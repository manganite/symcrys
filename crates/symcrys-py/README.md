# symcrys

Crystallographic symmetry in Python, following the _International Tables for Crystallography_ (ITC).
A group read from its Hermann–Mauguin symbol has its settings, operations and symbols; from these
the package computes Wyckoff positions, site symmetry and orbits, symmetry elements, crystal forms,
changes of coordinates and the forms of property tensors. Matrices and vectors are NumPy arrays,
exact rational numbers `fractions.Fraction`, and the package ships its type annotations.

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

The package needs Python 3.10 or later and NumPy 2.2.6 or later. It is not yet published: it is
built from a clone of the repository, which needs
[Rust](https://www.rust-lang.org/tools/install) 1.88 or later, and pip fetches the other tools of the
build.

```sh
git clone https://github.com/manganite/symcrys_rust
python -m pip install ./symcrys_rust/crates/symcrys-py
```

`pip install symcrys` installs another package: the versions up to 0.17 on PyPI are the
predecessor of this one and have a different API.

## Example

The Wyckoff positions of the plane group `p4gm`, computed from its operations: the multiplicity and
letter of each, its site symmetry and the first of its coordinates, as ITC prints them (Vol. A,
2016, p. 187).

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

## Documentation

- **Guide**: [Getting started](https://github.com/manganite/symcrys_rust/blob/main/docs/getting-started.md)
  and the chapters beside it in
  [`docs/`](https://github.com/manganite/symcrys_rust/tree/main/docs). They are the pages of a
  documentation site that is not published yet; the examples it shows in them are the files of
  [`docs/examples/`](https://github.com/manganite/symcrys_rust/tree/main/docs/examples).
- **Reference**: the docstrings, with examples, which an editor and `help()` show
  (`help("symcrys.plane_groups")`).
- **Conventions**: [the frames, settings, symbols and tolerances](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md)
  with their print sources.

The library also exists for [Rust and TypeScript](https://github.com/manganite/symcrys_rust), with
an API in the idiom of each language.

## Licence

[MIT](https://github.com/manganite/symcrys_rust/blob/main/LICENSE)

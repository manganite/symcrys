# symcrys

![symcrys: crystallographic symmetry for Rust, Python and TypeScript](logo/banner.svg)

**symcrys is a library for building applications that work with crystallographic symmetry.** Give it
the symbol of a group, and you get its operations, Wyckoff positions, symmetry elements, crystal
forms and property tensors. The group theory is done for you, and the results come in standard
crystallographic notation. Operations in the basis of a lattice are exact, and the results the same
in Rust, Python and TypeScript.

`````{grid} 1 1 3 3
:gutter: 3

````{grid-item-card} Rust
```sh
cargo add symcrys
```
<a href="rust/symcrys/index.html">Rust reference →</a>
````

````{grid-item-card} Python
```sh
pip install symcrys
```
<a href="python/index.html">Python reference →</a>
````

````{grid-item-card} TypeScript
```sh
npm install symcrys
```
<a href="ts/index.html">TypeScript reference →</a>
````

`````

A crystal class is read from its symbol, and its setting answers for its operations: here the site
symmetry of the direction [110] in `m-3m`.

```{example} getting_started
```

## What it gives

`````{grid} 1 2 3 3
:gutter: 3

````{grid-item-card} Symmetry elements
:img-top: readme/plane-group.svg
:img-alt: Symmetry elements of p4gm with a flag and its images

Of `p4gm`, with a flag and its images, orange where reflected. [Groups with translations](groups-with-translations.md)
````

````{grid-item-card} Wyckoff positions
:img-top: readme/wyckoff-positions.svg
:img-alt: One point of each Wyckoff position of p6mm with its images

A point of each position of `p6mm`. [Groups with translations](groups-with-translations.md)
````

````{grid-item-card} Crystal forms
:img-top: readme/crystal-form.svg
:img-alt: The crystal form {321} of m-3m with its 48 faces

The 48 faces of {321} in `m-3m`, a hexaoctahedron. [Point groups](point-groups.md)
````

````{grid-item-card} Point groups
:img-top: readme/stereogram.svg
:img-alt: Stereogram of 4/mmm with the poles of a general direction

The stereogram of `4/mmm` with the poles of a general direction. [Point groups](point-groups.md)
````

````{grid-item-card} Magnetic groups
:img-top: readme/magnetic-group.svg
:img-alt: Moments of the six Mn atoms around the sixfold axis of YMnO₃, group 6'mm'

The moments of Mn in YMnO₃ (P6₃'cm') under `6'mm'`, blue at z = 0, orange at z = c/2. [Magnetic point groups](magnetic-point-groups.md)
````

````{grid-item-card} Property tensors
:img-top: readme/tensor.svg
:img-alt: Scheme of the 6 × 6 elastic constants of the class 32

The elastic constants of quartz, equal ones in one colour, open with opposite sign, × = (c₁₁ − c₁₂)/2. [Property tensors](tensors.md)
````

`````

- **Groups by their symbols:** the 32 crystal classes and 122 magnetic point groups, the 10 plane
  point groups, 17 plane groups and 7 frieze groups, and the 2 point groups and 2 space groups of one
  dimension, each with its settings, operations and symbols.
- **What follows from them:** Wyckoff positions, site symmetry and orbits, symmetry elements, crystal
  forms, changes of coordinates, and the forms of property tensors.
- **Groups of your own,** given by their operations: their point group identified, and in one and two
  dimensions the line or plane group, with the change of coordinates from the standard setting.

New here? Begin with [Getting started](getting-started.md). The [conventions](conventions.md) tell
which standard symcrys follows, what holds in it, and where it differs from the standard or goes
further.

```{toctree}
:caption: Guide
:hidden:

getting-started
families
settings
operations
lattices
point-groups
groups-with-translations
magnetic-point-groups
tensors
own-groups
numbers
```

```{toctree}
:caption: Background
:hidden:

conventions
```

```{toctree}
:caption: API reference
:hidden:

Overview <reference/index>
Rust <https://manganite.github.io/symcrys/rust/symcrys/index.html>
Python <https://manganite.github.io/symcrys/python/index.html>
TypeScript <https://manganite.github.io/symcrys/ts/index.html>
```

# symcrys

**Crystallographic symmetry following the _International Tables for Crystallography_,** exact, and
the same in Rust, Python and TypeScript.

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

- **Groups by their symbols:** the 32 crystal classes and 122 magnetic point groups, the 10 plane
  point groups, 17 plane groups and 7 frieze groups, and the 2 point groups and 2 space groups of one
  dimension, each with its settings, operations and symbols.
- **What follows from them:** Wyckoff positions, site symmetry and orbits, symmetry elements, crystal
  forms, changes of coordinates, and the forms of property tensors.
- **Groups of your own,** given by their operations: their point group identified, and in one and two
  dimensions the line or plane group, with the change of coordinates from the standard setting.

New here? Begin with [Getting started](getting-started.md). The [conventions](conventions.md) state
each convention with its printed source, and say where the literature gives no rule and the rule is
one of symcrys.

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

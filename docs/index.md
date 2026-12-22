# symcrys

Crystallographic symmetry following the _International Tables for Crystallography_, on one exact
core in Rust, with an API for each of Rust, Python and TypeScript: the 32 crystal classes and the
122 magnetic point groups, the 10 plane point groups and the 17 plane groups, the 7 frieze groups,
and the 2 point groups and 2 space groups of one dimension. Each group has its settings,
operations and symbols; symcrys computes Wyckoff positions, site symmetry and orbits, symmetry
elements, crystal forms, changes of coordinates and the forms of property tensors.

The guide is written once for the three languages: each example shows the same program in Rust,
Python and TypeScript, in tabs, with what it printed when this site was built. The reference of
each language is made by the native tool of that language.

```{toctree}
:maxdepth: 2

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
conventions
reference/index
```

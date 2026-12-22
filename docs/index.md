# symcrys

Crystallographic symmetry following the _International Tables for Crystallography_, on one exact
core in Rust, with an API for each of Rust, Python and TypeScript: the 32 crystal classes and the
122 magnetic point groups, the 10 plane point groups and the 17 plane groups, the 7 frieze groups,
and the 2 point groups and 2 space groups of one dimension. Each group has its settings,
operations and symbols; symcrys computes Wyckoff positions, site symmetry and orbits, symmetry
elements, crystal forms, changes of coordinates and the forms of property tensors.

symcrys follows the standards of the literature. For the groups with their symbols, settings and
tables that is the _International Tables for Crystallography_ (ITC): Volume A (ITA) in its 6th
edition (2016), with the space-group tables of the 5th (2006); Volume E (2010) for the frieze
groups; and Volume D (2013) for the magnetic point groups and the property tensors. The groups of
one dimension, for which ITC refers to other tables, follow D. B. Litvin, _Magnetic Space Groups_
(2007). Magnetic groups with translations are not in the catalogue; where the guide takes one as an
example, it is given by its operations. The page [Conventions](conventions.md) states each
convention with its printed source, and says where the literature gives no rule and the rule is one
of symcrys. The chapters explain in their own words what symcrys computes; those that rest on the
literature name it at their end, under "Sources".

The guide is written once for the three languages: each example shows the same program in Rust,
Python and TypeScript, in tabs, with what it printed when this site was built. The reference of each
language is made by the native tool of that language.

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

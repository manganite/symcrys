# Families and keys

symcrys orders its groups as the _International Tables for Crystallography_ (ITC) do: by family.
Each family has a key type, whose values name its groups, one value per type of group; the key
of a group gives its settings (the [next chapter](settings.md)) and the properties that its
operations decide.

## Families

A family is given by three things: the dimension N of the space, the rank r of its lattice of
translations, 0 ≤ r ≤ N, and whether its operations carry time reversal. A group of the family is
a group of operations (W, w) of N-dimensional space, its translation parts w taken modulo a lattice
of rank r. The [point groups](point-groups.md) are the groups with r = 0, the space groups those
with r = N, and the subperiodic groups lie between them: the frieze groups of the plane, the rod and
the layer groups of space.

| N \ r | 0                                        | 1                              | 2                             | 3                |
| ----- | ---------------------------------------- | ------------------------------ | ----------------------------- | ---------------- |
| 1     | 2 point groups, `LinePointGroup`         | 2 line groups, `LineGroup`     |                               |                  |
| 2     | 10 plane point groups, `PlanePointGroup` | 7 frieze groups, `FriezeGroup` | 17 plane groups, `PlaneGroup` |                  |
| 3     | 32 crystal classes, `CrystalClass`       | 75 rod groups                  | 80 layer groups               | 230 space groups |

A family named with a key type in the table is a family of symcrys; the key type has the same name
in Rust, Python and TypeScript. The line groups are the space groups of one dimension; the numbers
count the types of groups.

Beside each family stands its magnetic family. The magnetic groups of a group F are F itself, the
grey group F1′, which holds time reversal 1′ as an operation of its own, and the black-and-white
groups, in which time reversal is combined with the operations of F outside a subgroup of index 2.
symcrys has the 122 types of magnetic point groups of three dimensions, `MagneticPointGroup`: 32
white groups, the crystal classes, 32 grey groups and 58 black-and-white groups. The black-and-white
groups alone are the values of `BlackWhitePointGroup`, a key type of their own that turns into a
magnetic point group. [Magnetic point groups](magnetic-point-groups.md) shows them.

## Keys

A key is read from the Hermann–Mauguin symbol of its group and written as the short symbol of the
group (`m-3m`, `p2mg`, `4/m'm'm'`), an overbar written `-` before its digit and a prime `'`; a
trigonal crystal class is written without the `1` that fixes an orientation (`32`, `-3m`). For a
point group, the key gives its order; for a group with translations, which has infinitely many
operations, the number of the group in the tables of its family.

```{example} family_keys
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A key type is an enumeration in the module of its family, `symcrys::crystal_classes::CrystalClass`
and so on. A key is read by `str::parse` (`"m-3m".parse::<CrystalClass>()`) and written by
`Display`. Its variants are named after the short symbols: an overbar is `Bar`, `/` is `Over`, a
prime is `P`, and a name that would begin with a digit begins with `_` (`CrystalClass::MBar3M`,
`CrystalClass::_4OverMmm`). The variants of `MagneticPointGroup` carry what the group is made of:
`White` and `Grey` a crystal class, `BlackWhite` a `BlackWhitePointGroup`.
````

````{tab-item} Python
:sync: python

A key type is an `enum.Enum` in the module of its family, `symcrys.crystal_classes.CrystalClass`
and so on, whose values are the short symbols. A key is made from any symbol that symcrys reads,
`CrystalClass("m-3m")`, and `str()` writes its symbol. The members are named after the short
symbols: an overbar is `Bar`, `/` is `Over`, a prime is `P`, and a digit that begins the name is
written as an English word (`CrystalClass.MBar3M`, `CrystalClass.FourOverMmm`,
`MagneticPointGroup.Three21P` for `321'`).
`MagneticPointGroup.white(crystal_class)`, `grey(crystal_class)` and `black_white(group)` make a
magnetic point group of its parts, and its attribute `kind` tells them apart.
````

````{tab-item} TypeScript
:sync: typescript

A key type is a class exported by `symcrys` whose values are singletons, compared with `===`.
`CrystalClass.of('m-3m')` gives the key of any symbol that symcrys reads, and `toString()` writes
its symbol, typed as the union of the symbols of the family (`CrystalClassSymbol`).
`MagneticPointGroup.white(crystalClass)`, `grey(crystalClass)` and `blackWhite(group)` make a
magnetic point group of its parts, and its property `kind` tells them apart.
````
`````

### Reading a symbol

A symbol is read in the spellings of printed tables and of typesetting: the short or the full
symbol, with or without spaces; a cubic symbol without the overbar on its 3 (`m3m`); the overbar
also as a minus sign, as a combining overline after its digit, or in LaTeX (`\bar{3}`); the prime
also as `′` or `’`; and, for a crystal class or a magnetic point group, the Schoenflies symbol of
the group. Some names in common use that are not those of ITC are read as well: older short symbols
of the plane groups (`pmg` for `p2mg`) and `p2` for the frieze group `p211`; the symbol written is
always that of ITC. A key holds no orientation: `31m` reads as the crystal class `3m`, whose
standard setting is `3m1`; read as a setting, a symbol keeps its orientation ([Settings, "A symbol
that tells an orientation"](settings.md#a-symbol-that-tells-an-orientation)). The reading never
changes the group that a symbol names: a text that names no group of the family is
[refused](numbers.md#errors), and no symbol of the catalogue names two groups of one family. The
spellings that are read are listed in the complete conventions of the crate,
["Symbols"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#symbols).

```{example} reading_keys
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A text of no group is `Err(Error::Parse { input, expected, .. })`.
````

````{tab-item} Python
:sync: python

A text of no group raises `ParseError`, a `SymcrysError` and so a `ValueError`; its attributes
are the fields of the error (`input`, `expected`).
````

````{tab-item} TypeScript
:sync: typescript

A text of no group throws a `SymcrysError`, a `RangeError`, of the kind `'Parse'`; `data` holds
the fields of the error (`input`, `expected`).
````
`````

### The family decides how a symbol is read

A key carries its family, and a symbol names a group only with its family. On the line, the
reflection is the inversion, so that `-1` read as a point group of the line is `m`; read as a
crystal class, it is `-1`. A crystal class read as a magnetic point group is its white group, and a
crystal without magnetic order has the grey group (`321'` for `32`). The frieze groups and the line
groups share the symbol `p1`, which names a group of each family.

```{example} key_in_family
```

## What a key tells

The keys of a family come in the order of the tables of ITC, those of the magnetic point groups in
an order of the crate, white, grey, then black-and-white (the complete conventions,
["Keys"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#keys)), and a
key knows its position in that order. Of a point group, the key gives its order and what its
operations decide: whether it holds the inversion (centrosymmetric), whether a direction is fixed by
every operation (polar), whether every operation is a rotation (enantiomorphic), and its Laue class,
the group of its operations together with their products with the inversion; of a crystal class and
a magnetic point group also the Schoenflies symbol. A magnetic point group is centrosymmetric where
it holds the inversion without time reversal (`-1'` and `m'm'm'` are not), and is polar,
enantiomorphic and of a Laue class as its crystal class is. Of a group with translations, the key
gives its number. Of the 32 crystal classes, 10 are polar (pyroelectric), 11 enantiomorphic and 11
centrosymmetric. The centrosymmetric ones are the 11 Laue classes: each is its own Laue class.

```{example} key_properties
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The keys of a family in their order are `CatalogueKey::ALL` (`CrystalClass::ALL`, with the trait
`symcrys::CatalogueKey` in scope), the position of a key `ordinal()`. The order of a point group
is `order()`, the number of a group with translations `number()`; the properties of a point group
are the methods `is_centrosymmetric()`, `is_polar()`, `is_enantiomorphic()`, `laue_class()` and,
for a crystal class or a magnetic point group, `schoenflies_symbol()`.
````

````{tab-item} Python
:sync: python

The keys of a family in their order are the iteration of its class, `list(CrystalClass)`, the
position of a key `ordinal()`. The order of a point group is `order()`, the number of a group
with translations `number()`; the properties of a point group are the methods
`is_centrosymmetric()`, `is_polar()`, `is_enantiomorphic()`, `laue_class()` and, for a crystal
class or a magnetic point group, `schoenflies_symbol()`.
````

````{tab-item} TypeScript
:sync: typescript

The keys of a family in their order are `CrystalClass.ALL`, the position of a key `ordinal()`. The
order of a point group is `order()`, the number of a group with translations `number()`; the
properties of a point group are the methods `isCentrosymmetric()`, `isPolar()`,
`isEnantiomorphic()`, `laueClass()` and, for a crystal class or a magnetic point group,
`schoenfliesSymbol()`.
````
`````

The key types in the reference of each language:

| Family                       | Rust                                                                                                   | Python                                                          | TypeScript                                                                |
| ---------------------------- | ------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Point groups of the line     | <a href="rust/symcrys/line_point_groups/enum.LinePointGroup.html">`LinePointGroup`</a>                 | {py:class}`~symcrys.line_point_groups.LinePointGroup`           | <a href="ts/classes/LinePointGroup.html">`LinePointGroup`</a>             |
| Line groups                  | <a href="rust/symcrys/line_groups/enum.LineGroup.html">`LineGroup`</a>                                 | {py:class}`~symcrys.line_groups.LineGroup`                      | <a href="ts/classes/LineGroup.html">`LineGroup`</a>                       |
| Plane point groups           | <a href="rust/symcrys/plane_point_groups/enum.PlanePointGroup.html">`PlanePointGroup`</a>              | {py:class}`~symcrys.plane_point_groups.PlanePointGroup`         | <a href="ts/classes/PlanePointGroup.html">`PlanePointGroup`</a>           |
| Frieze groups                | <a href="rust/symcrys/frieze_groups/enum.FriezeGroup.html">`FriezeGroup`</a>                           | {py:class}`~symcrys.frieze_groups.FriezeGroup`                  | <a href="ts/classes/FriezeGroup.html">`FriezeGroup`</a>                   |
| Plane groups                 | <a href="rust/symcrys/plane_groups/enum.PlaneGroup.html">`PlaneGroup`</a>                              | {py:class}`~symcrys.plane_groups.PlaneGroup`                    | <a href="ts/classes/PlaneGroup.html">`PlaneGroup`</a>                     |
| Crystal classes              | <a href="rust/symcrys/crystal_classes/enum.CrystalClass.html">`CrystalClass`</a>                       | {py:class}`~symcrys.crystal_classes.CrystalClass`               | <a href="ts/classes/CrystalClass.html">`CrystalClass`</a>                 |
| Magnetic point groups        | <a href="rust/symcrys/magnetic_point_groups/enum.MagneticPointGroup.html">`MagneticPointGroup`</a>     | {py:class}`~symcrys.magnetic_point_groups.MagneticPointGroup`   | <a href="ts/classes/MagneticPointGroup.html">`MagneticPointGroup`</a>     |
| Black-and-white point groups | <a href="rust/symcrys/magnetic_point_groups/enum.BlackWhitePointGroup.html">`BlackWhitePointGroup`</a> | {py:class}`~symcrys.magnetic_point_groups.BlackWhitePointGroup` | <a href="ts/classes/BlackWhitePointGroup.html">`BlackWhitePointGroup`</a> |

## Sources

- **The families and the numbers of their types:** ITA 2016 § 1.3.1 (p. 22) and Table 3.6.2.1
  (p. 853); ITC Vol. E § 1.2.1 (pp. 5–6).
- **The polar, enantiomorphic and Laue classes:** ITA 2016 Table 3.2.2.1 (p. 738).
- **Each family:** the complete conventions,
  ["Sources"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#sources)
  and ["Keys"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#keys); for
  the positions and the crystal forms of the point groups ["Wyckoff
  positions"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#wyckoff-positions)
  and ["Crystal
  forms"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#crystal-forms).
  The module of the family in the reference of the crate lists its items: <a
  href="rust/symcrys/crystal_classes/index.html">crystal classes</a>, <a
  href="rust/symcrys/magnetic_point_groups/index.html">magnetic point groups</a>, <a
  href="rust/symcrys/plane_point_groups/index.html">plane point groups</a>, <a
  href="rust/symcrys/plane_groups/index.html">plane groups</a>, <a
  href="rust/symcrys/frieze_groups/index.html">frieze groups</a>, <a
  href="rust/symcrys/line_point_groups/index.html">point groups of the line</a> and <a
  href="rust/symcrys/line_groups/index.html">line groups</a>.

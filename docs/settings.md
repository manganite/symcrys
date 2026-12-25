# Settings

A setting is the description of a group in a coordinate system, a basis and an origin: the
operations of the group in that basis. A key names a group; its settings place it in coordinates,
and every question about operations, positions, directions or faces is asked of a setting. The
settings of a group are those that ITC prints and those that the conventions of the crate derive
from them, numbered from 1; setting 1 is the ITC standard setting. Another cell of the same lattice
is no setting of its own but a [change of coordinates](operations.md#changes-of-coordinates). Which
settings each group has, how the further ones are derived, and their order, are stated in the
complete conventions,
["Settings"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#settings).

## The settings of a group

A setting has its number, its short and its full Hermann–Mauguin symbol, and knows whether it is the
standard setting. The positions of the full symbol, separated by spaces, follow the symmetry
directions of the coordinate system of the setting; how the symbols are written is stated in the
complete conventions,
["Symbols"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#symbols),
"Full symbols" and "Short symbols". Several settings of a group can share one short symbol: those of
a monoclinic class, those of `3` and `-3`, and the standard setting and the setting with
rhombohedral axes of a trigonal grey or black-and-white group (`32'`; [Magnetic point groups, "The
settings of a black-and-white
group"](magnetic-point-groups.md#the-settings-of-a-black-and-white-group)). So the settings of a
crystal class or of a magnetic point group also tell their axes: the unique axis of a monoclinic
setting, and the axes, hexagonal or rhombohedral, of a trigonal or hexagonal one. The settings of a
hexagonal group all have hexagonal axes; the settings of the other groups have neither.

```{example} settings_of_a_group
```

### The positions of a symbol

The positions of a symbol are the sets of symmetry directions of the [coordinate system of the
setting](lattices.md#the-conventional-coordinate-system-of-a-setting), counted from 1. With
hexagonal axes they are c, the set ⟨100⟩ and the set ⟨1-10⟩, so that the twofold axes of `321` lie
along the second set and those of `312` along the third. A setting of a point group gives each
position with the entry of the symbol along it and, for each direction of the set, the elements
along it: in every dimension the direction and whether a mirror is normal to it, in space also the
highest rotation and the highest rotoinversion about it. The entry is that of the symbol along every
set, the `1`s that fix an orientation included (the plane point group `m` has `m` along [10] and `1`
along [01]), and the parts of the full symbol that are no position, the rotation point of a plane
symbol and the `1'` of a grey group, have none; the reference of the crate states this at
<a href="rust/symcrys/struct.SymbolPosition.html">the positions of a symbol</a>.

```{example} symbol_positions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`symbol_positions()` of a setting of a point group gives a slice of `SymbolPosition`, whose fields
are `position`, counted from 1, `symbol`, an `Option` that is `None` where the symbol leaves the
position out (positions 2 and 3 of `4`), and `directions`, each a `DirectionElements` with
`direction()`, `has_mirror()` and, in space, `rotation()` and `rotoinversion()`.
````

````{tab-item} Python
:sync: python

`symbol_positions()` of a setting of a point group gives a list of
{py:class}`~symcrys.SymbolPosition`, whose attributes are `position`, counted from 1, `symbol`,
`None` where the symbol leaves the position out (positions 2 and 3 of `4`), and `directions`, each
a {py:class}`~symcrys.DirectionElements` with `direction()`, `has_mirror()`, `rotation()` and
`rotoinversion()`; the last two exist in space only and raise `ValueError` in the plane and on the
line.
````

````{tab-item} TypeScript
:sync: typescript

`symbolPositions()` of a setting of a point group gives an array of `SymbolPosition`, whose
properties are `position`, counted from 1, `symbol`, `undefined` where the symbol leaves the
position out (positions 2 and 3 of `4`), and `directions`, each a `DirectionElements` with
`direction()`, `hasMirror()`, `rotation()` and `rotoinversion()`; the last two exist in space only
and throw a `RangeError` in the plane and on the line.
````
`````

## Selecting a setting

A setting is selected as the standard setting, by its number, or by a query. The query names the
setting by a symbol, the key or its short or full symbol, and for a crystal class or a magnetic
point group it may ask for the axes or the unique axis. A symbol that several settings share
selects the standard setting, unless the query asks for the axes of another: `32` names both the
standard setting `321` and the setting with rhombohedral axes, and selects the second only with
rhombohedral axes in the query. The reference of the crate states the rule in full, at
<a href="rust/symcrys/struct.SettingQuery.html">the query of a setting</a>.

```{example} selecting_a_setting
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The methods of a key: `settings()`, `standard_setting()`, `setting(number)` and
`setting_with(query)`. The query is a `SettingQuery`, built by `SettingQuery::new()` and its methods
`symbol(…)`, `axes(…)` and `unique_axis(…)`; the methods `axes` and `unique_axis` exist only for
the queries of the crystal classes and the magnetic point groups, so that a criterion the family
does not know does not compile. A setting answers `number()`, `is_standard()`, `key()`,
`symbol()`, `full_symbol()`, and for those two families `axes()` and `unique_axis()`, each an
`Option`.
````

````{tab-item} Python
:sync: python

The methods of a key: `settings()`, `standard_setting()`, `setting(number)` and
`setting_with(*, symbol=None, axes=None, unique_axis=None)`, whose keywords are the criteria of the
family: `axes` and `unique_axis` exist for the crystal classes and the magnetic point groups only.
A setting, a {py:class}`~symcrys.Setting`, answers `number()`, `is_standard()`, `key()`,
`symbol()`, `full_symbol()`, and for those two families `axes()` and `unique_axis()`, each `None`
where the setting has none.
````

````{tab-item} TypeScript
:sync: typescript

The methods of a key: `settings()`, `standardSetting()`, `setting(number)` and
`settingWith({ symbol, axes, uniqueAxis })`, whose options are the criteria of the family: `axes`
and `uniqueAxis` exist for the crystal classes and the magnetic point groups only. A setting
answers `number()`, `isStandard()`, `key()`, `symbol()`, `fullSymbol()`, and for those two
families `axes()` and `uniqueAxis()`, each `undefined` where the setting has none. A setting is a
value: two settings compare with `equals()`.
````
`````

### A symbol that tells an orientation

A key names a group without its orientation. The symbol `31m` read as a crystal class is `3m`, and
the standard setting of that class is `3m1`. A symbol that is to keep its orientation is read as a
setting, or given to the query. The two settings differ in every result that depends on the axes: in
`3m1` a mirror plane is normal to a, and so to x; in `31m` one contains a and is normal to y. The
piezoelectric tensor has four independent components in either, with d_xxy in `3m1` where `31m` has
d_xxx. The same holds for `312`, `-31m`, `-4m2`, `-62m`, `2mm` and `m2m`, which are read as the
classes `32`, `-3m`, `-42m`, `-6m2` and `mm2`, and for the monoclinic symbols that tell another
unique axis than b: `112` and `211` are read as `2`, whose standard setting is `121`, and those of
`m` and `2/m` alike.

```{example} symbol_with_orientation
```

## The text of a setting

A setting is written as its full symbol, followed after a comma by a qualifier exactly where the
full symbol alone names another setting: `3 2, rhombohedral axes`, since `3 2` read alone is the
standard setting `3 2 1`; `-3 2/m` needs none, as no other setting of `-3m` has that full symbol.
The qualifiers are `hexagonal axes` and `rhombohedral axes`, `unique axis a`, `unique axis b` and
`unique axis c`. A text is the key, the short or the full symbol of a setting in the Hermann–Mauguin
[spellings that a key is read in](families.md#reading-a-symbol) (the overbar and the prime as
printed tables and typesetting write them, `m3m`, names in common use such as `pmg` for the plane
group `p2mg`), with or without spaces, and its qualifier in any case and with any white space. A
Schoenflies symbol names a group but none of its settings, and is refused as the text of a setting.
Every setting is read back from its text as the same setting.

```{example} setting_text
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`Setting<K>` is written by `Display` and read by `str::parse`, with the family as its type:
`"3 2, rhombohedral axes".parse::<Setting<CrystalClass>>()`. With the feature `serde`, a setting
is written as its key and number, `{"key": "32", "setting": 3}`.
````

````{tab-item} Python
:sync: python

`str(setting)` writes the text; `Setting(CrystalClass, text)` reads it in the family given as the
first argument. Settings compare with `==` and can be keys of a `dict`.
````

````{tab-item} TypeScript
:sync: typescript

`String(setting)` or `setting.toString()` writes the text; `Setting.parse(CrystalClass, text)`
reads it in the family given as the first argument. `toJSON()` writes the text as well, and
`Setting.fromJSON(CrystalClass, json)` reads it back.
````
`````

## The change from the standard setting

The [change of coordinates](operations.md#changes-of-coordinates) of a setting from the standard
setting is a pair (P, p) of exact fractions: the columns of P are the basis vectors of the setting
in the basis of the standard setting, (a′, b′, c′) = (a, b, c)·P, and p is its origin in the
coordinates of the standard setting. The operations of the standard setting, changed by it, are the
operations of the setting; the change of the standard setting is the identity. In the example, `312`
has the basis of the triple hexagonal cell H₁ of the standard setting `321`, a′ = a − b, b′ = a +
2b, c′ = c, and the setting with rhombohedral axes the basis of the primitive rhombohedral cell of
the obverse triple hexagonal cell R₁, a′ = (2a + b + c)/3, b′ = (−a + b + c)/3, c′ = (−a − 2b +
c)/3. The changes of every setting are stated in the complete conventions,
["Settings"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#settings).

```{example} setting_change
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`change_from_standard()` gives a `&CoordinateChange<N>`, whose `linear_part()` is P as a
`Matrix<Rational, N>` and `origin_shift()` p as a `Vector<Rational, N>`; `PointOp::transformed`
changes an operation by it.
````

````{tab-item} Python
:sync: python

`change_from_standard()` gives a {py:class}`~symcrys.CoordinateChange`, whose `linear_part()` is P
and `origin_shift()` p, NumPy arrays of `Fraction`; `transformed(change)` of an operation changes
it.
````

````{tab-item} TypeScript
:sync: typescript

`changeFromStandard()` gives a `CoordinateChange`, whose `linearPart()` is P, an array of its rows,
and `originShift()` p, each entry a `Rational`; `transformed(change)` of an operation changes it.
````
`````

## When no setting is selected

A number of no setting, a criterion that does not apply to the group (axes of a cubic class, a
unique axis of a class that is not monoclinic) and a symbol of none of its settings are refused,
each with an [error](numbers.md#errors) that says what is wrong.

```{example} setting_refusals
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The variants of `symcrys::Error`: `UnknownSetting { number, count, .. }` for a number,
`InvalidInput { reason, .. }` for a criterion and `Parse { input, expected, .. }` for a symbol. The
number is a `usize`, which holds no negative number.
````

````{tab-item} Python
:sync: python

`UnknownSettingError` for a number, `InvalidInputError` for a criterion and `ParseError` for a
symbol, each a `SymcrysError` and a `ValueError`, with the fields of the error as attributes. A
negative number is a `ValueError` of the package, and a number that is no `int` a `TypeError`.
````

````{tab-item} TypeScript
:sync: typescript

A `SymcrysError` of the kind `'UnknownSetting'` for a number, `'InvalidInput'` for a criterion and
`'Parse'` for a symbol, with the fields of the error in `data`. A negative number is a
`RangeError` of the package, and a number that is no integer a `TypeError`.
````
`````

The setting in the reference of each language:
<a href="rust/symcrys/struct.Setting.html">`Setting`</a> (Rust),
{py:class}`~symcrys.Setting` (Python),
<a href="ts/classes/Setting.html">`Setting`</a> (TypeScript).

## Sources

- **Settings and the changes between them:** ITA 2016 § 1.5.1 (p. 75), Tables 1.5.1.1 (pp. 77–80)
  and 1.5.4.4 (pp. 97–98).
- **The settings of the groups:** ITA 2016 Table 3.2.3.2 (pp. 745–769) for the crystal classes; ITC
  Vol. D Table 1.5.2.3 (pp. 111–112) for the black-and-white groups.
- **The symmetry directions of a symbol:** ITA 2016 Table 2.1.3.1 (p. 151).

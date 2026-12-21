# Settings

A setting is a description of a group in a coordinate system, a basis and an origin: the operations
of the group in that basis. A key names a group; its settings place it in coordinates, and every
question about operations, positions, directions or faces is asked of a setting. The settings of a
group are those that ITC prints, numbered from 1; setting 1 is the ITC standard setting. Each
setting has one origin, the one ITC prints, so that a setting differs from another of its group by
its basis. Another cell of the same lattice is no setting of its own but a change of coordinates.

| Groups                                                 | Settings, in their order                                        |
| ------------------------------------------------------ | --------------------------------------------------------------- |
| crystal classes `2`, `m`, `2/m`                        | unique axis b, c, a                                             |
| `mm2`                                                  | `mm2`, `2mm`, `m2m`                                             |
| `-42m`; `-6m2`                                         | `-42m`, `-4m2`; `-6m2`, `-62m`                                  |
| `3`, `-3`                                              | hexagonal axes, rhombohedral axes                               |
| `32`, `3m`, `-3m`                                      | `321`, `312` (`3m1`, `31m`; `-3m1`, `-31m`), rhombohedral axes |
| every other crystal class                              | one                                                             |
| white and grey magnetic point groups                   | those of their crystal class                                    |
| black-and-white magnetic point groups                  | the standard setting and its distinct images in other orientations |
| plane point group `3m`                                 | `3m1`, `31m`                                                    |
| plane point group `m`                                  | `m`, `11m`                                                      |
| every other plane point group, the groups with translations, the point groups of the line | one |

The tables of the crystal classes print the settings with unique axis b and c, `mm2`, and the
others in the table above but `2mm`, `m2m` and unique axis a, which are the printed settings in the
other orientations of the axes that ITA tabulates. `11m`, the setting of `m` with the reflection
x, −y, is the point group of the frieze group `p11m` of ITC Vol. E. Which settings a group has,
their order, and the settings of the black-and-white groups are stated in the conventions of the
crate,
[`docs/conventions.md`, "Settings"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#settings).

## The settings of a group

A setting has its number, its short and its full Hermann–Mauguin symbol, and knows whether it is
the standard setting. The full symbol has one position per set of symmetry directions of the
coordinate system of the setting, separated by spaces: a monoclinic one reads along a, b and c
(`1 2/m 1` with unique axis b), a trigonal one with hexagonal axes along c, ⟨100⟩ and ⟨1-10⟩
(`-3 2/m 1`). The short symbol of a monoclinic class is the same in each of its settings, so that
the settings of a crystal class or of a magnetic point group also tell their axes: the unique axis
of a monoclinic setting, and the axes, hexagonal or rhombohedral, of a trigonal or hexagonal one.
The settings of a hexagonal group all have hexagonal axes; the settings of the other groups have
neither.

```{example} settings_of_a_group
```

## Selecting a setting

A setting is selected as the standard setting, by its number, or by a query: a symbol of the
setting (the key, the short or the full symbol), and for a crystal class or a magnetic point group
its axes or unique axis. Of the settings that the symbol names, every setting where the query has
no symbol, the query selects the one with the axes and the unique axis it asks for, or the standard
setting where several have them. A symbol that several settings share therefore names the standard
setting: `32` is the symbol of the standard setting `321` and of the setting with rhombohedral axes,
and selects the first, unless the query asks for rhombohedral axes.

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

## The text of a setting

A setting is written as its full symbol, followed after a comma by a qualifier exactly where the
full symbol alone names another setting: `3 2, rhombohedral axes`, since `3 2` read alone is the
standard setting `3 2 1`; `-3 2/m` needs none, as no other setting of `-3m` has that full symbol.
The qualifiers are those of the headings of ITA, `hexagonal axes`, `rhombohedral axes`,
`unique axis b` and `unique axis c`, and `unique axis a` alike. A text is read in every spelling
of its symbol that a key is read in, its qualifier in any case and with any white space, and every
setting is read back from its text as the same setting.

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

A setting is the standard setting in another coordinate system. Its change of coordinates from the
standard setting is a pair (P, p) of exact fractions: the columns of P are the basis vectors of the
setting in the basis of the standard setting, (a′, b′, c′) = (a, b, c)·P, and p is its origin in
the coordinates of the standard setting. The operations of the standard setting, changed by it, are
the operations of the setting. The change of the standard setting is the identity; those of the
other settings of a crystal class are changes that ITA prints between the cells of a lattice: `312`
takes the triple hexagonal cell H₁, a′ = a − b, b′ = a + 2b, c′ = c, and the setting with
rhombohedral axes the primitive rhombohedral cell of the obverse triple hexagonal cell,
a′ = (2a + b + c)/3, b′ = (−a + b + c)/3, c′ = (−a − 2b + c)/3. The rows of print behind each
change are cited in the reference of the crate,
<a href="rust/symcrys/struct.Setting.html#method.change_from_standard">`Setting::change_from_standard`</a>.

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
each with an error that says what is wrong. So is a symbol that names several settings none of
which is the standard setting.

```{example} setting_refusals
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The variants of `symcrys::Error`: `UnknownSetting { number, count, .. }` for a number,
`InvalidInput { reason, .. }` for a criterion, `Parse { input, expected, .. }` for a symbol and
`Ambiguous { input, candidates, .. }` for a symbol of several settings.
````

````{tab-item} Python
:sync: python

`UnknownSettingError` for a number, `InvalidInputError` for a criterion, `ParseError` for a symbol
and `AmbiguousError` for a symbol of several settings, each a `SymcrysError` and a `ValueError`,
with the fields of the error as attributes. A number that is no `int` is a `TypeError`.
````

````{tab-item} TypeScript
:sync: typescript

A `SymcrysError` of the kind `'UnknownSetting'` for a number, `'InvalidInput'` for a criterion,
`'Parse'` for a symbol and `'Ambiguous'` for a symbol of several settings, with the fields of the
error in `data`. A number that is no integer is a `TypeError`.
````
`````

The setting in the reference of each language:
<a href="rust/symcrys/struct.Setting.html">`Setting`</a> (Rust),
{py:class}`~symcrys.Setting` (Python),
<a href="ts/classes/Setting.html">`Setting`</a> (TypeScript).

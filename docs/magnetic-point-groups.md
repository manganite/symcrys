# Magnetic point groups

A magnetic point group holds operations that may be combined with time reversal, the operation that
reverses every magnetic moment. symcrys has the 122 magnetic point groups of three dimensions as the
keys of one family ([Families and keys](families.md)): the white, the grey and the black-and-white
groups. Their settings answer the questions of a point group ([Point groups](point-groups.md)), but
for the crystal forms, with the time reversal of each operation; what is new is the magnetic moment:
how an operation carries it, and which moments a point may have.

The examples follow the crystal class -3m, that of the space group R3̄c of the corundum-type oxides
α-Fe₂O₃ and Cr₂O₃. In the paramagnetic state such a crystal has the grey group `-3m1'`. Collinear
magnetic moments along c in an unchanged unit cell have four arrangements, one for each of the other
magnetic groups of the class: the white group `-3m` and the black-and-white groups `-3m'`, `-3'm'`
and `-3'm` (ITC Vol. D Table 1.5.3.4, p. 120). Antiferromagnetic Cr₂O₃ has the group `-3'm'`
(Table 1.5.8.2, p. 141).

## The magnetic groups of a crystal class

The white, the grey and the black-and-white groups of a crystal class are defined in [Families and
keys, "Families"](families.md#families). A black-and-white group is given by the subgroup of index 2
whose operations are not combined with time reversal, and two subgroups that a change of basis
carries onto each other give the same group. The class -3m has three subgroups of index 2, `-3`,
`32` and `3m`, none of them equivalent to another, and so five magnetic groups; the class mm2 has
three as well, `2` and the two equivalent groups `m`, and so four magnetic groups. The
black-and-white groups alone are also the keys of a type of their own, which converts into the
magnetic point group and back.

A magnetic point group has a Schoenflies symbol and a Shubnikov symbol as well. The Schoenflies
symbol of a black-and-white group names the class of the operations without time reversal in
parentheses; the Shubnikov symbol underlines an element combined with time reversal, and its `6̅` is
the rotoreflection axis that the Hermann–Mauguin symbol writes as the rotoinversion axis 3̄. How a
grey group is written, for which the literature has no uniform form, is stated at
<a href="rust/symcrys/magnetic_point_groups/enum.MagneticPointGroup.html#method.shubnikov_symbol">the
Shubnikov symbol of a magnetic point group</a>.

```{example} magnetic_groups_of_a_class
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`crystal_class()`, `schoenflies_symbol()` and `shubnikov_symbol()` are methods of
`MagneticPointGroup`. `black_white_point_group()` gives an `Option<BlackWhitePointGroup>`, `None`
for a white or grey group; `MagneticPointGroup::from(group)` converts back.
````

````{tab-item} Python
:sync: python

`crystal_class()`, `schoenflies_symbol()` and `shubnikov_symbol()` are methods of
`MagneticPointGroup`. `black_white_point_group()` gives a `BlackWhitePointGroup`, or `None` for a
white or grey group; `MagneticPointGroup.black_white(group)` converts back.
````

````{tab-item} TypeScript
:sync: typescript

`crystalClass()`, `schoenfliesSymbol()` and `shubnikovSymbol()` are methods of `MagneticPointGroup`.
`blackWhitePointGroup()` gives a `BlackWhitePointGroup`, or `undefined` for a white or grey group;
`MagneticPointGroup.blackWhite(group)` converts back.
````
`````

## The family group and the unitary subgroup

Two maps lead from a magnetic group to groups without time reversal. Dropping the time reversal of
every operation gives the family group F, here the crystal class in the setting with the same basis;
of a grey group two operations have the same image, g and g combined with time reversal. Keeping
only the operations without time reversal gives the unitary subgroup D: F itself for a white or a
grey group, a subgroup of index 2 for a black-and-white group, the one that the Schoenflies symbol
names. symcrys identifies D as a crystal class with the change of basis from its standard setting,
as it identifies a site symmetry ([Point groups, "Site symmetry"](point-groups.md#site-symmetry)).

```{example} family_and_unitary_subgroup
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`family_group_map()` of a setting gives a `FamilyGroupMap<CrystalClass>`, with `setting()` and
`correspondence()`, for each operation of the magnetic group the index of its image among the
operations of that setting. `unitary_subgroup()` gives an `Identified`, whose `correspondence()` has
one entry for each operation without time reversal.
````

````{tab-item} Python
:sync: python

`family_group_map()` of a setting gives a {py:class}`~symcrys.FamilyGroupMap`, with `setting()` and
`correspondence()`, for each operation of the magnetic group the index of its image among the
operations of that setting. `unitary_subgroup()` gives an {py:class}`~symcrys.Identified`, whose
`correspondence()` has one entry for each operation without time reversal.
````

````{tab-item} TypeScript
:sync: typescript

`familyGroupMap()` of a setting gives a `FamilyGroupMap`, with `setting()` and `correspondence()`,
for each operation of the magnetic group the index of its image among the operations of that
setting. `unitarySubgroup()` gives an `Identified`, whose `correspondence()` has one entry for each
operation without time reversal.
````
`````

## Operations with time reversal

A magnetic moment is an axial vector, and time reversal reverses it. A rotation turns it like a
direction; the inversion leaves it as it is; a mirror keeps its component along the normal and
reverses the components in the plane; and an operation with time reversal gives the opposite of what
the operation alone gives.

The text form of an operation of a magnetic group therefore has two parts, in the notation of ITA:
the image of the point x, y, z, and in brackets the image of the magnetic moment [u, v, w], its
components along the basis vectors. Time reversal shows in the second part only, in its signs.
Operations without time reversal, their products and what they describe are the subject of
[Operations and changes of coordinates](operations.md). The rule and the spellings that are read are
stated in the complete conventions, ["Text form of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#text-form-of-operations).
The Seitz symbols beside the operations carry a prime where the operation is combined with time
reversal.

The operations of `-3'm'` in its standard setting are the identity, the two threefold rotations and
the three twofold rotations without time reversal, and the inversion, the two threefold
rotoinversions and the three reflections with it. They and their moments can be compared with the
general position of the magnetic space group P3̄′m′1 in Litvin's tables (2007, No. 164.4.1318).

```{example} magnetic_operations
```

An operation of a magnetic space group is read from the same text. The next example reads the
operations (4), (3) and (7) of the magnetic space group P₂bmma′ (ITA 2016 Table 3.6.3.2, p. 862): a
screw rotation and a rotation with time reversal and a reflection without it; the product of the
last two is the inversion combined with time reversal, the operation (5). A text without a moment
does not state whether the operation reverses time, and is refused. How the magnetic point group of
such a space group is found is shown in ["The magnetic point group of a
crystal"](#the-magnetic-point-group-of-a-crystal).

```{example} magnetic_operation_text
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

Whether an operation belongs to a magnetic group is part of its type: `PointOp<3, Magnetic>` for the
operations of a magnetic point group, `AffineOp<3, Magnetic>` with a translation part.
`has_time_reversal()` tells the time reversal of one operation.
````

````{tab-item} Python
:sync: python

An operation of a magnetic group is a {py:class}`~symcrys.SymOp` read by
`SymOp.parse(text, magnetic=True)`, with a translation part also `affine=True`, or made with the
argument `time_reversal`. `has_time_reversal()` tells the time reversal of one operation.
````

````{tab-item} TypeScript
:sync: typescript

An operation of a magnetic group is a `SymOp` read by `SymOp.parse(text, { magnetic: true })`, with
a translation part also `affine: true`. `hasTimeReversal()` tells the time reversal of one
operation.
````
`````

## The settings of a black-and-white group

A white or grey group has the settings of its crystal class ([Settings](settings.md)). A
black-and-white group can have more of them than its class, since time reversal tells apart elements
that are alike in the class. The class mm2 has three settings, one for each direction of its twofold
axis; the group `2'm'm` has six, since its two mirrors, one with and one without time reversal, can
change places as well. All six orientations occur in the literature. The class 4/mmm has one
setting, and the group `4'/mmm'` a second, `4'/mm'm`, in the basis turned by 45° about c, where the
mirrors normal to a and b carry the time reversal. The group `-3'm'` has the three settings of its
class: the orientations −3′m′1 and −3′1m′, here with their full symbols, and the setting with
rhombohedral axes. The list is stated in the complete conventions,
["Settings"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#settings).

```{example} black_white_settings
```

## Site symmetry

The site symmetry of a direction, a face or a point in a magnetic point group is a magnetic point
group as well: the operations that keep it, with and without time reversal, which moves no point and
turns no lattice direction. The multiplicity, a quotient of two orders, is therefore that of the
family group; the orbit, too, is that of the family group.

The direction [120] of the example is normal to the twofold axis along [100] and lies in a mirror
m′. Under a grey group each site symmetry is grey.

```{example} magnetic_site_symmetry
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`site_symmetry(x)` gives a `SiteSymmetry<X, PointOp<3, Magnetic>>`, whose `point_group()` gives an
`Identified` with the `key()` of a `MagneticPointGroup`.
````

````{tab-item} Python
:sync: python

`site_symmetry(x)` gives a {py:class}`~symcrys.SiteSymmetry`, whose `point_group()` gives an
{py:class}`~symcrys.Identified` with the `key()` of a `MagneticPointGroup`.
````

````{tab-item} TypeScript
:sync: typescript

`siteSymmetry(x)` gives a `SiteSymmetry`, whose `pointGroup()` gives an `Identified` with the
`key()` of a `MagneticPointGroup`.
````
`````

## Magnetic moments at the Wyckoff positions

The Wyckoff positions of a magnetic point group are those of its family group, with the same
letters, multiplicities and coordinates. Their site symmetry is that of the magnetic group, its
symbol with a prime at each element combined with time reversal; and at each coordinate a position
has the magnetic moments allowed there: those that every operation of the site symmetry keeps, and
at the further coordinates their images. A moment is given by a matrix M of integers: the moment is
M·(u, v, w), its components along the basis vectors, with u, v, w free, so that a column of M that
is not zero is a direction along which the moment may lie, and a zero matrix means that there is no
moment. How the parameters are named and how the symbols are written is stated in the complete
conventions, ["Magnetic
groups"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#magnetic-groups).

The example writes these directions, for u, v and w in turn, at each coordinate of the positions of
`-3'm'`. Litvin's tables give the same moments, `0,0,z [0,0,w]` and `0,0,-z [0,0,-w]` for one, at
the positions `g`, `i`, `c` and `a` of P3̄′m′1, whose coordinates through the origin are those of
the point group.

```{example} magnetic_positions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`wyckoff_positions()` of a setting of a magnetic point group gives a slice of
`MagneticWyckoffPosition<3>`, which has the methods of a `WyckoffPosition<3>` and `moments()`, one
`Matrix<i64, 3>` per coordinate.
````

````{tab-item} Python
:sync: python

`wyckoff_positions()` of a setting of a magnetic point group gives a list of
{py:class}`~symcrys.MagneticWyckoffPosition`, which has the methods of a
{py:class}`~symcrys.WyckoffPosition` and `moments()`, one array of integers per coordinate.
````

````{tab-item} TypeScript
:sync: typescript

`wyckoffPositions()` of a setting of a magnetic point group gives an array of
`MagneticWyckoffPosition`, which has the methods of a `WyckoffPosition` and `moments()`, one matrix
of integers per coordinate.
````
`````

### Parallel and opposite moments

The five groups of the class -3m have the same points on the threefold axis, and differ in the
moments that they allow there. The next example prints the component along c, the coefficient of w,
at the origin and at `0,0,z` and `0,0,-z`; the other components vanish on this axis. In `-3m'` the
two moments are parallel, and the origin, which every operation fixes, may have a moment as well.
The spontaneous magnetization of a crystal is not this moment, but it is an axial vector that time
reversal reverses and that the whole group keeps, as this moment is, and so has the same form: it is
allowed in this group along the threefold axis, and in no other group of the class. In `-3'm'` the
two moments are opposite and their sum vanishes. In the white group `-3m` and in `-3'm` a mirror
without time reversal contains the axis and allows no moment along it, and in the grey group no
point has a moment.

```{example} moments_on_the_axis
```

These are positions about the one origin of a point group. The atoms of a crystal lie on the Wyckoff
positions of its magnetic space group, whose site symmetries can be lower: in the space group of a
corundum-type oxide the axis carries no mirror but glide planes, so that moments along c are
possible in all four ordered groups.

## The magnetic point group of a crystal

The macroscopic properties of a crystal with magnetic order are those of the magnetic point group of
its magnetic space group: its operations without their translations, each with its time reversal,
(W, w, θ) ↦ (W, θ). Tables of the magnetic space groups print its symbol in the headline of the
space group, and symcrys reads it as a key.

Translations count here where they are combined with time reversal, as in an antiferromagnet whose
moments are reversed from one unit cell to the next. Such an anti-translation becomes time reversal
itself, so that the magnetic point group is grey, as without magnetic order, and every time-odd
property vanishes: no magnetization, no piezomagnetism and no linear magnetoelectric effect. The
class of a grey group can still be lower than that of the crystal without magnetic order, and
time-even properties can appear with the order: in magnetically induced ferroelectrics such as
TbMnO₃ (ITC Vol. D § 1.5.8.3, pp. 144–145), a polarization along c takes the class mmm to mm2 or
lower, `mmm1'` to `mm21'`.

symcrys has no magnetic space groups as keys. For a group that is given by its operations, their
linear parts with their time reversal make a group of Cartesian operations, which symcrys identifies
([Groups of your own, "Matrices in a Cartesian
frame"](own-groups.md#matrices-in-a-cartesian-frame)). The example takes the magnetic space group
P₂bmma′ again, the eight operations of the first set of its table and the anti-translation (0, 1,
0)′. Its magnetic point group is `mmm1'`. If the anti-translation is left out, the other eight
operations give `mmm'`, a group that allows a magnetoelectric effect which the crystal does not
have. The symbol P₂bmma′ is that of Opechowski and Guccione, which ITA uses; in the notation of
Belov, Neronova and Smirnova (BNS), the other one in use, the group is Pₐmmn. The axes of this group
are orthogonal, so that the matrices W are Cartesian as they stand; in another basis the Cartesian
matrix is B·W·B⁻¹, the columns of B the basis vectors.

The key names the group and not its orientation in the crystal. A crystal whose magnetic point group
is m′mm along its own axes has the key `mmm'`, and its magnetoelectric tensor has the components yz
and zy, not the xy and yx of the standard setting. The properties that the group allows are those of
the key; the form of a tensor in the frame of the crystal is asked of the group of matrices itself,
or of the setting that symcrys identifies with it, here `m'mm`, where there is one.

```{example} magnetic_point_group_of_a_crystal
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CartesianOp::new(matrix, time_reversal)` takes the time reversal of the operation,
`op.time_reversal()`, a value of the type `Magnetic`. `CartesianGroup::new(&operations)` closes the
group, and its `point_group()` gives an `Option<CartesianIdentified>` with the `key()` of a
`MagneticPointGroup`. An `AffineGroup` is made of operations without time reversal only.
````

````{tab-item} Python
:sync: python

`CartesianOp(matrix, time_reversal=…)` takes the time reversal of the operation,
`op.time_reversal()`. `CartesianGroup(operations)` closes the group, and its `point_group()` gives a
{py:class}`~symcrys.CartesianIdentified` with the `key()` of a `MagneticPointGroup`, or `None`. An
`AffineGroup` refuses operations of a magnetic group with a `TypeError`.
````

````{tab-item} TypeScript
:sync: typescript

`new CartesianOp(matrix, { timeReversal })` takes the time reversal of the operation,
`op.timeReversal()`. `new CartesianGroup(operations)` closes the group, and its `pointGroup()` gives
a `CartesianIdentified` with the `key()` of a `MagneticPointGroup`, or `undefined`. An `AffineGroup`
refuses operations of a magnetic group with a `TypeError`.
````
`````

The results in the reference of each language:

| Result                    | Rust                                                                                     | Python                                       | TypeScript                                                                      |
| ------------------------- | ---------------------------------------------------------------------------------------- | -------------------------------------------- | ------------------------------------------------------------------------------- |
| Map onto the family group | <a href="rust/symcrys/struct.FamilyGroupMap.html">`FamilyGroupMap`</a>                   | {py:class}`~symcrys.FamilyGroupMap`          | <a href="ts/classes/FamilyGroupMap.html">`FamilyGroupMap`</a>                   |
| Operation                 | <a href="rust/symcrys/struct.SymOp.html">`SymOp`</a>                                     | {py:class}`~symcrys.SymOp`                   | <a href="ts/classes/SymOp.html">`SymOp`</a>                                     |
| Magnetic Wyckoff position | <a href="rust/symcrys/struct.MagneticWyckoffPosition.html">`MagneticWyckoffPosition`</a> | {py:class}`~symcrys.MagneticWyckoffPosition` | <a href="ts/classes/MagneticWyckoffPosition.html">`MagneticWyckoffPosition`</a> |

## Sources

- **The magnetic point groups and their symbols:** ITC Vol. D § 1.5.2 (pp. 110–113), with
  Table 1.5.2.3 (pp. 111–112); further orientations, Tables 1.5.7.1 and 1.5.8.1 (pp. 135, 139) and
  § 1.5.8.1 (p. 140).
- **Magnetic moments and time reversal:** ITC Vol. D §§ 1.5.1.1 and 1.5.2 (pp. 107, 110); the groups
  with a spontaneous magnetization, Table 1.5.2.4 (p. 113).
- **The corundum-type oxides:** ITC Vol. D § 1.5.3.1 (pp. 118–120).
- **What anti-translations exclude:** ITC Vol. D §§ 1.5.2.1, 1.5.7.1, 1.5.8.1 and 1.5.8.2 (pp. 113,
  134, 140, 142).
- **Magnetic space groups, their operations and symbols:** ITA 2016 §§ 3.6.3 and 3.6.4
  (pp. 857–863), with P₂bmma′ in Tables 3.6.3.1 and 3.6.3.2 (pp. 861–862); D. B. Litvin, _Magnetic
  Space Groups_ (2007), Nos. 51.14.400 (P₂bmma′) and 164.4.1318 (P3̄′m′1), the BNS symbols in
  Table 1.4.

# Groups with translations

A group with translations is a group of operations (W, w) whose translation parts w are taken modulo
a lattice of rank r ≥ 1 ([Families and keys, "Families"](families.md#families)). symcrys has three
such families: the 17 plane groups (`PlaneGroup`, a lattice of the plane), the 7 frieze groups
(`FriezeGroup`, translations along a only) and the 2 line groups (`LineGroup`, the space groups of
one dimension). Each group has one setting, the one in which it is tabulated. A plane group or a
line group in other axes or with another origin, and a space group, are given by their operations
([Groups of your own](own-groups.md)). The examples of this chapter follow the plane group `p4gm`,
so that they can be compared with its page in ITA 2016 (p. 187), and, where a frieze group shows
what the plane groups do not, a frieze group.

## A group from its point group and its translations

A setting of a group with translations is built from its lattice, its centring translations and its
selected generators, operations (W, w) ([Operations and changes of coordinates,
"Operations"](operations.md#operations)), for the plane and the frieze groups those that
ITC selects: the linear parts W are operations of its point group, the translation parts w its own.
The operations it generates, modulo the lattice, are those of the general position, for a centred
group the (0,0)+ set followed by the (1/2,1/2)+ set.

```{example} group_with_translations
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A setting `Setting<PlaneGroup>`, `Setting<FriezeGroup>` or `Setting<LineGroup>` answers
`generators()` and `operations()`, each a slice of `AffineOp<N>`, and `point_group()`, a setting of
the plane point groups or, for a line group, of the point groups of the line. The key of a plane
group answers `bravais_lattice()` and `centring_translations()`, a slice of
`Vector<Rational, 2>`.
````

````{tab-item} Python
:sync: python

A setting of a plane, frieze or line group answers `generators()` and `operations()`, each a list
of operations with a translation part, and `point_group()`, a {py:class}`~symcrys.Setting` of a
point group. The key of a plane group answers `bravais_lattice()` and `centring_translations()`, a
list of NumPy arrays of `Fraction`.
````

````{tab-item} TypeScript
:sync: typescript

A setting of a plane, frieze or line group answers `generators()` and `operations()`, each an
array of operations with a translation part, and `pointGroup()`, a `Setting` of a point group. The
key of a plane group answers `bravaisLattice()`, whose text form `PlaneBravaisLattice.format`
writes, and `centringTranslations()`, an array of arrays of `Rational`.
````
`````

## The point group as a map

The point group of a group with translations is the image of the map (W, w) ↦ W: the group of the
linear parts, isomorphic to the group modulo its translations. Each operation of the point group
corresponds to one coset of the translations, the operations of the group with that linear part.
symcrys computes the point group by this map and identifies it as a setting of a point group of the
catalogue, whose operations are the linear parts in the order in which the operations of the group
reach them: `4mm` for `p4gm`; for `p11m` and `p11g`, whose point group is `m`, its setting `11m`,
with the reflection x,−y, as the conventions state in ["Beyond the International
Tables"](conventions.md#beyond-the-international-tables).

In the example, every operation of `p4gm` has a linear part of its own modulo the lattice, and in
the centred `c2mm` each linear part comes from two operations, which differ by the centring
translation (1/2, 1/2).

```{example} point_group_map
```

Lattice directions and faces are questions of the linear parts: the point group answers them for
the group with translations. The operations of the group that keep a direction are the cosets of
those of the point group that keep it. In `p4gm`, the direction [11] is kept by the reflection
y,x of `4mm`, which comes from the glide reflection y+1/2,x+1/2 of the group.
[Point groups](point-groups.md) shows these questions in full.

```{example} directions_of_a_group
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`point_group_map()` gives a `&PointGroupMap<N>`: `operations()`, the linear parts as `PointOp<N>`;
`correspondence()`, for each operation of the group the index of its linear part; `coset(k)`, an
iterator of the indices of the operations of the group with the linear part `k`; and
`site_symmetry` and `orbit` of a `Uvw` or an `Hkl`.
````

````{tab-item} Python
:sync: python

`point_group_map()` gives a {py:class}`~symcrys.PointGroupMap`: `operations()`, the linear parts;
`correspondence()`, for each operation of the group the index of its linear part; `coset(k)`, the
list of the indices of the operations of the group with the linear part `k`; and `site_symmetry`
and `orbit` of a {py:class}`~symcrys.Uvw` or an {py:class}`~symcrys.Hkl`.
````

````{tab-item} TypeScript
:sync: typescript

`pointGroupMap()` gives a `PointGroupMap`: `operations()`, the linear parts; `correspondence()`,
for each operation of the group the index of its linear part; `coset(k)`, the array of the indices
of the operations of the group with the linear part `k`; and `siteSymmetry` and `orbit` of a `Uvw`
or an `Hkl`.
````
`````

## Wyckoff positions

The Wyckoff positions of a group with translations are positions of points, listed with the general
position first and then by descending letter. Each has its letter, its multiplicity, the number of
points of an orbit per cell of the lattice, the centring included (per period a for a frieze group),
its oriented site-symmetry symbol, and its coordinates: those of the (0,…,0)+ set, each a text form
such as `x,x+1/2`. They are computed from the operations of the group, by one rule for every rank of
lattice, which the complete conventions state with the choices it makes (the letters, the first
coordinates, the order of the entries of a symbol), in ["Wyckoff
positions"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#wyckoff-positions),
["Plane
groups"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#plane-groups),
["Frieze
groups"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#frieze-groups)
and ["Groups of one
dimension"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-one-dimension).
Values in place of x and y give a point of the position, exact or in floating point. The example
prints the positions of `p4gm`, the points of its position 4c for x = 1/8, and the positions of the
frieze group `p2mg` (ITC Vol. E, p. 38).

```{example} positions_of_a_group
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`wyckoff_positions()` gives a slice of `WyckoffPosition<N>`: `letter()`, a `char`,
`multiplicity()`, `site_symmetry_symbol()`, `coordinates()`, a slice of `Coordinates<N>`, written by
`Display` and read by `str::parse`, with the point for given values, `substitute(values)`, and
`site_symmetry_operations()`, the indices of the operations that fix the first coordinates.
````

````{tab-item} Python
:sync: python

`wyckoff_positions()` gives a list of {py:class}`~symcrys.WyckoffPosition`: `letter()`, a string
of one character, `multiplicity()`, `site_symmetry_symbol()`, `coordinates()`, a list of
{py:class}`~symcrys.Coordinates`, written by `str()` and read by `Coordinates.parse`, with the point
for given values, `substitute(values)`, and `site_symmetry_operations()`, the indices of the
operations that fix the first coordinates.
````

````{tab-item} TypeScript
:sync: typescript

`wyckoffPositions()` gives an array of `WyckoffPosition`: `letter()`, a string of one character,
`multiplicity()`, `siteSymmetrySymbol()`, `coordinates()`, an array of `Coordinates`, written by
`toString()` and read by `Coordinates.parse`, with the point for given values, `substitute(values)`,
and `siteSymmetryOperations()`, the indices of the operations that fix the first coordinates.
````
`````

## The site symmetry of a point

The site symmetry of a point x consists of the operations (W, w) of the group with W·x + w = x
modulo the lattice, each with the lattice translation t for which W·x + w + t = x. The operations
(W, w + t) fix the point itself: they form the site-symmetry group, a group of affine operations,
whose linear parts form a point group, [identified as a point group of the
catalogue](point-groups.md#site-symmetry). The multiplicity is the order of the group modulo the
lattice over that of the site symmetry; the Wyckoff position of the point is the one whose orbit
holds the fixed set of its site symmetry (the complete conventions, ["Wyckoff
positions"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#wyckoff-positions)).
A point of a frieze group is taken modulo a only, its y as it is. The example asks for three points
of `p4gm`: the origin, of position 2a `4..`; 1/2,0, of position 2b `2.mm`; and 1/4,3/4, the point x
= 1/4 of position 4c `..m`, x,x+1/2.

```{example} site_symmetry_of_a_point
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`site_symmetry(x)` of a point `Vector<Rational, N>` gives a
`SiteSymmetry<Vector<Rational, N>, AffineOp<N>>`, whose fields are `site`, the point modulo the
lattice, `operations`, indices into `operations()`, `translations`, each a `Vector<i64, N>`,
`group`, the operations (W, w + t), `multiplicity` and `is_general`; `point_group()` gives an
`Identified` of the family of the point groups. `wyckoff_position(x)` gives the
`&WyckoffPosition<N>` of the point.
````

````{tab-item} Python
:sync: python

`site_symmetry(x)` of a point, a sequence of `Fraction` or `int`, gives a
{py:class}`~symcrys.SiteSymmetry`, whose attributes are `site`, the point modulo the lattice,
`operations`, indices into `operations()`, `translations`, each a NumPy array of integers, `group`,
the operations (W, w + t), `multiplicity` and `is_general`; `point_group()` gives an
{py:class}`~symcrys.Identified`. `wyckoff_position(x)` gives the
{py:class}`~symcrys.WyckoffPosition` of the point.
````

````{tab-item} TypeScript
:sync: typescript

`siteSymmetry(x)` of a point, an array of `Rational`, gives a `SiteSymmetry`, whose properties are
`site`, the point modulo the lattice, `operations`, indices into `operations()`, `translations`,
each an array of integers, `group`, the operations (W, w + t), `multiplicity` and `isGeneral`;
`pointGroup()` gives an `Identified`. `wyckoffPosition(x)` gives the `WyckoffPosition` of the
point.
````
`````

## The orbit of a point

The orbit of a point is the set of its images modulo the lattice, one for each coset of its site
symmetry, the point itself first, each with the operations that map the point onto it; it has as
many points as the multiplicity says. The images have their coordinates along the lattice in
[0, 1). The orbit of 1/4,3/4 in `p4gm` holds the four points of position 4c at x = 1/4.

```{example} orbit_of_a_point
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`orbit(x)` gives a `Vec<OrbitEntry<Vector<Rational, N>>>`, each entry with its `image` and the
`operations` that map the point onto it.
````

````{tab-item} Python
:sync: python

`orbit(x)` gives a list of {py:class}`~symcrys.OrbitEntry`, each with its `image` and the
`operations` that map the point onto it.
````

````{tab-item} TypeScript
:sync: typescript

`orbit(x)` gives an array of `OrbitEntry`, each with its `image` and the `operations` that map the
point onto it.
````
`````

## Points in floating point

A point in floating point is compared with the symmetry elements within a tolerance of points, per
coordinate modulo the lattice: it is set onto the most special Wyckoff position that lies within the
tolerance, and its site symmetry, its Wyckoff position and its orbit are those of the point set
there, so that the three answers agree. The default tolerance is `EPSILON`, 10⁻⁵. The rule, with its
ties, is stated in the complete conventions, ["Points in floating
point"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#points-in-floating-point);
the kinds of tolerance and their bounds in ["Tolerances"](conventions.md#tolerances); what they
measure and how one is chosen is shown in [Numbers, tolerances and errors,
"Tolerances"](numbers.md#tolerances). The point 0.2501,0.7499 lies 10⁻⁴ from the line x,x+1/2 of
position 4c of `p4gm`: in the general position within the default tolerance, on the line within
10⁻³. The programs print the coordinates to four decimals.

```{example} point_in_floating_point
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`site_symmetry`, `wyckoff_position` and `orbit` of a `Vector<f64, N>` compare within `EPSILON`;
`site_symmetry_with`, `wyckoff_position_with` and `orbit_with` take a `Tolerance<Points>`, made by
`Tolerance::new(value)`.
````

````{tab-item} Python
:sync: python

`site_symmetry`, `wyckoff_position` and `orbit` of a point of `float`s take the keyword
`tolerance`, a number, `EPSILON` where it is left out.
````

````{tab-item} TypeScript
:sync: typescript

`siteSymmetry`, `wyckoffPosition` and `orbit` of an array of `number`s take the option
`{ tolerance }`, a number, `EPSILON` where it is left out.
````
`````

## Wyckoff distances

The Wyckoff distances of a point are its distance to every Wyckoff position, in the order of the
positions, each with the point of the position nearest to it: per coordinate modulo the lattice, or,
with the [basis of a cell](lattices.md#the-basis-of-a-lattice), Euclidean in its metric. Of an exact
point they are exact. How the distance is measured and how a tie is decided is stated in the
complete conventions, ["Points in floating
point"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#points-in-floating-point).
In the example the point 1/10,1/3 of `p4gm` lies in the general position d; the nearest line of
position c, x + y = 1/2, is reached by moving both coordinates by 1/30.

```{example} wyckoff_distances
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`wyckoff_distances(x)` gives a `Vec<WyckoffDistance<N, P, D>>`, each with its `position`, its
nearest `point` and its `distance`, a `Rational` for an exact point and an `f64` for a point in
floating point. `wyckoff_distances_with(x, options)` measures a point in floating point in the
metric of a basis: `WyckoffDistanceOptions::default().lattice_basis(basis)`.
````

````{tab-item} Python
:sync: python

`wyckoff_distances(x)` gives a list of {py:class}`~symcrys.WyckoffDistance`, each with its
`position`, its nearest `point` and its `distance`, a `Fraction` for an exact point and a `float`
for a point in floating point, which also takes the keyword `lattice_basis` and, with it,
`tolerance`.
````

````{tab-item} TypeScript
:sync: typescript

`wyckoffDistances(x)` gives an array of `WyckoffDistance`, each with its `position`, its nearest
`point` and its `distance`, a `Rational` for an exact point and a `number` for a point in floating
point, which also takes the option `latticeBasis` and, with it, `tolerance`.
````
`````

## Asymmetric units

The asymmetric unit of a group with translations is the tabulated one. Its text is that of the
tables, `0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; y ≤ 1/2 - x` for `p4gm`, and its conditions can be asked one by
one. To compute with it, it is given by its inequalities, (m,n)·(x,y) ≤ c in the plane and m·x ≤ c on
the line, with integers m, n and c; the region they bound is computed from them: its vertices, its
facets and, where it is unbounded, its directions. A double inequality is two of them, so that
0 ≤ x ≤ 1/2 is (−1,0)·(x,y) ≤ 0 and (2,0)·(x,y) ≤ 1 in the plane. A point group has no asymmetric
unit. The example prints the units of the plane groups `p4gm` and `p6mm` (ITA 2016, pp. 187, 192)
and of the frieze group `p11m` (ITC Vol. E, p. 35), the last unbounded along b: each condition with
its inequalities, then the region. The order of the inequalities and of the vertices, and the
vertices of an unbounded unit are stated in the complete conventions, ["Asymmetric
units"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#asymmetric-units).

```{example} asymmetric_units
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`asymmetric_unit()` gives a `&AsymmetricUnit<N>`, whose text `Display` writes: `conditions()`, each
an `AsymmetricUnitCondition<N>` with its text and its `inequalities()`; `inequalities()`, all of
them, each an `Inequality<N>` with its `coefficients`, an `[i64; N]`, and its `bound`, which is also
read from a text, `"x <= 1/2".parse()`; `vertices()`, each a `Vector<Rational, N>`;
`facets()`, each a `Facet` with the index of its inequality and of its vertices; `directions()`,
each a `Vector<i64, N>`; and in the plane `edges()`.
````

````{tab-item} Python
:sync: python

`asymmetric_unit()` gives an {py:class}`~symcrys.AsymmetricUnit`, whose text `str()` writes:
`conditions()`, each an {py:class}`~symcrys.AsymmetricUnitCondition` with its text and its
`inequalities()`; `inequalities()`, all of them, each an {py:class}`~symcrys.Inequality` with its
`coefficients`, a NumPy array of integers, and its `bound`, which is also read from a text,
`Inequality.parse("x <= 1/2", dimension=2)`; `vertices()`, NumPy arrays of `Fraction`; `facets()`;
`directions()`, NumPy arrays of integers; and in the plane `edges()`.
````

````{tab-item} TypeScript
:sync: typescript

`asymmetricUnit()` gives an `AsymmetricUnit`, whose text `toString()` writes: `conditions()`, each an
`AsymmetricUnitCondition` with its text and its `inequalities()`; `inequalities()`, all of them,
each an `Inequality` with its `coefficients`, an array of integers, and its `bound`, which is also
read from a text, `Inequality.parse('x <= 1/2', 2)`; `vertices()`, arrays of `Rational`; `facets()`;
`directions()`, arrays of integers; and in the plane `edges()`.
````
`````

## Symmetry elements

A symmetry element is the geometric element of a set of operations: its location, a point or a line
of the plane (a point of the line), with the operations whose location it is. It has a kind: a
rotation point of the plane, named after the highest n of a rotation about it; a mirror line, on the
line a mirror point, which holds a reflection; a glide line, which holds glide reflections only,
with its glide vector. The elements are listed once modulo the lattice and the centring, or as every
translate that meets a box, its boundary included; which translate stands for an element, which
glide vector, and the order of the list are stated in the complete conventions, ["Symmetry
elements"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#symmetry-elements).
The elements of a point group, all through the origin, are shown in [Point groups, "Symmetry
elements"](point-groups.md#symmetry-elements).

Among the elements of `p4gm` are those of its operations (2) to (8): the fourfold point 0,0 of (2),
(3) and (4), the glide lines 1/4,y with glide vector 0,1/2 and x,1/4 with 1/2,0 of (5) and (6), the
glide line x,x with 1/2,1/2 of (7) and the mirror line x+1/2,−x of (8). The others are those of
these operations combined with lattice translations: the fourfold point 1/2,1/2, the twofold points
1/2,0 and 0,1/2, the mirror line x+1/2,x and the glide lines 3/4,y, x,3/4 and x,−x. The printed
diagram of the group draws the last by its translate x+1,−x, the second diagonal of the cell. Of the
23 elements that meet the unit cell, it leaves out the four glide lines that touch the cell at a
corner only: x,−x, x+2,−x, x+1,x and x−1,x.

```{example} symmetry_elements_of_a_group
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`symmetry_elements()` gives a slice of `SymmetryElement<N>`, whose fields are `kind`, a
`SymmetryElementKind` written by `Display`, `n`, `location`, a `Coordinates<N>`, `axis`,
`intrinsic_translation`, the glide vector of a glide line, an `Option<Vector<Rational, N>>`,
`inversion_point` and `has_time_reversal`; `dimension()` is that of the location.
`symmetry_elements_in(lower, upper)` takes the corners of the box, each a `Vector<Rational, N>`,
and gives a `Vec<SymmetryElement<N>>`.
````

````{tab-item} Python
:sync: python

`symmetry_elements()` gives a list of {py:class}`~symcrys.SymmetryElement`, whose attributes are
`kind`, a {py:class}`~symcrys.SymmetryElementKind` written by `str()`, `n`, `location`, a
{py:class}`~symcrys.Coordinates`, `axis`, `intrinsic_translation`, the glide vector of a glide
line or `None`, `inversion_point` and `has_time_reversal`; `dimension()` is that of the location.
`symmetry_elements_in(lower, upper)` takes the corners of the box as sequences of `Fraction` or
`int`.
````

````{tab-item} TypeScript
:sync: typescript

`symmetryElements()` gives an array of `SymmetryElement`, whose properties are `kind`, a
`SymmetryElementKind` written by `SymmetryElementKind.format`, `n`, `location`, a `Coordinates`,
`axis`, `intrinsicTranslation`, the glide vector of a glide line or `undefined`,
`inversionPoint` and `hasTimeReversal`; `dimension()` is that of the location.
`symmetryElementsIn(lower, upper)` takes the corners of the box as arrays of `Rational`.
````
`````

### The element of an operation

What an operation is by itself ([Operations](operations.md#operations-with-a-translation-part)) does
not tell to which element of a group it belongs: a reflection followed by a lattice translation along
its line is by itself a glide reflection, but its line is a mirror line of the group. The element of
an operation of the group is found among those that meet a box of a single point, one of the location
of the operation: for a reflection or a glide reflection it is the only line with the same normal,
for a rotation the rotation point, the only element without a normal. The identity and a translation
have no location and belong to no element. That the operation is one of the group is not checked
there. In `cm` the operation `-x,y+1` belongs to the mirror line 0,y, and `-x+1/2,y+1/2` and
`-x+1/2,y+3/2` to the glide line 1/4,y.

```{example} element_of_an_operation
```

## The Patterson symmetry

The Patterson symmetry of a group with translations is the symmorphic group of its lattice whose
point group is the [Laue class](families.md#what-a-key-tells) of its point group; for both line
groups it is `pm`.

```{example} patterson_symmetry
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`patterson_symmetry()` of a `PlaneGroup`, a `FriezeGroup` or a `LineGroup` gives a key of the same
family; `PlaneGroup::ALL` lists the keys of the family through the trait `CatalogueKey`.
````

````{tab-item} Python
:sync: python

`patterson_symmetry()` of a key gives a key of the same family; iterating over the key type lists
its keys.
````

````{tab-item} TypeScript
:sync: typescript

`pattersonSymmetry()` of a key gives a key of the same family; `PlaneGroup.ALL` lists the keys of
the family.
````
`````

The results of this chapter in the reference of each language:
<a href="rust/symcrys/struct.PointGroupMap.html">`PointGroupMap`</a>,
<a href="rust/symcrys/struct.WyckoffPosition.html">`WyckoffPosition`</a>,
<a href="rust/symcrys/struct.SiteSymmetry.html">`SiteSymmetry`</a>,
<a href="rust/symcrys/struct.AsymmetricUnit.html">`AsymmetricUnit`</a> and
<a href="rust/symcrys/struct.SymmetryElement.html">`SymmetryElement`</a> (Rust);
{py:class}`~symcrys.PointGroupMap`, {py:class}`~symcrys.WyckoffPosition`,
{py:class}`~symcrys.SiteSymmetry`, {py:class}`~symcrys.AsymmetricUnit` and
{py:class}`~symcrys.SymmetryElement` (Python);
<a href="ts/classes/PointGroupMap.html">`PointGroupMap`</a>,
<a href="ts/classes/WyckoffPosition.html">`WyckoffPosition`</a>,
<a href="ts/classes/SiteSymmetry.html">`SiteSymmetry`</a>,
<a href="ts/classes/AsymmetricUnit.html">`AsymmetricUnit`</a> and
<a href="ts/classes/SymmetryElement.html">`SymmetryElement`</a> (TypeScript).

## Sources

- **The groups with their generators, positions and asymmetric units:** ITA 2016 Chapter 2.2 (plane
  groups, pp. 176–192); ITC Vol. E Part 2 (frieze groups, pp. 32–38); for the line groups, ITA 2016
  § 2.1.3.16 (p. 172) and D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D.
- **The point group as an image:** ITA 2016 § 1.3.3 (pp. 28–30).
- **Symmetry elements:** ITA 2016 § 1.2.3 (pp. 20–21).
- **Patterson symmetry:** ITA 2016 § 2.1.3.5 (p. 152); ITC Vol. E Table 1.2.5.1(c) (p. 8).

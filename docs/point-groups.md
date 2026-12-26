# Point groups

A point group of the catalogue (a crystal class, a plane point group or a point group of the line)
answers, in each of its settings, the questions of the morphology of a crystal: which directions and
faces are equivalent, which operations map a face onto itself, which crystal forms the group has,
and which points are equivalent. A point group is a group whose lattice of translations has rank 0
([Families and keys, "Families"](families.md#families)): its operations are matrices W without
translations. Directions, faces and crystal forms are questions of these matrices; points and their
Wyckoff positions are questions of positions, which symcrys answers by the one rule it applies to
every rank of lattice, the point groups included. The magnetic point groups answer these questions
but that of the crystal forms, each operation with its time reversal ([Magnetic point
groups](magnetic-point-groups.md)); a point group given by a list of its operations or by matrices
is the subject of [Groups of your own](own-groups.md).

The examples follow low-temperature α-quartz, whose space groups P3₁21 and P3₂21 have the point
group 32, here in its standard setting `321` with hexagonal axes. Its forms and its Wyckoff
positions can be compared with ITA 2016 Table 3.2.3.2 (p. 754).

## Operations

A setting of a point group lists its operations in the order of the general position of ITA, each
written as the coordinate triplet of the image of x, y, z, and the generators from which that order
is built; what an operation is, its text form and the order of the operations are shown in
[Operations and changes of coordinates](operations.md); the operations, their matrices and what they
describe are documented at
<a href="rust/symcrys/struct.Setting.html#method.operations">the operations of a setting</a>.

```{example} point_group_operations
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`operations()` and `generators()` of a setting of a point group give slices of `PointOp<N>`, an
operation (W, 0) written by `Display`.
````

````{tab-item} Python
:sync: python

`operations()` and `generators()` of a setting of a point group give lists of
{py:class}`~symcrys.SymOp`, an operation without translation, written by `str()`.
````

````{tab-item} TypeScript
:sync: typescript

`operations()` and `generators()` of a setting of a point group give arrays of `SymOp`, an
operation without translation, written by `toString()`.
````
`````

## Directions and faces

A lattice direction [uvw] and a face (hkl) are given by their indices in the basis of the setting,
written in brackets and read from that text; in the plane a direction [uv] and an edge (hk), on the
line a single index. With hexagonal axes a face also has the Bravais–Miller indices (hkil) and a
direction the four indices [uvtw]; symcrys converts both ways. An operation carries a direction and
a face onto their images, and two faces that are not parallel have a zone axis. The text forms, the
conversion into four indices, the action of an operation on a face and the sign of the zone axis are
stated in the complete conventions,
["Indices"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#indices).

```{example} directions_and_faces
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`Uvw<N>` and `Hkl<N>` hold their indices as an array (`Uvw([1, 0, 0])`) and are read by
`str::parse`; `Hkil` and `Uvtw`, of space only, are made by `Hkil::new([h, k, i, l])` or read by
`str::parse`. `to_hkil()` and `to_uvtw()` of a face or direction of space and `to_hkl()` and
`to_uvw()` of four indices convert. An operation answers `direction(uvw)` and `face(hkl)`;
`zone_axis(other)` of a face of space gives `Ok(None)` for two parallel faces.
````

````{tab-item} Python
:sync: python

{py:class}`~symcrys.Uvw` and {py:class}`~symcrys.Hkl` are made of their indices,
`Hkl(1, 0, 0)`, or read from their text with the dimension, `Hkl("(100)", dimension=3)`; the
attribute `indices` holds them. {py:class}`~symcrys.Hkil` and {py:class}`~symcrys.Uvtw` are made
of four indices or read from their text, `Hkil("(10-11)")`. `to_hkil()`, `to_uvtw()`, `to_hkl()`
and `to_uvw()` convert. An operation answers `direction(uvw)` and `face(hkl)`; `zone_axis(other)`
of a face of space is `None` for two parallel faces.
````

````{tab-item} TypeScript
:sync: typescript

`Uvw` and `Hkl` are made of their indices, `new Hkl(1, 0, 0)`, or read from their text with the
dimension, `Hkl.parse('(100)', 3)`; the property `indices` holds them. `Hkil` and `Uvtw` are made
of four indices or read by `Hkil.parse('(10-11)')`. `toHkil()`, `toUvtw()`, `toHkl()` and
`toUvw()` convert. An operation answers `direction(uvw)` and `face(hkl)`; `zoneAxis(other)` of a
face of space is `undefined` for two parallel faces. These values compare with `equals()`.
````
`````

## Site symmetry

The site symmetry of a direction or a face is the group of the operations that map it onto itself,
for a face its face symmetry. The number of directions or faces equivalent to it, its multiplicity,
is the order of the group divided by the order of its site symmetry; a face is general where the
identity alone maps it onto itself. The operations of a site symmetry form a point group of their
own, which symcrys identifies as a group of the catalogue of the same dimension: its key, the
setting whose operations they are where there is one, and a [change of
basis](operations.md#changes-of-coordinates) that carries the standard setting of that group onto
them, written in its text form. The change and how it is chosen where no setting has the operations
are stated at <a href="rust/symcrys/struct.Identified.html#method.change_from_standard">the change
of an identified group</a> and in the complete conventions, ["Groups of a list of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-a-list-of-operations).

In `321`, the face (0001) is kept by the threefold axis: its face symmetry is `3`, in the setting
`3`, and two faces, (0001) and (000-1), are equivalent. The face (11-20) is kept by the twofold axis
along [110], with the face symmetry `2` and the multiplicity 3; no setting of `2` has its twofold
axis along that direction. The change `1/2(b-c),1/2(b+c),a;0,0,0` gives the basis of `321` in the
basis of the standard setting of `2`, so that b of that setting, the twofold axis, is a + b of
`321`, the direction [110]. The face (10-10) is general: the hexagonal prism of 32 is a form of the
general position.

```{example} face_site_symmetry
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`site_symmetry(x)` of a setting takes a `Uvw` or an `Hkl` (or a point, below) and gives a
`SiteSymmetry<X, PointOp<N>>`, with the fields `site`, `operations` (the indices into
`operations()` of the setting, counted from 0), `group` (those operations), `multiplicity` and
`is_general`. Its `point_group()` gives an `Identified`, whose methods are `key()`, `setting()`, an
`Option`, `change_from_standard()`, a `CoordinateChange<N>` written by `Display`, and
`correspondence()`, for each operation of `group` the index of the operation of the standard setting
carried onto it. A zero vector is refused with `Error::ZeroVector`.
````

````{tab-item} Python
:sync: python

`site_symmetry(x)` of a setting takes a `Uvw` or an `Hkl` (or a point, below) and gives a
{py:class}`~symcrys.SiteSymmetry`, with the attributes `site`, `operations` (the indices into
`operations()` of the setting, counted from 0), `group` (those operations), `multiplicity` and
`is_general`. Its `point_group()` gives an {py:class}`~symcrys.Identified`, whose methods are
`key()`, `setting()`, `None` where no setting has the operations, `change_from_standard()`, a
{py:class}`~symcrys.CoordinateChange` written by `str()`, and `correspondence()`, for each operation
of `group` the index of the operation of the standard setting carried onto it. A zero vector raises
`ZeroVectorError`.
````

````{tab-item} TypeScript
:sync: typescript

`siteSymmetry(x)` of a setting takes a `Uvw` or an `Hkl` (or a point, below) and gives a
`SiteSymmetry`, with the properties `site`, `operations` (the indices into `operations()` of the
setting, counted from 0), `group` (those operations), `multiplicity` and `isGeneral`. Its
`pointGroup()` gives an `Identified`, whose methods are `key()`, `setting()`, `undefined` where no
setting has the operations, `changeFromStandard()`, a `CoordinateChange` written by `toString()`,
and `correspondence()`, for each operation of `group` the index of the operation of the standard
setting carried onto it. A zero vector throws a `SymcrysError` of the kind `'ZeroVector'`.
````
`````

## Orbits

The orbit of a direction or a face is the set of its images under the operations of the group: one
image for each coset g·H of its site symmetry H, the given one first, in the order of the operations
g, each with the operations that map the given one onto it. Its length is the multiplicity. The six
faces of the orbit of (10-11) in `321` come in the order in which ITA lists the general faces of the
class, (hkil), (ihkl), (kihl), (khi−l), (hik−l), (ikh−l); each of the three faces of the orbit of
(11-20) is reached by two operations, a coset of its site symmetry `2`.

```{example} face_orbit
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`orbit(x)` gives a `Vec<OrbitEntry<X>>`, each with the fields `image` and `operations`, the indices
into `operations()` of the setting.
````

````{tab-item} Python
:sync: python

`orbit(x)` gives a list of {py:class}`~symcrys.OrbitEntry`, each with the attributes `image` and
`operations`, the indices into `operations()` of the setting.
````

````{tab-item} TypeScript
:sync: typescript

`orbit(x)` gives an array of `OrbitEntry`, each with the properties `image` and `operations`, the
indices into `operations()` of the setting.
````
`````

### Polar directions

A direction is polar where its two senses are geometrically or physically different: geometrically,
where no operation of the group maps it onto its opposite, so where its orbit does not hold the
opposite direction. In `321` the twofold axes [100], [010] and [-1-10] are polar. A direction normal
to a twofold axis, such as [001] or [120], is nonpolar, since the rotation about that axis reverses
it; every other direction, such as [101], is polar. Whether the group is a polar class, with a
direction that every operation fixes, is a property of its key ([Families and keys, "What a key
tells"](families.md#what-a-key-tells)): 32 is no polar class, although its twofold axes are polar
directions.

```{example} polar_directions
```

A setting also lists them. The polar axes are the axes of its rotations whose two senses are not
equivalent, in `321` the three twofold axes. The nonpolar directions come as sets with free letters:
`[u,2u,w]` are the directions of the plane normal to the twofold axis [100], and a single direction,
such as the normal of a mirror plane, stands in numbers. Equivalent sets are together. Every
direction that is in no set is polar. In a class with the inversion every direction is nonpolar,
`[u,v,w]`. The International Tables print these sets as well; where symcrys writes them otherwise
is among the [conventions](conventions.md#written-or-read-otherwise).

```{example} nonpolar_directions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`polar_axes()` of a setting gives a list of `Uvw`, `nonpolar_directions()` lists of
`SymbolicDirection`, with `contains(direction)`, `substitute(values)`, `single()` and
`coefficients()`.
````

````{tab-item} Python
:sync: python

`polar_axes()` of a setting gives a list of `Uvw`, `nonpolar_directions()` lists of
{py:class}`~symcrys.SymbolicDirection`, with `contains(direction)`, `substitute(values)`, `single()`
and `coefficients()`.
````

````{tab-item} TypeScript
:sync: typescript

`polarAxes()` of a setting gives an array of `Uvw`, `nonpolarDirections()` arrays of
`SymbolicDirection`, with `contains(direction)`, `substitute(values)`, `single()` and
`coefficients()`.
````
`````

A magnetic point group has the polar axes and nonpolar directions of its crystal class, since a
direction is compared with its opposite as a direction, without a physical quantity along it. A plane
point group has nonpolar directions too, but no polar axis, as its rotations have a point and no
axis.

## Crystal forms

A crystal form is the set of the faces equivalent to a face, the orbit of a face. symcrys lists the
crystal forms of a setting by Wyckoff position of crystal forms, as ITA does: a position joins the
forms whose faces have the same face symmetry up to conjugation, and the general position comes
first. A position has its basic forms, those of the lowest eigensymmetry, and its limiting forms,
which occur for restricted values of the indices and have the multiplicity and the oriented face
symmetry of the basic form but a higher eigensymmetry. Each form gives the letter and the
multiplicity of its position, its oriented face-symmetry symbol and the operations of its face
symmetry, its type, and the Miller indices of its first face, with letters for the indices that are
free. ITA states no rule for the order of the limiting forms of a position or for the first face of
a form; that of symcrys and the exceptions it takes from ITA are stated in the complete conventions,
["Crystal
forms"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#crystal-forms).
The origin, which ITA lists as the position `o` of point forms, is no position of faces.

The forms of `321` are in the general position `c` the trigonal trapezohedron with its limiting
forms, the ditrigonal prism, the trigonal dipyramid, the rhombohedron and the hexagonal prism; in
`b` the trigonal prism and in `a` the pinacoid. symcrys also tells which of them a given face makes:
in `321` the face (101) the rhombohedron, a limiting form, and the face (211) the trigonal
trapezohedron.

```{example} crystal_forms
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`crystal_forms()` of a setting of a crystal class, a plane point group or a point group of the
line gives a slice of `CrystalForm<N>`, whose methods are `letter()`, `multiplicity()`,
`face_symmetry_symbol()`, `face_symmetry_operations()`, `is_basic()`, `form_type()` and
`miller_indices()`. The last gives a `SymbolicIndices<N>`, written by `Display`, whose
`substitute(values)` takes the values of h, k and l as an `Hkl<N>` and gives that face of the form.
`crystal_form(face)` gives the form that a face, an `Hkl<N>`, makes.
````

````{tab-item} Python
:sync: python

`crystal_forms()` of a setting of a crystal class, a plane point group or a point group of the
line gives a list of {py:class}`~symcrys.CrystalForm`, whose methods are `letter()`,
`multiplicity()`, `face_symmetry_symbol()`, `face_symmetry_operations()`, `is_basic()`,
`form_type()` and `miller_indices()`. The last gives a {py:class}`~symcrys.SymbolicIndices`,
written by `str()`, whose `substitute(values)` takes the values of h, k and l as an `Hkl` and gives
that face of the form. `crystal_form(face)` gives the form that a face, an `Hkl`, makes.
````

````{tab-item} TypeScript
:sync: typescript

`crystalForms()` of a setting of a crystal class, a plane point group or a point group of the line
gives an array of `CrystalForm`, whose methods are `letter()`, `multiplicity()`,
`faceSymmetrySymbol()`, `faceSymmetryOperations()`, `isBasic()`, `formType()` and
`millerIndices()`. The last gives a `SymbolicIndices`, written by `toString()`, whose
`substitute(values)` takes the values of h, k and l as an `Hkl` and gives that face of the form.
`crystalForm(face)` gives the form that a face, an `Hkl`, makes.
````
`````

### Types of crystal forms

The type of a form is one of the 47 types of crystal form that ITA counts (others count 48, the
sphenoid and the dome as two), with its names, its number of faces and its eigensymmetry, the
symmetry of the form as a polyhedron of its own. A form whose eigensymmetry is higher than the point
group is noncharacteristic: the hexagonal prism of 32 has six faces of face symmetry 1 and the
eigensymmetry `6/mmm`. Two types of cubic forms {hhl} can have the same number of faces and the same
eigensymmetry, as the tetragon-trioctahedron and the trigon-trioctahedron of m-3m; the condition |h|
< |l| or |h| > |l| tells them apart, and the type gives it. The example prints `-6m2` where ITA
prints `-62m`; the text forms of the types and of their eigensymmetries are stated in the complete
conventions, ["Crystal
forms"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#crystal-forms).

```{example} crystal_form_types
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`form_type()` of a form of space gives a `CrystalFormType`, of the plane a `PlaneCrystalFormType`,
of the line a `LineCrystalFormType`, each written by `Display` and read by `str::parse`, with the
methods `names()`, `faces()` (`edges()` in the plane) and `eigensymmetry()`, in space an
`Eigensymmetry` written by `Display`.
````

````{tab-item} Python
:sync: python

`form_type()` of a form of space gives a `CrystalFormType`, of the plane a `PlaneCrystalFormType`,
of the line a `LineCrystalFormType`, each an `enum.Enum` whose value is its text form, with the
methods `names()`, `faces()` (`edges()` in the plane) and `eigensymmetry()`, in space an
`Eigensymmetry` written by `str()`.
````

````{tab-item} TypeScript
:sync: typescript

`formType()` of a form of space gives a `CrystalFormType`, of the plane a `PlaneCrystalFormType`,
of the line a `LineCrystalFormType`, each a union of strings, whose namespace has `format(x)` for
the text form and `names(x)`, `faces(x)` (`edges(x)` in the plane) and `eigensymmetry(x)`; in space
an `Eigensymmetry`, written by `Eigensymmetry.format(x)`.
````
`````

### Edge forms and the forms of the line

In the plane a face is an edge (hk), with hexagonal axes written with the three indices (hki), and
the crystal forms are the edge forms, of ten types; the two settings of `3m` differ in the first
edges of their forms. On the line a face is a point h of the line: a point group of one dimension
has a pedion, one point, or a pinacoid, the points h and −h, and the first face of each form is
written `1`. Print lists no forms of the line; they follow the rule of the other dimensions, as the
complete conventions state in ["Groups of one
dimension"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-one-dimension).

```{example} edge_and_line_forms
```

## Angles

An angle between two faces or two directions depends on the metric of the lattice, and is asked of a
[lattice basis](lattices.md#the-basis-of-a-lattice). A setting of a point group has a lattice basis
of its own (<a href="rust/symcrys/struct.Setting.html#method.lattice_basis">the lattice basis of a
setting</a>), for `321` the hexagonal basis, with 120° between a and b. The angles that the symmetry
fixes, between two faces of the hexagonal prism or between a face of the prism and the pinacoid, are
those of every crystal of the class; the others, such as the angles between the faces of a
rhombohedron, depend on the ratio c/a of the crystal and are asked of the lattice basis of its own
cell (<a href="rust/symcrys/lattices/struct.CellParameters.html#method.lattice_basis">the lattice
basis of a cell</a>). Angles are in degrees.

```{example} angles_of_faces
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`lattice_basis()` of a setting of a point group gives a `LatticeBasis<N>`, whose
`angle_between_faces(h1, h2)` and `angle_between_directions(u, v)` take indices (`Hkl`, `Uvw`) or
vectors of coefficients and give an `f64`.
````

````{tab-item} Python
:sync: python

`lattice_basis()` of a setting of a point group gives a
{py:class}`~symcrys.lattices.LatticeBasis`, whose `angle_between_faces(h1, h2)` and
`angle_between_directions(u, v)` take indices (`Hkl`, `Uvw`) or arrays of coefficients and give a
`float`.
````

````{tab-item} TypeScript
:sync: typescript

`latticeBasis()` of a setting of a point group gives a `LatticeBasis`, whose
`angleBetweenFaces(h1, h2)` and `angleBetweenDirections(u, v)` take indices (`Hkl`, `Uvw`) or
arrays of coefficients and give a `number`.
````
`````

## Symmetry elements

The symmetry elements of a point group all pass through the origin, which every operation fixes: a
rotation axis (in the plane a rotation point), a rotoinversion axis with its inversion point, a
mirror, and an inversion centre. Each element has its kind, written by its text form, its n (of an
axis or a rotation point its order, 2 for a mirror, 1 for a centre), its axis, for a mirror the
normal, and its location; a centre and a rotation point have no axis. How the elements are taken and
listed is stated in the complete conventions, ["Symmetry
elements"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#symmetry-elements).
The elements of a group with translations, their locations off the origin, glide and screw
components and their translates, are the subject of [Groups with translations, "Symmetry
elements"](groups-with-translations.md#symmetry-elements).

The example shows `-3m1`, the Laue class of 32, whose elements are of four kinds: the centre at
`0,0,0`, the threefold rotation axis and the rotoinversion axis 3̄ along `0,0,z` with its inversion
point 0,0,0, the twofold axes `x,x,0`, `x,0,0` and `0,y,0`, and the mirrors `x,-x,z`, `x,2x,z` and
`2x,x,z`.

```{example} point_group_elements
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`symmetry_elements()` of a setting gives a slice of `SymmetryElement<N>`, with the fields `kind`, a
`SymmetryElementKind` written by `Display`, `n`, `axis`, an `Option<Uvw<N>>`, `location`, a
`Coordinates<N>`, and `inversion_point`, `Some` for a rotoinversion axis; those of a glide or screw
and of time reversal have no part in the groups shown here.
````

````{tab-item} Python
:sync: python

`symmetry_elements()` of a setting gives a list of {py:class}`~symcrys.SymmetryElement`, with the
attributes `kind`, a `SymmetryElementKind` written by `str()`, `n`, `axis`, a `Uvw` or `None`,
`location`, a {py:class}`~symcrys.Coordinates`, and `inversion_point`, an array of `Fraction` for a
rotoinversion axis and `None` otherwise; those of a glide or screw and of time reversal have no part
in the groups shown here.
````

````{tab-item} TypeScript
:sync: typescript

`symmetryElements()` of a setting gives an array of `SymmetryElement`, with the properties `kind`,
a `SymmetryElementKind` written by `SymmetryElementKind.format(kind)`, `n`, `axis`, a `Uvw` or
`undefined`, `location`, a `Coordinates`, and `inversionPoint`, an array of `Rational` for a
rotoinversion axis and `undefined` otherwise; those of a glide or screw and of time reversal have no
part in the groups shown here.
````
`````

## Wyckoff positions

A point group acts on points as well, and its Wyckoff positions are positions of points, computed by
the rule that gives the [positions of the groups with
translations](groups-with-translations.md#wyckoff-positions). Each position has its multiplicity,
its letter, its oriented site-symmetry symbol and its coordinates, the first and their images. The
rule, its letters, its first coordinates and the position `o` of the origin are stated in the
complete conventions, ["Wyckoff
positions"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#wyckoff-positions).
The site symmetry, the Wyckoff position and the orbit of a point are asked of the setting as those
of a direction are, the point given in exact fractions; a point in floating point is [set onto the
position it lies on within a tolerance](groups-with-translations.md#points-in-floating-point) (<a
href="rust/symcrys/struct.Setting.html#method.site_symmetry_with">the site symmetry of a point in
floating point</a>).

The positions of `321` are `6c` `1`, `3b` `.2.` on the twofold axes, `2a` `3..` on the threefold
axis, and `1o` `32.`. The point 1/2, 0, 0 lies on the twofold axis along [100], in the position `b`.

A direction in [Cartesian coordinates](operations.md#the-cartesian-frame-of-a-setting), such as the
pole of a face in a stereogram or the normal of a surface, has the position of the points on it. It is
decided by the distance of its unit vector from an axis or a mirror plane, as its [site
symmetry](own-groups.md#cartesian-directions) is, so that the two always agree; a point is decided by
the difference of its coordinates in the basis, and near the tolerance its answer can be another. In
the example a direction 0.1° from the threefold axis, a distance of 0.0017, is general within 10⁻⁵, and
within 0.01 on the axis.

```{example} point_group_positions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`wyckoff_positions()` gives a slice of `WyckoffPosition<N>`, whose methods are `letter()`,
`multiplicity()`, `site_symmetry_symbol()`, `coordinates()`, each a `Coordinates<N>` written by
`Display`, and `site_symmetry_operations()`. A point is a `Vector<Rational, N>`, exact, or a
`Vector<f64, N>`; `wyckoff_position(point)`, `site_symmetry(point)` and `orbit(point)` take it.
`cartesian_wyckoff_position(direction)` takes a Cartesian direction, and
`cartesian_wyckoff_position_with(direction, tolerance)` a `Tolerance<Directions>` as well.
````

````{tab-item} Python
:sync: python

`wyckoff_positions()` gives a list of {py:class}`~symcrys.WyckoffPosition`, whose methods are
`letter()`, `multiplicity()`, `site_symmetry_symbol()`, `coordinates()`, each a
{py:class}`~symcrys.Coordinates` written by `str()`, and `site_symmetry_operations()`. A point is
a sequence of `int` or `Fraction`, exact, or of `float`; `wyckoff_position(point)`,
`site_symmetry(point)` and `orbit(point)` take it, and give points as NumPy arrays.
`cartesian_wyckoff_position(direction)` takes a Cartesian direction, with the keyword `tolerance`.
````

````{tab-item} TypeScript
:sync: typescript

`wyckoffPositions()` gives an array of `WyckoffPosition`, whose methods are `letter()`,
`multiplicity()`, `siteSymmetrySymbol()`, `coordinates()`, each a `Coordinates` written by
`toString()`, and `siteSymmetryOperations()`. A point is an array of `Rational`, exact, or of
`number`; `wyckoffPosition(point)`, `siteSymmetry(point)` and `orbit(point)` take it.
`cartesianWyckoffPosition(direction)` takes a Cartesian direction, with the option `{ tolerance }`.
````
`````

## The point groups of the frieze groups

The point group of a frieze group is a plane point group. symcrys gives it as the setting of the
plane point group whose operations are the linear parts of the frieze group, not as a group of its
own: the point group of `p11m` and of `p11g`, with the reflection x,−y, is `m` in its setting `11m`;
that of `p1m1`, with the reflection −x,y, is `m` in its standard setting. The settings are stated in
the conventions, ["Settings"](conventions.md#settings), and [the map from a group with translations
to its point group](groups-with-translations.md#the-point-group-as-a-map) at <a
href="rust/symcrys/struct.Setting.html#method.point_group">the point group of a setting</a>.

```{example} frieze_point_groups
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`point_group()` of a setting of a frieze group or a plane group gives a `Setting<PlanePointGroup>`,
of a line group a `Setting<LinePointGroup>`.
````

````{tab-item} Python
:sync: python

`point_group()` of a setting of a frieze group or a plane group gives a `Setting` of a
`PlanePointGroup`, of a line group one of a `LinePointGroup`.
````

````{tab-item} TypeScript
:sync: typescript

`pointGroup()` of a setting of a frieze group or a plane group gives a `Setting<PlanePointGroup>`,
of a line group a `Setting<LinePointGroup>`.
````
`````

The results in the reference of each language:

| Result            | Rust                                                                     | Python                               | TypeScript                                                      |
| ----------------- | ------------------------------------------------------------------------ | ------------------------------------ | --------------------------------------------------------------- |
| Site symmetry     | <a href="rust/symcrys/struct.SiteSymmetry.html">`SiteSymmetry`</a>       | {py:class}`~symcrys.SiteSymmetry`    | <a href="ts/classes/SiteSymmetry.html">`SiteSymmetry`</a>       |
| Identified group  | <a href="rust/symcrys/struct.Identified.html">`Identified`</a>           | {py:class}`~symcrys.Identified`      | <a href="ts/classes/Identified.html">`Identified`</a>           |
| Entry of an orbit | <a href="rust/symcrys/struct.OrbitEntry.html">`OrbitEntry`</a>           | {py:class}`~symcrys.OrbitEntry`      | <a href="ts/classes/OrbitEntry.html">`OrbitEntry`</a>           |
| Crystal form      | <a href="rust/symcrys/struct.CrystalForm.html">`CrystalForm`</a>         | {py:class}`~symcrys.CrystalForm`     | <a href="ts/classes/CrystalForm.html">`CrystalForm`</a>         |
| Symmetry element  | <a href="rust/symcrys/struct.SymmetryElement.html">`SymmetryElement`</a> | {py:class}`~symcrys.SymmetryElement` | <a href="ts/classes/SymmetryElement.html">`SymmetryElement`</a> |
| Wyckoff position  | <a href="rust/symcrys/struct.WyckoffPosition.html">`WyckoffPosition`</a> | {py:class}`~symcrys.WyckoffPosition` | <a href="ts/classes/WyckoffPosition.html">`WyckoffPosition`</a> |

## Sources

- **Crystal forms, face symmetry and eigensymmetry:** ITA 2016 § 3.2.1.2.2 (pp. 722–723); the types
  of crystal forms, Table 3.2.1.3 (pp. 724–726), and their number, p. 728.
- **The forms and Wyckoff positions of each group:** ITA 2016 Tables 3.2.3.1 (the plane,
  pp. 742–744) and 3.2.3.2 (space, pp. 745–769).
- **Polar directions:** ITA 2016 § 3.2.2.1.4 and Table 3.2.2.2 (p. 739).
- **Symmetry elements:** ITA 2016 § 1.2.3 (pp. 20–21); those of the example, ITA 2006, p. 540
  (P3̄m1).
- **The space groups of α-quartz:** ITA 2016, p. 33.
- **The point groups of the frieze groups:** ITC Vol. E Table 1.2.1.3 (p. 6) and pp. 34–36.

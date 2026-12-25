# Groups of your own

A group need not come from the catalogue by its key. The operations of a group typed in from a
table, written by another program or found in a pattern make a group as well: symcrys closes them,
identifies the group as far as the catalogue has it, and answers questions about points, directions
and faces in the coordinates in which they are given. There are two kinds of such groups, by the
form of the operations:

- `AffineGroup`, a group of operations (W, w) in the basis of a lattice, with integer matrices W and
  fractions w, is exact, and nothing about it depends on a tolerance but a point given in floating
  point;
- `CartesianGroup`, a group of orthogonal matrices in a Cartesian frame, has no translations; it is
  given in floating point and made exact within a tolerance.

## A list of operations and its lattice

The operations of an `AffineGroup` are those of a line, a plane or a space group, by their dimension
1, 2 or 3, in a basis whose vectors are translations of the group. All translations by whole basis
vectors belong to the group without being listed, and an operation stands for its class modulo them,
as a triplet of the general position does. The lattice always has as many independent translations
as the space has dimensions: the operations of a layer group are read as those of a space group,
with the translations along the third direction that the layer group does not have. The operations
of an `AffineGroup` carry no time reversal; how a magnetic space group is given by its operations is
shown in [Magnetic point groups, "The magnetic point group of a
crystal"](magnetic-point-groups.md#the-magnetic-point-group-of-a-crystal).

The list may be the whole group or any operations that generate it. It is complete where it is
closed under products, each operation once modulo the lattice; the group then keeps its order, so
that the indices in its results are those of the list. Any other list is a list of generators: the
group is closed from it, which is no error, and says that the list is not complete. Where every
operation was meant to be listed, that tells of a mistake.

The example types in the general position of P4₂/mnm, 16 operations of the point group 4/mmm
(ITA 2006, p. 469). With `x` in the place of `x+1/2` in its operation (3), the list generates the
translations by a/2 and b/2 as well, and with them 4 · 16 operations. The point group does not show
the mistake: the linear parts are the same.

```{example} general_position_of_a_list
```

A complete list is a group, but not necessarily the group that was meant. The printed tables give
the centring translations of a centred group once, above its triplets, and leave it to the reader to
add them to each; the triplets by themselves are often a group of their own: the four of c2mm are
complete, and are the group p2mm. In space, where the space group is not identified, nothing but the
number of operations tells: the four triplets of C2/m make a complete group of four. The centring
translation is an operation of the list, `x+1/2,y+1/2` for c2mm. The list is then right, but not
complete: it is a list of generators, since the products of the centring translation with the
triplets are not listed. The check is the number of operations of the group: it is the multiplicity
of the general position, eight in both groups.

```{example} forgotten_centring
```

The generators that ITA selects are a shorter list. The translations by the basis vectors, printed
among them, are left out, the centring translation is not. The operations that a list generates
begin with the identity and the operations of the list; the products follow. The example closes
P4₂/mnm from (2), (3), (5) and (9), and Ia3̄d from t(1/2,1/2,1/2), (2), (3), (5), (13) and (25). In
the centred group each linear part belongs to two operations, which differ by the centring
translation: the inversion is the linear part of the inversions through 0,0,0 and 1/4,1/4,1/4. The
map onto the linear parts is that of a setting, shown in [Groups with translations, "The point group
as a map"](groups-with-translations.md#the-point-group-as-a-map).

```{example} generators_of_a_list
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`AffineGroup::new(&operations)` takes a slice of `AffineOp<N>`, each read by `str::parse` or made
from its parts. The group answers `operations()`, the list as given; `is_complete()`;
`reduced_operations()`, the operations modulo the lattice, their translation parts in [0, 1);
`point_group_map()`, a `&PointGroupMap<N>`, which answers the questions of directions and faces; and
`describe_operations()`, what each of the reduced operations is.
````

````{tab-item} Python
:sync: python

{py:class}`~symcrys.AffineGroup` is made from a list of operations with a translation part, each
read by `SymOp.parse(text, affine=True)` or made from its parts. It answers `operations()`, the
list as given; `is_complete()`; `reduced_operations()`, the operations modulo the lattice, their
translation parts in [0, 1); `point_group_map()`, a {py:class}`~symcrys.PointGroupMap`, which
answers the questions of directions and faces; and `describe_operations()`, what each of the
reduced operations is.
````

````{tab-item} TypeScript
:sync: typescript

`new AffineGroup(operations)` takes an array of operations with a translation part, each read by
`SymOp.parse(text, { affine: true })` or made from its parts. The group answers `operations()`, the
list as given; `isComplete()`; `reducedOperations()`, the operations modulo the lattice, their
translation parts in [0, 1); `pointGroupMap()`, a `PointGroupMap`, which answers the questions of
directions and faces; and `describeOperations()`, what each of the reduced operations is.
````
`````

### Operations written by another program

Another program often gives the operations of a space group as integer matrices with translations in
floating point, or as triplets with decimals. Both are read as the fractions they stand for, by the
rule of [Operations and changes of coordinates, "The text of an
operation"](operations.md#the-text-of-an-operation), and then make a group as any other list does.
The example gives the six operations of P3₁21 in both ways, with 1/3 and 2/3 computed in double
precision and rounded to three decimals: both lists are complete, and are the same group.

A third written to two decimals, 0.33, is refused, and so is 0.337, which stands for no such
fraction. The translation is then taken from the program with more decimals, or written as the
fraction that is meant, `z+1/3`. A fraction is taken exactly as it is written: with 33/100 in the
place of 1/3, three screw rotations of P3₁21 are a translation by 99/100 of c, and the list
generates more operations than symcrys takes ([What is refused of a
list](#what-is-refused-of-a-list)).

```{example} group_from_decimals
```

Operations with translations in a Cartesian frame, which carry x to Rx + t, are first described in
the basis of the lattice, a step that is the caller's: with the basis vectors as the columns of B,
the matrix is W = B⁻¹RB, whose entries are integers up to rounding, and the translation w = B⁻¹t,
which is read as above.

## The point group of a list

The linear parts of a list are the operations of a point group, and in one, two and three
dimensions every such group is one of the catalogue: a point group of the line, a plane point group
or a crystal class. It is identified by four things:

- its key;
- its setting, where the operations are those of a setting of the catalogue;
- a change of coordinates from the standard setting, which carries the operations of the standard
  setting onto those of the list, whether they are those of a setting or not;
- for each operation, the index of the operation of the standard setting that the change carries
  onto it.

A list of point operations is identified in the same way, each with the translation part zero, which
a triplet such as `y,-x,-z` has where it is read as an operation of a group with translations. The
example identifies the operations of 4̄m2 as a setting of 4̄2m, whose axes a − b and a + b lie at
45° to those of the standard setting, and pairs the operations of the two: the reflection x,−y,z of
the list is −y,−x,z of the standard setting.

Its second list holds three operations of m3̄m in the basis (b + c)/2, (a + c)/2, (a + b)/2, a
primitive cell of the lattice cF ([Lattices and the classifications](lattices.md)): the threefold
rotation z,x,y, the fourfold rotation about c, which is −y,x,z in the cubic axes, and the inversion.
The group they generate has the key and the 48 operations of the class, but no setting, since the
one setting of m3̄m has cubic axes. The change gives the basis vectors of a primitive cell in cubic
axes, and its inverse the cubic axes in the basis of the list. The basis vectors printed are those
above turned by 90° about b, an operation of m3̄m, so that the operations of the list are the same
in both bases; which of such equivalent changes symcrys gives is stated in the complete conventions,
["Groups of a list of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-a-list-of-operations).

```{example} point_group_of_a_list
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`point_group()` gives an `Identified<K, N>`, with `K` the key type of the point groups of the
dimension: `key()`, `setting()`, an `Option<Setting<K>>`, `change_from_standard()`, a
`&CoordinateChange<N>`, and `correspondence()`, a slice of indices counted from 0, in the order of
the operations of `point_group_map()`.
````

````{tab-item} Python
:sync: python

`point_group()` gives an {py:class}`~symcrys.Identified`: `key()`, `setting()`, a
{py:class}`~symcrys.Setting` or `None`, `change_from_standard()`, a
{py:class}`~symcrys.CoordinateChange`, and `correspondence()`, a list of indices counted from 0, in
the order of the operations of `point_group_map()`.
````

````{tab-item} TypeScript
:sync: typescript

`pointGroup()` gives an `Identified`: `key()`, `setting()`, a `Setting` or `undefined`,
`changeFromStandard()`, a `CoordinateChange`, and `correspondence()`, an array of indices counted
from 0, in the order of the operations of `pointGroupMap()`.
````
`````

### Through the standard setting

The correspondence tells which printed operation each operation of the list is, and the change is
the way to what the catalogue knows of the point group. Its inverse carries a direction or a face of
the list to the standard setting, to the indices in which the setting describes the crystal forms. A
point it carries there only where the list is one of point operations: then the position found is
that of the point in the point group. The points of a space group have no such way; those of a plane
group go by the change that `space_group()` finds, [below](#the-plane-group-of-a-list). Where the
list has a setting, that setting can be asked at once.

The example carries a point and a face of the primitive basis of m3̄m to the cubic axes. The point
1/2,0,0 is 1/4,1/4,0 there and lies in the position 12c, m.m2. The face (100) has the face symmetry
3m, and the eight faces equivalent to it are {111} in cubic axes, those of the octahedron.

```{example} list_in_the_standard_setting
```

## Points under a list

The site symmetry and the orbit of a point are those of [Groups with translations, "The site
symmetry of a point"](groups-with-translations.md#the-site-symmetry-of-a-point), for a space group
as well: the operations that keep the point, each with the lattice translation that makes it keep
it, the multiplicity, the point group of the site, and the images modulo the lattice. A point in
floating point is set onto the most special site within a tolerance ([Groups with translations,
"Points in floating point"](groups-with-translations.md#points-in-floating-point)). The example asks
for three points of P4₂/mnm, which lie in its positions 2a m.mm, 4d 4̄.. and 4f m.2m (x,x,0).

```{example} points_of_a_list
```

Letters of Wyckoff positions, an asymmetric unit and a list of symmetry elements belong to the
settings of the catalogue; an `AffineGroup` has none.

The points of a list of point operations are taken modulo the lattice as well. In the example of the
section above, the point 1/2,0,0 has the multiplicity 6 under the list and 12 in the point group:
the inversion carries it to −1/2,0,0, the same point modulo the lattice, and so keeps it. The points
of a point group, whose lattice has rank 0, are asked of its setting ([Point groups, "Wyckoff
positions"](point-groups.md#wyckoff-positions)).

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`site_symmetry(x)` and `orbit(x)` take a point as a `Vector<Rational, N>` or a `Vector<f64, N>`, the
second also with a `Tolerance<Points>`, as `site_symmetry_with` and `orbit_with`. The indices in
their results refer to `reduced_operations()`.
````

````{tab-item} Python
:sync: python

`site_symmetry(x)` and `orbit(x)` take a point as a sequence of `Fraction` or `int`, or of `float`
with the keyword `tolerance`. The indices in their results refer to `reduced_operations()`.
````

````{tab-item} TypeScript
:sync: typescript

`siteSymmetry(x)` and `orbit(x)` take a point as an array of `Rational`, or of `number` with the
option `{ tolerance }`. The indices in their results refer to `reducedOperations()`.
````
`````

## The plane group of a list

The catalogue has the line groups and the plane groups, so that a list of one or two dimensions is
identified as a whole: with its key, its setting where the operations are those of the catalogue, a
change of coordinates (P, p) from the standard setting, and the correspondence of the operations.
The origin p may be any. The basis is that of a conventional cell of the lattice, or another that a
matrix P of determinant 1 with the entries −1, 0 and 1 leads to from it (the complete conventions,
["Groups of a list of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-a-list-of-operations)).
The catalogue has no rod, layer or space groups: of a list of three dimensions the point group is
identified and the points are answered, and the space group is no question of it.

The example describes a pattern with a mirror line along a through the origin and a twofold point at
0,1/4. It is p2mg, whose standard setting has a twofold point in the origin and the mirror line
1/4,y. The change `b,-a;1/4,0` says how the axes and the origin of the pattern lie in those of the
standard setting: a along b, b along −a, and the origin at 1/4,0. By the inverse of the change, a
point of the pattern is described in the standard setting, which knows its Wyckoff position: a point
on the mirror line lies in 2c `.m.`, the twofold point in 2a `2..`.

```{example} plane_group_of_a_list
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`space_group()` of an `AffineGroup<1>` or an `AffineGroup<2>` gives an `AffineIdentified<K, N>` of a
`LineGroup` or a `PlaneGroup`, with the methods of `Identified`; `correspondence()` is in the order
of `reduced_operations()`. An `AffineGroup<3>` has no such method.
````

````{tab-item} Python
:sync: python

`space_group()` gives an {py:class}`~symcrys.AffineIdentified` of a `LineGroup` or a `PlaneGroup`,
with the methods of `Identified`; `correspondence()` is in the order of `reduced_operations()`. Of
a list of three dimensions it raises `ValueError`.
````

````{tab-item} TypeScript
:sync: typescript

`spaceGroup()` gives an `AffineIdentified` of a `LineGroup` or a `PlaneGroup`, with the methods of
`Identified`; `correspondence()` is in the order of `reducedOperations()`. Of a list of three
dimensions it throws a `RangeError`.
````
`````

## What is refused of a list

A list is refused as a group where its operations generate more than 240 modulo the lattice, more
than any space group has in its conventional cell, 192 at most (the complete conventions,
["Bounds"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#bounds)):
where they generate infinitely many, as the shear x+y,y does, or translations by a very small part
of a basis vector. In the basis of a supercell a space group has more operations, since the
translations of the smaller cell count too: Pm3̄m in a cell of twice the edges has 8 · 48 = 384 and
is refused. Its operations are then given in the conventional cell. A group is refused as a plane
group where no matrix P of the kind above leads to its basis: −x,−y and y,x are operations of c2mm
in a primitive basis, of which the point group is found and the plane group is not. In the centred
cell, with the centring translation in the list, it is.

```{example} list_refusals
```

## Matrices in a Cartesian frame

Another program often gives the operations of a point group as orthogonal matrices, those of its
rotations, reflections and rotoinversions, in a Cartesian frame and to a few decimals. A
`CartesianGroup` of one, two or three dimensions takes them, all or some that generate the group. It
has no translations; operations with translations are described in the basis of their lattice, as
[above](#operations-written-by-another-program). Each matrix must be orthogonal within a tolerance,
10⁻⁵ per entry by default, which matrices written to six decimals keep. They are closed into a group
within the tolerance and replaced by the nearest exact group, to which every further question is
put; how this is done is stated in the complete conventions,
["Tolerances"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#tolerances).

The point group is identified in the Cartesian frame of the catalogue ([Operations and changes of
coordinates, "The Cartesian frame of a setting"](operations.md#the-cartesian-frame-of-a-setting)):
its setting is given where the matrices are those of a setting in that frame. In the place of the
change of coordinates stands the orientation, a rotation matrix R that turns the standard setting
onto the group, and the correspondence tells for each matrix given, not for each operation of the
group made exact, which operation of the standard setting R turns onto it.

The example makes the group 32 from a threefold and a twofold rotation in three frames. With the
threefold axis along z and the twofold axis along x, the frame of ITC Vol. D, it is the setting
`321`; with the twofold axis along y the setting `312`; with the threefold axis along x it has no
setting. The first and the last column of R, the images of x ∥ a and z ∥ c, tell where the axes of
the standard setting lie: in the third frame c along −x, and a, the direction of a twofold axis of
`321`, along one of the twofold axes of the group.

Unlike the change of a list, which is that of the setting where there is one, the orientation always
refers to the standard setting, and it need not be the identity where the group has a setting: in
the first frame R turns c onto −z and a onto another of the twofold axes, one of several rotations
that carry the group onto itself, so that the threefold rotation given is −x+y,−x,z of the standard
setting, by −120° about c. The orientation is needed where there is no setting; its rule is in the
complete conventions, ["Groups of a list of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#groups-of-a-list-of-operations).

The last lines show the group made exact: 0.866025 has become √3/2, and the matrix given moves a
unit vector by up to 4 · 10⁻⁷ from where the exact one moves it.

```{example} cartesian_matrices
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CartesianGroup::new(&operations)` takes a slice of `CartesianOp<N, T>`, each made by
`CartesianOp::new(matrix, time_reversal)` with `NonMagnetic` or `Magnetic` as its time reversal, and
`CartesianGroup::new_with(&operations, tolerance)` a `Tolerance<Operations>` as well. The group
answers `operations()`, the list as given; `exact_operations()`; `tolerance()`; `max_deviation()`,
the largest change of an entry in making the group exact, and `operator_deviation()`, how far a
matrix given moves a unit vector from where the exact one moves it; `describe_operations()`, what
each operation given is, refused where one of them is fivefold; and `point_group()`, an
`Option<CartesianIdentified<K, N>>` with `key()`, `setting()`, `orientation()` and
`correspondence()`. With `Magnetic` it gives a `MagneticPointGroup`, for `N` = 3 only. In space the
group also answers `tensor_form(spec)`, `allows_property(property)` and `allowed_properties()`, the
subject of [Property tensors](tensors.md).
````

````{tab-item} Python
:sync: python

`CartesianGroup(operations, tolerance=…)` is made from a list of {py:class}`~symcrys.CartesianOp`,
each made by `CartesianOp(matrix)` or, for a magnetic group, `CartesianOp(matrix, time_reversal=…)`.
The group answers `operations()`, the list as given; `exact_operations()`; `tolerance()`;
`max_deviation()`, the largest change of an entry in making the group exact, and
`operator_deviation()`, how far a matrix given moves a unit vector from where the exact one moves
it; `describe_operations()`, what each operation given is, refused where one of them is fivefold;
and `point_group()`, a {py:class}`~symcrys.CartesianIdentified` or `None`, with `key()`,
`setting()`, `orientation()` and `correspondence()`. With a time reversal it gives a
`MagneticPointGroup`, in space only; in the plane and on the line it raises `ValueError`. In space
the group also answers `tensor_form(spec)`, `allows_property(property)` and `allowed_properties()`,
the subject of [Property tensors](tensors.md).
````

````{tab-item} TypeScript
:sync: typescript

`new CartesianGroup(operations, { tolerance })` takes an array of `CartesianOp`, each made by
`new CartesianOp(matrix)` or, for a magnetic group, `new CartesianOp(matrix, { timeReversal })`. The
group answers `operations()`, the list as given; `exactOperations()`; `tolerance()`;
`maxDeviation()`, the largest change of an entry in making the group exact, and
`operatorDeviation()`, how far a matrix given moves a unit vector from where the exact one moves it;
`describeOperations()`, what each operation given is, refused where one of them is fivefold; and
`pointGroup()`, a `CartesianIdentified` or `undefined`, with `key()`, `setting()`, `orientation()`
and `correspondence()`. With a time reversal it gives a `MagneticPointGroup`, in space only; in the
plane and on the line it throws a `RangeError`. In space the group also answers `tensorForm(spec)`,
`allowsProperty(property)` and `allowedProperties()`, the subject of [Property tensors](tensors.md).
````
`````

## Cartesian directions

A `CartesianGroup` says whether it is centrosymmetric, polar or enantiomorphic, and answers for a
Cartesian direction, any vector but zero, its site symmetry and its orbit, a set of unit vectors.
Its indices refer to the operations made exact. In the example, 32 is enantiomorphic and not polar,
and 3m, with a mirror plane normal to x, polar and not enantiomorphic. The direction x along a
twofold axis of 32 has an orbit of three, z along the threefold axis one of two; in 3m the direction
y in a mirror plane has an orbit of three, and the polar direction z is alone. They are the
multiplicities of the positions x,0,0 and 0,0,z of `321` and x,−x,z and 0,0,z of `3m1`.

A direction is compared with the symmetry elements within a tolerance of its own, the distance of
its unit vector from the element. The direction 0.001,0,1 lies 10⁻³ from the threefold axis: within
the default tolerance, 10⁻⁵, it is a general direction with six images; within 10⁻² it is set onto
the axis (the conventions, ["Tolerances"](conventions.md#tolerances)).

```{example} directions_of_matrices
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`is_centrosymmetric()`, `is_polar()` and `is_enantiomorphic()` of a group; `site_symmetry(v)` and
`orbit(v)` of a direction `Vector<f64, N>`, and with a `Tolerance<Directions>` as
`site_symmetry_with` and `orbit_with`. `point_group()` of the site symmetry gives an
`Option<CartesianIdentified<K, N>>` in a `Result`.
````

````{tab-item} Python
:sync: python

`is_centrosymmetric()`, `is_polar()` and `is_enantiomorphic()` of a group; `site_symmetry(v)` and
`orbit(v)` of a direction, a sequence of numbers, with the keyword `tolerance`. `point_group()` of
the site symmetry gives a {py:class}`~symcrys.CartesianIdentified` or `None`.
````

````{tab-item} TypeScript
:sync: typescript

`isCentrosymmetric()`, `isPolar()` and `isEnantiomorphic()` of a group; `siteSymmetry(v)` and
`orbit(v)` of a direction, an array of numbers, with the option `{ tolerance }`. `pointGroup()` of
the site symmetry gives a `CartesianIdentified` or `undefined`.
````
`````

## What is refused of matrices

The rotations of a space group can only have the orders 1, 2, 3, 4 and 6, since they map a lattice
onto itself. A `CartesianGroup` also takes rotations of the order 5, which occur in the icosahedral
groups 235 and m3̄5̄: such a group has site symmetries and orbits, but it is no point group of the
catalogue. A mirror plane normal to a fivefold axis is refused, since the rotation by 72° combined
with it is the inversion times a rotation of the order 10. A rotation of any other order is refused,
and so are:

- matrices that generate such a rotation, and often infinitely many: a fourfold axis along z
  and a threefold axis along x generate a rotation by arccos(−3/4), about 138.6°;
- a matrix that is not orthogonal within the tolerance, such as a rotation by 120° written with
  0.866, whose first column has the squared length 0.999956; with a tolerance of 0.001 it is taken;
- a tolerance of the operations of √2/6 ≈ 0.236 or more, which could not tell two operations of a
  group apart;
- a tolerance of a direction below the deviation of the matrices given from the exact ones, within
  which they do not decide whether a direction lies on an axis;
- the zero vector as a direction;
- the description of a fivefold operation, which is no crystallographic one.

The kinds of tolerance, their bounds and how one is chosen are the subject of [Numbers, tolerances
and errors, "Tolerances"](numbers.md#tolerances).

```{example} matrix_refusals
```

The groups of this chapter and their results in the reference of each language:

| Result                      | Rust                                                                             | Python                                   | TypeScript                                                              |
| --------------------------- | -------------------------------------------------------------------------------- | ---------------------------------------- | ----------------------------------------------------------------------- |
| Group in a lattice basis    | <a href="rust/symcrys/struct.AffineGroup.html">`AffineGroup`</a>                 | {py:class}`~symcrys.AffineGroup`         | <a href="ts/classes/AffineGroup.html">`AffineGroup`</a>                 |
| Map onto its point group    | <a href="rust/symcrys/struct.PointGroupMap.html">`PointGroupMap`</a>             | {py:class}`~symcrys.PointGroupMap`       | <a href="ts/classes/PointGroupMap.html">`PointGroupMap`</a>             |
| Its point group, identified | <a href="rust/symcrys/struct.Identified.html">`Identified`</a>                   | {py:class}`~symcrys.Identified`          | <a href="ts/classes/Identified.html">`Identified`</a>                   |
| Its plane or line group     | <a href="rust/symcrys/struct.AffineIdentified.html">`AffineIdentified`</a>       | {py:class}`~symcrys.AffineIdentified`    | <a href="ts/classes/AffineIdentified.html">`AffineIdentified`</a>       |
| Cartesian operation         | <a href="rust/symcrys/struct.CartesianOp.html">`CartesianOp`</a>                 | {py:class}`~symcrys.CartesianOp`         | <a href="ts/classes/CartesianOp.html">`CartesianOp`</a>                 |
| Cartesian group             | <a href="rust/symcrys/struct.CartesianGroup.html">`CartesianGroup`</a>           | {py:class}`~symcrys.CartesianGroup`      | <a href="ts/classes/CartesianGroup.html">`CartesianGroup`</a>           |
| Its point group, identified | <a href="rust/symcrys/struct.CartesianIdentified.html">`CartesianIdentified`</a> | {py:class}`~symcrys.CartesianIdentified` | <a href="ts/classes/CartesianIdentified.html">`CartesianIdentified`</a> |

## Sources

- **The space groups of the examples:** ITA 2006, pp. 169 (C2/m), 469 (P4₂/mnm), 511 (P3₁21) and
  717 (Ia3̄d); the plane groups, ITA 2016, pp. 182 (p2mg) and 184 (c2mm).
- **The centring translations of a general position:** ITA 2016, p. 161.
- **The point groups, their forms and positions:** ITA 2016 Table 3.2.3.2 (pp. 745–769); polar and
  enantiomorphic classes, Table 3.2.2.1 (p. 738); the icosahedral groups, § 3.2.1.4.2 (p. 733).
- **The orders of the rotations of a lattice:** ITA 2016 § 1.3.3 (p. 29).
- **The cells of the lattices:** ITA 2016 Tables 1.5.1.1 (p. 77) and 2.1.1.1 (p. 143).
- **The frame of the class 32:** ITC Vol. D § 1.1.4.10.4.4 (p. 25).

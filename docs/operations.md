# Operations and changes of coordinates

A symmetry operation maps every point onto an image; a change of coordinates describes the same
points, directions and operations in another coordinate system. Both are a matrix with a column,
exact and in the basis of a lattice, and both are types of their own: the operations of a
[setting](settings.md) are such operations, and [its change from the standard
setting](settings.md#the-change-from-the-standard-setting) is such a change.

## Operations

An operation (W, w) carries the point x to Wx + w: W is its linear part, an integer matrix of
determinant 1 or −1, and w its translation part, a column of fractions. It has the dimension of its
space, 1, 2 or 3. A point operation, an operation of a [point group](point-groups.md), has no
translation part, and carries x to Wx; an operation of a [group with
translations](groups-with-translations.md) always has one, also where it is zero. An operation of a
[magnetic group](magnetic-point-groups.md) tells besides whether it is combined with time reversal.
An operation thus has up to three parts: the linear part always, a translation part and a
time-reversal part or not.

```{example} operation_parts
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`SymOp<N, T, W>` is an operation of dimension `N` whose time-reversal part `T` is `NonMagnetic`, the
default, or `Magnetic`, and whose translation part `W` is `()` or a `Vector<Rational, N>`; the
aliases `PointOp<N, T>` and `AffineOp<N, T>` name an operation without and with a translation part.
It is made by `SymOp::new(linear, translation, time_reversal)` or, for the identity, by
`SymOp::identity()`, and answers `linear_part()`, `translation_part()`, `time_reversal()` and
`has_time_reversal()`.
````

````{tab-item} Python
:sync: python

A {py:class}`~symcrys.SymOp` is made from its parts, `SymOp(linear, translation, time_reversal=…)`,
where a part that is left out does not exist: without `translation` it is a point operation, without
`time_reversal` an operation of a group without time reversal. The identity is
`SymOp.identity(dimension, affine=…, magnetic=…)`. An operation answers `linear_part()`, an array of
integers, `translation_part()`, an array of `Fraction` or `None`, `time_reversal()`, a `bool` or
`None`, and `has_time_reversal()`. The aliases `PointOp` and `AffineOp` name the types without and
with a translation part.
````

````{tab-item} TypeScript
:sync: typescript

A `SymOp` is made from its parts, `new SymOp(linear, translation, { timeReversal })`, where a part
that is left out does not exist: without `translation` it is a point operation, without
`timeReversal` an operation of a group without time reversal. The identity is
`SymOp.identity(dimension, { affine, magnetic })`. An operation answers `linearPart()`, an array of
rows, `translationPart()`, an array of `Rational` or `undefined`, `timeReversal()`, a `boolean` or
`undefined`, and `hasTimeReversal()`. The types `PointOp` and `AffineOp` name the operations without
and with a translation part.
````
`````

### The text of an operation

An operation is written as the triplet of a general position, the coordinates of the image of the
point x, y, z: `-y,x-y,z+1/3`, in the plane of x, y, on the line of x. It is read in this form and
in the spellings of printed tables and of typesetting, with an overbar over its letter, with spaces,
and with the terms of a coordinate in any order. An operation of a magnetic group adds the image of
the magnetic moment `[u,v,w]` after its coordinates ([Magnetic point groups, "Operations with time
reversal"](magnetic-point-groups.md#operations-with-time-reversal)). The forms that are written and
read are stated in the complete conventions, ["Text form of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#text-form-of-operations).

The text gives the dimension of the operation, and the program says which parts it reads: `x,y,z` is
the identity of a point group and of a group with translations. A text with other parts is refused.

```{example} operation_text
```

Other programs write the translation part in decimals, or return it as floating-point numbers beside
the matrix. Both are read as the fractions they stand for: a component of the translation part is a
multiple of 1/24, given exactly, as 0.5, or rounded to three decimals or more, so that 0.333 and
0.3333333333333333 are 1/3. Any other number is refused, and such a translation is written as a
fraction, `x+1/10`. A constant term that is zero may be written, `y+0.000`. The operation holds the
fractions, and writes them. The reasons for 24 and for the three decimals are stated in the complete
conventions, ["Translations written as
decimals"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#translations-written-as-decimals).

```{example} operations_in_decimals
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The type that is read states the parts and the dimension: `"-x,-y,z+1/2".parse::<AffineOp<3>>()`,
`"y,x".parse::<PointOp<2>>()`, and with `Magnetic` as the second parameter an operation of a
magnetic group. A text with other parts is `Err(Error::Parse { input, expected, .. })`.
`AffineOp::read(linear, translation, time_reversal)` takes an integer matrix and a `Vector<f64, N>`;
a component that is no such fraction is `Error::NotWrittenTranslation`.
````

````{tab-item} Python
:sync: python

`SymOp.parse(text)` reads a point operation, `SymOp.parse(text, affine=True)` one with a translation
part, and `magnetic=True` an operation of a magnetic group. A text with other parts raises
`ParseError`, whose message says how the text is read. `SymOp.read(linear, translation)`, with
`time_reversal=…` for an operation of a magnetic group, takes an array of integers and one of
`float`; a component that is no such fraction raises `NotWrittenTranslationError`.
````

````{tab-item} TypeScript
:sync: typescript

`SymOp.parse(text)` reads a point operation, `SymOp.parse(text, { affine: true })` one with a
translation part, and `{ magnetic: true }` an operation of a magnetic group. A text with other parts
throws a `SymcrysError` of the kind `'Parse'`, whose message says how the text is read.
`SymOp.read(linear, translation)`, with `{ timeReversal }` for an operation of a magnetic group, takes
integers and numbers; a component that is no such fraction throws one of the kind
`'NotWrittenTranslation'`.
````
`````

### The operations of a setting

A [setting](settings.md) gives its operations and its generators as such operations: of a point
group all of them, of a [group with translations](groups-with-translations.md) one for each class
modulo the lattice translations of its axes, a centred group with its centring translations. Both
lists have a fixed order. For a setting that ITC prints, the operations keep the numbers (1), (2), …
of the general position there, and the generators are those that ITC selects, without the identity
and the lattice translations of the axes: (2), (3) and (5) for the plane group `p4gm`. A crystal
class has no selected generators of its own; it takes the linear parts of those of its symmorphic
space group with a primitive cell in the axes of the setting: `-42m` from P4̄2m, again (2), (3) and
(5), and `32` with rhombohedral axes from R32. The rules are stated in the complete conventions, of
the order in ["Operations and their
order"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#operations-and-their-order),
of the generators, also for a setting that is not printed, in
["Settings"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#settings).

```{example} operations_of_a_setting
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`operations()` and `generators()` of a setting give slices: of `PointOp<N, T>` for a point group,
with `T` = `Magnetic` for a magnetic one, of `AffineOp<N>` for a group with translations.
````

````{tab-item} Python
:sync: python

`operations()` and `generators()` of a setting give lists of {py:class}`~symcrys.SymOp`, without a
translation part for a point group, with one for a group with translations. Those of a magnetic
point group have a time-reversal part.
````

````{tab-item} TypeScript
:sync: typescript

`operations()` and `generators()` of a setting give arrays of `SymOp`, without a translation part
for a point group, with one for a group with translations. Those of a magnetic point group have a
time-reversal part.
````
`````

### Products and inverses

The product of two operations applies the right one first: (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁). In
general the order matters. The operation (W, w) has the inverse (W⁻¹, −W⁻¹w). The example takes the
operations (3) and (5) of the space group P4₂/mnm (ITA 2006, pp. 468–469): (3)(5) is the operation
(8) `-y,-x,-z`, followed by the lattice translation 0,1,1, and (5)(3) is the operation (7) `y,x,-z`,
followed by 0,1,0. A product is given as it is and not reduced modulo the lattice, and so is an
inverse: that of (3) is the operation (4) `y+1/2,-x+1/2,z+1/2`, followed by the lattice translation
−1,0,−1.

```{example} operation_products
```

### Images of points, directions and faces

A point is carried to Wx + w. The translation part does not act on directions and faces: a lattice
direction [uvw] is carried to W[uvw], and a face, whose Miller indices are coordinates in the
reciprocal basis, to (hkl)W⁻¹. So the images of [100] and of (100) under the same threefold rotation
have different indices, [010] and (-110).

```{example} operation_images
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`a.compose(&b)`, the product ab, which applies `b` first; `inverse()`, `point(x)`, `direction(uvw)`
and `face(hkl)`, each in a `Result`: an entry that does not fit in 64 bits is `Error::Overflow`.
`point` takes a `Vector` of `Rational` and answers exactly, or one of `f64`.
````

````{tab-item} Python
:sync: python

`a.compose(b)`, the product ab, which applies `b` first; `inverse()`, `point(x)`, `direction(uvw)`
and `face(hkl)`. `point` answers exactly for `int` and `Fraction`, and in floating point for
`float`. An entry beyond the range of 64-bit integers raises `OverflowError`.
````

````{tab-item} TypeScript
:sync: typescript

`a.compose(b)`, the product ab, which applies `b` first; `inverse()`, `point(x)`, `direction(uvw)`
and `face(hkl)`. `point` answers exactly for an array of `Rational`, and in floating point for one
of `number`. An entry beyond ±(2⁵³ − 1) throws a `SymcrysError` of the kind `'Overflow'`.
````
`````

## What an operation is

An operation is described by its kind and by the data of its Seitz symbol.

### Point operations

A setting of a point group describes its operations, in their order. The kind of a point operation
is the identity, the inversion, a rotation n, a rotoinversion n̄ or a reflection m. Beside the kind,
a description holds

- the number n: that of a rotation n or a rotoinversion n̄, 2 for a reflection, and 1 for the
  identity and the inversion;
- the direction of the axis or, for a reflection, of its normal; in the plane a rotation has a point
  and no axis;
- for n = 3, 4 and 6 the sense, positive or negative, which refers to that direction;
- whether the operation is combined with time reversal, which only an operation of a magnetic group
  can be.

The text of the description is the Seitz symbol, with a prime for time reversal. Two opposite
directions give the same axis, and the sense refers to the one chosen; the setting chooses that of
the Seitz symbols of ITA, by the rule of the conventions, ["Operations"](conventions.md#operations).

```{example} point_operation_descriptions
```

### Operations with a translation part

An operation with a translation part can also be a translation, a screw rotation or a glide
reflection. Its description holds the description of its linear part, the location of its symmetry
element, written in the coordinates of the points of the element (`0,1/2,z` for an axis along c,
`x,1/4,z` for a plane normal to b), and, where the kind has it, the screw or glide vector, the
inversion point of a rotoinversion or the vector of a translation. Of the operations of the example,
the first seven are (2), (3), (5), (9), (11), (13) and (16) of P4₂/mnm, where ITA writes
`4⁺(0,0,1/2) 0,1/2,z` for (3); the eighth is the translation by a.

The location is that of the operation as it is given. Followed by a lattice translation, an
operation can have its element elsewhere, or on the same element another screw or glide vector:
`-x,-y,z+1` is a screw rotation about the axis of `-x,-y,z`, and `-x+1,-y,z` a rotation about
1/2,0,z. In space the element is that of ITA, its coordinates at times written otherwise; the
complete conventions state the rule in ["Axes of
operations"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#axes-of-operations),
"Locations of operations with translations".

The settings of the plane, frieze and line groups describe their operations as well. An operation of
the plane has its symbol too, as ITA prints it for the plane groups: `4+ 0,0`, `m 1/4,y`, `a x,1/4`
for a glide by a/2, `g(1/2,1/2) x,x` for another glide, `t(1/2,1/2)` for a translation. The
operations of a frieze group are written in the same way, `a x,0` where its tables print `g x,0`, and
so are those of a line, `m 0`. The example
describes operations by themselves, without a setting. No symmetry direction then tells the sign of
an axis or a normal: it is the one with its first non-zero component positive. In the plane this
gives the Seitz symbol of ITA, in space at times the opposite axis with the opposite sense:
`z,-x,-y` is `3-_1-11` described by itself, and `3+_-11-1`, as in ITA, described by the setting of
`m-3m`. The axes and normals of the seven operations of P4₂/mnm have a positive first non-zero
component in ITA as well, so that their symbols agree.

```{example} affine_operation_descriptions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`describe_operations()` of a setting of a point group gives a slice of `OperationDescription`, with
the fields `kind`, `n`, `axis`, `sense` and `has_time_reversal`; of a setting of a group with
translations a slice of `AffineOperationDescription`, with `kind`, `linear`, `location`,
`intrinsic_translation`, the screw or glide vector, `inversion_point` and `translation`. A field
that the kind does not have is `None`. `describe()` describes any `AffineOp<N>` without time
reversal, without a setting; the direction of the line of a reflection or glide reflection of the
plane is `line_direction()`, the symbol of an operation of the plane or the line `symbol()`.
````

````{tab-item} Python
:sync: python

`describe_operations()` of a setting of a point group gives a list of
{py:class}`~symcrys.OperationDescription`, with the attributes `kind`, `n`, `axis`, `sense` and
`has_time_reversal`; of a setting of a group with translations a list of
{py:class}`~symcrys.AffineOperationDescription`, with `kind`, `linear`, `location`,
`intrinsic_translation`, the screw or glide vector, `inversion_point` and `translation`. An
attribute that the kind does not have is `None`. `describe()` describes any operation with a
translation part and without a time-reversal part, without a setting; the direction of the line of a
reflection or glide reflection of the plane is `line_direction()`, the symbol of an operation of the
plane or the line `symbol()`. `str()` writes a kind and a sense as in the example.
````

````{tab-item} TypeScript
:sync: typescript

`describeOperations()` of a setting of a point group gives an array of `OperationDescription`, with
the properties `kind`, `n`, `axis`, `sense` and `hasTimeReversal`; of a setting of a group with
translations an array of `AffineOperationDescription`, with `kind`, `linear`, `location`,
`intrinsicTranslation`, the screw or glide vector, `inversionPoint` and `translation`. A property
that the kind does not have is `undefined`. `describe()` describes any operation with a translation
part and without a time-reversal part, without a setting; the direction of the line of a reflection
or glide reflection of the plane is `lineDirection()`, the symbol of an operation of the plane or
the line `symbol()`. `OperationKind.format`,
`AffineOperationKind.format` and `Sense.format` write a kind and a sense as in the example.
````
`````

## Changes of coordinates

A change of the coordinate system is a pair (P, p): the columns of P are the new basis vectors in
the old basis, (a′, b′, c′) = (a, b, c)·P, and p is the new origin in the old coordinates. P is a
matrix of fractions whose determinant is not zero, and p a column of fractions.

### The text of a change

A change is written in the concise notation of ITA: the new basis vectors in the old ones, then the
origin shift, `a-b,a+b,2c;0,0,1/2`. The basis vectors are the columns of P, whereas the coordinates
of an operation are the rows of W. A change is read in this form, and also in its printed variants:
without the shift, which is then 0, in parentheses, with overbars, and with a fraction before each
term. The shift is also read from decimals, `a,b,c;0,0,0.25`, nearly as from [floating-point
numbers](#reading-floating-point-numbers) below; how the two differ is stated under ["Fractions
written to
rounding"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#fractions-written-to-rounding),
"A text and floating point". The basis vectors have no decimals. The forms are stated in the
complete conventions, ["Text form of changes of
coordinates"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#text-form-of-changes-of-coordinates).

```{example} change_text
```

### Composition and inverse

One change followed by another is one change. The second is given in the coordinates that the first
leads to: (P, p) followed by (P′, p′) is (PP′, p + Pp′). Changes are composed from left to right,
the first step first, whereas the product of two operations applies the right one first. A change
whose steps are known is composed of them. The example is worked out in ITA 2016 § 1.5.2.5
(pp. 86–87) as well: germanium telluride, GeTe, is cubic at high temperature, of the space group
`Fm-3m`, and in its ferroelectric phase rhombohedral, of `R3m`, described with hexagonal axes. The
change leads from the cubic cell to its primitive cell, a rhombohedral cell with α = 60°, and from
there to the [triple hexagonal cell R₁](lattices.md#the-cells-of-the-bravais-lattices), obverse
setting, with the origin moved by −1/4,−1/4,−1/4 in the cubic axes, which therefore is the first
step. The inverse, the change back, is (P⁻¹, −P⁻¹p).

```{example} change_composition
```

### Points, directions, faces and cells

With Q = P⁻¹, a point x has the new coordinates Q(x − p), a direction the coefficients Q[uvw] and a
face the coefficients (hkl)P; a cell is changed through its metric tensor G, the scalar products of
its basis vectors, which becomes PᵀGP. Of these, only points depend on the origin shift. The example
describes the cubic phase of GeTe on hexagonal axes: Ge and Te have the coordinates 0,0,1/4 and
0,0,3/4, the direction [111] lies along c, and the metric tensor is that of a hexagonal cell with
a² = a_c²/2 and c² = 3a_c², a_c the edge of the cubic cell.

The coefficients of a direction and of a face are given as the change makes them, in general
fractions and not coprime: the face (111) has the coefficients 0,0,3, three times the indices of the
face (001) of the new cell.

```{example} changed_quantities
```

### Operations

An operation (W, w) is in the new coordinate system the operation with the parts W′ = QWP and w′ =
Q(w + (W − I)p). The example changes operations with a new basis and with a new origin (ITA 2016
§ 1.5.3.2, pp. 89–90): the operations (2) and (4) of P2₁/c from the unique axis b to the unique axis
c, where the symbol is P112₁/a, and two generators of I4₁/amd from origin choice 1 to origin choice
2. From the new origin p an operation has the translation part zero exactly where it fixes p.

```{example} changed_operations
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A `CoordinateChange<N>` is read by `str::parse`, or made by `CoordinateChange::new(linear, shift)`,
`from_linear(linear)`, without a shift, or `identity()`. It answers `linear_part()`,
`inverse_linear_part()`, `origin_shift()`, `inverse()` and, for the composition, `a.then(&b)`, a
followed by b; and `point(x)`, `direction(uvw)`, `face(hkl)` and `metric(&g)`, the first three
exactly for exact input and in floating point for `f64`. `transformed(&change)` of an operation
changes it.
````

````{tab-item} Python
:sync: python

A {py:class}`~symcrys.CoordinateChange` is read by `CoordinateChange.parse(text)`, or made by
`CoordinateChange(linear, shift)`, `from_linear(linear)`, without a shift, or `identity(dimension)`.
It answers `linear_part()`, `inverse_linear_part()`, `origin_shift()`, `inverse()` and, for the
composition, `a.then(b)`, a followed by b; and `point(x)`, `direction(uvw)`, `face(hkl)` and
`metric(g)`, the first three exactly for exact input and in floating point for `float`.
`transformed(change)` of an operation changes it.
````

````{tab-item} TypeScript
:sync: typescript

A `CoordinateChange` is read by `CoordinateChange.parse(text)`, or made by
`new CoordinateChange(linear, shift)`, `fromLinear(linear)`, without a shift, or
`identity(dimension)`. It answers `linearPart()`, `inverseLinearPart()`, `originShift()`,
`inverse()` and, for the composition, `a.then(b)`, a followed by b; and `point(x)`,
`direction(uvw)`, `face(hkl)` and `metric(g)`, the first three exactly for exact input and in
floating point for an array of `number`. `transformed(change)` of an operation changes it.
````
`````

### What is refused

A P whose columns are linearly dependent is no change of basis. An operation is described only in a
basis in which its linear part is an integer matrix, so that it keeps the lattice of the new basis
vectors: a fourfold rotation about c does not keep the lattice of a cell doubled along a. A point
operation acts about the origin and stays a point operation, so that a change with an origin shift
is refused for it. The same operation with a translation part is described from the new origin: in
the example the twofold rotation about 0,0,z has, from an origin at 1/2,0,0, the translation part
−1,0,0.

```{example} change_refusals
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

The variants of `symcrys::Error`: `Singular` for a P that is no basis, `InvalidInput` for a cell
whose lattice the operation does not keep and `NotChangeOfBasis` for the origin shift of a point
operation.
````

````{tab-item} Python
:sync: python

`SingularError` for a P that is no basis, `InvalidInputError` for a cell whose lattice the operation
does not keep and `NotChangeOfBasisError` for the origin shift of a point operation, each a
`SymcrysError` and a `ValueError`.
````

````{tab-item} TypeScript
:sync: typescript

A `SymcrysError` of the kind `'Singular'` for a P that is no basis, `'InvalidInput'` for a cell
whose lattice the operation does not keep and `'NotChangeOfBasis'` for the origin shift of a point
operation.
````
`````

### Reading floating-point numbers

A change that comes as floating-point numbers, from a file or another program, is read into the
exact change that the numbers stand for: 0.666667 as an entry of P is 2/3. An entry of P is read
within a [tolerance](numbers.md#tolerances). The tolerance does not apply to the shift: a component
of it is read only as a [fraction written to
rounding](numbers.md#fractions-read-from-floating-point-numbers), 1/3 with about nine decimals. A
number that stands for no such fraction is refused, as sin 60° in the matrix of a rotation in
Cartesian coordinates, and so is a shift of 0.333, which may be 1/3 or 333/1000. The rules are
stated in the complete conventions, ["Changes of
coordinates"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#changes-of-coordinates)
and ["Fractions written to
rounding"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#fractions-written-to-rounding).

```{example} change_from_floating_point
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CoordinateChange::read(linear, shift)` reads within the default tolerance,
`read_with(linear, shift, tolerance)` within a `Tolerance<Operations>`. An entry of P that is no
fraction is `Error::NotRational`, a component of the shift `Error::NotWrittenFraction`.
````

````{tab-item} Python
:sync: python

`CoordinateChange.read(linear, shift, tolerance=…)`, the tolerance optional. An entry of P that is
no fraction raises `NotRationalError`, a component of the shift `NotWrittenFractionError`.
````

````{tab-item} TypeScript
:sync: typescript

`CoordinateChange.read(linear, shift, { tolerance })`, the tolerance optional. An entry of P that is
no fraction throws a `SymcrysError` of the kind `'NotRational'`, a component of the shift one of the
kind `'NotWrittenFraction'`.
````
`````

## The Cartesian frame of a setting

The operations of a setting act on coordinates in the basis of its lattice. For a calculation with
Cartesian vectors, a setting of a point group gives them as orthogonal matrices R = BWB⁻¹ as well,
in an orthonormal frame x, y, z in which the columns of B are the basis vectors a, b, c. How the
basis lies in the frame is stated for every coordinate system in the conventions, ["Cartesian axes
and the reciprocal lattice"](conventions.md#cartesian-axes-and-the-reciprocal-lattice). B is not the
cell of a crystal: its edges have length 1, for rhombohedral axes those of the hexagonal cell, and
for a monoclinic or triclinic setting a, b and c lie along x, y and z. The matrices R do not depend
on the parameters of the cell, neither on its edges nor on an angle that the class leaves free, as
the complete conventions show, ["Cartesian
frame"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#cartesian-frame).
The basis of a crystal's own cell is made from its cell parameters, as [Lattices and the
classifications, "The basis of a lattice"](lattices.md#the-basis-of-a-lattice) shows, in a frame
that the reference of the crate states at <a
href="rust/symcrys/lattices/struct.CellParameters.html#method.lattice_basis">the lattice basis of a
cell</a>. The matrices R of a setting hold in that frame too, except on rhombohedral axes: there the
setting has the threefold axis along z, the cell its own a along x, so that R of the one does not go
with B of the other.

For `321`, with hexagonal axes, a lies along x, c along z, and b at 120° from a. The Cartesian
operations and generators come in the order of the operations and generators of the setting.
Together they are a group that answers questions about Cartesian directions: in the example the
orbit of the x axis, along the twofold axis [100].

```{example} cartesian_frame
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`cartesian_operations()` and `cartesian_generators()` of a setting of a point group give slices of
`CartesianOp`, whose `matrix()` is a `Matrix<f64, N>`; `cartesian_group()` gives the
`CartesianGroup`, and `lattice_basis()` a `LatticeBasis`, whose `basis()` is B.
````

````{tab-item} Python
:sync: python

`cartesian_operations()` and `cartesian_generators()` of a setting of a point group give lists of
{py:class}`~symcrys.CartesianOp`, whose `matrix()` is an array of `float`; `cartesian_group()` gives
the {py:class}`~symcrys.CartesianGroup`, and `lattice_basis()` a
{py:class}`~symcrys.lattices.LatticeBasis`, whose `basis()` is B.
````

````{tab-item} TypeScript
:sync: typescript

`cartesianOperations()` and `cartesianGenerators()` of a setting of a point group give arrays of
`CartesianOp`, whose `matrix()` is an array of rows; `cartesianGroup()` gives the `CartesianGroup`,
and `latticeBasis()` a `LatticeBasis`, whose `basis()` is B.
````
`````

The types of this chapter in the reference of each language:

| Type                                                    | Rust                                                                                           | Python                                          | TypeScript                                                                            |
| ------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ----------------------------------------------- | ------------------------------------------------------------------------------------- |
| An operation                                            | <a href="rust/symcrys/struct.SymOp.html">`SymOp`</a>                                           | {py:class}`~symcrys.SymOp`                      | <a href="ts/classes/SymOp.html">`SymOp`</a>                                           |
| The description of a point operation                    | <a href="rust/symcrys/struct.OperationDescription.html">`OperationDescription`</a>             | {py:class}`~symcrys.OperationDescription`       | <a href="ts/classes/OperationDescription.html">`OperationDescription`</a>             |
| The description of an operation with a translation part | <a href="rust/symcrys/struct.AffineOperationDescription.html">`AffineOperationDescription`</a> | {py:class}`~symcrys.AffineOperationDescription` | <a href="ts/classes/AffineOperationDescription.html">`AffineOperationDescription`</a> |
| A change of coordinates                                 | <a href="rust/symcrys/struct.CoordinateChange.html">`CoordinateChange`</a>                     | {py:class}`~symcrys.CoordinateChange`           | <a href="ts/classes/CoordinateChange.html">`CoordinateChange`</a>                     |
| A Cartesian operation                                   | <a href="rust/symcrys/struct.CartesianOp.html">`CartesianOp`</a>                               | {py:class}`~symcrys.CartesianOp`                | <a href="ts/classes/CartesianOp.html">`CartesianOp`</a>                               |

## Sources

- **Kinds of operations:** ITA 2016 § 1.2.1 (pp. 12–13); their Seitz symbols, § 1.4.2 (pp. 50–53).
- **The selected generators of the examples:** ITA 2006, pp. 407 (P4̄2m) and 519 (R32); ITA 2016,
  p. 187 (p4gm).
- **Changes of coordinates:** ITA 2016 §§ 1.5.1 and 1.5.2 (pp. 75–87), with the concise notation on
  p. 83; the cells of the lattices, Table 1.5.1.1 (pp. 77–80).

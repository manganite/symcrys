# Numbers, tolerances and errors

In the basis of its lattice symcrys knows a group exactly: its operations and coordinates are
integers and fractions, not decimal numbers. Measured or computed input comes in floating point, and
there a comparison needs a tolerance. This chapter says which numbers are of which kind, how a
tolerance is chosen, and what a program receives when symcrys refuses a value.

## Exact and floating-point numbers

These are exact, in integers and fractions:

- the operations of a setting, integer matrices W with translation parts of fractions, and the
  changes of coordinates;
- the indices of directions and faces, their site symmetry and their orbits;
- the coordinates of Wyckoff positions, the asymmetric units and the locations of symmetry elements;
- the images, the site symmetry and the orbit of a point given in fractions, and its Wyckoff
  distances per coordinate; those in the metric of a cell are asked for a point in floating point.

These are in floating point:

- Cartesian matrices and directions;
- the basis and the metric tensor of a cell, lengths and angles;
- the components of tensors and the forms that symmetry gives them ([Property tensors](tensors.md));
- a point given in floating point, and the points that answer a question about it.

## Fractions

A fraction is kept in lowest terms with a positive denominator, and a result is the exact one. The
numerator and the denominator have a largest size, which differs between the languages; a result
beyond it is refused as an overflow, never rounded. The fractions of the crystallographic tables
stay far below it. It is reached where large denominators have no common factor: in the second part
of the example the sum of two fractions has a denominator of about 2⁸⁰.

```{example} exact_numbers
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A `Rational` is made by `Rational::new(1, 3)`, read by `"1/3".parse()` and written by `Display`. Its
numerator and denominator lie below 2⁶³ in magnitude. Sums and products are `checked_add`,
`checked_mul` and the like, each with a `Result`; `to_f64()` gives the nearest `f64`, and
`Rational::from_f64(x)` the exact value of `x`, which for 0.1 is 3602879701896397/2⁵⁵, not 1/10.
Integers are `i64`. With the feature `serde` a `Rational` is written as its text, `"1/3"`; the forms
of all types are stated in
<a href="rust/symcrys/index.html">the reference of the crate</a>.
````

````{tab-item} Python
:sync: python

A fraction is a {py:class}`fractions.Fraction` of Python, with its arithmetic, of any size; symcrys
takes and gives those whose numerator and denominator lie below 2⁶³ in magnitude. An `int` is exact
as well; an index lies from −2⁶³ to 2⁶³ − 1. `Fraction("1/3")` and `Fraction("0.1")` are the numbers
they write, but `Fraction(0.1)` is the exact value of the floating-point number 0.1,
3602879701896397/2⁵⁵, not 1/10. Vectors and matrices of fractions are NumPy arrays of the type
`object`.
````

````{tab-item} TypeScript
:sync: typescript

A `Rational` is made by `new Rational(1, 3)`, read by `Rational.parse('1/3')` and written by
`toString()`. It is a value without arithmetic, with `numerator` and `denominator`; `toNumber()`
gives the nearest `number`. Every integer, the numerator and the denominator included, lies within
±(2⁵³ − 1), the integers that a `number` holds exactly. `Rational.fromNumber(x)` is the exact value
of `x`: 3/8 for 0.375, but an overflow for 0.1, whose exact value is 3602879701896397/2⁵⁵. As JSON a
`Rational` is `{ numerator, denominator }`, written by `toJSON()` and read by `Rational.fromJSON`.
````
`````

## Points in fractions and in floating point

A question about a point can be asked in either kind of number, and the kind decides how it is
answered. A point in fractions is decided exactly: 333/1000,667/1000 is not the point 1/3,2/3,
however near it lies. A point in floating point is compared within a tolerance, 10⁻⁵ unless another
is given, and set onto the most special position that lies within the tolerance, of equally special
ones the nearest. A coordinate that is meant as 1/3 is therefore best given as the fraction. How a
point is set onto a position is shown in [Groups with translations, "Points in floating
point"](groups-with-translations.md#points-in-floating-point).

The example asks for points at and near 1/3,2/3, position b of the plane group `p3`. The point
0.333,0.667 lies 3.3·10⁻⁴ from it, too far for the default tolerance.

```{example} exact_and_floating_points
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A `Vector<Rational, N>` is exact and a `Vector<f64, N>` in floating point. The methods that take a
tolerance, such as `wyckoff_position_with`, take a point in floating point only.
````

````{tab-item} Python
:sync: python

The entries decide: `int` and `Fraction` are exact, `float` is floating point. An `int` beside a
`float` counts as a `float`, so that `[0, 0.5]` is in floating point and `[0, 0]` exact; an `int`
that no `float` holds, such as `2**53 + 1`, is an `OverflowError` there and never rounded. A
`Fraction` beside a `float` is a `TypeError`, and so is a tolerance given with an exact point.

An array of NumPy, or an object that NumPy reads as one, such as a series of pandas, is read by its
entries as well. A masked array (`numpy.ma.MaskedArray`) is taken where none of its entries is
masked: a masked entry is a missing value, and an array that has one is a `ValueError`. The times
and durations of NumPy (`datetime64`, `timedelta64`) are no numbers in any unit, and an array of
them is a `TypeError`.

An array or a number with a unit (Astropy, pint, unyt) is a `TypeError`, since its unit would be
lost; one without, such as the ratio of two lengths in the same unit, is taken. Give a parameter as
the plain number in its unit, such as an angle in degrees, and a coordinate as the ratio to the edge
of the cell, both in the same unit: `x / a` of an array or `float(x / a)` of a single length. A unit
that is only a text, as in the attributes of xarray and netCDF, or that another package has dropped
before, as pandas does in a series of an Astropy quantity, is not seen.

Of the integers and floating-point numbers of a table NumPy makes floating-point numbers alone,
which rounds an integer beyond 2⁵³. A floating-point number that large in an object that is no array
of NumPy, such as a table or series of pandas, is therefore an `OverflowError`, whether it was an
integer or not. An array of NumPy is read as it is: with pandas `table.to_numpy()` gives the
numbers, rounded where they are. Where all of them are integers or fractions, they stay exact in
`table.to_numpy(dtype=object)` of pandas and in the list `table.rows()` of polars.
````

````{tab-item} TypeScript
:sync: typescript

An array of `Rational` is exact and an array of `number` in floating point, integers included:
`[0, 0]` is in floating point. A mix of both is a `TypeError`, and so is a tolerance given with an
exact point.
````
`````

## Fractions read from floating-point numbers

A [change of coordinates](operations.md#changes-of-coordinates) is exact, also where its numbers
[come in floating point](operations.md#reading-floating-point-numbers), from a file or another
program: each is read as a fraction. The number is a fraction written to rounding where it lies
within 10⁻⁹ of a fraction with a denominator of at most 1000, and a number that is none is refused
rather than approximated. The two bounds hold whatever the tolerance; their reasons are stated in
the complete conventions, ["Fractions written to
rounding"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#fractions-written-to-rounding).
An entry of the matrix of a change that is no such fraction is read within a tolerance as well, so
that 0.666667 is 2/3 there; that rule is stated in ["Changes of
coordinates"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#changes-of-coordinates).

A third or a sixth rounded to two or three decimals is refused as an origin shift: 0.333 may be 1/3
or 333/1000, and 0.17 may be 1/6 or 17/100, and the error names both. In the matrix of a change such
a number is the third or sixth where that lies within the tolerance, 0.333 at 10⁻³, and refused
otherwise. Give thirds and sixths as fractions, or to nine decimals: 0.333333333.

```{note}
With one decimal the number is read as it is written: 0.3 is 3/10 and 0.7 is 7/10.
```

The example reads origin shifts. A third is refused with two to eight decimals.

```{example} fractions_from_floating_point
```

The translation part of an [operation](operations.md#the-text-of-an-operation) is read by another
rule, since it is one of few fractions: a component is a multiple of 1/24, and 0.333 is 1/3 there.
Both rules, and the reason for the difference, are stated in the complete conventions,
["Translations written as
decimals"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#translations-written-as-decimals).

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CoordinateChange::read(linear, shift)` reads a `Matrix<f64, N>` and a `Vector<f64, N>`;
`CoordinateChange::new` takes `Rational`s. The two bounds are `WRITTEN_FRACTION_EPSILON` and
`WRITTEN_FRACTION_DENOMINATOR` of the module `symcrys::tolerances`. The translation part of an
operation is read by `AffineOp::read(linear, translation, time_reversal)`.
````

````{tab-item} Python
:sync: python

`CoordinateChange.read(linear, shift)` reads arrays of `float`; `CoordinateChange(linear, shift)`
takes `int`s and `Fraction`s. The two bounds are `WRITTEN_FRACTION_EPSILON` and
`WRITTEN_FRACTION_DENOMINATOR` of the module {py:mod}`symcrys.tolerances`. The translation part of
an operation is read by `SymOp.read(linear, translation)`.
````

````{tab-item} TypeScript
:sync: typescript

`CoordinateChange.read(linear, shift)` reads arrays of `number`;
`new CoordinateChange(linear, shift)` takes `Rational`s. The two bounds are
`tolerances.WRITTEN_FRACTION_EPSILON` and `tolerances.WRITTEN_FRACTION_DENOMINATOR`.
The translation part of an operation is read by `SymOp.read(linear, translation)`.
````
`````

## Tolerances

Whether a point lies on a position, matrices form a group or a cell fits a group is decided within a
tolerance; without one it is the default, 10⁻⁵. What a tolerance measures depends on what is
compared, and there are five kinds:

| Kind           | Where it is asked                                                                                                                                      | What it measures                                                                                                                                                                                                                                              |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Operations     | Cartesian matrices and the groups made of them; the matrix of a change of coordinates read from decimals                                               | the difference of a matrix entry, a number without a unit                                                                                                                                                                                                     |
| Directions     | a Cartesian direction under a group of Cartesian operations                                                                                            | the distance of the unit vector from a symmetry axis or a mirror plane, which is the sine of the angle between them: 0.01 is about 0.57°                                                                                                                      |
| Points         | a point in floating point under a group                                                                                                                | the difference of a lattice coordinate, in units of the cell edge: 10⁻³ is 0.01 Å along an edge of 10 Å; along a translation 0.999 and 0.001 are 0.002 apart                                                                                                  |
| Metric tensors | a cell given with a group, whose operations must keep it, and which operations of a list keep a cell ([Lattices and the classifications](lattices.md)) | the relative change of the metric of the cell under an operation: about twice the relative difference of two edges that the group makes equal, or about twice the error, in radians, of an angle that it fixes at 90° or 120°, and more where several deviate |
| Components     | a tensor given by its components, which must have its intrinsic symmetry ([Property tensors](tensors.md))                                              | the difference of two components that the symmetry makes equal, relative to the largest component of the tensor                                                                                                                                               |

The exact measure of each kind, its bound and the reasons are stated in the complete conventions,
["Tolerances"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#tolerances).
A tolerance is used as it is given, and a difference counts as none where it is below the tolerance,
not where it is equal to it.

Some input is refused by a fixed bound, which no tolerance changes: a number that is no fraction
written to rounding, as an origin shift (above), and a cell or basis that is nearly flat, whose
volume is at most 10⁻⁶ of the product of its edges (the conventions,
["Tolerances"](conventions.md#tolerances)).

### Near a tolerance

An answer does not change little by little with the tolerance: it stays the same until the tolerance
passes the distance to an element of higher symmetry, and then it is that of the element. The
example asks for the direction (0.02, 0.005, 1) under `4/mmm`. It lies 0.005 from the mirror plane
normal to y and 0.021 from the fourfold axis, 1.2° away. Within 10⁻⁵ it is a general direction with
16 equivalent ones, itself included, within 0.01 it lies on the mirror plane, which halves their
number, and within 0.03 on the axis, whose direction has only its opposite beside it. Where the
answer depends on the tolerance in this way, the input does not decide the question by itself: how
precise the numbers are has to come from the measurement or the calculation that gave them. Of two
elements equally special the nearest is taken; the rule is stated in the complete conventions,
["Site symmetry of Cartesian
directions"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#site-symmetry-of-cartesian-directions).

```{example} tolerance_of_directions
```

### Choosing a tolerance

A tolerance lies above the errors of the numbers given and below the differences that mean
something. The errors are those of rounding or of measurement: a point written to three decimals has
coordinates wrong by up to 5·10⁻⁴, so that 10⁻³ takes it, and 10⁻⁵ need not. The default suits
coordinates and matrices computed in floating point or written to six decimals. For a direction it
lies above the sine of the angle by which the direction can be wrong: 0.009 for half a degree. For
the measured components of a tensor it lies above the difference that their errors allow between two
components that should be equal, divided by the largest component: 5.1 and 5.3 beside a largest
component of 52 differ by 0.0038 of it, and 0.004 takes them.

The errors of the entries of a Cartesian matrix add up in the products by which a group is checked,
so that a tolerance of one unit of the last decimal is often too small; ten units leave room for
them, as the default does for six decimals. A group made within a tolerance is replaced by the
nearest group whose matrices are orthogonal and closed under products to rounding ([Groups of your
own, "Matrices in a Cartesian frame"](own-groups.md#matrices-in-a-cartesian-frame)). Asked for a
direction, it takes no tolerance below the largest error of the matrices given, since below that
they do not decide the question. In the example a threefold rotation is written to three decimals;
since only √3/2, written as 0.866, is rounded, 10⁻³ is enough for it. The first error tells how far
the product of the transposed matrix with the matrix lies from the identity, the second gives the
least tolerance that the group takes for a direction.

```{example} tolerance_of_operations
```

A group restricts the parameters of its cell, such as to equal edges or angles of 90° or 120°
([Lattices and the classifications, "The parameters of a cell and their
restrictions"](lattices.md#the-parameters-of-a-cell-and-their-restrictions)), and those of a
measured cell meet the restrictions only within their error. In the example two edges of a square
cell are measured as 4.000 and 4.002, a relative difference of 5·10⁻⁴; the fourfold rotation changes
the metric by 10⁻³, and a tolerance above that takes the cell. An angle measured as 90.1° or 120.1°
for 90° or 120° changes it by 3.5·10⁻³, twice 0.1° in radians. Where several edges and angles
deviate at once the change can be larger, and so where the axes are at other angles than 90° and
120°. A tolerance of six times the largest deviation, a relative difference of edges or an error of
an angle in radians, takes the conventional cell in space, on hexagonal axes for a rhombohedral
lattice and with a monoclinic angle of at most 135°, and one of four times takes that in the plane:
7·10⁻³ for 0.1°. The Wyckoff distances are then those in the cell as measured.

```{example} tolerance_of_a_cell
```

The Cartesian matrices of the operations of such a cell, those of a slightly distorted crystal,
deviate from orthogonality by the same amount, and form a group within the same tolerance. It can be
computed from the matrices themselves: it lies above the largest entry of |MᵀM − 1| over all
matrices M given.

### Refused tolerances

A tolerance is a finite number above 0 and below the bound of its kind; every other one is refused.
A tolerance just below the bound is taken but tells little apart: within 0.49 every point of the
plane lies on a special position of `p3`, and 0.3,0.6 on the nearest, 1/3,2/3. A tolerance of 0 does
not ask for an exact comparison; for that a point is given in fractions.

```{example} refused_tolerances
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

A tolerance is a `Tolerance<K>`; its kind `K` is `Operations`, `Directions`, `Points`,
`MetricTensors` or `Components`, so that a tolerance of one kind is not taken where another is
compared. `Tolerance::new(value)` checks it once, for the kind that the call it is passed to asks
for, and `Tolerance::default()` is `symcrys::EPSILON`. A method that compares within the default,
such as `site_symmetry`, has a second one that takes the tolerance, `site_symmetry_with`. The bound
of a kind is the constant `BOUND` of the trait `ToleranceKind`, `Points::BOUND`.
````

````{tab-item} Python
:sync: python

A tolerance is the keyword `tolerance` of the call, a number whose kind the call gives; left out it
is `symcrys.EPSILON`. A refused one raises an {py:exc}`~symcrys.InvalidToleranceError` with the
attributes `value`, `kind` and `bound`. The bounds of the kinds are constants of
{py:mod}`symcrys.tolerances`, such as `POINTS_TOLERANCE_BOUND`.
````

````{tab-item} TypeScript
:sync: typescript

A tolerance is the option `{ tolerance }` of the call, a number whose kind the call gives; left out
it is `EPSILON`. A refused one throws a `SymcrysError` of the kind `'InvalidTolerance'` with
`value`, `kind` and `bound` in its `data`. The bounds of the kinds are constants of `tolerances`,
such as `tolerances.POINTS_TOLERANCE_BOUND`.
````
`````

## The same results on every platform

The three languages share one implementation, and its floating-point results are the same numbers,
to the last digit, on every platform that computes with the 64-bit numbers of IEEE 754 (binary64,
not the extended precision of x87 processors): in a program, in a notebook and in a browser. The
exception is trigonometry, for which the mathematical library of the platform is called: numbers
that come from the angles of a cell, and angles that are computed, can differ in the last digits
from one platform to another. The multiples of 30° and 45° are no such case: their sines and cosines
are the same numbers everywhere, and so is the basis of a cell with angles of 90° and 120°; and an
angle between directions or faces that is such a multiple is given as that multiple exactly
(<a href="rust/symcrys/lattices/struct.LatticeBasis.html#method.angle_between_directions">within the
limits stated in the reference</a>). Apart from trigonometry, a comparison within a tolerance has
the same outcome everywhere. The results still have rounding errors; they are the same ones.

The example compares three programs on one machine: those in Rust and Python run as code of its
processor, the one in TypeScript as WebAssembly. It prints more digits than these numbers have in
floating point, so that a difference in the last one would show.

```{example} same_numbers
```

A number that is not finite is refused as input. A result such as the image of a point or an entry
of a metric tensor is refused as well where it lies beyond the range of floating-point numbers:
above the largest, about 1.8·10³⁰⁸, or not zero but so small that it would be rounded to zero.

## Errors

Input that symcrys cannot take and a result that it cannot give are refused with an error, never
answered by a guess. An error has a kind, such as a text that cannot be read, a setting that does
not exist or an exact number that does not fit, and the data of the case: the text, the number asked
for, the bound. Its message is a sentence for people. A program reacts to the kind and reads the
data; it does not search the message. The example reads operations of the plane and reacts to three
kinds of errors of one call.

```{example} kinds_of_errors
```

That something is not found is an answer, not an error: a group of Cartesian matrices with a
fivefold rotation is a valid group of no type of the catalogue, and the question for its point group
gives `None`, in TypeScript `undefined`.

Every error of symcrys also names the operation, the function as its caller called it, with which
the message begins. Some kinds have a reason with a kind and data of its own: why Cartesian matrices
form no group within a tolerance, for example that one of them lies too far from the group.

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

Every fallible function returns `symcrys::Result<T>`, whose error is the enum `symcrys::Error`, one
variant per kind with the data as its fields. The enum can grow, so that a `match` ends with an arm
for other variants. `operation()` gives the operation as its path, `CrystalClass::setting`. Input of
a wrong type, or a vector of a wrong dimension, does not compile.
````

````{tab-item} Python
:sync: python

A value that symcrys refuses raises a subclass of {py:exc}`~symcrys.SymcrysError`, one per kind,
with the data as its attributes; `operation` names the function, `CrystalClass.setting`, or the
class for a constructor. `SymcrysError` is a subclass of `ValueError`. An argument that does not fit
the function raises an exception of Python itself: a `TypeError`, such as for a value of a wrong
type, or a plain `ValueError`, such as for an array of a wrong shape or with masked entries. So
`except SymcrysError` catches the values refused, and `except ValueError` these arrays as well.
`symcrys.OverflowError` is also a subclass of Python's own `OverflowError`; `from symcrys import *`
does not import it, so that it does not hide Python's.
````

````{tab-item} TypeScript
:sync: typescript

A value that symcrys refuses throws a `SymcrysError`, whose `kind` is a string and whose `data`
holds the data of that kind: once a program has compared `kind`, TypeScript knows the fields of
`data`. `data.operation` names the function, `CrystalClass.setting`, or the class for a
constructor. `SymcrysError` is a subclass of `RangeError`. An argument that does not fit the
function throws an error of JavaScript itself: a `TypeError`, such as for a value of a wrong type,
or a plain `RangeError`, such as for an array of a wrong length. A caught value has the type
`unknown`, so that `instanceof SymcrysError` comes first.
````
`````

Each kind, with when it occurs and the data it has, is listed in the reference of each language:
<a href="rust/symcrys/enum.Error.html">`Error`</a> (Rust), the exceptions of
{py:mod}`the module symcrys <symcrys>` (Python) and
<a href="ts/interfaces/SymcrysErrorData.html">`SymcrysErrorData`</a> (TypeScript).

The numbers and tolerances in the reference of each language:
<a href="rust/symcrys/struct.Rational.html">`Rational`</a>,
<a href="rust/symcrys/struct.Tolerance.html">`Tolerance`</a> and
<a href="rust/symcrys/tolerances/index.html">`tolerances`</a> (Rust);
{py:mod}`symcrys.tolerances` (Python);
<a href="ts/classes/Rational.html">`Rational`</a> and
<a href="ts/variables/tolerances.html">`tolerances`</a> (TypeScript).

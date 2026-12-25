# Property tensors

A physical property of a crystal is invariant under every operation that leaves the crystal
invariant (Neumann's principle). A tensor that describes the property therefore has in general only
some of its components, and some of these depend on each other: the form of the tensor under the
group. symcrys computes this form for every tensor up to rank 4 of a kind that the caller names,
says which properties a group allows, and handles a tensor with its values: it writes it in Voigt's
notation, reads it back and turns it into another frame.

Symmetry says which components vanish and which depend on each other, and no more. A component that
the symmetry forbids is exactly zero as long as the crystal has the symmetry. A component that it
allows can have any size and either sign, and can even pass through zero: the component α_zz of the
magnetoelectric tensor of Cr₂O₃ does so near 80 K (ITC Vol. D Fig. 1.5.8.1, p. 141). A property can
also be more symmetric than the crystal.

## What a tensor is asked of

A form is a question of a point group of three dimensions: of a crystal class, of a magnetic point
group ([Magnetic point groups](magnetic-point-groups.md)), or of a group of Cartesian operations
that the caller gives ([Groups of your own, "Matrices in a Cartesian
frame"](own-groups.md#matrices-in-a-cartesian-frame)). A form depends on the orientation of the
group and is asked of a setting; whether the group allows a property at all does not, and is asked
of the key. A symbol such as `31m` names its setting only where it is read as a setting; read as a
key it is `3m`, with the standard setting `3m1` and another form ([Settings, "A symbol that tells an
orientation"](settings.md#a-symbol-that-tells-an-orientation)). The tensors of a space group are
those of its point group, since a translation changes no component of a tensor ([Groups with
translations, "The point group as a map"](groups-with-translations.md#the-point-group-as-a-map)).

Which group it is depends on the magnetic order of the crystal:

- A crystal without magnetic order is asked with its crystal class or, among the magnetic point
  groups, with the grey group of the class: `32` or `321'` for quartz.
- A crystal with magnetic order is asked with the magnetic point group of its magnetic space
  group. A translation combined with time reversal reverses every time-odd tensor, so that a crystal
  with such translations has a grey group as well. How the group is found, and that its key does not
  tell its orientation in the crystal, is shown in [Magnetic point groups, "The magnetic point group
  of a crystal"](magnetic-point-groups.md#the-magnetic-point-group-of-a-crystal).

The components of a form refer to the Cartesian frame of the setting: in `321` x is along a, a
twofold axis, and z along c, the threefold axis. The frame is shown in [Operations and changes of
coordinates, "The Cartesian frame of a setting"](operations.md#the-cartesian-frame-of-a-setting),
and stated for every setting in the conventions, ["Cartesian axes and the reciprocal
lattice"](conventions.md#cartesian-axes-and-the-reciprocal-lattice). A group of Cartesian operations
has the frame of its matrices.

## The kind of a tensor

The kind of a tensor is given by its rank, the number of its indices, from 0 to 4; by its behaviour
under an improper operation, where an axial tensor takes a factor −1 that a polar one does not; by
its intrinsic symmetry, that under permutations of its own indices, which does not depend on the
crystal; and, for a magnetic point group, by its time parity: a time-odd tensor changes its sign
under an operation with time reversal, a time-even one does not. A crystal class takes time-even
tensors only. The names of the intrinsic symmetries, with their Jahn symbols, and the order of kinds
are stated in the complete conventions,
["Tensors"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#tensors).

Some properties have a name, which gives the kind of their tensor: the piezoelectric tensor d_ijk,
in P_i = d_ijk T_jk with the polarization P and the stress T, is polar, of rank 3 and symmetric in
its last two indices; the magnetoelectric tensor α_ij, in P_i = α_ij H_j, is axial, of rank 2 and
time-odd, since the magnetic field is an axial vector that time reversal reverses. The example lists
the kinds of the eight named properties, and that of the elastic stiffnesses, which have no name in
symcrys and are given by their kind. The number at the end is that of the independent components
without any symmetry of the crystal, under the group `1`: 18 for the piezoelectric tensor and 21 for
the elastic stiffnesses.

```{example} tensor_kinds
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`TensorSpec::new(rank, kind, intrinsic_symmetry)` makes the kind of a time-even tensor, refused with
`Error::InvalidInput` where the intrinsic symmetry does not apply at the rank;
`MagneticTensorSpec::new(spec, parity)` adds the time parity, and `spec.into()` makes the time-even
one. `spec()` of a `TensorProperty` or a `MagneticTensorProperty` gives the kind of its tensor,
`spec()` of a `MagneticTensorSpec` the kind without its time parity. The types of the parts are the
enumerations `TensorRank`, `TensorKind`, `IntrinsicSymmetry` and `TimeParity`.
````

````{tab-item} Python
:sync: python

`TensorSpec(rank, kind, intrinsic_symmetry)` makes the kind of a time-even tensor and raises
`InvalidInputError` where the intrinsic symmetry does not apply at the rank;
`MagneticTensorSpec(spec, parity)` adds the time parity, time-even where it is left out. `spec()` of
a `TensorProperty` or a `MagneticTensorProperty` gives the kind of its tensor, `spec()` of a
`MagneticTensorSpec` the kind without its time parity. The types of the parts are the enumerations
`TensorRank`, `TensorKind`, `IntrinsicSymmetry` and `TimeParity`.
````

````{tab-item} TypeScript
:sync: typescript

`new TensorSpec(rank, kind, intrinsicSymmetry)` makes the kind of a time-even tensor and throws a
`SymcrysError` of the kind `'InvalidInput'` where the intrinsic symmetry does not apply at the rank;
`new MagneticTensorSpec(spec, parity)` adds the time parity, and `MagneticTensorSpec.from(spec)`
makes the time-even one. `TensorProperty.spec(property)` and `MagneticTensorProperty.spec(property)`
give the kind of the tensor of a property, `spec()` of a `MagneticTensorSpec` the kind without its
time parity. The types of the parts are the unions of strings `TensorRank`, `TensorKind`,
`IntrinsicSymmetry` and `TimeParity`.
````
`````

## The form of a tensor

A form is a basis of the space of the allowed tensors, one row for each independent component. A row
lists all 3ⁿ components of a tensor of rank n, the last index varying fastest (xx, xy, xz, yx, … for
rank 2): it has 1 at its own independent component, 0 at the others, and at each dependent component
the coefficient with which it follows. Every allowed tensor is the sum of the rows, each times the
value of its independent component; the tensor vanishes where there is no row. The form also gives
the relations, one row of coefficients for each component that is not independent, whose sum with
the components of an allowed tensor is zero.

Which components are taken as the independent ones is a choice: symcrys takes the first ones in this
order, and a printed table at times others of the same form
(the conventions, ["Tensors"](conventions.md#tensors)).

Under `321`, the point group of quartz with its twofold axis along x, the piezoelectric tensor has
two independent components, d_xxx and d_xyz, and 25 relations between its 27 components. The example
writes each row by its components that are not zero: d_xyy = d_yxy = d_yyx = −d_xxx and d_yxz =
d_yzx = −d_xyz. These are the five coefficients d₁₁, d₁₂, d₁₄, d₂₅ and d₂₆ of the matrix that
Newnham (2005, Table 12.2, p. 92) gives for the class 32.

```{example} tensor_form
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`tensor_form(spec)` of a setting of a crystal class takes a `TensorSpec`, of a magnetic point group
a `MagneticTensorSpec`, and gives a `TensorForm`, whose methods are `rank()`, `parameters()`, the
indices of each independent component (0, 1, 2 for x, y, z), `basis()` and `relations()`, rows of
`f64`.
````

````{tab-item} Python
:sync: python

`tensor_form(spec)` of a setting of a crystal class takes a `TensorSpec`, of a magnetic point group
a `MagneticTensorSpec`, and gives a {py:class}`~symcrys.TensorForm`, whose methods are `rank()`,
`parameters()`, the indices of each independent component (0, 1, 2 for x, y, z), `basis()` and
`relations()`, two-dimensional arrays with one row each.
````

````{tab-item} TypeScript
:sync: typescript

`tensorForm(spec)` of a setting of a crystal class takes a `TensorSpec`, of a magnetic point group a
`MagneticTensorSpec`, and gives a `TensorForm`, whose methods are `rank()`, `parameters()`, the
indices of each independent component (0, 1, 2 for x, y, z), `basis()` and `relations()`, arrays of
rows of numbers.
````
`````

### The scheme of a form

A printed form is often a scheme of dots and lines: a dot for each component that does not vanish,
lines between those that are equal or opposite, and a mark for one that is a sum of others. The
classes of a form are the same as data. The components of a class are proportional in every allowed
tensor, each with its factor against the first one, nearly always 1 or −1. A component in no class
vanishes. A class is independent, or it is the sum of independent classes, each with a coefficient.
One class begins with each of the independent components.

The elastic constants of quartz have 81 components. Written with one number for each pair of
indices, as in [Voigt's notation](#voigts-notation), they are six independent constants, their
equals and opposites, and c₆₆ = (c₁₁ − c₁₂)/2, which the threefold axis enforces.

```{example} scheme_of_a_form
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`component_classes()` of a `TensorForm` gives a slice of `ComponentClass`, with `components()`,
`factors()`, `is_independent()` and `terms()`, the index of each class in the sum with its
coefficient.
````

````{tab-item} Python
:sync: python

`component_classes()` of a `TensorForm` gives a list of {py:class}`~symcrys.ComponentClass`, with
`components()`, `factors()`, `is_independent()` and `terms()`, a list of pairs: the index of a class
in the sum and its coefficient.
````

````{tab-item} TypeScript
:sync: typescript

`componentClasses()` of a `TensorForm` gives an array of `ComponentClass`, with `components()`,
`factors()`, `isIndependent()` and `terms()`, an array of pairs: the index of a class in the sum and
its coefficient.
````
`````

Under a group of your own matrices, components count as equal within the errors of the matrices, and
at least within about 10⁻⁸ of the length of the tensor. A smaller difference is in the basis of the
form and not in its classes.

### Another setting, another form

The same tensor of the same class has another form where the class stands otherwise in the frame.
The gyration tensor g_ij of optical activity, axial and symmetric, has for the class 2 the
components xx, yy, zz and xz where the twofold axis is along y, and xx, yy, zz and xy where it is
along z. symcrys gives the first for the setting with unique axis b and the second for that with
unique axis c. A caller whose frame is another one gives the operations of the group as Cartesian
matrices instead; here the twofold rotation about z, with the second form again. For a frame that is
only tilted against that of a setting, the form of the setting is turned instead ([A crystal tilted
in the laboratory](#a-crystal-tilted-in-the-laboratory)).

```{example} form_in_two_settings
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CartesianGroup::new(&operations)` makes a group of `CartesianOp<3>`. Its `tensor_form(spec)` gives
a `Result`: `Error::FormUnresolved` where the operations are not precise enough to tell the
independent components.
````

````{tab-item} Python
:sync: python

`CartesianGroup(operations)` makes a group of {py:class}`~symcrys.CartesianOp`. Its
`tensor_form(spec)` raises `FormUnresolvedError` where the operations are not precise enough to tell
the independent components.
````

````{tab-item} TypeScript
:sync: typescript

`new CartesianGroup(operations)` makes a group of `CartesianOp`. Its `tensorForm(spec)` throws a
`SymcrysError` of the kind `'FormUnresolved'` where the operations are not precise enough to tell
the independent components.
````
`````

## Tensors of magnetic point groups

A time-even tensor has under a magnetic point group the form that it has under the crystal class of
the group, since time reversal does not change it. A time-odd tensor tells the magnetic groups of a
class apart. Under a grey group it vanishes, since time reversal itself is an operation of the
group; under a white group, which has no operation with time reversal, it has the form of a
time-even tensor that is otherwise of the same kind.

The magnetoelectric tensor vanishes under the grey group of the class -3m, and under `-3m` and
`-3m'`, which hold the inversion without time reversal. Under `-3'm'`, the group of
antiferromagnetic Cr₂O₃, its three components on the diagonal remain, α_xx = α_yy and α_zz; the
effect was first observed in this crystal (ITC Vol. D § 1.5.8.1, p. 140). Under `-3'm` an
antisymmetric tensor with one independent component remains, α_xy = −α_yx.

```{example} magnetoelectric_forms
```

### Second-harmonic generation

The nonlinear susceptibility χ_ijk of second-harmonic generation, in P_i = ε₀ χ_ijk E_j E_k, is
polar, of rank 3 and symmetric in its last two indices, the kind of the piezoelectric tensor, and
has the form of that tensor. Only Voigt's notation differs: its factor is 1, not 2. Magnetic order
can add a time-odd susceptibility. In work on second-harmonic generation a time-even tensor is also
called an i-tensor and a time-odd one a c-tensor, as R. R. Birss calls them. The time-odd
susceptibility has no name among the properties of symcrys; its kind is made from its parts.

For such an optical process, even and odd mean that the susceptibility stays the same or is reversed
when all magnetic moments are reversed, as from one antiferromagnetic domain to the opposite one.
They do not mean the reversal of the process itself, which would exchange the waves that enter with
the one that leaves and which absorption excludes. The even and the odd part together have the form
that the susceptibility has under the operations without time reversal alone, under the unitary
subgroup.

The example lists the independent components for Cr₂O₃ above the Néel temperature, under `-3m1'`,
and below it, under `-3'm'`: of the polar susceptibilities of the electric-dipole contribution, the
polarization P; under the unitary subgroup, which gives both of them together; and of the axial
susceptibility of the magnetic-dipole contribution, the magnetization M_i = χ_ijk E_j E_k. The
time-odd polar susceptibility appears with the magnetic order, and the axial one is allowed in both
states. The other components follow as for quartz, χ_xyy = χ_yxy = χ_yyx = −χ_xxx and χ_yxz = χ_yzx
= −χ_xyz. In the literature on second-harmonic generation in Cr₂O₃ y is along the twofold axis,
where the frame of `321` has x, and χ_yyy stands in place of χ_xxx (Fiebig, Pavlov and Pisarev 2005,
p. 100). The source terms of a light wave and the geometry of an experiment are no part of symcrys.

```{example} second_harmonic_tensors
```

### Conductivities and thermoelectric effects

Conductivities and thermoelectric effects describe a steady flow, not a thermodynamic equilibrium.
Time reversal relates their components by Onsager's relations, which exchange the indices: with the
moments M of the crystal and the magnetic field H, a conductivity has s_ij(M, H) = s_ji(−M, −H).
Without a field the relation divides the conductivity of a magnetic crystal into two tensors of the
kinds above: its symmetric part is time-even, and its antisymmetric part, the spontaneous Hall
effect, is time-odd. symcrys gives the form of each, that of a polar tensor of rank 2 with the
intrinsic symmetry `symmetric first pair`, even, and with `antisymmetric`, odd; the second is
allowed under the 31 groups that allow ferromagnetism, since it has the components of an axial
time-odd vector. The dielectric permittivity at optical frequencies follows the same relation, its
antisymmetric part the spontaneous Faraday effect. The dependence on a magnetic field, the ordinary
Hall effect and the magnetoresistance, is not treated here.

For the thermoelectric effects the relation connects two tensors, that of the Seebeck and that of
the Peltier effect. An operation with time reversal then says nothing about one of them alone: its
form is that of a polar tensor of rank 2 without intrinsic symmetry, `general`, under the unitary
subgroup.

## The properties that a group allows

A group allows a property where the tensor of the property does not vanish under it. The properties
with a name can be asked for one by one or listed; what each of them is, is documented at
<a href="rust/symcrys/enum.TensorProperty.html">the properties of a crystal class</a> and
<a href="rust/symcrys/enum.MagneticTensorProperty.html">those of a magnetic point group</a>. The
property `gyrotropic` is that the gyration tensor does not vanish; the classes that allow it are the
optically active ones. The property `ferroaxial` is that of an axial time-even vector, a rotation of
structural units about an axis.

Quartz, of the class 32, is optically active and piezoelectric. As a magnetic point group it is
`321'`, which allows the same properties. The key `32` read as a magnetic point group is another
group, the white one of a crystal with magnetic order, and allows the linear magnetoelectric effect
and piezomagnetism, which quartz does not have.

```{example} allowed_properties
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`allows_property(property)` and `allowed_properties()` are methods of `CrystalClass`, with
`TensorProperty`, of `MagneticPointGroup`, with `MagneticTensorProperty`, and of a
`CartesianGroup<3, T>`, with the one or the other. A tensor without a name is allowed where the
`basis()` of its form is not empty.
````

````{tab-item} Python
:sync: python

`allows_property(property)` and `allowed_properties()` are methods of `CrystalClass`, with
`TensorProperty`, of `MagneticPointGroup`, with `MagneticTensorProperty`, and of a
{py:class}`~symcrys.CartesianGroup` of space, with the one or the other. A tensor without a name is
allowed where `parameters()` of its form is not empty.
````

````{tab-item} TypeScript
:sync: typescript

`allowsProperty(property)` and `allowedProperties()` are methods of `CrystalClass`, with
`TensorProperty`, of `MagneticPointGroup`, with `MagneticTensorProperty`, and of a `CartesianGroup`
of space, with the one or the other. A tensor without a name is allowed where the `basis()` of its
form is not empty.
````
`````

### The properties of a space group

The property tensors of a crystal without magnetic order are asked of the point group of its space
group. The families with translations that symcrys has as keys are those of the line and the plane,
whose point groups have no tensors of space; a space group is given by its operations, and its point
group identified as a crystal class ([Groups of your own](own-groups.md)). The example takes the
general position of P3₁21 (ITA 2006, p. 511), a space group of low-temperature α-quartz. The setting
is `321`, so that the form of a tensor is that of this setting; where the identified group has no
setting, the form of the standard setting does not refer to the frame of the caller. The form in
that frame is then asked of a group of Cartesian operations, the matrices of the linear parts in it,
as above.

```{example} properties_of_a_space_group
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`AffineGroup::<3>::new(&operations)` makes the group; its `point_group()` gives an
`Identified<CrystalClass, 3>` with `key()` and `setting()`.
````

````{tab-item} Python
:sync: python

`AffineGroup(operations)` makes the group; its `point_group()` gives an
{py:class}`~symcrys.Identified` with `key()`, a `CrystalClass` for a group of space, and
`setting()`.
````

````{tab-item} TypeScript
:sync: typescript

`new AffineGroup(operations)` makes the group; its `pointGroup()` gives an `Identified` with
`key()`, a `CrystalClass` for a group of space, and `setting()`.
````
`````

## Tensors with values

A tensor with values is made of its kind and its 3ⁿ components, in the order of a row of a form. It
is checked for the intrinsic symmetry of its kind within a tolerance ([Numbers, tolerances and
errors, "Tolerances"](numbers.md#tolerances)), not for the symmetry of a crystal: a tensor with the
symmetry of a group is made from the form, as the sum of its rows times the values of the
independent components.

The kind is given without its time parity, that of a magnetoelectric or a piezomagnetic tensor as
well. The parity decides which components a magnetic group allows; it plays no part in Voigt's
notation or in a change of frame, which turns the axes and does not reverse time. A crystal whose
magnetic order is reversed, such as the opposite antiferromagnetic domain, has the components of a
time-odd tensor with the opposite sign, which the caller gives.

### Voigt's notation

A tensor that is symmetric in a pair of indices is written with one index for the pair, 1 to 6 for
xx, yy, zz, yz, zx and xy: a symmetric tensor of rank 2 as six numbers, one of rank 3 with such a
pair as a matrix of 3 × 6 or 6 × 3 numbers, one of rank 4 with two as a matrix of 6 × 6. For the
indices 4, 5 and 6 the literature defines the entry of the matrix as the component of the tensor for
some quantities and as its double for others; the caller gives this factor, 1 or 2, for each pair.
It is 2 for the piezoelectric coefficients d and 1 for the elastic stiffnesses c.

Newnham (2005, p. 101) gives d₁₁ = 2.27 pC/N and d₁₄ = −0.67 pC/N for right-handed quartz, in the
frame of `321`, with the twofold axis along x. The independent components of the form are then d_xxx
= d₁₁ and d_xyz = d₁₄/2. The example makes the tensor from them, writes its matrix, that of the
class 32 for these values, with d₁₂ = −d₁₁, d₂₅ = −d₁₄ and d₂₆ = −2d₁₁, and reads the matrix back.

The signs are those of Newnham's axes, and authors differ in them. The twofold axis is polar: with x
along −a instead of a and z as before, the setting is the same and d₁₁ has the opposite sign. In
left-handed quartz, the mirror image, both coefficients have the opposite sign.

```{example} piezoelectric_tensor_of_quartz
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`Tensor::<3>::new(spec, components)` makes a tensor of a `TensorSpec`; `to_voigt(&factors)` gives a
`Voigt`, an enumeration of the shapes `Vector`, `ThreeBySix`, `SixByThree` and `SixBySix`, and
`Tensor::read_voigt(spec, &voigt, &factors)` reads it. The factors are `VoigtFactor::One` and
`VoigtFactor::Two`, one per pair.
````

````{tab-item} Python
:sync: python

`Tensor(spec, components)` makes a tensor of a `TensorSpec`; `to_voigt(factors)` gives an array of
the shape (6,), (3, 6), (6, 3) or (6, 6), and `Tensor.read_voigt(spec, voigt, factors)` reads it.
The factors are `VoigtFactor.One` and `VoigtFactor.Two`, one per pair.
````

````{tab-item} TypeScript
:sync: typescript

`new Tensor(spec, components)` makes a tensor of a `TensorSpec`; `toVoigt(factors)` gives an array
of 6 numbers, or of 3 or 6 rows of numbers, and `Tensor.readVoigt(spec, voigt, factors)` reads it.
The factors are `'One'` and `'Two'`, one per pair.
````
`````

### A tensor in another frame

An orthogonal matrix whose rows are the new axes in the old frame turns a tensor into the new frame;
an improper matrix changes the sign of an axial tensor besides. So a property along a direction is a
component of the tensor in a frame with an axis along that direction.

The elastic stiffnesses of a cubic crystal have three independent components, c₁₁, c₁₂ and c₄₄, and
the stiffness along a direction depends on the direction all the same:

c′₁₁ = c₁₁ − 2(c₁₁ − c₁₂ − 2c₄₄)(a₁²a₂² + a₂²a₃² + a₃²a₁²)

for the direction with the cosines a₁, a₂, a₃. Silicon has c₁₁ = 1.66, c₁₂ = 0.64 and c₄₄ = 0.80 in
10¹¹ N/m² (Newnham 2005, p. 111). With the last factor 0, 1/4 and 1/3 along [100], [110] and [111]
the formula gives 1.66, 1.95 and 2.047, the values of the example: silicon is stiffest along ⟨111⟩.

```{example} stiffness_along_a_direction
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`rotated(&matrix)` of a tensor takes an `OrthogonalMatrix<3>`, made and checked by
`OrthogonalMatrix::new(rows)`.
````

````{tab-item} Python
:sync: python

`rotated(matrix)` of a tensor takes an {py:class}`~symcrys.OrthogonalMatrix`, made and checked by
`OrthogonalMatrix(rows)`.
````

````{tab-item} TypeScript
:sync: typescript

`rotated(matrix)` of a tensor takes an `OrthogonalMatrix`, made and checked by
`new OrthogonalMatrix(rows)`.
````
`````

### A crystal tilted in the laboratory

The axes of a mounted crystal seldom lie exactly along those of the laboratory. The components of its
tensors in the laboratory come from the frame of the setting: the form, or the tensor with its
values, is taken there and turned as a whole, by the matrix whose columns are the axes x, y, z of the
setting in the laboratory.

The form can also be asked of the group of the turned operations. It is another basis of the same
space, that of the components that are independent in the laboratory, the first ones in their order.
In a slightly tilted frame these are nearly dependent on each other, and the other components follow
from them by large factors. In the example below the largest factor is 24 million at 0.2°, still 1500
at 5° and 180 at 10°; a tilt about a general axis or a tensor of rank 4 can give larger ones. The
basis is right, but the values of its independent components are no good way to fit or to store the
tensor: rounded, they lose the other components. The example turns the piezoelectric tensor of
BaTiO₃, of the class 4mm, by 0.2° about y. With d₁₅ = 392 pC/N, d₃₁ = −34.5 pC/N and d₃₃ = 85.6 pC/N
(Newnham 2005, Table 12.3, p. 94), d_zzz is 85.603 pC/N in the laboratory; from the values of the
three independent components there, rounded to three decimals, it comes out as 7617 pC/N. At some
tilts the form of the turned group is refused even for exact matrices, for this class at about 10⁻⁸
rad, for `222` tilted about [110] at 0.16°, since a component is then independent by about as little
as symcrys takes for an error of the matrices.

A group known only by its matrices is identified first, and the form of the standard setting of its
class is turned by the orientation that the identification gives. That orientation is one of several
rotations that carry the setting onto the group. Its choice does not change the space of the form,
but it can change the values: it does not tell the sense of a polar axis, nor which of the
equivalent choices of axes a table refers to. In the example it turns z of the setting nearly onto
−z, and the three values change their sign; for `32` d_xxx can change its sign, for `mm2` d_zxx and
d_zyy can change places. Values from a table need the orientation of the crystal itself.

The values of a tensor in a turned basis are found by least squares, or, where the rows of the basis
are orthogonal to each other, as they are in the example, by projection onto each row. A caller who
works with linear algebra can also take the form of the turned group and make the rows of its basis
orthonormal, by a QR or a singular value decomposition; the values then belong to combinations of
components, no longer to single ones.

```{example} tilted_crystal
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`OrthogonalMatrix::new(*identified.orientation())` makes the matrix for `rotated` from the
orientation that `point_group()` of a `CartesianGroup` finds; a row of `basis()` is made a tensor by
`Tensor::<3>::new(spec, row.clone())`.
````

````{tab-item} Python
:sync: python

`OrthogonalMatrix(identified.orientation())` makes the matrix for `rotated` from the orientation that
`point_group()` of a {py:class}`~symcrys.CartesianGroup` finds; a row of `basis()` is made a tensor
by `Tensor(spec, row)`.
````

````{tab-item} TypeScript
:sync: typescript

`new OrthogonalMatrix(identified.orientation())` makes the matrix for `rotated` from the orientation
that `pointGroup()` of a `CartesianGroup` finds; a row of `basis()` is made a tensor by
`new Tensor(spec, row)`.
````
`````

The types of this chapter in the reference of each language:

| Type                        | Rust                                                                           | Python                                  | TypeScript                                                            |
| --------------------------- | ------------------------------------------------------------------------------ | --------------------------------------- | --------------------------------------------------------------------- |
| Kind of a tensor            | <a href="rust/symcrys/struct.TensorSpec.html">`TensorSpec`</a>                 | {py:class}`~symcrys.TensorSpec`         | <a href="ts/classes/TensorSpec.html">`TensorSpec`</a>                 |
| Kind with its time parity   | <a href="rust/symcrys/struct.MagneticTensorSpec.html">`MagneticTensorSpec`</a> | {py:class}`~symcrys.MagneticTensorSpec` | <a href="ts/classes/MagneticTensorSpec.html">`MagneticTensorSpec`</a> |
| Form of a tensor            | <a href="rust/symcrys/struct.TensorForm.html">`TensorForm`</a>                 | {py:class}`~symcrys.TensorForm`         | <a href="ts/classes/TensorForm.html">`TensorForm`</a>                 |
| Class of components         | <a href="rust/symcrys/struct.ComponentClass.html">`ComponentClass`</a>         | {py:class}`~symcrys.ComponentClass`     | <a href="ts/classes/ComponentClass.html">`ComponentClass`</a>         |
| Tensor with values          | <a href="rust/symcrys/struct.Tensor.html">`Tensor`</a>                         | {py:class}`~symcrys.Tensor`             | <a href="ts/classes/Tensor.html">`Tensor`</a>                         |
| Orthogonal matrix           | <a href="rust/symcrys/struct.OrthogonalMatrix.html">`OrthogonalMatrix`</a>     | {py:class}`~symcrys.OrthogonalMatrix`   | <a href="ts/classes/OrthogonalMatrix.html">`OrthogonalMatrix`</a>     |
| Group of Cartesian matrices | <a href="rust/symcrys/struct.CartesianGroup.html">`CartesianGroup`</a>         | {py:class}`~symcrys.CartesianGroup`     | <a href="ts/classes/CartesianGroup.html">`CartesianGroup`</a>         |

## Sources

- **Tensors and the symmetry of a crystal:** ITC Vol. D § 1.1.4 (Neumann's principle, p. 11; Voigt's
  notation, pp. 24–27; the 21 elastic stiffnesses, p. 27; the gyration tensor, pp. 30–31).
- **The groups that allow a property:** ITA 2016 Table 3.2.2.1 (p. 738) for optical activity and
  piezoelectricity; ITC Vol. D Table 1.5.2.4 (p. 113) for the spontaneous magnetization,
  Table 1.5.7.1 (p. 135) for piezomagnetism, and Table 1.5.8.1 (pp. 139–140) for the magnetoelectric
  effect, its forms and the toroidal moment.
- **Second-harmonic generation:** ITC Vol. D § 1.7.2.2.1.3 (p. 185); M. Fiebig, V. V. Pavlov and R.
  V. Pisarev, _J. Opt. Soc. Am. B_ **22**, 96 (2005), pp. 97–100; R. R. Birss, _Symmetry and
  Magnetism_ (1966), Tables 4e (pp. 60–61) and 7 (pp. 103–108); S. V. Gallego _et al._, _Acta
  Cryst._ A**75**, 438 (2019), p. 444.
- **Transport and time reversal:** ITC Vol. D § 1.1.1.5 (p. 5); S. Haussühl, _Physical Properties of
  Crystals_ (2007), p. 307; Gallego _et al._ (2019), pp. 441–443.
- **Quartz, BaTiO₃, silicon and Cr₂O₃:** R. E. Newnham, _Properties of Materials_ (2005), pp. 92,
  94, 101, 111, 139; for left-handed quartz, W. Kleber, J. Bohm _et al._, _Einführung in die
  Kristallographie_, 20th ed. (2021), § 5.6.1 (p. 426).

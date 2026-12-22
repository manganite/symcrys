# Property tensors

A physical property of a crystal is invariant under every operation that leaves the crystal
invariant (Neumann's principle, ITC Vol. D § 1.1.4.1, p. 11). A tensor that describes the property
can therefore have only some of its components, and some of these depend on each other: the form of
the tensor under the group. symcrys computes this form for every tensor up to rank 4 of a kind that
the caller names, says which properties a group allows, and handles a tensor with its values: it
writes it in Voigt's notation, reads it back and turns it into another frame.

## What a tensor is asked of

A form is a question of a point group of three dimensions: of a crystal class, of a magnetic point
group ([Magnetic point groups](magnetic-point-groups.md)), or of a group of Cartesian operations
that the caller gives. A form depends on the orientation of the group and is asked of a setting;
whether the group allows a property at all does not, and is asked of the key. The tensors of a space
group are those of its point group, since a translation changes no component of a tensor
([Groups with translations](groups-with-translations.md), "The point group as a map").

The components of a form refer to the Cartesian frame of the setting: in `321` x is along a, a
twofold axis, and z along c, the threefold axis. The frame of every setting is stated in the
conventions,
[`docs/conventions.md`, "Cartesian frame"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#cartesian-frame).
A group of Cartesian operations has the frame of its matrices.

## The kind of a tensor

The kind of a tensor is given by its rank, the number of its indices, from 0 to 4; by its behaviour
under an improper operation, where an axial tensor takes a factor −1 that a polar one does not; by
its intrinsic symmetry, that under permutations of its own indices, which does not depend on the
crystal; and, for a magnetic point group, by its time parity: a time-odd tensor changes its sign
under an operation with time reversal, a time-even one does not. A crystal class takes time-even
tensors only. The names of the intrinsic symmetries, with their Jahn symbols, and the order of kinds
are stated in the conventions,
[`docs/conventions.md`, "Tensors"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#tensors).

Some properties have a name, which gives the kind of their tensor: the piezoelectric tensor d_ijk,
in P_i = d_ijk T_jk with the polarization P and the stress T, is polar, of rank 3 and symmetric in
its last two indices; the magnetoelectric tensor α_ij, in P_i = α_ij H_j, is axial, of rank 2 and
time-odd, since the magnetic field is an axial vector that time reversal reverses (ITC Vol. D
§ 1.5.8.1, p. 140). The example lists the kinds of the eight named properties, and that of the
elastic stiffnesses, which have no name in symcrys and are given by their kind. The number at the
end is that of the independent components without any symmetry of the crystal, under the group `1`:
18 for the piezoelectric tensor (ITA 2016 Table 3.2.2.1, p. 738) and 21 for the elastic stiffnesses
(ITC Vol. D § 1.1.4.10.6.1, p. 27).

```{example} tensor_kinds
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`TensorSpec::new(rank, kind, intrinsic_symmetry)` makes the kind of a time-even tensor, refused with
`Error::InvalidInput` where the intrinsic symmetry does not apply at the rank;
`MagneticTensorSpec::new(spec, parity)` adds the time parity, and `spec.into()` makes the time-even
one. `spec()` of a `TensorProperty` or a `MagneticTensorProperty` gives the kind of its tensor. The
types of the parts are the enumerations `TensorRank`, `TensorKind`, `IntrinsicSymmetry` and
`TimeParity`.
````

````{tab-item} Python
:sync: python

`TensorSpec(rank, kind, intrinsic_symmetry)` makes the kind of a time-even tensor and raises
`InvalidInputError` where the intrinsic symmetry does not apply at the rank;
`MagneticTensorSpec(spec, parity)` adds the time parity, time-even where it is left out. `spec()` of
a `TensorProperty` or a `MagneticTensorProperty` gives the kind of its tensor. The types of the
parts are the enumerations `TensorRank`, `TensorKind`, `IntrinsicSymmetry` and `TimeParity`.
````

````{tab-item} TypeScript
:sync: typescript

`new TensorSpec(rank, kind, intrinsicSymmetry)` makes the kind of a time-even tensor and throws a
`SymcrysError` of the kind `'InvalidInput'` where the intrinsic symmetry does not apply at the rank;
`new MagneticTensorSpec(spec, parity)` adds the time parity, and `MagneticTensorSpec.from(spec)`
makes the time-even one. `TensorProperty.spec(property)` and `MagneticTensorProperty.spec(property)`
give the kind of the tensor of a property. The types of the parts are the unions of strings
`TensorRank`, `TensorKind`, `IntrinsicSymmetry` and `TimeParity`.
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
([`docs/conventions.md`, "Tensors"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#tensors)).

Under `321`, the point group of quartz with its twofold axis along x, the piezoelectric tensor has
two independent components, d_xxx and d_xyz, and 25 relations between its 27 components. The example
writes each row by its components that are not zero: d_xyy = d_yxy = d_yyx = −d_xxx and d_yxz
= d_yzx = −d_xyz. These are the five coefficients d₁₁, d₁₂, d₁₄, d₂₅ and d₂₆ of the matrix that
R. E. Newnham, _Properties of Materials_ (2005), prints for the class 32 (Table 12.2, p. 92).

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

### Another setting, another form

The same tensor of the same class has another form where the class stands otherwise in the frame.
The gyration tensor g_ij of optical activity, axial and symmetric, has for the class 2 the
components xx, yy, zz and xz where the twofold axis is along y, and xx, yy, zz and xy where it is
along z, as ITC Vol. D prints both (§ 1.1.4.10.7.2, pp. 30–31). symcrys gives the first for the
setting with unique axis b and the second for that with unique axis c. A caller whose frame is
another one gives the operations of the group as Cartesian matrices instead; here the twofold
rotation about z, with the second form again.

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

A time-even tensor has under a magnetic point group the form that it has under its crystal class,
since time reversal does not change it. A time-odd tensor tells the magnetic groups of a class
apart. Under a grey group it vanishes, since time reversal itself is an operation of the group;
under a white group, which has no operation with time reversal, it has the form of a time-even
tensor that is otherwise of the same kind.

The magnetoelectric tensor vanishes under the grey group of the class -3m, and under `-3m` and
`-3m'`, which hold the inversion without time reversal. Under `-3'm'`, the group of
antiferromagnetic Cr₂O₃, its three components on the diagonal remain, α_xx = α_yy and α_zz; the
effect was first observed in this crystal (Newnham 2005, p. 139; ITC Vol. D § 1.5.8.1, p. 140).
Under `-3'm` an antisymmetric tensor with one independent component remains, α_xy = −α_yx. ITC
Vol. D Table 1.5.8.1 (p. 139) prints both forms.

```{example} magnetoelectric_forms
```

## The properties that a group allows

A group allows a property where the tensor of the property does not vanish under it. The properties
with a name can be asked for one by one or listed; what each of them is, with its print source, is
documented at <a href="rust/symcrys/enum.TensorProperty.html">the properties of a crystal class</a>
and <a href="rust/symcrys/enum.MagneticTensorProperty.html">those of a magnetic point group</a>.
Quartz, of the class 32, is optically active and piezoelectric (ITA 2016 Table 3.2.2.1, p. 738). Of
the class -3m, the magnetic groups differ in what they allow as ITC Vol. D Table 1.5.8.3 (p. 142)
classifies them: `-3m'` a spontaneous magnetization, `-3'm'` and `-3'm` the linear magnetoelectric
effect, `-3m` and `-3m'` piezomagnetism, and `-3m1'` none of these. The numbers of the magnetic
point groups at the end are those that ITC Vol. D prints: 31 allow ferromagnetism (p. 113), 58 the
magnetoelectric effect (p. 140), 31 of these a spontaneous toroidal moment (footnote 3, p. 140), and
66 piezomagnetism (p. 134).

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

The property tensors of a crystal are asked of the point group of its space group. The families with
translations that symcrys has as keys are those of the line and the plane, whose point groups have
no tensors of space; a space group is given by its operations, and its point group identified as a
crystal class. The example takes the general position of P3₁21, a space group of low-temperature
α-quartz (ITA 2006, p. 511). The setting is `321`, so that the form of a tensor is that of this
setting; where the identified group has no setting, its linear parts are those of the class in a
basis that is none of its settings.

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
is checked for the intrinsic symmetry of its kind, not for the symmetry of a crystal: a tensor with
the symmetry of a group is made from the form, as the sum of its rows times the values of the
independent components.

### Voigt's notation

A tensor that is symmetric in a pair of indices is written with one index for the pair, 1 to 6 for
xx, yy, zz, yz, zx and xy (ITC Vol. D eq. (1.1.4.6), p. 24): a tensor of rank 3 with such a pair as
a matrix of 3 × 6 or 6 × 3 numbers, one of rank 4 with two as a matrix of 6 × 6. For the indices 4,
5 and 6 print defines the entry of the matrix as the component of the tensor for some quantities and
as its double for others; the caller gives this factor, 1 or 2, for each pair. It is 2 for the
piezoelectric coefficients d and 1 for the elastic stiffnesses c (§§ 1.1.4.10.3 and 1.1.4.10.5,
pp. 24, 27).

Newnham (2005, p. 101) gives d₁₁ = 2.27 pC/N and d₁₄ = −0.67 pC/N for right-handed quartz, in the
frame of `321`, with the twofold axis along x. The independent components of the form are then d_xxx
= d₁₁ and d_xyz = d₁₄/2. The example makes the tensor from them, writes its matrix, which is that of
Newnham's Table 12.2 (p. 92) for these values, with d₁₂ = −d₁₁, d₂₅ = −d₁₄ and d₂₆ = −2d₁₁, and
reads the matrix back.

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
the stiffness along a direction depends on the direction all the same. Newnham (2005, p. 111) gives
it as

c′₁₁ = c₁₁ − 2(c₁₁ − c₁₂ − 2c₄₄)(a₁²a₂² + a₂²a₃² + a₃²a₁²)

for the direction with the cosines a₁, a₂, a₃, and for silicon c₁₁ = 1.66, c₁₂ = 0.64 and c₄₄ = 0.80
in 10¹¹ N/m² (Table 13.2). With the last factor 0, 1/4 and 1/3 along [100], [110] and [111] the
formula gives 1.66, 1.95 and 2.047, the values of the example: silicon is stiffest along ⟨111⟩.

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

The types of this chapter in the reference of each language:

| Type                        | Rust                                                                           | Python                                  | TypeScript                                                            |
| --------------------------- | ------------------------------------------------------------------------------ | --------------------------------------- | --------------------------------------------------------------------- |
| Kind of a tensor            | <a href="rust/symcrys/struct.TensorSpec.html">`TensorSpec`</a>                 | {py:class}`~symcrys.TensorSpec`         | <a href="ts/classes/TensorSpec.html">`TensorSpec`</a>                 |
| Kind with its time parity   | <a href="rust/symcrys/struct.MagneticTensorSpec.html">`MagneticTensorSpec`</a> | {py:class}`~symcrys.MagneticTensorSpec` | <a href="ts/classes/MagneticTensorSpec.html">`MagneticTensorSpec`</a> |
| Form of a tensor            | <a href="rust/symcrys/struct.TensorForm.html">`TensorForm`</a>                 | {py:class}`~symcrys.TensorForm`         | <a href="ts/classes/TensorForm.html">`TensorForm`</a>                 |
| Tensor with values          | <a href="rust/symcrys/struct.Tensor.html">`Tensor`</a>                         | {py:class}`~symcrys.Tensor`             | <a href="ts/classes/Tensor.html">`Tensor`</a>                         |
| Orthogonal matrix           | <a href="rust/symcrys/struct.OrthogonalMatrix.html">`OrthogonalMatrix`</a>     | {py:class}`~symcrys.OrthogonalMatrix`   | <a href="ts/classes/OrthogonalMatrix.html">`OrthogonalMatrix`</a>     |
| Group of Cartesian matrices | <a href="rust/symcrys/struct.CartesianGroup.html">`CartesianGroup`</a>         | {py:class}`~symcrys.CartesianGroup`     | <a href="ts/classes/CartesianGroup.html">`CartesianGroup`</a>         |

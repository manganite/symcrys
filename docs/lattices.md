# Lattices and the classifications

Lattices are the second building block of the groups with translations, beside the point groups. The
two are linked by the symmetry of the lattices themselves: the point group of a lattice, its
holohedry, is again a point group of the catalogue. What describes a basis, a cell or a lattice in
every dimension belongs to the lattices: the basis of a lattice, the parameters of a cell and the
restrictions on them, the Bravais lattices and their cells, the lattice systems with their
holohedries, and the axial systems. What classifies point groups, the crystal systems and crystal
families, belongs to the point groups. In Rust and in Python, the lattices are the module `lattices`
and the crystal systems and crystal families are in the modules of the point groups; the TypeScript
package exports all of them at its top level.

Groups and lattices are classified in several ways, and symcrys keeps four of them apart: the
crystal system of a point group, the lattice system of a lattice, the crystal family that joins the
two, and the conventional coordinate system of a setting. What each is of and what it decides is
stated in the complete conventions,
["Classifications"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#classifications).
They are easily confused, because their names overlap: "hexagonal" names a crystal system, a crystal
family, a lattice system and a kind of axes. The section ["The class -3m in the four
classifications"](#the-class--3m-in-the-four-classifications) below reads them for one class.

## Crystal systems and crystal families

A point group acts on a lattice where each of its operations maps the lattice onto itself. Lattices
whose shape is more special than the point group asks for do not count, as a cubic one for a point
group with a single threefold axis. Such a point group, if it has no sixfold rotation or
rotoinversion, acts both on hexagonal and on rhombohedral lattices; one that has such an operation
acts on hexagonal lattices only, since a rhombohedral lattice does not have that symmetry. The
lattices themselves are classified in the next section, by their own symmetry.

A crystal system joins the crystal classes that act on the same Bravais types of lattices; it is the
same in every setting of a group. A crystal family is the smallest classification made of whole
crystal systems and whole lattice systems: the trigonal and the hexagonal crystal systems of space
form the hexagonal crystal family, and every other crystal family is one crystal system. A crystal
system gives its crystal family and the lattice systems on whose lattices its classes act, two for
the trigonal system; a crystal family has as its symbol the first letter of the symbols of its
Bravais lattices. In the plane, the crystal families coincide with the crystal systems; the oblique,
rectangular and square families have the symbols m, o and t, from their second names monoclinic,
orthorhombic and tetragonal. On the line there is only one crystal family, crystal system, lattice
system and Bravais lattice; they need no name, and symcrys has no type for them.

The example lists, for each crystal system of space and of the plane, its classes. Each class is
written by its key ([Families and keys, "Keys"](families.md#keys)), which names the class and not a
setting: `-3m` is the class, in any of its settings, and `-6m2` the class that ITA also names by its
other setting, `-62m`.

```{example} crystal_systems
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CrystalSystem` and `CrystalFamily` are in `symcrys::crystal_classes`, `PlaneCrystalSystem` and
`PlaneCrystalFamily` in `symcrys::plane_point_groups`; each has `ALL`, is written by `Display` and
read by `str::parse`. A crystal system answers `crystal_family()` and `lattice_systems()`, a
crystal family `symbol()`. The keys of the crystal classes, the magnetic point groups, the plane
point groups, the plane groups and the frieze groups answer `crystal_system()`.
````

````{tab-item} Python
:sync: python

`CrystalSystem` and `CrystalFamily` are in `symcrys.crystal_classes`, `PlaneCrystalSystem` and
`PlaneCrystalFamily` in `symcrys.plane_point_groups`, each an `enum.Enum` whose values are the
names, iterated in their order; `str()` writes the name, and the class reads it,
`CrystalSystem("trigonal")`. A crystal system answers `crystal_family()` and
`lattice_systems()`, a crystal family `symbol()`. The keys of the crystal classes, the magnetic
point groups, the plane point groups, the plane groups and the frieze groups answer
`crystal_system()`.
````

````{tab-item} TypeScript
:sync: typescript

`CrystalSystem`, `CrystalFamily`, `PlaneCrystalSystem` and `PlaneCrystalFamily` are unions of
string literals, the names of their members (`'Trigonal'`), each with a namespace of the same name
that holds `ALL` and its functions: `CrystalSystem.format(system)` writes the name,
`CrystalSystem.parse(text)` reads it, `CrystalSystem.crystalFamily(system)` and
`CrystalSystem.latticeSystems(system)` answer for a crystal system, `CrystalFamily.symbol(family)`
for a crystal family. The keys of the crystal classes, the magnetic point groups, the plane point
groups, the plane groups and the frieze groups answer `crystalSystem()`.
````
`````

## Lattice systems and Bravais lattices

A lattice system joins the Bravais lattices of one holohedry, the point symmetry of its lattices. It
is a property of a lattice, the same on whatever axes the lattice is described: a lattice hR
described on hexagonal axes is rhombohedral. The Bravais lattices are named by their symbols, the
symbol of the crystal family and a letter of the centring. A Bravais lattice is centred where its
conventional cell holds lattice points besides its corners; the conventional cell of hR is the
triple obverse cell on hexagonal axes, so that hR is centred. Each holohedry is a crystal class or a
plane point group, the key of [Families and keys, "Keys"](families.md#keys).

```{example} lattice_systems
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`LatticeSystem`, `PlaneLatticeSystem`, `BravaisLattice` and `PlaneBravaisLattice` are in
`symcrys::lattices`, each with `ALL`, `Display` and `FromStr`. A lattice system answers
`bravais_lattices()` and `holohedry()`, a `CrystalClass` or a `PlanePointGroup`; a Bravais lattice
answers `symbol()`, `is_centred()` and, in space, `conventional_cell()`.
````

````{tab-item} Python
:sync: python

`LatticeSystem`, `PlaneLatticeSystem`, `BravaisLattice` and `PlaneBravaisLattice` are in
`symcrys.lattices`, each an `enum.Enum` whose values are the names or symbols. A lattice system
answers `bravais_lattices()` and `holohedry()`; a Bravais lattice answers `symbol()`,
`is_centred()` and, in space, `conventional_cell()`.
````

````{tab-item} TypeScript
:sync: typescript

`LatticeSystem`, `PlaneLatticeSystem`, `BravaisLattice` and `PlaneBravaisLattice` are unions of
string literals with namespaces of the same name: `LatticeSystem.bravaisLattices(system)`,
`LatticeSystem.holohedry(system)`, `BravaisLattice.isCentred(lattice)`,
`BravaisLattice.conventionalCell(lattice)` and `format` and `parse` in each. The members of
`BravaisLattice` and `PlaneBravaisLattice` are named after the symbols with an upper-case first
letter (`'HR'` for hR, `'Oc'` for oc); `format` writes the symbol.
````
`````

## The conventional coordinate system of a setting

A setting refers its group to a conventional coordinate system: one kind for each crystal family,
and two for the hexagonal crystal family of space, hexagonal and rhombohedral axes, which the axes
of a setting name. Every setting of a hexagonal class has hexagonal axes; only the trigonal classes
have settings on rhombohedral axes as well. On the coordinate system depend the symmetry directions
along which the symbol of the setting reads, the restrictions on the parameters of its cell, its
Cartesian basis and, on hexagonal axes, the Bravais–Miller [indices of directions and
faces](point-groups.md#directions-and-faces). The complete conventions state the rule and work
through the examples shown here, `-3m` on its two axes and `321` beside `312`,
["Classifications"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#classifications).

The setting `-3 2/m 1` of `-3m` has hexagonal axes, the setting `-3 2/m` rhombohedral axes: the
same class in the same crystal system, with other restrictions on the cell and other symmetry
directions.

```{example} coordinate_systems
```

Hexagonal axes have three sets of symmetry directions. A trigonal class with twofold axes or
mirrors, `32`, `3m` or `-3m`, writes its symbol along all three, `3` and `-3` along the first only:
the twofold axes of `32` lie along the second set in the setting `321` and along the third in
`312` ([Settings, "The positions of a symbol"](settings.md#the-positions-of-a-symbol)). Both
settings have the same crystal system and the same coordinate system.

```{example} trigonal_twofold_axes
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`axes()` of a setting of a crystal class or a magnetic point group is an `Option<AxialSystem>`,
`Some` for a trigonal or hexagonal setting; `AxialSystem` (`symcrys::lattices`) is written by
`Display`, `hexagonal axes` or `rhombohedral axes`. `cell_restrictions()` of a setting of a point
group gives the `CellRestrictions`, `symbol_positions()` the positions of its symbol.
````

````{tab-item} Python
:sync: python

`axes()` of a setting of a crystal class or a magnetic point group is an `AxialSystem`
(`symcrys.lattices`), `None` where the setting is neither trigonal nor hexagonal; `str()` writes
`hexagonal axes` or `rhombohedral axes`. `cell_restrictions()` of a setting of a point group gives
the `CellRestrictions`, `symbol_positions()` the positions of its symbol.
````

````{tab-item} TypeScript
:sync: typescript

`axes()` of a setting of a crystal class or a magnetic point group is an `AxialSystem`,
`'Hexagonal'` or `'Rhombohedral'`, `undefined` where the setting is neither trigonal nor
hexagonal; `AxialSystem.format(axes)` writes `hexagonal axes` or `rhombohedral axes`.
`cellRestrictions()` of a setting of a point group gives the `CellRestrictions`,
`symbolPositions()` the positions of its symbol.
````
`````

## The class -3m in the four classifications

To classify `-3m`, ask first of what. Its crystal system is that of the class, trigonal in every
setting. A lattice system is of a lattice: `-3m` has none of its own, but acts on lattices of two,
hexagonal and rhombohedral. Axes are of a setting: `-3m` has settings on both kinds. The crystal
family holds for classes and lattices alike, and is hexagonal here for all of them.

In space the word "hexagonal" names one thing at each of these places, and three of the four hold
for `-3m`:

| "Hexagonal" names | Of what              | Which                                                               | For `-3m`                                           |
| ----------------- | -------------------- | ------------------------------------------------------------------- | --------------------------------------------------- |
| a crystal system  | a class              | the classes with a sixfold rotation or rotoinversion                | no: `-3m` is trigonal                               |
| a lattice system  | a lattice            | the lattices hP, of the holohedry `6/mmm`                           | it acts on hP, and on hR as well                    |
| a crystal family  | a class or a lattice | the trigonal and hexagonal classes, the lattices hP and hR          | yes                                                 |
| a kind of axes    | a setting            | a = b, α = β = 90°, γ = 120°, c along the threefold or sixfold axis | settings 1 and 2; setting 3 is on rhombohedral axes |

Trigonal and rhombohedral are no synonyms: trigonal is a crystal system, of classes; rhombohedral
is a lattice system, of the lattices hR, and a kind of axes, which some settings of the trigonal
classes have and others do not. A lattice hR is thus rhombohedral by its lattice system and
hexagonal by its crystal family.

Counted by the lattice that its basis spans, as ITA counts a point group given in a basis, `-3m`
belongs to the hexagonal lattice system on hexagonal axes and to the rhombohedral one on
rhombohedral axes: lattice systems classify lattices, not point groups. symcrys asks a setting for
its axes instead, which come to the same for a point group.

```{example} classifications_of_a_class
```

A magnetic point group has the crystal system and the lattice systems of its crystal class.

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`crystal_system()` and `lattice_systems()` of a `CrystalClass` or a `MagneticPointGroup` give a
`CrystalSystem` and a slice of `LatticeSystem`; a `PlanePointGroup` gives a `PlaneCrystalSystem`
and a slice of `PlaneLatticeSystem`.
````

````{tab-item} Python
:sync: python

`crystal_system()` and `lattice_systems()` of a `CrystalClass` or a `MagneticPointGroup` give a
`CrystalSystem` and a list of `LatticeSystem`; a `PlanePointGroup` gives a `PlaneCrystalSystem`
and a list of `PlaneLatticeSystem`.
````

````{tab-item} TypeScript
:sync: typescript

`crystalSystem()` and `latticeSystems()` of a `CrystalClass` or a `MagneticPointGroup` give a
`CrystalSystem` and an array of `LatticeSystem`; a `PlanePointGroup` gives a `PlaneCrystalSystem`
and an array of `PlaneLatticeSystem`, each written by the `format` of its namespace.
````
`````

## The parameters of a cell and their restrictions

The parameters of a cell are its edge lengths a, b, c and its angles α, β, γ in degrees, in the
plane a, b and γ. The operations of a point group in a setting restrict them: they give the
parameters to be determined, the parameters that are equal, the angles they fix and the angles that
are conventionally taken non-acute. symcrys computes them from the metric tensors that the
operations keep. They belong to the coordinate system of the setting, not to a lattice system: the
example gives them for every setting of each holohedry, with its crystal system and its axes. Of
`2/m`, the setting with the unique axis a is one that the conventions, ["Beyond the International
Tables"](conventions.md#beyond-the-international-tables), derive from those ITA prints.

The two settings of `-3m` on hexagonal axes, `-3 2/m 1` and `-3 1 2/m`, have the same restrictions,
but only the first occurs with a lattice hR described on hexagonal axes, in its triple obverse cell.
All twelve operations of `-3 2/m 1` map the centring translations of the obverse cell onto one
another, but only six of the twelve of `-3 1 2/m` do; the other six lead to the reverse cell. The
space groups of this orientation, P3̄1m and P3̄1c, therefore have the lattice hP only.

```{example} cell_restrictions
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CellRestrictions` (`symcrys::lattices`) has the fields `parameters`, a `Vec<CellParameter>`,
`equal_parameters`, `fixed_angles`, pairs of a `CellAngle` and its value in degrees, and
`non_acute_angles`. `CellParameter` and `CellAngle` are written by `Display`: `a`, `b`, `c`, `α`,
`β`, `γ`.
````

````{tab-item} Python
:sync: python

`CellRestrictions` (`symcrys.lattices`) has the attributes `parameters`, a list of `CellParameter`,
`equal_parameters`, `fixed_angles`, pairs of a `CellAngle` and its value in degrees, and
`non_acute_angles`. `str()` writes a `CellParameter` or a `CellAngle`: `a`, `b`, `c`, `α`, `β`, `γ`.
````

````{tab-item} TypeScript
:sync: typescript

`CellRestrictions` is a readonly object with the properties `parameters`, `equalParameters`,
`fixedAngles`, pairs of a `CellAngle` and its value in degrees, and `nonAcuteAngles`.
`CellParameter.format` and `CellAngle.format` write a parameter or an angle: `a`, `b`, `c`, `α`,
`β`, `γ`.
````
`````

## The basis of a lattice

A lattice of two or three dimensions has infinitely many bases. A basis of a lattice of N
dimensions, 1 ≤ N ≤ 3, is one of them: N vectors in Cartesian coordinates, the columns of its
matrix. It is made from the parameters of a cell, in the Cartesian system of the conventions,
["Cartesian axes and the reciprocal
lattice"](conventions.md#cartesian-axes-and-the-reciprocal-lattice), from its matrix, or for a
setting of a point group in the [Cartesian frame of the
setting](operations.md#the-cartesian-frame-of-a-setting). A basis gives its metric tensor, the
volume of its cell, its reciprocal basis (a_i · a*_j = δ_ij, without the factor 2π of physics), the
Cartesian vectors of directions and of the normals of faces, the coefficients of a Cartesian vector
in the basis and in the reciprocal basis, the angles between directions and between faces, and its
parameters. It also tells which operations of a list lie in the Bravais group of the lattice it
spans, the integer matrices W that keep its metric G, WᵀGW = G, within a tolerance whose measure the
conventions state, ["Tolerances"](conventions.md#tolerances); how it is chosen for a measured cell
is shown in [Numbers, tolerances and errors, "Choosing a
tolerance"](numbers.md#choosing-a-tolerance). That is the lattice the basis spans, not a centred
lattice described in the same cell: the triple hexagonal cell of a lattice hR, taken as a basis,
spans a lattice hP, whose metric all 24 operations of `6/mmm` keep, while only the 12 of the
holohedry `-3m` map the lattice hR onto itself.

In the example all 24 operations of `6/mmm` keep the metric of a hexagonal cell, and only four keep
that of a cell with a ≠ b. The last basis is the primitive cell of the lattice cF, (b + c)/2, (a +
c)/2, (a + b)/2 of a cubic cell of edge 1: its parameters are those of a rhombohedral cell with α =
60°, while its lattice is cubic. Its volume is a quarter of that of the cube, as the lattice cF has
four points in the cubic cell.

```{example} lattice_basis
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`LatticeBasis<N>` (`symcrys::lattices`) is made by `CellParameters::lattice_basis()`,
`PlaneCellParameters::lattice_basis()` or `LatticeBasis::new(matrix)`, each a `Result`, or by
`lattice_basis()` of a setting of a point group. It answers `basis()`, `metric()`, `volume()`,
`reciprocal()`, `direction(uvw)`, `face_normal(hkl)`, `direct_coefficients(vector)`,
`reciprocal_coefficients(vector)`, `angle_between_directions(u, v)`, `angle_between_faces(h1, h2)`,
`parameters()` and `operations_in_bravais_group(operations)`, the indices of the operations in the
Bravais group, with `operations_in_bravais_group_with(operations, tolerance)` for a tolerance of its
own. A direction or a face is a `Uvw` or an `Hkl`, or a vector of exact or floating-point
coordinates.
````

````{tab-item} Python
:sync: python

`LatticeBasis` (`symcrys.lattices`) is made by `CellParameters(a, b, c, alpha, beta,
gamma).lattice_basis()`, `PlaneCellParameters(a, b, gamma).lattice_basis()` or
`LatticeBasis(matrix)`, or by `lattice_basis()` of a setting of a point group. It answers
`basis()`, `metric()`, `volume()`, `reciprocal()`, `direction(uvw)`, `face_normal(hkl)`,
`direct_coefficients(vector)`, `reciprocal_coefficients(vector)`,
`angle_between_directions(u, v)`, `angle_between_faces(h1, h2)`, `parameters()`, a
`CellParameters` in space and a `PlaneCellParameters` in the plane, and
`operations_in_bravais_group(operations, *, tolerance=…)`. Matrices and vectors are NumPy arrays of
`float`; a direction or a face is a `Uvw` or an `Hkl`, or an array of `int`, `Fraction` or
`float`.
````

````{tab-item} TypeScript
:sync: typescript

`LatticeBasis` is made by `new CellParameters({ a, b, c, alpha, beta, gamma }).latticeBasis()`,
`new PlaneCellParameters({ a, b, gamma }).latticeBasis()` or `new LatticeBasis(matrix)`, the matrix
an array of its rows, or by `latticeBasis()` of a setting of a point group. It answers `basis()`,
`metric()`, `volume()`, `reciprocal()`, `direction(uvw)`, `faceNormal(hkl)`,
`directCoefficients(vector)`, `reciprocalCoefficients(vector)`, `angleBetweenDirections(u, v)`,
`angleBetweenFaces(h1, h2)`, `parameters()`, a `CellParameters` in space and a
`PlaneCellParameters` in the plane, and
`operationsInBravaisGroup(operations, { tolerance })`. A direction or a face is a `Uvw` or an
`Hkl`, or an array of `Rational` or of `number`.
````
`````

## The cells of the Bravais lattices

A lattice can be described in infinitely many cells. For the Bravais lattices of space symcrys has
the conventional cell and those that ITA 2016 lists beside it in Table 1.5.1.1 (pp. 77–80): none for
aP and cP, and for the others the primitive cells of the lattices I and F and of hR, the cells of
the other settings of the orthorhombic lattices, the cell choices and unique axes of the monoclinic
ones, and further cells of the tetragonal, hexagonal and rhombohedral lattices, among them the
C-centred orthohexagonal cells C₁–C₃ and the triple hexagonal cells H₁–H₃ of hP, and the triple
hexagonal cells R₁–R₃ of hR in the obverse and the reverse setting. The basis of a cell is given in
the conventional cell of the standard setting, and the change from one cell of a lattice to another
is computed exactly, as a [change of coordinates](operations.md#changes-of-coordinates) (P, 0)
written by its basis vectors and origin. How the cells are named and written is stated in the
complete conventions, ["Changes of
coordinates"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#changes-of-coordinates),
and the text of a change in ["Text form of changes of
coordinates"](https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#text-form-of-changes-of-coordinates).
The example gives the changes from the primitive rhombohedral cell to the triple hexagonal cell R₁
in the obverse and in the reverse setting, from the hexagonal cell P to C₁ and to H₁, and from I to
P, which can be compared with that table.

```{example} lattice_cells
```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`LatticeCell` (`symcrys::lattices`) has one variant per Bravais lattice; each but `AP` and `CP`
holds the kind of the cells of its lattice: `LatticeCell::HP(HexagonalCell::H1)`,
`LatticeCell::HR(RhombohedralCell::Hexagonal(TripleHexagonalCell::R1, RhombohedralSetting::Obverse))`.
It answers `lattice()`, `basis()`, a `Matrix<Rational, 3>`, and `change_to(cell)`, a `Result` of a
`CoordinateChange<3>`, written by `Display`; the default of each kind is the conventional cell of
the standard setting.
````

````{tab-item} Python
:sync: python

`LatticeCell` (`symcrys.lattices`) has one class per Bravais lattice, nested in it; each but
`LatticeCell.AP()` and `LatticeCell.CP()` is made of the kind of the cells of its lattice:
`LatticeCell.HR(RhombohedralCell.Hexagonal(TripleHexagonalCell.R1, RhombohedralSetting.Obverse))`,
`LatticeCell.HP(HexagonalCell.H1)`. It answers `lattice()`, `basis()`, a NumPy array of
`Fraction`, and `change_to(cell)`, a `CoordinateChange`, which `str()` writes.
````

````{tab-item} TypeScript
:sync: typescript

`LatticeCell` is a union of readonly objects told apart by `kind`, the Bravais lattice; each but
`{ kind: 'AP' }` and `{ kind: 'CP' }` holds the kind of the cells of its lattice:
`{ kind: 'HP', hexagonalCell: 'H1' }`. Its namespace answers `LatticeCell.lattice(cell)`,
`LatticeCell.basis(cell)`, an array of rows of `Rational`, and `LatticeCell.changeTo(cell, to)`, a
`CoordinateChange`, which `String()` writes.
````
`````

The main types of this chapter in the reference of each language; the module of the lattices holds
the others, among them the kinds of cells (<a href="rust/symcrys/lattices/index.html">`lattices`</a>
in Rust, {py:mod}`symcrys.lattices` in Python):

| Type                   | Rust                                                                                                                                                                                | Python                                                                                                         | TypeScript                                                                                                                             |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Crystal system         | <a href="rust/symcrys/crystal_classes/enum.CrystalSystem.html">`CrystalSystem`</a>, <a href="rust/symcrys/plane_point_groups/enum.PlaneCrystalSystem.html">`PlaneCrystalSystem`</a> | {py:class}`~symcrys.crystal_classes.CrystalSystem`, {py:class}`~symcrys.plane_point_groups.PlaneCrystalSystem` | <a href="ts/types/CrystalSystem.html">`CrystalSystem`</a>, <a href="ts/types/PlaneCrystalSystem.html">`PlaneCrystalSystem`</a>         |
| Crystal family         | <a href="rust/symcrys/crystal_classes/enum.CrystalFamily.html">`CrystalFamily`</a>, <a href="rust/symcrys/plane_point_groups/enum.PlaneCrystalFamily.html">`PlaneCrystalFamily`</a> | {py:class}`~symcrys.crystal_classes.CrystalFamily`, {py:class}`~symcrys.plane_point_groups.PlaneCrystalFamily` | <a href="ts/types/CrystalFamily.html">`CrystalFamily`</a>, <a href="ts/types/PlaneCrystalFamily.html">`PlaneCrystalFamily`</a>         |
| Lattice system         | <a href="rust/symcrys/lattices/enum.LatticeSystem.html">`LatticeSystem`</a>, <a href="rust/symcrys/lattices/enum.PlaneLatticeSystem.html">`PlaneLatticeSystem`</a>                  | {py:class}`~symcrys.lattices.LatticeSystem`, {py:class}`~symcrys.lattices.PlaneLatticeSystem`                  | <a href="ts/types/LatticeSystem.html">`LatticeSystem`</a>, <a href="ts/types/PlaneLatticeSystem.html">`PlaneLatticeSystem`</a>         |
| Bravais lattice        | <a href="rust/symcrys/lattices/enum.BravaisLattice.html">`BravaisLattice`</a>, <a href="rust/symcrys/lattices/enum.PlaneBravaisLattice.html">`PlaneBravaisLattice`</a>              | {py:class}`~symcrys.lattices.BravaisLattice`, {py:class}`~symcrys.lattices.PlaneBravaisLattice`                | <a href="ts/types/BravaisLattice.html">`BravaisLattice`</a>, <a href="ts/types/PlaneBravaisLattice.html">`PlaneBravaisLattice`</a>     |
| Axial system           | <a href="rust/symcrys/lattices/enum.AxialSystem.html">`AxialSystem`</a>                                                                                                             | {py:class}`~symcrys.lattices.AxialSystem`                                                                      | <a href="ts/types/AxialSystem.html">`AxialSystem`</a>                                                                                  |
| Parameters of a cell   | <a href="rust/symcrys/lattices/struct.CellParameters.html">`CellParameters`</a>, <a href="rust/symcrys/lattices/struct.PlaneCellParameters.html">`PlaneCellParameters`</a>          | {py:class}`~symcrys.lattices.CellParameters`, {py:class}`~symcrys.lattices.PlaneCellParameters`                | <a href="ts/classes/CellParameters.html">`CellParameters`</a>, <a href="ts/classes/PlaneCellParameters.html">`PlaneCellParameters`</a> |
| A parameter, an angle  | <a href="rust/symcrys/lattices/enum.CellParameter.html">`CellParameter`</a>, <a href="rust/symcrys/lattices/enum.CellAngle.html">`CellAngle`</a>                                    | {py:class}`~symcrys.lattices.CellParameter`, {py:class}`~symcrys.lattices.CellAngle`                           | <a href="ts/types/CellParameter.html">`CellParameter`</a>, <a href="ts/types/CellAngle.html">`CellAngle`</a>                           |
| Restrictions of a cell | <a href="rust/symcrys/lattices/struct.CellRestrictions.html">`CellRestrictions`</a>                                                                                                 | {py:class}`~symcrys.lattices.CellRestrictions`                                                                 | <a href="ts/interfaces/CellRestrictions.html">`CellRestrictions`</a>                                                                   |
| Basis of a lattice     | <a href="rust/symcrys/lattices/struct.LatticeBasis.html">`LatticeBasis`</a>                                                                                                         | {py:class}`~symcrys.lattices.LatticeBasis`                                                                     | <a href="ts/classes/LatticeBasis.html">`LatticeBasis`</a>                                                                              |
| Cell of a lattice      | <a href="rust/symcrys/lattices/enum.LatticeCell.html">`LatticeCell`</a>                                                                                                             | {py:class}`~symcrys.lattices.LatticeCell`                                                                      | <a href="ts/types/LatticeCell.html">`LatticeCell`</a>                                                                                  |

## Sources

- **Lattices, their bases and their Bravais groups:** ITA 2016 §§ 1.3.2.1, 1.3.3.1 and 1.3.4.3
  (pp. 22, 29, 36).
- **Crystal systems, lattice systems and crystal families:** ITA 2016 § 1.3.4.4 (pp. 39–40), which
  takes the class -3m as an example as well, and Table 2.1.1.1 (p. 143); on the line, § 2.1.3.16
  (p. 172).
- **The Bravais lattices and their cells:** ITA 2016 Tables 1.3.4.1 (p. 39) and 1.5.1.1
  (pp. 77–80).
- **The restrictions on the parameters of a cell:** ITA 2016 Table 2.1.1.1 (p. 143).
- **The orientations and lattices of the trigonal groups:** ITA 2016 Tables 1.3.4.3 (p. 40) and
  2.1.3.1 (p. 151).

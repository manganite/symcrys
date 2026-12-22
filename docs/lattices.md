# Lattices and the classifications

Lattices are the second building block of the groups with translations, beside the point groups;
"the Bravais groups of lattices provide a link between lattices and point groups, the two building
blocks of space groups" (ITA 2016 § 1.3.4.3, p. 36). symcrys has one module for them in every
dimension, `lattices`: the basis of a lattice, the parameters of a cell and the restrictions on
them, the Bravais lattices and their cells, the lattice systems with their holohedries, and the
axial systems. What classifies point groups, the crystal systems and crystal families, is in the
modules of the point groups.

ITA classifies groups and lattices in several ways, and symcrys keeps four of them apart: the
crystal system of a point group, the lattice system of a lattice, the crystal family that joins
the two, and the conventional coordinate system of a setting. What each is of, what it decides and
its print sources are stated in the conventions,
[`docs/conventions.md`, "Classifications"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#classifications).
A crystal system, crystal family or lattice system is written by the first name that print gives
it, in lower case (`trigonal`, `rhombohedral`, `oblique`), and read in any case, by a second name
as well where print gives one (`anorthic` for triclinic).

## Crystal systems and crystal families

A crystal system joins the crystal classes that act on the same Bravais types of lattices; it is
the same in every setting of a group. A crystal family is the smallest classification made of
whole crystal systems and whole lattice systems: the trigonal and the hexagonal crystal systems of
space form the hexagonal crystal family, and every other crystal family is one crystal system. A
crystal system gives its crystal family and the lattice systems on whose lattices its classes act,
two for the trigonal system; a crystal family has the symbol of ITA Table 2.1.1.1 (p. 143), the
first letter of the symbols of its Bravais lattices. The example lists, for each crystal system of
space and of the plane, its classes, which are those of ITA Table 2.1.1.1. In the plane, the
crystal families coincide with the crystal systems. On the line there is one crystal family, one
crystal system and one Bravais lattice, which need no name (ITA § 2.1.3.16, p. 172), and so one
lattice system; symcrys has no type for them.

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

A lattice system joins the Bravais lattices of one holohedry, the point symmetry of its lattices.
It is a property of a lattice, the same on whatever axes the lattice is described: a lattice hR
described on hexagonal axes is rhombohedral. The Bravais lattices are named by their symbols, the
symbol of the crystal family and a letter of the centring (ITA Table 1.3.4.1, p. 39; for the
plane, Table 2.1.1.1, p. 143). A Bravais lattice is centred where its conventional cell holds
lattice points besides its corners; the conventional cell of hR is the triple obverse cell on
hexagonal axes, so that hR is centred. Each holohedry is a crystal class or a plane point group,
the key of chapter [Families and keys](families.md).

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

## The four classifications of a class

The class `-3m` shows the four classifications side by side. Its crystal system is trigonal and
its crystal family hexagonal; it acts on the lattices of two lattice systems, hexagonal (hP, of the
holohedry `6/mmm`) and rhombohedral (hR, of which `-3m` is itself the holohedry); and its settings
have hexagonal or rhombohedral axes, the two kinds of conventional coordinate system of the
hexagonal crystal family.

A magnetic point group has the crystal system and the lattice systems of its crystal class.

```{example} classifications_of_a_class

```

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

## The conventional coordinate system of a setting

A setting refers its group to a conventional coordinate system: one kind for each crystal family,
and two for the hexagonal crystal family of space, hexagonal and rhombohedral axes, which the axes
of a setting name. On it depend the symmetry directions along which the symbol of the setting
reads, the restrictions on the parameters of its cell, its Cartesian basis and, on hexagonal axes,
the Bravais–Miller indices of directions and faces. The conventions state the rule and its print
sources and work through the examples shown here, `-3m` on its two axes and `321` beside `312`,
[`docs/conventions.md`, "Classifications"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#classifications).

The setting `-3 2/m 1` of `-3m` has hexagonal axes, the setting `-3 2/m` rhombohedral axes: the
same class in the same crystal system, with other restrictions on the cell and other symmetry
directions.

```{example} coordinate_systems

```

Hexagonal axes have three sets of symmetry directions, and a trigonal class writes its symbol along
all three: the twofold axes of `32` lie along the second set in the setting `321` and along the
third in `312` (chapter [Settings](settings.md), "The positions of a symbol"). Both settings
have the same crystal system and the same coordinate system.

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

## The parameters of a cell and their restrictions

The parameters of a cell are its edge lengths a, b, c and its angles α, β, γ in degrees, in the
plane a, b and γ. The operations of a point group in a setting restrict them: they give the
parameters to be determined, the parameters that are equal, the angles they fix and the angles
that are conventionally taken non-acute, as ITA Table 2.1.1.1 (p. 143) gives them for each kind
of coordinate system. symcrys computes them from the metric tensors that the operations keep. The
example gives them for every setting of the holohedry of each lattice system. Of `2/m`, the
setting with the unique axis a is one that the conventions derive from those ITA prints. Of
`-3m`, the two settings on hexagonal axes have the restrictions of hexagonal axes: ITA describes
the lattice hR on rhombohedral axes, by its primitive cell, or on hexagonal axes, by its triple
obverse cell.

```{example} cell_restrictions

```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`CellRestrictions` (`symcrys::lattices`) has the fields `parameters`, a `Vec<CellParameter>`,
`equal_parameters`, `fixed_angles`, pairs of a `CellAngle` and its value in degrees, and
`non_acute_angles`. `CellParameter` and `CellAngle` are written by `Display` as ITA writes them:
`a`, `b`, `c`, `α`, `β`, `γ`.
````

````{tab-item} Python
:sync: python

`CellRestrictions` (`symcrys.lattices`) has the attributes `parameters`, a list of
`CellParameter`, `equal_parameters`, `fixed_angles`, pairs of a `CellAngle` and its value in
degrees, and `non_acute_angles`. `str()` writes a `CellParameter` or a `CellAngle` as ITA writes it:
`a`, `b`, `c`, `α`, `β`, `γ`.
````

````{tab-item} TypeScript
:sync: typescript

`CellRestrictions` is a readonly object with the properties `parameters`, `equalParameters`,
`fixedAngles`, pairs of a `CellAngle` and its value in degrees, and `nonAcuteAngles`.
`CellParameter.format` and `CellAngle.format` write a parameter or an angle as ITA writes it: `a`,
`b`, `c`, `α`, `β`, `γ`.
````
`````

## The basis of a lattice

A lattice has infinitely many bases (ITA § 1.3.2.1, p. 22); a basis of a lattice is one of them, N
vectors in Cartesian coordinates. It is made from the parameters of a cell, in the Cartesian system
of the conventions,
[`docs/conventions.md`, "Cartesian frame"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#cartesian-frame),
or from its matrix, whose columns are the basis vectors. A basis gives its metric tensor, its
reciprocal basis, the Cartesian vectors of directions and of the normals of faces, the angles
between them, and its parameters. It also tells which operations of a list lie in the Bravais group
of its lattice, the integer matrices W that keep its metric G, WᵀGW = G (ITA § 1.3.3.1, p. 29),
within a tolerance whose measure the conventions state,
[`docs/conventions.md`, "Metric of a cell"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#metric-of-a-cell).
In the example all 24 operations of `6/mmm` keep the metric of a hexagonal cell, and only four keep
that of a cell with a ≠ b. The last basis is the primitive cell of the lattice cF that ITA Table
1.5.1.1 (p. 77) gives, (b + c)/2, (a + c)/2, (a + b)/2 of a cubic cell of edge 1: its parameters
are those of a rhombohedral cell with α = 60°, while its lattice is cubic.

```{example} lattice_basis

```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`LatticeBasis<N>` (`symcrys::lattices`) is made by `CellParameters::lattice_basis()`,
`PlaneCellParameters::lattice_basis()` or `LatticeBasis::new(matrix)`, each a `Result`. It answers
`basis()`, `metric()`, `reciprocal()`, `direction(uvw)`, `face_normal(hkl)`,
`angle_between_directions(u, v)`, `angle_between_faces(h1, h2)`, `parameters()` and
`operations_in_bravais_group(operations)`, the indices of the operations in the Bravais group, with
`operations_in_bravais_group_with(operations, tolerance)` for a tolerance of its own. A direction
or a face is a `Uvw` or an `Hkl`, or a vector of exact or floating-point coordinates.
````

````{tab-item} Python
:sync: python

`LatticeBasis` (`symcrys.lattices`) is made by `CellParameters(a, b, c, alpha, beta,
gamma).lattice_basis()`, `PlaneCellParameters(a, b, gamma).lattice_basis()` or
`LatticeBasis(matrix)`. It answers `basis()`, `metric()`, `reciprocal()`, `direction(uvw)`,
`face_normal(hkl)`, `angle_between_directions(u, v)`, `angle_between_faces(h1, h2)`,
`parameters()`, a `CellParameters` in space and a `PlaneCellParameters` in the plane, and
`operations_in_bravais_group(operations, *, tolerance=…)`. Matrices and vectors are NumPy arrays of
`float`; a direction or a face is a `Uvw` or an `Hkl`, or an array of `int`, `Fraction` or
`float`.
````

````{tab-item} TypeScript
:sync: typescript

`LatticeBasis` is made by `new CellParameters({ a, b, c, alpha, beta, gamma }).latticeBasis()`,
`new PlaneCellParameters({ a, b, gamma }).latticeBasis()` or `new LatticeBasis(matrix)`, the matrix
an array of its rows. It answers `basis()`, `metric()`, `reciprocal()`, `direction(uvw)`,
`faceNormal(hkl)`, `angleBetweenDirections(u, v)`, `angleBetweenFaces(h1, h2)`, `parameters()`, a
`CellParameters` in space and a `PlaneCellParameters` in the plane, and
`operationsInBravaisGroup(operations, { tolerance })`. A direction or a face is a `Uvw` or an
`Hkl`, or an array of `Rational` or of `number`.
````
`````

## The cells of the Bravais lattices

A Bravais lattice of space has, besides its conventional cell, the cells that ITA Table 1.5.1.1
(pp. 77–80) gives: the primitive cells of the lattices I and F and of hR, the cells of the other
settings of the orthorhombic lattices, the cell choices and unique axes of the monoclinic ones,
and further cells of the tetragonal, hexagonal and rhombohedral lattices, among them the C-centred
orthohexagonal cells C₁–C₃ and the triple hexagonal cells H₁–H₃ of hP, and the triple hexagonal
cells R₁–R₃ of hR in the obverse and the reverse setting. A cell is named as the table names it;
its basis is given in the conventional cell of the standard setting, and the change from one cell
of a lattice to another is computed exactly, as a change of coordinates (P, 0) written by its basis
vectors and origin. Where print gives a cell a symbol, symcrys writes it (`C1`, `H1`, `R1`); a
value that holds any cell of a lattice has no text form, since print gives no symbol for all of its
cells. The rules are stated in the conventions,
[`docs/conventions.md`, "Changes of coordinates"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#changes-of-coordinates),
and the text of a change in
[`docs/conventions.md`, "Text form of changes of coordinates"](https://github.com/manganite/symcrys_rust/blob/main/docs/conventions.md#text-form-of-changes-of-coordinates).
In the example, the changes are those that Table 1.5.1.1 (pp. 77–79) prints from the primitive
rhombohedral cell to the triple hexagonal cell R₁ in the obverse and in the reverse setting, from
the hexagonal cell P to C₁ and to H₁, and from I to P.

```{example} lattice_cells

```

`````{tab-set}
:sync-group: language

````{tab-item} Rust
:sync: rust

`LatticeCell` (`symcrys::lattices`) has one variant per Bravais lattice, each holding the kind of
its cells: `LatticeCell::HR(RhombohedralCell::Hexagonal(TripleHexagonalCell::R1,
RhombohedralSetting::Obverse))`, `LatticeCell::HP(HexagonalCell::H1)`. It answers `lattice()`,
`basis()`, a `Matrix<Rational, 3>`, and `change_to(cell)`, a `Result` of a `CoordinateChange<3>`,
written by `Display`; the default of each kind is the conventional cell of the standard setting.
````

````{tab-item} Python
:sync: python

`LatticeCell` (`symcrys.lattices`) has one class per Bravais lattice, nested in it, made of the
kind of its cells: `LatticeCell.HR(RhombohedralCell.Hexagonal(TripleHexagonalCell.R1,
RhombohedralSetting.Obverse))`, `LatticeCell.HP(HexagonalCell.H1)`. It answers `lattice()`,
`basis()`, a NumPy array of `Fraction`, and `change_to(cell)`, a `CoordinateChange`, which
`str()` writes.
````

````{tab-item} TypeScript
:sync: typescript

`LatticeCell` is a union of readonly objects told apart by `kind`, the Bravais lattice, each with
the kind of its cells: `{ kind: 'HP', hexagonalCell: 'H1' }`. Its namespace answers
`LatticeCell.lattice(cell)`, `LatticeCell.basis(cell)`, an array of rows of `Rational`, and
`LatticeCell.changeTo(cell, to)`, a `CoordinateChange`, which `String()` writes.
````
`````

The types of this chapter in the reference of each language, where the reference of the crate
cites the print source of each:

| Type               | Rust                                                                                | Python                                             | TypeScript                                                           |
| ------------------ | ----------------------------------------------------------------------------------- | -------------------------------------------------- | -------------------------------------------------------------------- |
| Crystal system     | <a href="rust/symcrys/crystal_classes/enum.CrystalSystem.html">`CrystalSystem`</a>  | {py:class}`~symcrys.crystal_classes.CrystalSystem` | <a href="ts/types/CrystalSystem.html">`CrystalSystem`</a>            |
| Crystal family     | <a href="rust/symcrys/crystal_classes/enum.CrystalFamily.html">`CrystalFamily`</a>  | {py:class}`~symcrys.crystal_classes.CrystalFamily` | <a href="ts/types/CrystalFamily.html">`CrystalFamily`</a>            |
| Lattice system     | <a href="rust/symcrys/lattices/enum.LatticeSystem.html">`LatticeSystem`</a>         | {py:class}`~symcrys.lattices.LatticeSystem`        | <a href="ts/types/LatticeSystem.html">`LatticeSystem`</a>            |
| Bravais lattice    | <a href="rust/symcrys/lattices/enum.BravaisLattice.html">`BravaisLattice`</a>       | {py:class}`~symcrys.lattices.BravaisLattice`       | <a href="ts/types/BravaisLattice.html">`BravaisLattice`</a>          |
| Axial system       | <a href="rust/symcrys/lattices/enum.AxialSystem.html">`AxialSystem`</a>             | {py:class}`~symcrys.lattices.AxialSystem`          | <a href="ts/types/AxialSystem.html">`AxialSystem`</a>                |
| Cell restrictions  | <a href="rust/symcrys/lattices/struct.CellRestrictions.html">`CellRestrictions`</a> | {py:class}`~symcrys.lattices.CellRestrictions`     | <a href="ts/interfaces/CellRestrictions.html">`CellRestrictions`</a> |
| Cell parameters    | <a href="rust/symcrys/lattices/struct.CellParameters.html">`CellParameters`</a>     | {py:class}`~symcrys.lattices.CellParameters`       | <a href="ts/classes/CellParameters.html">`CellParameters`</a>        |
| Basis of a lattice | <a href="rust/symcrys/lattices/struct.LatticeBasis.html">`LatticeBasis`</a>         | {py:class}`~symcrys.lattices.LatticeBasis`         | <a href="ts/classes/LatticeBasis.html">`LatticeBasis`</a>            |
| Cell of a lattice  | <a href="rust/symcrys/lattices/enum.LatticeCell.html">`LatticeCell`</a>             | {py:class}`~symcrys.lattices.LatticeCell`          | <a href="ts/types/LatticeCell.html">`LatticeCell`</a>                |

The module of the lattices as a whole: <a href="rust/symcrys/lattices/index.html">`lattices`</a>
(Rust), {py:mod}`symcrys.lattices` (Python); the TypeScript package exports its items at its top
level.

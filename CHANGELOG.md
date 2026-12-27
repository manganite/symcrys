# Changelog

All notable changes to the crate `symcrys` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) as described in `GUIDE.md`.

## [Unreleased]

## [0.20.1] - 2026-12-27

The computed results and the API are those of 0.20.0; the texts that introduce the packages change.

### Changed

- The READMEs and the start page of the documentation introduce symcrys as a library for building
  applications that work with crystallographic symmetry. The descriptions of the packages and the
  first sentence of each reference are worded to match.
- The READMEs say that symcrys is developed with the help of Claude Code, and what its results are
  tested against.

## [0.20.0] - 2026-12-26

The computed results are those of 0.19.0; the release adds functions, among them texts as the
International Tables print them. What can need a change of code or data concerns the asymmetric units
and their inequalities only: stored JSON, that of a unit in npm and that of an `Inequality` with
`serde`, is not read; in npm an `Inequality` is no plain object any more; in Python the two are
printed otherwise. Each is described below.

### Added

- `Setting::crystal_form` (`crystal_form(face)` in Python, `crystalForm(face)` in npm): the crystal
  form that a given face makes, one of those of `crystal_forms`, in the plane that of an edge. It is
  the form of the very indices, a limiting form where the face makes one: under `4mm` the
  ditetragonal pyramid for (321), the ditetragonal prism for (210).
- The text of an asymmetric unit, as print writes it: `AsymmetricUnit` implements `Display` (`str()`
  in Python, `toString()` in npm), `0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y` for `p4mm`.
- `AsymmetricUnit::conditions` with the type `AsymmetricUnitCondition`: the conditions of a unit as
  print joins its inequalities, `0 ≤ x ≤ 1/2` or `y ≤ min(1 - x, 2x)`, each with its text and its
  inequalities.
- `AffineOperationDescription::symbol`: the symbol of an operation of the plane or the line, as the
  International Tables write it in the blocks "Symmetry operations": `4+ 0,0`, `m 1/4,y`, `a x,1/4`,
  `g(1/2,1/2) x,x`, `t(1/2,1/2)`. Those of the frieze groups are written as in the plane groups,
  `a x,0` where their tables print `g x,0`. An operation of space has none yet.
- `Inequality` is written, `x ≤ 1/2`, and read back, with `<=` as well (`Inequality.parse` in Python
  and npm, with the dimension); in Python and npm it can be made of its coefficients and its bound.

### Changed

- With `serde` an `Inequality` is written in its text form, `"x ≤ 1/2"`, as the other values with a
  text form are, no longer as `{"coefficients": [2, 0], "bound": 1}`; an asymmetric unit writes its
  inequalities so as well. The earlier form is not read. An inequality that its text would not give
  back, with a common factor (2x ≤ 2) or without a coordinate, is refused; no asymmetric unit has
  such.
- npm: `Inequality` is a class, no longer an interface. Its fields and its JSON form are as before,
  and a plain object of them is made one by `new Inequality(…)`; a comparison with a plain object that
  looks at the class, as `assert.deepStrictEqual` does, no longer holds.
- npm: the JSON form of an `AsymmetricUnit` has the fields `text` and `conditions`; one written by an
  earlier version is not read.
- Python: `str()` of an `Inequality` and of an `AsymmetricUnit` is their text, no longer their
  `repr()`, and the `repr()` of an `Inequality`, also within that of a unit, is the call that makes
  it, `Inequality([2, 0], 1)`.

## [0.19.0] - 2026-12-25

The computed results are those of 0.18.1; the release adds functions. Three things can need a change
of code or data: the JSON form of a tensor form that an earlier version of the npm package wrote is
not read; `Error::NotClosed` has one field more; and in TypeScript some calls of the constructors of
`SymOp` and `CartesianOp` no longer compile, among them right ones whose options may be absent. Each
is described below.

### Added

- `LatticeBasis::volume` (`volume()` in Python and npm): the volume of the cell, in the plane its
  area. With edges of length 1 it is V/(abc), by which an application can refuse cells that are too
  flat for it.
- `LatticeBasis::direct_coefficients` and `LatticeBasis::reciprocal_coefficients`
  (`directCoefficients` and `reciprocalCoefficients` in npm): the coefficients of a Cartesian vector
  in the basis and in the reciprocal basis, the ways back from `direction` and `face_normal`.
- `Coordinates::substitute` (`substitute(values)` in Python and npm): the point of coordinates such as
  `x,x+1/2` for given values of the parameters, exact or in floating point.
- `Error::NotClosed` (`NotClosedError`, the kind `'NotClosed'`) has the field `deviation`: how much
  the product that is missing distorts the cell. A tolerance just above it is the next to try;
  repeated, this leads to the group of a nearly symmetric cell. Code that names every field of the
  variant, or makes a `NotClosedError` in Python, has one more.
- `Setting::cartesian_wyckoff_position` and `Setting::cartesian_wyckoff_position_with`
  (`cartesianWyckoffPosition` in npm, with an optional tolerance in both packages): the Wyckoff
  position of a direction in Cartesian coordinates, decided by the same distance as its site symmetry
  under the Cartesian group of the setting, so that the two always agree.
- `TensorForm::component_classes` (`componentClasses` in npm) with the type `ComponentClass`: the
  components of a form in classes, those that are proportional in every allowed tensor, under a
  setting nearly always equal or opposite, and the sum that determines a class from others. This is
  what a scheme of the form or a list of its relations shows. What `serde` writes of a form has the
  field `component_classes` as well. The JSON form in npm has `componentClasses`; one written by an
  earlier version is not read.
- `Setting::polar_axes` and `Setting::nonpolar_directions` (`polarAxes` and `nonpolarDirections` in
  npm) of every point group: the axes whose two senses are not equivalent, and the directions that
  an operation reverses, as sets of the new type `SymbolicDirection`, such as `[u,2u,w]`, which tells
  whether it holds a direction and gives one for values of its letters.

### Changed

- The first call of `tensor_form` computes the classes of the components too: it takes about 12 %
  longer for a setting, and up to twice as long, 0.3 ms more, for a general tensor of rank 4 under a
  group of operations in a general frame. Later calls are as fast as before.
- The page of conventions on the site is a short overview for users. The complete text, with the
  places in print and the reasons, is `docs/process/conventions.md` in the repository and in the
  crate.
- npm: the README and the guide name the browsers the package runs in, Chrome and Edge from 96,
  Firefox from 93 and Safari from 16.4, and the guide shows how an application avoids a fault of
  Safari before 27 with several imports at once.

### Fixed

- npm: `dist/index.js`, the entry for browsers, loads in Node as well where it is imported by its
  path, as by an application that serves copies of `dist/` and `pkg/` without a bundler.
- npm: the constructors of `SymOp` and `CartesianOp` gave the result a type with a time reversal or a
  translation part that it does not have, where a type argument or the type of the variable claimed
  one, as in `const x: CartesianOp<boolean> = new CartesianOp(m)`; such a call no longer compiles.
  Options that may be absent give the kind `boolean | undefined`, and a translation part that may be
  absent a type that says so. Where TypeScript does not see that the time reversal may be absent, as in
  `new CartesianOp(m, flag ? { timeReversal: true } : {})` or, under `exactOptionalPropertyTypes`,
  with options declared `{ timeReversal?: boolean }`, the kind is stated:
  `new CartesianOp<boolean | undefined>(m, options)`, and for a `SymOp` with a translation part that of
  the translation as well, `new SymOp<boolean | undefined, Rational[]>(m, t, options)`.
  `LatticeBasis.operationsInBravaisGroup` takes a list made where it is passed, as
  `matrices.map((w) => new SymOp(w))`, which did not compile.

## [0.18.1] - 2026-12-24

The computed results and the API are those of 0.18.0, except that the Python package refuses numbers
and arrays that it read with a loss (below, "Fixed"); the documentation and the messages of some
errors change.

### Changed

- The documentation site opens with a page of the project, followed by the guide; each language has
  a reference of its own, that of Python with a page for each class and each method. The Python
  reference and its `objects.inv` for intersphinx are now under
  <https://manganite.github.io/symcrys/python/>; the old pages forward to it.
- The READMEs show what symcrys gives by figures that it computes itself; the project has a logo.
- Python: the docstrings have the sections of numpydoc (parameters, returned value, errors, related
  items, notes, examples), and every example says what it shows.
- npm: the doc comments cite no tables and pages; those of most classes and types link the
  conventions, which hold the sources.
- The message of `Error::MetricNotKept` (`MetricNotKeptError`, the kind `'MetricNotKept'`) says how
  large a tolerance a measured cell needs: six times its largest deviation from the restrictions of
  the group, in the plane four times; rhombohedral axes and very oblique cells can need more. It
  advised a tolerance above the rounding of the cell parameters, which is too small.
- The message of `Error::FormUnresolved` (`FormUnresolvedError`, the kind `'FormUnresolved'`) names
  the way out for a group tilted by a small angle against a setting, where more digits need not help:
  the form in the frame of the setting, turned.
- The message of `Error::OrderExceeded` (`OrderExceededError`, the kind `'OrderExceeded'`) says that
  a space group has at most 192 operations modulo the lattice in its conventional cell, and that in
  the basis of a supercell it can have more than the 240 accepted.
- The guide shows how the tensors of a crystal that lies tilted in the laboratory are computed: the
  form of the setting, turned (`Tensor::rotated`). In a slightly tilted frame the form of the turned
  group has large factors, so that rounded values of its independent components lose the others; the
  documentation of `TensorForm::basis` and `CartesianGroup::tensor_form` says so.
- The guide says that a symbol read as a key keeps no orientation: `31m` is the class `3m`, whose
  standard setting is `3m1`, with other tensor forms; read as a setting it keeps it.

### Fixed

- Python: an array of NumPy with masked entries (`numpy.ma.MaskedArray`) was read with the values
  that its mask hides, so that a result could rest on a value marked as missing, such as the
  multiplicity of a point with a masked coordinate; it is now a `ValueError`. A masked array without
  masked entries is read as before, and `numpy.ma.masked` as an entry has the same error in place of
  one about a sequence. Arrays of `datetime64` and `timedelta64` were read as integers in some
  units, among them nanoseconds; they are now a `TypeError` in every unit, and so is a single
  `datetime64` as an entry, which was a `ValueError`.
- Python: an array with a unit (Astropy, pint, unyt) was read without it, so that a length counted
  as a coordinate; every value with a unit is now a `TypeError`, but for a dimensionless one, such
  as the ratio of two lengths in the same unit. An integer beyond 2⁵³ in a table or series of
  another package (pandas, polars) was read rounded where NumPy makes floating-point numbers of it;
  a floating-point number that large there, whatever it was, is now an `OverflowError`.
- Documentation of the crate and the npm package, as of the Python package, among others:
  - the order in which a Cartesian group lists the elements that it generates: each new operation of
    the list followed by the products that it adds (the order itself is unchanged);
  - the factors in the basis of a tensor form, among which −1/3 was listed, which does not occur;
  - the tolerance for a measured cell or a distorted crystal, given too small for several edges and
    angles that deviate;
  - the sign of a polar axis in the orientation of an identified Cartesian group, which is not that
    of the crystal;
  - the symmetry elements of a grey group, each of which is listed twice;
  - `Error::Ambiguous`, which no symbol of the catalogue causes.
- Python: the message of `SymbolicIndices.substitute` for values of another dimension, which called
  the face "the indices".
- The menu and the search of the TypeScript reference, which were empty.

## [0.18.0] - 2026-12-23

### Changed

- The packages `symcrys` on PyPI and npm are new: they are the crate with an API in Python and in
  TypeScript, and replace the versions up to 0.17, a library of its own in TypeScript with another
  API. Code written for those does not run with this version; `pip install "symcrys<0.18"` and
  `npm install symcrys@0.17` keep them. Their source is archived at
  [symcrys-ts](https://github.com/manganite/symcrys-ts), their documentation lies at
  <https://manganite.github.io/symcrys-ts/>.

### Added

- The crate `symcrys`, the first published Rust version: crystallographic symmetry following the
  International Tables for Crystallography on one exact core, generic in the dimension.
  - The 32 crystal classes (`symcrys::crystal_classes`), the 122 magnetic point groups
    (`symcrys::magnetic_point_groups`; the 58 black-and-white ones also with a key of their own,
    `BlackWhitePointGroup`, which `MagneticPointGroup::black_white_point_group` gives back), the 10
    plane point groups and 17 plane groups (`symcrys::plane_point_groups`, `symcrys::plane_groups`),
    the 7 frieze groups (`symcrys::frieze_groups`), and the 2 point groups and 2 space groups of one
    dimension (`symcrys::line_point_groups`, `symcrys::line_groups`), each with the settings,
    operations, generators and symbols as ITC prints them, and for one dimension as Litvin's tables
    print them; each setting gives its change of coordinates from the standard setting of its group
    (`Setting::change_from_standard`), the basis from which the crate builds it, the change ITA
    prints (ITA 2016 Table 1.5.1.1). Every key writes its symbol (`symbol()`, the text of its
    `Display`), the crystal classes and the magnetic point groups also their Schoenflies and
    Shubnikov symbols (`schoenflies_symbol`, `shubnikov_symbol`). A key is read from its symbol in
    ITC and from names in common use: `pmg` for the plane group `p2mg`, `p2` for the frieze group
    `p211`.
  - Wyckoff positions, site symmetry, orbits and crystal forms of directions, faces and points,
    for point groups and groups with translations alike, a Wyckoff position with the operations of
    its site symmetry and a crystal form with those of its face symmetry
    (`CrystalForm::face_symmetry_operations`); the magnetic Wyckoff positions with their
    moments; descriptions of operations and the positions of the Hermann–Mauguin symbol along the
    symmetry directions (`Setting::symbol_positions`); symmetry elements, asymmetric units, cell
    restrictions and Wyckoff distances, per coordinate or in the metric of a lattice basis
    (`WyckoffDistanceOptions::lattice_basis`), whose cell must have the symmetry of the group
    within a tolerance; a tolerance without a basis is refused.
  - The group of a site symmetry: `SiteSymmetry` holds the operations of its site-symmetry group
    (`group`), and `SiteSymmetry::point_group` identifies it as a point group of the catalogue,
    magnetic included, with the change of basis from its standard setting
    (`Identified::change_from_standard`): the magnetic point group of a face (hkl), whose tensor
    forms are those of the surface. The largest orders of the families of point groups, which bound
    it, are public in `tolerances`.
  - The lattices, the second building block of the groups with translations beside the point groups,
    in the module `symcrys::lattices` for every dimension: the basis of a lattice
    (`LatticeBasis<N>`, also of a cell, `CellParameters::lattice_basis`, and of a setting,
    `Setting::lattice_basis`) with its metric, reciprocal basis, directions, face normals, angles
    and Bravais group, an angle between directions or faces and an angle of the parameters the
    multiple of 30° or 45° itself where it lies within a bound on its rounding error from one
    (60°, not 59.99999999999999, between (10-10) and (01-10) of `321`, 120° the angle γ of a
    hexagonal cell; in a cell whose edges lie nearly on one line or nearly in one plane, or with
    edges below about 10⁻³⁰⁹, an angle may stay as computed next to the multiple); the
    parameters of a cell and the restrictions a setting puts on them; the
    Bravais lattices of space and of the plane, each telling whether it is centred
    (`BravaisLattice::is_centred`, `PlaneBravaisLattice::is_centred`, by the centring types of
    ITA 2016 Table 2.1.1.2), with the cells of those of space and the changes between them; the
    lattice systems with their holohedries; and the axial systems of the trigonal and hexagonal
    settings (`AxialSystem`).
  - Miller and Bravais–Miller indices, cell transformations and changes of coordinates,
    exact in rationals wherever the input is. Indices are read back as they are written; an index
    0 with a sign (`[-0]`, `[1-0]`) is refused, and so, on a line, is a single index of several
    digits that begins with 0 (`[001]`, the axis of `m_001`), the text of indices of more
    dimensions.
  - Symbolic Miller indices of faces and edges (`SymbolicIndices<N>`), as ITA writes them, with
    i = −(h + k) of hexagonal axes, any other third index refused (`h,k,l,0`): each index
    (`SymbolicIndex<N>`) a linear form in the letters
    of its dimension, h, k, l in space, h, k in the plane and h on the line, with its
    coefficients and a constant. Indices and the coordinates of ITA (`Coordinates`) are read by
    one reader of linear forms, with the terms in any order (`-h+2k` as `2k-h`, `1/2-x` as
    `-x+1/2`) and a constant that is zero in every spelling, which drops out (`x+0`, `x+0.000`);
    a letter or the constant that stands twice, a coefficient that is zero and a letter of
    another dimension are refused with what is wrong. Every number is read as the value it
    denotes, and a value that does not fit its type, a written coefficient among them, is an
    overflow. A denominator of 0 is `Error::DivisionByZero` in the text of an operation, of
    coordinates and of a change of coordinates, as in that of a `Rational` (`x+1/0,y`, `(a+b)/0`); a
    written part of a `Rational` lies below 2¹²⁷ in magnitude, −2¹²⁷ included in the refusal.
  - The Cartesian frame of the point groups of every family: the operations and the generators
    of each setting as Cartesian matrices (`Setting::cartesian_operations`,
    `Setting::cartesian_generators`), its lattice basis and its Cartesian group.
  - Groups of affine and Cartesian operations given by a caller: identification, site symmetry,
    orbits, and the operations of the Bravais group of a lattice; a Cartesian group gives the
    tolerance it was made within (`CartesianGroup::tolerance`), so that it can be made again of
    its operations. The point group of operations that are those of a setting
    (`AffineGroup::point_group`, `SiteSymmetry::point_group`, `Setting::unitary_subgroup`) has the
    change of that setting from the standard setting (`Identified::change_from_standard`), so that a
    setting and the identification of its operations agree. Where the smallest cell of the standard
    setting gave another change of the same group, the result changes: unique axis c, now a′ = c,
    b′ = a, c′ = b; unique axis a and `m2m`, now `bca`; `-4m2`, now the cell C₁; `312`, `31m`,
    `-31m` and `-62m`, now the cell H₁; rhombohedral axes, now the obverse cell; in the plane `31m`,
    now the cell H₁, and `11m`, now a′ = b, b′ = −a; and the settings of the magnetic point groups
    alike (`2mm` keeps `cab`). Other operations keep the smallest cell of the standard setting.
  - The forms of property tensors of rank 0 to 4, with a time parity for the magnetic point groups,
    their rotation, which gives a tensor with exactly its intrinsic symmetry, and Voigt's notation.
  - Tolerances typed by the kind of what they compare (`Tolerance<Operations>`,
    `Tolerance<Directions>`, `Tolerance<Points>`, `Tolerance<MetricTensors>`, and
    `Tolerance<Components>` for the components of a tensor under its intrinsic symmetry), each
    validated against the bound of its kind.
  - Every enumeration without data lists its members in their order as an array, `ALL`; the keys
    of a family as the slice `CatalogueKey::ALL`.
  - Errors: one enumeration `Error` with a variant per kind of failure and the data that describe
    it; every variant names the operation the caller called (`Error::operation`), with which its
    text begins (`CrystalClass::from_str: "4/mmmm" is not …`), and `Error::with_operation` gives
    an error the name of another operation.
  - The optional feature `serde`: `Serialize` and `Deserialize` for the value types, keys and
    numbers in their text forms, every value with an invariant read through its constructor; an
    error of the crate names the deserialization (`Setting::deserialize`).

  The computed results are checked against the API pins of symcrys 0.17.0, its predecessor, as a
  regression test: of the 9006 pins 8861 hold a result that is compared, 133 the Wyckoff position of
  a face, an edge or a Cartesian direction, which the crate does not answer, and 12 an error.
  Deliberate differences are listed in `tests/pins/DEVIATIONS.md`. Rust 1.88 or later.

- A text form of an operation (`SymOp`: `Display` and `FromStr`), read back as the same operation
  in one, two and three dimensions: the coordinates of the image of a point as ITA writes a
  general position (`-x,y,-z+1/2`), and for an operation of a magnetic group after them the image
  of the magnetic moment, as ITA 2016 Table 3.6.3.2 prints it (`-x,y,-z [u,-v,w]` for 2′ along
  b). Read also with the overbars of print (`x̄, y, z̄ [u, v̄, w]`), with the terms of the
  coordinates and of the moment in any order (`1/2-x,y,-z`), and with the time reversal as a
  last entry ±1 (`-x,y,-z,-1`); a moment that is not the image of `[u,v,w]` is refused.

- Operations read from decimals, as other programs write them: in the text (`z+0.333`) and from an
  integer matrix with a translation part in floating point (`AffineOp::read`; `SymOp.read` in Python
  and TypeScript). A component of the translation part is a multiple of 1/24, exactly (0.5) or
  rounded to three decimals or more (0.333 is 1/3); any other number is refused, in floating point
  with `Error::NotWrittenTranslation` (`NotWrittenTranslationError`, the kind
  `'NotWrittenTranslation'`). The two bounds are `WRITTEN_TRANSLATION_DENOMINATOR` and
  `WRITTEN_TRANSLATION_PLACES` of `tolerances`.

- A text form of a change of coordinates (`CoordinateChange`: `Display` and `FromStr`), read back
  as the same change in one, two and three dimensions: the new basis vectors in the old ones, then
  after a semicolon the origin shift, as ITA 2016 eq. (1.5.1.8) writes (P, p)
  (`a-b,a+b,2c;0,0,1/2`), a basis vector with fractions as Vol. A1 writes it, with its content
  before it (`1/3(-a-2b+c)`, `2/3a`), exactly for every change. Read also in parentheses, with
  spaces, the minus sign and the overbars of print (`(b, a, c̄)`), without the shift for the shift
  0, with a fraction on each term (`1/2a+b`), with a number, a sign or nothing before a vector in
  parentheses and a divisor or nothing after it (`-(a+b)`, `(b+c)/2`) and with the terms in any
  order; an integer of a basis vector is read below 2²⁵⁶, a component of the shift as a fraction
  is read, or from a decimal as from floating point (`a,b;0.25,0`). A third or a sixth rounded to
  two or three decimals (0.333) is refused in a shift, in the text and in floating point, as it may
  be the decimal; in P it is the third or sixth where that lies within the tolerance. In Python
  `str()` and `CoordinateChange.parse`, in TypeScript `toString()` and `CoordinateChange.parse`.

- The lattice systems of the plane, `PlaneLatticeSystem`, the counterpart of `LatticeSystem`: the
  four systems with their Bravais lattices (`bravais_lattices`) and holohedries (`holohedry`), and
  the lattice systems of a crystal system and of a plane point group
  (`PlaneCrystalSystem::lattice_systems`, `PlanePointGroup::lattice_systems`). One computation
  gives the holohedries of every dimension, those of the crystal forms included, with the same
  results. The crystal families of the plane, `PlaneCrystalFamily`, the counterpart of
  `CrystalFamily`: the four crystal families of ITA 2016 Table 2.1.1.1, one per crystal system
  (`PlaneCrystalSystem::crystal_family`). Every crystal family of space and of the plane writes
  its symbol of that table (`CrystalFamily::symbol`, `PlaneCrystalFamily::symbol`), `a` to `c` in
  space and `m` to `h` in the plane; the line has none.

- A text form of the axial system of a trigonal or hexagonal setting (`AxialSystem`: `Display`
  and `FromStr`), `hexagonal axes` or `rhombohedral axes`, the text that the text of a setting
  writes as its qualifier (`3 2, rhombohedral axes`) and read as it reads that qualifier, in any
  case and with any white space between and around the words. In Python the value of each member
  of `AxialSystem` is its text, which `str()` writes and the class reads; in TypeScript
  `AxialSystem.format` and `AxialSystem.parse`. With the feature `serde` an axial system is written
  in this text form and read as `FromStr` reads it (`"rhombohedral axes"`).

- Text forms of the crystal systems, crystal families and lattice systems of space and of the
  plane (`CrystalSystem`, `CrystalFamily`, `LatticeSystem`, `PlaneCrystalSystem`,
  `PlaneCrystalFamily`, `PlaneLatticeSystem`: `Display` and `FromStr`). `Display` writes the first
  name that print gives, in lower case: ITA 2016 Table 2.1.1.1 (p. 143) for the crystal systems
  and families (`trigonal`, `triclinic`, `oblique`), Table 1.3.4.1 (p. 39) for the lattice systems
  of space (`rhombohedral`) and Table 1.3.3.1 (p. 29) for those of the plane (`rectangular`).
  `FromStr` reads it in any case and with white space around it, and the second name where print
  gives one: `anorthic` for the triclinic crystal system (Table 1.4.1.1, p. 45), crystal family
  and lattice system, and for the crystal families of the plane the name of the family of space
  (`monoclinic` for the oblique one). In Python the value of each member is its text, which
  `str()` writes and the class reads; in TypeScript `format` and `parse` of each. With the feature
  `serde` they are written in this text form and read as `FromStr` reads it; the texts written are
  those of before (`"trigonal"`).

- Text forms of the kinds of operations and of symmetry elements, of the senses of rotation and
  of the cells that print names by symbols (`Display` and `FromStr`), read in any case and with
  white space as above:
  - `OperationKind` and `AffineOperationKind` write the name that ITA 2016 § 1.2.1 (pp. 12–13)
    gives the type of isometry, in lower case and its words separated by a space: `identity`,
    `translation`, `rotation`, `screw rotation`, `inversion`, `rotoinversion`, `reflection`,
    `glide reflection`; they read as well the other terms of that section, `identity operation`
    and `reflection through a plane`.
  - `Sense` writes `positive` or `negative`, as ITA 2016 § 1.2.1 (p. 12) names the senses of
    rotation.
  - `SymmetryElementKind` writes a word of one of the printed names of the kind, the same in
    every dimension: `mirror`, `glide`, `rotation`, `screw`, `rotoinversion`, `inversion centre`. It
    reads as well the names of the kind that ITA 2016 Table 1.2.3.1 (p. 20) and Table 2.1.2.1
    (p. 145) print in one, two and three dimensions (`mirror plane`, `reflection line`, `mirror
    point`, `glide line`, `rotation point`, `screw axis`, `centre of symmetry`, …), without the
    adjective of a glide plane and the order of an axis.
  - `TripleHexagonalCell`, `PrimitiveTetragonalCell`, `BodyCentredTetragonalCell`,
    `HexagonalCell` and `CentredCubicCell` write `conventional`, `primitive` or the symbol that
    ITA 2016 Table 1.5.1.1 (pp. 77–79) gives the cell, in ASCII (`C1`, `F2`, `H3`, `D1`, `R1`),
    and read the symbol with its subscript as print writes it (`C₁`) as well. The other cell
    types (`RhombohedralCell`, `CentredOrthorhombicCell`, `MonoclinicCell`, `LatticeCell`) have
    no text form: print gives no symbol for all of their cells.

  In Python the value of each member is its text, which `str()` writes and the class reads; in
  TypeScript `format` and `parse` of each. With the feature `serde` they are written in this text
  form and read as `FromStr` reads it, so that their texts change: `"screw rotation"` and
  `"glide reflection"` for `"screw-rotation"` and `"glide-reflection"`, also as the kind of an
  `AffineOperationDescription`, `"inversion centre"` for `"centre"`, `"positive"` and
  `"negative"` for `"plus"` and `"minus"`, and the symbols of the cells in upper case (`"C1"` for
  `"c1"`), also inside a `LatticeCell` and a `RhombohedralCell`.

- One rule for writing and reading the names of the vocabulary (`docs/conventions.md`, "Names of the
  vocabulary"):
  - The types of crystal forms (`CrystalFormType`, `PlaneCrystalFormType`) and the intrinsic
    symmetries of tensors (`IntrinsicSymmetry`) are written with their words separated by a space,
    as every other name is: `tetragonal prism` for `tetragonal-prism`, `pair of parallel edges` for
    `pair-of-parallel-edges`, `totally symmetric` for `totally-symmetric`; a hyphen of print stays
    (`rhomb-dodecahedron`). So are the values of their members and `str()` in Python, `format` in
    TypeScript and the forms with the feature `serde`. The former text is still read.
  - Every name is read in any case, with any white space around it and with any white space or a `-`
    between its words; the types that read less until now read more: the names of tensors
    (`Polar`), `UniqueAxis` (`B`), `RhombohedralSetting` (`Obverse`), `OrthorhombicSetting`
    (`BA-C`), `CellParameter` and `CellAngle` (`Gamma`), and with a `-` the kinds of operations and
    of symmetry elements, the axial systems and the qualifier of a setting (`screw-rotation`,
    `3 2, rhombohedral-axes`).
  - A `CrystalFormType` is read by every name that ITA 2016 Table 3.2.1.3 prints for it
    (`hexahedron` and `cube` alike), as the other types read their second names, and the
    pentagon-trioctahedron also by its third name in Table 3.2.3.2, `pentagon-icositetrahedron`,
    which is only read: `names` does not list it.
  - The symbols of the Bravais lattices keep their case (`mP`, `mp`), and the `-` of an
    orthorhombic setting is a sign, for which no space stands.
  - The error of a text that is no `PlaneCrystalFormType` lists the ten names.

- The npm package `symcrys`, the crate in WebAssembly with an API in TypeScript, for browsers,
  bundlers and Node: it computes nothing of its own, and every result is the crate's.
  - Loading: in browsers, bundlers and from a CDN the module initialises itself before its import
    resolves, and in Node it is read synchronously, for `import` and `require` alike; every
    function is synchronous. Node 22.12 or later.
  - Errors: a value the crate refuses is a `SymcrysError`, a `RangeError` whose `kind` is the
    variant of the crate's error and whose `data` holds its fields, among them, for every kind,
    `operation`, the function as the caller called it, with which the message, the crate's, begins,
    followed, where the crate reads the input with another value of an option or argument of the
    package (the kind of `SymOp.parse`, the dimension of `parse(text, dimension)`, the family of
    `Setting.parse`, `Setting.fromJSON` and the readers of an identified group), by a sentence that
    names it; the types `SymcrysErrorKind`, `SymcrysErrorData` and `SymcrysErrorOf<K>` name its
    kinds, the data of each kind and the error of a kind; the reasons of a list that is no group, of
    operations that settle into no group and of operations in no conventional basis are unions told
    apart by `kind` (`GroupDefect`, `ToleranceDefect`, `ConventionalDefect`), written by the
    functions of a frozen object of their names, as every union is. A value of the wrong type is a
    `TypeError`, an instance of a class of keys that is none of its singletons included; one of the
    wrong shape or dimension a `RangeError`: a plain array of another length in the text of its
    entries, a value of the package (indices, an operation, a change, an orthogonal matrix, a
    lattice basis) of another dimension than the one it is passed with in one text for every such
    value, and a method of other dimensions in one text for every such method; a negative count or
    index, and a number counted from 1 below 1, in one text that states what it is below (`the
    number of the setting is -1, below every count and index`).
  - Numbers: integers within ±(2⁵³ − 1), any beyond refused as an overflow, never rounded; exact
    numbers as the immutable class `Rational`.
  - Options: a plain object of the options a function names, the query of `settingWith`
    included, each declared `?: T | undefined`, so that a caller under
    `exactOptionalPropertyTypes` may write one `undefined`; an option of another name, and a
    `Map`, an instance of a class or options inherited through a prototype, is a `TypeError`.
  - Lattices and cells: `LatticeBasis` with its metric, reciprocal basis, directions, face normals
    and angles; the parameters of a cell of space and of the plane; the Bravais lattices, lattice
    systems and the cells of the Bravais lattices with the changes between them, whether a Bravais
    lattice is centred (`BravaisLattice.isCentred`), and their vocabulary, the axial systems
    included (`AxialSystem`), as unions of names.
  - Indices: `Hkl`, `Uvw`, `Hkil`, `Uvtw`, symbolic Miller indices and each of their indices
    (`SymbolicIndex`, of the dimension of its coefficients, read in the dimension given), and the
    coordinates of ITA (`Coordinates`).
  - Changes of coordinates: `CoordinateChange`, exact in `Rational`s, on points, directions,
    faces and metrics, read from floating point within a tolerance.
  - Tolerances: `EPSILON` and the bounds of the crate in `tolerances`.
  - The point groups of every family without magnetic order: the keys `CrystalClass`,
    `PlanePointGroup` and `LinePointGroup`, singletons compared by `===` and made from their symbols
    by `of` and written by `symbol()`, with their symbols as unions (`CrystalClassSymbol`, …), their
    orders, systems, Laue classes, polarity, centrosymmetry, enantiomorphism and the tensor
    properties a crystal class allows; their settings (`settings()`, `standardSetting()`,
    `setting(number)`, `settingWith({ … })` with the criteria of the family) as `Setting`, with its
    symbols, operations, generators, cell restrictions, lattice basis and change of coordinates
    from the standard setting (`changeFromStandard()`, of the settings of every family), written
    and read back as its text.
  - Operations: `SymOp` of one, two and three dimensions, point and affine, with and without time
    reversal, written and read as ITA writes a general position, of the kind that the options
    `affine` and `magnetic` of `SymOp.parse` and `SymOp.identity` state (absent, a point operation
    without time reversal; a text of another kind is refused), with their products, inverses and
    images of points, directions and faces, and their change of coordinates; the descriptions of the
    operations of a setting as the data of their Seitz symbols (`OperationDescription`) and the
    positions of its symbol along the symmetry directions of a setting (`symbolPositions()`,
    `SymbolPosition`, `DirectionElements`); the operations of a list in the Bravais group of a
    lattice (`LatticeBasis.operationsInBravaisGroup`).
  - The site symmetry and the orbit of a lattice direction or a face under a point group
    (`SiteSymmetry`, `OrbitEntry`), the point group of the site identified (`Identified`), and the
    crystal forms of a point group (`CrystalForm`) and the operations of their face symmetry
    (`faceSymmetryOperations()`); the vocabulary of crystal systems and crystal families of space
    and of the plane, the symbols of the crystal families included (`CrystalFamily.symbol`), types
    of crystal form, eigensymmetries and tensor properties as unions of names, and the lattice
    systems of space and of the plane with their holohedries.
  - The groups with translations: the keys `PlaneGroup`, `FriezeGroup` and `LineGroup` with their
    symbols as unions, numbers, crystal systems, Bravais lattices, centrings and Patterson
    symmetries, and their settings, whose operations and generators are affine and whose point group
    is the setting of a point group (`pointGroup()`); the descriptions of affine operations
    (`SymOp.describe`, `AffineOperationDescription`); the Wyckoff positions of every family
    (`WyckoffPosition`), the site symmetry, the orbit and the Wyckoff position of exact points and
    of points in floating point within a tolerance, under point groups and groups with translations
    alike, with the point group of the site, and the Wyckoff distances of a point
    (`WyckoffDistance`), per coordinate or in the metric of a lattice basis (`latticeBasis`); the
    symmetry elements of every family and those that meet a box (`SymmetryElement`), and the
    asymmetric units (`AsymmetricUnit`).
  - The groups of a caller: `CartesianOp<T>`, an operation as a Cartesian matrix with its time
    reversal, `T` its type as the value given makes it, described as ITA names it;
    `CartesianGroup<T>`, of the kind of its operations, the operations of a caller closed and
    made exact within a tolerance, with its point group (a crystal class, a plane point group or
    a point group of the line) identified with its orientation (`CartesianIdentified`), the site
    symmetry and the orbit of a Cartesian direction, the point
    group of that site, and its polarity, centrosymmetry and enantiomorphism; `OrthogonalMatrix`,
    checked once; `AffineGroup`, exact operations with translations closed modulo the lattice,
    with its point group and its plane or line group identified with the change of coordinates
    from the standard setting (`AffineIdentified`, `changeFromStandard()`), the site symmetry and
    the orbit of points and the descriptions of its operations; `PointGroupMap`, the map of a group
    with translations onto its point group, which answers the questions of directions and faces; and
    the Cartesian operations and generators, the Cartesian group and the point-group map of a
    setting. A group, an orthogonal matrix and a map are made and checked once and held in the
    WebAssembly module, released by the garbage collector; their JSON forms write the data they were
    made from, a `CartesianGroup` its operations and the tolerance it was made within
    (`tolerance()`), which `fromJSON` makes it again within.
  - The magnetic point groups: the keys `MagneticPointGroup`, with its variant as `kind`, the
    constructors `white`, `grey` and `blackWhite` and the black-and-white group of a group
    (`blackWhitePointGroup()`, `undefined` for a white or a grey group), and `BlackWhitePointGroup`,
    with their symbols as unions and the union `MagneticGroupKey`; their Schoenflies and
    Shubnikov symbols, crystal classes, properties and settings, whose operations, site
    symmetries and Cartesian operations carry time reversal; the magnetic Wyckoff positions with
    the moments allowed at their coordinates (`MagneticWyckoffPosition`); the map onto the
    family group (`FamilyGroupMap`, `Setting.familyGroupMap`) and the unitary subgroup
    (`Setting.unitarySubgroup`); and the magnetic point group of Cartesian operations with time
    reversal and of a site symmetry, of a face of a magnetic crystal for instance. A method of a
    setting whose result depends on the family has an overload for a setting whose family the
    type does not tell, of the union of the results.
  - The property tensors: the specifications `TensorSpec` and `MagneticTensorSpec`, the
    vocabulary (`TensorRank`, `TensorKind`, `IntrinsicSymmetry`, `TimeParity`,
    `MagneticTensorProperty`, `VoigtFactor`) as unions of names, the forms of a tensor under the
    settings of the crystal classes and the magnetic point groups and under a Cartesian group of
    space (`TensorForm`), the properties a Cartesian group allows, and `Tensor`, checked once and
    held in the WebAssembly module, turned into the frame of an `OrthogonalMatrix` (a tensor with
    exactly its intrinsic symmetry) and written and read in Voigt's notation; the dimension of a
    tensor of rank 0, one component in every dimension, is the option `dimension`.

  Every union of the names of an enumeration has its members, in their order, as the frozen array
  `ALL` of the object of its name (`CrystalFamily.ALL`, `TensorKind.ALL`, `UniqueAxis.ALL`), so that
  `OperationKind`, `Sense`, `AffineOperationKind` and `AxialSystem` are values as well as types.
  Each value is immutable, every list of a result frozen and typed `readonly`, and each value has
  a JSON form that reads back as the value; a reader of a JSON form checks its shape and types and
  refuses what the crate never gives (a zero direction, a field that the kind of the value does
  not have or lacks, parts of different dimensions, in one text, a correspondence that does not
  name the operations of a whole group, fields of an `OperationDescription` that the crate does
  not read back from their Seitz symbol), never a value of the domain otherwise; its errors name a
  field as the form writes it and say in which part of the form a value stands
  (`AffineGroup.fromJSON: linear must be an array, not undefined; in entry 1 of operations`);
  every function has an example that runs.
  Every type that the declarations use is one the package exports or one of TypeScript.

- The Python package `symcrys`, the crate with an API in Python, for Python 3.10 and later, one
  wheel per platform, with complete type stubs: it computes nothing of its own, and every result
  is the crate's. Its boundary and first values:
  - Errors: a value the crate refuses raises the exception of the variant of the crate's error,
    `<Variant>Error`, a subclass of `SymcrysError`, itself a subclass of `ValueError`, with the
    fields of the variant as attributes, the first of them `operation`, the function as the caller
    called it, which `SymcrysError` declares, and the crate's message, which begins with it;
    `symcrys.OverflowError` is also a subclass of Python's own, which `from symcrys import *` does
    not hide. The reasons of a list that is no group, of operations that settle into no group and of
    operations in no conventional basis are classes with one immutable class per reason nested in
    them (`GroupDefect.Duplicate(0, 2)`), matched with `match` and written as the crate writes them.
    A value of the wrong type is a `TypeError`, one of the wrong shape, length or dimension a
    `ValueError`, each with a text that names the argument and the entry as the caller passed them.
    Python's own refusal of an argument that a method does not take names the class the caller
    called (`CrystalClass.setting_with() got an unexpected keyword argument`).
  - Numbers: integers are `int`, refused beyond −2⁶³ to 2⁶³ − 1 as an `OverflowError`, and so where
    floating point is taken is one that no `float` holds (`2**53 + 1`), never rounded; exact numbers
    are `fractions.Fraction`, refused where a part reaches 2⁶³ in magnitude; matrices and vectors
    are NumPy arrays that are not writeable, of `int64`, `float64` or `object` holding `Fraction`s
    (`IntArray`, `FloatArray`, `FractionArray`), read from any object that NumPy reads as an array
    (a series of pandas included) or nested sequences of the right shape (`IntArrayLike`,
    `FloatArrayLike`, `FractionArrayLike`), exact or in floating point by the types of their
    entries, NumPy's scalars of every precision included.
  - Keys: `CrystalClass`, `MagneticPointGroup`, `BlackWhitePointGroup`, `PlanePointGroup`,
    `PlaneGroup`, `FriezeGroup`, `LinePointGroup` and `LineGroup` in the modules of their families,
    each an `enum.Enum` whose values are the symbols the crate writes, typed by the union of the
    symbols (`CrystalClassSymbol`, …), made from any text the crate reads (`CrystalClass("4/m 2/m
    2/m")`), written by `str()` and ordered by `<`, `<=`, `>` and `>=` as the crate orders them.
    A member whose symbol begins with a digit writes the digit as a word (`CrystalClass.Two22`,
    `MagneticPointGroup.Three21P`).
  - Changes of coordinates: `CoordinateChange`, exact in `Fraction`s, on points, exact or in
    floating point, and metrics, read from floating point within a tolerance, the keyword
    argument `tolerance`; pickled and copied as its fields.
  - Tolerances: `EPSILON` and the bounds of the crate in `symcrys.tolerances`.
  - The point groups without time reversal of every dimension: the crystal classes, the plane point
    groups and the point groups of the line with their symbols, orders, crystal systems, lattice
    systems, Laue classes, polarity, centrosymmetry, enantiomorphism and the tensor properties they
    allow (`TensorProperty`); their settings (`settings()`, `standard_setting()`, `setting(number)`
    and `setting_with(symbol=…, axes=…, unique_axis=…)`, the criteria of each family as keyword
    arguments) as `Setting`, one class generic over its key (`Setting[CrystalClass]`), made of the
    class of its family and the crate's text (`Setting(CrystalClass, "-3 2/m")`); its operations and
    generators, its change of coordinates from the standard setting (`change_from_standard()`, of
    the settings of every family), its symbols, the descriptions of its operations, the positions of
    its symbol along the symmetry directions, the site symmetry and the orbit of a direction or a
    face, the point group that a site symmetry is, and its crystal forms with the operations of
    their face symmetry (`CrystalForm.face_symmetry_operations`); the crystal families with their
    symbols (`CrystalFamily.symbol`, `PlaneCrystalFamily.symbol`). A result is immutable: copied, it
    is itself; a value with a constructor is pickled and copied as it is made again.
  - The groups with translations: the plane, frieze and line groups with their numbers, crystal
    systems, Patterson symmetries, the Bravais lattices and centring translations of the plane
    groups (`PlaneBravaisLattice` in `symcrys.lattices`), and their settings (`AffineGroupKey`);
    the operations and generators of a setting as affine operations, the descriptions of its
    operations (`AffineOperationDescription`, also of one operation, `SymOp.describe`), its point
    group as a setting of a point group, its symmetry elements (`SymmetryElement`, also within a
    box, `symmetry_elements_in`) and its asymmetric unit (`AsymmetricUnit`, with its
    `Inequality`s and `Facet`s). The Wyckoff positions of every family without time reversal
    (`WyckoffPosition`, written as `Coordinates`), the position, the site symmetry and the orbit
    of a point, exact for `int` and `Fraction` entries and in floating point within the keyword
    argument `tolerance` for `float` entries (`Point`, `Site`), and the distances of a point to
    the positions (`WyckoffDistance`), exact, or in floating point per coordinate or in the metric
    of a lattice basis (the keyword argument `lattice_basis`).
  - Operations: `SymOp`, one class generic over its time reversal and its translation part, made
    of its parts or read from the crate's text with the kind its options state
    (`SymOp.parse("x,-y,-1", magnetic=True)`); a text of another kind is refused with the options
    under which the crate reads it. `PointOp` and `AffineOp` name the kinds.
  - Indices: `Uvw` and `Hkl`, made of their indices or of a text with its dimension, ordered within
    a dimension, reduced, and the zone axis of two faces; `Hkil` and `Uvtw`, the four indices of
    hexagonal axes, made of their indices or of a text, to and from the three; `SymbolicIndex` and
    `SymbolicIndices`, the indices of a crystal form; a text read in another dimension is refused
    with the dimensions in which the crate reads it. A change of coordinates gives the
    coefficients of a direction and of a face in the new basis (`direction`, `face`), of a `Uvw`
    or an `Hkl` or of a vector, exact or in floating point (`DirectVector`, `ReciprocalVector`).
  - Lattices, in `symcrys.lattices`: `LatticeBasis`, the basis of a lattice of any dimension,
    with its metric, its reciprocal basis, the Cartesian vectors of directions and of the normals
    of faces and their angles, and the operations of a list in its Bravais group; the parameters
    of a cell (`CellParameters`, `PlaneCellParameters`, `CellAngles`), made of their fields, with
    their lattice bases; the restrictions a setting of a point group puts on them
    (`Setting.cell_restrictions`, `CellRestrictions`, of `CellParameter`s and `CellAngle`s) and
    its lattice basis (`Setting.lattice_basis`); the Bravais lattices of space (`BravaisLattice`,
    with `is_centred`) and those of each lattice system; and the cells of the Bravais lattices of
    space and the changes between them (`LatticeCell`, `CentredOrthorhombicCell` and
    `RhombohedralCell`, each a class with one class per variant, `MonoclinicCell`, and the
    enumerations that name the cells, `CellChoice` also made of its number), each enumeration with
    a default giving it by `default()`.
  - Groups of a caller: `CartesianOp`, an orthogonal matrix with or without time reversal
    (`time_reversal`), described as ITA names it (`describe`, `CartesianOperationDescription`);
    `CartesianGroup`, one class generic over the time reversal of its operations, the operations of
    a caller closed within the keyword argument `tolerance` and made exact once when it is made,
    with its deviations, the tolerance it was made within (`tolerance()`), the descriptions of its
    operations, its polarity, centrosymmetry and enantiomorphism, the site symmetry and the orbit of
    a Cartesian direction, and its point group (`CartesianIdentified`, with the orientation that
    turns the standard setting onto the operations); `AffineGroup`, the affine operations of a
    caller closed modulo the lattice, with the descriptions of its elements, its point group
    (`Identified`), its plane or line group (`AffineIdentified`, with the change of coordinates from
    the standard setting, `change_from_standard()`), and the site symmetry and the orbit of a point,
    exact or in floating point; and `PointGroupMap`, the map of a group with translations onto its
    point group, of a group of a caller or of a setting (`Setting.point_group_map`), with the site
    symmetry and the orbit of a direction or a face. A setting of a point group gives its
    operations, its generators and its group in the Cartesian frame (`Setting.cartesian_operations`,
    `cartesian_generators`, `cartesian_group`), and the site symmetry of a Cartesian direction its
    point group. A group of a caller and a Cartesian operation are pickled as their constructors
    make them, a `CartesianGroup` within its tolerance. A group with time reversal of space is
    identified as a magnetic point group; on the line and in the plane, where the crate has no
    magnetic point groups, it is refused.
  - The magnetic point groups, in `symcrys.magnetic_point_groups`: `MagneticPointGroup` with its
    variant (`kind`) and its constructors `white`, `grey` and `black_white`, the inverse of
    `black_white_point_group`, its symbols, crystal class, properties and settings
    (`setting_with(symbol=…, axes=…, unique_axis=…)`), and `BlackWhitePointGroup` with its symbol
    and crystal class; the union of the keys of the magnetic groups, `MagneticGroupKey`, at the
    root of the package. A setting of a magnetic point group
    (`Setting(MagneticPointGroup, "4'/m")`) gives its operations and generators with their time
    reversal, the descriptions of its operations, the positions of its symbol, the site symmetry
    and the orbit of a direction, a face or a point and the magnetic point group of a site
    symmetry, its Wyckoff positions with the magnetic moment at each coordinate
    (`MagneticWyckoffPosition`), its symmetry elements, its Cartesian frame, the map onto its
    family group (`family_group_map`, `FamilyGroupMap`) and its unitary subgroup
    (`unitary_subgroup`).
  - Tensors: the specification of a property tensor (`TensorSpec`, of `TensorRank`, `TensorKind`
    and `IntrinsicSymmetry`; `MagneticTensorSpec` with its `TimeParity`), the specification of each
    property (`TensorProperty.spec`, `MagneticTensorProperty.spec`), the form of a tensor under a
    crystal class or a magnetic point group in a setting and under a `CartesianGroup` of space
    (`tensor_form`, `TensorForm`) with the properties it allows (`allows_property`,
    `allowed_properties`), and `Tensor`, checked against its intrinsic symmetry within the keyword
    argument `tolerance`, turned into another frame by an `OrthogonalMatrix` (`rotated`, a tensor
    with exactly its intrinsic symmetry) and of space written in and read from Voigt's notation
    with its factors (`to_voigt`, `read_voigt`, `VoigtFactor`). A tensor, an orthogonal matrix and
    a specification are pickled as their constructors make them.
  - Vocabulary: `CrystalSystem`, `CrystalFamily`, the types of crystal forms of each dimension
    with their names, faces or edges and eigensymmetries (`Eigensymmetry`, a class with one class
    per variant), `HhlCondition`, the systems of the plane, and in `symcrys.lattices` the axial
    systems, the unique axes and the lattice systems with their holohedries; each an `enum.Enum`
    whose members are named as the crate's variants, written, read and ordered as the crate does
    where it does.

[Unreleased]: https://github.com/manganite/symcrys/compare/v0.20.1...HEAD
[0.20.1]: https://github.com/manganite/symcrys/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/manganite/symcrys/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/manganite/symcrys/compare/v0.18.1...v0.19.0
[0.18.1]: https://github.com/manganite/symcrys/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/manganite/symcrys/releases/tag/v0.18.0

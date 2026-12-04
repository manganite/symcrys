# Deviations from symcrys

The deliberate differences in behaviour from symcrys, at the version recorded in
[`SOURCE.md`](SOURCE.md): an input for which the crate and symcrys give a different answer or a
different refusal, or a result of another shape where the tests compare it with the pins of
symcrys. Each entry says what the crate does and what symcrys does, and ends with the tests that
show it. The tests that replay the pins of symcrys (`crates/symcrys-next/tests/api_pins.rs` and
`crates/symcrys-next/tests/common/compat/`) cite an entry by its first words, which change only
together with them.

## The current crate

- `orbit` and `orbit_with` (crystallographic and magnetic) take any component of `i64` and return
  `ArithmeticOverflow` where a component of an image falls outside the signed 64-bit range;
  symcrys refuses a component above ⌊(2⁵³ − 1)/3⌋ (about 3·10¹⁵). Covered by
  `tests/checked_arithmetic.rs`.

- `linalg::inverse` returns `ArithmeticOverflow` for a nonsingular matrix whose inverse has an
  entry outside the finite `f64` range; the `inverse` symcrys uses internally gives that entry as
  infinite. Covered by `tests/checked_arithmetic.rs`.

- `linalg::matrices_equal` returns false where either matrix has an entry that is not finite,
  also where both have the same infinity; the `matricesEqual` symcrys uses internally returns true
  for an entry `NaN`. Covered by `tests/checked_arithmetic.rs`.

## The new implementation (`crates/symcrys-next`)

### Numbers and lattices

- The cosines and sines of the angles of a cell at the multiples of 30° and 45° are the correctly
  rounded values (cos 30° = 0.8660254037844386 = √3/2, sin 30° = 0.5, sin 45° =
  0.7071067811865476); symcrys takes 0, ±1/2 and ±1 from a table, computes the other cosines from
  the radians (`Math.cos`, cos 30° = 0.8660254037844387) and every sine as √(1 − cos²)
  (sin 30° = 0.4999999999999999, sin 45° = 0.7071067811865475). Covered by
  `crates/symcrys-next/src/math/trig.rs`.

- The simplest fraction within a tolerance is decided exactly on the binary values of the number
  and the tolerance; symcrys computes the ends of the interval in floating point, so that the two
  can differ for a fraction at an end (an entry 0.4877 of P at the tolerance 0.0123: 1/2 here,
  refused by symcrys; 0.7363 at 0.0137: refused here, 3/4 in symcrys). The crate reads an entry of
  P, a shift or a translation of any magnitude below 2⁶³; symcrys refuses one of 2²⁴ and more. The
  largest denominator of an entry of P, the largest q with q · q · tolerance · q ≤ 1 + 4ε, is
  found without `cbrt` and reaches 2⁶²; symcrys caps it at 2⁵³ − 1 and refuses, at a tolerance
  below the spacing of the doubles near an entry, every entry that is no fraction written to
  rounding (0.1234 at 10⁻³⁰⁰), where the crate takes its binary value. Covered by
  `crates/symcrys-next/src/math/fraction.rs` and `crates/symcrys-next/src/lattice/change.rs`.

- Symbolic Miller indices (`SymbolicIndices`) are computed exactly over the range of `i64` below
  2⁶³ in magnitude, with intermediate values in `i128`; symcrys computes in safe integers and
  refuses a value or an intermediate one of 2⁵³ or more in magnitude. A factor too large for the
  range is an overflow. Covered by `crates/symcrys-next/src/lattice/indices.rs`.

- `reduce_indices`, `plane_to_four_indices`, `plane_from_four_indices`,
  `direction_to_four_indices`, `direction_from_four_indices` and `zone_axis` compute exactly with
  intermediate values in `i128` and take any index but `i64::MIN`, which only `reduce_indices`
  takes, where a common divisor brings it into the range; symcrys refuses an index or a value on
  the way of 2⁵³ or more in magnitude (`zoneAxis([2³⁰, 1, 0], [0, 2³⁰, 1])`, which is
  [1, −2³⁰, 2⁶⁰] here). A
  result that does not fit is `Error::Overflow`. Covered by
  `crates/symcrys-next/src/lattice/indices.rs`.

- `cell_transformation` gives P exactly, as rationals, where symcrys gives the nearest
  floating-point numbers. A cell is a `LatticeCell` of one Bravais lattice, so that a combination
  of fields that symcrys refuses when it is called cannot be written; cells of two different
  lattices are `Error::InvalidInput`, where symcrys names one Bravais lattice for both cells.
  Covered by `crates/symcrys-next/tests/cells_reference.rs`,
  `crates/symcrys-next/tests/cells_audit.rs` and `crates/symcrys-next/src/lattice/cells.rs`.

- `CellAngles::is_cell_with_volume_ratio` refuses a least volume ratio outside [0, 1]
  (`Error::InvalidInput`) before it checks that the angles lie between 0° and 180°; symcrys's
  `isValidCell` returns `false` for angles out of range before it checks the ratio (α = 180° with
  `minVolumeRatio: 1.5`). Both refuse an angle that is not finite first. Covered by
  `crates/symcrys-next/src/lattice/cell.rs`.

- A change of coordinates (`CoordinateChange`) keeps P and Q exact and changes exact points,
  directions and Miller indices exactly; an exact point is refused where the origin shift is in
  floating point. Read from floating point (`CoordinateChange::from_f64`), an exact shift whose
  inverse shift does not fit (6·10¹⁸ with P = diag(1/2, 1, 1)) is kept in floating point. The
  metric is Pᵀ(GP), its lower triangle that of the upper one for a G symmetric bit for bit, where
  symcrys computes (PᵀG)P, so that an entry can differ in its last bit and symcrys's G′ need not
  be symmetric. Every floating-point quantity is computed without overflow or underflow on the
  way: one whose plain computation overflows on the way is given, where symcrys refuses it, and a
  non-zero one that rounds to zero is `Error::OutOfRange`, where symcrys gives zero. Covered by
  `crates/symcrys-next/src/lattice/change.rs`.

- An operation (`SymOp`) has an integer matrix W and, for an `AffineOp`, a rational translation
  w, where symcrys reads both from floating point (W within the tolerance of integers, w as a
  fraction written to rounding or else as given) and refuses a translation of 2²⁴ or more in
  magnitude. It changes
  with the coordinate system exactly (`SymOp::transformed`): W′ an integer matrix, w′ rational; it
  is refused where the origin shift is in floating point, where symcrys computes w′ in floating
  point for a shift or a translation that is no fraction. A translation whose exact value is no
  `Rational` (10⁻³⁰, which symcrys reads as 0) cannot be passed. Covered by
  `crates/symcrys-next/src/op.rs`, `crates/symcrys-next/src/math/fraction.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

### Point groups

- A Schoenflies symbol names a point group and no setting: `"D3".parse::<CrystalClass>()` is the
  class 32, and `"D3".parse::<Setting<CrystalClass>>()` is refused (`Error::Parse`), as symcrys
  refuses it in the option `setting`; symcrys's `findPointGroup("D3")` gives the group with its
  default setting, which here is `default_setting()` of the class read. Covered by
  `crates/symcrys-next/tests/point_reading_reference.rs`.

- The setting a symbol names (`setting_named`, `setting_named_with_axes`,
  `setting_named_with_unique_axis`) reads the symbol as reading the group does: a Shubnikov symbol
  that reads as another group in Hermann–Mauguin is refused, for `-6` on both surfaces in each
  spelling with the overbar after the digit (`6̅`, `6̄`, `6¯`, which is `-3` in Shubnikov's
  notation), as symcrys's `findPointGroup` refuses it, where symcrys's choice of a setting by
  `{ setting: '6̅' }` accepts it. Covered by `crates/symcrys-next/src/catalogue/point/tests.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

- Site symmetry, orbits and Wyckoff positions of a lattice direction `Uvw` or a face `Hkl` take any
  component but `i64::MIN`; symcrys refuses a component above ⌊(2⁵³ − 1)/3⌋ (about 3·10¹⁵). An
  orbit whose image does not fit is `Error::Overflow`; a site symmetry and a Wyckoff position are
  decided without the images and so have an answer also there. Covered by
  `crates/symcrys-next/src/analysis/orbits/tests.rs` and `crates/symcrys-next/tests/api_pins.rs`.

- The eigensymmetry of a kind of crystal form is an `Eigensymmetry`: the crystal class it is, or
  `Cone` (∞m) and `Cylinder` (∞/mm); symcrys gives the text ITA prints, in its orientation
  (`-62m`), and the crate writes the key of the class (`-6m2`). The names of a kind are a list of
  names in lower case (`["sphenoid", "dome", "dihedron"]`), where symcrys gives the printed text
  (`Sphenoid, dome, or dihedron`). The kind of a form is decided exactly, in an integer metric of
  its crystal family, where symcrys compares unit normals in floating point; the kinds are the
  same. Covered by `crates/symcrys-next/tests/crystal_forms_pins.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

- `residual_operations_of` gives the indices of the kept operations, of the point groups of space
  and of the plane; symcrys gives them with the kept records, for the plane the records of a plane
  group as they are passed. A matrix that is no operation of a lattice cannot be passed: W is an
  integer matrix, and `PointOp::new` refuses det W ≠ ±1 (`Error::NotUnimodular`); symcrys reads W
  within 10⁻⁹ of integers as those integers and refuses any other in `residualOperationsOf`. Every
  operation is decided exactly, where symcrys decides from a rounded measure and only near the
  tolerance exactly; the answers are the same. Covered by
  `crates/symcrys-next/tests/residual_pins.rs`, `crates/symcrys-next/src/op.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

- `holohedry` and `latticeBasis` take typed inputs: `LatticeSystem::holohedry` takes a lattice
  system, so a crystal system (`holohedry('trigonal')`), which symcrys refuses with a message that
  names the lattice systems, cannot be written; `lattice_basis` is asked of a setting, so a crystal
  family where a point group is asked for (`latticeBasis('hexagonal')`), which symcrys refuses with
  a message that names the holohedry `6/mmm`, cannot be written. `crystalFamily` and
  `latticeSystems` are `CrystalSystem::family` and `lattice_systems` of a class or magnetic point
  group. Covered by `crates/symcrys-next/src/catalogue/point.rs` and
  `crates/symcrys-next/src/cartesian/frame.rs` (`compile_fail`), and by
  `crates/symcrys-next/tests/lattice_systems_reference.rs` for the values.

- A Cartesian direction on a setting of a point group (`{ cartesian }` on a key in symcrys) is
  `site_symmetry_with`, `orbit_with` and, for the crystal classes, `wyckoff_position_with` of the
  setting, with a `Tolerance<Directions>`. symcrys refuses `orbit(key, { cartesian })` and asks for
  `orbitOf` with the operations of the key; the crate gives the orbit, as `orbitOf` of those
  operations gives it. Covered by `crates/symcrys-next/tests/cartesian_directions_audit.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

### A caller's Cartesian groups

- A caller's Cartesian operations are a `CartesianGroup`, checked, closed and made exact once,
  where symcrys repeats this in each of `pointGroupOf`, `isCentrosymmetricOf`,
  `isEnantiomorphicOf`, `siteSymmetryOf` and `orbitOf`.
  - **Bound.** Its closure is bounded by 240 elements (the icosahedral group with time reversal),
    where symcrys refuses more than 200. The group is made exact also beyond 96 elements, where
    `pointGroupOf` of symcrys answers `undefined` without trying, so that such a list that does
    not settle is refused here.
  - **Identification.** Besides key and setting it gives the orientation R that turns the default
    setting onto the caller's frame, and the correspondence of the caller's operations to those
    of the default setting; symcrys gives key and setting only.
  - **Refusals.** They are typed (`Error::NotOrthogonal`, `Error::OrderExceeded`,
    `Error::NoGroupWithin`, `Error::NotCrystallographic`, `Error::ToleranceBelowDeviation`),
    where symcrys throws a `RangeError`.
  - **Descriptions.** A list is described as a group only where it closes into one
    (`CartesianGroup::describe_operations`); a list that generates an infinite group, which
    `describeOperationsOf` describes, is described operation by operation
    (`CartesianOp::describe`).
  - **Indices.** The site symmetry and orbit of a Cartesian direction
    (`CartesianGroup::site_symmetry`, `orbit`) index the elements of the group made exact: where
    the caller's list is the whole group, each operation once, it keeps its order and these are
    the caller's indices, as in `siteSymmetryOf` and `orbitOf`; a list of generators or one that
    repeats an operation is answered too, where symcrys requires the whole group. The empty list
    is the group of the identity: its site symmetry is `[0]`, and its orbit one element with the
    operations `[0]`, where symcrys gives `[]` for both.
  - **Tolerances.** The group is built with a tolerance for operations and asked with one for
    directions; symcrys takes the first from the second, capped at 0.1, so that a tolerance from
    0.1 to below 1, which `siteSymmetryOf` and `orbitOf` of symcrys take, is refused for the
    group. An element perpendicular to the direction is no candidate, where `orbitOf` of symcrys
    at a tolerance near 1 can give a direction of `NaN`. The first element of an orbit carries the
    site symmetry, where `orbitOf` of symcrys normalises the direction twice and, where two
    elements of equal order are equally near, can give another set at a large tolerance (`-43m`,
    (−0.875, −0.5, −0.125), 0.3: [0, 16], its site symmetry [0, 12]).

  Covered by `crates/symcrys-next/src/cartesian/tests.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

- The forms and properties of a caller's operations are methods of the group the operations make
  (`CartesianGroup::tensor_form`, `allows_property`, `allowed_properties`), in place of
  `tensorFormOf`, `allowsPropertyOf` and `allowedPropertiesOf`, which check the list on each call
  and keep the groups made exact, with their forms, of the last 64 lists. The group keeps each form
  it computes, and a clone starts without them. Projections that give another number of
  independent components than the invariant tensors have dimensions at every pivot threshold are
  `Error::FormUnresolved`, where symcrys throws an internal `Error`. The forms and properties come
  from the one group made exact that site symmetry and identification use: where the list is the
  whole group, the list made exact index for index. symcrys makes the closure exact for
  `tensorFormOf` (from the exact identity, the later operations replaced by products). For a
  complete list with rounding errors the two differ by about the rounding, so a form differs by
  that much, and where a component of the form is of that size its free parameters can differ; a
  list of generators gives the same form. Covered by `crates/symcrys-next/src/tensor/tests.rs`.

### Tensors

- A tensor specification is typed and checked at construction, so that the names of other
  conventions that symcrys refuses with a message naming the name it takes (`parity`, `'i'`/`'c'`,
  `'ij'`, `'voigt'`) cannot be written, and are `Error::Parse` where they are read from text. The
  crystal classes take a `TensorSpec` without time parity and a `TensorProperty` of the four
  time-even properties; the magnetic point groups a `MagneticTensorSpec` and a
  `MagneticTensorProperty` of all eight. A time-odd tensor of a crystal class, which symcrys
  refuses at run time, cannot be written. Covered by `crates/symcrys-next/src/tensor/tests.rs` and
  `crates/symcrys-next/src/notation/tensor.rs`.

- A tensor is a value checked once (`Tensor::new`): 3ⁿ finite components with the index symmetry
  of its specification, within the tolerance for index symmetries. symcrys checks the index
  symmetry in `toVoigt` and `fromVoigt` only, so `rotateTensor` of a tensor without the symmetry
  of its specification, which symcrys answers, is refused here (`Error::NotIndexSymmetric`). Each
  component is compared with every component the index symmetry relates it to, where symcrys
  compares it with its partner under each generating permutation only; deviations below the
  tolerance along several swaps, which symcrys accepts in `toVoigt` and `fromVoigt`, are refused
  here. The rotation is an `OrthogonalMatrix` checked once, in place of the check in every call;
  `rotateTensors` has no counterpart, a caller rotates each tensor with one checked matrix. A
  Voigt array is `Voigt`, one variant per shape. `to_voigt` and `from_voigt` always take the
  factors; the piezomagnetic factor `[2]`, which symcrys supplies when none is given, is
  `MagneticTensorProperty::Piezomagnetic.voigt_factors()`. Covered by
  `crates/symcrys-next/src/tensor/value/tests.rs` and `crates/symcrys-next/tests/api_pins.rs`.

- A rotated tensor whose components a double holds is given even where a sum on the way exceeds
  `f64::MAX`, which symcrys refuses. A component of a rotated tensor or of `Tensor::from_voigt`
  that is not zero and underflows to zero is refused (`Error::OutOfRange`), where symcrys gives
  zero. Covered by `crates/symcrys-next/src/tensor/value/tests.rs` and
  `crates/symcrys-next/src/tensor/voigt/tests.rs`.

- `TENSOR_PROPERTIES` of symcrys gives each property with its specification and a description in
  words; the crate gives the specification (`TensorProperty::spec`, `MagneticTensorProperty::spec`)
  and holds no description, which is presentation and stays in the applications (GUIDE.md §1).
  Covered by `crates/symcrys-next/tests/api_pins.rs`.

### Plane groups and plane point groups

- The plane groups and the plane point groups are the keys `PlaneGroup` and `PlanePointGroup`, so
  that a key of the other kind cannot be passed where symcrys takes either. The operations are
  exact: `AffineOp<2>` with rational translations for a plane group, `PointOp<2>` without a
  translation for a plane point group, where symcrys gives numbers and the translation zero. What
  `planeGroup` and `pointGroup` give is typed: a `PlaneCrystalSystem`, a `PlaneBravaisLattice`,
  the point group with its setting as one `Setting<PlanePointGroup>`, the Patterson symmetry as a
  `PlaneGroup`, the centring translations as exact vectors. `findPlaneGroup` and `findPointGroup`
  are `FromStr` of the keys and of their settings, `Error::Parse` where symcrys gives `undefined`.
  A setting chosen by its symbol is read together with its group
  (`"31m".parse::<Setting<PlanePointGroup>>()`), where symcrys takes the symbol as the option
  `setting` of a key. Covered by `crates/symcrys-next/tests/api_pins.rs` and
  `crates/symcrys-next/tests/plane_catalogue_pins.rs`.

- The setting of a plane group named by a symbol is read as the group is read, so that the short
  symbols of International Tables (1952) name it too (`"pmg".parse::<Setting<PlaneGroup>>()` is
  the setting of `p2mg`); symcrys takes as the option `setting` of a plane group only its key and
  its full symbol and refuses `{ setting: 'pmg' }` for `p2mg`. Covered by
  `crates/symcrys-next/tests/api_pins.rs`.

- `describeOperations` of the plane is `describe_operations` of a setting. For a plane group it
  gives an `AffineOperationDescription<2>`: the kind as an `AffineOperationKind`, the data of the
  Seitz symbol of the linear part as an `OperationDescription<2>` (`linear`), and the translation,
  the location and the glide vector exactly, as rationals, where symcrys gives numbers. The
  location is a coordinate doublet as ITA prints it after the symbol (`1/4,y`, `x+1/2,-x`,
  `1/4,1/4`), whose constant is symcrys's `point` and whose column is its `direction`
  (`AffineOperationDescription::line_direction`); the axis of a reflection is a `Uvw<2>`, where
  symcrys gives the record `{ lattice }`. A plane point group is described as the point groups of
  space are, by an `OperationDescription<2>` per operation (kind, n, sense and the normal of a
  mirror line); symcrys gives besides the `point` 0,0 and the `direction` of a mirror line, which
  are the location in the plane group of the same operations without translations. Covered by
  `crates/symcrys-next/tests/api_pins.rs` and
  `crates/symcrys-next/tests/plane_descriptions_pins.rs`.

- `asymmetricUnit` is `asymmetric_unit` of a setting of a plane group, an `AsymmetricUnit<2>`: the
  inequalities as `Inequality<2>` (coefficients and bound), the vertices exactly, as rationals,
  where symcrys gives triples and numbers; the edges are the same indices. Covered by
  `crates/symcrys-next/tests/api_pins.rs` and `crates/symcrys-next/tests/plane_cell_pins.rs`.

- `cellRestrictions` is `cell_restrictions` of a `PlaneCrystalSystem`, so that no other system can
  be passed, where symcrys throws a `RangeError`. The parameters are `CellParameter`s and the
  angles `CellAngle`s, written as ITA's symbols (`a`, `γ`) and read also by the names symcrys
  gives (`gamma`); the fixed angles are a list of pairs `(CellAngle::Gamma, 120.0)` and the
  non-acute angles `non_acute`, where symcrys gives strings, the record `{ gamma: 120 }` and
  `nonAcute`. Covered by `crates/symcrys-next/src/lattice/restrictions.rs` and
  `crates/symcrys-next/tests/api_pins.rs`.

- `siteSymmetry`, `orbit` and `wyckoffPosition` of a plane group with a `{ point }`, and
  `wyckoffPositions` of a plane group, are `site_symmetry`, `orbit`, `wyckoff_position` and
  `wyckoff_positions` of its setting. Each of the first three takes a point of either of two kinds.
  - **Exact point.** A `Vector<Rational, 2>` is decided exactly, without a tolerance, and its orbit
    is exact.
  - **Floating-point point.** A `Vector<f64, 2>` is read by symcrys's rule, within the tolerance
    `EPSILON` or, through `site_symmetry_with`, `orbit_with` and `wyckoff_position_with`, a
    `Tolerance<Points>`. Every decision is exact for the numbers given (the point is its binary
    fraction, the elements and their distances are exact), where symcrys measures in doubles, so
    that a key and a caller's list of its operations give the same answer. The two differ only
    where a distance lies within rounding of the tolerance: one pinned point, `p4gm` at
    0.50008,0.00006 with the tolerance 10⁻⁵, lies 10⁻⁵ minus about 10⁻¹⁷ from the mirror line
    x,x+1/2, so on it, in the position c, where symcrys gives the general position d.
  - **Ties.** Of candidates equally near, fixed by equally many operations, the one whose point
    the given one is set onto is least, by x, then by y, where symcrys takes the first in its
    order of positions or operations; no pin lies on such a tie.
  - **Coordinates of any size.** A coordinate of any finite size is taken modulo the lattice,
    exactly, where symcrys refuses one beyond 10⁶. From 2⁵² on a double is an integer, so that
    such a coordinate is 0 modulo the lattice.
  - **Translations.** The site symmetry is an `AffineSiteSymmetry`. Besides the indices of its
    operations it gives, per operation, the lattice translation t with W·x + w + t = x, which
    symcrys keeps internal.
  - **Typed results.** An entry of an orbit is an `OrbitEntry` whose `image` is the point. A
    Wyckoff position is an `AffineWyckoffPosition<2>`, its coordinates `Coordinates<2>`, where
    symcrys gives strings. `originSiteSymmetry` of `planeGroup` is `origin_site_symmetry` of the
    key.

  Covered by `crates/symcrys-next/tests/api_pins.rs`,
  `crates/symcrys-next/tests/plane_points_pins.rs`,
  `crates/symcrys-next/tests/plane_points_properties.rs`,
  `crates/symcrys-next/tests/plane_catalogue_pins.rs` and
  `crates/symcrys-next/src/analysis/orbits/plane/tests.rs`.

- `siteSymmetry`, `orbit` and `wyckoffPosition` of a plane point group with a `{ uv }` or `{ hk }`,
  and `wyckoffPositions` and `crystalForms` of a plane point group, are `site_symmetry`, `orbit`,
  `wyckoff_position`, `wyckoff_positions` and `crystal_forms` of its setting.
  - **Input.** The direction is a `Uvw<2>` and the edge an `Hkl<2>`, where symcrys tells them
    apart by the field `uv` or `hk`. Any component but `i64::MIN` is taken, where symcrys takes
    components of at most ⌊(2⁵³ − 1)/2⌋ = 2⁵² − 1 in magnitude. An orbit whose image does not fit
    is `Error::Overflow`; the site symmetry and the position are decided without the images and
    so have an answer also there.
  - **Typed results.** A position is a `WyckoffPosition<2>`, with `Coordinates<2>` and
    `SymbolicIndices<2>` where symcrys gives strings; a form is a `CrystalForm<2>`, whose kind is a
    `PlaneCrystalFormType`, written as symcrys's key (`pair-of-parallel-edges`). The names of a
    kind are a list in lower case (`["pair of parallel edges"]`), where symcrys gives the printed
    name (`Pair of parallel edges`); `CRYSTAL_FORM_TYPES` is `PlaneCrystalFormType::ALL`.

  Covered by `crates/symcrys-next/tests/api_pins.rs`,
  `crates/symcrys-next/tests/plane_point_forms_properties.rs` and
  `crates/symcrys-next/src/analysis/orbits/tests.rs`.

- A caller's operations of the plane are an `AffineGroup<2>`, closed once modulo ℤ², where symcrys
  checks the list in each of `siteSymmetryOf`, `orbitOf`, `pointGroupOf` and `planeGroupOf`.
  - **Exact input.** The operations are `AffineOp<2>`: integer matrices with rational
    translations, read exactly. symcrys reads numbers, each entry of W as an integer and each
    translation as a fraction of denominator at most 12 within `EPSILON` (in `siteSymmetryOf` and
    `orbitOf`) or the tolerance of the call, refuses a translation within that tolerance of two
    such fractions (0.5 at 0.05, near 5/11 and 6/11), and refuses, in `siteSymmetryOf` and
    `orbitOf`, a tolerance of a point below the deviation of the numbers from the fractions read.
    A caller with translations in floating point reads them first, with a tolerance of its own; a
    number whose exact value is no `Rational` (10⁻³⁰) cannot be passed. symcrys refuses a list
    whose products leave the safe integers (the mirror P·diag(−1, 1)·P⁻¹ with entries of about
    2·10¹², whose products need about 4·10²⁴ on the way); the crate computes
    them exactly and refuses only a result beyond `i64` (`Error::Overflow`).
  - **Coordinates of any size.** A point with a coordinate of any finite size and a direction or an
    edge with any component but `i64::MIN` are taken, as for a key, where symcrys refuses a
    coordinate beyond 10⁶ and a component of 2⁵² or more in magnitude.
  - **Closure.** A list that is not the whole group is closed, as `planeGroupOf` closes it.
    symcrys's `siteSymmetryOf` and `orbitOf` refuse it for a point; for a direction or an edge
    they need only the linear parts closed, and give indices into the caller's list, also for a
    list that repeats an operation. Where the list is the whole group, each element once modulo
    ℤ², it keeps its order, and the indices are the caller's, as in symcrys; otherwise they are
    those of `reduced_operations`. An empty list is the group 1, whose identity has the index 0,
    where symcrys gives no index.
  - **Bound.** The group is bounded by 240 elements (`Error::OrderExceeded`), so a translation of
    any denominator is taken, also one that makes a supercell, as long as the group stays within
    the bound; symcrys's `siteSymmetryOf` and `orbitOf` take a whole group of any order (the 288
    operations of 2 with the translations i/12, j/12). `point_group` is asked of this group, so a
    list whose translations take it beyond the bound (a fourfold rotation and the translation
    1/8,0) is refused, where symcrys's `pointGroupOf` closes the linear parts alone and answers.
  - **Site symmetry of a point in floating point.** It is decided exactly for the numbers given, as
    for a key, where symcrys measures in doubles. Both give the same answer away from the boundary
    of the tolerance; for matrices with large entries, where doubles lose the position of a point in
    its cell, the crate's answer holds. Of candidates equally near, the one whose point the given
    one is set onto is least, by x, then by y, as for a key.
  - **Directions and edges.** `site_symmetry` and `orbit` take a `Uvw<2>` or an `Hkl<2>`, where
    symcrys tells them apart by the field `uv` or `hk`.
  - **Identification.** `point_group` gives a `LinearIdentified<PlanePointGroup>`: the key, and
    where the linear parts are those of a setting, the setting with the correspondence of the
    elements to its operations. `plane_group` gives an `AffineIdentified<PlaneGroup, 2>`: the key,
    the setting where the operations are those of the catalogue modulo ℤ², and in every case a
    change of coordinates (P, p) that carries the default setting onto the caller's operations,
    with the correspondence. symcrys gives the key and the setting only. Operations in no
    conventional cell are `Error::NotConventional`, with the translation or the linear parts at
    fault, where symcrys throws a `RangeError`.
  - **Descriptions.** `describeOperationsOf` is `AffineOp::describe` of each operation, and
    `AffineGroup::describe_operations` of the elements of a group.

  Covered by `crates/symcrys-next/tests/api_pins.rs`,
  `crates/symcrys-next/tests/plane_caller_pins.rs`,
  `crates/symcrys-next/tests/plane_caller_properties.rs`,
  `crates/symcrys-next/src/group/caller.rs`,
  `crates/symcrys-next/src/analysis/identification/tests.rs` and
  `crates/symcrys-next/src/analysis/orbits/caller/tests.rs`.

- `symmetryElements` of a plane group is `symmetry_elements` of its setting without a box and
  `symmetry_elements_in(lower, upper)` with one.
  - **Exact.** Points, glide vectors and the corners of the box are rationals, and whether an
    element meets the box is decided exactly, boundary included, where symcrys compares doubles
    within a small epsilon. So distant elements stay distinct: the cell [10¹⁷, 10¹⁷ + 1]² gives
    the nine twofold points of `p2`, distinct, where symcrys refuses a box whose exact arithmetic
    leaves the safe integers. A caller with a box in floating point reads its corners as
    fractions first; a corner whose exact value is no `Rational` (10⁻³⁰) cannot be passed.
  - **Typed results.** A `PlaneSymmetryElements` of `RotationPoint`s and `SymmetryLine`s. A line
    is located by a coordinate doublet `Coordinates<2>` (`1/4,y`), whose constant is symcrys's
    `point` and whose column is its `direction`. Its normal is a `Uvw<2>`, where symcrys gives the
    record `{ lattice }`. The glide vector of a mirror line is none, where symcrys gives (0, 0).
  - **Bound.** The number of elements a box meets, rotation points and lines together, is counted
    exactly before any is listed, and a box that meets more than 10⁶ is
    `Error::ElementsExceeded { count, bound }`. symcrys estimates the rotation points and the lines
    separately, each against 10⁶, and throws a `RangeError`. So a thin box can exceed its estimate
    of the rotation points, (x₁ − x₀ + 2)(y₁ − y₀ + 2) per class and centring, and be answered
    here (`p2` in [0, 0]–[0, 250000], 500 001 points); and a box within both estimates of symcrys
    can meet more than 10⁶ elements together, which symcrys lists and the crate refuses (`p6mm` in
    [0, 0]–[83331, 0], 1 166 641). The count and the values on the way to it are exact; only a
    coordinate of an element listed that does not fit is `Error::Overflow`.

  Covered by `crates/symcrys-next/tests/api_pins.rs`,
  `crates/symcrys-next/tests/plane_elements_pins.rs`,
  `crates/symcrys-next/tests/plane_elements_properties.rs` and
  `crates/symcrys-next/src/analysis/symmetry_elements/tests.rs`.

- `wyckoffDistances` of a plane group is `wyckoff_distances` of its setting, per coordinate, and
  `wyckoff_distances_with` with a `WyckoffDistanceOptions` of a basis and a `Tolerance<Metric>`.
  - **Typed results.** A `WyckoffDistance` gives the position (`&AffineWyckoffPosition<2>`), the
    nearest point and the distance, where symcrys spreads the fields of the position into the
    record. An exact point gives exact distances and nearest points per coordinate.
  - **Exact.** Every decision is exact for the numbers of the point and the basis:
    - the reduction of the basis (Lagrange and Gauss);
    - the nearest lattice translate;
    - the nearest line;
    - the squared distance.

    The square root is rounded once. So no basis is too oblique: the basis
    `[[1e-10, 1e6], [0, 1e6]]` of `p2`, which symcrys refuses as too oblique to be reduced in
    doubles, has its distances. Nor are its edges too different: symcrys refuses edges that differ
    by a factor beyond 2²⁰⁰⁰ for a group with more than the general position
    (`[[1e308, 0], [0, 5e-324]]` of `p2`), the crate takes any basis `Lattice::new` takes.
  - **Ties.** Where two points of a position are exactly equally near, the crate names the least, by
    x, then by y. symcrys names one decided by the order of its loops and by rounding. The
    distance is the same; four pins at 0.5,0 differ in the point:
    - `p4mm` f: 1/4,1/4 for 3/4,3/4;
    - `p31m` b, `p6` b and `p6mm` b: 1/3,2/3 for 2/3,1/3.
  - **Errors.** A basis that an operation of the group does not keep is
    `Error::MetricNotKept { index, deviation }`, where symcrys throws a `RangeError` naming the
    matrix. A distance that is not zero and rounds to zero is `Error::OutOfRange`, where symcrys
    gives zero (the basis `[[5e-324, 0], [0, 5e-324]]` of `p2`). A coordinate of any finite size is
    taken, where symcrys refuses one beyond 10⁶.

  Covered by `crates/symcrys-next/tests/api_pins.rs`,
  `crates/symcrys-next/tests/plane_distances_properties.rs` and
  `crates/symcrys-next/src/analysis/distances/tests.rs`.

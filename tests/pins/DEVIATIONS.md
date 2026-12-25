# Deviations from symcrys

The differences in computed results (an operation, a position, a form, a symbol, a number beyond
rounding) between the crate and symcrys at the version recorded in [`SOURCE.md`](SOURCE.md), for
inputs that both answer. Each entry says what the crate computes and what symcrys computes, and ends
with the tests that show it. A difference in the API, the input checks, the errors or the behaviour
around a result is no deviation and is not recorded here (`GUIDE.md` §1). The tests that replay the
pins of symcrys (`tests/api_pins.rs`, `point_groups_baseline_pins.rs` and
`tensors_baseline_pins.rs`, through `tests/common/results.rs`) cite an entry by its first words,
which change only together with it.

Of the 9006 pins of `api.pins.json` 8861 hold a result that is compared. 133 hold the Wyckoff
position of a face, an edge or a Cartesian direction, which the crate does not answer, the Wyckoff
positions of a point group being positions of points, and 12 an error; neither is compared.

A difference of rounding alone is no deviation and is not recorded. For the numbers of the pins it is
one of at most 10⁻¹², or of 8·2⁻⁵² of their magnitude where that is more, the bound within which the
tests compare them (`same` in `tests/common/compat/mod.rs`); for a number of another size, as in
another unit, one in the last places that the rounding of either computation explains. Two such
differences are recorded nevertheless, because a caller can test the result with `==`, and no other,
a correctly rounded result included: an angle that is a multiple of 30° or 45° itself, and a metric
or a tensor that has its symmetry exactly, where symcrys gives them only to rounding.

## Numbers and lattices

- The metric tensor changed with the coordinate system is symmetric exactly where the given one is:
  the entries below the diagonal are those above it. symcrys computes each entry of (PᵀG)P by
  itself, so that two entries across the diagonal can differ in their last places. Covered by
  `src/basis/change.rs`.

- An angle between two directions or two faces, and an angle of the parameters of a cell, that is a
  multiple of 30° or 45° is that multiple exactly, within the limits that the rustdoc states:
  in the hexagonal cell with edges of 1, γ is 120, as is the angle between [100] and [010], and the
  angle between (100) and (010) is 60, where symcrys gives 120.00000000000001 and
  59.99999999999999. Covered by `src/basis/cell.rs`.

- A decimal that is a rounded third or sixth is read as that fraction in a change of coordinates and
  in an operation. An entry of P of 0.333 at the tolerance 10⁻³ is 1/3, where symcrys reads
  333/1000 (`docs/process/conventions.md`, "Changes of coordinates"). The components of the
  translation of an operation are multiples of 1/24 (`docs/process/conventions.md`, "Translations
  written as decimals"): the translation (0.333, 0.167, 0.0417) is 1/3, 1/6, 1/24, where symcrys
  keeps the three decimals. Covered by `src/basis/change.rs`,
  `tests/operation_decimals_reference.rs` and, for every multiple of 1/24, `src/math/fraction.rs`.

## Point groups

- The eigensymmetry of a kind of crystal form is the crystal class it names, written as its key,
  where symcrys gives the symbol in the orientation ITA prints: `-6m2` for `-62m` (trigonal and
  ditrigonal prisms and dipyramids). Covered by `tests/api_pins.rs` and
  `tests/point_groups_baseline_pins.rs`.

- The named properties a group allows are listed in the order of their tensors
  (`docs/process/conventions.md`, "Named properties"): gyrotropic before piezoelectric,
  ferrotoroidic before ferromagnetic, where symcrys lists piezoelectric before gyrotropic and
  ferromagnetic before ferrotoroidic. The names are the same; the pins of the allowed properties of
  a group or of a list of operations that list them in the other order are 63 of `api.pins.json` and
  142 of `point_groups_itc_baseline.pins.json`. Covered by `tests/api_pins.rs`,
  `tests/point_groups_baseline_pins.rs` and `src/tensor/tests.rs`.

- The Wyckoff positions of a point group whose only fixed point is the origin end with the
  origin as a position of its own, `o`, multiplicity 1 at 0,0,0 (0,0 in the plane), its site
  symmetry the group (`docs/process/conventions.md`, "Wyckoff positions"); symcrys lists the
  positions of directions and faces, which have no such position. The pins of `wyckoffPositions`
  that end with it are 31 of the crystal classes and 9 of the plane point groups in `api.pins.json`,
  31 of the crystal classes in `point_groups_itc_baseline.pins.json`. Covered by `tests/api_pins.rs`
  and `tests/point_groups_baseline_pins.rs`.

- The site-symmetry operations of a Wyckoff position of a point group are those that fix its first
  point, the first of its coordinates, where symcrys gives those that fix its first face. In the
  hexagonal crystal family the two differ where the first face is not normal to the first point:
  `32` b, x,0,0, the twofold rotation x−y,−y,−z for y,x,−z of the face (1 1 2̄ 0). In
  `api.pins.json` 14 pins of `wyckoffPositions` and 10 of `wyckoffPosition` of the crystal classes,
  3 of `wyckoffPositions` and 6 of `wyckoffPosition` of the plane point groups differ so, in
  `point_groups_itc_baseline.pins.json` 14 of `wyckoffPositions`. A list of positions that also ends
  with the origin is counted under the entry above: 10 of the 14 lists of the crystal classes in
  either file and all 3 of the plane point groups, so that 4 lists of the crystal classes in either
  file are counted here. Of the operations of such a position these tests compare the number;
  `tests/wyckoff_site_symmetry_audit.rs` shows for every position of every setting that they are
  those that fix its coordinates. Covered by `tests/api_pins.rs` and
  `tests/point_groups_baseline_pins.rs`.

## Tensors

- A rotated tensor has the intrinsic symmetry of its specification exactly: the components of
  the contraction t′ = f·Σ R…R·t are projected onto it, the members of each orbit of a component
  under the signed permutations of the intrinsic symmetry set to their mean, each with its sign,
  and the components of an orbit that meets both signs (the diagonal of an antisymmetric tensor)
  set to zero. symcrys (`rotateTensor`, `rotateTensors`) gives the components of the contraction
  as computed, as the crate does for a tensor without intrinsic symmetry, so that a component and
  its partner can differ by rounding, a component the symmetry forbids can be a residue of
  rounding instead of zero, and for a tensor accepted within a tolerance the components differ by
  the rotation of its deviation from the symmetry. The totally symmetric polar tensor of rank 2
  with the rows (1, 2, 3), (2, 4, 5), (3, 5, 6), turned by 30° about z, with the indices counted
  from 0: the crate gives t′₀₁ and t′₁₀ the same bits, one of the two values symcrys gives,
  t′₀₁ = −0.29903810567665806 and t′₁₀ = −0.299038105676658. Covered by
  `src/tensor/value/tests.rs`.

## A caller's Cartesian operations

- The empty list is the group of the identity: the site symmetry of a direction is `[0]`, and its
  orbit one element with the operations `[0]`, where symcrys gives `[]` for both. Covered by
  `src/cartesian/tests.rs`.

- The first element of an orbit carries the site symmetry of the direction, where `orbitOf` of
  symcrys normalises the direction twice and, where two elements of equal order are equally near,
  can give another set at a large tolerance (`-43m`, (−0.875, −0.5, −0.125), 0.3: [0, 16], its
  site symmetry [0, 12]). Covered by `src/cartesian/tests.rs`.

- The forms of a caller's operations come from the group made exact that site symmetry and
  identification use: where the list is the whole group, the list made exact index for index.
  symcrys makes the closure exact for `tensorFormOf` from the exact identity, the later operations
  replaced by products. For a complete list with rounding errors the two groups differ by about
  the rounding, and so do the forms, by more where a form has large coefficients (up to about the
  rounding times the square of the largest); for a list of generators the groups agree much more
  closely. For either list the free parameters can differ where a component is independent of
  those before it by little, since each library has its own threshold for it: that of the crate
  follows the deviation of the operations, for a vector in space 3 times the deviation and at least
  about 3·10⁻⁹; that of symcrys starts at 10 times the deviation, at least 10⁻⁷. The reflection with
  the rows (−1, 0, −10⁻⁴), (0, 1.00001, 0), (−10⁻⁴, 0, 1) at the tolerance 10⁻⁴ allows the polar
  vectors with x = −5·10⁻⁵·z: the free parameters are x and y, with z = −20000·x, where symcrys
  gives y and z. So do the two for the reflection with the normal (1, 0, 10⁻⁸) exact to rounding.
  Covered by `src/tensor/tests.rs`.

- The axis of a rotation or a rotoinversion and the normal of a reflection
  (`CartesianOp::describe`, `CartesianGroup::describe_operations`; `describeOperationsOf` of
  symcrys) differ in two ways:
  - The estimate from a matrix with rounding errors. For an operation by itself the crate takes the
    axis from the mean of the powers of its rotation part, for the operations of a group from the
    group made exact; symcrys takes it from the matrix alone, for n = 3, 4 and 6 from its
    antisymmetric part. The axes differ by about the rounding, and agree for exact matrices. The
    fourfold rotation with the rows (0, −1, 10⁻⁶), (1, 0, 0), (10⁻⁶, 0, 1) has the axis
    (5·10⁻⁷, 5·10⁻⁷, 1) by itself and (5·10⁻⁷, 0, 1) in its group, where symcrys gives (0, 0, 1).
  - The sign at a tolerance below 10⁻⁵. The first component that reaches the caller's tolerance is
    positive (`docs/process/conventions.md`, "Axes of operations"), where symcrys raises that
    tolerance to 10⁻⁵; the sense follows the sign. The rotation by +90° about (−3·10⁻⁷, 1, 0) at the
    tolerance 10⁻⁸ has the axis (3·10⁻⁷, −1, 0) and the sense −, where symcrys gives (−3·10⁻⁷, 1, 0)
    and +.

  Covered by `src/cartesian/tests.rs`.

## Plane groups and plane point groups

- The plane point group `m` has a second setting, `11m` (full `1 1 m`), with the reflection x,ȳ:
  the point group of the frieze groups `p11m` and `p11g` (ITC Vol. E, pp. 35–36;
  `docs/process/conventions.md`, "Settings"). symcrys has the one setting `m`, so its list of the
  settings of `m` lacks it. Covered by `tests/api_pins.rs` and `tests/plane_catalogue_pins.rs`.

- A point within rounding of the tolerance from a symmetry element is decided exactly for the
  numbers given, where symcrys measures in doubles. One pinned point, `p4gm` at 0.50008,0.00006
  with the tolerance 10⁻⁵, lies 10⁻⁵ minus about 10⁻¹⁷ from the mirror line x,x+1/2, so on it, in
  the position c, where symcrys gives the general position d (`siteSymmetry`, `orbit`,
  `wyckoffPosition`). Covered by `tests/api_pins.rs`.

- Of equally special symmetry elements equally near a point in floating point per coordinate, the
  point is set onto the one nearest in the Euclidean norm of the lattice coordinates, and of those
  onto the least point, by x, then by y (`docs/process/conventions.md`, "Points in floating point");
  symcrys takes the first it finds, for a key in the order of its positions, for a list of
  operations in the order of the list. The point, its operations, its orbit and its position
  (`site_symmetry`, `orbit`, `wyckoff_position`) can differ so; no pin does:
  - `p4mm` at 3/64,1/64, tolerance 0.02: position d, set onto 3/64,0, for f, set onto 1/32,1/32;
  - `p2` at 0.25,0.1, tolerance 0.3: position a, 0,0, for c, 1/2,0;
  - `p4gm` at 0.375,0, tolerance 0.1, by its key or its list of operations: set onto 7/16,1/16 with
    the operations [0, 7], for 7/16,15/16 with [0, 6].

  Covered by `src/analysis/orbits/points/tests.rs` and `src/analysis/orbits/caller/tests.rs`.

- The site symmetry and orbit of a direction or an edge under a caller's list of operations of the
  plane index the elements of the group the list generates. Where the list is the whole group, each
  element once modulo ℤ², these are the caller's indices, as in symcrys. Otherwise they are those
  of `reduced_operations`, where symcrys indexes into the caller's list: a mirror and a glide with
  the identity close into four elements, which symcrys indexes as the caller's three; a repeated
  operation is one element, which symcrys names twice. The empty list is the group 1, whose
  identity has the index 0, where symcrys gives no index. Covered by
  `src/analysis/orbits/caller/tests.rs`.

- Whether a symmetry element of a plane group meets a box is decided exactly, its corners the
  fractions they are, where symcrys compares within a small epsilon: in the box
  [0, 0.4999999999999]² of `p2` only the twofold point 0,0 lies, where symcrys lists also 1/2,0,
  0,1/2 and 1/2,1/2. Covered by `tests/plane_elements_pins.rs`.

- Of points of a Wyckoff position equally near a given point, `wyckoff_distances` names the least,
  by x, then by y, where the distance is measured in the metric of a lattice basis; per coordinate,
  the one nearest in the Euclidean norm of the lattice coordinates, and of those the least. symcrys
  names one decided by the order of its loops and by rounding. The distance is the same. With the
  rectangular basis a = 3, b = 4 the point of `c2mm` c nearest to 0,0.9 is 1/4,3/4 for 3/4,3/4, both
  0.96047 away. Per coordinate six pins differ in the point:
  - at 0.5,0: `p4mm` f: 1/4,1/4 for 3/4,3/4; `p31m` b, `p6` b and `p6mm` b: 1/3,2/3 for 2/3,1/3;
    `p2mg` b: 1/2,1/2 for 0,1/2;
  - at 1/3,2/3: `p2mg` a: 1/2,0 for 0,0.

  Covered by `tests/api_pins.rs` and `tests/plane_distances_properties.rs`.

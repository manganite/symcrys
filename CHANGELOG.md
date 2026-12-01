# Changelog

All notable changes to symcrys are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) as described in `GUIDE.md`.

## [Unreleased]

### Fixed

- Documentation of the Shubnikov form (`symbol(…, { form: 'shubnikov' })`, Python alike): it said ITC
  prints no Shubnikov symbol of a grey group; ITC Vol. D Table 1.5.2.1 (p. 110) prints one, `4:21̲`
  for `4221'`, without the centred dot. symcrys keeps the dot of Shubnikov & Belov (1964), and the
  documentation now says so (#347). The symbols are unchanged.

### Added

- Tests against ITA 2016 Table 2.1.3.2 (p. 152), the plane-group symbols of International Tables
  (1952): each printed symbol is read as the plane group of the present edition, with its symbol
  and number; the point group 2mm and the full symbol p2, which the text beside the table names.
- Tests against ITC Vol. D Table 1.5.8.3 (p. 142), which lists all 122 magnetic point groups: each
  printed symbol is read as one group, each group contains the printed inversions and allows the
  printed magnetoelectric terms (pyroelectric, ferromagnetic, magnetoelectric, piezoelectric,
  piezomagnetic); and against Table 1.5.2.1 (p. 110), the notations of the class 422.

## [0.17.0] - 2026-11-29

The three contracts that the audits of 0.16.0 left for a minor release (#308), and the last known
silent answer to wrong input: `residualOperationsOf` gives the indices of the operations it keeps (#317) and
refuses a kept set that is not a group (#316); `siteSymmetry` and `wyckoffPosition` decide exactly
for lattice directions and faces (#318); every export refuses a surplus argument (#281). The API
pins record refusals, which both languages check (#285); `residualOperationsOf` is faster (#319);
the accuracy of the plane distances is stated (#333). Four changes break callers; each is marked
**Breaking** below, and the table says what a caller changes.

| Where                                                       | 0.16.1                                    | 0.17.0: what a caller changes                                                                                                                                                                                     |
| ----------------------------------------------------------- | ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `residualOperationsOf` (all three entry points)             | returns the array of kept records         | returns `{ operations, indices }` (`ResidualOperations`): read `.operations` (Python `["operations"]`); `indices` gives their positions in the list                                                               |
| Python `residual_operations_of` of a list of mappings       | `Operations`, without the caller's fields | the caller's own mappings, with their fields; pass `Operations` to get `Operations`                                                                                                                               |
| `residualOperationsOf` in a cell distorted by two amounts   | the kept set, even where it is no group   | a RangeError naming two kept operations and their dropped product: pass a smaller or a larger tolerance                                                                                                           |
| `siteSymmetry`, `wyckoffPosition` of `{ uvw }` or `{ hkl }` | read within the tolerance                 | decided exactly, the tolerance checked and not used; to read a direction within a tolerance, pass it as `{ cartesian }`: `latticeBasis(key)`·uvw for a direction, `faceNormal(latticeBasis(key), hkl)` for a face |
| every exported function                                     | a surplus argument ignored                | refused: drop it; an export passed to `map` or `filter` is wrapped, `(x) => pointGroup(x)`                                                                                                                        |

### Changed

- **Breaking:** every exported function refuses a surplus argument, a RangeError that names it and
  says how many it takes (`symbol takes at most 2 arguments, not 3`), as `settings` and
  `findPointGroup` did (#281). Before, the others ignored it and answered as if it were not there:
  `symbol('32', {}, 'birss')` gave the ITC symbol and `plane.settings('p2', 'birss')` the
  settings of p2. TypeScript refuses such calls by their types; plain JavaScript and the bundle
  that the Python layer runs did not. The Python functions have fixed signatures and refused a
  surplus argument already (`TypeError`). An export passed as it is to `map`, `filter` or `forEach`
  is given three arguments (value, index, array) and is refused too:
  `POINT_GROUP_KEYS.map(pointGroup)` and `keys.filter(isPointGroupKey)` are written
  `.map((key) => pointGroup(key))`; the message says so. TypeScript compiles `.map(pointGroup)`,
  so that this case fails at run time, not in the type check.
- **Breaking:** `siteSymmetry` (both point-group entry points) and `wyckoffPosition` decide the
  site symmetry of a face `{ hkl }` or a lattice direction `{ uvw }` exactly, in integers: the
  operations whose matrix W fixes it (#318). A tolerance given with integer input is checked and
  not used; a Cartesian direction keeps its tolerance. Before, integer input was turned into a
  Cartesian vector and read within the tolerance, so that a direction near an element but not on
  it got the site symmetry of the element: `siteSymmetry('4mm', { uvw: [1, 0, 1e6] })` had
  multiplicity 1, as on the fourfold axis, and `wyckoffPosition` gave the position of the axis;
  exactly it lies in a mirror, multiplicity 4, as `orbit` gives it. The same for `{ hkl }`.
  Affected since 0.15.0, which took `{ uvw }` and `{ hkl }`; since 0.16.0, whose tolerance
  measures the distance to the element, from smaller indices on (`[1, 0, 1e5]`, both fields). The
  results change for indices large enough to bring a direction within the
  tolerance of an element; the direction of the result is the normalised vector of the input,
  where it was set onto the element (equal up to rounding).
- **Breaking:** `residualOperationsOf` (all three entry points) returns `{ operations, indices }`
  (`ResidualOperations`), the kept records of the caller as before and their indices in the list,
  ascending, so that data of the caller's own can be filtered in step (#317). Before, it returned
  the array of kept records. In Python `residual_operations_of` returns a dict of the same fields,
  the TypedDict `ResidualOperations`, `indices` an int64 array; the kept operations come in the class given (`Operations`,
  `TransformedOperations`) and, for a list of mappings, as the caller's own mappings with their
  fields, where before they were `Operations` without the caller's fields. A record needs only the
  fields read (`matrix`; `time_reversal` in `symcrys.magnetic`): Python refused a record without
  `cartesian`, and a field of the caller's own that JSON cannot carry (NaN, a date, a complex
  number); it is no longer passed to the library.
- **Breaking:** `residualOperationsOf` (all three entry points) refuses a kept set that is not a
  group (#316). The tolerance is not transitive: in a cell distorted by two amounts, two operations
  can keep the metric within it while their product does not. Where two kept operations have a
  product that stands in the list and is dropped, a RangeError names the three and says that the
  tolerance lies between two distortions of the cell. Before, the kept set was returned, and
  `pointGroupOf` of it closed it to a larger group:
  `residualOperationsOf(operations('m-3m'), diag(1, √(1 + 6·10⁻⁶), √(1 + 12·10⁻⁶)))` kept 24 of the
  48 operations, which `pointGroupOf` read as m-3m, although the cell is not cubic at that
  tolerance. A list that is not a group is taken as it is. Affected since 0.8.0 (`symcrys`,
  `symcrys/magnetic`) and 0.13.0 (`symcrys/plane`), the versions that introduced the function (as
  `residualOperations` up to 0.15.0).
- `residualOperationsOf` computes what depends on the basis once per call, not once per operation,
  and checks the operations of a list given again unchanged once: for `operations('m-3m')` in a cell
  0.21 ms per call instead of 0.36 ms (a list made anew each call, as Python passes it, 0.26 ms,
  or 0.42 ms where all 48 operations are kept, instead of 0.35 ms). The results are unchanged.

### Fixed

- The refusal of `wyckoffDistances` of `symcrys/plane` for a nearest point of a line position too
  far along the line says "lies 2^52 or more lattice translations", where it could say "lies
  Infinity lattice translations" (#333). Only the message changes. The conventions state the
  accuracy of the distances with a basis. Affected since 0.16.1.

## [0.16.1] - 2026-11-29

Corrections from three audits of 0.16.0 (#308), each a silent wrong answer, an internal error or a
refusal for the wrong reason at the edges of the input: the site symmetry of a list of the plane
near an element (#310), the check whether an operation keeps the metric of a cell (#311, #312),
results that a double cannot hold (#313), the input of the Python layer (#314), finite groups
that are not crystallographic (#315), and the distance to a line position in a cell of very
different edges (#330). No function, field or name is added or changed. Two rules for
the tests come with them (GUIDE.md §7, #309): tolerances below every internal constant, and
numbers that cannot be represented. Input that 0.16.0 answered and 0.16.1 refuses is named in each
entry, with the version since which it was affected.

### Fixed

- A result that a double cannot hold is a RangeError, and a result that it can hold is given
  (#313). Before, such results were `Infinity` in TypeScript and `nan` in Python, the `null` that
  JSON makes of an infinity, and some came out finite and wrong:
  - `rotateTensor` and `rotateTensors` of [1.7e308, 1.7e308, 0] by 45° gave `[0, Infinity, 0]`;
    `toVoigt` with the factor 2 of an entry 1e308 gave `Infinity`; `changeOfCoordinates` of a
    point, a direction, a plane or a metric beyond the range gave `Infinity`; now each is refused.
  - `metricTensor` of `diag(1e200, 1, 1e-200)` gave `Infinity` and 0, of `diag(1, 1, 1e-200)` a
    singular metric with g₃₃ = 0, in all three entry points; now refused.
  - `angleBetweenDirections` and `angleBetweenPlanes` of [s, 0, 0] and [s, 2s, 0] gave 45° for
    s = 10²⁰⁰ and 0° for s = 10⁻²⁰⁰ or 10⁻³²⁰, of [10⁻³²⁰, 0, 0] and [0, 10⁻³²⁰, 0] 0°;
    `faceNormal` of (10⁻³²⁰, 0, 10⁻³²⁰) (0.7072, 0, 0.7072); now atan 2 ≈ 63.43°, 90° and
    (√½, 0, √½): the vectors are scaled first, term by term, by powers of 2, in these functions,
    `latticeParameters` and every normalisation of a direction (`siteSymmetry`, `siteSymmetryOf`,
    `orbitOf`, `wyckoffPosition` refused [1.7e308, 1.7e308, 1.7e308] as "Not a direction").
  - A regular basis whose determinant overflows or underflows, such as 10²⁰⁰·1 or 10⁻²⁰⁰·1, was
    refused as "singular basis" by the cell functions, `latticeFromParameters` of the plane with
    edges of 10³⁰⁸ included; it is singular now by the ratio of its determinant to the product of
    its edges, whatever their scale. Its angles, parameters, normals and reciprocal basis are given
    (`reciprocalBasis(1e-200·1)` = 10²⁰⁰·1), and `reciprocalBasis(1e-310·1)` is refused as a result
    beyond the range. `wyckoffDistances` gives the distances in 10¹⁶⁰·1 and in 10²⁰⁰·1, refused as
    singular before, in `diag(1e200, 1e-200)`, refused as contradicting the cell restrictions, and
    in `diag(1, 1e-200)`, an internal error before. For a group with a position other than the
    general one, a basis whose edges differ by a factor beyond 2²⁰⁰⁰, or that is too oblique to be
    reduced in doubles, is a RangeError there, and so is a nearest point of a line position that
    lies 2⁵² or more translations along the line. A basis with an edge longer than the largest
    double is refused as such, not as singular.
  - The scaling is by powers of 2, which is exact, and only of vectors whose largest entry lies
    outside 2⁻³⁰⁰ to 2³⁰⁰ (about 10⁻⁹⁰ to 10⁹⁰); a metric is formed unscaled wherever no product
    overflows or loses digits. Inside that band a cell gives the digits it gave in 0.16.0, the
    metric of an integer cell exactly.
  - The Python layer refuses a result that holds a number that is not finite as an internal error
    (`SymcrysInternalError`), so that no function passes `nan` on.
    Affected: `rotateTensor` since 0.4.0, `rotateTensors` since 0.16.0, the others since they
    exist.
- `siteSymmetryOf` and `orbitOf` (both point-group entry points) take any finite group of
  orthogonal matrices, crystallographic or not, as the functions that close a list do (#315): the
  powers of an operation are taken up to the order of the group. Before, a group with an operation
  of order above 6 (the rotations of C7, C8, C10, C12, D8, the rotoinversion 8̄) failed with an
  internal error (Python `SymcrysInternalError`). A list of more than 200 operations is a
  RangeError, as for the functions that close a list; 0.15.0 answered such lists (C201), which
  0.16.0 failed on as well. Affected since 0.16.0; 0.15.0 answered the groups of at most 200
  operations.
- Python: the input is checked on the raw input, before a conversion loses its shape, its mask or
  its dtype (#314). Refused now with a SymcrysError, where the layer answered:
  - an empty bare array of the wrong shape (`point_group_of(np.empty((0, 2, 2)))` was the group 1),
    and an empty bare array of more than one dimension in the functions of `symcrys.magnetic` and
    `symcrys.plane` that take no bare array (an empty 1-D array stays the empty list); empty rows
    of the wrong shape in `change_of_coordinates` (points, directions, planes);
  - a selection of operations with a masked value
    (`ops[np.ma.array([True, False], mask=[True, False])]` selected by the masked value), also a
    masked 0-d index and a masked element in a list;
  - an integer beyond 2⁵³ − 1 in one of several arrays of a list
    (`rotate_tensors([np.array([2**53 + 1, 0, 0]), np.array([1., 0, 0])], …)` rounded it), and in
    an array of an `Operations` record already when the record is made;
  - a boolean where a number is expected (`zone_axis([True, 0, 0], …)` read it as 1), also
    `np.bool_`, arrays of booleans as tensors and matrices, and booleans in the fields of numbers of
    an `Operations` record, as TypeScript refuses them; a boolean in its own field, `time_reversal`,
    stays one.
    `rotate_tensor` of an empty stack of tensors checks every rotation given, by its index, not only
    the first. Affected since 0.11.0 (`rotate_tensors` since 0.16.0).
- `wyckoffDistances` of `symcrys/plane`, given a basis, measures the distance to a position that is
  a line, and its nearest point, from the lattice coordinates of the point (#330): the distance is
  the coordinate across the line times the height of the cell over it, with an error of about ε
  times the distance and the height. Before, it was the length of B·r less its projection onto the
  line, with an error of about ε times the length of B·r, so that the long edge of a cell took the
  digits of the short one:
  `wyckoffDistances('p2mm', { point: [0.1, 0.2] }, { basis: [[1e16, 0], [0, 1e-16]] })` gave 0.125
  for the lines e and f, where 2·10⁻¹⁷ and 3·10⁻¹⁷ are right, and in a rotated cell of edges 10⁴ and
  10⁻⁴ the distance to a line along the long edge kept only about 6 digits. In an ordinary cell the
  distance to a line and its nearest point can differ from before in the last digits. Affected since
  0.16.0; 0.15.0 measured from the lattice coordinates, through the metric.
- `residualOperationsOf` (all three entry points) and the check of the cell restrictions of
  `wyckoffDistances` measure whether W keeps the metric in the Cartesian frame: the largest entry of
  RᵀR − 1 for R = B·W·B⁻¹, below `tolerance` (#311). The answer no longer depends on the basis in
  which the cell is given, nor on the scale of its edges; where rounding could hide on which side of
  the tolerance the deviation lies, it is decided exactly for the numbers given. Before, the
  deviation of WᵀGW from G counted relative to the largest entry of G, which a long edge made small:
  a cell with a = (1, 0), b = (10⁶, 10⁶), γ = 45°, kept all of p2mm and of mmm, and
  `wyckoffDistances('p2mm', …)` measured in it; a rectangular cell with a = (1, 0) and
  b = 10³·(e, 1) kept both mirrors of p2mm up to e = 500 times the tolerance, where e = ½·tolerance
  is right. A valid cell in a skew basis lost operations without notice (a hexagonal cell in the
  basis `B·[[1, 1000], [0, 1]]·[[1, 0], [1, 1]]` kept 4 of the 12 operations of p6mm), and a cell
  with edges of 10²⁰⁰ and 10⁻²⁰⁰ kept none of mmm (`diag(1e200, 1, 1e-200)`). The tolerance means a
  different number than before except for a cell with G = a²·1: an operation that changes a metric
  only a little can be kept or dropped at a tolerance where it was not (4/mmm in a cell with
  a = 2, b = 2.1 keeps 8 operations at 0.1, before 16: the swap of a and b changes RᵀR by
  (2.1/2)² − 1 = 0.1025). Affected since 0.8.0 (`symcrys` and `symcrys/magnetic`), 0.13.0
  (`symcrys/plane`) and 0.16.0 (the cell check of `wyckoffDistances`, which also refused a basis
  of 10⁻¹⁶⁰·1).
- `residualOperationsOf` (all three entry points) refuses a matrix W with det W ≠ ±1, which is
  no operation of a lattice, naming it (#312). Before, such a matrix was dropped or, in a cell with
  edges of different lengths, kept (`[[0, 0], [0, 1]]` in `diag(1, 1e6)`). Affected since 0.8.0
  (`symcrys` and `symcrys/magnetic`) and 0.13.0 (`symcrys/plane`).
- `siteSymmetryOf` and `orbitOf` of `symcrys/plane` give the site symmetry of the most special
  element within the tolerance, as `siteSymmetry` and `orbit` do, at every tolerance (#310). An
  element counts only by its own distance to the point: the whole plane is fixed by the identity
  alone, a line by the operations that fix one of its points and its direction (W·d = d, in
  integers), and the distance to a rotation point is measured from its nearest double, as by the
  key. Before, an operation that moved the given point by less than 10⁻⁹ counted as fixing it. At a
  tolerance below 10⁻⁹ a point near an element got the site symmetry of the element, with a wrong
  multiplicity and orbit (`pm`, (2·10⁻¹⁰, 0.2) at 10⁻¹¹: multiplicity 1, not 2). At larger
  tolerances a point within about 5·10⁻¹⁰ of an element got the right multiplicity but was not set
  onto the element (`pm`, (2·10⁻¹⁰, 0.2) at 10⁻⁵: (2·10⁻¹⁰, 0.2), not (0, 0.2)). The point is now
  the same as that of the key, to the last bit. Affected since 0.16.0; 0.15.0 compared with the
  tolerance.

## [0.16.0] - 2026-11-29

The three reviews of 0.15.0 carried out (#234): input that was answered silently and wrongly is
refused or answered right (a tolerance below the accuracy of the operations, #235; integers beyond
2⁵³, #236; Python input whose conversion changed its meaning, #237; a cell that contradicts the
plane group, #238); the contracts of the entry points agree (#239, #273); tensors are rotated as a
stack, and a form says how large its coefficients are (#240, #241); the library data are computed
wherever `GUIDE.md` asks it (#233). The installed npm package and the Python package on Windows,
macOS and Linux arm64 are tested in CI (#242). Seven changes break callers; each is marked
**Breaking** below, and the table says what a caller changes.

| Where                                                                                                                                                             | 0.15.0                                                                                                 | 0.16.0: what a caller changes                                                                                                                                                                                                                  |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| all three entry points                                                                                                                                            | `residualOperations(operations, basis)` (Python `residual_operations`)                                 | `residualOperationsOf(operations, basis)` (Python `residual_operations_of`)                                                                                                                                                                    |
| `symcrys/plane` (types)                                                                                                                                           | `pointGroupOf` and `planeGroupOf` typed without `undefined`                                            | typed `… \| undefined` (Python `Optional`), as in the point-group entry points: check the result                                                                                                                                               |
| `symcrys/magnetic`                                                                                                                                                | `changeOfCoordinates` drops `timeReversal`; matched by index                                           | the result keeps `timeReversal` when every operation gives it: give it on every operation or on none                                                                                                                                           |
| `symcrys/plane`                                                                                                                                                   | `wyckoffDistances` measures in any `basis`                                                             | the basis keeps the cell restrictions of the group, within the new option `tolerance`                                                                                                                                                          |
| `siteSymmetry`, `siteSymmetryOf`, `wyckoffPosition`, `orbitOf` of a direction or a point (point groups); `siteSymmetryOf`, `orbitOf` of a point (`symcrys/plane`) | the tolerance bounds how far an operation moves it, twice its distance from a mirror or a twofold axis | the tolerance bounds its distance from the element: for a single mirror or twofold axis, half the tolerance of 0.15.0 accepts what it accepted; the functions of a key of `symcrys/plane` are unchanged                                        |
| operation records                                                                                                                                                 | a field the record does not take is ignored                                                            | refused: pass `{ matrix, cartesian }` (with `timeReversal` in `symcrys/magnetic`, `translation` in `changeOfCoordinates`; `{ matrix, translation }` in `symcrys/plane`); `residualOperationsOf` keeps the other fields of the caller's records |
| `PlaneCellOperation` (types)                                                                                                                                      | no field `timeReversal`                                                                                | `timeReversal?: false`: a `timeReversal` typed `boolean` is a type error; write `false as const` or leave it out                                                                                                                               |

Input refused now that 0.15.0 answered is listed under "Fixed": among it `timeReversal` in an
operation of `symcrys/plane` (`false` too, except in `residualOperationsOf`), and a list that
generates no finite group in `isEnantiomorphicOf`.

### Added

- `TensorForm.largestCoefficient` (Python `largest_coefficient`): the largest magnitude of a
  coefficient of the basis (#241). It is 1 or 2 for the form of a point group in a setting, and
  large for operations in a frame nearly aligned with a symmetry element, the more the higher the
  rank (the polar axis of 4mm tilted by 10⁻⁶: about 10⁶; its piezoelectric tensor tilted by 0.1:
  about 10³), where the basis amplifies the errors of its parameters; the form of the setting
  rotated into the frame keeps the coefficients small.
- `rotateTensors(tensors, rotation, spec)` in `symcrys` and `symcrys/magnetic` (Python
  `rotate_tensors`): a list of tensors rotated by one rotation or by one rotation per tensor, the
  specification and the rotations checked once. `rotate_tensor` of the Python package rotates a stack
  through it in one call of the library, instead of one call per tensor (#240); a rotation of a
  stack that is not orthogonal is named by its index in the stack given, flattened.

### Changed

- The short and full symbols of the settings of the crystal classes are computed from their
  symmetry elements along the symmetry directions of ITA Table 2.1.3.1, no longer stored; every
  result is unchanged (#233). The Schoenflies symbols of the classes stay stored, as vocabulary.
- The asymmetric units of the plane groups are stored as their inequalities, in ITA's order, no
  longer as the printed text read at run time; the results are unchanged (#233).
- The Wyckoff positions and crystal forms of the five settings ITA does not print (unique axis a of
  `2`, `m` and `2/m`; `2mm` and `m2m` of `mm2`) are computed from their operations like those of
  the printed settings, no longer by rewriting the strings of setting 1; a position takes the letter
  of the position of setting 1 that the change of basis carries onto it. The results are unchanged
  (#233).
- Internal tables are computed or kept once (#233): the holohedries (the class of the highest order
  on each lattice system), the symmetry directions with rhombohedral axes (those of the hexagonal
  family in the rhombohedral basis), the order of a rotation from its trace, the rhombohedral basis
  and the orthorhombic settings (one definition each), and the helpers and literal tolerances that
  were copied between modules. The results are unchanged, apart from two corrections (Fixed).
- The first calls are faster, with the same results (#240): in Python the first `point_group_of`
  takes about a quarter of its time before (114 ms, was 476), the first `crystal_forms('m-3m')`
  under half (252 ms, was 609) and the first `operations('m-3m')` 17 ms (was 125), measured on one
  machine. The table that identifies a group is made from det, trace and time reversal of the
  integer matrices of each group, without building its settings, and the closure of the operations
  of a group from its generators is checked with each generator, not with every pair.
- **Breaking:** `residualOperations` is `residualOperationsOf`, in all three entry points (Python
  `residual_operations_of`): the suffix `…Of` marks the functions of a list of operations, and it
  takes one (#239).
- **Breaking** (types only): `pointGroupOf` and `planeGroupOf` of `symcrys/plane` are typed
  `… | undefined` (Python `Optional`), as `pointGroupOf` of the point-group entry points (#239).
  They return as before: every finite group of integer matrices is a plane point group, and every
  list in a conventional cell is a plane group.
- **Breaking:** `changeOfCoordinates` of `symcrys/magnetic` carries the time reversal of each
  operation through (#239): when every operation gives `timeReversal`, each transformed operation
  keeps it, so that the result goes on to `residualOperationsOf` or a further `changeOfCoordinates`;
  when none does, the result is spatial, as before; a list in which only some operations give it is
  a RangeError. Before, `timeReversal` was dropped and had to be matched by index, and a mixed list
  was accepted. `AffineOperation` and `TransformedOperation` of `symcrys/magnetic` have the optional
  field `timeReversal`, those of `symcrys` do not; `MagneticCellOperation.timeReversal` is optional
  in its type (an operation without it is still a RangeError). In Python,
  `magnetic.TransformedOperations` has the field `time_reversal`, None where the operations given
  have no time reversal. `symcrys` and `symcrys/plane` are unchanged.
- Python: `residual_operations_of` of every module returns the operations it keeps in the class it is
  given: `TransformedOperations` of `change_of_coordinates` stay `TransformedOperations` (#239).
  Before, it built `Operations` from them, which failed for want of `cartesian` (and in
  `symcrys.plane` gave `Operations`).
- **Breaking:** `wyckoffDistances` of `symcrys/plane` refuses a basis that contradicts the cell
  restrictions of the group, a RangeError that names an operation of the group not keeping its
  metric (#238). A new option `tolerance` (default `EPSILON`) sets how closely the metric is kept,
  relative to its largest entry, as in `residualOperationsOf`. Before, `wyckoffDistances('p4', …,
{ basis: [[2, 0], [0, 3]] })` measured in a cell that no square lattice has. A basis whose
  products overflow or vanish (entries of 10²⁰⁰ or 10⁻²⁰⁰) was refused: 10²⁰⁰·1 and 10⁻²⁰⁰·1 as
  singular, as `metricTensor` refused them, `diag(1e200, 1e-200)` as contradicting the cell
  restrictions, where `metricTensor` gave `Infinity` and 0, and `diag(1, 1e-200)` failed with an
  internal error. From 0.16.1 on `wyckoffDistances` gives the distances in such bases (0.16.1,
  "Fixed").
- **Breaking:** the tolerance of a direction or a point measures the distance to the symmetry
  element, the same for every kind of element (#235). `siteSymmetry`, `siteSymmetryOf`,
  `wyckoffPosition` and `orbitOf` (both point-group entry points) and `siteSymmetryOf`, `orbitOf` of
  `symcrys/plane` give the site symmetry of the most special element (a mirror, a rotation axis or
  point) within the tolerance of the direction or point, of equal ones the nearest, and set it onto
  it. Before, they measured how far an operation moved it, twice the distance for a mirror or a
  twofold axis, and the functions of a list of the plane measured otherwise than those of a key.
  Results change only within a factor 2 of the tolerance: `siteSymmetryOf(operations('4mm'),
[1, 1.00004, 3])` lies on the mirror y, x, z at the default tolerance, was the general position.
- The option `convention` is refused as any option a function does not know ("… takes the options
  …, not "convention""). `settings` and `findPointGroup` of `symcrys` and `symcrys/magnetic`, the
  functions that took a convention as an argument, count their arguments: a second argument of
  `settings` is refused with "settings takes one argument, not 2", a third of `findPointGroup` with
  "findPointGroup takes at most 2 arguments, not 3", and a string as the second argument of
  `findPointGroup` with the message for options that are not an object. The refusals of
  other names in a tensor specification keep their hint without a version: "The kind of a tensor is
  the field kind ('polar' or 'axial'), not parity", "('i' is 'even')", "('jk' is
  'symmetric-last-pair')"; an operation with a field `matrix` but no `cartesian` is refused with
  "its field matrix is the matrix W in the lattice basis" (#233). Only the messages change.
- **Breaking:** an operation record refuses a field it does not take, as options do (#273): a
  RangeError names the field and those the record takes,
  `Operation 0 has the unknown field "bogus" (it takes matrix, cartesian, timeReversal)`. The
  fields are `matrix`, `cartesian` and `timeReversal` in `symcrys` and `symcrys/magnetic`
  (`symcrys` takes `timeReversal: false` only, as before), and `changeOfCoordinates` also takes
  `translation`; `matrix` and `translation` in `symcrys/plane`. Before, another field was ignored,
  so that a misspelt one passed without notice where its field is optional: `timeReversl: true` was
  read as no time reversal by `siteSymmetryOf` and `orbitOf` of `symcrys/magnetic` (in a grey group
  the operations were then refused as not a group) and dropped from the result of its
  `changeOfCoordinates`; `translaton` was read as no translation by `changeOfCoordinates`; and in
  `symcrys/plane` any other field, `timeReversal: true` included, was ignored. A caller that passes
  records with fields of its own (a label, an index) passes `{ matrix, cartesian }`
  (`{ matrix, translation }`) instead; the records of `operations` pass as they are.
  `residualOperationsOf` returns the caller's records and keeps their other fields, as before. A
  matrix in place of a record is still refused for the field it lacks. In Python a record that lacks
  a key and has one that is no field of an operation is refused for that key, as in TypeScript. The
  parameters and angles of a cell name an unknown field in the same words,
  `the record of the parameters has the unknown field "d" (it takes a, b, gamma)`.
- **Breaking** (types only): `PlaneCellOperation`, the record of `residualOperationsOf` of
  `symcrys/plane`, has `timeReversal?: false`, as `CellOperation` of `symcrys`, so that an
  operation with `timeReversal: true` is refused by the type check too (#233). A record whose
  `timeReversal` is typed `boolean`, as `{ timeReversal: false }` in a variable without annotation,
  is refused as well; it is written `false as const` or typed `PlaneCellOperation`.

### Fixed

- `planeGroupOf` of `symcrys/plane` names the translation at fault when a list holds a translation
  besides the integer translations (#233): of a rectangular group not the centring (1/2, 1/2), which
  it may hold. Before, `cm` with (1/2, 0) added was refused for the translation x+1/2,y+1/2. The
  messages of the plane about a list that is not a group, or not in a conventional cell, say
  "modulo the integer translations" and "besides the integer translations", where they said "the
  lattice", which could be read as the centred lattice of `cm` and `c2mm`. Affected since 0.15.0.
- `symcrys/plane` sets a point near a symmetry element onto it by one projection, for a key
  (`siteSymmetry`, `orbit`, `wyckoffPosition`, `wyckoffDistances` without a basis) and for a list
  (`siteSymmetryOf`, `orbitOf`): a rotation point as the nearest doubles of its fractions, on a line
  parallel to an axis the fixed coordinate as the nearest double of its fraction and the other the
  caller's, on another line both moved by the same amount (#233). The two paths agree to the last
  bit from 0.16.1 on; in 0.16.0 a point within about 5·10⁻¹⁰ of an element stayed where it was in
  the list (0.16.1, "Fixed"). Before, `siteSymmetryOf` and `orbitOf` gave the point only up to
  rounding, a free coordinate included (`pm`, (0.001, 0.3): (0, 0.30000000000000004)), and the key
  changed the free coordinate on the lines through the centring of `cm` and `c2mm` (`cm`, (0.501,
  0.002): (0.5, 0.0020000000000000018)). Other points and distances of the key may change by 1 ulp.
  Affected since 0.11.0 (the key) and 0.15.0 (the lists).
- `isEnantiomorphicOf` (Python `is_enantiomorphic_of`), in `symcrys` and `symcrys/magnetic`,
  closes the list into a group within the tolerance first, as `isCentrosymmetricOf` does, and
  refuses a list that generates no finite group with the same RangeError (#233). Before, it asked
  only whether each operation is proper and answered `true` for a rotation by 0.1 rad, contrary to
  the entries of 0.10.1 and 0.15.0, which counted it among the functions that close the list. A
  list that `isCentrosymmetricOf` accepts is answered as before, crystallographic or not. Affected
  since 0.6.0 (as `isChiralOf` up to 0.10.0).
- A list of operations that is not a group names a missing product of an operation with itself
  as its square, "the square of operation 1", in the point groups and in the plane (for a point
  and, by the linear parts, for a direction or an edge) (#233). Before, it said "the product of
  operations 1 and 1". Affected since 0.15.0.
- `residualOperationsOf` of `symcrys/plane` refuses an operation whose `timeReversal` is not
  `false` (#233): the plane has no time reversal. Before, it returned such an operation if it kept
  the metric. Affected since 0.13.0.
- `changeOfCoordinates` names an operation in its messages by its index counted from 0, as every
  other message does (#233). Before, the first operation was "operation 1". Affected since 0.12.0.

- `changeOfCoordinates` allows a denominator of P up to the largest q with q³ · tolerance ≤ 1, the
  same in both languages, with the tolerance read as written (a tolerance of seven significant
  digits or fewer above 5 · 10⁻²³, and one within 4 ε of 1/q³ is read as 1/q³) (#233). Before, the bound
  ⌊tolerance^(−1/3) + 10⁻⁹⌋ came out one too small below a tolerance of about 6 · 10⁻¹⁹ (an entry
  such as 1/2000000 at 1.25 · 10⁻¹⁹ was refused), and one too large for a tolerance written just
  above 1/q³ (0.03703703704, 1/27 rounded up, carried 3). The bound is now decided by the product
  q³ · tolerance, which rounds alike in every engine. Affected since 0.15.0.

- `latticeBasis` refuses the names of `Object.prototype` (`'toString'`, `'constructor'`,
  `'__proto__'`) as unknown keys (#233). Before, they were taken for the name of a crystal family,
  and the message named a function or `{}` as the key to use. Affected since 0.15.0.

- `siteSymmetryOf` and `orbitOf` of `symcrys/plane` with the empty list give a coordinate just
  below 0 (such as −10⁻¹⁷) as 0, in [0, 1) as documented and as with any group (#233). Before, they
  gave 1. Affected since 0.15.0.

- A name of `Object.prototype` (`'toString'`, `'constructor'`, `'__proto__'`) is refused as an
  unknown value with the message for any other one (#233): as the time parity or the intrinsic
  symmetry of a tensor (before, the message gave a spelling of symcrys 0.10 for it; affected since
  0.11.0), and as the centring of a cell in `cellTransformation` (before, the message asked for an
  index of the cell; affected since 0.14.0).

- Python: a process made by `fork` while another thread called the package could not call it: the
  child inherited the lock of the engine as held, and its first call waited forever (#240). A fork
  now waits for the call to end, so that the child gets the lock free; a fork that cannot wait (from
  a signal handler during a call of its own thread, or interrupted while it waits) gives the child a
  new engine and leaves the parent's lock alone. Affected since the Python package (0.5.0).

- Python: a TypedDict with optional fields says at run time which keys are required (#239).
  Before, under the modules' `from __future__ import annotations`, `__required_keys__` listed every
  field (`IdentifiedPointGroup` had `{'key', 'setting'}`), and `typing.get_type_hints` raised a
  NameError for `NotRequired` on Python 3.10. Such a TypedDict is now a private base class of its
  required fields and the class itself with `total=False` for the optional ones, so its required
  fields come first in `__annotations__`. Affected since the TypedDicts were generated (0.11.0).

- `toVoigt` and `fromVoigt` refuse a tensor whose components differ from their partners by exactly
  the tolerance (relative to the largest component), as every other comparison does: two numbers
  are equal when they differ by less than the tolerance. Before, such a tensor was taken. Affected
  since `toVoigt` and `fromVoigt` were added (0.12.0).

- Python: input whose conversion would change its meaning is refused with a SymcrysError, checked
  on the raw input before it is converted (#237). Before, it gave an answer:
  - two keys that name one field (`{"time_parity": "odd", "timeParity": "even"}`): the later key
    won, so the order of insertion decided whether a tensor was allowed; now an error that names
    both keys; a key that is not a string is refused by name;
  - a masked array: the masked values were used; an array without masked values is taken;
  - an integer beyond 2⁵³ − 1 in a list of floats was rounded;
  - `np.longdouble(1)` raised a RecursionError; a numeric NumPy scalar is now taken if it is
    exactly a double or an integer, and refused otherwise, as is an array of long doubles that a
    double would round, also from an object with `__array__`; `np.timedelta64` and
    `np.datetime64` are refused;
  - an empty array of the wrong shape, such as `Operations` of shape (3, 0, 4), was the group 1;
  - a stack of matrices of digit strings was read as numbers; a stack of matrices of dtype object
    is refused too, as every other array of numbers of dtype object;
  - an empty boolean mask passed the length check of `Operations`;
  - `to_voigt` flattened a tensor of the shape (1, 9) or (1, 3, 3); it takes the flat (3**rank,)
    or (3, …, 3).
  - a list nested deeper than an array has, or containing itself, now gives a SymcrysError.

- A group made exact from a caller's operations is checked before it is used (#241): its products
  and RᵀR within 10⁻⁹ per entry of its elements and of the identity, its elements distinct, and
  every operation of the caller within the tolerance of an element; otherwise a RangeError. Before,
  a list with large errors at a large tolerance could give a result that was no group of orthogonal
  matrices, or one with an operation twice:
  - of `23` with entries moved by up to 0.03 at the tolerance 0.09, `tensorFormOf` threw a plain
    Error (a fault of symcrys) and `pointGroupOf` returned `undefined`, as for a group that is not
    crystallographic;
  - of `-6m2` with entries moved by up to 0.02 at the tolerance 0.09, `tensorFormOf` gave no
    piezoelectric component (`-6m2` has one) while `allowsPropertyOf` said it was allowed.

  `pointGroupOf` and `isCentrosymmetricOf` now compute with the exact group, as `tensorFormOf`
  does; `pointGroupOf` of a new list costs about three to five times as much as before. Affected
  since `tensorFormOf` of a list was added (0.4.0).

- `wyckoffDistances` of `symcrys/plane` with an oblique basis of `p2` gave too large distances
  where the nearest lattice translate lay beyond the window searched (#238):
  `wyckoffDistances('p2', { point: [0, 0.49] }, { basis: [[1, 10], [0, 1]] })` gave 2.9411 for the
  position a (0.5001 is right) and 2.4495 for c (0.6325 is right). A point position is now sought
  in a reduced basis (Lagrange–Gauss), a line position among the family of its lattice translates. Affected since the option `basis` was added (0.11.0); the
  other plane groups were right for every basis that satisfies their cell restrictions.

- `siteSymmetryOf` and `orbitOf` (both point-group entry points, and `symcrys/plane` for a point)
  refuse a tolerance below the deviation of the given operations from the exact group they
  approximate, with a RangeError that names both numbers (#235). Before, such a tolerance gave a
  wrong site symmetry without an error: the identity fell out of it (`siteSymmetryOf` of the
  identity written as 1.000001 at the tolerance 10⁻⁸ gave no operation), and of `4mm` with errors of
  2·10⁻⁶ at the tolerance 10⁻⁶ none of the 8 operations fixing the fourfold axis was found. The list
  is made an exact group once and the direction tested against it, so the site symmetry is a
  subgroup and the images of `orbitOf` are unit vectors (they were off by up to 5·10⁻⁶). Affected since `orbitOf` was added (0.7.0) and `siteSymmetryOf` (0.11.0); in `symcrys/plane` since 0.15.0.
- Integers are computed exactly or refused (#236): every product and sum of indices and of the
  matrices W of a caller goes through checked arithmetic, and a value outside the safe integers is
  a RangeError, never a rounded number; the index functions name themselves in it. Before, values
  were rounded without an error:
  - `zoneAxis([1e8, 1e8 − 1, 0], [1e8 + 1, 1e8, 0])` reported parallel planes (it now throws; the
    exact axis [0, 0, 1] needs products beyond 2⁵³);
  - `planeToFourIndices([2⁵³ − 1, 2, 0])` gave i off by one;
  - `millerIndices('h+k-l,k,l', { h: 2⁵³ − 1, k: 2, l: 2 })` gave 9007199254740990, not …991;
  - in `symcrys/plane`, `orbitOf` and `siteSymmetryOf` rounded the image of a direction or an edge
    under a caller's matrix with large entries, and `pointGroupOf`, `orbitOf`, `siteSymmetryOf`
    and `describeOperationsOf` rounded products of such matrices (`pointGroupOf` threw a plain
    Error, a fault of symcrys, for a shear-conjugated sixfold rotation).
    Affected since these functions were added.
- An array with a hole (a sparse array) is refused with a RangeError (#236): as indices or a
  vector (`reduceIndices([1, , 3])` gave `[1, null, 3]`), as a row of a basis or a rotation, as the
  translation of an operation of the plane, and as a list of operations. On 0.15.0 such input threw
  a TypeError (`pointGroupOf`, `tensorFormOf`, `siteSymmetryOf`, `metricTensor`, `rotateTensor`) or
  was answered without the hole (`residualOperations`, `changeOfCoordinates`, and in
  `symcrys/plane` `describeOperationsOf` and `pointGroupOf`).
- Python: a key of a dict is turned into camelCase only if it is a snake_case name, ASCII lower-case
  words joined by single underscores (`unique_axis`); any other key is passed as it is, and the
  library refuses one it does not know under that name (#273). Before, every key was split at its
  underscores, so a misspelt key was read as a field (`rank_`, `unique__axis`, `unique_Axis` and
  `time_Parity` as `rank`, `unique_axis` and `time_parity`, without an error) or named otherwise in
  the message (`_rank` as "Rank", `__proto__` as "Proto"). A camelCase key (`uniqueAxis`) is taken as
  before. Affected since the Python package (0.5.0).
- `symcrys/plane` refuses `timeReversal` in an operation, `true` and `false` alike, since the plane
  has no time reversal (#273). Before, the field was ignored, and an operation with
  `timeReversal: true` was read as one without it. Affected since the plane took operations of a
  caller (`describeOperationsOf`, 0.10.0).

## [0.15.0] - 2026-11-27

The review of 0.14.0 (#200) carried out: library data are minimal and everything else is computed
(#201: Wyckoff positions, crystal forms, Seitz signs, Shubnikov symbols, black-and-white groups,
plane groups and their cells, cell transformations; the results equal print as before), wrong
input is refused instead of answered silently (#202–#206), every export is pinned for both
languages (#207), and the three entry points and the Python layer are consistent (#208): the plane
has the functions of a list of operations and `planeGroupOf`. Many changes break callers; each is
marked **Breaking** below, and the removed names are under "Removed".

### Added

- `symcrys/plane` is on par with the other entry points (#208): `planeGroupOf` names the plane
  group of a list of operations in a conventional cell (generators suffice, any origin with
  translations of denominator up to 12; setting 1
  if they are ITA's operations), `pointGroupOf` the plane point group of their linear parts;
  `siteSymmetryOf` and `orbitOf` take a list of operations with a point (modulo the lattice), a
  lattice direction `{ uv }` or an edge `{ hk }`; `siteSymmetry`, `wyckoffPosition` and `orbit`
  take the key of a plane point group with `{ uv }` or `{ hk }` (and the option `setting`);
  `settings` takes the key of a plane group; a Wyckoff position of a plane group has
  `siteSymmetryOperations`, the operations that fix its first doublet.

- `findPlaneGroup` reads the short symbols of International Tables (1952) still in common use:
  `pmm`, `pmg`, `pgg`, `cmm`, `p4m`, `p4g`, `p6m` (#208).
- `symcrys/magnetic` exports the keys of the three types of groups, `CRYSTAL_CLASS_KEYS`,
  `GREY_POINT_GROUP_KEYS` and `BLACK_WHITE_POINT_GROUP_KEYS`, and the types `GreyPointGroupKey`,
  `BlackWhitePointGroupKey` and `MagneticPointGroupKey`; `symcrys/plane` the
  type `PlanePointGroupKey` (#208).

- `findPointGroup` and the option `setting` read the symbols of ITC Vol. D Table 1.2.6.12 (p. 66)
  (#206): the grey groups with `1'` after the first position (`21'/m`, `41'/m`, `61'/m`) and `1'`
  alone for `11'`, and the cubic groups without the prime on the 3 (`m'-3`, `m'-3m`, `m'-3m'`), a
  spelling in common use. The table's `2'2'` is a misprint for `2'2'2` and is not read.

### Changed

- **Breaking:** `changeOfCoordinates` reads the origin shift p and the translations w as positions: a number
  that is a fraction to rounding (1/3 as 0.3333333333) is that fraction, another is taken as it is.
  Before, each was read as the simplest fraction within the tolerance, so that with `EPSILON`
  10⁻⁵ an origin shift 0.1234 became 29/235 and the coordinates moved by up to 10⁻⁵. P and the
  matrices W are read as before.
- **Breaking:** Unknown fields are refused in a tensor specification (`TensorSpec`; a misspelt `timeparity` was
  read as time-even), in the parameters of a cell (`latticeFromParameters`, both entry points) and
  in the angles of `isValidCell`, which takes the edges of a whole cell too.
- Python: a point, direction or face passed by position to `site_symmetry`, `wyckoff_position`,
  `orbit` (and in `symcrys.plane` `site_symmetry_of`, `orbit_of`) is a `SymcrysError` that names the keywords (`point=`, `uv=`, `hk=`; `hkl=`, `uvw=`,
  `cartesian=`), was Python's bare `TypeError`; messages write a record of fields as keywords
  (`point=`, was `{ point }`) and name the function, not the position of an argument in
  JavaScript; an array of zero dimensions as operations is a `SymcrysError`, was a `TypeError`.
- `OperationDescription` and `CartesianOperationDescription` of `symcrys` and `PointGroup` of
  `symcrys/magnetic` are interfaces, were type aliases of the same shape (#208); nothing changes for
  a caller that reads them.
- **Breaking:** `symcrys/plane`, in the names of the other entry points (#208): the `axis` of a reflection or
  glide reflection (`describeOperations`, `describeOperationsOf`, the lines of `symmetryElements`)
  is a record `{ lattice }`, was the bare vector; the point of a rotation or a line in
  `describeOperations` is `point`, was `location`; `planeGroup(key).centring` is
  `centringTranslations` and `planeGroup(key).origin` is `originSiteSymmetry`. In Python the point
  of `site_symmetry`, `wyckoff_position` and `orbit` is the keyword argument `point=`, as `hkl=` and
  `uvw=` in `symcrys`, was positional.
- **Breaking:** One result type for a group found or identified (#208): `findPointGroup` and `pointGroupOf`
  give `IdentifiedPointGroup` `{ key, setting? }` in every entry point (`PointGroupInSetting` is
  gone; `findPointGroup` always gives the setting), `findPlaneGroup` and `planeGroupOf`
  `IdentifiedPlaneGroup`, `findPlaneGroup` with `setting: 1` (`PlaneGroupFound` is gone).

- `tensorFormOf`, `allowsPropertyOf` and `allowedPropertiesOf` are faster on a new list of
  operations (#208): the group of the caller is made exact with flat arithmetic. 48 operations of
  m-3m in a general orientation: 2–5 ms in Node, was about 11 ms (0.9: 6–13 ms); forms
  unchanged up to rounding.
- **Breaking:** `toVoigt` and `fromVoigt` of `symcrys/magnetic` name their second parameter `spec`, as in
  `symcrys` (#208); in Python `symcrys.magnetic.to_voigt` and `from_voigt` take `spec=`, was
  `spec_or_name=`.
- `siteSymmetryOf` and `orbitOf` of `symcrys/magnetic` take operations with or without
  `timeReversal` (`DirectionOperation`), read as false when left out (#208); before,
  `siteSymmetryOf` was typed to require it. A given `timeReversal` that is not a boolean is a
  RangeError.
- **Breaking:** Python (#208): messages of `SymcrysError` are in Python's terms (`from_cell`, `time_reversal`,
  `None`, `True`, `factors=[…]`, was `fromCell`, `timeReversal`, `undefined`, `true`,
  `{ factors: […] }`); `change_of_coordinates(...)["operations"]` is a `TransformedOperations`
  record of arrays (`matrix`, `translation`), was a list of dicts, and can be passed back; `tensor_form(...)["relations"]` has the shape
  (3**rank − p, 3, …, 3) of the basis tensors, was (3**rank − p, 3**rank), so that
  `(r * t).sum() == 0`; an array of complex numbers is refused (was cut to its real part with a
  `ComplexWarning`), and so are integers beyond 2⁵³ − 1 in magnitude, in any argument (were
  rounded); `Cell` and `BravaisLattice`
  type the arguments of `cell_transformation`; `dir()` of the modules lists their public names.
- **Breaking:** `findPointGroup` refuses every Shubnikov symbol that `symbol()` writes without Shubnikov's own
  characters and that does not read as the same group in Hermann–Mauguin, with a RangeError that
  names both readings (#206): `6̅` (-3) was read as -6; `2̅` (-1) and the cubic `3/2`, `6̅/2`, `3/4`,
  `3/4̅`, `6̅/4` were not found. The overbar stays, as ITC Vol. D Table 1.5.2.3 and Shubnikov &
  Belov print it.
- **Breaking:** The default tolerance `EPSILON` is 10⁻⁵, was 10⁻⁶ (#204): operations rounded to 6 decimals, the
  usual output of files and other programs, now pass in any orientation (at 10⁻⁶, 21 of the 50
  settings of the 32 classes failed in the frame of symcrys, up to about 40 in general
  orientations); it is also spglib's default `symprec`. Results for exact
  input do not change; for a caller's numbers, values closer than 10⁻⁵ now count as equal.
- **Breaking:** `pointGroupOf` throws the RangeError of `tensorFormOf` where the tolerance is the problem (the
  operations close into no finite group), instead of returning `undefined`; `undefined` now means
  a finite group that is not a crystallographic point group (#204). The orthogonality error names the tolerance and the deviation it measured, and
  says to pass a larger tolerance for matrices with rounding errors.
- **Breaking:** A direction given to a function of a key names what it is (#202): `siteSymmetry(key, direction)`
  (both point-group entry points) and `wyckoffPosition(key, direction)` (`symcrys`) take a face `{ hkl }`, a
  lattice direction `{ uvw }` or a Cartesian vector `{ cartesian }`, as `orbit` takes `{ hkl }` or
  `{ uvw }`; a bare array is a RangeError. In Python the keyword `hkl=`, `uvw=` or `cartesian=`:
  `site_symmetry("6/mmm", uvw=[2, 1, 0])`. `orbit` refuses `{ cartesian }` and names `orbitOf`.
- **Breaking:** `latticeBasis(key, { setting })` replaces `latticeBasis(family)` (#202): the basis B of a point
  group in a setting, `cartesian` = B·W·B⁻¹, for every setting, rhombohedral axes and unique axis a
  included; for the monoclinic and triclinic classes a, b, c along x, y, z, the basis symcrys takes
  for their operations. `latticeBasis('cubic')` becomes `latticeBasis('m-3m')`, `'hexagonal'`
  `'6/mmm'`; the name of a family is a RangeError that names the key to take. The type
  `FixedAngleFamily` is no longer exported. `orbit` refuses fields other than `hkl` and `uvw`.
- **Breaking:** `symcrys/plane`: `siteSymmetry`, `wyckoffPosition`, `orbit` and `wyckoffDistances` take the
  point as `{ point: [x, y] }` (#202), named as in their results; in Python `wyckoff_distances`
  takes `point` as before, the other three the keyword `point=` (below).
- **Breaking:** `siteSymmetryOf` and `orbitOf` (both point-group entry points; in Python `site_symmetry_of`,
  `orbit_of`) take a point group given as all its operations, each once, and refuse a list that is
  not a group with a RangeError that says why: a missing product (time reversal included), an
  operation twice, no identity (#203). An empty list is the group 1, as for `tensorFormOf` and
  `pointGroupOf`; since 0.11.0 it was a RangeError.

### Removed

- **Breaking:** the types `PointGroupInSetting` (`symcrys`, `symcrys/magnetic`) and
  `PlaneGroupFound` (`symcrys/plane`): use `IdentifiedPointGroup` and `IdentifiedPlaneGroup`
  (above).
- **Breaking:** the type `FixedAngleFamily` and the form `latticeBasis(family)`: use
  `latticeBasis(key, { setting })` (above).
- **Breaking:** the fields `centring` and `origin` of a plane group and `location` of a plane
  description: `centringTranslations`, `originSiteSymmetry`, `point` (above).

### Fixed

- `orbitOf` (both point-group entry points) could disagree with `siteSymmetryOf` for a direction
  within the tolerance of a symmetry element: it merged images by their distance, which is not
  transitive, and split a coset (`orbitOf(operations('mmm'), [1, 4e-6, 4e-6])` gave four poles
  of 3, 3, 1 and 1 operations, where `siteSymmetryOf` gives multiplicity 2). The entries are now
  the cosets of the site symmetry of `siteSymmetryOf`, each image the direction set onto it and
  turned. Affected since `orbitOf` was added (0.7.0); the default tolerance 10⁻⁵ of this release
  widened the window tenfold.
- `orbit`, `siteSymmetry` and `wyckoffPosition` of a key refuse indices above (2⁵³ − 1)/3 in
  magnitude, whose images would leave the safe integers: `orbit('6/mmm', { hkl: [2**52 + 1,
2**52, 1] })` gave images rounded by 1. Affected since `orbit` was added.
- `symmetryElements` of `symcrys/plane` refuses a box that meets more than a million lines, as it
  refused one with more than a million rotation points: a long box of `cm` ran out of memory.
  Affected since the option `box` was added (0.11.0).
- `changeOfCoordinates` of `symcrys` refuses an operation with `timeReversal: true`, as every
  other function of that entry point does; in both entry points a `timeReversal` that is not a
  boolean is a RangeError. Before, the field was dropped without notice.
- `siteSymmetryOf` and `orbitOf` check every product of the list, not only those with a generating
  set: with a tolerance, a list could pass the check and miss a product that the site symmetry
  looks up. They check a list asked for many directions once (a list
  checked is remembered by its content): with the check that the list is a group, a call on 48
  operations took about 0.5 ms, ten times as long as in 0.14.0.
- `changeOfCoordinates` refuses an entry of P that is no fraction with a denominator of at most
  tolerance^(−1/3) (46 at 10⁻⁵) within the tolerance, such as cos 30° of a rotation, with a
  RangeError (#208). Before, such a P was read as nearby fractions, coordinates off by about the
  tolerance (a rotation by 30°), or failed with an error about safe integers (a general rotation).
  An entry that is a fraction to rounding is now that fraction at any tolerance: before, at a
  large tolerance 1/16 was read as the simplest fraction within it (1/9 at 0.05). Since 0.12.0.
- The functions of a point of the plane refuse a coordinate beyond 10⁶ in magnitude (#208): beyond
  about 2⁵² a double has no fractional part, and `orbit('p4mm', { point: [1e300, 0] })` gave the
  origin with its full site symmetry.
- `describeOperationsOf` (both point-group entry points) described a matrix far outside the
  tolerance as a crystallographic operation (#205): it checked only that the trace is an integer
  within 3·tolerance, which near 0° and 180° holds for matrices off by about 10⁻³ (a rotation by
  10⁻³ rad about [1,2,3] was the identity, one by 180° + 10⁻³ rad a twofold rotation). The matrix
  must now equal the operation of its description within three times the tolerance, the factor of
  the trace test. Affected since the
  function was added (0.7.0).
- The functions that close a list of operations into a group (`pointGroupOf`, `tensorFormOf`,
  `allowsPropertyOf`, `allowedPropertiesOf`, `isCentrosymmetricOf`, `isEnantiomorphicOf`) accepted
  a closure that held near copies of one operation, which matrices with rounding errors above the
  tolerance produce: `allowedPropertiesOf` of mm2 in a general orientation rounded to 5 decimals
  at the tolerance 10⁻⁵ lacked `'gyrotropic'`, and `pointGroupOf` returned `undefined` (#204).
  They now refuse it with a RangeError that says to pass a larger tolerance. Affected: `pointGroupOf`
  since it was added, the other functions since they close a list within the tolerance (0.11.0);
  at the default 10⁻⁶ such input mostly failed the orthogonality check instead.
- `siteSymmetry(key, direction)` and `wyckoffPosition(key, direction)` read the direction as a
  Cartesian vector, so ITA's lattice indices gave a wrong answer without an error: the lattice
  direction [210] of 6/mmm lies on a twofold axis (position c, multiplicity 6), but `[2, 1, 0]` gave
  position f, multiplicity 12 (#202). Affected since 0.3.0 (`wyckoffPositionOf`, named
  `wyckoffPosition` since 0.11.0) and 0.11.0 (`siteSymmetry` of a key): results for Cartesian
  vectors were right; lattice indices passed as a Cartesian vector were wrong where B·u (for a face
  B⁻ᵀ·h) has another site symmetry than u itself, which happens only with hexagonal or
  rhombohedral axes.
- `siteSymmetryOf` and `orbitOf` answered a list that is not a group, such as the generators of a
  group, without an error: `siteSymmetryOf(generators('4/mmm'), [1, 0, 0])` gave no operation at all
  and the multiplicity 4, `orbitOf(generators('4/mmm'), [1, 2, 3])` 4 poles instead of 16 (#203).
  So did a list with an operation twice, and in the magnetic API a list closed in its matrices but
  not in time reversal (`1`, `1'`, `2`: multiplicity 1.5). Affected: the site symmetry of a list
  since 0.3.0 (`siteSymmetry(operations, direction)`, named `siteSymmetryOf` since 0.11.0) and
  `orbitOf` since 0.7.0; results for a whole group, each operation once, were right.

## [0.14.0] - 2026-11-26

Changes between the cells of a lattice (#120) and the positions and edge forms of the plane point
groups (#81). One breaking change (#194): results name their content in crystallographic terms and
the sources are cited in the documentation, which changes `TENSOR_PROPERTIES`, `CRYSTAL_FORM_TYPES`,
the plane `origin` and a parameter name of `millerIndices` (below, "Changed"). Beside the API: the
documentation site keeps the pages of each release (#57), with a browser example (#65); API reports
of the three entry points (#56, #190); a coverage report of the tests and consistency tests under
changes of unit, basis and setting (#69); internal names by content and plain citations in
`references/` (#194).

### Added

- The Wyckoff positions and edge forms of the ten plane point groups (#81), in `symcrys/plane`:
  `wyckoffPositions(key, { setting })` takes the key of a plane point group (each position with its
  coordinate doublets, `millerIndices` and `siteSymmetryOperations`), and `crystalForms(key,
{ setting })` gives the edge forms, the crystal forms of a two-dimensional crystal, with
  `CRYSTAL_FORM_TYPES` of the ten kinds (`'single-edge'` … `'dihexagon'`); from ITA 2016
  Table 3.2.3.1. In Python `symcrys.plane.wyckoff_positions`, `crystal_forms` and
  `CRYSTAL_FORM_TYPES`.
- `cellTransformation(bravaisLattice, fromCell, toCell)` (#120): the transformation matrix P from
  one cell of a lattice to another, for `changeOfCoordinates`: the monoclinic cell choices and unique
  axes, the six orthorhombic settings, the primitive cells of I- and F-centred lattices, the C- and F-centred
  tetragonal cells, the orthohexagonal and triple cells of a hexagonal lattice, and the rhombohedral,
  triple hexagonal (obverse, reverse) and monoclinic cells of a rhombohedral lattice, from the
  matrices of ITA 2016 Table 1.5.1.1, any two cells of a lattice joined exactly; with the types
  `BravaisLattice`, `Cell` and `OrthorhombicSetting`. In `symcrys` and `symcrys/magnetic`, in Python
  `cell_transformation`, the cells as dicts.
- Documentation site: versioned pages from this release on (#57). The newest release stays at
  the root, each MINOR keeps its newest PATCH under `/X.Y/` (e.g. `/0.14/`), and a menu in the
  sidebar opens the same page in another version.
- The shapes that the crystallographic API accepts have names, the names of the same notions in
  the magnetic API (#190, Thomas, 2026-11-25): `symcrys` exports `CartesianOperation` (an
  operation read by its Cartesian matrix, `timeReversal: false` accepted); its `CellOperation`
  has the optional `timeReversal?: false` and its `TensorSpec` the optional `timeParity?: 'even'`,
  which the functions accepted before; in Python `TensorSpec` has `time_parity`. `symcrys/magnetic`
  exports `Hkl`, as `symcrys` does. Types only, no change of behaviour.

### Changed

- **Breaking** (#194): results describe their content in crystallographic terms, and the sources
  are cited in the documentation. An entry of `TENSOR_PROPERTIES` is `{ spec, description }`; the
  source of each definition is in its documentation and in docs/conventions.md, "Named properties"
  (formerly the field `source`). `CRYSTAL_FORM_TYPES` is a record by key, the first usual
  name of a form in lower case with hyphens (`'pedion'`, `'tetragonal-prism'`), with `name`,
  `faces` and `eigensymmetry` (formerly a list in ITA's numbering, with a field `number`); `CrystalForm.formType` is that key
  (`'ditetragonal-pyramid'`, formerly 12), and the type `CrystalFormTypeKey` lists the 47 keys.
  `planeGroup(key).origin` of `symcrys/plane` is the site symmetry of the origin (`'2..'` for
  `p2mg`, `'1'` for `p1`; formerly ITA's sentence `'at 2 1 g'`). The first parameter of
  `millerIndices` is named `indices`, in Python too (`printed=` becomes `indices=`).

## [0.13.0] - 2026-11-25

Work on the open issues before 1.0: `residualOperations` for the plane (#119), faster calls for
lists of operations (#100) and a cleaner inside (#101), no breaking change. Beside the API: a guide
page for the plane groups on the site; further print checks of the property tensors (Newnham,
_Properties of Materials_, 2005: piezoelectric, gyration, pyroelectric, dielectric, elastic,
pyromagnetic, magnetoelectric and piezomagnetic matrices) and of the four-index symbols (Frank,
_Acta Cryst._ 18, 862, 1965); the API decisions of #110 and #115 documented ("Indices and
numbering" in the conventions).

### Added

- `residualOperations` in `symcrys/plane` (#119): the operations of a list whose matrix W keeps the
  metric of a plane cell, WᵀGW = G, as in the other entry points; in Python
  `symcrys.plane.residual_operations`, which keeps the rows of the caller's `Operations`. Type
  `PlaneCellOperation`.

### Changed

- Faster calls for lists of operations (#100): `tensorFormOf`, `allowsPropertyOf` and
  `allowedPropertiesOf` keep the groups of the last 64 lists of operations (and `tensorFormOf` the
  forms), so a list passed again (as in a Python loop) costs no closure again;
  `allowsPropertyOf` and `allowedPropertiesOf` read the dimension of the invariant space from the
  trace of the group average instead of computing the full form; `rotateTensor` contracts one index
  at a time, about seven times faster at rank 4. The results are the same, except that
  `rotateTensor` for a rotation with entries other than 0 and ±1 (a hexagonal or trigonal operation,
  or a general rotation) may differ in the last bits (the
  sums are taken in another order, a relative difference of the order of 10⁻¹⁵), and that it gives
  0 where it gave −0 (a zero component of an axial tensor under an improper rotation; visible only
  with `Object.is` in TypeScript).
- Two comparisons with a fixed internal tolerance now follow the one convention of the library,
  "strictly below counts as equal or zero" (#101): `residualOperations` takes an entry of `matrix`
  as an integer when it lies less than 10⁻⁹ from it (before: at most 10⁻⁹), and the row reduction of
  the tensor forms eliminates an entry of 10⁻¹² too (before: only above). A result differs only for
  an input exactly on these bounds.

### Fixed

- `residualOperations` (both point-group entry points) names itself in the error for a basis that is
  not a finite, non-singular 3 × 3 matrix; since 0.8.0 the message named `metricTensor`.
  The check itself is unchanged.

## [0.12.0] - 2026-11-25

The completion of the ITC content planned in #126 and #137 (part I): the plane groups get the lookups
and lists of the other entry points and their lattices and cells, all three entry points the change
of the coordinate system of ITA 2016 § 1.5, the point-group entry points Voigt's notation with ITC's
factors and Shubnikov's symbols. Two breaking changes: `changeOfAxes` is replaced by
`changeOfCoordinates` (migration under "Removed"), and `findPointGroup` refuses a symbol with a
character that only Shubnikov's notation writes ("Changed").

### Added

- **`symcrys/plane`: lookups and lists** (#97, #137 F4): `isPlaneGroupKey`, `isPointGroupKey`,
  `planeGroups()`, `pointGroups()`, `findPlaneGroup(symbol)` (the key or the full symbol, spaces
  ignored: `findPlaneGroup('p 1 m 1')` gives `{ key: 'pm' }`) and `findPointGroup(symbol)` (`'31m'`
  gives `{ key: '3m', setting: 2 }`), as in the other entry points; `{ setting }` takes the symbol of
  a setting too (`{ setting: '31m' }`). Types `PlaneGroupFound`, `PointGroupInSetting`. Python:
  `is_plane_group_key`, `is_point_group_key`, `plane_groups`, `point_groups`, `find_plane_group`,
  `find_point_group` in `symcrys.plane`.
- **`symcrys/plane`: lattices and cells** (#119, #137 G5): `planeGroup(key)` gives `bravaisLattice`
  (`'mp'`, `'op'`, `'oc'`, `'tp'`, `'hp'`, ITA 2016 Table 2.1.1.1, p. 143) and `pattersonSymmetry`
  (as the headline of the group prints it, `'p2mm'` for `p2mg`); `pointGroup(key)` of a plane point
  group gives `laueClass` (the point group with the twofold rotation added, ITA § 3.2.1.1, p. 720);
  `cellRestrictions(system)` the restrictions of Table 2.1.1.1 on the cell parameters as data; and
  the cell functions for 2 × 2 bases, with the names of the other entry points:
  `latticeFromParameters({ a, b, gamma })`, `latticeParameters`, `metricTensor`,
  `reciprocalBasis`. Types `PlaneBravaisLattice`, `CellRestrictions`, `PlaneCellParameter`,
  `PlaneFixedAngles`, `LatticeParameters`, `Mat2`. Python: the same in `symcrys.plane`
  (`lattice_from_parameters(a, b, gamma)`).
- **`changeOfCoordinates`** (#120, #137 G2), in all three entry points (Python
  `change_of_coordinates(linear_part, *, origin_shift=None, points=None, directions=None,
planes=None, metric=None, operations=None, tolerance=None)`): the change of the coordinate system
  by the pair (P, p) of ITA 2016 § 1.5 (pp. 83–85), with det P < 0 allowed, for point coordinates,
  vector coefficients, Miller indices, the metric tensor and operations (W, w), and the inverse pair
  (Q, q); P, p and the operations are read each number as the simplest fraction within the tolerance
  and transformed exactly, so that every result can be passed back. It replaces `changeOfAxes`
  (below). Types: `CoordinateTransformation`, `CoordinateQuantities`, `CoordinateChange`,
  `InverseTransformation`, `AffineOperation`, `TransformedOperation` in each entry point.
- **`toVoigt` and `fromVoigt`** (#137 E3), in `symcrys` and `symcrys/magnetic` (Python `to_voigt`,
  `from_voigt`): a tensor with symmetric index pairs in Voigt's two-index notation and back, with
  ITC's factors (ITC Vol. D § 1.1.4.10, eq. (1.5.7.4)): one factor, 1 or 2, per contracted index pair
  (`{ factors: [2] }` for the piezoelectric d, `[1]` for second-harmonic generation, `[2, 2]` for s,
  `[1, 2]` for π), ITC's `[2]` by default for `'piezomagnetic'`; 6 components at rank 2, 3 × 6 or
  6 × 3 at rank 3, 6 × 6 at rank 4. Types `VoigtFactor`, `VoigtOptions`. In Python `to_voigt` takes a
  tensor of shape (3, …, 3) or flat, and `from_voigt` gives the shape (3, …, 3); in TypeScript a
  tensor is flat.
- **Shubnikov symbols** (#137 B4): `symbol(key, { form: 'shubnikov' })` in `symcrys` and
  `symcrys/magnetic` gives the symbol of ITC Vol. D Table 1.5.2.3 (`2̲:m̲` for `2'/m'`, `6̅/4` for
  `m-3m`), with combining characters for the overbar and the underline; a grey group, which ITC
  does not print, the symbol of its class, `·` and an underlined 1, as Shubnikov & Belov (1964) write
  it (`m·1̲`). `findPointGroup` does not read them, and refuses a symbol with the underline, `:` or
  `·` ("Changed").
- The type `PlaneOperationKind` of `symcrys/plane` (Python `symcrys.plane.PlaneOperationKind`), the
  `kind` of a plane operation description, named as `OperationKind` is in the other entry points.

### Changed

- **Breaking:** `findPointGroup` (both point-group entry points) refuses a symbol with a character
  that only Shubnikov's notation writes (the combining low line U+0332, `:`, `·` and the dot operators U+22C5,
  U+2219) with a RangeError (Python `SymcrysError`); up to 0.11 such a symbol was "not found"
  (`undefined`, Python `None`). A caller that passes text of unknown origin catches the error.
  Shubnikov symbols are written by `symbol(key, { form: 'shubnikov' })` but not read (#137 B4).

### Removed

- **`changeOfAxes`** and its result type `AxisChange` (Python `change_of_axes`), replaced by
  `changeOfCoordinates` (#120, #137 G2), which also takes det P < 0 (refused by `changeOfAxes`), an
  origin shift, points, the metric and operations, and cites ITA 2016 instead of 2006. It computes
  exactly with fractions: each entry of P is read as the simplest fraction within the tolerance
  (default 10⁻⁶; 0.6666667 is 2/3). P is rational in a change between lattice bases, as in ITA; an
  irrational P, which `changeOfAxes` inverted in floating point (a rotation by 30°), is read as
  nearby fractions, accurate to about the tolerance, and a much smaller tolerance can make the
  exact products leave the safe integers (a RangeError):

  | Up to 0.11                                    | From 0.12                                                                     |
  | --------------------------------------------- | ----------------------------------------------------------------------------- |
  | `changeOfAxes(P).direction` (Q = P⁻¹)         | `changeOfCoordinates({ linearPart: P }, {}).inverse.linearPart`               |
  | `changeOfAxes(P).direction` applied to [uvw]  | `changeOfCoordinates({ linearPart: P }, { directions: [uvw] }).directions[0]` |
  | `changeOfAxes(P).plane` (Pᵀ) applied to (hkl) | `changeOfCoordinates({ linearPart: P }, { planes: [hkl] }).planes[0]`         |
  | Python: `symcrys.change_of_axes(P)`           | `symcrys.change_of_coordinates(P, directions=…, planes=…)`                    |

### Fixed

- **Python: the key of a plane point group is `str`**, as every key in the three modules: the fields
  `PointGroup.key`, `PlaneGroup.point_group` (and the new `PointGroupInSetting.key`) of
  `symcrys.plane` were annotated as a `Literal` of the ten keys, in TypeScript's order, since 0.11.0
  (the TypeScript type was derived from the list of keys, and the declarations expand such a type).
  The values were right; a test now checks the annotation of every key.

## [0.11.0] - 2026-11-24

symcrys follows ITC only (#106, #121): the Birss convention is gone, the data are stored in the ITC
frame, and the API uses ITA's terms. Almost every application has to adapt its calls; the table
below lists every removed or renamed function, type, field and option, then the results that change
without a change of the call. The sections after it give each change with its reason.

### Migrating from 0.10

**Calls, types and fields** (TypeScript and JavaScript; the same in `symcrys/magnetic` where it has
the function):

| Up to 0.10                                                                                                      | From 0.11                                                                                     |
| --------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| option `convention` (`{ convention: 'itc' }`), type `Convention`                                                | drop it; `convention: 'birss'` is gone (#125)                                                 |
| `settings(key, 'itc')`, `findPointGroup(symbol, 'itc')`                                                         | `settings(key)`, `findPointGroup(symbol)`                                                     |
| `findPointGroup("m'm'm", 'birss')`, Birss's reading of `mm'm'`, `6'/mmm'`                                       | gone: a symbol names an ITC setting                                                           |
| `settings(key)[i].uniqueAxis` of an orthorhombic setting (`mm2`, `2'm'm`, `mm'm'`, …)                           | its `symbol` (`uniqueAxis` is only for the monoclinic settings)                               |
| `{ setting: 2 }` (index)                                                                                        | `{ setting: '312' }` (symbol; the indices changed, "Changed" below), or the index             |
| `operations(key)[i].matrix` (Cartesian)                                                                         | `operations(key)[i].cartesian`                                                                |
| `latticeOperations(key)[i].matrix`                                                                              | `operations(key)[i].matrix`                                                                   |
| `tensorFormOf([{ matrix: R }], …)`, also the other `…Of`                                                        | `tensorFormOf([{ cartesian: R }], …)`                                                         |
| `siteSymmetry(operations, direction)`                                                                           | `siteSymmetryOf(operations, direction)`; `siteSymmetry(key, direction, options)` is new       |
| `wyckoffPositionOf(key, x)`, also in `symcrys/plane`                                                            | `wyckoffPosition(key, x)`                                                                     |
| `pointGroup(key).chiral`, `isChiralOf`                                                                          | `pointGroup(key).enantiomorphic`, `isEnantiomorphicOf`                                        |
| `holohedry('trigonal')`, `holohedry(crystalFamily(system))`                                                     | `holohedry(latticeSystem)`: `'hexagonal'` or `'rhombohedral'`; `latticeSystems(key)`          |
| `wyckoffPositions(key)[i].coordinates` (first triplet)                                                          | `coordinates[0]` (the list of all printed triplets)                                           |
| `representative` of a Wyckoff position or crystal form                                                          | `faceNormal(basis, millerIndices(printed, { h, k, l }))`                                      |
| `zoneAxis(…) === null`                                                                                          | `zoneAxis(…) === undefined`                                                                   |
| description: `order`, kind `'mirror'`                                                                           | `n`, kind `'reflection'`                                                                      |
| tensor `{ parity, timeParity: 'i' \| 'c', intrinsic: 'ij' }`, type `TensorParity`                               | `{ kind, timeParity: 'even' \| 'odd', intrinsic: 'symmetric-first-pair' }`, type `TensorKind` |
| `intrinsic` `'jk'`, `'ij_kl'`, `'voigt'`                                                                        | `'symmetric-last-pair'`, `'symmetric-pairs'`, `'symmetric-pairs-exchangeable'`                |
| `SiteSymmetryOptions`, `OrbitOptions`, `PointGroupOfOptions`, `ResidualOperationsOptions`, plane `PointOptions` | `ToleranceOptions`                                                                            |
| `WyckoffOptions`                                                                                                | `SettingOptions & ToleranceOptions`                                                           |
| plane: `snapToWyckoffPosition(key, point)`, `SnappedPosition`                                                   | `wyckoffDistances(key, point, { basis })`, the snapping in the application                    |
| plane: `planeGroup(key).fullSymbol`, `.order`                                                                   | `symbol(key, { form: 'full' })` (`p 1 m 1`), `operations(key).length`                         |
| plane: setting `default`                                                                                        | `isDefault`                                                                                   |
| plane: description kind `'mirror'`, `'glide'`; `order`; `normal`                                                | `'reflection'`, `'glide-reflection'`; `n`; `axis`                                             |
| plane: `symmetryElements(key).rotations` (`RotationCentre`, `{ order, point }`)                                 | `rotationPoints` (`RotationPoint`, `{ n, point }`)                                            |
| plane: line `normal`, `segment`                                                                                 | `axis`, `point` (the line is not clipped; `{ box }` gives the translates)                     |
| plane: `asymmetricUnit(key).inequalities` (those of the edges)                                                  | `inequalities[e]` for `e` of `edges`; `inequalities` is the printed list                      |
| plane: `orbit(key, point)` (the points)                                                                         | `orbit(key, point).map((e) => e.point)`                                                       |

**Python** (besides the names above in snake_case):

| Up to 0.10                                                                           | From 0.11                                                                                                         |
| ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------- |
| keyword `convention=`                                                                | drop it (a `TypeError` now)                                                                                       |
| `lattice_from_parameters({"a": …, …})`, `is_valid_cell({"alpha": …, …})`             | `lattice_from_parameters(a, b, c, alpha, beta, gamma)`, `is_valid_cell(alpha, beta, gamma)`                       |
| `orbit(key, {"hkl": h})`                                                             | `orbit(key, hkl=h)` (or `uvw=`)                                                                                   |
| `operations(key)`: a list of dicts, `matrix` float64 Cartesian                       | `Operations`: `ops.cartesian` (n, 3, 3), `ops.matrix` (n, 3, 3) int64; `ops[i]` a dict                            |
| `lattice_operations(key)`                                                            | `operations(key).matrix`                                                                                          |
| `tensor_form(…)["basis"]` (p, 3**rank)                                               | (p, 3, …, 3); `.reshape(p, -1)` gives the old rows                                                                |
| `rotate_tensor(t, r, spec)`, always flat                                             | keeps the shape of `t` (flat or (3, …, 3)), takes stacks                                                          |
| `except SymcrysError` for every error                                                | `SymcrysError` (a `ValueError`) for wrong input, `SymcrysInternalError` (a `RuntimeError`) for a fault of symcrys |
| `symcrys.plane.Operation`                                                            | `symcrys.plane.PlaneOperation`                                                                                    |
| keyword arguments `find_point_group(hm=…)`, `holohedry(system=…)`                    | `symbol=`, `lattice_system=`                                                                                      |
| `angle_between_directions(basis, u=…, v=…)`, `angle_between_planes(basis, h=…, k=…)` | `direction1=`, `direction2=`; `plane1=`, `plane2=`                                                                |

**Results that change for the same call:**

- the indices of settings (`2`, `m`, `2/m`, `32`, `3m`, `-3m`, `-6m2`, `mm'm'`, `2'm'm` and the
  magnetic groups whose default was setting 2): the ITC default is setting 1;
- symbols of the magnetic API: eight short symbols (`32'`, not `32'1`; `321'`, not `3211'`), and
  Schoenflies `S6` instead of `C3i`;
- the axis of an operation in the hexagonal family: [1, 1, 0] and [2, 1, 0] (were their
  negatives), the sign of the Seitz symbol;
- plane groups: `wyckoffPosition`, `siteSymmetry` and `orbit` near an element within about the
  tolerance; `symmetryElements` gives each element once modulo the lattice; `asymmetricUnit` all
  printed inequalities; `planeGroup(key).origin` spaced as printed (`'at 2 1 g'`, was `'at 21g'`);
  the plane `describeOperationsOf` reads within 10⁻⁶ by default (was 10⁻⁹);
- `findPointGroup` reads more spellings (`m3m`, Schoenflies symbols) that gave `undefined`;
- wrong input throws a `RangeError` (was partly a `TypeError`, partly answered), also for an
  unknown option key; a tolerance of 0 or `null` is refused, and the orthogonality of operations
  is checked within at most 0.1;
- every result is frozen;
- tensor forms of operations with rounding errors and the site symmetry of a grey group at a large
  tolerance are fixed ("Fixed").

### Added

- `FaceIndices` and `DirectionIndices`: the types of the face and the direction that `orbit` takes
  (#121 step 12c), so that their fields are documented.

- **Faces with numbers** (#137 G3, G4, #110, #115, #121 step 11b): `millerIndices(printed,
{ h, k, l })` substitutes values into the Miller indices ITA prints (`'h,h,-2h,l'` with h = 3,
  l = 1 gives (3, 3, 1); i dropped for hexagonal axes), and `faceNormal(basis, hkl)` gives the unit
  normal of a face in a cell; in both entry points and in Python (`miller_indices`, `face_normal`).

- **Lattice systems** (#137 G1, #113, #121 step 11a): the type `LatticeSystem` with ITA's seven
  lattice systems (ITA 2016 Table 1.3.4.1, p. 39) and `latticeSystems(key)`, the lattice systems a
  class acts on: `['hexagonal', 'rhombohedral']` for a trigonal class, one otherwise; in both entry
  points and in Python (`lattice_systems`).

- `wyckoffDistances(key, point, { basis })` in `symcrys/plane` (Python `plane.wyckoff_distances`)
  (#137 F1, #108): the distance of a point to every Wyckoff position of a plane group, with the
  nearest point of each.

- **Monoclinic unique axis a** (#137 A5, #121 step 6c): the monoclinic classes and their grey and
  black-and-white groups get a third setting, unique axis a (`2 1 1`, `m 1 1`, `2/m 1 1`,
  `2' 1 1`, …), as ITC Vol. D prints it; its operations come from unique axis b by a′ = b, b′ = c, c′ = a
  (the column abc of unique axis a in ITA 2016 Table 1.5.4.4 is unique axis b so carried: C121 →
  B211), its Wyckoff positions and crystal forms likewise.
- **Rhombohedral axes** (#111, #121 step 6c): every trigonal group gets a setting with rhombohedral
  axes, as the last setting: `3` and `-3` (setting 2), `32`, `3m`, `-3m` (setting 3, symbols `32`,
  `3m`, `-3m`, full `3 2`, `3 m`, `-3 2/m`), their grey groups, and the black-and-white groups `-3'`,
  `32'`, `3m'`, `-3m'`, `-3'm'`, `-3'm` (Thomas, 2026-11-23). The operations are numbered as ITA prints
  them for rhombohedral axes (from the selected generators of R3, R-3, R32, R3m, R-3m); the lattice
  operations, orbits, symmetry directions ([111]; [1-10], [01-1], [-101]), Wyckoff positions and
  crystal forms are those of ITA Table 3.2.3.2 for rhombohedral axes (pp. 753–759). The axes are the
  obverse ones in the hexagonal cell of setting 1 (ITA 2016 Table 1.5.1.1, p. 78, the matrix Q of R₁ obverse), so the Cartesian
  operations equal those of setting 1: `pointGroupOf` names them setting 1. `findPointGroup('32')`
  gives the default, since `32` is the key; choose the setting by its index or by the axes,
  `{ axes: 'rhombohedral' }` (#96, below).

- **Tolerant reading of symbols** (#96, #121 step 7b): `findPointGroup` (Python `find_point_group`)
  in both entry points reads every symbol `symbol()` writes, Schoenflies symbols included (`Oh`,
  `D4h(D2h)`, `C3i` and `S6` alike; they give the default setting), Birss's cubic symbols (`m3m`,
  `m'3m`), and the spellings of print and pasted text: the overbar as `−`, a combining overbar,
  `¯` after the digit, `bar3` or `\bar{3}`, the prime as `′`, `ʹ` or `’`, Unicode or LaTeX subscripts
  (`C₃ᵥ`, `C_{3v}`). The option `setting` reads the same spellings. A symbol that names several
  groups is a RangeError. Up to 0.10 a Schoenflies symbol, `m3m` or `Oh` gave `undefined`.

- `intrinsic: 'antisymmetric'` (rank 2, Jahn symbol {V²}) and `intrinsic: 'totally-symmetric'` (rank
  2 and above, [Vⁿ], e.g. SHG under Kleinman's condition) (#137 E2).

- The named property `'ferrotoroidic'` (#137 E4, #118), in the magnetic API: a spontaneous toroidal
  moment, a time-odd polar vector (Jahn symbol aV), allowed in 31 magnetic point groups, those for
  which ITC Vol. D (§ 1.5.8.1, footnote 3, p. 140) says that the magnetoelectric tensor need not be
  symmetric. `allowedProperties` of these groups lists it between `'ferromagnetic'` and
  `'magnetoelectric'`. The `source` of `'ferroaxial'` says that the term is not from ITC and cites
  Gallego et al. (2019) as well; its `description` names the vector the axial toroidal moment.

### Changed

- **The axis of an operation has the sign of its Seitz symbol** (#114, #107, #121): in
  `describeOperations` of `symcrys` and `symcrys/magnetic` the axis takes the direction of the
  operation's Seitz symbol (ITA 2016 Tables 1.4.2.1–1.4.2.3), as ITA names the operations. This
  changes the hexagonal family: the twofold axes and mirror normals 2₁₁₀, m₁₁₀ and 2₂₁₀, m₂₁₀ are
  [1, 1, 0] and [2, 1, 0] (were [−1, −1, 0] and [−2, −1, 0], the representatives of ITA Table
  2.1.3.1), with their Cartesian vectors. `symmetryDirections` keeps Table 2.1.3.1, so an axis and
  its direction may be opposite. The plane groups already had the Seitz signs; now tested.

- **Python: keyword arguments and tensor shapes** (#137 H2, #98, #121 step 12c): an object parameter
  is now its fields as arguments: `lattice_from_parameters(a, b, c, alpha, beta, gamma)`,
  `is_valid_cell(alpha, beta, gamma, *, min_volume_ratio=None)`, `orbit(key, *, hkl=None, uvw=None,
…)` (with typed overloads), where each took a dict, and so `miller_indices(printed, *, h=None,
k=None, l=None)` (new in this version).
  `tensor_form` and `tensor_form_of` give `basis` as (p, 3, …, 3), one tensor per parameter (was
  (p, 3**rank)), a scalar (rank 0) as (p,); `rotate_tensor` keeps the shape of the tensor, (3, …, 3)
  or flat (was always flat; a scalar comes back as `()`), and takes stacks of tensors and of
  rotations, broadcast as in NumPy; other shapes with 3**rank entries, such as (3, 9) at rank 3,
  which it took before, are refused.

- **Python: operations as a record of arrays** (#137 H1, #98, #121 step 12b): `operations`,
  `generators` and `residual_operations` return `Operations`, a frozen dataclass with `matrix`
  (n, 3, 3) int64 (was float64), `cartesian` (n, 3, 3) float64 and in `symcrys.magnetic`
  `time_reversal` (n,) bool; in `symcrys.plane` `matrix` (n, 2, 2) int64 and `translation` (n, 2).
  `ops[i]` and `for op in ops` give one operation as a dict, as the list did. Functions that take
  operations accept `Operations`, a list of dicts, and in `symcrys` an array of Cartesian matrices
  (n, 3, 3), which `symcrys.magnetic` refuses (it does not say which operations carry time
  reversal), except `site_symmetry_of` and `orbit_of`, which do not depend on time reversal. In
  `symcrys.magnetic` a dict without `time_reversal` is refused by the Python layer (there too, the
  two functions excepted), and `residual_operations` needs every field of the operations it keeps.

- **Python: the modules are generated from the TypeScript API** (#99, #137 H2, #121 step 12a):
  `symcrys`, `symcrys.magnetic` and `symcrys.plane` are written by `scripts/python-api.mjs`, with a
  TypedDict for every record a function returns (`PointGroup`, `WyckoffPosition`, `SiteSymmetry`,
  …) and a Literal type for every named union of strings (`CrystalSystem`, `LatticeSystem`, …), all
  in `__all__`. The values are as before (type, dtype and shape of every result checked over all
  keys and settings). Renamed: `symcrys.plane.Operation` is `PlaneOperation`, as in TypeScript.

- **`holohedry` takes a lattice system** (#137 G1, #113, #121 step 11a), not a crystal system, as
  ITA defines the holohedry: `holohedry('hexagonal')` is `6/mmm`, `holohedry('rhombohedral')` is
  `-3m`, and `holohedry('trigonal')` is an error. Before, `holohedry('trigonal')` gave `-3m` and the
  symmetry of the hexagonal lattice was read as `holohedry(crystalFamily('trigonal'))`, a crystal
  family passed as a crystal system.

- **The settings are numbered by ITC's rule** (#137 A4, #121 step 6b): the ITC default is setting 1;
  then, for the monoclinic groups, unique axis c; for the orthorhombic groups the further
  orientations in the column order of ITA (2016) Table 1.5.4.4 (abc, ba-c, cab, -cba, bca, a-cb);
  otherwise the other orientation. Up to 0.10 the numbers came from Birss's frame. The operations,
  symbols and tensor forms of a setting are unchanged; only its index is.

  | Groups                                                                                    | Up to 0.10                                           | From 0.11                                            |
  | ----------------------------------------------------------------------------------------- | ---------------------------------------------------- | ---------------------------------------------------- |
  | `2`, `m`, `2/m` and their grey and black-and-white groups                                 | 1 unique axis c, 2 unique axis b (default)           | 1 unique axis b (default), 2 unique axis c           |
  | `32`, `3m`, `-3m` and theirs                                                              | 1 `312`, 2 `321` (default)                           | 1 `321` (default), 2 `312`                           |
  | `-6m2` and its grey group                                                                 | 1 `-62m`, 2 `-6m2` (default)                         | 1 `-6m2` (default), 2 `-62m`                         |
  | `mm'm'`                                                                                   | 1 `m'm'm`, 2 `mm'm'` (default), 3 `m'mm'`            | 1 `mm'm'`, 2 `m'mm'`, 3 `m'm'm`                      |
  | `2'm'm`                                                                                   | `2'm'm`, `m2'm'`, `m'm2'`, `m'2'm`, `mm'2'`, `2'mm'` | `2'm'm`, `m'2'm`, `m2'm'`, `mm'2'`, `m'm2'`, `2'mm'` |
  | the other groups with two settings whose default was setting 2 (`32'`, `3m'`, `6'22'`, …) | default 2                                            | default 1, the other 2                               |

  Code that names a setting by its index should name it by its symbol, which does not change:
  `{ setting: '312' }`.

- **A setting can be given by its ITC symbol** (#123): `{ setting }` takes the index or the short or
  full symbol, spaces ignored; a symbol that several settings share gives the standard setting, and
  the options `axes` and `uniqueAxis` choose another (below).
- **The record of a setting** (#137 A3, C4): `uniqueAxis` only for the monoclinic settings (it
  went for `mm2` and the orthorhombic magnetic groups, where a setting is identified by its symbol),
  and `axes` (`'hexagonal'` or `'rhombohedral'`) for the trigonal settings.

- **An operation is `{ matrix, cartesian }`** (#137 A2, #94, #121 step 6d): `operations` and
  `generators` give each operation as ITA's matrix W in the lattice basis of the setting (`matrix`,
  integer; the coordinate triplets of ITA's general position are its rows) together with the
  orthogonal Cartesian matrix (`cartesian`), in the magnetic API with `timeReversal`. `matrix` so
  means W in every entry point, as in `symcrys/plane`. Up to 0.10 `matrix` was the Cartesian matrix.
  The functions that take operations from a caller and compute with Cartesian matrices
  (`pointGroupOf`, `describeOperationsOf`, `siteSymmetry`, `orbitOf`, `isCentrosymmetricOf`,
  `isChiralOf`, `tensorFormOf`, `allowsPropertyOf`, `allowedPropertiesOf`) read `cartesian` and
  refuse a record without it, with a hint if it has `matrix`; a record of `operations` passes as it
  is. `residualOperations` reads `matrix` and refuses a matrix that is not integer, which before gave
  a wrong answer without an error for a Cartesian matrix (#94). The values themselves are unchanged.
  `symcrys/magnetic` exports the type `CartesianOperation` (`{ cartesian, timeReversal }`), what the
  functions for a list of operations read.

  | Up to 0.10                                                      | From 0.11                                                        |
  | --------------------------------------------------------------- | ---------------------------------------------------------------- |
  | `operations(key)[i].matrix` (Cartesian)                         | `operations(key)[i].cartesian`                                   |
  | `latticeOperations(key)[i].matrix`                              | `operations(key)[i].matrix`                                      |
  | `tensorFormOf([{ matrix: R }], spec)`, also for the other `…Of` | `tensorFormOf([{ cartesian: R }], spec)`                         |
  | `residualOperations(latticeOperations(key), basis)`             | `residualOperations(operations(key), basis)`                     |
  | Python: `op["matrix"]`, `symcrys.lattice_operations(key)`       | `op["cartesian"]`, `symcrys.operations(key)` with `op["matrix"]` |

- **Symbols of the magnetic API as ITC Vol. D prints them** (#137 B2, B3, #121 step 7a):
  - the default setting of a grey or black-and-white group has its key as short symbol (for a
    black-and-white group as Vol. D Table 1.5.2.3 prints it): `symbol("32'")` is `32'`, not `32'1`;
    `symbol("321'")` is `321'`, not `3211'`. Eight groups change: `321'`, `3m1'`, `-3m1'`, `32'`,
    `3m'`, `-3m'`, `-3'm'`, `-3'm`, and their `settings`. The other settings keep their symbols, and
    the old ones still select the default setting. Their rhombohedral setting has the same short
    symbol, which selects the default; `{ axes: 'rhombohedral' }` selects it (#96, below);
  - Schoenflies symbols in `S6` instead of `C3i` (`S6(C3)`, `D3d(S6)`, `C6h(S6)`, `S6R`), as Vol. D
    writes them; the crystallographic API keeps ITA's `C3i`.

- **A symbol that several settings share gives the standard setting; `axes` and `uniqueAxis`
  choose another** (#96, #121 step 7b; Thomas, 2026-11-23): `{ setting: '2' }` gives unique axis b,
  `{ setting: '2', uniqueAxis: 'c' }` or
  `{ uniqueAxis: 'c' }` unique axis c; `{ axes: 'rhombohedral' }` the setting with rhombohedral axes.
  The new options `axes` (`'hexagonal'`, `'rhombohedral'`) and `uniqueAxis` (`'a'`, `'b'`, `'c'`), as
  ITA's headlines name the settings, are taken by every function with the option `setting` and by
  `findPointGroup` (Python `axes=`, `unique_axis=`). Spaces in a symbol carry no meaning.

- **Names of ITA** (#137 C1, C2, #121 step 7c):

  | Up to 0.10                                                          | From 0.11                                                                  |
  | ------------------------------------------------------------------- | -------------------------------------------------------------------------- |
  | `siteSymmetry(operations, direction)` (Python `site_symmetry`)      | `siteSymmetryOf(operations, direction)` (`site_symmetry_of`)               |
  | (none)                                                              | `siteSymmetry(key, direction, { setting, axes, uniqueAxis, tolerance })`   |
  | `wyckoffPositionOf(key, x)`, also in `symcrys/plane`                | `wyckoffPosition(key, x)`                                                  |
  | description `order`, kind `'mirror'`, plane kind `'glide'`          | `n`, `'reflection'`, `'glide-reflection'` (ITA 2016 Table 2.1.2.1, p. 145) |
  | `pointGroup(key).chiral`, `isChiralOf`                              | `enantiomorphic`, `isEnantiomorphicOf` (ITA § 3.2.2.1.3)                   |
  | plane `symmetryElements(key).rotations`, entries `{ order, point }` | `rotationPoints`, entries `{ n, point }`                                   |

  The lines of `symmetryElements` keep `kind: 'mirror' | 'glide'`, the names of the elements. The
  values are unchanged. Python follows by its fixed rules: `site_symmetry_of`, `site_symmetry`,
  `wyckoff_position`, `is_enantiomorphic_of`, the keys `enantiomorphic`, `n`, `rotation_points`.

- **One name for the axis, and smaller uniformity** (#137 C3, C4, #121 step 7d):
  - `symcrys/plane`: a reflection or glide reflection gives its axis, the normal of its line, as
    `axis` (was `normal`), in the descriptions and in the lines of `symmetryElements`, as the axis
    of an operation is named in the point groups; settings have `isDefault` (was `default`);
    `orbit` gives `{ point, operations }` per image (was the bare points); the `origin` of a plane
    group has its positions spaced as printed: `'at 2 1 g'` (was `'at 21g'`), `'at 2 m m'`, …;
  - `zoneAxis` gives `undefined` for parallel planes (was `null`);
  - every result is frozen, nested values included, and typed `readonly`: up to 0.10 the lists of
    `pointGroups`, `settings`, `allowedProperties`, `allowedPropertiesOf`, `residualOperations`, the
    results of `findPointGroup`, `rotateTensor`, the cell and the index functions could be changed
    by a caller;
  - parameter names: `angleBetweenDirections(basis, direction1, direction2)`,
    `angleBetweenPlanes(basis, plane1, plane2)`, `findPointGroup(symbol)`, also in Python.

- **Wyckoff coordinates as printed in full** (#137 C4, #121 step 7d): `coordinates` of a Wyckoff
  position of a crystal class (`wyckoffPositions`, `wyckoffPosition`) is the list of all coordinate
  triplets ITA prints for the position (Table 3.2.3.2), in printed order, as in `symcrys/plane`; up
  to 0.10 it was the first triplet as a string, which is now `coordinates[0]`. In Python a list of
  strings.

- **One tolerance contract** (#137 D1, #93, #121 step 8a):
  - one option type, `ToleranceOptions` (`{ tolerance }`), for every function that compares numbers
    a caller passes in; it replaces `SiteSymmetryOptions`, `OrbitOptions`, `PointGroupOfOptions`,
    `WyckoffOptions` (now `SettingOptions & ToleranceOptions`), `ResidualOperationsOptions` and the
    plane `PointOptions`; `EPSILON` (10⁻⁶) is exported by all three entry points (Python
    `symcrys.EPSILON`, `symcrys.magnetic.EPSILON`, `symcrys.plane.EPSILON`);
  - `tensorFormOf`, `isCentrosymmetricOf`, `isEnantiomorphicOf`, `allowsPropertyOf`,
    `allowedPropertiesOf`, `rotateTensor` and the plane `describeOperationsOf` take a `tolerance`
    (Python: the keyword `tolerance`); the plane `describeOperationsOf` reads translations and
    integer matrices within it, default 10⁻⁶ (was a fixed 10⁻⁹);
  - one check of the tolerance everywhere, with one message: a finite number above 0 and below 0.1
    (operations), 1 (directions), 1/2 (points) or 1 (`residualOperations`); `residualOperations`
    refused only negative values and took 0, now 0 is refused; `null` is refused everywhere (it
    took the default in some functions); comparisons are strict (`<`) everywhere;
  - the plane `describeOperationsOf` refuses a translation within the tolerance of two fractions;
  - `siteSymmetryOf`, `siteSymmetry`, `wyckoffPosition` and `orbitOf` check the orthogonality of
    the operations with their tolerance, at most 0.1 (was the tolerance for directions, up to 1).

- **Error types** (#137 D2, #92, #121 step 8b):
  - wrong input is a `RangeError` in every function of the three entry points, also where it was a
    `TypeError` from inside the library up to 0.10 (`null` or a number for a direction, a tensor
    specification, the parameters of a cell, a rotation or the options);
  - an options argument that is not a plain object (also a `Map`), and an option a function does
    not know (e.g. `{ uniqueaxis: 'a' }` for `uniqueAxis`), are RangeErrors; up to 0.10 an unknown
    option was ignored without notice;
  - wrong input that was answered is a RangeError: `findPointGroup` with a value that is not a
    string (was "not found"), `crystalFamily` with a value that is not a crystal system (returned
    the value), `isValidCell` with an angle that is not a finite number (was `false`; a finite angle
    outside (0°, 180°) still gives `false`), `siteSymmetryOf` and `orbitOf` with an empty list (gave
    multiplicity 0);
  - a direction, point, rotation or tensor must be an array of numbers; a typed array such as
    `Float64Array`, which the types never allowed, is refused;
  - a value in an error message is shown as it is (`NaN`, `1n`), and a BigInt or a value that
    contains itself no longer makes the message itself fail with a TypeError;
  - Python: `SymcrysError` (a `ValueError`) is raised for a `RangeError` of the library and for
    wrong input found by the Python layer; any other error of the library raises the new
    `symcrys.SymcrysInternalError` (a `RuntimeError`, also in `symcrys.magnetic` and
    `symcrys.plane`), so that `except ValueError` does not hide a fault of symcrys; `js_name` of a
    `SymcrysError` is `'RangeError'`; arguments of the wrong type (a ragged array, a string or
    complex numbers for a vector, a list for a mapping, an object JSON cannot write) raise a
    `SymcrysError` that names the argument, where NumPy's or Python's own error came before, and
    so does NaN.

- **The tensor specification in ITC's terms** (#137 E1, E2, #117, #121 step 9a):
  `{ rank, kind, timeParity, intrinsic }`; `kind` (`'polar'`, `'axial'`) replaces `parity`, and
  `timeParity` takes `'even'`/`'odd'` (were Birss's `'i'`/`'c'`); `intrinsic` takes
  `'symmetric-first-pair'`, `'symmetric-last-pair'`, `'symmetric-pairs'` and
  `'symmetric-pairs-exchangeable'` (were `'ij'`, `'jk'`, `'ij_kl'`, `'voigt'`). The type
  `TensorParity` is `TensorKind`. A specification with the names of 0.10 is a RangeError that
  names the new ones. Python: the keys `kind` and `time_parity`, and the same values.

- **One criterion for the position of a point in a plane group** (#137 F1, #108, #121 step 10a):
  `wyckoffPosition` of `symcrys/plane` decides by the distance of the point to a Wyckoff position,
  per lattice coordinate (up to 0.10 by the distance of its images, half as far at a mirror line),
  the most special position within the tolerance; `siteSymmetry` and `orbit` set the point onto
  that position and give its site symmetry and images, so the three agree. Results change for points
  whose distance to an element is comparable to the tolerance (the old criterion reached from about
  a third of it to beyond it, depending on the element), and the set point (`siteSymmetry().point`,
  `orbit`) changes near lines of the hexagonal groups, where it is now the nearest point of the line
  per coordinate rather than the mean of the images.

- **Symmetry elements and asymmetric unit of the plane groups as data** (#137 F2, F3, #110 items
  12, 13, #121 step 10b):
  - `symmetryElements(key)` gives each element once modulo the lattice, the centring included
    (p2: four twofold points, was nine, those in the closed cell [0, 1]²; cm: the lines 0,y and
    1/4,y), lines as a `point` and a direction; the field
    `segment`, the part of a line in the cell, is gone. `symmetryElements(key, { box })` gives all
    lattice translates that meet a box, the lines not clipped.
  - `asymmetricUnit(key)` gives all printed inequalities in printed order, also those that hold no
    edge (p3: x ≤ 2/3, y ≤ 2/3; up to 0.10 left out), the vertices, and the new field `edges`, per
    edge the index of the inequality that holds it (up to 0.10 `inequalities` was that list of
    edge inequalities).
  - Python: `symmetry_elements(key, box=…)`, the line field `point`; `asymmetric_unit` with
    `edges`.

- **`symbol` for plane groups** (#137 F4, #97, #121 step 10c): `symbol(key, { form })` of
  `symcrys/plane` takes the key of a plane group too, the short symbol (the key) or in the form
  `'full'` the full symbol with its positions separated by spaces (`p 1 m 1` for `pm`, as the
  other entry points write full symbols); a plane point group gives `3 m 1` in that form. Python:
  `plane.symbol(key, form=…)`.

### Removed

- The field `representative` of `wyckoffPositions`, `wyckoffPosition` and `crystalForms` (#137 G3,
  G4, #121 step 11b): the face with h, k, l = 3, 2, 1 (1, 2, 3 for the cubic forms with the condition
  |h| < |l|) and its Cartesian normal. Its normal was that of a, b, c along x, y, z for the
  monoclinic and triclinic classes, not the pole of any real cell with free angles. Now
  `faceNormal(basis, millerIndices(printed, values))` with the caller's cell and values; values
  that meet a printed condition are the caller's to choose.

- The field `fullSymbol` of `planeGroup` (`symcrys/plane`; Python `plane_group(key)["full_symbol"]`)
  (#137 F4, #121 step 10c): the full symbol is `symbol(key, { form: 'full' })`, with spaces.

- `snapToWyckoffPosition` of `symcrys/plane` (Python `snap_to_wyckoff_position`) and its result type
  `SnappedPosition` (#137 F1, #108): replaced by `wyckoffDistances(key, point, { basis })`, which
  gives for every Wyckoff position the nearest point and the distance (per lattice coordinate, or
  Euclidean with a basis), on which an application builds its own snapping, e.g. the most special
  position within a radius.

- **`latticeOperations`** (Python `lattice_operations`), in both entry points (#121 step 6d): its
  matrices are the `matrix` of `operations`, index for index.
- **`planeGroup(key).order`** in `symcrys/plane` (#137 C2, #121 step 7c): it was the number of
  `operations` (the multiplicity of the general position), not the order of a group; use
  `operations(key).length`.

- **The Birss convention** (#110, #121 step 5): symcrys follows ITC only. The option `convention`
  goes from every function (`operations`, `generators`, `symbol`, `describeOperations`,
  `symmetryDirections`, `latticeOperations`, `orbit`, `tensorForm`, `wyckoffPositions`,
  `wyckoffPositionOf`, `crystalForms`), and so do the second argument of `settings` and
  `findPointGroup` and the type `Convention`; in Python the keyword and argument `convention`. In
  TypeScript and JavaScript an options object that still has `convention`, or a second argument of
  `settings` or `findPointGroup`, throws a RangeError that names this change, so that a caller
  asking for Birss's presentation is not answered in ITC's without notice; in Python the removed
  keyword raises a `TypeError`. Results in the ITC convention are unchanged. The behavioural pins of
  the Birss convention against birss-app last exist in 0.10.1 (`birssApp.pins.json`), for birss-app
  to take over (#125).

  | Up to 0.10                                                                                                                             | From 0.11                                                                                                                                            |
  | -------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
  | `operations(key, { convention: 'itc' })`, also for the other functions                                                                 | `operations(key)`: drop the option                                                                                                                   |
  | `settings(key, 'itc')`, `findPointGroup(hm, 'itc')`                                                                                    | `settings(key)`, `findPointGroup(hm)`                                                                                                                |
  | `import type { Convention } from 'symcrys'`                                                                                            | drop the import                                                                                                                                      |
  | Python: `symcrys.operations(key, convention="itc")`, `symcrys.settings(key, "itc")`                                                    | `symcrys.operations(key)`, `symcrys.settings(key)`                                                                                                   |
  | `convention: 'birss'` (Python `convention="birss"`): Birss's default setting, symbols, order of the operations, generators, axis signs | gone; Birss's presentation is the application's (birss-app, #125). The frames of the two books: docs/conventions.md, "Birss as a second print check" |
  | `findPointGroup("m'm'm", 'birss')` and the reading of `mm'm'`, `6'/mmm'` as Birss symbols (#46)                                        | gone: a key gives the ITC default setting                                                                                                            |

### Fixed

- **Tensor forms of operations with rounding errors** (#89; wrong since 0.4.0, when `tensorFormOf`
  came): operations rounded to 6 decimals (√3/2 as 0.866025), as files and other programs give
  them, were accepted and gave too many free parameters (13 instead of 6 for the piezoelectric
  tensor of `3`), without an error. The operations are now closed into a group within the
  tolerance and made exact first, and the form is that of the exact group; `allowsPropertyOf` and
  `allowedPropertiesOf` read them in the same way (docs/conventions.md, "Tolerances"). Such
  operations need a `tolerance` of about ten times their rounding (10⁻⁵ for 6 decimals): with the
  default they now throw a RangeError that says so, where they gave an answer before, with too many
  free parameters for a tensor form; the same holds for `isCentrosymmetricOf`.
- **Site symmetry of a grey group at a large tolerance** (#133; wrong since 0.6.0, which brought the grey groups): the products of
  the fixing operations were looked up by their matrix alone, so the copy without time reversal
  was always found, and the result could be no subgroup (15 of the 24 operations of `6mm1'` at
  tolerance 0.7). Products are now whole operations.

## [0.10.1] - 2026-11-22

### Fixed

- `tensorFormOf` (Python: `tensor_form_of`) could name the wrong free parameters and give wrong
  relations for operations with float noise that pass its orthogonality check: it read each
  parameter as the first non-zero entry of a basis row, while noise too small to be a pivot stayed
  in the rows. 4mm with a noise of 10⁻⁹ on every entry gave the parameters xxx, zxx, zzz instead of
  xxz, zxx, zzz, and with 2·10⁻⁸ the same parameter twice. Wrong since 0.4.0; the parameters are
  now the pivots of the reduction (#88). Exact operations, `tensorForm` and the named properties
  were not affected. Too many parameters can still come out for operations rounded to 6 decimals and
  for groups in an exactly rotated frame (#89).
- `siteSymmetry` kept the products of a list by the identity of the array, so a caller that changed
  its list in place got products of the old contents: a wrong site symmetry or a RangeError. Wrong since 0.3.1; the products are now kept for one call (#90). The
  Python package was not affected.
- `siteSymmetry` throws a RangeError instead of returning a result that is not a group when the
  operations fixing the direction do not settle, which happens only for a tolerance far too large
  (e.g. 6221' at 0.99 gave 10 of 24 operations); the closure of a list of operations that generates
  no finite group (`tensorFormOf`, `isCentrosymmetricOf`, `isChiralOf`, the property functions) throws a RangeError
  that names the input, instead of a plain `Error` naming an internal function (#91).
- Python: NaN or infinity in an argument raises `SymcrysError` ("must be finite") instead of the
  engine's "unexpected token: 'NaN'"; an array of matrices, or a list of matrices, passed as
  operations raises `SymcrysError` saying what is expected instead of "cannot read property '0' of
  undefined" (#92).
- `TENSOR_PROPERTIES`: the `source` of `'piezoelectric'`, `'magnetoelectric'` and `'piezomagnetic'`
  cites the sections of ITC Vol. D in which the equations stand (§ 1.1.4.10.1, § 1.5.7, § 1.5.8)
  (#118).
- Documentation: `"3'2'"`, which is no magnetic point group, is now `"32'"` (Two readings of a key);
  Birss prints full symbols for six classes, contrary to what the conventions said; further stale
  statements (#129, #130).

## [0.10.0] - 2026-11-22

### Added

- `snapToWyckoffPosition(key, point, { tolerance })` in `symcrys/plane` (Python
  `snap_to_wyckoff_position`): snaps a point onto the most special Wyckoff position within the
  tolerance of it, by its distance to the position, and returns the position with the point on it,
  for applications that let a dragged point snap (#85).
- `describeOperationsOf(operations)` in `symcrys/plane` (Python `describe_operations_of`): any list of
  operations of the plane described as `describeOperations` describes those of a group, for
  products, operations shifted by lattice translations or the operations of a site symmetry (#84).
- A field `normal` for each mirror and glide line, in the descriptions of the operations and in the
  lines of `symmetryElements`: the symmetry direction of the line in the lattice basis, as in ITA
  Table 2.1.3.1, tested against that table and the printed full symbols of the 17 plane groups (#84).

### Changed

- `siteSymmetry` and `wyckoffPositionOf` of `symcrys/plane` are several times faster at special
  positions (in Node about 5 to 10 times at the 4-fold point of p4mm), from a group table per plane
  group, computed once, on which the closure of the site symmetry works, and from parsing the
  printed coordinates of the Wyckoff positions once (#86). Results are unchanged.

## [0.9.0] - 2026-11-22

### Added

- A third entry point, `symcrys/plane` (Python: `symcrys.plane`), for the 17 plane groups and the
  10 plane point groups, in the lattice basis, after ITA (6th ed., 2016) Chapter 2.2 and Table
  3.2.1.1 (#31): `PLANE_GROUP_KEYS`, `POINT_GROUP_KEYS`, `planeGroup`, `pointGroup`, `settings`, `symbol`,
  `operations` and `generators` (`{ matrix, translation }`, matrices with integer entries,
  translations as numbers), `describeOperations` (kind, order, sense, centre or line, glide vector),
  `wyckoffPositions`, `siteSymmetry`, `wyckoffPositionOf` and `orbit` of a point (with
  `tolerance`), `asymmetricUnit` (vertices and one inequality a·x + b·y ≤ c per edge) and
  `symmetryElements` (rotation centres with their order, mirror and glide lines with their segment
  in the cell). `3m` has the settings `3m1` and `31m`. The plane groups are tested against the
  transcription of the printed pages (`references/itc/vol-a-2016-plane-groups.md`); the plane point
  groups are the linear parts of their symmorphic plane groups, checked against those of every
  plane group.

## [0.8.1] - 2026-11-22

### Added

- Documentation site: a description and Open Graph tags on every page, the site's address as the
  canonical link of the landing page, and a `sitemap.xml` written by the build, so that search
  engines find every page (#72).

### Fixed

- `siteSymmetry` (Python: `site_symmetry`), in both entry points, now refuses a matrix that is not
  orthogonal with a RangeError (Python: `SymcrysError`), as the other functions for a list of
  Cartesian operations do. Before, it gave a result that looked valid and was wrong: for the
  stretch diag(2, 1, 1), [100] came out as a general position and [010] as lying on an element.
  Wrong since 0.3.0, in Python since 0.5.0; fixed in 0.8.1. Orthogonal means within the
  `tolerance` of the call, at least 10⁻⁶, as for `pointGroupOf`, so operations rounded to 4
  decimals and passed with `tolerance: 1e-4` are still accepted. Not affected: orthogonal
  operations, such as those of `operations` or of a distorted crystal in Cartesian coordinates.
- A matrix counts as singular by one criterion, relative to the product of its column lengths
  (|det| at most 10⁻⁹ times that product, i.e. V/(abc) ≤ 10⁻⁹ for a cell), so it depends neither
  on the unit of length nor on how different the edges are. Before, `inverse` tested |det| < 10⁻⁶
  absolutely, and the cell functions tested |det| against the cube of the longest edge. Since
  0.8.0, fixed in 0.8.1:
  - `reciprocalBasis` and `angleBetweenPlanes` refused a cell with edges below about 0.01 of its
    unit (e.g. in metres) as singular, although any unit is allowed;
  - all cell functions refused a cell with two edges more than about 3·10⁴ times shorter than the
    third (e.g. c/a > 31 623 with a = b and right angles) as singular;
  - `changeOfAxes` refused a matrix P with small entries (e.g. 0.001·I) and accepted a nearly
    singular one with large entries (|det| ≥ 10⁻⁶ but ≤ 10⁻⁹ times the product of the column
    lengths), which it now refuses with its own message.
    Every other matrix is accepted as before, with the same result.
- `isValidCell` (Python: `is_valid_cell`) refuses a `minVolumeRatio` outside 0 to 1 with a
  RangeError. Before, a negative ratio was accepted and had no effect, and `Infinity` or a ratio
  above 1 refused every cell. Since 0.8.0; fixed in 0.8.1.

### Changed

- `orbitOf` (Python: `orbit_of`) checks orthogonality within its `tolerance` (at least 10⁻⁶), like
  `siteSymmetry` and `pointGroupOf`; before, always within 10⁻⁶.
- The TSDoc (and so the Python docstrings) of every function for a list of Cartesian operations
  states what it checks: orthogonal matrices, in the magnetic API also whether each operation is
  combined with time reversal. The Python docstrings now say "Raises SymcrysError" also where the
  TSDoc wraps "Throws a RangeError" across a line.
- README: until 1.0.0 a MINOR version may change the API, and every change to the API or to
  calculated results is recorded in the CHANGELOG (it said "without notice").

## [0.8.0] - 2026-11-21

### Added

- Geometry of a cell and indices, #24 item 4: `latticeFromParameters` and `latticeParameters` (basis
  of a cell and back; a ∥ x, b in the xy plane, c towards +z), `isValidCell` (three angles give a
  cell, optional `minVolumeRatio`), `metricTensor`, `reciprocalBasis`, `angleBetweenDirections`,
  `angleBetweenPlanes`, `residualOperations` (the operations of a list that keep the metric; also
  in the magnetic API, where every operation must say whether it has time reversal, as for the
  other functions there; `timeReversal` is carried along), `reduceIndices`,
  `planeToFourIndices`, `planeFromFourIndices`, `directionToFourIndices`,
  `directionFromFourIndices`, `zoneAxis` and `changeOfAxes` (transformation of direction
  coordinates and plane indices for a change of basis P). In both entry points (the cell, metric and
  index functions need no group key); in Python the same names in snake_case. Types `LatticeParameters`,
  `CellAngles`, `CellOperation`, `IsValidCellOptions`, `ResidualOperationsOptions`, `AxisChange`,
  `FourIndices`; in the magnetic API also `MagneticCellOperation`. Python: the key `plane` of a result is a float64 array like `matrix`.
  Rules in `docs/conventions.md`, "Cell, metric and indices"; page "Cells, metric, angles and
  indices" on the site.

## [0.7.0] - 2026-11-21

### Added

- Crystal forms of the crystal classes, #24 item 2: `crystalForms(key, { setting })` gives, as ITA
  (6th ed.) Table 3.2.3.2 prints them, the forms of every Wyckoff position, its basic form first,
  then its limiting forms, each with Wyckoff letter, multiplicity, face symmetry, the number of the
  form, ITA's first face (Miller indices as printed, and the condition `|h|<|l|` or `|h|>|l|` of the
  cubic forms (hhl)) and a numeric representative with its Cartesian normal; `CRYSTAL_FORM_TYPES`
  holds the 47 forms of ITA Table 3.2.1.3 (number, English name as printed, number of faces,
  eigensymmetry). Types `CrystalForm`, `CrystalFormType`. ITC convention and crystallographic API
  only, like the Wyckoff positions. In Python `crystal_forms` and `CRYSTAL_FORM_TYPES`.
- `references/itc/vol-a-table-3.2.3.2-face-forms.md` and `vol-a-table-3.2.1.3-crystal-forms.md`:
  the face forms of ITA Table 3.2.3.2 and the 47 forms of Table 3.2.1.3, re-parsed by
  `crystalForms.reference.test.ts`, which also checks the two tables against each other; two
  misprints of Table 3.2.1.3 recorded with errata. `audit/forms-2006` compares with stereography's
  catalogue (ITA 2006): no difference.
- Operations in the lattice basis and orbits, #24 item 3, in both entry points:
  `latticeOperations(key, options)` (the operations as integer matrices in the conventional basis,
  for every family, in the order and shape of `operations`, in the magnetic API with
  `timeReversal`), `orbit(key, { hkl } | { uvw }, options)` (the orbit of a face or a lattice
  direction, exactly, each entry with the operations that lead there) and
  `orbitOf(operations, direction, { tolerance })` (the orbit of a Cartesian direction under any list
  of operations, coinciding poles merged); types `FaceOrbitEntry`, `DirectionOrbitEntry`,
  `OrbitPole`, `OrbitOptions`. In Python `lattice_operations`, `orbit`, `orbit_of`.
- The point group of a list of operations, #24 item 3, in both entry points:
  `pointGroupOf(operations, { tolerance })` gives the key of the group the operations generate and
  the setting whose operations it equals (absent for another orientation), undefined if they
  generate no point group; `describeOperationsOf(operations, { tolerance })` describes the
  operations of any list with Cartesian axes. Types `IdentifiedPointGroup`,
  `CartesianOperationDescription`, `CartesianAxis`, `PointGroupOfOptions`. In Python
  `point_group_of`, `describe_operations_of`.
- `references/itc/vol-a-table-3.2.3.2-general-faces.md`: the faces of the general form of the 16
  entries of ITA Table 3.2.3.2 with hexagonal axes; with the general positions, the print anchor of
  `orbits.reference.test.ts`.
- Documentation: the page "Crystal forms, orbits and distorted crystals", with examples in TypeScript
  and Python.

## [0.6.1] - 2026-11-21

### Added

- A documentation site, [manganite.github.io/symcrys](https://manganite.github.io/symcrys/) (#29):
  getting started in TypeScript and Python, the two readings of a key (crystal class or magnetic
  point group), the conventions, tensors and named properties (the table made from
  `TENSOR_PROPERTIES`), the example notebook on SHG at surfaces, and the reference for both
  languages. Built from the tag and published on GitHub Pages with each release; every example and
  notebook on it is executed when it is built.

### Changed

- The docstrings of the Python package are written from the TSDoc comments of the TypeScript
  sources (#29), so both languages have the same description of every function; they gained a
  section on the keyword arguments and, where NumPy arrays come back, their shapes and dtypes.
  Every export has a TSDoc comment. No change to the API or to calculated results.
- `homepage` of the npm package and `Documentation` of the Python package point to the site.

## [0.6.0] - 2026-11-20

### Added

- Two entry points with the same function names (#47). `symcrys` is the crystallographic API: the
  32 crystal classes, without time reversal. `symcrys/magnetic` (Python: `symcrys.magnetic`) is the
  magnetic API: the 122 magnetic point groups. The import decides how a key is read: in `symcrys`,
  `'32'` is a crystal class (quartz); in `symcrys/magnetic` it is a white group, the symmetry of a
  magnetically ordered crystal, and a crystal without magnetic order has the grey group of its
  class (quartz: `"321'"`). The magnetic API has every function of the crystallographic one except
  `wyckoffPositions` and `wyckoffPositionOf` (docs/conventions.md, "Two entry points").
- In the magnetic API, the 90 magnetic point groups with time reversal (#13): the 32 grey groups
  (type II, `2221'`) and the 58 black-and-white groups (type III, `4'/mmm'`), with their settings,
  symbols, operations and generators in both conventions. Keys are the short symbols of ITC Vol. D
  Table 1.5.2.3 with a prime `'` for time reversal; a grey group is the key of its class followed
  by `1'`. `POINT_GROUP_KEYS` holds all 122 keys, the 32 classes first; `pointGroup` gives the
  `type` (`'I' | 'II' | 'III'`). `findPointGroup` gives the setting a symbol names (#46): in the
  Birss convention the keys `mm'm'` and `6'/mmm'` are the Birss symbols of setting 2 of their
  groups and are found as such. In the ITC convention the operations of a magnetic group are in
  the order of its crystal class; in the Birss convention operations, generators, symbols and
  settings are birss-app's, with three settings of `2'm'm` beyond them (docs/conventions.md,
  "Types", "Settings of the magnetic groups").
- In the magnetic API, tensor forms of the magnetic point groups (#13). A grey group allows no
  time-odd (`'c'`) tensor; the forms of the black-and-white groups are checked against Birss's
  Table 7 (Birss convention, ranks 0 to 4) and against ITC Vol. D Tables 1.5.2.4, 1.5.7.1 and
  1.5.8.1 (ITC convention).
- Named tensor properties (#41): the table `TENSOR_PROPERTIES` (name, kind of tensor, print source)
  and `allowsProperty(key, name)`, `allowedProperties(key)`, `allowsPropertyOf(operations, name)`,
  `allowedPropertiesOf(operations)`. `tensorForm`, `tensorFormOf` and `rotateTensor` take the name
  of a property in place of a specification: `tensorForm('32', 'piezoelectric')`. The
  crystallographic API has the properties of time-even tensors, `'pyroelectric'`,
  `'piezoelectric'`, `'gyrotropic'` and `'ferroaxial'` (below); the magnetic API has in addition `'ferromagnetic'`,
  `'magnetoelectric'` and `'piezomagnetic'`. Types `TensorProperty`, `TensorPropertyName`.
- The named property `'ferroaxial'` in both APIs (#41): a time-even axial vector, allowed by the 13
  classes `1`, `-1`, `2`, `m`, `2/m`, `4`, `-4`, `4/m`, `3`, `-3`, `6`, `-6`, `6/m` (checked
  against Birss's Tables 4a and 4c) and by the 43 magnetic groups of these classes.
  `allowedProperties` lists it second, after `'pyroelectric'`.
- The fixed properties of a point group as fields of `pointGroup(key)` and `pointGroups()` (#41):
  `centrosymmetric`, `polar`, `chiral`, `laueClass`; in the magnetic API also `crystalClass`, the
  key of the class a magnetic group belongs to (Python: `laue_class`, `crystal_class`).
- `holohedry(system)`: the holohedry of a crystal system (ITA Table 2.1.1.1), `'-3m'` for
  `'trigonal'`; `holohedry(crystalFamily(system))` gives the symmetry of the lattice in hexagonal
  axes, `'6/mmm'`, for the trigonal classes.
- `isCentrosymmetricOf(operations)` and `isChiralOf(operations)` for the group generated by any
  list of operations (Python: `is_centrosymmetric_of`, `is_chiral_of`). Like `tensorFormOf` they
  refuse a matrix that is not orthogonal and, in the magnetic API, an operation without
  `timeReversal`.
- In the magnetic API the type `CrystalClassKey`, the key of one of the 32 classes: the type of
  `crystalClass`, `laueClass` and `holohedry()` there.
- `2'm'm` has six settings, one for every orientation of its axes: 1 to 3 as in birss-app, and 4
  `m'2'm`, 5 `mm'2'`, 6 `2'mm'`, which ITC Vol. D and Paufler print. Two settings share each
  `uniqueAxis` (the normal of the mirror plane without time reversal), so for this group the symbol
  or the index identifies a setting, not the axis.
- `references/`: Birss Tables 6 and 7, ITC Vol. D Tables 1.5.2.3, 1.5.2.4, 1.5.7.1 and 1.5.8.1 and
  Paufler's Table A 6 (orthorhombic rows), re-parsed by the tests of the magnetic point groups and
  their tensor forms; and the 30 diagrams of ITC Vol. D § 1.1.4.10.6 (pp. 27–29), the matrices of the
  fourth-rank tensors p, π, Q, c and s for all 32 classes and the spherical system; the tests now check the full rank-4 forms
  of the ITC convention against them, not only the numbers of independent components (#39). No
  calculated result changed.
- Python: the module `symcrys.magnetic`; `TENSOR_PROPERTIES`, `allows_property`,
  `allowed_properties`, `allows_property_of`, `allowed_properties_of`, and names in `tensor_form`,
  `tensor_form_of` and `rotate_tensor`, in both modules; `holohedry`, `is_centrosymmetric_of`,
  `is_chiral_of`.

### Changed

- The crystallographic API (`symcrys`) no longer mentions time reversal (#47); what 0.5.0 had of
  it is now in the magnetic API:
  - An operation is `{ matrix }`: `Operation` and `OperationDescription` have no `timeReversal`
    (Python: no `time_reversal`). A list of operations passed in may still carry
    `timeReversal: false`; `true` is a `RangeError`.
  - `TensorSpec` has no `timeParity` (Python: no `time_parity`). `timeParity: 'i'` is still
    accepted; `'c'` is a `RangeError` (in 0.5.0 `tensorForm` gave the form of the time-even tensor
    for it).
  - `PointGroup` has no `type` (it was `'I'` for every class). The types `PointGroupType` and
    `TimeParity` are exported by the magnetic API only.
  - A key of a magnetic point group, the name of a time-odd property, a time-odd tensor and an
    operation with time reversal are a `RangeError` (Python: `SymcrysError`) that names the
    magnetic API.
- A matrix that contains NaN is refused as not orthogonal by `tensorFormOf` and `rotateTensor`
  (0.5.0 computed with it).

### Fixed

- `tensorFormOf` (Python: `tensor_form_of`) for operations given without `timeReversal`
  (`time_reversal`) that are not a complete group, e.g. generators: the closure combined them with
  time-reversed copies, and the form had too many components (a twofold axis alone: three free
  components of a polar vector instead of one). Wrong since 0.4.0, in Python since 0.5.0; fixed in
  0.6.0. Not affected: a complete group, operations with `timeReversal: false`, and TypeScript
  callers, for whom the type required `timeReversal`. The crystallographic API now reads such an
  operation as its matrix; the magnetic API refuses it and asks for `timeReversal`.

### Removed

- `isPiezoelectric` (Python: `is_piezoelectric`): use `allowsProperty(key, 'piezoelectric')`
  (`allows_property(key, "piezoelectric")`), which gives the same for the 32 crystal classes (#41).
- `isCentrosymmetric`, `isPolar`, `isChiral` and `laueClass` (Python: `is_centrosymmetric`,
  `is_polar`, `is_chiral`, `laue_class`): read the fields of `pointGroup(key)` instead,
  `pointGroup(key).centrosymmetric`, `.polar`, `.chiral`, `.laueClass` (Python:
  `point_group(key)["centrosymmetric"]`, …), which give the same (#41).

## [0.5.0] - 2026-11-19

### Added

- The Python package `symcrys` (`packages/python`, #30): the TypeScript library of the same
  version, bundled and run in quickjs-ng, with every export under its snake_case name
  (`tensor_form`, `site_symmetry`, …), matrices and vectors as NumPy arrays, type hints
  (`py.typed`) and errors as `SymcrysError` (a `ValueError`); for Python 3.10 or later, depending
  on `quickjs-ng` and NumPy. Example notebook `examples/surface-shg.ipynb` (SHG at the surfaces of
  m-3m). First release on PyPI.

### Changed

- Repository layout: the npm package moved to `packages/ts`, the Python package is
  `packages/python`; the npm package keeps its name, files and release tarball; its README on npm is now a short
  one (`packages/ts/README.md`) pointing to the repository, and `repository.directory` names
  `packages/ts`. A
  checkout for crystallography-common's `sync.mjs --kern` is now `packages/ts` of the checkout.

## [0.4.0] - 2026-11-19

### Added

- Tensor forms (#30): `tensorForm(key, spec, options)` gives the form of a property tensor of rank
  0 to 4 (polar or axial, time-even or time-odd, with the index symmetries `'none'`, `'ij'`, `'jk'`,
  `'ij_kl'`, `'voigt'`) under a point group in a setting and convention; `tensorFormOf(operations, spec)`
  under the group generated by any operations, e.g. the site symmetry of a surface normal;
  `rotateTensor` expresses a tensor in a rotated frame. A form is plain numbers: the basis in reduced
  row echelon form, the free parameters as index lists, and the relations as coefficient rows
  (docs/conventions.md, "Tensors"). Types `TensorSpec`, `TensorForm`, `TensorRank`, `TensorParity`,
  `TimeParity`, `IntrinsicSymmetry`. In the Birss convention the forms and free parameters are
  birss-app's.
- `isPiezoelectric`, from the form of the piezoelectric tensor (20 classes, ITA Table 3.2.2.1).
- `references/`: Birss Tables 4a–4f, Yariv Table 16.1, Hoshi et al. (1995) Eqs. (11)–(12) and ITC
  Vol. D §§ 1.1.4.10.6–1.1.4.10.7, re-parsed by the tests of the tensor forms.

### Changed

- The behavioural pins captured from birss-app are JSON (`*.pins.json`), so that tests in other
  languages can read them; the operation pins are unchanged in content.

## [0.3.1] - 2026-11-19

### Fixed

- `siteSymmetry` (and so `wyckoffPositionOf`) for a direction near an element at the edge of the
  tolerance: the operations fixing it within the tolerance were taken as they were, which need not
  be a group (e.g. 6 × 10⁻⁵ off the sixfold axis of 6/mmm with tolerance 10⁻⁴, the sixfold rotations
  count as fixing but the threefold ones not). The direction was then set off the element, the
  multiplicity could be fractional, and `wyckoffPositionOf` threw. Now the fixing operations are
  closed under products and the direction is set onto the fixed space of that group, repeated until
  stable; with a tolerance so large that the group fixes no common direction it throws. Wrong
  since 0.3.0, fixed in 0.3.1; for a group and directions on an element or clearly off it the
  results are unchanged.

## [0.3.0] - 2026-11-19

### Added

- Site symmetry and Wyckoff positions for directions (face normals), #24 item 1: `siteSymmetry`
  (the operations of any list that fix a direction, with the direction set onto their fixed space,
  the multiplicity, whether the position is general, and an optional `tolerance`), `wyckoffPositions` (per point group and ITC setting
  ITA's letter, multiplicity, oriented site-symmetry symbol, printed representative point and face,
  a numeric face (hkl) with its Cartesian normal, and the indices of its site symmetry in
  `operations`) and `wyckoffPositionOf` (the Wyckoff position of any direction, by conjugate site
  symmetry); with the types `SiteSymmetry`, `SiteSymmetryOptions`, `WyckoffPosition`,
  `WyckoffOptions`, `Hkl`. Wyckoff positions exist in the ITC convention only; the point at the
  origin (letter o) is not a direction and is left out. For `mm2` settings 2 and 3 (`2mm`, `m2m`),
  which ITA does not print, they are derived from setting 1 by rotation.
- `references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md`: the Wyckoff positions of ITA (6th ed.)
  Table 3.2.3.2, re-parsed by `wyckoff.reference.test.ts`.

## [0.2.0] - 2026-11-18

### Added

- The 32 crystallographic point groups (crystal classes): `pointGroups`, `pointGroup`,
  `POINT_GROUP_KEYS`, `isPointGroupKey`, `findPointGroup`; their settings (`settings`), operations
  and generators as Cartesian matrices (`operations`, `generators`) and short, full and Schoenflies
  symbols (`symbol`), each in the ITC convention (default) or the Birss convention; with the types
  `Convention`, `PointGroup`, `PointGroupInSetting`, `PointGroupKey`, `PointGroupType`, `Setting`,
  `SettingOptions`, `SymbolOptions`, `Operation`, `Mat3`, `Vec3`.
- Order of the operations and generators (crystallography-common#99): in the ITC convention ITA's
  order, identity first and then as ITA Table 3.2.3.2 numbers the general position, and ITA's
  selected generators in printed order without the identity (ITA 5th ed. Part 7; empty for `1`); in
  the Birss convention birss-app's order, in which the identity need not come first, and birss-app's
  generators (for `1` the identity).
- Properties that follow from the operations: `isCentrosymmetric`, `isPolar`, `isChiral`,
  `laueClass`.
- `crystalFamily` (crystal system → family) and `latticeBasis` (conventional basis a, b, c as
  columns, unit edge lengths, for the families with fixed cell angles; hexagonal: x ∥ a, z ∥ c),
  with the types `CrystalFamily`, `CrystalSystem`, `FixedAngleFamily`.
- Symmetry directions and elements (#16): `LATTICE_SYMMETRY_DIRECTIONS` (ITA Table 2.1.3.1;
  monoclinic: the axes a, b, c of the full symbol; with the type `Uvw`), `symmetryDirections` (per
  position of the full symbol, the elements along each direction; in the Birss convention the
  hexagonal positions 2 and 3 read along y and x) and `describeOperations` (per operation kind,
  `order` (the n of n or n̄), axis as [uvw] and Cartesian, sense and time reversal, as in the
  symmetry operations printed in ITA; in the Birss convention axes signed as birss-app signs them),
  with the types `Axis`, `DirectionElements`, `OperationDescription`, `OperationKind`,
  `SymmetryDirection`.
- `docs/conventions.md`: frames, settings, symbols, order of the operations and generators, and the
  differences between ITC and Birss.

## [0.1.1] - 2026-11-08

### Changed

- npm: 0.1.0 was published by hand; from this version on, each release is staged on npm by the
  release workflow (trusted publishing) and goes live after approval by the maintainer.

## [0.1.0] - 2026-11-08

### Added

- Project scaffold: TypeScript build to `dist/` (ES modules with type declarations), tests, lint,
  format check, CI and release workflow. The only export so far is `VERSION`.

[Unreleased]: https://github.com/manganite/symcrys/compare/v0.17.0...HEAD
[0.17.0]: https://github.com/manganite/symcrys/compare/v0.16.1...v0.17.0
[0.16.1]: https://github.com/manganite/symcrys/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/manganite/symcrys/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/manganite/symcrys/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/manganite/symcrys/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/manganite/symcrys/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/manganite/symcrys/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/manganite/symcrys/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/manganite/symcrys/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/manganite/symcrys/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/manganite/symcrys/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/manganite/symcrys/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/manganite/symcrys/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/manganite/symcrys/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/manganite/symcrys/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/manganite/symcrys/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/manganite/symcrys/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/manganite/symcrys/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/manganite/symcrys/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/manganite/symcrys/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/manganite/symcrys/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/manganite/symcrys/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/manganite/symcrys/releases/tag/v0.1.0

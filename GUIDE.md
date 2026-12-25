# Guide – symcrys (Rust)

The binding rules of the crate: what it is, how it treats its sources, how its API is shaped, and
how correctness is secured. They apply to every change, by anyone. A rule that does not fit a case
is changed here, once the change is agreed (`AGENTS.md`), in the same pull request; it is not
bypassed. How work in this repository is done is in [`AGENTS.md`](AGENTS.md).

## 1. Purpose and scope

- The crate `symcrys` computes crystallographic symmetry: groups as data, group generation,
  symbols and settings, derived properties, site symmetry, Wyckoff positions, orbits, crystal forms,
  changes of coordinates, and the forms of property tensors.
- It holds **calculations, not presentation.** LaTeX, SVG, relation strings, view models and
  display names in other languages stay in the applications.
- **Symmetry only.** Applications of the results (second-harmonic source terms, laboratory
  geometry, simulation) are not part of the crate.
- It is a library in its own right: usable without any particular application, designed for every
  family of crystallographic groups in one, two and three dimensions (§4), English throughout
  (identifiers, comments, documentation, commit messages).
- **The domain is that of the International Tables** (§2). The TypeScript and Python library
  [symcrys](https://github.com/manganite/symcrys-ts) is its predecessor: its pins
  ([`tests/pins/`](tests/pins/), version in [`tests/pins/SOURCE.md`](tests/pins/SOURCE.md)) are a
  regression test of computed results, and nothing more.
- **Rust first, no legacy.** The crate is not a port. Its API, module layout, internal data flow
  and numeric contracts follow the systematics of the groups (§4) and the best Rust design. Nothing
  exists in the crate because symcrys does it so: not its API shapes, its order of checks, its
  error texts, its numeric limits or a workaround it needs for its language. A difference in a
  computed result (an operation, a position, a form, a symbol, a number beyond rounding) is
  recorded in [`tests/pins/DEVIATIONS.md`](tests/pins/DEVIATIONS.md) with a test that shows it; a
  difference in API, input checks, errors or behaviour around the result is no deviation and is
  not recorded.
- **Bindings** for Python (`PyO3`, `maturin`, NumPy) and for browsers and Node (`wasm-bindgen`) are
  workspace members under `crates/` (`crates/symcrys-py`, `crates/symcrys-wasm`), each with an API
  designed for its language over the crate (§5, "Bindings"). They convert at the boundary and
  compute nothing of their own.

## 2. ITC as the standard

- **One convention: ITC.** Conventions, symbols and nomenclature follow the _International Tables
  for Crystallography_: Vol. A for the point groups and the groups with a lattice of full rank,
  Vol. E for the groups with a lattice of lower rank (frieze, rod and layer groups), Vol. D for the
  magnetic point groups and property tensors, and ITA 2016 Ch. 3.6 for the magnetic groups of
  every family. Where ITC gives a group only by reference to tables outside it (the magnetic
  groups with translations, the groups of one dimension), those tables are the print source:
  D. B. Litvin, _Magnetic Group Tables_ (2013), and its predecessor _Magnetic Space Groups_ (2007)
  for the magnetic space groups of one, two and three dimensions. There is no other convention
  and no option to choose one.
- **Reference edition:** ITA 6th ed. (2016). Exception: what comes from the space-group tables
  (Ch. 2.3) is anchored in the 5th ed. (2006, Part 7).
- **The conventions** (frames, settings, symbols, keys, tolerances) are decided in this repository
  and stated in [`docs/process/conventions.md`](docs/process/conventions.md), each with its print
  anchor. [`docs/conventions.md`](docs/conventions.md) is their overview for users: the standard,
  what holds, and where symcrys differs from the standard or goes further. A change of a convention
  changes the overview where it is stated there; where the two differ, the complete text holds.
- **No special solutions for applications.** An application's choice is no reason for behaviour of
  the API; an application whose frame, setting or symbol differs from ITC converts in the
  application.
- **Settings are those ITC prints.** A setting is selected by its ITC symbol, with its number as a
  second handle. A setting of a point group whose operations ITC prints as the linear parts of a
  group of another family counts as printed (the reflection x,ȳ of `p11m`, ITC Vol. E p. 35).
- **ITC names, and names in common use.** The name of a thing in the sense of ITC is the one the
  crate writes, documents and uses for its keys. A name that is not ITC's, or that ITC has given
  up, but that is in common use in the literature (`p2` for the frieze group `p211`, `pmg` for the
  plane group `p2mg`) is only read, and is marked as such where it is held and in
  `docs/process/conventions.md`. It is not read where it is ITC's name of another thing of the same
  family.
- **Signs of axes:** the axis of an operation (for a reflection, its normal) carries the sign of
  its Seitz symbol (ITA 2016 § 1.4.2), in every entry point.
- **Birss is a second print check**, not a source: Birss's tables are carried into the ITC frame
  and compared there. Nothing is derived from Birss.

## 3. Own structure: data minimal, everything else computed

- **Library data are only:**
  - generators and centrings;
  - the time-reversal assignment of a magnetic group F(D): which of the generators of F, its
    centring and lattice translations included, are combined with time reversal (§4);
  - vocabulary (names of crystal forms, of lattices; the Schoenflies symbol of each of the 32
    classes; names in common use, §2);
  - explicitly named convention data that cannot be derived (each one marked as such in the code).
- **Everything else is computed** from these: operations and their order, Wyckoff positions,
  crystal forms, Hermann–Mauguin symbols, signs of axes, cell changes, tensor forms.
- **No library module holds a table in printed form or printed order**, except vocabulary, named by
  its content, never by the table that prints it. Library data keep ITA's order where the API gives
  that order back: the selected generators, the inequalities of an asymmetric unit. Notation in
  results (`x,-y,z`, `h,0,l`, symbols) is formatted output of computed structures.
- **`references/` is only the anchor of the tests**, never the source of an API result.
- **Names say what a thing is in crystallographic terms.** The usual notation of the field (symbols,
  Wyckoff letters, Miller indices, group numbers) is used as it is. A print source is cited in
  `docs/process/conventions.md`, in a comment or in rustdoc (§7), never in a name of library code;
  test-only code may be named after the anchor it checks.
- **Equivalent things are named by one recognisable scheme**, so that the name of one tells the
  names of the others.

## 4. Library code

Library code is everything in `src/` except `#[cfg(test)]` modules.

### The systematics of the groups

The crate is organised by the systematics of the crystallographic groups: its algorithms and types
by what they compute, not by dimension, not by family and not by the API of a predecessor; its
public surface by family (§5). Every module, type and algorithm has its place in it. These
rules are binding for every change; an exception is an entry of the allowlist of the
architecture tests with its mathematical reason, and code that does not hold them otherwise is a
bug, which an issue or the epic of a plan lists.

- **A family is given by three things:** the dimension N of the space (1 ≤ N ≤ 3), the rank r of its
  lattice of translations (0 ≤ r ≤ N), and whether its operations carry time reversal. A group of
  the family is a group of operations (W, w) of N-dimensional space, w taken modulo a lattice of
  rank r in an N-dimensional crystallographic basis whose basis vectors need not all be lattice
  vectors (ITA 2016 § 1.3.1, p. 22; ITC Vol. E, 2nd ed. (2010), § 1.2.1, pp. 5–6).

  | N \ r | 0: point groups    | 1               | 2               | 3                |
  | ----- | ------------------ | --------------- | --------------- | ---------------- |
  | 1     | 2                  | 2 space groups  |                 |                  |
  | 2     | 10 plane point gr. | 7 frieze groups | 17 plane groups |                  |
  | 3     | 32 crystal classes | 75 rod groups   | 80 layer groups | 230 space groups |

  Each group F of a family has its magnetic superfamily (below), so that each family has a
  magnetic family beside it (ITA 2016 Table 3.6.2.1, p. 853). A family is added by data and
  conventions; it needs no algorithm of its own.
- **One core, generic in the dimension.** Arithmetic, operations, groups, lattices of translations
  of every rank, changes of coordinates and every analysis exist once, generic over `N` and over the
  lattice, and are the same code for every family. Code specific to a dimension exists only where
  the mathematics depends on it (a cross product, Bravais–Miller indices, the parameters of a cell,
  the names of geometric elements) and is isolated behind a trait or a small module; it is listed,
  with its reason, in the allowlist of the architecture tests.
- **Point groups first.** A point group is the case r = 0: a finite matrix group in a basis, its
  type the geometric crystal class (ITA 2016 § 1.3.4.2, p. 33). Point groups and lattices are the
  two building blocks of the groups with translations, linked by the Bravais groups of the
  lattices (ITA 2016 § 1.3.4.3, p. 36); the crate computes in that order: a group with translations
  is built from a point group, a lattice and translation parts. Its point group is the image of the
  homomorphism (W, w) ↦ W, isomorphic to the group modulo its translations, with the one-to-one
  correspondence between the operations of the point group and the cosets of the translations
  (ITA 2016 § 1.3.3, pp. 28–30); it is computed by that map and identified as a setting of a point
  group of the catalogue. Nothing of a point group of the catalogue (its key, data, settings,
  positions, forms, symbols) is derived from a group with translations, and no point operation
  turns into an affine one except where a group with translations is built.
- **Linear and affine questions.** Directions, faces, crystal forms, tensors and magnetic moments
  are questions of the linear parts: a point group answers them, and a group with translations
  answers them through its point group. Points, site symmetry, orbits of points, Wyckoff
  positions and symmetry elements are affine questions, answered by one algorithm for every rank
  of lattice, r = 0 included: the Wyckoff positions of a point group are points (ITA 2016 Table
  3.2.3.2), its faces and face forms a linear question. An asymmetric unit is a question of a
  group with translations only: that of a point group would be an unbounded cone, which no print
  gives.
- **One engine for orbits and stabilisers**, generic over what the group acts on (directions, faces,
  points, lines, planes): the orbit–stabilizer theorem holds for every action (ITA 2016 § 1.1.7,
  p. 9). It serves the actions of the symmetry groups; the intrinsic symmetry of a tensor, signed
  permutations of its places under which a component vanishes where its orbit meets both signs, is
  no symmetry group of the crystal and has its orbits apart. The site symmetry of a point in a group
  with translations consists of affine operations; their linear parts form a point group.
- **Magnetic groups.** The magnetic superfamily of a crystallographic group F of any family
  consists of F, the grey group F1′ and the groups F(D) = D + (F − D)1′ for the subgroups D of
  index 2 of F, D with the translations of F (equi-translational) or with half of them
  (equi-class, with anti-translations); the reduced superfamily keeps one group of each class of
  affinely equivalent pairs (F, D), and its groups are the magnetic group types (ITA 2016
  § 3.6.2.1, p. 852; types I, II, III and IV in the terms of Shubnikov groups). Point groups have
  types I to III only. A group F1′ is given by F; a group F(D) by F and the time-reversal
  assignment of the generators of F (§3). Its relations are computed maps, never data: the family
  group F (time reversal dropped), the unitary subgroup D, the magnetic point group
  (W, w, θ) ↦ (W, θ), grey for type IV, and the magnetic site symmetry; a magnetic moment at a
  position is the form of an axial time-odd vector under the site symmetry.
- **No duplicates.** One key per group type, in the key type of its family (a subset that ITC names
  may have a key type of its own that converts into the family's, as the black-and-white point
  groups into the magnetic point groups); a group that appears in the orientation of another
  family is a setting, not a key of its own (the point groups of the frieze groups are settings of
  the plane point groups). One algorithm per question. A fast path is no second algorithm where
  it is the same algorithm in a cheaper number type that falls back to the exact one wherever the
  cheaper type cannot decide (an overflow, a rounding); a specialisation of the one algorithm
  chosen within it by its data, never by the dimension or the family; or a lookup that answers
  from the settings of the catalogue what the general algorithm computes, used only where its
  input is itself of the catalogue, never chosen by the dimension or the family (the point group
  of a setting of a group with translations searched among the settings of the point groups,
  beside the key that the signature of its linear parts gives). The first two are tested equal
  to the general path on input on both sides of the switch (where the fast path decides and where
  it falls back or does not apply), a lookup by a test over that whole domain, every input of the
  catalogue it answers.
- **Architecture tests** (`tests/architecture.rs`, part of the gate `test`) enforce what the text of
  the code shows: no analysis written for one dimension or one family, no matrix or vector of
  fixed size outside `math` and the boundary of the API, no conversion of a point operation into
  an affine one, no justification of behaviour by symcrys. Their patterns are stated in the
  documentation of the test. An exception is an entry of their allowlist with its mathematical
  reason (a cross product, Bravais–Miller indices); how the allowlist changes is a rule of the
  process (`docs/process/changes.md`).

### Rules of the code

- **One scheme for every case of a kind**, in the crate and in each binding. Cases of one kind
  (the options of a call, the kinds of a generic type, the refusals of input, the shape of a
  result) are treated in the same way everywhere. A special case, code or API that treats one case
  otherwise than the others of its kind, exists only with a technical reason that holds for that
  case, stated where it is: a comment in the code, a decision of `crates/MAPPING.md` for a binding.
  A convenience, a precedent or an earlier implementation is no such reason.
- **No I/O, no `unsafe`** (`#![forbid(unsafe_code)]`).
- **No required runtime dependencies.** `serde` (`Serialize`/`Deserialize`) is behind the optional
  feature `serde`; `serde_json` and other tools of the tests are dev-dependencies only. A new
  runtime dependency, optional or not, is a decision of its own (`AGENTS.md`).
- **No panic on public input.** A panic, an `unwrap` or `expect` that input of a caller can reach,
  is a bug; `expect` is allowed only on an invariant of the library's own data, with a message that
  names the invariant.
- **Checked integer arithmetic.** Integer arithmetic on data of a caller is checked; a result that
  cannot be represented is `Error::Overflow`, never a wrapped or rounded value.
- **One arithmetic core.** Integer, rational and floating-point matrices and vectors have one
  implementation, generic in the dimension: determinant, product, application, unimodularity,
  inverse; so has the greatest common divisor of integers, on which least common multiples are
  built. No module keeps a copy of its own.
- **Exact rationals** (`Rational`) are in lowest terms with a positive denominator, and
  numerator and denominator have a magnitude below 2⁶³, so that negation never fails. Every
  intermediate value of their arithmetic is exact; a result out of range is `Error::Overflow`.
  An operator is implemented only where it cannot fail (`-x`); addition, subtraction,
  multiplication and division are `checked_*` and return a `Result`.
- **Matrices and vectors** are the newtypes `Matrix<T, N>` and `Vector<T, N>`, which
  convert from and into arrays in both directions. With integer entries, products, images,
  determinants and inverses are exact, and decisions (a determinant, unimodularity) hold for every
  64-bit input. Rational determinants and inverses scale each row by the least common multiple of
  its denominators to an integer matrix and compute with it exactly. Intermediate values beyond
  `i128` are wide integers, of a fixed size where a bound is known (up to 1152 bits) and of any
  length for an exact decision on floating-point input (the metric of a cell), never returned, so
  that an overflow means only that the result in lowest terms does not fit, and a zero determinant
  is always `Singular`. The Hermite normal form computes in `i128` and, where a value on the way
  does not fit, again in integers of any length: an overflow means only that an entry of the form
  does not fit in an `i64`. Rational products and images, the formulas of operations and of
  changes of coordinates (W₁w₂ + w₁, Wx + w, P⁻¹WP, P⁻¹(w + (W − I)p), p + P·p′, Q(x − p)) and the
  reduction of a translation modulo a lattice are computed in rationals and, where a value on the
  way does not fit, again in fractions of integers of any length, reduced once at the end: an
  overflow means only that a result does not fit, whether P⁻¹WP is an integer matrix is decided
  before whether it fits, and whether a translation lies in a lattice is always decided.
- **Floating point is the same on every platform** whose `f64` arithmetic is IEEE binary64 (not
  the extended precision of x87). Floating-point results are computed on numbers with the 53-bit
  significand of an `f64` and an exponent of 32 bits: each operation is one IEEE addition,
  subtraction, multiplication, division or square root of the significands, in a fixed order, so
  that a result is the same bits as the plain `f64` computation in that order wherever that one
  stays within the normal range, and right where it would overflow or underflow on the way. A
  result in the subnormal range is rounded once from the exact result of its operation on the
  53-bit values, as IEEE rounds that operation: each operation keeps the sign of its rounding
  error, and an exact one the sign of the errors before it (ties to even where they differ). A
  value computed exactly (a fraction, a distance, its square root) is correctly rounded to `f64`
  in the normal and the subnormal range. Norms sum their squares in double-double precision with
  fused multiply-adds (correctly rounded on every platform), so that the edge of a hexagonal unit
  cell has length 1, not 1 − 2⁻⁵³. No function of a platform's library (`hypot`, `log2`, `powi`)
  is used where an exact or compensated computation exists. The one exception is the
  trigonometry of arbitrary angles: `sin` and `cos` of a caller's cell angles, exact at the
  multiples of 30° and 45°, and `atan2` of the angles between directions, between faces and of a
  cell from its basis, which are the multiple of 30° or 45° itself (0° and 180° included) where
  they lie within a bound on the rounding error from one (`tolerances`); tests compare the other
  results within a named tolerance.
- **Exact data are authoritative.** Lattice operations (integer matrices with rational translations
  and time reversal) are the catalogue data; Cartesian forms are derived from them, never rounded
  back.
- **One validated group type**, private to the crate, holds the prepared operations and, on
  demand, the product table; its constructors tell generators from a complete group. The settings
  of the catalogue and `AffineGroup` are built on it; a `CartesianGroup` closes a caller's
  Cartesian operations within a tolerance and makes them exact.
- **Types over strings.** Invariants are typed (`(det, trace, time_reversal)`), not string
  signatures; an input whose range is fixed by the domain is a type validated at construction.
- **All numeric tolerances and bounds live in the module `tolerances`**; no other module holds a
  magic literal.
- **Bounds.** Every bound of the module `tolerances` is of one of three kinds, stated in its
  rustdoc: derived from the mathematics or from the representation of numbers (2⁶³, the largest
  order of a group of a family), with the derivation and a test where the derivation can be
  checked (the largest order against the catalogue); a convention of the crate, with its reason
  in `docs/process/conventions.md` (`EPSILON`, the bound of degenerate cells); or a threshold of a
  floating-point algorithm, derived from the precision of binary64, the dimension and the order
  of the group, and where no bound can be derived, a convention with its reason in
  `docs/process/conventions.md` and a test that measures its margin over every group of the
  catalogue in random orientations. Public are `EPSILON`, `Tolerance` with its kinds, and the bounds
  a caller meets in a result or an error; the others are `pub(crate)` in the same module. The
  derivation of a bound stays in its rustdoc (§7 names the place of every other anchor).
- **One cache per kind of result.** An expensive result that the crate computes again for the same
  input is cached once: the resolved settings and the other results of the catalogue in the caches
  of the catalogue, one per kind of result and keyed by its keys, a result of another kind (the
  orbits of the places of a tensor) in a cache of its own keyed by its input. No result is cached
  twice, and no two caches compete for one result. Performance work is driven by the benchmarks in
  `benches/`; a change gives up a timing they measure only as `docs/process/changes.md` says
  ("Timings").
- `clippy::pedantic` is clean; every public item has rustdoc (`#![warn(missing_docs)]`).

## 5. The API

### Organisation by family

- **The public surface is organised by family.** The generic types and analyses (operations, groups,
  changes of coordinates, settings, site symmetry, orbits, Wyckoff positions, forms, tensors,
  tolerances, errors) have one path at the crate root. The lattices, the second building block
  beside the point groups (§4, "Point groups first"), have the module `lattices`, for every
  dimension: what describes a basis, a cell or a lattice (the basis of a lattice, the parameters of
  a cell and their restrictions, the Bravais lattices and their cells, the lattice systems with
  their holohedries, the axial systems). Each family has a module with its key type, its data and
  what classifies its groups (crystal systems and crystal families, the types of forms): the point
  groups of each dimension, the frieze and plane groups, and every family added, the magnetic
  families beside them. The layers are private modules, so that every public item has exactly one
  public path.
- **Keys carry their family.** A Hermann–Mauguin symbol names a group only with its family (the
  rod and frieze groups share `p1`, `p211`, `p11m`, ITC Vol. E § 1.2.3, p. 7).
- **The family decides how a key is read.** `32` read as a crystal class is the crystal class;
  read as a magnetic point group it is the white group, and a crystal without magnetic order has
  the grey group `321'`.
- **Keys are named after their family** as ITC names it: `CrystalClass`, `MagneticPointGroup`
  (white, grey and black-and-white), `BlackWhitePointGroup`, `PlaneGroup`, `PlanePointGroup`,
  `FriezeGroup`, and so on for further families (`SpaceGroup`, `MagneticSpaceGroup`). A variant
  that names one group is named after its short Hermann–Mauguin symbol: an overbar is `Bar`, `/`
  is `Over`, a prime `'` is `P`, a name that would begin with a digit begins with `_`, and a letter
  is upper case where it is the first letter of the symbol or the first letter after `Bar`, `Over`
  or `P` (`MBar3M`, `_4Mm`, `_4POverMmmP`).
- **The vocabulary of a family and of the lattices** (systems, lattices, cells, types of forms) is
  named as ITC names it. A type of the line or of the plane whose name ITC gives for space carries
  `Line` or `Plane` before it (`PlaneCrystalSystem`, `LineCrystalFormType`); the vocabulary of space
  carries none. The families of one dimension are those that ITA 2016 § 2.1.3.16 (p. 172) names, the
  one-dimensional point groups and the line groups (one-dimensional space groups): `LinePointGroup`
  and `LineGroup`, the groups of Litvin, _Magnetic Space Groups_ (2007), Table 3-1D. A type generic
  in the dimension keeps its name in every dimension (`CrystalForm<N>`, the edge forms of the plane
  and the forms of the line included).
- **`…Type` and `…Kind`.** Names follow the terms of ITC and the literature; a scheme does not
  coin a term that they do not use, and where their terms are not uniform, the terms win over the
  scheme. A classification that ITC calls types is a `…Type` (the types of crystal forms and of
  edge forms, ITA 2016 § 3.2.1.2.2, p. 723); one that ITC names otherwise keeps its name
  (`CrystalClass`, `BravaisLattice`); a classification of the crate's own that the literature does
  not name is a `…Kind` (`TensorKind`, polar or axial; `ToleranceKind`; the tag of a structured
  description, `OperationKind`).

### Shape of calls and results

- **A question is a method of what it is asked of**: a setting, a group made from a caller's list
  of operations (`AffineGroup`, `CartesianGroup`), or a value (`Hkl`, `Uvw`, a cell). A free
  function exists only where no such value exists, and is named `…_of` where it takes a list of
  operations.
- **One notion, one name, one shape.** A question asked of different carriers (a setting,
  `AffineGroup`, `CartesianGroup`) has the same name, the same argument types (small `Copy`
  values by value) and the same result type, in a `Result` only where the input can fail and in
  an `Option` where "not found" is an answer. The result of a question of an action (site
  symmetry, orbit) is one type generic over what the group acts on (`SiteSymmetry<X>`,
  `OrbitEntry<X>` for directions, faces, points in rational or floating-point coordinates and
  Cartesian directions). Results that differ in content keep types of their own, named by their
  kind: `Affine…` for groups with translations, `Cartesian…` for Cartesian operations, no prefix
  for the linear one (`OperationDescription`, `AffineOperationDescription`,
  `CartesianOperationDescription`; `Identified`, `AffineIdentified`, `CartesianIdentified`).
  `Point` as the first part of a compound name names point operations and point groups only
  (`PointOp`, `PointGroupMap`), never points; the trait `Point` alone names points. One method
  serves every type of argument it takes, through a sealed trait, with no type in its name
  (`point`, not `point_f64`).
- **Conversions.** `from_*` and `to_*` are exact, correctly rounded to `f64`, or an `Err` whose
  variant says why, never an `Option`; a constructor from parts is `from_*`. Reading
  floating-point numbers within a tolerance is named for it (`read`, `read_with`).
- **Predicates** of a property are `is_*` or `has_*`, fields included (`is_general`), and a
  predicate of a notion exists on every carrier of the notion (`is_polar` of a key and of a
  `CartesianGroup`). A relation to an argument is named by its verb (`allows_property`,
  `approx_eq`, `applies_at`).
- **Settings** of every family are listed by `settings()` and selected by `standard_setting()`,
  `setting(number)` and `setting_with(query)`, and by no other function: the query is the options of
  the selection (a symbol, the axes, the unique axis, each optional), and `standard_setting()` its
  form without them. The query is one type generic over the family, `SettingQuery<'a, K>`, with the
  criteria of the family only, so that a criterion the family does not know cannot be written; one
  that does not apply to the group is refused with an error that says so. `Setting<K>` implements
  `Display` and `FromStr`, `Display` written so that `FromStr` reads it back as the same setting
  (`docs/process/conventions.md`, "Settings"). Unlike other input ("Input" below), a symbol that
  several settings share, read without a qualifier, is the standard setting, not an error. The
  readers of a setting (`axes`, `unique_axis`) exist for every family with these choices; a reader
  answers `Some(c)` for every setting that a query with the criterion c selects.
- **Identification** of a caller's group is `None` where the group is valid but of no type of the
  catalogue, and an `Err` only for input that is no valid group; the correspondence of the
  operations has one type in every result.
- **`fn` and `fn_with`.** Every comparison of numbers of a caller has `fn`, which compares within
  `EPSILON`, and `fn_with(…, tolerance)`; a constructor that compares has `new` and `new_with`.
  `_with` takes a tolerance or an options value (the query of a setting is one), never a
  criterion spelled in its name (`setting_with_axes`). A call whose
  only option is a tolerance takes the `Tolerance<K>` itself, which has its default and is
  validated; an options struct, with `Default` and builder methods, is introduced only once a
  second option exists, and is passed by value.
- **A property that is the question whether a tensor is allowed** is one value of
  `TensorProperty` (`MagneticTensorProperty` for the magnetic point groups), asked by
  `allows_property` and `allowed_properties`, never a method of its own.
- **Results are numbers, not text**: tensor forms as bases, index lists and coefficient rows;
  operations as matrices; descriptions as structured fields. "Not found" is `None`.
- Value types derive `Clone`, `Debug` and `PartialEq` (`Copy` where small), implement `FromStr` and
  `Display` where a text form exists, and carry `#[must_use]`.

### Input

- **Tolerant input** is a pure normalisation before the comparison (spaces, spellings of the
  overbar and the prime, the printed cubic and grey-group spellings, Schoenflies symbols, names in
  common use, §2). It never changes the meaning: an input that could name two groups or settings is
  an error that lists the candidates, and a string the crate writes is read back as the same group
  or refused, never as another group.
- **A wrong input is an error, never a silent answer.** A vector in the wrong basis, a list that is
  not a group where a group is needed, an intrinsic symmetry that does not apply at the rank, a
  tolerance that cannot hold: each is refused with a message that says what is wrong and how to pass
  it.
- **Tolerances are typed by their kind**: `Tolerance<Operations>`, `Tolerance<Directions>`,
  `Tolerance<Points>`, `Tolerance<MetricTensors>`, `Tolerance<Components>`, with the metrics and
  bounds of `docs/process/conventions.md`, validated once at construction
  (`Error::InvalidTolerance`), default `EPSILON`, all in the module `tolerances` of the crate. A
  tolerance of one kind cannot be passed where another is compared. A caller's tolerance is used as
  given, never raised: a number of a caller is compared only within it
  (`docs/process/conventions.md`, "Tolerances"). A fixed threshold applies only to numbers the crate
  made exact (the group made exact of a caller's Cartesian operations): a constant bound on the
  residual of that construction, derived a priori ("Bounds", §4). Reading a fraction written to
  rounding and refusing degenerate input are no comparisons; their fixed bounds are conventions
  (`docs/process/conventions.md`, "Fractions written to rounding", "Tolerances").
- **Changes of coordinates are exact.** A change (P, p) is a pair of rationals; read from floating
  point, every entry of P is a fraction (written to rounding, or the simplest within the tolerance),
  every component of p a fraction written to rounding (`docs/process/conventions.md`), and any other
  number is refused with an error that says so. A computed shift (√2 − 1) is subtracted from the
  points by the caller; the change itself stays a change between coordinate systems (ITA 2016 §
  1.5.1).

### Errors

- **Errors** are one `#[non_exhaustive]` enum `Error` with a variant per kind of failure, each
  carrying the data that describe it (the operation that overflowed, the text that did not parse);
  its `Display` form is a sentence for people. Besides the operation it names (below), it names
  values and the crate's concepts, not items of Rust (`1e-6`, not the path of its constant), so that
  a binding, which names the operation as its caller called it, shows the rest as it is. A caller
  reacts to the variant, never to the text. The operation an error names is the public method the
  caller called, as its path (`Matrix::inverse`, `Hkil::from_str`): every public method that can
  fail names itself in the errors that leave it, whatever it calls inside, so that the name does not
  depend on which methods call which.

### Numbers

- Cartesian matrices are floating point, snapped to exact values during closure. Whatever lives in
  a lattice basis is exact: integer matrices W, translations as rationals in lowest terms.
- **A floating-point result is finite or refused**: an input that is not finite is
  `Error::NotFinite`, a result above `f64::MAX` in magnitude or a non-zero result that would
  underflow to zero is `Error::OutOfRange`, the zero vector where a direction is needed
  `Error::ZeroVector`, a zero determinant where an inverse is needed `Error::Singular`. Four kinds
  of result are rounded instead: a component of a unit vector, which is below 1 and becomes zero
  below the subnormal range; a coordinate of a point in floating point set onto a symmetry element
  (a site, a nearest point), which becomes zero below the subnormal range; a component of a tensor
  projected onto its intrinsic symmetry (a rotated tensor), which becomes zero below the subnormal
  range; and a measure compared with a tolerance (a deviation, an orthogonality deviation), which
  becomes zero below the subnormal range and infinite above `f64::MAX`. Whether a matrix is
  conditioned well enough for its purpose is judged where that purpose is known, not by the
  inverse.
- **Angles are `f64` in degrees** at the API: cell parameters and the results of angles between
  directions and planes.
- Indices into lists are 0-based; numbers that ITA or the crate assigns (settings, positions of a
  symbol, group numbers) count from 1.

### Bindings

The Python package `symcrys` (`crates/symcrys-py`, PyO3) and the npm package `symcrys`
(`crates/symcrys-wasm`, wasm-bindgen) give the crate an API designed for each language. The rules
of §1 to §5 hold for them as far as they are not rules of Rust, and their Rust source keeps the
rules of the code of §4 (no panic on a caller's input, checked arithmetic, `clippy::pedantic`,
`forbid(unsafe_code)` as far as the code that PyO3 and wasm-bindgen generate allows); these rules
say how the API is carried over.

- **Compute nothing.** Every result is computed by the crate. A function of a binding converts its
  input, checks what the conversion needs (a type, a shape, a range), calls the crate for what it is
  asked and for what it needs to reach it (the setting of a key and a number), and converts the
  result; it does not sort, filter, combine or cache results, takes its defaults from the crate, and
  writes no text but the crate's (`Display`), a listing of fields (`repr`), the texts of its own
  refusals at the boundary (a type, a shape, a dimension, a range) and, after a message of the
  crate, a sentence on what is its own (an option, a type of its language) where the caller's
  remedy lies there. It never changes or replaces a text of the crate, so that the texts the
  versions share stay the same. A question that the crate does not answer is not answered by a
  binding.
- **Each binding has a layer in its language.** Over the native module that PyO3 or wasm-bindgen
  builds, each package has modules of its own language for what the generated code cannot be: in
  Python the enumerations, the generic classes and the exception classes (`OverflowError` has two
  bases); in TypeScript the classes, their generics and overloads, the singletons of the keys, the
  error class and the namespaces of functions over unions, written in TypeScript and compiled by
  `tsc` against the declarations that wasm-bindgen generates, so that every call of the native
  module is typed. This layer delegates every question to the native module, computes nothing,
  and is part of the binding, its rules and its audit.
- **The whole API.** Every public item of the crate has its counterpart in each binding, or an
  exclusion with its reason, in the mapping of the API (`crates/MAPPING.md`), and so have its
  standard traits and the members of its keys and enumerations; every export of a binding is the
  counterpart of an item, or one of the few items of the bindings only that the mapping lists. A
  test holds both bindings against the mapping, in both directions.
- **Boundary types of their own.** A binding converts into types of its own; the forms of the
  crate's optional feature `serde` are no API of a binding.
- **One concept, one name.** An item carries the name of its counterpart in the convention of the
  language: `site_symmetry` and `SiteSymmetry` in Python, `siteSymmetry` and `SiteSymmetry` in
  TypeScript. A generic type of the crate (`SiteSymmetry<X>`, `OrbitEntry<X>`, `Setting<K>`,
  `CrystalForm<N>`) is one type, generic in the stubs or declarations. A method stays a method,
  also without arguments (`order()`, `is_polar()`); a field of a result is an attribute
  (`is_general`).
- **What a question is asked of** (a key, a setting, `Hkl`, a cell, `CoordinateChange`,
  `AffineGroup`, `CartesianGroup`) is an immutable object with the methods of its counterpart. In
  TypeScript a key, a setting and a value hold their data as plain values. A value that the crate
  prepares or checks within a tolerance when it is made (`AffineGroup`, `CartesianGroup`,
  `PointGroupMap`, `Tensor`, `OrthogonalMatrix`) holds the crate's value in the WebAssembly module
  instead, so that it is not made and checked again for every question; the garbage collector
  releases it (weak references of wasm-bindgen), and the caller need not.
- **Keys.** A key is a member of its family's key type, made from its symbol as the crate reads it
  and written as its symbol: in Python an `enum.Enum`, `CrystalClass("4/mmm")`, whose members are
  named as the variants of the crate (`CrystalClass.MBar3M`), except that a variant that begins
  with `_` because its symbol begins with a digit writes that digit as an English word and keeps
  the rest of its name, as the crate writes `-`, `/` and `'` as `Bar`, `Over` and `P` (`One` for
  `1`, `Two22` for `222`, `FourMm` for `4mm`, `SixOverMmm` for `6/mmm`, `Three21P` for `321'`),
  since Python reads a name that begins with `_` as private; in TypeScript a class whose keys are
  singletons, `CrystalClass.of('4/mmm')`, its symbol typed as the union of the family's symbols. A
  key carries its family, as in the crate. Every other enumeration of the crate without data is an
  `enum.Enum` in Python and a union of string literals in TypeScript, its members named as the
  variants, in Python by the same scheme; an enumeration with data is a class with one immutable
  subclass per variant in Python and a union of readonly objects told apart by `kind` in
  TypeScript. The members, the symbols and the unions of symbols of the keys and enumerations in a
  binding are generated from the crate by a script, and a test holds them equal to the crate.
- **Settings** are listed and selected by `settings()`, `standard_setting()`, `setting(number)` and
  `setting_with(…)`, as in the crate; the criteria of the query are the keyword arguments or the
  options object of `setting_with`. `Setting` has the text form of the crate, read by the
  constructor or `parse` and written by `str()` or `toString()`, and the two round-trip.
- **Options.** Every other `fn` and `fn_with` is one function: the tolerance or the options are
  keyword-only arguments in Python (`orbit(x, *, tolerance=…)`) and an options object in
  TypeScript (`orbit(x, { tolerance })`), each with the default of the crate. A tolerance is a
  number, its kind given by the parameter and validated by the crate.
- **Kinds of a generic type.** What the crate decides by the type of an argument, a binding decides
  by the type of the argument at run time (`Rational` or a number, `Uvw` or `Hkl`). What a caller
  of the crate states as the type of a result (with or without a translation, with or without
  time reversal) is an option named for the concept (`affine`, `magnetic`), the same in every
  function that makes such a value and typed by overloads; absent, it is the plain kind, without a
  translation and without time reversal. The kind is never inferred from the input: input of
  another kind is refused with the crate's error. What has no plain kind (the family of a key, the
  dimension) is an argument where the input does not fix it, and is read from the input where it
  does.
- **Results** are values: in Python immutable objects with attributes, `repr`, equality and, where
  the crate's type is `Hash`, a hash; in TypeScript a result with methods or a text form is an
  immutable class, and a result with fields only a readonly plain object; unions are told apart by
  a `kind`. In TypeScript keys compare by `===`, every other class by `equals()`. A list or an
  iterator of the crate is a list or an array. `None` of an `Option` is `None` in Python and
  `undefined` in TypeScript; an `Err` is raised or thrown. Once its import has resolved, every
  function of the TypeScript package is synchronous.
- **JSON in TypeScript.** Every class of plain values has `toJSON()` and a static `fromJSON()`: a
  key writes its symbol and is read back as its singleton, a `Setting` writes its text form and is
  read by `Setting.fromJSON(K, json)`, any other class writes its fields; `fromJSON` checks shape
  and types and makes the value through the crate where the crate has a constructor. A result
  whose fields hold a class is itself a class, so that every result can be read back. A value held
  in the module writes the data it was made from and is made again by `fromJSON`.
- **Numbers.** Integers are `int` in Python and `number` in TypeScript; an integer beyond the range
  of `i64`, and in TypeScript one beyond ±(2⁵³ − 1), in the input or in a result, is refused as an
  overflow, never rounded, and in TypeScript a `number` that is no integer where an integer is
  asked is a wrong type. Rationals are `fractions.Fraction` in Python, refused as an overflow where
  a part reaches 2⁶³, and an immutable `Rational` (numerator and denominator, written `1/2`) in
  TypeScript. Matrices and vectors are NumPy arrays in Python (`int64` for integers, `float64` for
  floating point, `object` holding `Fraction` for rationals; any array-like of the right shape
  accepted, except one with masked entries, which are missing values: a `ValueError`, one with a
  unit, which would be lost: a `TypeError`, and an object that is no array of NumPy with numbers of
  2⁵³ or more, which NumPy may have rounded: an overflow; results not writeable) and arrays of
  `number` or of `Rational` in TypeScript. Where the crate takes exact or floating-point input in
  one method, `int` and `Fraction` (`Rational`) are exact and `float` (`number`) is floating point.
  Floating point is refused or rounded as the crate does it.
- **Errors** are those of the language. A value of the wrong type is a `TypeError`; one of the
  wrong shape, length or dimension a `ValueError` in Python and a `RangeError` in TypeScript, with
  the text of the binding. A value the crate refuses, or that the binding refuses as an overflow,
  is an error of the crate's variant: in Python an exception class `<Variant>Error`, a subclass of
  `SymcrysError`, itself a subclass of `ValueError` (`OverflowError` is also a subclass of
  Python's own); in TypeScript a `SymcrysError`, a subclass of `RangeError`, whose `kind` is the
  name of the variant and whose `data`, a readonly plain object of the variant's fields, is typed
  as a union told apart by `kind`. The message is the crate's, with the operation named as the
  caller called it in its language (`CrystalClass.setting_with`, `CrystalClass.settingWith`; the
  class for a constructor), followed, where the remedy lies in the binding's own API, by its
  sentence on it (`pass magnetic=True`, `pass { magnetic: true }`).
- **Types.** Python ships complete stubs and `py.typed`, checked by `mypy --strict` and `stubtest`;
  TypeScript ships declarations under `strict`, without `any`.
- **Documentation.** The doc comment of an item of a binding is written in the binding's source, for
  the users of its language, with an example in that language that runs and states its results,
  which a test of the binding checks, for the members of classes as well. Its first sentence says
  what the item is or answers, in the words of the crate's rustdoc, and stands alone. It links the
  guide of the documentation site for the concept. It cites no table, page, chapter or figure: the
  sources are in `docs/process/conventions.md`. The doc comment of a class or module may link a
  section of the page `docs/conventions.md` of the site, the same in each binding. What a user needs
  to know of print is said in words, that the International Tables list no positions for a setting,
  or that a result differs from them. A doc comment, a message and a comment a user reads speak the
  terms of the binding's language: no item, type or spelling of Rust (`SymOp::parse`, `Option`,
  `i64`, `Vec`), which a test of each binding looks for in its declarations or stubs and in its
  messages. A message, of the crate as well, calls the library symcrys, not the crate.
- **The sections of a docstring.** A docstring of the Python package has the form of
  [numpydoc](https://numpydoc.readthedocs.io/en/latest/format.html). After the first sentence and
  what a reader needs to know next come the sections in this order, each only where it has something
  to say: *Parameters*, each argument with its type, its meaning, its bounds and, for an optional
  one, when it may be given and what holds where it is not; *Attributes*, of an error what each of
  its attributes holds, of a module its constants; *Returns*, of an attribute too, the type and what
  it holds; *Raises*, each error once with its cases; *See Also*, each item with a word on it;
  *Notes*, the rest, the link to the guide and, of a class or module, those to the conventions;
  *Examples*, each after a sentence that says what it shows, on crystallography that a reader knows,
  with operations and components written out rather than as indices. The examples of a docstring
  import what they use. A name of Python stands in single backticks, which the reference links,
  anything else in double ones. A test holds everything that the package documents to this form
  (`crates/symcrys-py/tests/test_docstring_sections.py`).
- **Tests.** Each binding is tested in its language: every public function at least once, on input
  whose result the crate's tests anchor in print, with the printed values as expected values, and
  the boundary on each of its failures and every kind of error.

## 6. Correctness and tests

- **Print is the authority.** Every crystallographic or physical claim is checked against a print
  source with its printed page; output of an application is never an authority.
- **Anti-circularity.** Expected values of correctness tests come from print, directly or by an
  independent derivation calibrated against print, never from the crate.
- **Three classes of fixtures**, recorded in each fixture's `source` or `note`: (a) print-verified;
  (b) independently derived and calibrated against (a); (c) behavioural pins captured from a
  known-good revision. Pins detect regressions and are no authority.
- **Pins come from symcrys and test results only.** `tests/pins/` holds the pins and fixtures of
  the symcrys version recorded in `tests/pins/SOURCE.md`, copied unchanged; they are replaced by a
  newer copy, never edited to turn green. A test compares the results the crate computes for the
  same group and input with the pinned ones, by content, not by the length of a list; it does not
  reproduce the API of symcrys, its arguments, its errors or its texts. Where a result differs
  beyond rounding, the test states it and `DEVIATIONS.md` lists it.
- **Safety net first.** Before a change of data or mathematics, the relevant fixture is extended
  and green.
- **Tolerances below the internal constants.** A function that takes a tolerance is tested at
  tolerances below every internal constant it uses, as well as at the public thresholds. Where a
  key and a list answer the same question, the test compares them on both sides of the tolerance.
- **Numbers that cannot be represented.** A function with a numeric result is tested with input
  whose result or intermediate values overflow or underflow (entries of 10²⁰⁰ and 10⁻²⁰⁰, subnormal
  numbers, integers near `i64::MAX`, singular matrices). The result is finite and right, or an
  error; never `inf`, `NaN`, a wrapped integer or a panic.
- **`references/`** holds transcriptions of printed tables with source and printed page, made here
  or copied from symcrys. Each file states its source and printed pages in its head;
  `tests/pins/SOURCE.md` lists those copied from symcrys. A file changes only by transcription from
  print or by correction against it; an error found in a file copied from symcrys is corrected here
  and reported there. A test that checks a result against print reads the printed values from a
  transcription in `references/`; no such test holds a copy of them in its code.
- **Where tests sit.** Unit tests are a `#[cfg(test)] mod tests` in their module. Integration tests
  in `tests/` are named by what they check, one domain per file, with shared helpers in
  `tests/common/`; their kind is given by the suffix: `_reference` re-parse print transcriptions,
  `_audit` cover exhaustively, `_pins` compare with pins, `_properties` check laws (exactness,
  group axioms, invariances) on generated input with `proptest`. Consistency tests compare the
  crate with itself under a change that must not matter; they find contradictions, not wrong
  values.
- **Benchmarks** in `benches/` time first and repeated calls, rank-4 tensor forms and catalogue
  operations per setting. They are dev-only and guide optimisation.

## 7. Documentation

- **Every kind of information has one place** (`AGENTS.md`, "Where things are"); elsewhere it is
  linked, not repeated.
- **The current state only.** Documentation, comments and rustdoc describe what holds now; the rules
  of §4 and §5 and the conventions are the binding target, and where the code does not hold them
  yet, an issue or the epic of a plan lists it. How it was reached (alternatives, discussions,
  earlier versions) is kept in issues, pull requests, `CHANGELOG.md` and git.
- **Neutral wording.** Rules and documentation state what holds, not who said it or when: no names
  of persons, no dates of decisions, no quotations from conversations, no issue numbers in what
  users read. A rule may carry a one-line reason where that prevents reopening a question.
  `tests/wording.rs` enforces this.
- **One description of every public item of the crate: its rustdoc comment.** It says what the user
  gets, and names a print source, last, only where the user needs it to compare or to choose. Every
  other anchor is in `docs/process/conventions.md` or at the data, in a comment or in the rustdoc of
  a private item. The doc comment of an item of a binding describes it for its language (§5,
  "Bindings").
- **The guide of the site speaks for itself**: it names the standards it follows once, at the front,
  and explains in its own words. A citation with its page stands in the text only where the reader
  compares an output with print, for a fact of experiment or history, or where the literature
  differs; what a chapter rests on is listed in its section "Sources". The page of conventions cites
  no section, table or page of print.
- **Everything shown runs**: examples in rustdoc and in the README are doctests; so are the examples
  of the bindings and of the documentation site, each in its language.
- **The README speaks to users**: what symcrys gives, shown by figures that it computes itself, how
  to add it, one example, where to read on, how it is cited. How to develop is in
  `CONTRIBUTING.md`.

## 8. Versions and changes

- **SemVer.** Before 1.0.0: MINOR for new features and any breaking change, PATCH for fixes. From
  1.0.0 on: MAJOR for breaking changes.
- **One version** for the crate and its bindings.
- **`CHANGELOG.md`** (Keep a Changelog) has an entry for every change to the public API of the
  crate or of a binding, or to calculated results. A correction says what was wrong and since
  which version it is fixed.

## 9. Toolchain

- **Edition 2024.** The minimum supported Rust version is `rust-version` in `Cargo.toml`; CI builds
  and tests with it, so that it stays true.
- **rustfmt** for formatting, **clippy** (`all` and `pedantic`) with warnings as errors, rustdoc,
  built for the public and the private items, with warnings as errors.
- **The published package** holds the library only: `references/`, `tests/`, `.github/` and the
  process documents but `docs/process/conventions.md` are excluded in `Cargo.toml`, and
  `cargo package` builds what remains.

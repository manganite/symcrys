# Guide – symcrys (Rust)

The binding rules of the crate: what it is, how it treats its sources, how its API is shaped, and
how correctness is secured. They apply to every change, by anyone. A rule that does not fit a case
is changed here, once the change is agreed (`CLAUDE.md`), in the same pull request; it is not
bypassed. How work in this repository is done is in [`CLAUDE.md`](CLAUDE.md).

## 1. Purpose and scope

- The crate `symcrys` computes crystallographic symmetry: groups as data, group generation,
  symbols and settings, derived properties, site symmetry, Wyckoff positions, orbits, crystal forms,
  changes of coordinates, and the forms of property tensors.
- It holds **calculations, not presentation.** LaTeX, SVG, relation strings, view models and
  display names in other languages stay in the applications.
- **Symmetry only.** Applications of the results (second-harmonic source terms, laboratory
  geometry, simulation) are not part of the crate.
- It is a library in its own right: usable without any particular application, extensible to
  further kinds of groups (frieze, layer, rod and space groups), English throughout (identifiers,
  comments, documentation, commit messages).
- **The domain is that of [symcrys](https://github.com/manganite/symcrys)**, the TypeScript and
  Python library: the same ITC conventions, symbols and settings, and the same order of results
  wherever results refer to each other by the index of an operation. The version this crate
  follows is recorded in [`tests/pins/SOURCE.md`](tests/pins/SOURCE.md).
- **Rust first.** The crate is not a port that mirrors the structure of symcrys. Its API, module
  layout, internal data flow and numeric contracts follow the best Rust design; where that differs
  from symcrys in behaviour (stricter input types, an overflow error where symcrys gives a rounded
  number, other defaults), the difference is recorded per pin or function in
  [`tests/pins/DEVIATIONS.md`](tests/pins/DEVIATIONS.md) and covered by a test. A workaround that
  symcrys needs for its language is not carried over.
- **Bindings** for Python (`PyO3`, `maturin`, NumPy) and for browsers and Node (`wasm-bindgen`) are
  workspace members under `crates/` (`crates/symcrys-py`, `crates/symcrys-wasm`). They convert at
  the boundary and compute nothing of their own.

## 2. ITC as the standard

- **One convention: ITC.** Conventions, symbols and nomenclature follow the _International Tables
  for Crystallography_: Vol. A for the crystal classes and the plane groups, Vol. D for the
  magnetic point groups and property tensors, Vol. E for the frieze groups. There is no other
  convention and no option to choose one.
- **Reference edition:** ITA 6th ed. (2016). Exception: what comes from the space-group tables
  (Ch. 2.3) is anchored in the 5th ed. (2006, Part 7).
- **The conventions** (frames, settings, symbols, keys, tolerances) are those of symcrys's
  [`docs/conventions.md`](https://github.com/manganite/symcrys/blob/main/docs/conventions.md), at
  the version recorded in `tests/pins/SOURCE.md`. A convention is decided there, not here; a
  question of convention that arises in this crate is taken to symcrys.
- **Families symcrys does not have** are the exception: their conventions are decided in this
  repository and stated here, and their print transcriptions live in its `references/`.
  - **Frieze groups:** ITC Vol. E, 2nd ed. (2010), Part 2, pp. 32–38. One setting per group, (ab):
    the lattice translations are ℤa, a along x. The symbols, origins, Wyckoff positions and
    asymmetric units are those printed there. The point group of a frieze group is the plane point
    group of its geometric class, as Vol. E names it, without a setting. A point is taken modulo
    ℤa: x modulo 1, y as it is, and a multiplicity counts the points per period a. A point in
    floating point is set onto the most special Wyckoff position within the tolerance, of those of
    equal multiplicity the nearest, and of those equally near the one whose point it is set onto
    is least, by x, then by y; the tolerance is taken per coordinate in units of a and b, the
    distance along a modulo 1 and along b as it is. The Wyckoff distances are measured as in the
    plane: per coordinate, to a point the larger of the two coordinate differences and to a line
    the amount by which both coordinates move at once onto it (along an axis, the one that
    moves), x modulo 1 and y as it is; in a basis (a, b), which the operations of the group must
    keep, Euclidean in its metric; of points equally near, the least, by x, then by y.
- **No special solutions for applications.** An application's choice is no reason for behaviour of
  the API; an application whose frame, setting or symbol differs from ITC converts in the
  application.
- **Settings are those ITC prints.** A setting is selected by its ITC symbol, with its index as a
  second handle.
- **Signs of axes:** the axis of an operation (for a reflection, its normal) carries the sign of
  its Seitz symbol (ITA 2016 § 1.4.2), in every entry point.
- **Birss is a second print check**, not a source: Birss's tables are carried into the ITC frame
  and compared there. Nothing is derived from Birss.

## 3. Own structure: data minimal, everything else computed

- **Library data are only:**
  - generators and centrings;
  - the time-reversal assignment of the black-and-white groups;
  - vocabulary (names of crystal forms, of lattices; the Schoenflies symbol of each of the 32
    classes);
  - explicitly named convention data that cannot be derived (each one marked as such in the code).
- **Everything else is computed** from these: operations and their order, Wyckoff positions,
  crystal forms, Hermann–Mauguin symbols, signs of axes, cell changes, tensor forms.
- **No library module holds a table in printed form or printed order**, except vocabulary, named by
  its content, never by the table that prints it. Library data keep ITA's order where the API gives
  that order back: the selected generators, the inequalities of an asymmetric unit. Notation in
  results (`x,-y,z`, `h,0,l`, symbols) is formatted output of computed structures.
- **`references/` is only the anchor of the tests**, never the source of an API result.
- **Names say what a thing is in crystallographic terms.** The usual notation of the field (symbols,
  Wyckoff letters, Miller indices, group numbers) is used as it is. A print source is cited in a
  comment or in rustdoc, never in a name of library code; test-only code may be named after the
  anchor it checks.
- **Equivalent things are named by one recognisable scheme**, so that the name of one tells the
  names of the others.

## 4. Library code

Library code is everything in `src/` except `#[cfg(test)]` modules.

- **No I/O, no `unsafe`** (`#![forbid(unsafe_code)]`).
- **No required runtime dependencies.** `serde` (`Serialize`/`Deserialize`) is behind the optional
  feature `serde`; `serde_json` and other tools of the tests are dev-dependencies only. A new
  runtime dependency, optional or not, is a decision of its own (`CLAUDE.md`).
- **No panic on public input.** A panic, an `unwrap` or `expect` that input of a caller can reach,
  is a bug; `expect` is allowed only on an invariant of the library's own data, with a message that
  names the invariant.
- **Checked integer arithmetic.** Integer arithmetic on data of a caller is checked (`i128`
  intermediates, exact rationals); a result that cannot be represented is
  `ErrorKind::ArithmeticOverflow`, never a wrapped or rounded value. A big integer is computed with
  only for an exact decision where the rounding would hide the answer, never for a returned value.
- **One arithmetic core.** Small integer, rational and floating-point matrices and vectors of
  dimension 2 and 3 have one implementation (const generics where practical): determinant, product,
  application, unimodularity, inverse. No module keeps a copy of its own.
- **Exact data are authoritative.** Lattice operations (integer matrices with rational translations
  and time reversal) are the catalogue data; Cartesian forms are derived from them, never rounded
  back.
- **One validated group type** holds the prepared operations and, on demand, the product table; its
  constructors tell generators from a complete group. Identification, site symmetry, orbits and
  tensors use it. It is `pub(crate)` first; a public group type is added only once the internal
  interface has proven itself.
- **Types over strings.** Invariants are typed (`(det, trace, time_reversal)`), not string
  signatures; an input whose range is fixed by the domain is a type validated at construction.
- **All numeric tolerances and bounds live in the module `tolerances`**; no other module holds a
  magic literal.
- **One cache mechanism** for resolved settings and other expensive catalogue results. Performance
  work is driven by the benchmarks in `benches/`.
- `clippy::pedantic` is clean; every public item has rustdoc (`#![warn(missing_docs)]`).

## 5. The API

### Entry points

- **Three surfaces**, with the same function names wherever the notion is the same:
  - `symcrys`: the 32 crystal classes, without time reversal, excluded by the types;
  - `symcrys::magnetic`: the 122 magnetic point groups (types I, II and III) with time reversal;
  - `symcrys::plane`: the 17 plane groups and the 10 plane point groups.
- **The surface decides how a key is read.** `32` in `symcrys` is the crystal class; in
  `symcrys::magnetic` it is the white group, and a crystal without magnetic order has the grey group
  `321'`.
- **One implementation serves both point-group surfaces**: shared modules compute for all 122
  groups, and the crystallographic surface converts what comes in and leaves time reversal out of
  what goes back. Implementations live in domain modules; the surfaces re-export them.

### Shape of calls and results

- **Typed keys** (`PointGroupKey`, `MagneticPointGroupKey`, `PlaneGroupKey`, `PlanePointGroupKey`)
  with tolerant parsing through `FromStr` and `find_*`.
- **Fixed arrays at the boundary**: `Mat3 = [[f64; 3]; 3]`, `Vec3 = [f64; 3]`,
  `IntMat3 = [[i64; 3]; 3]`, `IntVec3 = [i64; 3]`, and their two-dimensional equivalents in `plane`.
- **A short function and one with options**: `fn(key)` for the default, `fn_with(key, options)`
  taking an options struct with `Default` and builder methods.
- **The suffix `_of`** means "of a list of operations" and only that (`site_symmetry(key, …)` beside
  `site_symmetry_of(operations, …)`).
- **What is fixed once a group is named is a field of `point_group(key)`** (system, order,
  centrosymmetric, polar, enantiomorphic, Laue class); a question asked of a list of operations is
  an `_of` function.
- **A property that is the question whether a tensor is allowed** is one entry of
  `TENSOR_PROPERTIES`, asked by `allows_property` and its relatives, never a function of its own.
- **Results are numbers, not text**: tensor forms as bases, index lists and coefficient rows;
  operations as matrices; descriptions as structured fields. "Not found" is `None`.
- Value types derive `Clone`, `Debug` and `PartialEq` (`Copy` where small), implement `FromStr` and
  `Display` where a text form exists, and carry `#[must_use]`.

### Input

- **Tolerant input** is a pure normalisation before the comparison (spaces, spellings of the
  overbar and the prime, the printed cubic and grey-group spellings, Schoenflies symbols, the short
  symbols of the plane groups of International Tables (1952)). It never changes the meaning: an
  input that could name two groups or settings is an error that lists the candidates, and a string
  the crate writes is read back as the same group or refused, never as another group.
- **A wrong input is an error, never a silent answer.** A vector in the wrong basis, a list that is
  not a group where a group is needed, an index symmetry that does not apply at the rank, a tolerance
  that cannot hold: each is refused with a message that says what is wrong and how to pass it.
- **One tolerance contract**: every function that compares numbers of a caller takes a tolerance,
  default `EPSILON`, with one check and one metric per kind of object.
- **Errors** are `SymcrysError` with an `ErrorKind` (`#[non_exhaustive]`) and a message that says
  what is wrong. A panic is a fault of the crate.

### Numbers

- Cartesian matrices are floating point, snapped to exact values during closure. Whatever lives in
  a lattice basis is exact: integer matrices W, translations as rationals in lowest terms.
- **A result is finite or refused.** A result that `f64` cannot hold, or one where a value on the
  way to it overflows, is an error that says so, never `inf` or `NaN`. Computations with cells of
  edges near either end of the range scale their vectors or the basis by powers of 2 first, so that
  a cell inside the range keeps the digits of the unscaled computation. `NaN` in comparisons is
  handled explicitly and documented.
- Indices into lists are 0-based; numbers that ITA or the crate assigns (settings, positions of a
  symbol, group numbers) count from 1.

## 6. Correctness and tests

- **Print is the authority.** Every crystallographic or physical claim is checked against a print
  source with its printed page; output of an application is never an authority.
- **Anti-circularity.** Expected values of correctness tests come from print, directly or by an
  independent derivation calibrated against print, never from the crate.
- **Three classes of fixtures**, recorded in each fixture's `source` or `note`: (a) print-verified;
  (b) independently derived and calibrated against (a); (c) behavioural pins captured from a
  known-good revision. Pins detect regressions and are no authority.
- **Pins come from symcrys.** `tests/pins/` holds the pins and fixtures of the symcrys version
  recorded in `tests/pins/SOURCE.md`, copied unchanged; they are compared by content, not by the
  length of a list. They are replaced by a newer copy, never edited to turn green. Where the crate
  deviates, the test states the deviation and `DEVIATIONS.md` lists it.
- **Safety net first.** Before a change of data or mathematics, the relevant fixture is extended
  and green.
- **Tolerances below the internal constants.** A function that takes a tolerance is tested at
  tolerances below every internal constant it uses, as well as at the public thresholds. Where a
  key and a list answer the same question, the test compares them on both sides of the tolerance.
- **Numbers that cannot be represented.** A function with a numeric result is tested with input
  whose result or intermediate values overflow or underflow (entries of 10²⁰⁰ and 10⁻²⁰⁰, subnormal
  numbers, integers near `i64::MAX`, singular matrices). The result is finite and right, or an
  error; never `inf`, `NaN`, a wrapped integer or a panic.
- **`references/`** holds transcriptions of printed tables with source and printed page, copied
  from symcrys. A file changes only by transcription from print or by correction against it, and
  such a change is made in symcrys first; the transcriptions of a family symcrys does not have (§2)
  are made and corrected here.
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

- **Every kind of information has one place** (`CLAUDE.md`, "Where things go"); elsewhere it is
  linked, not repeated.
- **The current state only.** Documentation, comments and rustdoc describe what holds now. How it
  was reached (alternatives, discussions, earlier versions) is kept in issues, pull requests,
  `CHANGELOG.md` and git.
- **Neutral wording.** Rules and documentation state what holds, not who said it or when: no names
  of persons, no dates of decisions, no quotations from conversations, no issue numbers in what
  users read. A rule may carry a one-line reason where that prevents reopening a question.
  `tests/wording.rs` enforces this.
- **One description of every public item: its rustdoc comment.** The documentation of bindings is
  generated from it or links to it. A print source is cited there.
- **Everything shown runs**: examples in rustdoc and in the README are doctests.
- **The README is short**: what the crate is, how to add it, one example, how to develop.

## 8. Versions and changes

- **SemVer.** Before 1.0.0: MINOR for new features and any breaking change, PATCH for fixes. From
  1.0.0 on: MAJOR for breaking changes.
- **One version** for the crate and its bindings.
- **`CHANGELOG.md`** (Keep a Changelog) has an entry for every change to the public API or to
  calculated results. A correction says what was wrong and since which version it is fixed.

## 9. Toolchain

- **Edition 2024.** The minimum supported Rust version is `rust-version` in `Cargo.toml`; CI builds
  and tests with it, so that it stays true.
- **rustfmt** for formatting, **clippy** (`all` and `pedantic`) with warnings as errors, rustdoc with
  warnings as errors.
- **The published package** holds the library only: `references/`, `tests/`, `.github/` and the
  process documents are excluded in `Cargo.toml`, and `cargo package` builds what remains.

## 10. The new implementation

`crates/symcrys-next` is built beside the current crate until it replaces it. The rules above apply
to it; where they differ, this section holds for it, and at the switchover it becomes part of §4
and §5.

- **Four surfaces, one path per item.** The crate root holds the crystal classes with their settings
  and analyses, and the types every family shares (numbers, matrices and vectors, operations and
  their time reversal, lattices, cells and indices, the analyses of point groups and the affine
  analyses of groups with a lattice of translations, generic in the dimension, Cartesian operations
  and groups, tensors, tolerances, errors); `magnetic` the magnetic point groups and the tensor
  specifications and properties with a time parity, which they and a caller's group with time
  reversal ask for; `plane` the plane groups and plane point groups and the two-dimensional types
  the root does not hold, among them those the frieze groups use too; `frieze` the frieze groups.
  The layers are private modules, so that every public item has exactly one public path;
  `tolerances` is public with the numeric bounds only, `Tolerance`, its kinds and `EPSILON` being
  at the root.
- **Errors** are one `#[non_exhaustive]` enum `Error` with a variant per kind of failure, each
  carrying the data that describe it (the operation that overflowed, the text that did not parse);
  its `Display` form is a sentence for people. A caller reacts to the variant, never to the text.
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
  trigonometry of arbitrary angles: `sin` and `cos` of a caller's cell angles and `atan2` of the
  angles between directions, between planes and of a cell from its basis, exact at the multiples
  of 30° and 45° and at 0°, 90° and 180°; tests compare these results within a named tolerance.
- **Keys are named after their family** as ITC names it: `CrystalClass`, `MagneticPointGroup`
  (white, grey and black-and-white), `BlackWhitePointGroup`, `PlaneGroup`, `PlanePointGroup`,
  `FriezeGroup`, and so on for further families (`SpaceGroup`, `MagneticSpaceGroup`). A variant
  that names one group is named after its short Hermann–Mauguin symbol: an overbar is `Bar`, `/`
  is `Over`, a prime `'` is `P`, a name that would begin with a digit begins with `_`, and a letter
  is upper case where it is the first letter of the symbol or the first letter after `Bar`, `Over`
  or `P` (`MBar3M`, `_4Mm`, `_4POverMmmP`).
- **Angles are `f64` in degrees** at the API: cell parameters and the results of angles between
  directions and planes.
- **A floating-point result is finite or refused**: an input that is not finite is
  `Error::NotFinite`, a result above `f64::MAX` in magnitude or a non-zero result that would
  underflow to zero is `Error::OutOfRange`, the zero vector where a direction is needed
  `Error::ZeroVector`, a zero determinant where an inverse is needed `Error::Singular`. Three kinds
  of result are rounded instead: a component of a unit vector, which is below 1 and becomes zero
  below the subnormal range; a coordinate of a point in floating point set onto a symmetry element
  (a site, a nearest point), which becomes zero below the subnormal range; and a measure compared
  with a tolerance (a deviation, an orthogonality defect), which becomes zero below the subnormal
  range and infinite above `f64::MAX`. Whether a matrix is conditioned well enough for its purpose
  is judged where that purpose is known, not by the inverse.
- **Tolerances are typed by their kind**: `Tolerance<Operations>`, `Tolerance<Directions>`,
  `Tolerance<Points>`, `Tolerance<Metric>`, `Tolerance<IndexSymmetry>`, with the metrics and bounds
  of symcrys's conventions, validated once at construction (`Error::InvalidTolerance`), default
  `EPSILON`, all in the module `tolerances` of the crate. A tolerance of one kind cannot be passed
  where another is compared.
- **A call whose only option is a tolerance** takes it as such: `fn_with(…, tolerance)` takes the
  `Tolerance<K>` itself, which has its default and is validated; an options struct (§5) is
  introduced only once a second option exists.

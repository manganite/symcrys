# AGENTS.md – symcrys (Rust)

Rules and architectural decisions for `symcrys_rust` (crate `symcrys`). They ensure continuity across
sessions and contributors.

## 1. Working Agreement

- **Language:** Conversations with the maintainer are in German; all repository contents (code,
  identifiers, comments, Rustdoc, commit messages, documentation) are in English.
- **Incremental milestones:** Build step by step along the dependency graph (Step 0 foundation →
  Step 1 linear algebra, lattice & cell geometry → Step 2 point-group core → Step 3 identification,
  orbits, Wyckoff & crystal forms → Step 4 property tensors → Step 5 plane groups → Step 6 full
  `api.pins.json` parity → **Step 6.5 Rust-native consolidation** → Step 7 `crates/symcrys-py`
  and `crates/symcrys-wasm`).
- **Step 6.5 (before any binding work):** (a) content-level characterization tests and benchmarks,
  (b) shared checked arithmetic core, (c) validated groups, (d) API/facade clean-up, (e) upstream
  sync. Bindings are built only on the consolidated API.
- **Rust first, upstream second:** `symcrys_rust` is a standalone Rust library, not a port that must
  mirror the TypeScript structure. Preserve the **domain semantics** of
  [`manganite/symcrys`](https://github.com/manganite/symcrys) (ITC conventions, symbols, settings, and
  the order of results wherever they refer to each other by operation index). The API shape, module
  layout, internal data flow, and numeric contracts follow the best Rust design, even if this
  deviates from upstream. If a better Rust solution than this document describes exists, change this
  document together with the code.
- **Documented deviations:** Every deliberate behavioural difference from upstream (stricter input
  types, overflow errors instead of `inf`/`NaN`, different defaults) is recorded per pin or
  function in `tests/pins/DEVIATIONS.md` and covered by a test.
- **Critical engineering, not blind translation:** Write idiomatic, type-safe Rust internally. Verify algorithms mathematically and
  against `references/`. If you find a bug, edge-case gap, or suboptimal design in the upstream TypeScript
  code, do **not** copy it blindly — report it to the maintainer with options before deciding how to
  handle it.
- **No guessing on conventions:** Ambiguities in crystallographic convention or API design are
  raised with the maintainer (with options and a recommendation) before implementing.

## 2. Upstream Synchronization & References

- **Pinned upstream anchor:** `tests/pins/SOURCE.md` records the `symcrys` version and commit hash
  from which `references/` and `tests/pins/` were taken.
- **Sync check:** Before starting each major milestone (or when requested), check `manganite/symcrys`
  (`CHANGELOG.md`, entry points, `references/`, `api.pins.json`) for upstream changes and keep
  `tests/pins/SOURCE.md` in sync.
- **Reuse existing references:** Use `references/` (print transcriptions) and `tests/pins/` as the
  test oracle in Rust integration tests. Do not re-derive tables from primary PDFs unless explicitly
  requested.

## 3. Architecture & Rust API Design

- **Crate & Workspace layout:**
  - Root crate `symcrys` (`src/`): published pure-Rust library for `crates.io`.
  - Future bindings as workspace members under `crates/`:
    - `crates/symcrys-py`: `PyO3` + `maturin` + `rust-numpy` (native Python / NumPy ergonomics).
    - `crates/symcrys-wasm`: `wasm-bindgen` for Browser and Node with a thin idiomatic TS wrapper.
- **Zero required runtime dependencies:** `symcrys` has no mandatory runtime dependencies.
  `serde` (`Serialize`/`Deserialize`) is behind an optional `serde` feature flag; `serde_json` is a
  `dev-dependency` only.
- **Rust best practices:**
  - `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, `clippy::pedantic` clean.
  - Idiomatic `Result<T, SymcrysError>` (`#[non_exhaustive] ErrorKind`), `#[must_use]`,
    `Copy`/`Clone`/`Debug`/`PartialEq` on value types, `FromStr` / `Display` where appropriate.
  - **No panics on public input:** all integer arithmetic on caller data is checked (`i128`
    intermediates, exact `Rational`/big-integer fallback); unrepresentable results are
    `ErrorKind::ArithmeticOverflow`, never `inf`/`NaN`/wrapped values. `NaN` handling in comparisons
    is explicit and documented.
  - All numeric tolerances and bounds live in `src/tolerances.rs` — never scatter magic literals.
- **Layered internals (no duplicated arithmetic):**
  - One shared checked arithmetic core (small integer matrices/vectors of dimension 2 and 3 via
    const generics where practical: determinant, product, application, unimodularity, inverse). No
    module-local copies.
  - Exact lattice operations (integer matrices plus translation / time reversal) are the
    authoritative catalogue data; Cartesian forms are derived, never rounded back.
  - An internal validated group type (`pub(crate)` first) holds the prepared operation list and, on
    demand, the product table. The constructor distinguishes generators from a complete group.
    Identification, site symmetry, orbits, and tensors reuse it. A public group type is added only
    after the internal interface has proven itself.
  - Typed invariants (e.g. `(det, trace, time_reversal)`) instead of string signatures; typed
    inputs (e.g. `TensorRank`, validated at construction) wherever the domain range is fixed.
  - Resolved-setting data and other expensive catalogue results are cached through one uniform
    mechanism; performance work is driven by benchmarks, not guesses.
- **Three API surfaces** (function names match across surfaces where the domain concept is the
  same; implementation lives in domain modules and the surfaces re-export them):
  - Top-level (`symcrys`): the 32 crystal classes without time reversal (excluded at compile time by
    types).
  - `symcrys::magnetic`: all 122 magnetic point groups (types I, II, III) with time reversal.
  - `symcrys::plane`: the 17 plane groups and 10 plane point groups.
- **Keys, types & options:**
  - Typed key enums (`PointGroupKey`, `MagneticPointGroupKey`, `PlaneGroupKey`, `PlanePointGroupKey`)
    with tolerant string parsing (`FromStr` / `find_*`).
  - Fixed-array type aliases at the public boundary: `Mat3 = [[f64; 3]; 3]`, `Vec3 = [f64; 3]`,
    `IntMat3 = [[i64; 3]; 3]`, `IntVec3 = [i64; 3]` (and 2D equivalents for `plane`).
  - Short default function (`fn(key)`) plus `fn_with(key, options)` taking an `Options` struct with
    `Default` and builder methods. Rust-specific inputs may be stricter than upstream.

## 4. Quality Gates & Git Workflow

Additional requirements: baseline pins are checked by content, not only by list length;
benchmarks (first call vs. repeated calls, rank-4 tensor forms, catalogue operations per setting)
live under `benches/` (dev-dependencies only) and guide optimizations; arithmetic edge cases
(overflow, huge/tiny magnitudes, singular matrices) have dedicated tests.

Run all gates before committing:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --no-default-features
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

- Keep `references/`, `tests/`, `.github/`, and `AGENTS.md` excluded from the `crates.io` tarball
  via `exclude` in `Cargo.toml`.
- Repo-local git identity uses `6277652+manganite@users.noreply.github.com` (GitHub GH007).
- Commit incrementally per milestone with clear English messages.

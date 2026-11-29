# AGENTS.md – symcrys (Rust)

Rules and architectural decisions for `symcrys_rust` (crate `symcrys`). They ensure continuity across
sessions and contributors.

## 1. Working Agreement

- **Language:** Conversations with the maintainer are in German; all repository contents (code,
  identifiers, comments, Rustdoc, commit messages, documentation) are in English.
- **Incremental milestones:** Build step by step along the dependency graph (Step 0 foundation →
  Step 1 linear algebra, lattice & cell geometry → Step 2 point-group core → Step 3 identification,
  orbits, Wyckoff & crystal forms → Step 4 property tensors → Step 5 plane groups → Step 6 full
  `api.pins.json` parity → Step 7 `crates/symcrys-py` and `crates/symcrys-wasm`).
- **Critical engineering, not blind translation:** Preserve the domain semantics, ITC conventions,
  and external API contract of [`manganite/symcrys`](https://github.com/manganite/symcrys), while
  writing idiomatic, type-safe Rust internally. Verify algorithms mathematically and against
  `references/`. If you find a bug, edge-case gap, or suboptimal design in the upstream TypeScript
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
  - All numeric tolerances and bounds live in `src/tolerances.rs` (`EPSILON`, `ToleranceKind`, etc.) —
    never scatter small tolerance magic literals across other library modules.
- **Three API surfaces with matching function names:**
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
    `Default` and builder methods.

## 4. Quality Gates & Git Workflow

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

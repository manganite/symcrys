# symcrys (Rust)

Crystallographic symmetry in Rust, following the _International Tables for Crystallography_ (ITC),
on one exact core for every family of groups: the 32 crystal classes and the 122 magnetic point
groups, the 10 plane point groups and the 17 plane groups, the 7 frieze groups, and the 2 point
groups and 2 space groups of one dimension. Each group has its settings, operations and symbols;
the crate computes Wyckoff positions, site symmetry and orbits, symmetry elements, crystal forms,
changes of coordinates and the forms of property tensors. The pins of computed results of its
predecessor [symcrys](https://github.com/manganite/symcrys) run as a regression test; the crate
has no required runtime dependencies (`serde` behind the feature `serde`).

The crate is not yet on crates.io, and the repository is private; with access to it, add the crate
from the repository:

```toml
[dependencies]
symcrys = { git = "https://github.com/manganite/symcrys_rust" }
```

```rust
use symcrys::Uvw;
use symcrys::crystal_classes::CrystalClass;

fn main() -> Result<(), symcrys::Error> {
    let class: CrystalClass = "m-3m".parse()?;
    assert_eq!(class.order(), 48);
    let setting = class.default_setting();
    let site = setting.site_symmetry(Uvw([1, 1, 0]))?;
    assert_eq!(site.multiplicity, 12);
    Ok(())
}
```

## Development

The oldest supported Rust is `rust-version` in `Cargo.toml`. The gates, as CI runs them on every
pull request:

```bash
cargo fmt --all -- --check                                           # fmt
cargo clippy --workspace --all-targets --all-features -- -D warnings # clippy
cargo test --workspace --no-default-features                         # test (includes tests/wording.rs)
cargo test --workspace --all-features                                # test (all features)
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features   # doc, then again
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --document-private-items
cargo package --locked -p symcrys          # package: the published crate builds alone
                                           #   (add --allow-dirty on uncommitted changes)
cargo +<rust-version> test --workspace --all-features --locked       # msrv
cargo bench                                # timings of the heavy calls (benches/), each case in
                                           #   a fresh process; not a gate
```

The rules for code and documentation: [`GUIDE.md`](GUIDE.md); the working process for
contributors, human or agent: [`CLAUDE.md`](CLAUDE.md).

## Releases

1. Before it: the audits (`CLAUDE.md`, "Audits") and the check of symcrys (`CLAUDE.md`,
   "Following symcrys"), their findings fixed or recorded in issues.
2. Release pull request: `version` in `Cargo.toml` (and `Cargo.lock` by `cargo update -p symcrys`);
   move the `Unreleased` entries of `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD` and update the
   link definitions at the bottom.
3. After the merge: `git fetch origin`, check that `origin/main` is the merge commit of the release
   pull request, then `git tag -a vX.Y.Z -m "symcrys X.Y.Z" origin/main && git push origin vX.Y.Z`.
4. From a clean checkout of the tag: `cargo publish`.

## Licence

[MIT](LICENSE) © 2026 Thomas Lottermoser

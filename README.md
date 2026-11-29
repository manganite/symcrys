# symcrys (Rust)

Crystallographic symmetry in Rust: the 32 crystal classes, the 122 magnetic point groups, the 17
plane groups and 10 plane point groups, and the forms of property tensors of rank 0 to 4, following
the _International Tables for Crystallography_ (ITC). The domain is that of
[symcrys](https://github.com/manganite/symcrys); the crate has no required runtime dependencies
(`serde` behind the feature `serde`).

The crate is not yet on crates.io, and the repository is private; with access to it, add the crate
from the repository:

```toml
[dependencies]
symcrys = { git = "https://github.com/manganite/symcrys_rust" }
```

```rust
use symcrys::{PointGroupKey, SymcrysError, TensorPropertyName, allows_property, point_group, tensor_form};

fn main() -> Result<(), SymcrysError> {
    let key: PointGroupKey = "-43m".parse()?;
    assert_eq!(point_group(key).order, 24);
    assert!(allows_property(key, TensorPropertyName::Piezoelectric));

    // Piezoelectric tensor of -43m: one independent component, d14 = d25 = d36.
    let form = tensor_form(key, TensorPropertyName::Piezoelectric)?;
    assert_eq!(form.parameters.len(), 1);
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
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features   # doc
cargo package --locked -p symcrys          # package: the published crate builds alone
                                           #   (add --allow-dirty on uncommitted changes)
cargo +<rust-version> test --workspace --all-features --locked       # msrv
cargo bench -p symcrys-next                # timings of the heavy calls, each case in a fresh
                                           #   process; the baseline of the new implementation
cargo bench -p symcrys                     # timings of the current crate (benches/), not a gate
```

The rules for code and documentation: [`GUIDE.md`](GUIDE.md); the working process for
contributors, human or agent: [`CLAUDE.md`](CLAUDE.md).

## Releases

1. Release pull request: `version` in `Cargo.toml` (and `Cargo.lock` by `cargo update -p symcrys`);
   move the `Unreleased` entries of `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD` and update the
   link definitions at the bottom.
2. After the merge: `git fetch origin`, check that `origin/main` is the merge commit of the release
   pull request, then `git tag -a vX.Y.Z -m "symcrys X.Y.Z" origin/main && git push origin vX.Y.Z`.
3. From a clean checkout of the tag: `cargo publish`.

## Licence

[MIT](LICENSE) © 2026 Thomas Lottermoser

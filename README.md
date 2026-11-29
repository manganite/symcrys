# symcrys (Rust)

Rust port of [symcrys](https://github.com/manganite/symcrys): crystallographic symmetry calculations
for the 32 crystal classes, the 122 magnetic point groups, the 17 plane groups and 10 plane point
groups, and property tensors of rank 0 to 4, following the _International Tables for Crystallography_
(ITC).

> **Status:** Early incremental port from `symcrys` (`0.16.0`). See [`tests/pins/SOURCE.md`](tests/pins/SOURCE.md)
> for the pinned upstream reference tables and regression pins.

## Goals

1. **Idiomatic Rust crate (`symcrys`)** with zero required runtime dependencies (optional `serde` feature).
2. **Verified against ITC & `symcrys` pins:** tests run directly against the print transcriptions in
   `references/` and the regression pins in `tests/pins/`.
3. **Native bindings (planned workspace members under `crates/`):** Python (`PyO3` + `maturin` + NumPy)
   and TypeScript/JavaScript (`wasm-bindgen`).

## Development

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --no-default-features
cargo test --all-features
cargo doc --no-deps
```

## License

[MIT](LICENSE) © 2026 Thomas Lottermoser

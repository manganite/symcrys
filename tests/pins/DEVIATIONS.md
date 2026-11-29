# Rust API deviations

- `orbit` and `orbit_with` (crystallographic and magnetic) return
  `ArithmeticOverflow` when an exact orbit component falls outside the signed
  64-bit range. Rust accepts signed 64-bit indices and computes their images
  exactly.
- `linalg::inverse` returns `ArithmeticOverflow` for a nonsingular matrix
  whose inverse contains an entry outside the finite `f64` range.
- `linalg::matrices_equal` returns false when either matrix contains a
  non-finite entry, including when both matrices contain the same infinity.

These cases are covered by `tests/checked_arithmetic.rs`.

## The new implementation (`crates/symcrys-next`)

- `CellAngles::is_cell_with_volume_ratio` refuses a least volume ratio
  outside [0, 1] before it reads the angles; symcrys's `isValidCell` returns
  `false` for angles out of range before it checks the ratio.
- Cosines and sines at the multiples of 30° and 45° are the correctly rounded
  values (cos 30° = 0.8660254037844386, √3/2); symcrys computes them from the
  radians (`Math.cos`, 0.8660254037844387).

These cases are covered by `crates/symcrys-next/src/lattice/cell.rs` and
`crates/symcrys-next/src/math/trig.rs`.

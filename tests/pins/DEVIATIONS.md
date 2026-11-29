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

//! The native module `symcrys._native` of the Python package `symcrys`, built with `PyO3`.
//!
//! It converts at the boundary and computes nothing of its own (GUIDE.md §5, "Bindings"); the
//! package `python/symcrys` re-exports it and is the API of the package.

use pyo3::pymodule;

/// The native module `symcrys._native`.
#[pymodule]
mod _native {
    use pyo3::pyfunction;

    /// The version of the package, which is that of the crate `symcrys`.
    #[pyfunction]
    #[must_use]
    fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

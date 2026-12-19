//! The native module `symcrys._native` of the Python package `symcrys`, built with `PyO3`.
//!
//! It converts at the boundary and computes nothing of its own (GUIDE.md §5, "Bindings"); the
//! package `python/symcrys` re-exports it and is the API of the package. The conversions of
//! numbers, arrays and errors are in `boundary` and `errors`; each other module binds a part of
//! the API of the crate.

mod boundary;
mod change;
mod errors;
mod keys;

use pyo3::pymodule;

/// The native module `symcrys._native`.
#[pymodule]
mod _native {
    use pyo3::prelude::{Bound, PyModule, PyModuleMethods, PyResult};
    use symcrys::{
        Components, Directions, MetricTensors, Operations, Points, ToleranceKind, tolerances,
    };

    #[pymodule_export]
    use crate::change::CoordinateChange;
    #[pymodule_export]
    use crate::errors::defect_text;
    #[pymodule_export]
    use crate::keys::{key_compare, read_key};

    /// Adds `__version__`, the version of the package, which is that of the crate `symcrys`, and
    /// the constants of the module `tolerances` of the crate, which `symcrys.tolerances` and
    /// `symcrys.EPSILON` give (`crates/MAPPING.md`, decision 13).
    #[pymodule_init]
    fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add("__version__", env!("CARGO_PKG_VERSION"))?;
        module.add("EPSILON", symcrys::EPSILON)?;
        module.add("CALLER_GROUP_ORDER", tolerances::CALLER_GROUP_ORDER)?;
        module.add("CRYSTAL_CLASS_ORDER", tolerances::CRYSTAL_CLASS_ORDER)?;
        module.add(
            "WRITTEN_FRACTION_DENOMINATOR",
            tolerances::WRITTEN_FRACTION_DENOMINATOR,
        )?;
        module.add(
            "WRITTEN_FRACTION_EPSILON",
            tolerances::WRITTEN_FRACTION_EPSILON,
        )?;
        module.add("EXACT_GROUP_MATCH", tolerances::EXACT_GROUP_MATCH)?;
        module.add("FLAT_CELL_RATIO", tolerances::FLAT_CELL_RATIO)?;
        module.add("HALF_LEAST_DISTANCE", tolerances::HALF_LEAST_DISTANCE)?;
        module.add("EXACT_GROUP_PASSES", tolerances::EXACT_GROUP_PASSES)?;
        module.add("EXACT_GROUP_RESIDUAL", tolerances::EXACT_GROUP_RESIDUAL)?;
        module.add("LARGEST_EXACT_COUNT", tolerances::LARGEST_EXACT_COUNT)?;
        module.add("LINE_POINT_GROUP_ORDER", tolerances::LINE_POINT_GROUP_ORDER)?;
        module.add(
            "MAGNETIC_POINT_GROUP_ORDER",
            tolerances::MAGNETIC_POINT_GROUP_ORDER,
        )?;
        module.add("NEAR_COPIES_FACTOR", tolerances::NEAR_COPIES_FACTOR)?;
        module.add(
            "PLANE_POINT_GROUP_ORDER",
            tolerances::PLANE_POINT_GROUP_ORDER,
        )?;
        module.add("SYMMETRY_ELEMENT_COUNT", tolerances::SYMMETRY_ELEMENT_COUNT)?;
        module.add("OPERATIONS_TOLERANCE_BOUND", Operations::BOUND)?;
        module.add("DIRECTIONS_TOLERANCE_BOUND", Directions::BOUND)?;
        module.add("POINTS_TOLERANCE_BOUND", Points::BOUND)?;
        module.add("METRIC_TENSORS_TOLERANCE_BOUND", MetricTensors::BOUND)?;
        module.add("COMPONENTS_TOLERANCE_BOUND", Components::BOUND)?;
        Ok(())
    }
}

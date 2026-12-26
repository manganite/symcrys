//! The native module `symcrys._native` of the Python package `symcrys`, built with `PyO3`.
//!
//! It converts at the boundary and computes nothing of its own (GUIDE.md §5, "Bindings"); the
//! package `python/symcrys` re-exports it and is the API of the package. The conversions of
//! numbers, arrays and errors are in `boundary` and `errors`; each other module binds a part of
//! the API of the crate.

// The doc comments of the classes and methods are docstrings of Python, whose sections name types
// without backticks, as numpydoc reads them (GUIDE.md §5, "Bindings").
#![allow(clippy::doc_markdown)]

mod boundary;
mod cartesian;
mod cells;
mod change;
mod descriptions;
mod dimensions;
mod elements;
mod errors;
mod families;
mod forms;
mod groups;
mod indices;
mod keys;
mod lattice;
mod operations;
mod positions;
mod settings;
mod sites;
mod tensors;
mod vectors;
mod vocabulary;

use pyo3::pymodule;

/// The native module `symcrys._native`.
#[pymodule]
mod _native {
    use pyo3::prelude::{Bound, PyModule, PyModuleMethods, PyResult};
    use symcrys::{
        Components, Directions, MetricTensors, Operations, Points, ToleranceKind, tolerances,
    };

    #[pymodule_export]
    use crate::cartesian::{
        CartesianGroup, CartesianIdentified, CartesianOp, CartesianOperationDescription,
    };
    #[pymodule_export]
    use crate::cells::{
        MonoclinicCell, centred_orthorhombic_cell_default, centred_orthorhombic_cell_hash,
        lattice_cell_basis, lattice_cell_change_to, lattice_cell_hash, lattice_cell_lattice,
        rhombohedral_cell_default, rhombohedral_cell_hash,
    };
    #[pymodule_export]
    use crate::change::CoordinateChange;
    #[pymodule_export]
    use crate::descriptions::{
        AffineOperationDescription, DirectionElements, OperationDescription, SymbolPosition,
    };
    #[pymodule_export]
    use crate::elements::{
        AsymmetricUnit, AsymmetricUnitCondition, Facet, Inequality, SymmetryElement,
    };
    #[pymodule_export]
    use crate::errors::defect_text;
    #[pymodule_export]
    use crate::forms::CrystalForm;
    #[pymodule_export]
    use crate::groups::{AffineGroup, PointGroupMap};
    #[pymodule_export]
    use crate::indices::{Hkil, Hkl, SymbolicDirection, SymbolicIndex, SymbolicIndices, Uvtw, Uvw};
    #[pymodule_export]
    use crate::keys::{
        key_allowed_properties, key_allows_property, key_compare, key_crystal_class,
        key_crystal_system, key_is_centrosymmetric, key_is_enantiomorphic, key_is_polar,
        key_lattice_systems, key_laue_class, key_number, key_order, key_ordinal,
        key_patterson_symmetry, key_schoenflies_symbol, key_setting, key_setting_with,
        key_settings, key_shubnikov_symbol, key_standard_setting, key_symbol,
        magnetic_point_group_black_white, magnetic_point_group_black_white_point_group,
        magnetic_point_group_grey, magnetic_point_group_kind, magnetic_point_group_white,
        plane_group_bravais_lattice, plane_group_centring_translations, read_key,
    };
    #[pymodule_export]
    use crate::lattice::{
        CellAngles, CellParameters, CellRestrictions, LatticeBasis, PlaneCellParameters,
    };
    #[pymodule_export]
    use crate::operations::SymOp;
    #[pymodule_export]
    use crate::positions::{
        Coordinates, MagneticWyckoffPosition, WyckoffDistance, WyckoffPosition,
    };
    #[pymodule_export]
    use crate::settings::{FamilyGroupMap, Setting};
    #[pymodule_export]
    use crate::sites::{AffineIdentified, Identified, OrbitEntry, SiteSymmetry};
    #[pymodule_export]
    use crate::tensors::{
        ComponentClass, MagneticTensorSpec, OrthogonalMatrix, Tensor, TensorForm, TensorSpec,
    };
    #[pymodule_export]
    use crate::vocabulary::{
        bravais_lattice_conventional_cell, bravais_lattice_is_centred, bravais_lattice_symbol,
        cell_angle_symbol, cell_choice_number, cell_choice_read, cell_parameter_read,
        cell_parameter_symbol, crystal_family_symbol, crystal_form_type_eigensymmetry,
        crystal_form_type_faces, crystal_form_type_hhl_condition, crystal_form_type_names,
        crystal_system_crystal_family, crystal_system_lattice_systems, eigensymmetry_hash,
        eigensymmetry_read, eigensymmetry_text, intrinsic_symmetry_applies_at,
        lattice_system_bravais_lattices, lattice_system_holohedry,
        line_crystal_form_type_eigensymmetry, line_crystal_form_type_faces,
        line_crystal_form_type_names, magnetic_tensor_property_read, magnetic_tensor_property_spec,
        magnetic_tensor_property_voigt_factors, member_compare, member_default,
        orthorhombic_setting_basis, orthorhombic_setting_symbol, plane_bravais_lattice_is_centred,
        plane_bravais_lattice_symbol, plane_crystal_family_symbol, plane_crystal_form_type_edges,
        plane_crystal_form_type_eigensymmetry, plane_crystal_form_type_names,
        plane_crystal_system_crystal_family, plane_crystal_system_lattice_systems,
        plane_lattice_system_bravais_lattices, plane_lattice_system_holohedry, read_member,
        tensor_property_spec, tensor_rank_number, tensor_rank_read, unique_axis_letter,
        voigt_factor_factor,
    };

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
        module.add(
            "WRITTEN_TRANSLATION_DENOMINATOR",
            tolerances::WRITTEN_TRANSLATION_DENOMINATOR,
        )?;
        module.add(
            "WRITTEN_TRANSLATION_PLACES",
            tolerances::WRITTEN_TRANSLATION_PLACES,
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

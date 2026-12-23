//! The cells of the Bravais lattices of space (`crates/MAPPING.md`, the module `lattices`):
//! `MonoclinicCell`, a class with its two fields, and `LatticeCell`, `CentredOrthorhombicCell` and
//! `RhombohedralCell`, enumerations with data (rule D), each a class of the layer with one class
//! per variant. A value of these crosses the boundary as the object of its variant with its
//! fields: the native module reads the variant by its class, a class of the layer, and its fields,
//! and makes the object of the variant of a result. Their methods, hashes and defaults are
//! functions of this module, which the classes of the layer call.

use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyclass, pyfunction};
use pyo3::pymethods;
use pyo3::types::{PyTuple, PyType, PyTypeMethods};
use symcrys::lattices::{
    CentredOrthorhombicCell, LatticeCell, MonoclinicCell as CrateMonoclinicCell, RhombohedralCell,
};

use crate::boundary::{Of, Place, Refusal, Result, hashed, instance, matrix_result, type_name};
use crate::change::CoordinateChange;
use crate::vocabulary::Member;

/// The module of the layer that holds the classes of the cells.
const MODULE: &str = "symcrys.lattices";

/// The class `name` of the module of the lattices of the layer.
fn class<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    py.import(MODULE)?.getattr(name)
}

/// A cell of a monoclinic lattice, given by its unique axis and its cell choice.
///
/// Parameters
/// ----------
/// unique_axis : UniqueAxis
///     The axis along the twofold axis or normal to the mirror plane.
/// cell_choice : CellChoice
///     Which edges are chosen normal to it.
///
/// Raises
/// ------
/// TypeError
///     For a value of another type.
///
/// See Also
/// --------
/// symcrys.lattices.LatticeCell : The cell with its lattice, and the change to another cell.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/lattices.html#the-cells-of-the-bravais-lattices>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#changes-of-coordinates>.
///
/// Examples
/// --------
/// A centred monoclinic lattice with unique axis b has a C-centred cell in cell choice 1, the
/// standard one, and an I-centred cell in cell choice 3. The change from one to the other:
///
/// >>> from symcrys.lattices import CellChoice, LatticeCell
/// >>> from symcrys.lattices import MonoclinicCell, UniqueAxis
/// >>> c_centred = LatticeCell.MS(MonoclinicCell.default())
/// >>> i_centred = MonoclinicCell(UniqueAxis.B, CellChoice.Three)
/// >>> str(c_centred.change_to(LatticeCell.MS(i_centred)))
/// 'c,b,-a-c;0,0,0'
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys.lattices", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct MonoclinicCell(pub(crate) CrateMonoclinicCell);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl MonoclinicCell {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(unique_axis: &Bound<'_, PyAny>, cell_choice: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "MonoclinicCell";
        Ok(Self(CrateMonoclinicCell {
            unique_axis: Member::from_py(unique_axis, Place::argument(OPERATION, "unique_axis"))?,
            cell_choice: Member::from_py(cell_choice, Place::argument(OPERATION, "cell_choice"))?,
        }))
    }

    /// The standard cell, unique axis b and cell choice 1.
    ///
    /// Returns
    /// -------
    /// MonoclinicCell
    ///     The cell.
    ///
    /// Examples
    /// --------
    /// Its unique axis and its cell choice:
    ///
    /// >>> from symcrys.lattices import MonoclinicCell
    /// >>> cell = MonoclinicCell.default()
    /// >>> str(cell.unique_axis), str(cell.cell_choice)
    /// ('b', '1')
    #[staticmethod]
    fn default() -> Self {
        Self(CrateMonoclinicCell::default())
    }

    /// The unique axis.
    ///
    /// Returns
    /// -------
    /// UniqueAxis
    ///     The axis.
    ///
    /// Examples
    /// --------
    /// The unique axis of the standard cell:
    ///
    /// >>> from symcrys.lattices import MonoclinicCell
    /// >>> MonoclinicCell.default().unique_axis
    /// <UniqueAxis.B: 'b'>
    #[getter]
    fn unique_axis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.unique_axis.object(py)
    }

    /// The cell choice.
    ///
    /// Returns
    /// -------
    /// CellChoice
    ///     The choice of the edges normal to the unique axis.
    ///
    /// Examples
    /// --------
    /// The cell choice of the standard cell:
    ///
    /// >>> from symcrys.lattices import MonoclinicCell
    /// >>> MonoclinicCell.default().cell_choice
    /// <CellChoice.One: '1'>
    #[getter]
    fn cell_choice<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.cell_choice.object(py)
    }

    /// The fields, as the constructor takes them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "MonoclinicCell(unique_axis={}, cell_choice={})",
            self.unique_axis(py)?.repr()?,
            self.cell_choice(py)?.repr()?
        ))
    }

    /// The class and the fields, which its constructor takes, by which `pickle` and `copy` make
    /// the cell again.
    #[allow(clippy::type_complexity)]
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> PyResult<(Bound<'py, PyType>, (Bound<'py, PyAny>, Bound<'py, PyAny>))> {
        let py = slf.py();
        let this = slf.get();
        Ok((
            slf.get_type(),
            (this.unique_axis(py)?, this.cell_choice(py)?),
        ))
    }
}

/// The object of a monoclinic cell of a result.
fn monoclinic_object(py: Python<'_>, cell: CrateMonoclinicCell) -> Result<Bound<'_, PyAny>> {
    Ok(Bound::new(py, MonoclinicCell(cell))?.into_any())
}

/// The name of the variant of the class `outer` of the layer whose object `value` is; `None`
/// where it is no object of a variant of the class.
fn variant(value: &Bound<'_, PyAny>, outer: &str) -> Result<Option<String>> {
    let ty = value.get_type();
    let name = ty.name()?.to_string();
    let found = class(value.py(), outer)?.getattr(name.as_str()).ok();
    Ok(found.filter(|v| v.is(&ty)).map(|_| name))
}

/// The refusal of a value at `place` that is no object of a variant of the class `outer`.
fn no_variant(value: &Bound<'_, PyAny>, place: Place<'_>, outer: &str) -> Refusal {
    Refusal::Type(format!(
        "{}: {place} must be a variant of {outer}, not {}",
        place.operation,
        type_name(value)
    ))
}

/// The field `name` of the object `value` of a variant of the class `outer`, a member of the
/// enumeration `T`, read as the constructor of the class takes it.
fn member_of<T: Member>(
    value: &Bound<'_, PyAny>,
    outer: &'static str,
    name: &'static str,
) -> Result<T> {
    T::from_py(&value.getattr(name)?, Place::argument(outer, name))
}

/// The centred orthorhombic cell that the object `value` of a variant of the class
/// `CentredOrthorhombicCell` at `place` holds.
fn centred_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<CentredOrthorhombicCell> {
    const CLASS: &str = "CentredOrthorhombicCell";
    Ok(match variant(value, CLASS)?.as_deref() {
        Some("Conventional") => {
            CentredOrthorhombicCell::Conventional(member_of(value, CLASS, "orthorhombic_setting")?)
        }
        Some("Primitive") => CentredOrthorhombicCell::Primitive,
        _ => return Err(no_variant(value, place, CLASS)),
    })
}

/// The object of a centred orthorhombic cell of a result.
fn centred_object(py: Python<'_>, cell: CentredOrthorhombicCell) -> Result<Bound<'_, PyAny>> {
    let class = class(py, "CentredOrthorhombicCell")?;
    Ok(match cell {
        CentredOrthorhombicCell::Conventional(s) => {
            class.getattr("Conventional")?.call1((s.object(py)?,))?
        }
        CentredOrthorhombicCell::Primitive => class.getattr("Primitive")?.call0()?,
    })
}

/// The cell of a rhombohedral lattice that the object `value` of a variant of the class
/// `RhombohedralCell` at `place` holds.
fn rhombohedral_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<RhombohedralCell> {
    const CLASS: &str = "RhombohedralCell";
    Ok(match variant(value, CLASS)?.as_deref() {
        Some("Rhombohedral") => RhombohedralCell::Rhombohedral,
        Some("Hexagonal") => RhombohedralCell::Hexagonal(
            member_of(value, CLASS, "triple_hexagonal_cell")?,
            member_of(value, CLASS, "rhombohedral_setting")?,
        ),
        Some("C1") => RhombohedralCell::C1,
        Some("C2") => RhombohedralCell::C2,
        Some("C3") => RhombohedralCell::C3,
        Some("A1") => RhombohedralCell::A1,
        Some("A2") => RhombohedralCell::A2,
        Some("A3") => RhombohedralCell::A3,
        _ => return Err(no_variant(value, place, CLASS)),
    })
}

/// The object of a cell of a rhombohedral lattice of a result.
fn rhombohedral_object(py: Python<'_>, cell: RhombohedralCell) -> Result<Bound<'_, PyAny>> {
    let class = class(py, "RhombohedralCell")?;
    let (name, fields): (&str, Vec<Bound<'_, PyAny>>) = match cell {
        RhombohedralCell::Rhombohedral => ("Rhombohedral", vec![]),
        RhombohedralCell::Hexagonal(triple, setting) => {
            ("Hexagonal", vec![triple.object(py)?, setting.object(py)?])
        }
        RhombohedralCell::C1 => ("C1", vec![]),
        RhombohedralCell::C2 => ("C2", vec![]),
        RhombohedralCell::C3 => ("C3", vec![]),
        RhombohedralCell::A1 => ("A1", vec![]),
        RhombohedralCell::A2 => ("A2", vec![]),
        RhombohedralCell::A3 => ("A3", vec![]),
    };
    Ok(class.getattr(name)?.call1(PyTuple::new(py, fields)?)?)
}

/// The cell of a Bravais lattice that the object `value` of a variant of the class `LatticeCell`
/// at `place` holds, its fields read as the constructor of the class takes them.
fn lattice_cell_of(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<LatticeCell> {
    const CLASS: &str = "LatticeCell";
    let monoclinic = || -> Result<CrateMonoclinicCell> {
        let name = "monoclinic_cell";
        let field = value.getattr(name)?;
        Ok(
            instance::<MonoclinicCell>(&field, Place::argument(CLASS, name), "MonoclinicCell")?
                .get()
                .0,
        )
    };
    let centred = || {
        let name = "centred_orthorhombic_cell";
        centred_of(&value.getattr(name)?, Place::argument(CLASS, name))
    };
    let rhombohedral = || {
        let name = "rhombohedral_cell";
        rhombohedral_of(&value.getattr(name)?, Place::argument(CLASS, name))
    };
    Ok(match variant(value, CLASS)?.as_deref() {
        Some("AP") => LatticeCell::AP,
        Some("MP") => LatticeCell::MP(monoclinic()?),
        Some("MS") => LatticeCell::MS(monoclinic()?),
        Some("OP") => LatticeCell::OP(member_of(value, CLASS, "orthorhombic_setting")?),
        Some("OS") => LatticeCell::OS(member_of(value, CLASS, "orthorhombic_setting")?),
        Some("OI") => LatticeCell::OI(centred()?),
        Some("OF") => LatticeCell::OF(centred()?),
        Some("TP") => LatticeCell::TP(member_of(value, CLASS, "primitive_tetragonal_cell")?),
        Some("TI") => LatticeCell::TI(member_of(value, CLASS, "body_centred_tetragonal_cell")?),
        Some("HP") => LatticeCell::HP(member_of(value, CLASS, "hexagonal_cell")?),
        Some("HR") => LatticeCell::HR(rhombohedral()?),
        Some("CP") => LatticeCell::CP,
        Some("CI") => LatticeCell::CI(member_of(value, CLASS, "centred_cubic_cell")?),
        Some("CF") => LatticeCell::CF(member_of(value, CLASS, "centred_cubic_cell")?),
        _ => return Err(no_variant(value, place, CLASS)),
    })
}

/// The object of a cell of a Bravais lattice of a result: the object of its variant of the class
/// `LatticeCell` of the layer.
pub(crate) fn lattice_cell_object(py: Python<'_>, cell: LatticeCell) -> Result<Bound<'_, PyAny>> {
    let (name, field): (&str, Option<Bound<'_, PyAny>>) = match cell {
        LatticeCell::AP => ("AP", None),
        LatticeCell::MP(m) => ("MP", Some(monoclinic_object(py, m)?)),
        LatticeCell::MS(m) => ("MS", Some(monoclinic_object(py, m)?)),
        LatticeCell::OP(s) => ("OP", Some(s.object(py)?)),
        LatticeCell::OS(s) => ("OS", Some(s.object(py)?)),
        LatticeCell::OI(c) => ("OI", Some(centred_object(py, c)?)),
        LatticeCell::OF(c) => ("OF", Some(centred_object(py, c)?)),
        LatticeCell::TP(c) => ("TP", Some(c.object(py)?)),
        LatticeCell::TI(c) => ("TI", Some(c.object(py)?)),
        LatticeCell::HP(c) => ("HP", Some(c.object(py)?)),
        LatticeCell::HR(c) => ("HR", Some(rhombohedral_object(py, c)?)),
        LatticeCell::CP => ("CP", None),
        LatticeCell::CI(c) => ("CI", Some(c.object(py)?)),
        LatticeCell::CF(c) => ("CF", Some(c.object(py)?)),
    };
    let variant = class(py, "LatticeCell")?.getattr(name)?;
    Ok(match field {
        Some(field) => variant.call1((field,))?,
        None => variant.call0()?,
    })
}

/// The place of the value of whose class a method of the layer is called (`LatticeCell.lattice`
/// of a value), which the layer passes.
fn receiver(operation: &'static str) -> Place<'static> {
    Place::argument(operation, "value")
}

/// `hash()` of a variant of `LatticeCell`: the crate's hash, equal for equal cells. Reading the
/// value checks its fields, as the constructor of a variant does.
#[pyfunction]
pub(crate) fn lattice_cell_hash(value: &Bound<'_, PyAny>) -> PyResult<u64> {
    Ok(hashed(&lattice_cell_of(value, receiver("LatticeCell"))?))
}

/// `LatticeCell.lattice()`.
#[pyfunction]
pub(crate) fn lattice_cell_lattice<'py>(
    py: Python<'py>,
    value: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let cell = lattice_cell_of(value, receiver("LatticeCell.lattice"))?;
    Ok(cell.lattice().object(py)?)
}

/// `LatticeCell.basis()`.
#[pyfunction]
pub(crate) fn lattice_cell_basis<'py>(
    py: Python<'py>,
    value: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let cell = lattice_cell_of(value, receiver("LatticeCell.basis"))?;
    Ok(matrix_result(py, &cell.basis())?)
}

/// `LatticeCell.change_to(to)`.
#[pyfunction]
pub(crate) fn lattice_cell_change_to<'py>(
    py: Python<'py>,
    value: &Bound<'_, PyAny>,
    to: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    const OPERATION: &str = "LatticeCell.change_to";
    let cell = lattice_cell_of(value, receiver(OPERATION))?;
    let to = lattice_cell_of(to, Place::argument(OPERATION, "to"))?;
    Ok(CoordinateChange::result(
        py,
        cell.change_to(to).of(OPERATION)?,
    )?)
}

/// `hash()` of a variant of `CentredOrthorhombicCell`, as `lattice_cell_hash`.
#[pyfunction]
pub(crate) fn centred_orthorhombic_cell_hash(value: &Bound<'_, PyAny>) -> PyResult<u64> {
    Ok(hashed(&centred_of(
        value,
        receiver("CentredOrthorhombicCell"),
    )?))
}

/// `CentredOrthorhombicCell.default()`: the crate's default.
#[pyfunction]
pub(crate) fn centred_orthorhombic_cell_default(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    Ok(centred_object(py, CentredOrthorhombicCell::default())?)
}

/// `hash()` of a variant of `RhombohedralCell`, as `lattice_cell_hash`.
#[pyfunction]
pub(crate) fn rhombohedral_cell_hash(value: &Bound<'_, PyAny>) -> PyResult<u64> {
    Ok(hashed(&rhombohedral_of(
        value,
        receiver("RhombohedralCell"),
    )?))
}

/// `RhombohedralCell.default()`: the crate's default.
#[pyfunction]
pub(crate) fn rhombohedral_cell_default(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
    Ok(rhombohedral_object(py, RhombohedralCell::default())?)
}

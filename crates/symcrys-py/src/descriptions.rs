//! The descriptions of the operations of a point group and the positions of its symbol
//! (`crates/MAPPING.md`, "Descriptions of operations", "Symmetry elements and asymmetric units"):
//! `OperationDescription`, a value with a text form; `SymbolPosition` and `DirectionElements`,
//! results that only the crate makes. Each holds the crate's value of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    DirectionElements as Elements, OperationDescription as Description, SymbolPosition as Position,
};

use crate::boundary::{Place, Refusal, Result, list, object, quoted, reduced, text};
use crate::dimensions::{dimensional, with_dimension};
use crate::indices::{Uvw, dimension_of_text, parsed_in};
use crate::vocabulary::Member;

dimensional!(
    /// The crate's `OperationDescription` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyDescription(Description)
);

dimensional!(
    /// The crate's `DirectionElements` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyElements(Elements)
);

dimensional!(
    /// The crate's `SymbolPosition` of the dimension 1, 2 or 3.
    #[derive(Clone, PartialEq, Eq)]
    AnyPosition(Position)
);

/// The description of a point operation, which its Seitz symbol writes (ITA 2016 § 1.4.2,
/// p. 50): its kind, the order n of a rotation or a rotoinversion (2 for a reflection), the axis
/// or the normal [uvw] with the sign of the Seitz symbol, the sense of a rotation of order above 2,
/// and whether it reverses time. ``str()`` writes the crate's text (``3+_111``, ``m_010``,
/// ``-4-'_001``), which the constructor reads with its dimension. The crate's
/// ``OperationDescription``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.OperationDescription.html>.
///
/// >>> description = OperationDescription("3+_111", dimension=3)
/// >>> description.kind, description.n, description.axis, description.sense
/// (<OperationKind.Rotation: 'Rotation'>, 3, Uvw(1, 1, 1), <Sense.Plus: 'Plus'>)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct OperationDescription(AnyDescription);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl OperationDescription {
    /// The description that the crate reads from the text `text` in the dimension `dimension`:
    /// ``1``, ``-1``, ``2_010``, ``3+_111``, ``m_001``, a prime after the symbol for time reversal.
    ///
    /// Raises `ParseError` for a text of another form, followed by the dimensions in which the
    /// crate reads it where it reads it in others, `ValueError` for a dimension other than 1, 2 or
    /// 3, and `TypeError` for a text that is no `str` or one without its dimension.
    ///
    /// >>> OperationDescription("m_10", dimension=2).axis
    /// Uvw(1, 0)
    #[new]
    #[pyo3(signature = (text, *, dimension))]
    fn new(text: &Bound<'_, PyAny>, dimension: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "OperationDescription";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        let n = dimension_of_text(Some(dimension), OPERATION)?;
        parsed_in(&text, n, OPERATION, |t, m| match m {
            1 => t.parse::<Description<1>>().map(AnyDescription::from),
            2 => t.parse::<Description<2>>().map(AnyDescription::from),
            _ => t.parse::<Description<3>>().map(AnyDescription::from),
        })
        .map(Self)
    }

    /// The kind of the operation, a member of `OperationKind`.
    ///
    /// >>> OperationDescription("-4+_001", dimension=3).kind
    /// <OperationKind.Rotoinversion: 'Rotoinversion'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyDescription, |d| d.kind.object(py))
    }

    /// The order n of a rotation or a rotoinversion, 2 for a reflection, 1 for the identity and
    /// the inversion.
    ///
    /// >>> OperationDescription("6-_001", dimension=3).n
    /// 6
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion or the normal of a reflection, a `Uvw` with the
    /// sign of the Seitz symbol; `None` for the identity and the inversion.
    ///
    /// >>> OperationDescription("2_1-10", dimension=3).axis
    /// Uvw(1, -1, 0)
    #[getter]
    fn axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .axis
            .map(|a| Uvw::result(py, a))
            .transpose())
    }

    /// The sense of a rotation or a rotoinversion of order above 2, a member of `Sense`; `None`
    /// otherwise.
    ///
    /// >>> OperationDescription("4-_001", dimension=3).sense
    /// <Sense.Minus: 'Minus'>
    #[getter]
    fn sense<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDescription, |d| d
            .sense
            .map(|s| s.object(py))
            .transpose())
    }

    /// Whether the operation reverses time.
    ///
    /// >>> OperationDescription("2'_001", dimension=3).has_time_reversal
    /// True
    #[getter]
    fn has_time_reversal(&self) -> bool {
        with_dimension!(&self.0, AnyDescription, |d| d.has_time_reversal)
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyDescription, |d| d.to_string())
    }

    /// The text and the dimension, as the constructor takes them.
    fn __repr__(&self) -> String {
        format!(
            "OperationDescription({}, dimension={})",
            quoted(&self.__str__()),
            self.0.dimension()
        )
    }

    /// The class, the text and the dimension, which its constructor takes, by which `pickle` and
    /// `copy` make the value again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        reduced(
            &slf.get_type(),
            vec![object(py, this.__str__())?],
            &[("dimension", object(py, this.0.dimension())?)],
        )
    }
}

impl OperationDescription {
    /// The object of a description of a result.
    pub(crate) fn result(
        py: Python<'_>,
        description: impl Into<AnyDescription>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(description.into()))?.into_any())
    }
}

/// The elements of a point group along one symmetry direction of its symbol: the direction,
/// whether a mirror is normal to it and, in space, the highest rotation n and the highest
/// rotoinversion n̄ (n = 3, 4, 6) about it. A result that only the crate makes. The crate's
/// ``DirectionElements``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.DirectionElements.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> elements = CrystalClass.FourOverMmm.default_setting().symbol_positions()[0].directions[0]
/// >>> elements.direction(), elements.rotation(), elements.has_mirror()
/// (Uvw(0, 0, 1), 4, True)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DirectionElements(AnyElements);

/// The refusal of a question of the elements of space, of dimension 3, for those of another
/// dimension (decision 17).
fn not_of_space(method: &str, dimension: usize) -> Refusal {
    Refusal::Value(format!(
        "DirectionElements.{method}: a question of the elements of space, of dimension 3, where \
         these are of dimension {dimension}"
    ))
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl DirectionElements {
    /// The symmetry direction, a `Uvw`.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.FourMm.default_setting().symbol_positions()[0].directions[1].direction()
    /// Uvw(0, 1)
    fn direction<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElements, |e| Uvw::result(py, e.direction()))
    }

    /// Whether a mirror is normal to the direction.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> positions = PlanePointGroup.ThreeM.default_setting().symbol_positions()
    /// >>> positions[0].directions[0].has_mirror()
    /// True
    fn has_mirror(&self) -> bool {
        with_dimension!(&self.0, AnyElements, |e| e.has_mirror())
    }

    /// The highest order of a rotation about the direction, `None` where there is none. Of the
    /// elements of space only.
    ///
    /// Raises `ValueError` for the elements of another dimension.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Six22.default_setting().symbol_positions()[1].directions[0].rotation()
    /// 2
    fn rotation(&self) -> Result<Option<u8>> {
        match &self.0 {
            AnyElements::Three(e) => Ok(e.rotation()),
            other => Err(not_of_space("rotation", other.dimension())),
        }
    }

    /// The highest order n = 3, 4 or 6 of a rotoinversion about the direction, `None` where there
    /// is none. Of the elements of space only.
    ///
    /// Raises `ValueError` for the elements of another dimension.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> positions = CrystalClass.Bar43M.default_setting().symbol_positions()
    /// >>> positions[0].directions[0].rotoinversion()
    /// 4
    fn rotoinversion(&self) -> Result<Option<u8>> {
        match &self.0 {
            AnyElements::Three(e) => Ok(e.rotoinversion()),
            other => Err(not_of_space("rotoinversion", other.dimension())),
        }
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self) -> String {
        with_dimension!(&self.0, AnyElements, |e| {
            let direction: Vec<String> = e.direction().0.iter().map(i64::to_string).collect();
            let mirror = if e.has_mirror() { "True" } else { "False" };
            match &self.0 {
                AnyElements::Three(e) => format!(
                    "DirectionElements(direction=Uvw({}), rotation={}, rotoinversion={}, \
                     has_mirror={mirror})",
                    direction.join(", "),
                    optional(e.rotation()),
                    optional(e.rotoinversion())
                ),
                _ => format!(
                    "DirectionElements(direction=Uvw({}), has_mirror={mirror})",
                    direction.join(", ")
                ),
            }
        })
    }
}

/// An optional number as Python writes it.
fn optional(n: Option<u8>) -> String {
    n.map_or_else(|| "None".to_owned(), |n| n.to_string())
}

impl DirectionElements {
    /// The object of the elements of a result.
    fn result(py: Python<'_>, elements: impl Into<AnyElements>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(elements.into()))?.into_any())
    }
}

/// A position of the Hermann–Mauguin symbol of a setting along its symmetry directions
/// (ITA 2016 Table 2.1.3.1, p. 151): its number from 1, the entry of the full symbol at it, and
/// the elements along each of its directions. A result that only the crate makes. The crate's
/// ``SymbolPosition``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.SymbolPosition.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> [p.symbol for p in CrystalClass.Three2.setting(2).symbol_positions()]
/// ['3', '1', '2']
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq)]
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SymbolPosition(AnyPosition);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymbolPosition {
    /// The number of the position in the symbol, counted from 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.default_setting().symbol_positions()[2].position
    /// 3
    #[getter]
    fn position(&self) -> usize {
        with_dimension!(&self.0, AnyPosition, |p| p.position)
    }

    /// The entry of the symbol at the position, with the primes of time reversal, as the full
    /// symbol writes it (``4/m``, ``-3``, ``1``); `None` where the symbol leaves the position out
    /// (positions 2 and 3 of the class 4).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.default_setting().symbol_positions()[2].symbol
    /// '2'
    #[getter]
    fn symbol(&self) -> Option<&'static str> {
        with_dimension!(&self.0, AnyPosition, |p| p.symbol)
    }

    /// The elements along each direction of the position, in the order of the set of directions
    /// (ITA 2016 Table 2.1.3.1).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> len(CrystalClass.MBar3M.default_setting().symbol_positions()[1].directions)
    /// 4
    #[getter]
    fn directions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyPosition, |p| list(
            py,
            p.directions.iter().copied(),
            |e| { DirectionElements::result(py, e) }
        ))
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let directions = self.directions(py)?.repr()?.to_string();
        let symbol = self.symbol().map_or_else(|| "None".to_owned(), quoted);
        Ok(format!(
            "SymbolPosition(position={}, symbol={symbol}, directions={directions})",
            self.position()
        ))
    }
}

impl SymbolPosition {
    /// The object of a position of a result.
    pub(crate) fn result<'py, P: Clone + Into<AnyPosition>>(
        py: Python<'py>,
        position: &P,
    ) -> Result<Bound<'py, PyAny>> {
        Ok(Bound::new(py, Self(position.clone().into()))?.into_any())
    }
}

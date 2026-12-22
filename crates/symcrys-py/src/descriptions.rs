//! The descriptions of the operations of a group and the positions of the symbol of a point group
//! (`crates/MAPPING.md`, "Descriptions of operations", "Symmetry elements and asymmetric units"):
//! `OperationDescription`, a value with a text form; `AffineOperationDescription`,
//! `SymbolPosition` and `DirectionElements`, results that only the crate makes. Each holds the
//! crate's value of its dimension.

use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    AffineOperationDescription as AffineDescription, DirectionElements as Elements,
    OperationDescription as Description, Rational, SymbolPosition as Position, Vector,
};

use crate::boundary::{Place, Refusal, Result, list, object, quoted, reduced, text, vector_result};
use crate::dimensions::{dimensional, with_dimension};
use crate::indices::{Uvw, dimension_of_text, parsed_in};
use crate::positions::Coordinates;
use crate::vocabulary::Member;

dimensional!(
    /// The crate's `OperationDescription` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyDescription(Description)
);

dimensional!(
    /// The crate's `AffineOperationDescription` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyAffineDescription(AffineDescription)
);

/// A description of an operation of the crate as an object of the package: an
/// `OperationDescription` of a point operation, an `AffineOperationDescription` of an operation
/// with a translation part.
pub(crate) trait Described: Copy {
    /// The object of the description.
    fn described(self, py: Python<'_>) -> Result<Bound<'_, PyAny>>;
}

impl<const N: usize> Described for Description<N>
where
    Description<N>: Into<AnyDescription>,
{
    fn described(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        OperationDescription::result(py, self)
    }
}

impl<const N: usize> Described for AffineDescription<N>
where
    AffineDescription<N>: Into<AnyAffineDescription>,
{
    fn described(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        AffineOperationDescription::result(py, self)
    }
}

/// An optional vector of a result as an array, or `None`.
pub(crate) fn optional_vector<'py, const N: usize>(
    py: Python<'py>,
    v: Option<&Vector<Rational, N>>,
) -> Result<Option<Bound<'py, PyAny>>> {
    v.map(|v| vector_result(py, v)).transpose()
}

/// An optional value as its `repr` writes it, `None` for none.
pub(crate) fn optional_repr(v: Option<Bound<'_, PyAny>>) -> PyResult<String> {
    Ok(match v {
        Some(v) => v.repr()?.to_string(),
        None => "None".to_owned(),
    })
}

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
/// (<OperationKind.Rotation: 'rotation'>, 3, Uvw(1, 1, 1), <Sense.Plus: 'positive'>)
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
    /// <OperationKind.Rotoinversion: 'rotoinversion'>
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
    /// <Sense.Minus: 'negative'>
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

/// The description of an operation (W, w) of a group with translations as ITA describes it under
/// "Symmetry operations" (ITA 2016 § 2.1.3.9, pp. 160–161), by the general procedure of ITA
/// (§ 1.2.2.4, pp. 15–17): its kind, the description of its linear part W (the R of its Seitz
/// symbol {R|w}), its translation vector, the location of its symmetry element, its intrinsic
/// translation and its inversion point, exact and in the basis of the setting. A result that only
/// the crate makes. The crate's ``AffineOperationDescription``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.AffineOperationDescription.html>.
///
/// >>> from symcrys.frieze_groups import FriezeGroup
/// >>> glide = FriezeGroup.P2mg.standard_setting().describe_operations()[3]
/// >>> glide.kind, str(glide.location), list(glide.intrinsic_translation)
/// (<AffineOperationKind.GlideReflection: 'glide reflection'>, 'x,0', [Fraction(1, 2), Fraction(0, 1)])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct AffineOperationDescription(AnyAffineDescription);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl AffineOperationDescription {
    /// The kind of the operation, a member of `AffineOperationKind`.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P2.standard_setting().describe_operations()[1].kind
    /// <AffineOperationKind.Rotation: 'rotation'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d.kind.object(py))
    }

    /// The linear part W described as a point operation, an `OperationDescription`: its n, sense
    /// and axis, the R of the Seitz symbol {R|w}; of an operation of a setting along the symmetry
    /// directions of the setting.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> str(PlaneGroup.P4.standard_setting().describe_operations()[2].linear)
    /// '4+'
    #[getter]
    fn linear<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| {
            OperationDescription::result(py, d.linear)
        })
    }

    /// The translation vector w of a translation, exact fractions; `None` for the other kinds.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> list(PlaneGroup.Cm.standard_setting().describe_operations()[2].translation)
    /// [Fraction(1, 2), Fraction(1, 2)]
    #[getter]
    fn translation<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| optional_vector(
            py,
            d.translation.as_ref()
        ))
    }

    /// The location of the symmetry element, a `Coordinates`, as ITA writes it after the symbol
    /// (``1/4,y``, ``x+1/2,-x``); `None` for the identity and a translation.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> str(PlaneGroup.P4gm.standard_setting().describe_operations()[7].location)
    /// 'x+1/2,-x'
    #[getter]
    fn location<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d
            .location
            .map(|c| Coordinates::result(py, c))
            .transpose())
    }

    /// The intrinsic translation of a screw rotation or a glide reflection, its screw part or its
    /// glide vector, exact fractions (ITA 2016 § 1.2.2.4, p. 16); `None` where it is zero.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> list(PlaneGroup.P4gm.standard_setting().describe_operations()[6].intrinsic_translation)
    /// [Fraction(1, 2), Fraction(1, 2)]
    #[getter]
    fn intrinsic_translation<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| optional_vector(
            py,
            d.intrinsic_translation.as_ref()
        ))
    }

    /// The inversion point of a rotoinversion, the one point it fixes, exact fractions; `None`
    /// for the other kinds.
    ///
    /// >>> from fractions import Fraction
    /// >>> op = SymOp([[0, 1, 0], [-1, 0, 0], [0, 0, -1]], [0, 0, Fraction(1, 2)])
    /// >>> list(op.describe().inversion_point)
    /// [Fraction(0, 1), Fraction(0, 1), Fraction(1, 4)]
    #[getter]
    fn inversion_point<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| optional_vector(
            py,
            d.inversion_point.as_ref()
        ))
    }

    /// The direction of the line of a reflection or a glide reflection of the plane, a `Uvw`;
    /// `None` for the other kinds and where the location is no line.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> FriezeGroup.P2mg.standard_setting().describe_operations()[2].line_direction()
    /// Uvw(0, 1)
    fn line_direction<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d
            .line_direction()
            .map(|u| Uvw::result(py, u))
            .transpose())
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
        Ok(format!(
            "AffineOperationDescription(kind={}, linear={}, translation={}, location={}, \
             intrinsic_translation={}, inversion_point={})",
            self.kind(py)?.repr()?,
            self.linear(py)?.repr()?,
            optional_repr(self.translation(py)?)?,
            optional_repr(self.location(py)?)?,
            optional_repr(self.intrinsic_translation(py)?)?,
            optional_repr(self.inversion_point(py)?)?
        ))
    }
}

impl AffineOperationDescription {
    /// The object of a description of a result.
    pub(crate) fn result(
        py: Python<'_>,
        description: impl Into<AnyAffineDescription>,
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
/// >>> elements = CrystalClass.FourOverMmm.standard_setting().symbol_positions()[0].directions[0]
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
    /// >>> PlanePointGroup.FourMm.standard_setting().symbol_positions()[0].directions[1].direction()
    /// Uvw(0, 1)
    fn direction<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElements, |e| Uvw::result(py, e.direction()))
    }

    /// Whether a mirror is normal to the direction.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> positions = PlanePointGroup.ThreeM.standard_setting().symbol_positions()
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
    /// >>> CrystalClass.Six22.standard_setting().symbol_positions()[1].directions[0].rotation()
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
    /// >>> positions = CrystalClass.Bar43M.standard_setting().symbol_positions()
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
    /// >>> CrystalClass.Mmm.standard_setting().symbol_positions()[2].position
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
    /// >>> CrystalClass.Mm2.standard_setting().symbol_positions()[2].symbol
    /// '2'
    #[getter]
    fn symbol(&self) -> Option<&'static str> {
        with_dimension!(&self.0, AnyPosition, |p| p.symbol)
    }

    /// The elements along each direction of the position, in the order of the set of directions
    /// (ITA 2016 Table 2.1.3.1).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> len(CrystalClass.MBar3M.standard_setting().symbol_positions()[1].directions)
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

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

use crate::boundary::{
    Place, Result, list, not_asked_of, object, quoted, reduced, text, vector_result,
};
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

/// What a point operation is, by the data of its Seitz symbol: its kind, its number n, its axis and
/// its sense.
///
/// ``str()`` writes the Seitz symbol, ``3+_111`` or ``m_1-10`` in space, ``4+`` or ``m_10`` in the
/// plane, ``m_1`` on a line, with a prime for time reversal, ``2'_001``. Given by
/// `Setting.describe_operations`, or made from its symbol, `text`, and the `dimension`, 1, 2 or 3;
/// the symbol is read as ``str()`` writes it, with white space around it.
///
/// Raises `ParseError` for a text that is no Seitz symbol of a point operation of the dimension,
/// `ValueError` for a dimension other than 1, 2 and 3, and `TypeError` for a text that is no `str`,
/// a dimension that is no `int` or one that is left out.
///
/// Printed source: ITA 2016 Tables 1.4.2.1–1.4.2.5 (pp. 52–53), the Seitz symbols with the
/// coordinates of their operations.
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#point-operations>.
///
/// >>> description = OperationDescription("3+_111", dimension=3)
/// >>> description.kind, description.n, description.axis, description.sense
/// (<OperationKind.Rotation: 'rotation'>, 3, Uvw(1, 1, 1), <Sense.Plus: 'positive'>)
/// >>> OperationDescription("m_10", dimension=2).axis
/// Uvw(1, 0)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct OperationDescription(AnyDescription);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl OperationDescription {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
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

    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    ///
    /// >>> OperationDescription("6-_001", dimension=3).n
    /// 6
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, a `Uvw`; `None`
    /// for the identity and the inversion.
    ///
    /// For an operation of a setting it is the symmetry direction along it, with the sign it has in
    /// the printed Seitz symbol, so that at least one index is positive: ``3+_-11-1`` in the
    /// crystal class ``m-3m``. An operation described by itself (`SymOp.describe`) belongs to no
    /// setting; its axis is the shortest lattice vector along it whose first non-zero index is
    /// positive. In space this is at times the opposite axis, about which the sense is the opposite
    /// too: the same operation, ``z,-x,-y``, is then ``3-_1-11``.
    ///
    /// In the plane a rotation has a point and no axis. The normal of a reflection is a lattice
    /// vector perpendicular to its line, in hexagonal axes [12] for the line along [10].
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

    /// The sense of a rotation or a rotoinversion with n = 3, 4 or 6, a member of `Sense`, which
    /// refers to the sign of `axis`; `None` for the others.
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

    /// Whether the operation is combined with time reversal; `False` for an operation of a group
    /// without time reversal.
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

/// What an operation (W, w) is: its kind, its linear part, the location of its symmetry element,
/// and its screw or glide vector.
///
/// The operation is described as it is given, not modulo the lattice: ``-x,-y`` is the rotation
/// about 0,0, ``-x+1,-y`` the one about 1/2,0. Every field is exact and in the basis of the
/// operation. Given by `Setting.describe_operations`, `SymOp.describe` and
/// `AffineGroup.describe_operations`.
///
/// Printed source: the blocks "Symmetry operations", of the plane groups ITA 2016 Chapter 2.2
/// (pp. 176–192), of the frieze groups ITC Vol. E (2010) Part 2 (pp. 32–38).
///
/// Guide: <https://manganite.github.io/symcrys/operations.html#operations-with-a-translation-part>.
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
    /// An operation whose screw or glide vector is a lattice vector is a screw rotation or a glide
    /// reflection as well, such as ``-x,-y,z+1``, although its axis is one of the rotation
    /// ``-x,-y,z``.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P2.standard_setting().describe_operations()[1].kind
    /// <AffineOperationKind.Rotation: 'rotation'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d.kind.object(py))
    }

    /// The linear part W described as a point operation, an `OperationDescription`: the R of the
    /// Seitz symbol {R|w}.
    ///
    /// For an operation of a setting, its axis has the sign it has in the printed Seitz symbol; for
    /// one described by itself, the axis is the one whose first non-zero index is positive, in
    /// space at times the opposite one (`OperationDescription.axis`).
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

    /// The vector w of a translation, an array of `Fraction`; `None` for the other kinds.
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

    /// The symmetry element, by the coordinates of its points, a `Coordinates`: ``1/4,1/4`` for a
    /// point, ``1/4,y`` or ``x+1/2,-x`` for a line, ``x,1/4,z`` for a plane; `None` for the
    /// identity and a translation.
    ///
    /// It is the point or axis of a rotation, the axis of a screw rotation, the plane or line of a
    /// reflection or a glide reflection, the axis of a rotoinversion and the point of an inversion.
    /// On a line and in the plane the text is the printed one. In space print at times writes the
    /// same element otherwise, ``x,x-1/4,1/8`` for ``x+1/4,x,1/8``.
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

    /// The screw vector of a screw rotation, along its axis, or the glide vector of a glide
    /// reflection, along its plane or line, an array of `Fraction`; `None` for the other kinds.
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

    /// The inversion point of a rotoinversion, the one point it leaves fixed, an array of
    /// `Fraction`; `None` for the other kinds. The inversion has its point as its `location`.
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

    /// The direction of the line of a reflection or a glide reflection of the plane, a `Uvw`: the
    /// shortest lattice vector along it whose first non-zero index is positive; `None` for the
    /// other kinds and for an operation of space or of a line.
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

/// The symmetry elements along one symmetry direction of a point group: whether a mirror is normal
/// to it and, in space, the highest rotation and the highest rotoinversion about it.
///
/// In the plane a rotation has a point and not an axis, so that only a mirror line is asked for; on
/// a line the mirror is the point of the reflection. Given by `Setting.symbol_positions`.
///
/// Guide: <https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol>.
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

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl DirectionElements {
    /// The symmetry direction, a `Uvw`, such as [001]. Its sign has no meaning: the elements along
    /// [-1-10] are those along [110].
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.FourMm.standard_setting().symbol_positions()[0].directions[1].direction()
    /// Uvw(0, 1)
    fn direction<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElements, |e| Uvw::result(py, e.direction()))
    }

    /// Whether a mirror is normal to the direction: a mirror plane, in the plane a mirror line, on
    /// a line the point of the reflection.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> positions = PlanePointGroup.ThreeM.standard_setting().symbol_positions()
    /// >>> positions[0].directions[0].has_mirror()
    /// True
    fn has_mirror(&self) -> bool {
        with_dimension!(&self.0, AnyElements, |e| e.has_mirror())
    }

    /// The highest n of a rotation about the direction, 2, 3, 4 or 6; `None` where there is none.
    ///
    /// Raises `ValueError` for a direction of the plane or of a line, about which there is no
    /// rotation.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Six22.standard_setting().symbol_positions()[1].directions[0].rotation()
    /// 2
    fn rotation(&self) -> Result<Option<u8>> {
        match &self.0 {
            AnyElements::Three(e) => Ok(e.rotation()),
            other => Err(not_asked_of(
                "DirectionElements.rotation",
                "elements",
                &[3],
                other.dimension(),
            )),
        }
    }

    /// The highest n of a rotoinversion n̄ about the direction, 3, 4 or 6; `None` where there is
    /// none. The rotoinversion 2̄ is the mirror normal to it (`has_mirror`).
    ///
    /// Raises `ValueError` for a direction of the plane or of a line, about which there is no
    /// rotation.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> positions = CrystalClass.Bar43M.standard_setting().symbol_positions()
    /// >>> positions[0].directions[0].rotoinversion()
    /// 4
    fn rotoinversion(&self) -> Result<Option<u8>> {
        match &self.0 {
            AnyElements::Three(e) => Ok(e.rotoinversion()),
            other => Err(not_asked_of(
                "DirectionElements.rotoinversion",
                "elements",
                &[3],
                other.dimension(),
            )),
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

/// One position of the Hermann–Mauguin symbol of a point group: its entry, and the symmetry
/// directions to which it refers, each with the elements along it.
///
/// The full symbol ``4/m 2/m 2/m`` has the positions of [001], of [100] and [010], and of [1-10]
/// and [110]. Given by `Setting.symbol_positions`.
///
/// Printed source: ITA 2016 Table 2.1.3.1 (p. 151), the symmetry directions of every position.
///
/// Guide: <https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol>.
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
    /// The number of the position, from 1; in the plane it counts the positions after the rotation
    /// point.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().symbol_positions()[2].position
    /// 3
    #[getter]
    fn position(&self) -> usize {
        with_dimension!(&self.0, AnyPosition, |p| p.position)
    }

    /// The entry of the full symbol at the position, such as ``4/m``, ``-3`` or ``1``, with the
    /// primes of time reversal, ``4'/m``; `None` where the symbol ends before it, as at the
    /// positions 2 and 3 of the class ``4``.
    ///
    /// An entry ``1`` says that the group has no symmetry along the directions, as the last one of
    /// ``3 2 1``.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mm2.standard_setting().symbol_positions()[2].symbol
    /// '2'
    #[getter]
    fn symbol(&self) -> Option<&'static str> {
        with_dimension!(&self.0, AnyPosition, |p| p.symbol)
    }

    /// The symmetry directions of the position, each with the elements along it, a list of
    /// `DirectionElements`: [100], [010] and [001] for the first position of a cubic class.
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

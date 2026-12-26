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
/// Those of a group are given by `Setting.describe_operations`; one is also made from its symbol.
///
/// Parameters
/// ----------
/// text : str
///     The Seitz symbol, as ``str()`` writes it, with white space around it or without: ``3+_111``
///     or ``m_1-10`` in space, ``4+`` or ``m_10`` in the plane, ``m_1`` on a line, with a prime for
///     time reversal, ``2'_001``.
/// dimension : int
///     1, 2 or 3.
///
/// Raises
/// ------
/// ParseError
///     For a text that is no Seitz symbol of a point operation of the dimension.
/// ValueError
///     For a dimension other than 1, 2 and 3.
/// TypeError
///     For a text that is no `str`, or a dimension that is no `int` or is left out.
///
/// See Also
/// --------
/// AffineOperationDescription : The description of an operation with a translation part.
/// CartesianOperationDescription : That of an operation in Cartesian coordinates.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/operations.html#point-operations>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#operations>.
///
/// Examples
/// --------
/// What the symbol of the threefold rotation about the body diagonal of a cube says:
///
/// >>> from symcrys import OperationDescription
/// >>> threefold = OperationDescription("3+_111", dimension=3)
/// >>> str(threefold.kind), threefold.n
/// ('rotation', 3)
/// >>> str(threefold.axis), str(threefold.sense)
/// ('[111]', 'positive')
///
/// The operations of the crystal class ``-4``, by their symbols:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("-4").standard_setting()
/// >>> [str(d) for d in setting.describe_operations()]
/// ['1', '2_001', '-4+_001', '-4-_001']
///
/// A reflection of the plane, with the normal of its line:
///
/// >>> str(OperationDescription("m_10", dimension=2).axis)
/// '[10]'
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
    /// Returns
    /// -------
    /// OperationKind
    ///     The kind. The inversion of the plane is a rotation, by 180°, that of the line a
    ///     reflection.
    ///
    /// Examples
    /// --------
    /// The operation 4̄ is a rotoinversion, a rotation by 90° followed by an inversion:
    ///
    /// >>> from symcrys import OperationDescription
    /// >>> OperationDescription("-4+_001", dimension=3).kind
    /// <OperationKind.Rotoinversion: 'rotoinversion'>
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyDescription, |d| d.kind.object(py))
    }

    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    ///
    /// Returns
    /// -------
    /// int
    ///     1, 2, 3, 4 or 6.
    ///
    /// Examples
    /// --------
    /// The numbers of a sixfold rotation, a reflection and the inversion:
    ///
    /// >>> from symcrys import OperationDescription
    /// >>> for symbol in ("6-_001", "m_001", "-1"):
    /// ...     print(symbol, OperationDescription(symbol, dimension=3).n)
    /// 6-_001 6
    /// m_001 2
    /// -1 1
    #[getter]
    fn n(&self) -> u8 {
        with_dimension!(&self.0, AnyDescription, |d| d.n)
    }

    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, a `Uvw`; `None`
    /// for the identity and the inversion.
    ///
    /// Returns
    /// -------
    /// Uvw or None
    ///     The direction. A rotation of the plane has a point and no axis, `None`. The normal of a
    ///     reflection of the plane is a lattice vector perpendicular to its line, in hexagonal axes
    ///     [12] for the line along [10].
    ///
    /// See Also
    /// --------
    /// OperationDescription.sense : The sense of rotation, which refers to the sign of the axis.
    ///
    /// Notes
    /// -----
    /// For an operation of a setting it is the symmetry direction along it, with the sign that it
    /// has, in space and in the plane, in the Seitz symbol of the International Tables, so that at
    /// least one index is positive: ``3+_-11-1`` in the crystal class ``m-3m``. An operation
    /// described by itself (`SymOp.describe`) belongs to no setting; its axis is the shortest
    /// lattice vector along it whose first non-zero index is positive. In space this is at times
    /// the opposite axis, about which the sense is the opposite too: the same operation,
    /// ``z,-x,-y``, is then ``3-_1-11``.
    ///
    /// Examples
    /// --------
    /// The axis of a twofold rotation and the normal of a reflection, of the same direction:
    ///
    /// >>> from symcrys import OperationDescription
    /// >>> str(OperationDescription("2_1-10", dimension=3).axis)
    /// '[1-10]'
    /// >>> str(OperationDescription("m_1-10", dimension=3).axis)
    /// '[1-10]'
    ///
    /// A rotation of the plane has none:
    ///
    /// >>> OperationDescription("4+", dimension=2).axis is None
    /// True
    ///
    /// The axis ``[-11-1]`` of a threefold rotation of the class ``m-3m``, and the opposite one
    /// where the same operation is described by itself:
    ///
    /// >>> from symcrys import SymOp
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> index = [str(op) for op in setting.operations()].index("z,-x,-y")
    /// >>> str(setting.describe_operations()[index])
    /// '3+_-11-1'
    /// >>> str(SymOp.parse("z,-x,-y", affine=True).describe().linear)
    /// '3-_1-11'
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
    /// Returns
    /// -------
    /// Sense or None
    ///     `Sense.Plus` or `Sense.Minus`, the ``+`` or ``-`` of the Seitz symbol.
    ///
    /// Examples
    /// --------
    /// The rotation by −90° about c, and a twofold rotation, which has no sense:
    ///
    /// >>> from symcrys import OperationDescription
    /// >>> OperationDescription("4-_001", dimension=3).sense
    /// <Sense.Minus: 'negative'>
    /// >>> OperationDescription("2_001", dimension=3).sense is None
    /// True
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
    /// Returns
    /// -------
    /// bool
    ///     `True` for a symbol with a prime.
    ///
    /// Examples
    /// --------
    /// The operation 2′ of a magnetic crystal:
    ///
    /// >>> from symcrys import OperationDescription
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
/// Given by `Setting.describe_operations`, `SymOp.describe` and `AffineGroup.describe_operations`.
/// The operation is described as it is given, not modulo the lattice: ``-x,-y`` is the rotation
/// about 0,0, ``-x+1,-y`` the one about 1/2,0. Every field is exact and in the basis of the
/// operation.
///
/// See Also
/// --------
/// OperationDescription : The description of a point operation.
/// SymmetryElement : A symmetry element of a group, with all operations about it.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/operations.html#operations-with-a-translation-part>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#operations>.
///
/// Examples
/// --------
/// The operations of the plane group ``p2mg`` and where their symmetry elements lie:
///
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> setting = PlaneGroup("p2mg").standard_setting()
/// >>> for description in setting.describe_operations():
/// ...     print(description.kind, "|", description.location)
/// identity | None
/// rotation | 0,0
/// reflection | 1/4,y
/// glide reflection | x,0
///
/// The glide reflection moves a point by half a period along its line:
///
/// >>> glide = setting.describe_operations()[3]
/// >>> [str(component) for component in glide.intrinsic_translation]
/// ['1/2', '0']
///
/// An operation of a space group, the screw rotation 4₁ about c:
///
/// >>> from symcrys import SymOp
/// >>> screw = SymOp.parse("-y,x,z+1/4", affine=True).describe()
/// >>> str(screw.kind), str(screw.linear), str(screw.location)
/// ('screw rotation', '4+_001', '0,0,z')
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
    /// Returns
    /// -------
    /// AffineOperationKind
    ///     The kind of the operation as it is given. One whose screw or glide vector is a lattice
    ///     vector is a screw rotation or a glide reflection as well, such as ``-x,-y,z+1``,
    ///     although its axis is one of the rotation ``-x,-y,z``.
    ///
    /// Examples
    /// --------
    /// The operations of the centred plane group ``cm``: a reflection, the centring translation and
    /// their product, a glide reflection:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("cm").standard_setting()
    /// >>> [str(d.kind) for d in setting.describe_operations()]
    /// ['identity', 'reflection', 'translation', 'glide reflection']
    #[getter]
    fn kind<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d.kind.object(py))
    }

    /// The linear part W described as a point operation, an `OperationDescription`: the R of the
    /// Seitz symbol {R|w}.
    ///
    /// Returns
    /// -------
    /// OperationDescription
    ///     The description. For an operation of a setting of a plane or frieze group, its axis has
    ///     the sign that it has in the Seitz symbol of the International Tables; for one described
    ///     by itself, the axis is the one whose first non-zero index is positive, in space at times
    ///     the opposite one (`OperationDescription.axis`).
    ///
    /// Examples
    /// --------
    /// The rotations of the plane group ``p4``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("p4").standard_setting()
    /// >>> [str(d.linear) for d in setting.describe_operations()]
    /// ['1', '2', '4+', '4-']
    #[getter]
    fn linear<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| {
            OperationDescription::result(py, d.linear)
        })
    }

    /// The vector w of a translation, an array of `Fraction`; `None` for the other kinds.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The components along the basis vectors.
    ///
    /// See Also
    /// --------
    /// AffineOperationDescription.intrinsic_translation : The screw or glide vector.
    ///
    /// Examples
    /// --------
    /// The centring translation of the plane group ``cm``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("cm").standard_setting()
    /// >>> centring = setting.describe_operations()[2]
    /// >>> [str(component) for component in centring.translation]
    /// ['1/2', '1/2']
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
    /// Returns
    /// -------
    /// Coordinates or None
    ///     The point or axis of a rotation, the axis of a screw rotation, the plane or line of a
    ///     reflection or a glide reflection, the axis of a rotoinversion or the point of an
    ///     inversion.
    ///
    /// Notes
    /// -----
    /// On a line and in the plane the text is that of the International Tables. In space they at
    /// times write the same element otherwise, ``x,x-1/4,1/8`` for ``x+1/4,x,1/8``.
    ///
    /// Examples
    /// --------
    /// The last operation of the plane group ``p4gm`` is a reflection in a diagonal line through
    /// the points 1/2, 0 and 0, 1/2:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("p4gm").standard_setting()
    /// >>> str(setting.describe_operations()[7].location)
    /// 'x+1/2,-x'
    ///
    /// The centre of an inversion of space at 0, 0, 1/4:
    ///
    /// >>> from symcrys import SymOp
    /// >>> inversion = SymOp.parse("-x,-y,-z+1/2", affine=True)
    /// >>> str(inversion.describe().location)
    /// '0,0,1/4'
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
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The components along the basis vectors.
    ///
    /// See Also
    /// --------
    /// AffineOperationDescription.translation : The vector of a translation.
    ///
    /// Examples
    /// --------
    /// The operation z + 1/2, x + 1/2, y is a rotation about a body diagonal of the cube with a
    /// shift along it, by a third of the diagonal:
    ///
    /// >>> from symcrys import SymOp
    /// >>> screw = SymOp.parse("z+1/2,x+1/2,y", affine=True).describe()
    /// >>> str(screw.kind), str(screw.linear)
    /// ('screw rotation', '3+_111')
    /// >>> [str(component) for component in screw.intrinsic_translation]
    /// ['1/3', '1/3', '1/3']
    ///
    /// A diagonal glide line of the plane group ``p4gm``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("p4gm").standard_setting()
    /// >>> glide = setting.describe_operations()[6]
    /// >>> str(glide.location)
    /// 'x,x'
    /// >>> [str(component) for component in glide.intrinsic_translation]
    /// ['1/2', '1/2']
    #[getter]
    fn intrinsic_translation<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| optional_vector(
            py,
            d.intrinsic_translation.as_ref()
        ))
    }

    /// The inversion point of a rotoinversion, the one point it leaves fixed, an array of
    /// `Fraction`; `None` for the other kinds.
    ///
    /// Returns
    /// -------
    /// ndarray of Fraction or None
    ///     The coordinates of the point. That of an inversion is its `location`.
    ///
    /// Examples
    /// --------
    /// The rotoinversion 4̄ about c with its inversion point at 0, 0, 1/4:
    ///
    /// >>> from symcrys import SymOp
    /// >>> op = SymOp.parse("y,-x,-z+1/2", affine=True).describe()
    /// >>> str(op.kind), str(op.location)
    /// ('rotoinversion', '0,0,z')
    /// >>> [str(coordinate) for coordinate in op.inversion_point]
    /// ['0', '0', '1/4']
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
    /// Returns
    /// -------
    /// Uvw or None
    ///     The direction, perpendicular to the axis of `linear`.
    ///
    /// Examples
    /// --------
    /// The mirror line of the plane group ``pm`` runs along b, its normal, in the Seitz symbol,
    /// along a:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("pm").standard_setting()
    /// >>> mirror = setting.describe_operations()[1]
    /// >>> str(mirror.line_direction()), str(mirror.linear)
    /// ('[01]', 'm_10')
    fn line_direction<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyAffineDescription, |d| d
            .line_direction()
            .map(|u| Uvw::result(py, u))
            .transpose())
    }

    /// The symbol of the operation of the plane or the line, as the International Tables write it
    /// for a plane group: the kind with the glide or translation vector, then the location of the
    /// element.
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol, such as ``4+ 0,0``, ``m 1/4,y``, ``a x,1/4``, ``g(1/2,1/2) x,x``,
    ///     ``t(1/2,1/2)`` or ``1``; on a line ``m 0``.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For an operation of space.
    ///
    /// Notes
    /// -----
    /// The letters ``a`` and ``b`` stand for the glides by exactly half of that basis vector; every
    /// other glide is ``g`` with its vector, ``g(3/2,0) x,0``, so that no two operations of a group
    /// have the same symbol. An operation of a frieze group is written alike, ``a x,0``, where the
    /// tables of these groups print ``g x,0``.
    ///
    /// Examples
    /// --------
    /// The operations of the plane group ``p4gm``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> setting = PlaneGroup("p4gm").standard_setting()
    /// >>> for description in setting.describe_operations():
    /// ...     print(description.symbol())
    /// 1
    /// 2 0,0
    /// 4+ 0,0
    /// 4- 0,0
    /// b 1/4,y
    /// a x,1/4
    /// g(1/2,1/2) x,x
    /// m x+1/2,-x
    fn symbol(&self) -> Result<String> {
        match &self.0 {
            AnyAffineDescription::One(d) => Ok(d.symbol()),
            AnyAffineDescription::Two(d) => Ok(d.symbol()),
            other @ AnyAffineDescription::Three(_) => Err(not_asked_of(
                "AffineOperationDescription.symbol",
                "operations",
                &[1, 2],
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
/// Given by `Setting.symbol_positions`, in the `SymbolPosition.directions` of each position. In the
/// plane a rotation has a point and not an axis, so that only a mirror line is asked for; on a line
/// the mirror is the point of the reflection.
///
/// See Also
/// --------
/// SymbolPosition : The position of the symbol, with all its directions.
///
/// Notes
/// -----
/// Guide: <https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol>.
///
/// Examples
/// --------
/// Along c, a crystal of the class ``4/mmm`` has a fourfold rotation axis with a mirror plane
/// normal to it, the entry ``4/m`` of its symbol:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("4/mmm").standard_setting()
/// >>> elements = setting.symbol_positions()[0].directions[0]
/// >>> str(elements.direction())
/// '[001]'
/// >>> elements.rotation(), elements.has_mirror()
/// (4, True)
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DirectionElements(AnyElements);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl DirectionElements {
    /// The symmetry direction, a `Uvw`, such as [001].
    ///
    /// Returns
    /// -------
    /// Uvw
    ///     The direction. Its sign has no meaning: the elements along [-1-10] are those along
    ///     [110].
    ///
    /// Examples
    /// --------
    /// The mirrors of the plane point group ``3m`` are normal to three directions, the first set of
    /// its symbol:
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> setting = PlanePointGroup("3m").standard_setting()
    /// >>> first = setting.symbol_positions()[0]
    /// >>> [str(elements.direction()) for elements in first.directions]
    /// ['[10]', '[01]', '[-1-1]']
    fn direction<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyElements, |e| Uvw::result(py, e.direction()))
    }

    /// Whether a mirror is normal to the direction: a mirror plane, in the plane a mirror line, on
    /// a line the point of the reflection.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for a mirror, with time reversal or without.
    ///
    /// Examples
    /// --------
    /// The class ``mm2`` has a mirror normal to a and one normal to b, but none normal to its
    /// twofold axis c:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("mm2").standard_setting()
    /// >>> for position in setting.symbol_positions():
    /// ...     elements = position.directions[0]
    /// ...     print(elements.direction(), elements.has_mirror())
    /// [100] True
    /// [010] True
    /// [001] False
    fn has_mirror(&self) -> bool {
        with_dimension!(&self.0, AnyElements, |e| e.has_mirror())
    }

    /// The highest n of a rotation about the direction, 2, 3, 4 or 6; `None` where there is none.
    ///
    /// Returns
    /// -------
    /// int or None
    ///     The number n.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a direction of the plane or of a line, about which there is no rotation.
    ///
    /// Examples
    /// --------
    /// The axes of the class ``622`` along the first direction of each set: a sixfold one along c
    /// and twofold ones normal to it:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("622").standard_setting()
    /// >>> positions = setting.symbol_positions()
    /// >>> [position.directions[0].rotation() for position in positions]
    /// [6, 2, 2]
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
    /// none.
    ///
    /// Returns
    /// -------
    /// int or None
    ///     The number n. The rotoinversion 2̄ is the mirror normal to the direction (`has_mirror`).
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a direction of the plane or of a line, about which there is no rotation.
    ///
    /// Examples
    /// --------
    /// Along a, a crystal of the class ``-43m``, that of zinc blende, has the rotoinversion axis
    /// 4̄, whose rotations are twofold:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("-43m").standard_setting()
    /// >>> elements = setting.symbol_positions()[0].directions[0]
    /// >>> elements.rotoinversion(), elements.rotation()
    /// (4, 2)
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
/// See Also
/// --------
/// Setting.full_symbol : The symbol itself.
/// DirectionElements : The elements along one direction.
///
/// Notes
/// -----
/// The symmetry directions follow the International Tables; those of a monoclinic symbol are a, b
/// and c, one for each position.
///
/// The triclinic point groups and the plane point groups ``1`` and ``2`` have no symmetry
/// directions and so no positions. The ``1'`` at the end of the symbol of a grey magnetic point
/// group belongs to no position.
///
/// Guide: <https://manganite.github.io/symcrys/settings.html#the-positions-of-a-symbol>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-and-symbols>.
///
/// Examples
/// --------
/// The class ``32`` in the setting ``312``: a threefold axis along c, no symmetry along a, and
/// twofold axes along [1-10] and the directions equivalent to it:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("32").setting(2)
/// >>> for position in setting.symbol_positions():
/// ...     directions = [str(d.direction()) for d in position.directions]
/// ...     print(position.position, position.symbol, *directions)
/// 1 3 [001]
/// 2 1 [100] [010] [-1-10]
/// 3 2 [1-10] [120] [-2-10]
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
    /// Returns
    /// -------
    /// int
    ///     The number.
    ///
    /// Examples
    /// --------
    /// The full symbol of the plane point group ``4mm`` has the fourfold point first, and then two
    /// positions, of the mirror lines:
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> setting = PlanePointGroup("4mm").standard_setting()
    /// >>> [(p.position, p.symbol) for p in setting.symbol_positions()]
    /// [(1, 'm'), (2, 'm')]
    #[getter]
    fn position(&self) -> usize {
        with_dimension!(&self.0, AnyPosition, |p| p.position)
    }

    /// The entry of the full symbol at the position, such as ``4/m``, ``-3`` or ``1``, with the
    /// primes of time reversal, ``4'/m``; `None` where the symbol ends before it, as at the
    /// positions 2 and 3 of the class ``4``.
    ///
    /// Returns
    /// -------
    /// str or None
    ///     The entry. ``1`` says that the group has no symmetry along the directions, as the last
    ///     one of ``3 2 1``.
    ///
    /// Examples
    /// --------
    /// The entries of the class ``mm2``, of the class ``4``, whose symbol has one, and of a
    /// magnetic point group:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> groups = [
    /// ...     CrystalClass("mm2"), CrystalClass("4"),
    /// ...     MagneticPointGroup("4'/mmm'"),
    /// ... ]
    /// >>> for group in groups:
    /// ...     setting = group.standard_setting()
    /// ...     print([p.symbol for p in setting.symbol_positions()])
    /// ['m', 'm', '2']
    /// ['4', None, None]
    /// ["4'/m", '2/m', "2'/m'"]
    #[getter]
    fn symbol(&self) -> Option<&'static str> {
        with_dimension!(&self.0, AnyPosition, |p| p.symbol)
    }

    /// The symmetry directions of the position, each with the elements along it, a list of
    /// `DirectionElements`: [100], [010] and [001] for the first position of a cubic class.
    ///
    /// Returns
    /// -------
    /// list of DirectionElements
    ///     Each direction once, in one of its two senses.
    ///
    /// Examples
    /// --------
    /// The second position of the class ``m-3m``, of the entry ``-3``, has the four body diagonals
    /// of the cube:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> diagonals = setting.symbol_positions()[1].directions
    /// >>> [str(elements.direction()) for elements in diagonals]
    /// ['[111]', '[1-1-1]', '[-11-1]', '[-1-11]']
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

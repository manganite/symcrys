//! The indices of the package (`crates/MAPPING.md`, "Crystal forms and indices"): `Uvw`, the
//! indices of a lattice direction, and `Hkl`, the Miller indices of a face, each holding the
//! crate's value of its dimension; and `SymbolicIndex` and `SymbolicIndices`, the indices of a
//! crystal form written with the letters h, k, l.

use std::cmp::Ordering;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use pyo3::types::{PyTuple, PyTupleMethods};
use pyo3::{IntoPyObjectExt, PyClass};
use symcrys::{
    Hkil as CrateHkil, Hkl as CrateHkl, SymbolicDirection as Directions, SymbolicIndex as Index,
    SymbolicIndices as Indices, Uvtw as CrateUvtw, Uvw as CrateUvw,
};

use crate::boundary::{
    GivenAs, Keyword, Of, Place, Refusal, Result, Takes, VectorInput, count, dimension, hashed,
    instance, integer, list, matrix_result, not_asked_of, object, other_dimension, quoted, reduced,
    remedy_of_argument, text, vector_result,
};
use crate::dimensions::{Pick, dimensional, with_dimension};

dimensional!(
    /// The crate's `Uvw` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyUvw(CrateUvw)
);

dimensional!(
    /// The crate's `Hkl` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyHkl(CrateHkl)
);

dimensional!(
    /// The crate's `SymbolicIndex` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyIndex(Index)
);

dimensional!(
    /// The crate's `SymbolicIndices` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyIndices(Indices)
);

dimensional!(
    /// The crate's `SymbolicDirection` of the dimension 1, 2 or 3.
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyDirections(Directions)
);

/// The value the crate reads from `text` in the dimension `n`, by `parse`, refused as the crate
/// refuses it in `operation`, with the dimensions in which the crate reads it where it reads it in
/// others (`crates/MAPPING.md`, rule X).
pub(crate) fn parsed_in<A>(
    text: &str,
    n: usize,
    operation: &'static str,
    parse: impl Fn(&str, usize) -> symcrys::Result<A>,
) -> Result<A> {
    parse(text, n).of(operation).map_err(|refusal| {
        refusal.remedied(|| {
            let read: Vec<String> = (1..=3)
                .filter(|&m| m != n && parse(text, m).is_ok())
                .map(|m| m.to_string())
                .collect();
            remedy_of_argument("the dimension", &read)
        })
    })
}

/// The value of the dimension `n` that the crate reads from `text` (`FromStr`) as `T<n>`.
macro_rules! read_dimensional {
    ($any:ident, $ty:ident, $text:expr, $n:expr) => {
        match $n {
            1 => $text.parse::<$ty<1>>().map($any::from),
            2 => $text.parse::<$ty<2>>().map($any::from),
            _ => $text.parse::<$ty<3>>().map($any::from),
        }
    };
}
pub(crate) use read_dimensional;

/// The dimension that a caller passes as the keyword `dimension` of `operation` with a text: 1, 2
/// or 3; a text without it is a `TypeError`, as an argument missing.
pub(crate) fn dimension_of_text(
    dimension: Option<&Bound<'_, PyAny>>,
    operation: &'static str,
) -> Result<usize> {
    let place = Place::argument(operation, "dimension");
    let Some(n) = dimension else {
        return Err(Refusal::Type(format!(
            "{operation}: a text is read in a dimension: pass dimension=1, 2 or 3"
        )));
    };
    self::dimension(count(n, place)?, place, GivenAs::Argument)
}

/// The order of two values of one class: `NotImplemented` for a value of another class, the
/// comparison of the crate's values of one dimension, `==` false and `!=` true for values of
/// different dimensions, which are of different types of the crate (decision 2), and a
/// `ValueError` for an order between them (decision 17).
fn compared<'py, T, A>(
    this: &A,
    other: &Bound<'py, PyAny>,
    op: CompareOp,
    operation: &'static str,
    any: impl Fn(&T) -> A,
    order: Option<fn(&A, &A) -> Option<Ordering>>,
) -> PyResult<Py<PyAny>>
where
    T: PyClass<Frozen = pyo3::pyclass::boolean_struct::True> + Sync,
    A: PartialEq,
{
    let py = other.py();
    let Ok(other) = other.cast::<T>() else {
        return Ok(py.NotImplemented());
    };
    let other = any(other.get());
    let answer = match op {
        CompareOp::Eq => *this == other,
        CompareOp::Ne => *this != other,
        _ => {
            let Some(order) = order else {
                return Ok(py.NotImplemented());
            };
            let Some(ordering) = order(this, &other) else {
                return Err(Refusal::Value(format!(
                    "{operation}: the values are of different dimensions, which have no order"
                ))
                .into());
            };
            op.matches(ordering)
        }
    };
    answer.into_py_any(py)
}

/// The indices of a direction or a face that a caller passes to the constructor `operation`,
/// each an integer as [`integer`] reads it (another value refused as at every entry), in a
/// number that `admits` takes, which the refusal of another number names as `taken`.
fn indices_given(
    args: &Bound<'_, PyTuple>,
    operation: &'static str,
    admits: fn(usize) -> bool,
    taken: &str,
) -> Result<Vec<i64>> {
    let indices = args
        .iter()
        .enumerate()
        .map(|(i, index)| integer(&index, Place::argument(operation, &format!("index {i}"))))
        .collect::<Result<Vec<i64>>>()?;
    let n = indices.len();
    if !admits(n) {
        return Err(Refusal::Value(format!(
            "{operation}: {n} indices given, where symcrys takes {taken}"
        )));
    }
    Ok(indices)
}

/// The order of the crate's values of one dimension; `None` for different dimensions.
macro_rules! ordered {
    ($any:ident) => {
        |a: &$any, b: &$any| match (a, b) {
            ($any::One(a), $any::One(b)) => Some(a.cmp(b)),
            ($any::Two(a), $any::Two(b)) => Some(a.cmp(b)),
            ($any::Three(a), $any::Three(b)) => Some(a.cmp(b)),
            _ => None,
        }
    };
}

/// The class `$class` of indices of a direction or a face, `$ty<N>` of the crate held as `$any`.
macro_rules! indices_class {
    (
        $(#[$doc:meta])*
        $class:ident($any:ident, $ty:ident, $name:literal),
        indices: $indices:literal,
        reduced: $reduced:literal,
        methods: { $($methods:tt)* }
    ) => {
        $(#[$doc])*
        // A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
        #[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
        #[pyclass(module = "symcrys", name = $name, frozen)]
        pub(crate) struct $class(pub(crate) $any);

        // A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
        #[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
        #[pymethods]
        impl $class {
            /// The constructor, which the docstring of the class describes: Python shows none of its own.
            #[new]
            #[pyo3(signature = (*args, dimension = Keyword::default()))]
            fn new(args: &Bound<'_, PyTuple>, dimension: Keyword<'_>) -> Result<Self> {
                const OPERATION: &str = $name;
                let Keyword(dimension) = dimension;
                if let (1, Ok(first)) = (args.len(), args.get_item(0)) {
                    if first.cast::<pyo3::types::PyString>().is_ok() {
                        let text = text(&first, Place::argument(OPERATION, "text"))?;
                        let n = dimension_of_text(dimension.as_ref(), OPERATION)?;
                        let read = |t: &str, m: usize| read_dimensional!($any, $ty, t, m);
                        return parsed_in(&text, n, OPERATION, read)
                            .map(Self);
                    }
                }
                if dimension.is_some() {
                    return Err(Refusal::Type(format!(
                        "{OPERATION}: the dimension is given with a text only: the indices give it"
                    )));
                }
                let indices =
                    indices_given(args, OPERATION, |n| (1..=3).contains(&n), "1, 2 or 3")?;
                Ok(Self(match indices[..] {
                    [a] => $ty([a]).into(),
                    [a, b] => $ty([a, b]).into(),
                    [a, b, c] => $ty([a, b, c]).into(),
                    _ => unreachable!("one to three indices, as checked above"),
                }))
            }

            #[doc = $indices]
            #[getter]
            fn indices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
                with_dimension!(&self.0, $any, |x| vector_result(py, &symcrys::Vector::new(x.0)))
            }

            #[doc = $reduced]
            fn reduced(&self) -> Result<Self> {
                const OPERATION: &str = concat!($name, ".reduced");
                with_dimension!(&self.0, $any, |x| Ok(Self(x.reduced().of(OPERATION)?.into())))
            }

            $($methods)*

            fn __str__(&self) -> String {
                with_dimension!(&self.0, $any, |x| x.to_string())
            }

            fn __repr__(&self) -> String {
                let indices: Vec<String> =
                    with_dimension!(&self.0, $any, |x| x.0.iter().map(i64::to_string).collect());
                format!("{}({})", $name, indices.join(", "))
            }

            fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
                compared::<Self, _>(&self.0, other, op, $name, |o| o.0, Some(ordered!($any)))
            }

            fn __hash__(&self) -> u64 {
                hashed(&self.0)
            }

            /// The class and the indices, which its constructor takes, by which `pickle` and
            /// `copy` make the value again.
            fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
                let py = slf.py();
                let indices: Vec<i64> = with_dimension!(&slf.get().0, $any, |x| x.0.to_vec());
                let arguments = indices
                    .into_iter()
                    .map(|i| object(py, i).map_err(Into::into))
                    .collect::<PyResult<Vec<_>>>()?;
                reduced(&slf.get_type(), arguments, &[])
            }
        }

        impl $class {
            /// The crate's value of the dimension `N` of an object of this class that a caller
            /// passes at `place`: a `TypeError` for another class, a `ValueError` for another
            /// dimension, where `what` is of the dimension `N`.
            pub(crate) fn of_dimension<const N: usize>(
                value: &Bound<'_, PyAny>,
                place: Place<'_>,
                what: &str,
            ) -> Result<$ty<N>>
            where
                $ty<N>: Pick<$any>,
            {
                let given = instance::<Self>(value, place, $name)?.get();
                <$ty<N>>::pick(&given.0).copied().ok_or_else(|| {
                    other_dimension(place, given.0.dimension(), what, N)
                })
            }

            /// The object of a value of the crate of a result.
            pub(crate) fn result(
                py: Python<'_>,
                value: impl Into<$any>,
            ) -> Result<Bound<'_, PyAny>> {
                Ok(Bound::new(py, Self(value.into()))?.into_any())
            }
        }
    };
}

indices_class!(
    /// A lattice direction [uvw], by the coefficients of a vector in the basis a, b, c; in the
    /// plane [uv], on a line [u].
    ///
    /// On hexagonal axes it has three indices too; `to_uvtw` gives the four. The indices are kept
    /// as they are given, also with a common divisor: [220] and [110] are different values, and
    /// `reduced` gives the coprime ones.
    ///
    /// Parameters
    /// ----------
    /// args : int or str
    ///     The indices, one to three integers, or in their place one text, as ``str()`` writes it,
    ///     ``[1-10]``, or with separators, ``[1 -1 0]`` or ``[10,-1,0]``.
    /// dimension : int, optional
    ///     With a text, which needs it: 1, 2 or 3. Where it is not given, the number of the indices
    ///     is the dimension.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For a text that is no direction of the dimension.
    /// OverflowError
    ///     For an index beyond the 64-bit integers.
    /// ValueError
    ///     For no index or more than three, or a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For an index that is no `int`, a text without its dimension, or a dimension with
    ///     indices.
    ///
    /// See Also
    /// --------
    /// Hkl : A face, by its Miller indices.
    /// Uvtw : A direction by four indices of hexagonal axes.
    ///
    /// Notes
    /// -----
    /// [000] is a value, but a question that needs a direction refuses it.
    ///
    /// Directions of one dimension are ordered by their first index, then by the next.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    /// Conventions: <https://manganite.github.io/symcrys/conventions.html#directions-and-faces>.
    ///
    /// Examples
    /// --------
    /// The direction along a face diagonal of a cube, from its indices and from its text:
    ///
    /// >>> from symcrys import Uvw
    /// >>> diagonal = Uvw(1, -1, 0)
    /// >>> str(diagonal)
    /// '[1-10]'
    /// >>> Uvw("[1 -1 0]", dimension=3) == diagonal
    /// True
    ///
    /// A text needs its dimension, since ``[12]`` is two indices in the plane and one number on a
    /// line:
    ///
    /// >>> Uvw("[12]", dimension=2), Uvw("[12]", dimension=1)
    /// (Uvw(1, 2), Uvw(12))
    Uvw(AnyUvw, CrateUvw, "Uvw"),
    indices: "The indices u, v, w, in the plane u, v, on a line u, an array.

Returns
-------
ndarray of int
    As many indices as the dimension.

Examples
--------
The indices of a direction, for a calculation with NumPy:

>>> from symcrys import Uvw
>>> Uvw(1, -1, 0).indices
array([ 1, -1,  0])",
    reduced: "The direction with coprime indices, [1-10] for [2-20]: the indices divided by their greatest
common divisor, their signs kept.

Returns
-------
Uvw
    The direction.

Raises
------
ZeroVectorError
    For all zeros.
OverflowError
    Where a reduced index does not fit.

Examples
--------
The vector 2a − 4b has the direction [1-20]:

>>> from symcrys import Uvw
>>> str(Uvw(2, -4, 0).reduced())
'[1-20]'",
    methods: {
        /// The direction by its four indices [uvtw] of hexagonal axes, a `Uvtw`, in the smallest
        /// integers: [2u − v, 2v − u, −(u + v), 3w] divided by their greatest common divisor.
        ///
        /// Returns
        /// -------
        /// Uvtw
        ///     The four indices.
        ///
        /// Raises
        /// ------
        /// ZeroVectorError
        ///     For [000].
        /// OverflowError
        ///     Where an index of the result does not fit.
        /// ValueError
        ///     For a direction of the plane or of a line.
        ///
        /// See Also
        /// --------
        /// Uvtw.to_uvw : The way back.
        /// Hkl.to_hkil : The four indices of a face.
        ///
        /// Notes
        /// -----
        /// Unlike those of a face, the first, second and last of the four indices are in general
        /// not the three; for [110], which is [11-20], and for [001] they are.
        ///
        /// Examples
        /// --------
        /// The axis a of a hexagonal crystal, [100], is [2-1-10], not [10-10]:
        ///
        /// >>> from symcrys import Uvw
        /// >>> str(Uvw(1, 0, 0).to_uvtw())
        /// '[2-1-10]'
        ///
        /// The direction [210], between a and a + b and perpendicular to b, is that one:
        ///
        /// >>> str(Uvw(2, 1, 0).to_uvtw())
        /// '[10-10]'
        fn to_uvtw<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            const OPERATION: &str = "Uvw.to_uvtw";
            match &self.0 {
                AnyUvw::Three(x) => Uvtw::result(py, x.to_uvtw().of(OPERATION)?),
                other => Err(not_asked_of(OPERATION, "directions", &[3], other.dimension())),
            }
        }
    }
);

indices_class!(
    /// A face (hkl), by its Miller indices, the coefficients of its normal in the reciprocal basis
    /// a*, b*, c*; in the plane an edge (hk), on a line (h).
    ///
    /// On hexagonal axes it has three indices too; `to_hkil` gives the four. The indices are kept
    /// as they are given, also with a common divisor: (220) and (110) are different values, and
    /// `reduced` gives the coprime ones.
    ///
    /// Parameters
    /// ----------
    /// args : int or str
    ///     The indices, one to three integers, or in their place one text, as ``str()`` writes it,
    ///     ``(1-10)``, or with separators, ``(1 -1 0)`` or ``(10,-1,0)``.
    /// dimension : int, optional
    ///     With a text, which needs it: 1, 2 or 3. Where it is not given, the number of the indices
    ///     is the dimension.
    ///
    /// Raises
    /// ------
    /// ParseError
    ///     For a text that is no face of the dimension.
    /// OverflowError
    ///     For an index beyond the 64-bit integers.
    /// ValueError
    ///     For no index or more than three, or a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For an index that is no `int`, a text without its dimension, or a dimension with
    ///     indices.
    ///
    /// See Also
    /// --------
    /// Uvw : A lattice direction.
    /// Hkil : A face by four indices of hexagonal axes.
    ///
    /// Notes
    /// -----
    /// (000) is a value, but a question that needs a face refuses it.
    ///
    /// Faces of one dimension are ordered by their first index, then by the next.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    /// Conventions: <https://manganite.github.io/symcrys/conventions.html#directions-and-faces>.
    ///
    /// Examples
    /// --------
    /// A face of an octahedron, from its indices and from its text:
    ///
    /// >>> from symcrys import Hkl
    /// >>> str(Hkl(1, 1, 1))
    /// '(111)'
    /// >>> Hkl("(111)", dimension=3) == Hkl(1, 1, 1)
    /// True
    ///
    /// An index of several digits is written with commas:
    ///
    /// >>> str(Hkl(10, -1, 0))
    /// '(10,-1,0)'
    ///
    /// The six faces of a cube in their order:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("m-3m").standard_setting()
    /// >>> faces = [entry.image for entry in setting.orbit(Hkl(1, 0, 0))]
    /// >>> [str(face) for face in sorted(faces)]
    /// ['(-100)', '(0-10)', '(00-1)', '(001)', '(010)', '(100)']
    Hkl(AnyHkl, CrateHkl, "Hkl"),
    indices: "The indices h, k, l, in the plane h, k, on a line h, an array.

Returns
-------
ndarray of int
    As many indices as the dimension.

Examples
--------
The indices of a face, for a calculation with NumPy:

>>> from symcrys import Hkl
>>> Hkl(1, 0, -2).indices
array([ 1,  0, -2])",
    reduced: "The face with coprime indices, (1-10) for (2-20): the indices divided by their greatest common
divisor, their signs kept.

Returns
-------
Hkl
    The face.

Raises
------
ZeroVectorError
    For all zeros.
OverflowError
    Where a reduced index does not fit.

Examples
--------
The reflection 222 comes from the lattice planes parallel to the face (111):

>>> from symcrys import Hkl
>>> str(Hkl(2, 2, 2).reduced())
'(111)'",
    methods: {
        /// The face by its four Bravais–Miller indices (hkil) of hexagonal axes, i = −(h + k), an
        /// `Hkil`.
        ///
        /// Returns
        /// -------
        /// Hkil
        ///     The four indices.
        ///
        /// Raises
        /// ------
        /// OverflowError
        ///     Where i does not fit.
        /// ValueError
        ///     For a face of the plane or of a line.
        ///
        /// See Also
        /// --------
        /// Hkil.to_hkl : The way back.
        /// Uvw.to_uvtw : The four indices of a direction.
        ///
        /// Examples
        /// --------
        /// A rhombohedron face of quartz:
        ///
        /// >>> from symcrys import Hkl
        /// >>> str(Hkl(1, 0, 1).to_hkil())
        /// '(10-11)'
        fn to_hkil<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            const OPERATION: &str = "Hkl.to_hkil";
            match &self.0 {
                AnyHkl::Three(x) => Hkil::result(py, x.to_hkil().of(OPERATION)?),
                other => Err(not_asked_of(OPERATION, "faces", &[3], other.dimension())),
            }
        }

        /// The zone axis of two faces, the lattice direction [uvw] of the edge in which they meet,
        /// a `Uvw`, or `None` for parallel faces.
        ///
        /// Parameters
        /// ----------
        /// other : Hkl
        ///     The second face, a face of space.
        ///
        /// Returns
        /// -------
        /// Uvw or None
        ///     The direction. It lies in both faces, hu + kv + lw = 0. Its indices are the cross
        ///     product of the indices of this face and of `other`, divided by their greatest common
        ///     divisor, so that the faces in the other order give the opposite direction.
        ///
        /// Raises
        /// ------
        /// ZeroVectorError
        ///     For (000), which is no face.
        /// OverflowError
        ///     Where an index of the axis does not fit.
        /// ValueError
        ///     For a face of the plane or of a line.
        /// TypeError
        ///     For a value that is no `Hkl`.
        ///
        /// Examples
        /// --------
        /// Two faces of an octahedron meet in an edge along a face diagonal of the cube:
        ///
        /// >>> from symcrys import Hkl
        /// >>> str(Hkl(1, 1, 1).zone_axis(Hkl(-1, 1, 1)))
        /// '[0-11]'
        ///
        /// A face and the opposite one are parallel and have none:
        ///
        /// >>> Hkl(1, 0, 0).zone_axis(Hkl(-1, 0, 0)) is None
        /// True
        fn zone_axis<'py>(
            &self,
            py: Python<'py>,
            other: &Bound<'_, PyAny>,
        ) -> Result<Option<Bound<'py, PyAny>>> {
            const OPERATION: &str = "Hkl.zone_axis";
            let AnyHkl::Three(x) = &self.0 else {
                return Err(not_asked_of(OPERATION, "faces", &[3], self.0.dimension()));
            };
            let other = Self::of_dimension::<3>(other, Place::argument(OPERATION, "other"), "the face")?;
            x.zone_axis(other)
                .of(OPERATION)?
                .map(|u| Uvw::result(py, u))
                .transpose()
        }
    }
);

/// The four indices of a value of hexagonal axes that a caller passes to the constructor
/// `operation`, read as those of a direction or a face.
fn four_given(args: &Bound<'_, PyTuple>, operation: &'static str) -> Result<[i64; 4]> {
    let indices = indices_given(args, operation, |n| n == 4, "4")?;
    Ok(<[i64; 4]>::try_from(indices)
        .unwrap_or_else(|_| unreachable!("four indices, as checked above")))
}

/// The class `$class` of the four Bravais–Miller indices of a direction or a face of hexagonal
/// axes, `$ty` of the crate.
macro_rules! four_indices_class {
    (
        $(#[$doc:meta])*
        $class:ident($ty:ident, $name:literal),
        indices: $indices:literal,
        methods: { $($methods:tt)* }
    ) => {
        $(#[$doc])*
        // A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
        #[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
        #[pyclass(module = "symcrys", name = $name, frozen)]
        pub(crate) struct $class(pub(crate) $ty);

        // A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
        #[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
        #[pymethods]
        impl $class {
            /// The constructor, which the docstring of the class describes: Python shows none of its own.
            #[new]
            #[pyo3(signature = (*args))]
            fn new(args: &Bound<'_, PyTuple>) -> Result<Self> {
                const OPERATION: &str = $name;
                if let (1, Ok(first)) = (args.len(), args.get_item(0)) {
                    if first.cast::<pyo3::types::PyString>().is_ok() {
                        let text = text(&first, Place::argument(OPERATION, "text"))?;
                        return text.parse::<$ty>().of(OPERATION).map(Self);
                    }
                }
                $ty::new(four_given(args, OPERATION)?).of(OPERATION).map(Self)
            }

            #[doc = $indices]
            fn indices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
                vector_result(py, &symcrys::Vector::new(self.0.indices()))
            }

            $($methods)*

            fn __str__(&self) -> String {
                self.0.to_string()
            }

            fn __repr__(&self) -> String {
                let indices: Vec<String> = self.0.indices().iter().map(i64::to_string).collect();
                format!("{}({})", $name, indices.join(", "))
            }

            fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
                compared::<Self, _>(&self.0, other, op, $name, |o| o.0, Some(|a, b| Some(a.cmp(b))))
            }

            fn __hash__(&self) -> u64 {
                hashed(&self.0)
            }

            /// The class and the indices, which its constructor takes, by which `pickle` and
            /// `copy` make the value again.
            fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
                let py = slf.py();
                let arguments = slf
                    .get()
                    .0
                    .indices()
                    .into_iter()
                    .map(|i| object(py, i).map_err(Into::into))
                    .collect::<PyResult<Vec<_>>>()?;
                reduced(&slf.get_type(), arguments, &[])
            }
        }

        impl $class {
            /// The object of a value of the crate of a result.
            pub(crate) fn result(py: Python<'_>, value: $ty) -> Result<Bound<'_, PyAny>> {
                Ok(Bound::new(py, Self(value))?.into_any())
            }
        }
    };
}

four_indices_class!(
    /// A face of hexagonal axes by its four Bravais–Miller indices (hkil), also called
    /// Miller–Bravais indices, with i = −(h + k).
    ///
    /// Faces that a hexagonal group makes of one another have the same indices up to their order
    /// and signs, such as (10-10), (01-10) and (-1100). The three indices (hkl) are the four
    /// without i.
    ///
    /// Parameters
    /// ----------
    /// args : int or str
    ///     The four integers h, k, i, l, or in their place one text, as ``str()`` writes it,
    ///     ``(1-100)``, or with separators, ``(1 -1 0 0)`` or ``(10,-10,0,0)``.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     Where i is not −(h + k).
    /// ParseError
    ///     For a text that is no face of four indices.
    /// OverflowError
    ///     For an index beyond the 64-bit integers.
    /// ValueError
    ///     For another number of indices.
    /// TypeError
    ///     For an index that is no `int`.
    ///
    /// See Also
    /// --------
    /// Hkl : A face by its three indices, which the questions of a setting take.
    /// Uvtw : A direction by four indices.
    ///
    /// Notes
    /// -----
    /// (0000) is a value, but a question that needs a face refuses it.
    ///
    /// Faces are ordered by their first index, then by the next.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    /// Conventions: <https://manganite.github.io/symcrys/conventions.html#directions-and-faces>.
    ///
    /// Examples
    /// --------
    /// A prism face of a hexagonal crystal, from its indices and from its text:
    ///
    /// >>> from symcrys import Hkil
    /// >>> str(Hkil(1, 0, -1, 0))
    /// '(10-10)'
    /// >>> Hkil("(10-10)") == Hkil(1, 0, -1, 0)
    /// True
    ///
    /// The six prism faces that the sixfold rotation makes of it. Their three indices do not show
    /// that they are equivalent, their four do:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("6").standard_setting()
    /// >>> for entry in setting.orbit(Hkil(1, 0, -1, 0).to_hkl()):
    /// ...     print(entry.image, entry.image.to_hkil())
    /// (100) (10-10)
    /// (-110) (-1100)
    /// (0-10) (0-110)
    /// (-100) (-1010)
    /// (1-10) (1-100)
    /// (010) (01-10)
    Hkil(CrateHkil, "Hkil"),
    indices: "The indices h, k, i, l, an array.

Returns
-------
ndarray of int
    The four indices.

Examples
--------
The indices of a rhombohedron face, with i = −1 third:

>>> from symcrys import Hkil
>>> Hkil(1, 0, -1, 2).indices()
array([ 1,  0, -1,  2])",
    methods: {
        /// The face by its three Miller indices (hkl), an `Hkl`, which are the four without i.
        ///
        /// Returns
        /// -------
        /// Hkl
        ///     The face, as a `Setting` takes it.
        ///
        /// See Also
        /// --------
        /// Hkl.to_hkil : The way back.
        ///
        /// Examples
        /// --------
        /// The rhombohedron face (10-12) by three indices:
        ///
        /// >>> from symcrys import Hkil
        /// >>> str(Hkil(1, 0, -1, 2).to_hkl())
        /// '(102)'
        fn to_hkl<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Hkl::result(py, self.0.to_hkl())
        }
    }
);

four_indices_class!(
    /// A direction of hexagonal axes by its four indices [uvtw], with t = −(u + v).
    ///
    /// They are in general not the three indices with a fourth: [100] is [2-1-10] (`Uvw.to_uvtw`).
    /// They need not be the smallest integers; [2-1-10] and [4-2-20] are different values of the
    /// same direction.
    ///
    /// Parameters
    /// ----------
    /// args : int or str
    ///     The four integers u, v, t, w, or in their place one text, as ``str()`` writes it,
    ///     ``[2-1-10]``, or with separators, ``[2 -1 -1 0]`` or ``[20,-10,-10,0]``.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     Where t is not −(u + v).
    /// ParseError
    ///     For a text that is no direction of four indices.
    /// OverflowError
    ///     For an index beyond the 64-bit integers.
    /// ValueError
    ///     For another number of indices.
    /// TypeError
    ///     For an index that is no `int`.
    ///
    /// See Also
    /// --------
    /// Uvw : A direction by its three indices, which the questions of a setting take.
    /// Hkil : A face by four indices.
    ///
    /// Notes
    /// -----
    /// [0000] is a value, but a question that needs a direction refuses it.
    ///
    /// Directions are ordered by their first index, then by the next.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    /// Conventions: <https://manganite.github.io/symcrys/conventions.html#directions-and-faces>.
    ///
    /// Examples
    /// --------
    /// The axis a of a hexagonal crystal, from its indices and from its text:
    ///
    /// >>> from symcrys import Uvtw
    /// >>> axis = Uvtw(2, -1, -1, 0)
    /// >>> str(axis)
    /// '[2-1-10]'
    /// >>> Uvtw("[2-1-10]") == axis
    /// True
    ///
    /// By three indices it is [100]:
    ///
    /// >>> str(axis.to_uvw())
    /// '[100]'
    Uvtw(CrateUvtw, "Uvtw"),
    indices: "The indices u, v, t, w, an array.

Returns
-------
ndarray of int
    The four indices.

Examples
--------
The indices of the direction [100] + [001], with t = −1 third:

>>> from symcrys import Uvtw
>>> Uvtw(2, -1, -1, 3).indices()
array([ 2, -1, -1,  3])",
    methods: {
        /// The direction by its three indices [uvw], a `Uvw`, in the smallest integers: [u − t, v −
        /// t, w] divided by their greatest common divisor.
        ///
        /// Returns
        /// -------
        /// Uvw
        ///     The direction, as a `Setting` takes it.
        ///
        /// Raises
        /// ------
        /// ZeroVectorError
        ///     For [0000].
        /// OverflowError
        ///     Where an index of the result does not fit.
        ///
        /// See Also
        /// --------
        /// Uvw.to_uvtw : The way back.
        ///
        /// Examples
        /// --------
        /// The direction [10-10], perpendicular to the axis b, by three indices:
        ///
        /// >>> from symcrys import Uvtw
        /// >>> str(Uvtw(1, 0, -1, 0).to_uvw())
        /// '[210]'
        fn to_uvw<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Uvw::result(py, self.0.to_uvw().of("Uvtw.to_uvw")?)
        }
    }
);

/// One Miller index in letters, such as ``2k-h``: a sum of the letters h, k, l with integer
/// coefficients, and of an integer constant.
///
/// The indices of the faces of a crystal form are written so (`SymbolicIndices`). In the plane the
/// letters are h and k, on a line h; the index i of hexagonal axes is −h−k.
///
/// Parameters
/// ----------
/// coefficients : array_like of int or str
///     The coefficients of h, k, l, one to three integers. Or a text, as ``str()`` writes it, with
///     the terms in any order, ``-h+2k``, and with ``i`` for −h−k in space and in the plane;
///     without spaces.
/// constant : int, optional
///     The constant, which coefficients need. Where it is not given, the index is read from a text,
///     which holds its constant.
/// dimension : int, optional
///     With a text, which needs it: 1, 2 or 3. Where it is not given, the number of the
///     coefficients is the dimension.
///
/// Raises
/// ------
/// ParseError
///     For a text that is no index of the dimension.
/// OverflowError
///     For an integer of magnitude 2⁶³ or more.
/// ValueError
///     For no coefficient or more than three, or a dimension other than 1, 2 and 3.
/// TypeError
///     For an entry that is no `int`, coefficients without a constant or with a dimension, or a
///     text without its dimension or with a constant.
///
/// See Also
/// --------
/// SymbolicIndices : All indices of a face in letters.
///
/// Notes
/// -----
/// Two indices are equal where their coefficients and constants are, in whatever order the terms
/// were written.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#coordinates-with-letters>.
///
/// Examples
/// --------
/// The index 2k − h of a face, from the coefficients of h, k, l and its constant:
///
/// >>> from symcrys import SymbolicIndex
/// >>> index = SymbolicIndex([-1, 2, 0], 0)
/// >>> str(index)
/// '2k-h'
///
/// The same from a text, whose terms may stand in another order:
///
/// >>> SymbolicIndex("-h+2k", dimension=3) == index
/// True
///
/// The letter i of hexagonal axes stands for −h − k:
///
/// >>> str(SymbolicIndex("i", dimension=3))
/// '-h-k'
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct SymbolicIndex(pub(crate) AnyIndex);

/// An index of the crate of the dimension `N` of the coefficients `coefficients` and the constant
/// `constant`.
fn index_of<const N: usize>(
    coefficients: VectorInput<'_>,
    constant: i64,
    operation: &'static str,
) -> Result<AnyIndex>
where
    Index<N>: Into<AnyIndex>,
{
    let c: [i64; N] = coefficients
        .vector::<i64, N>("the index")
        .map(<[i64; N]>::from)?;
    Ok(Index::new(c, constant).of(operation)?.into())
}

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymbolicIndex {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (coefficients, constant = None, *, dimension = Keyword::default()))]
    fn new(
        coefficients: &Bound<'_, PyAny>,
        constant: Option<&Bound<'_, PyAny>>,
        dimension: Keyword<'_>,
    ) -> Result<Self> {
        const OPERATION: &str = "SymbolicIndex";
        let Keyword(dimension) = dimension;
        if coefficients.cast::<pyo3::types::PyString>().is_ok() {
            if constant.is_some() {
                return Err(Refusal::Type(format!(
                    "{OPERATION}: a text holds the constant: pass the text and its dimension"
                )));
            }
            let text = text(coefficients, Place::argument(OPERATION, "text"))?;
            let n = dimension_of_text(dimension.as_ref(), OPERATION)?;
            return parsed_in(&text, n, OPERATION, |t, m| {
                read_dimensional!(AnyIndex, Index, t, m)
            })
            .map(Self);
        }
        if dimension.is_some() {
            return Err(Refusal::Type(format!(
                "{OPERATION}: the dimension is given with a text only: the coefficients give it"
            )));
        }
        let Some(constant) = constant else {
            return Err(Refusal::Type(format!(
                "{OPERATION}: the coefficients are given with the constant: pass both"
            )));
        };
        let constant = integer(constant, Place::argument(OPERATION, "constant"))?;
        let place = Place::argument(OPERATION, "coefficients");
        let coefficients = VectorInput::read(coefficients, place, Takes::Integer)?;
        let n = self::dimension(coefficients.len(), place, GivenAs::Entries)?;
        crate::boundary::by_dimension!(n, index_of(coefficients, constant, OPERATION)).map(Self)
    }

    /// The index 0 of a `dimension`, 1, 2 or 3, without letters and constant.
    ///
    /// Parameters
    /// ----------
    /// dimension : int
    ///     1, 2 or 3.
    ///
    /// Returns
    /// -------
    /// SymbolicIndex
    ///     The index 0.
    ///
    /// Raises
    /// ------
    /// ValueError
    ///     For a dimension other than 1, 2 and 3.
    /// TypeError
    ///     For a dimension that is no `int`.
    ///
    /// Examples
    /// --------
    /// The index 0 of space:
    ///
    /// >>> from symcrys import SymbolicIndex
    /// >>> str(SymbolicIndex.default(3))
    /// '0'
    #[staticmethod]
    fn default(dimension: &Bound<'_, PyAny>) -> Result<Self> {
        let place = Place::argument("SymbolicIndex.default", "dimension");
        let n = self::dimension(count(dimension, place)?, place, GivenAs::Argument)?;
        Ok(Self(match n {
            1 => Index::<1>::default().into(),
            2 => Index::<2>::default().into(),
            _ => Index::<3>::default().into(),
        }))
    }

    /// The coefficients of h, k, l, an array of as many integers as the dimension.
    ///
    /// Returns
    /// -------
    /// ndarray of int
    ///     The coefficients.
    ///
    /// Examples
    /// --------
    /// The coefficients of the index 2k − h, which has no l:
    ///
    /// >>> from symcrys import SymbolicIndex
    /// >>> SymbolicIndex("2k-h", dimension=3).coefficients()
    /// array([-1,  2,  0])
    fn coefficients<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyIndex, |x| vector_result(
            py,
            &symcrys::Vector::new(x.coefficients())
        ))
    }

    /// The constant.
    ///
    /// Returns
    /// -------
    /// int
    ///     The constant, 0 for the indices of crystal forms in letters.
    ///
    /// Examples
    /// --------
    /// The constant of the index h + 1:
    ///
    /// >>> from symcrys import SymbolicIndex
    /// >>> SymbolicIndex("h+1", dimension=3).constant()
    /// 1
    fn constant(&self) -> i64 {
        with_dimension!(&self.0, AnyIndex, |x| x.constant())
    }

    /// The index for given values of the letters, those of a face or an edge `values`, an `Hkl`: 3
    /// for ``2k-h`` and (123).
    ///
    /// Parameters
    /// ----------
    /// values : Hkl
    ///     The values of h, k, l, of the dimension of the index.
    ///
    /// Returns
    /// -------
    /// int
    ///     The value.
    ///
    /// Raises
    /// ------
    /// OverflowError
    ///     Where the index does not fit.
    /// ValueError
    ///     For values of another dimension.
    /// TypeError
    ///     For a value that is no `Hkl`.
    ///
    /// See Also
    /// --------
    /// SymbolicIndices.substitute : All indices of a face for given values.
    ///
    /// Examples
    /// --------
    /// The index 2k − h with the values of (123), 2·2 − 1:
    ///
    /// >>> from symcrys import Hkl, SymbolicIndex
    /// >>> SymbolicIndex("2k-h", dimension=3).value(Hkl(1, 2, 3))
    /// 3
    fn value(&self, values: &Bound<'_, PyAny>) -> Result<i64> {
        const OPERATION: &str = "SymbolicIndex.value";
        fn of<const N: usize>(x: &Index<N>, values: &Bound<'_, PyAny>) -> Result<i64>
        where
            CrateHkl<N>: Pick<AnyHkl>,
        {
            let place = Place::argument(OPERATION, "values");
            let values = Hkl::of_dimension::<N>(values, place, "the index")?;
            x.value(values).of(OPERATION)
        }
        with_dimension!(&self.0, AnyIndex, |x| of(x, values))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyIndex, |x| x.to_string())
    }

    fn __repr__(&self) -> String {
        let (coefficients, constant): (Vec<String>, i64) =
            with_dimension!(&self.0, AnyIndex, |x| (
                x.coefficients().iter().map(i64::to_string).collect(),
                x.constant()
            ));
        format!("SymbolicIndex([{}], {constant})", coefficients.join(", "))
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        compared::<Self, _>(&self.0, other, op, "SymbolicIndex", |o| o.0, None)
    }

    fn __hash__(&self) -> u64 {
        hashed(&self.0)
    }

    /// The class, the coefficients and the constant, which its constructor takes, by which
    /// `pickle` and `copy` make the value again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let (coefficients, constant): (Vec<i64>, i64) = with_dimension!(
            &slf.get().0,
            AnyIndex,
            |x| (x.coefficients().to_vec(), x.constant())
        );
        reduced(
            &slf.get_type(),
            vec![object(py, coefficients)?, object(py, constant)?],
            &[],
        )
    }
}

impl SymbolicIndex {
    /// The object of an index of a result.
    pub(crate) fn result(py: Python<'_>, value: impl Into<AnyIndex>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(value.into()))?.into_any())
    }
}

/// The Miller indices of a face in letters, such as ``h,0,l``: the face for every value of h, k and
/// l, as the faces of a crystal form are written.
///
/// A face has three indices, or four, ``h,k,i,l``, of hexagonal axes, the third i = −(h + k). In
/// the plane an edge has two, ``h,k``, or three, ``h,k,i``, and on a line there is one, ``h``.
/// Those of a crystal form are given by `CrystalForm.miller_indices`.
///
/// Parameters
/// ----------
/// text : str
///     The indices separated by commas, with white space around them or without, the terms of an
///     index in any order. The third index of hexagonal axes is the letter i or the negative sum of
///     the first two, ``-2h`` after ``h,h``.
/// dimension : int
///     1, 2 or 3.
///
/// Raises
/// ------
/// ParseError
///     For a text that is no indices of the dimension.
/// InvalidInputError
///     For indices of hexagonal axes whose third is not the negative sum of the first two.
/// OverflowError
///     For a number that does not fit.
/// ValueError
///     For a dimension other than 1, 2 and 3.
/// TypeError
///     For a text that is no `str`, or a dimension that is no `int` or is left out.
///
/// See Also
/// --------
/// SymbolicIndex : One index in letters.
/// Hkl : A face by its indices in numbers.
///
/// Notes
/// -----
/// ``str()`` writes the indices separated by commas, i third, as the letter where it is −h−k.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#coordinates-with-letters>.
///
/// Examples
/// --------
/// The faces (hhl) of a cubic crystal, and the one of them with h = 1 and l = 2:
///
/// >>> from symcrys import Hkl, SymbolicIndices
/// >>> faces = SymbolicIndices("h,h,l", dimension=3)
/// >>> str(faces.substitute(Hkl(1, 0, 2)))
/// '(112)'
///
/// The four indices of hexagonal axes. The third one is written as i:
///
/// >>> str(SymbolicIndices("h, k, -h-k, l", dimension=3))
/// 'h,k,i,l'
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct SymbolicIndices(pub(crate) AnyIndices);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymbolicIndices {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (text, *, dimension))]
    fn new(text: &Bound<'_, PyAny>, dimension: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "SymbolicIndices";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        let n = dimension_of_text(Some(dimension), OPERATION)?;
        parsed_in(&text, n, OPERATION, |t, m| {
            read_dimensional!(AnyIndices, Indices, t, m)
        })
        .map(Self)
    }

    /// The indices h, k, l, in the plane h, k, on a line h, a list of `SymbolicIndex`; the index i
    /// of hexagonal axes is given by `i`.
    ///
    /// Returns
    /// -------
    /// list of SymbolicIndex
    ///     As many indices as the dimension.
    ///
    /// Examples
    /// --------
    /// Of the four indices of a face of hexagonal axes the three without i:
    ///
    /// >>> from symcrys import SymbolicIndices
    /// >>> faces = SymbolicIndices("h,h,-2h,l", dimension=3)
    /// >>> [str(index) for index in faces.indices()]
    /// ['h', 'h', 'l']
    fn indices<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyIndices, |x| list(
            py,
            x.indices().iter().copied(),
            |i| { SymbolicIndex::result(py, i) }
        ))
    }

    /// Whether the indices are those of hexagonal axes, with i: ``h,k,i,l`` or, in the plane,
    /// ``h,k,i``.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for indices with i.
    ///
    /// Examples
    /// --------
    /// Four indices of a face of space, and three:
    ///
    /// >>> from symcrys import SymbolicIndices
    /// >>> SymbolicIndices("h,k,i,l", dimension=3).has_i()
    /// True
    /// >>> SymbolicIndices("h,k,l", dimension=3).has_i()
    /// False
    fn has_i(&self) -> bool {
        with_dimension!(&self.0, AnyIndices, |x| x.has_i())
    }

    /// The index i of hexagonal axes, the third index, such as ``-2h`` of ``h,h,-2h,l``, a
    /// `SymbolicIndex`; `None` for indices without it.
    ///
    /// Returns
    /// -------
    /// SymbolicIndex or None
    ///     The index i, the negative sum of the first two.
    ///
    /// Examples
    /// --------
    /// The third index of the hexagonal prism (11-20) and of a general face:
    ///
    /// >>> from symcrys import SymbolicIndices
    /// >>> str(SymbolicIndices("1,1,-2,0", dimension=3).i())
    /// '-2'
    /// >>> str(SymbolicIndices("h,k,i,l", dimension=3).i())
    /// '-h-k'
    fn i<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyIndices, |x| x
            .i()
            .map(|i| SymbolicIndex::result(py, *i))
            .transpose())
    }

    /// The face for given values of the letters, those of an `Hkl`: (103) for ``h,0,l`` and (123).
    ///
    /// Parameters
    /// ----------
    /// values : Hkl
    ///     The values of h, k, l, of the dimension of the indices. That of a letter that does not
    ///     occur is ignored.
    ///
    /// Returns
    /// -------
    /// Hkl
    ///     The face, without i. Its indices are not reduced to coprime ones.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For values with which every index is zero, which is no face.
    /// OverflowError
    ///     Where an index does not fit.
    /// ValueError
    ///     For values of another dimension.
    /// TypeError
    ///     For a value that is no `Hkl`.
    ///
    /// Notes
    /// -----
    /// With some values, such as h = k, the face can lie on a more special position than the
    /// letters say; this is not checked.
    ///
    /// Examples
    /// --------
    /// The value of k is ignored in the faces (h0l):
    ///
    /// >>> from symcrys import Hkl, SymbolicIndices
    /// >>> faces = SymbolicIndices("h,0,l", dimension=3)
    /// >>> str(faces.substitute(Hkl(1, 2, 3)))
    /// '(103)'
    fn substitute<'py>(
        &self,
        py: Python<'py>,
        values: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymbolicIndices.substitute";
        fn of<'py, const N: usize>(
            py: Python<'py>,
            x: &Indices<N>,
            values: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateHkl<N>: Pick<AnyHkl> + Into<AnyHkl>,
        {
            let place = Place::argument(OPERATION, "values");
            let values = Hkl::of_dimension::<N>(values, place, "the face")?;
            Hkl::result(py, x.substitute(values).of(OPERATION)?)
        }
        with_dimension!(&self.0, AnyIndices, |x| of(py, x, values))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyIndices, |x| x.to_string())
    }

    fn __repr__(&self) -> String {
        format!(
            "SymbolicIndices({}, dimension={})",
            quoted(&self.__str__()),
            self.0.dimension()
        )
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        compared::<Self, _>(&self.0, other, op, "SymbolicIndices", |o| o.0, None)
    }

    fn __hash__(&self) -> u64 {
        hashed(&self.0)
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

impl SymbolicIndices {
    /// The object of indices of a result.
    pub(crate) fn result(py: Python<'_>, value: impl Into<AnyIndices>) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(value.into()))?.into_any())
    }
}

/// Lattice directions in letters, such as ``[u,2u,w]``: every direction that values of u, v and w
/// give, here those of a plane; or one direction in numbers, ``[001]``.
///
/// The nonpolar directions of a class are given so (`Setting.nonpolar_directions`). An index is a
/// sum of the letters with integer coefficients, such as u − v. In the plane the letters are u and
/// v, on a line u.
///
/// Parameters
/// ----------
/// text : str
///     The indices in brackets, separated by commas, ``[u,2u,w]``, or side by side as print writes
///     them, ``[u2uw]``, with a minus sign for the overbar; a single direction as a `Uvw` is
///     written.
/// dimension : int
///     1, 2 or 3.
///
/// Raises
/// ------
/// ParseError
///     For a text that is no direction of the dimension in letters or numbers, among them one with
///     letters and a number other than 0.
/// ZeroVectorError
///     Where every index is zero.
/// OverflowError
///     For a coefficient that does not fit.
/// ValueError
///     For a dimension other than 1, 2 and 3.
/// TypeError
///     For a text that is no `str`, or a dimension that is no `int` or is left out.
///
/// See Also
/// --------
/// Uvw : One direction by its indices in numbers.
/// SymbolicIndices : The faces of a crystal form in letters.
///
/// Notes
/// -----
/// Two values are equal where their indices are, letter by letter: ``[u,2u,w]`` and
/// ``[-u,-2u,w]`` hold the same directions and are not equal. `SymbolicDirection.contains` tells
/// whether a direction is held.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#polar-directions>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#coordinates-with-letters>.
///
/// Examples
/// --------
/// The directions normal to the twofold axis [100] of quartz, on hexagonal axes, and the one of
/// them with u = 1 and w = 3:
///
/// >>> from symcrys import SymbolicDirection, Uvw
/// >>> plane = SymbolicDirection("[u2uw]", dimension=3)
/// >>> str(plane), str(plane.substitute(Uvw(1, 0, 3)))
/// ('[u,2u,w]', '[123]')
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen)]
pub(crate) struct SymbolicDirection(AnyDirections);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl SymbolicDirection {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    #[pyo3(signature = (text, *, dimension))]
    fn new(text: &Bound<'_, PyAny>, dimension: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "SymbolicDirection";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        let n = dimension_of_text(Some(dimension), OPERATION)?;
        parsed_in(&text, n, OPERATION, |t, m| {
            read_dimensional!(AnyDirections, Directions, t, m)
        })
        .map(Self)
    }

    /// The coefficients of u, v, w in each index.
    ///
    /// Returns
    /// -------
    /// ndarray of int
    ///     One row for each index, one column for each letter. Every entry is zero for a single
    ///     direction.
    ///
    /// Examples
    /// --------
    /// The first two indices of a plane of directions go with u, the third is w:
    ///
    /// >>> from symcrys import SymbolicDirection
    /// >>> SymbolicDirection("[u,2u,w]", dimension=3).coefficients()
    /// array([[1, 0, 0],
    ///        [2, 0, 0],
    ///        [0, 0, 1]])
    fn coefficients<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        with_dimension!(&self.0, AnyDirections, |x| matrix_result(
            py,
            x.coefficients()
        ))
    }

    /// The direction where it is a single one, without letters.
    ///
    /// Returns
    /// -------
    /// Uvw or None
    ///     The direction, or `None` for directions in letters.
    ///
    /// Examples
    /// --------
    /// The normal of a mirror plane is one direction, the directions normal to an axis are many:
    ///
    /// >>> from symcrys import SymbolicDirection
    /// >>> str(SymbolicDirection("[010]", dimension=3).single())
    /// '[010]'
    /// >>> SymbolicDirection("[u,v,0]", dimension=3).single() is None
    /// True
    fn single<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyDirections, |x| x
            .single()
            .map(|d| Uvw::result(py, d))
            .transpose())
    }

    /// Whether a direction is one of these, or a multiple of one, its opposite among them.
    ///
    /// Parameters
    /// ----------
    /// direction : Uvw
    ///     A direction of the same dimension.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` where some values of the letters give the direction or a multiple of it.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the direction with every index zero.
    /// OverflowError
    ///     For an index of magnitude 2⁶³.
    /// ValueError
    ///     For a direction of another dimension.
    /// TypeError
    ///     For a value that is no `Uvw`.
    ///
    /// Examples
    /// --------
    /// The directions normal to a sixfold axis, with [2-10] and without [101]:
    ///
    /// >>> from symcrys import SymbolicDirection, Uvw
    /// >>> plane = SymbolicDirection("[u,v,0]", dimension=3)
    /// >>> plane.contains(Uvw(2, -1, 0)), plane.contains(Uvw(1, 0, 1))
    /// (True, False)
    fn contains(&self, direction: &Bound<'_, PyAny>) -> Result<bool> {
        const OPERATION: &str = "SymbolicDirection.contains";
        fn of<const N: usize>(x: &Directions<N>, direction: &Bound<'_, PyAny>) -> Result<bool>
        where
            CrateUvw<N>: Pick<AnyUvw> + Into<AnyUvw>,
        {
            let place = Place::argument(OPERATION, "direction");
            let direction = Uvw::of_dimension::<N>(direction, place, "the directions")?;
            x.contains(direction).of(OPERATION)
        }
        with_dimension!(&self.0, AnyDirections, |x| of(x, direction))
    }

    /// The direction for given values of the letters, those of a `Uvw`: [123] for ``[u,2u,w]``
    /// and u = 1, w = 3.
    ///
    /// Parameters
    /// ----------
    /// values : Uvw
    ///     The values of u, v, w, of the dimension of the directions. That of a letter that does not
    ///     occur is ignored.
    ///
    /// Returns
    /// -------
    /// Uvw
    ///     The direction; a single direction as it is. Its indices are not reduced to coprime ones.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     For values with which every index is zero, which is no direction.
    /// OverflowError
    ///     Where an index does not fit.
    /// ValueError
    ///     For values of another dimension.
    /// TypeError
    ///     For a value that is no `Uvw`.
    ///
    /// Examples
    /// --------
    /// The value of v is ignored where v does not occur:
    ///
    /// >>> from symcrys import SymbolicDirection, Uvw
    /// >>> plane = SymbolicDirection("[u,-u,w]", dimension=3)
    /// >>> str(plane.substitute(Uvw(1, 9, 2)))
    /// '[1-12]'
    fn substitute<'py>(
        &self,
        py: Python<'py>,
        values: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "SymbolicDirection.substitute";
        fn of<'py, const N: usize>(
            py: Python<'py>,
            x: &Directions<N>,
            values: &Bound<'_, PyAny>,
        ) -> Result<Bound<'py, PyAny>>
        where
            CrateUvw<N>: Pick<AnyUvw> + Into<AnyUvw>,
        {
            let place = Place::argument(OPERATION, "values");
            let values = Uvw::of_dimension::<N>(values, place, "the directions")?;
            Uvw::result(py, x.substitute(values).of(OPERATION)?)
        }
        with_dimension!(&self.0, AnyDirections, |x| of(py, x, values))
    }

    fn __str__(&self) -> String {
        with_dimension!(&self.0, AnyDirections, |x| x.to_string())
    }

    fn __repr__(&self) -> String {
        format!(
            "SymbolicDirection({}, dimension={})",
            quoted(&self.__str__()),
            self.0.dimension()
        )
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        compared::<Self, _>(&self.0, other, op, "SymbolicDirection", |o| o.0, None)
    }

    fn __hash__(&self) -> u64 {
        hashed(&self.0)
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

impl SymbolicDirection {
    /// The object of directions of a result.
    pub(crate) fn result(
        py: Python<'_>,
        value: impl Into<AnyDirections>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(value.into()))?.into_any())
    }
}

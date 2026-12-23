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
    Hkil as CrateHkil, Hkl as CrateHkl, SymbolicIndex as Index, SymbolicIndices as Indices,
    Uvtw as CrateUvtw, Uvw as CrateUvw,
};

use crate::boundary::{
    GivenAs, Keyword, Of, Place, Refusal, Result, Takes, VectorInput, count, dimension, hashed,
    instance, integer, list, not_asked_of, object, other_dimension, quoted, reduced,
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
    /// `reduced` gives the coprime ones. [000] is a value, but a question that needs a direction
    /// refuses it.
    ///
    /// Made from its indices, `args`, one to three integers, or from a text with its `dimension`,
    /// 1, 2 or 3: ``[1-10]``, as ``str()`` writes it, ``[1 -1 0]`` or ``[10,-1,0]``. Two directions
    /// of one dimension are ordered by their first index, then by the next.
    ///
    /// Raises `ParseError` for a text that is no direction of the dimension, `ValueError` for no
    /// index or more than three, or for a dimension other than 1, 2 and 3, `TypeError` for an index
    /// that is no integer or a text without its dimension, and `OverflowError` for an index beyond
    /// the 64-bit integers.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    ///
    /// >>> str(Uvw(1, -1, 0))
    /// '[1-10]'
    /// >>> Uvw("[1 -1 0]", dimension=3) == Uvw(1, -1, 0)
    /// True
    /// >>> Uvw(0, 0, 1) < Uvw(1, 0, 0)
    /// True
    /// >>> Uvw("[12]", dimension=2)
    /// Uvw(1, 2)
    /// >>> Uvw("[12]", dimension=1)
    /// Uvw(12)
    Uvw(AnyUvw, CrateUvw, "Uvw"),
    indices: "The indices u, v, w, in the plane u, v, on a line u, an array.

>>> Uvw(1, -1, 0).indices
array([ 1, -1,  0])",
    reduced: "The direction with coprime indices, [1-10] for [2-20]: the indices divided by their greatest
common divisor, their signs kept.

Raises `ZeroVectorError` for all zeros and `OverflowError` where a reduced index does not fit.

>>> Uvw(2, -4, 0).reduced()
Uvw(1, -2, 0)",
    methods: {
        /// The direction by its four indices [uvtw] of hexagonal axes, a `Uvtw`, in the smallest
        /// integers: [2u − v, 2v − u, −(u + v), 3w] divided by their greatest common divisor.
        ///
        /// [100] is [2-1-10], not [10-10]: unlike those of a face, the first, second and last of
        /// the four indices are not the three.
        ///
        /// Raises `ZeroVectorError` for [000], `OverflowError` where an index of the result does
        /// not fit, and `ValueError` for a direction of the plane or of a line.
        ///
        /// >>> Uvw(1, 0, 0).to_uvtw()
        /// Uvtw(2, -1, -1, 0)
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
    /// `reduced` gives the coprime ones. (000) is a value, but a question that needs a face refuses
    /// it.
    ///
    /// Made from its indices, `args`, one to three integers, or from a text with its `dimension`,
    /// 1, 2 or 3: ``(1-10)``, as ``str()`` writes it, ``(1 -1 0)`` or ``(10,-1,0)``. Two faces of
    /// one dimension are ordered by their first index, then by the next.
    ///
    /// Raises `ParseError` for a text that is no face of the dimension, `ValueError` for no index
    /// or more than three, or for a dimension other than 1, 2 and 3, `TypeError` for an index that
    /// is no integer or a text without its dimension, and `OverflowError` for an index beyond the
    /// 64-bit integers.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    ///
    /// >>> str(Hkl(1, 1, 1))
    /// '(111)'
    /// >>> Hkl("(10,-1,0)", dimension=3)
    /// Hkl(10, -1, 0)
    /// >>> Hkl(0, 0, 1) < Hkl(1, 0, 0)
    /// True
    /// >>> Hkl("(12)", dimension=2)
    /// Hkl(1, 2)
    /// >>> Hkl("(12)", dimension=1)
    /// Hkl(12)
    Hkl(AnyHkl, CrateHkl, "Hkl"),
    indices: "The indices h, k, l, in the plane h, k, on a line h, an array.

>>> Hkl(1, 0, 0).indices
array([1, 0, 0])",
    reduced: "The face with coprime indices, (1-10) for (2-20): the indices divided by their greatest
common divisor, their signs kept.

Raises `ZeroVectorError` for all zeros and `OverflowError` where a reduced index does not fit.

>>> Hkl(2, 2, -4).reduced()
Hkl(1, 1, -2)",
    methods: {
        /// The face by its four Bravais–Miller indices (hkil) of hexagonal axes, i = −(h + k), an
        /// `Hkil`.
        ///
        /// Raises `OverflowError` where i does not fit, and `ValueError` for a face of the plane or
        /// of a line.
        ///
        /// >>> Hkl(1, 0, 1).to_hkil()
        /// Hkil(1, 0, -1, 1)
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
        /// It lies in both faces, hu + kv + lw = 0. Its indices are the cross product of the
        /// indices of this face and of `other`, divided by their greatest common divisor, so that
        /// the faces in the other order give the opposite direction.
        ///
        /// Raises `ZeroVectorError` for (000), which is no face, `OverflowError` where an index of
        /// the axis does not fit, `TypeError` for a value that is no `Hkl`, and `ValueError` for a
        /// face of the plane or of a line.
        ///
        /// >>> Hkl(1, 0, 0).zone_axis(Hkl(0, 1, 0))
        /// Uvw(0, 0, 1)
        /// >>> Hkl(1, 1, 0).zone_axis(Hkl(2, 2, 0)) is None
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
    /// without i. (0000) is a value, but a question that needs a face refuses it.
    ///
    /// Made from its indices, `args`, the four integers h, k, i, l, or from a text: ``(1-100)``, as
    /// ``str()`` writes it, ``(1 -1 0 0)`` or ``(10,-10,0,0)``. Two faces are ordered by their
    /// first index, then by the next.
    ///
    /// Raises `InvalidInputError` where i is not −(h + k), `ParseError` for a text that is no face
    /// of four indices, `ValueError` for another number of indices, `TypeError` for an index that
    /// is no integer, and `OverflowError` for an index beyond the 64-bit integers.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    ///
    /// >>> str(Hkil(1, -1, 0, 0))
    /// '(1-100)'
    /// >>> Hkil("(1 -1 0 0)") == Hkil(1, -1, 0, 0)
    /// True
    /// >>> Hkil("(10,-10,0,0)")
    /// Hkil(10, -10, 0, 0)
    Hkil(CrateHkil, "Hkil"),
    indices: "The indices h, k, i, l, an array.

>>> Hkil(1, 0, -1, 2).indices()
array([ 1,  0, -1,  2])",
    methods: {
        /// The face by its three Miller indices (hkl), an `Hkl`, which are the four without i.
        ///
        /// >>> Hkil(1, 0, -1, 2).to_hkl()
        /// Hkl(1, 0, 2)
        fn to_hkl<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Hkl::result(py, self.0.to_hkl())
        }
    }
);

four_indices_class!(
    /// A direction of hexagonal axes by its four indices [uvtw], with t = −(u + v).
    ///
    /// They are not the three indices with a fourth: [100] is [2-1-10] (`Uvw.to_uvtw`). They need
    /// not be the smallest integers; [2-1-10] and [4-2-20] are different values of the same
    /// direction. [0000] is a value, but a question that needs a direction refuses it.
    ///
    /// Made from its indices, `args`, the four integers u, v, t, w, or from a text: ``[2-1-10]``,
    /// as ``str()`` writes it, ``[2 -1 -1 0]`` or ``[20,-10,-10,0]``. Two directions are ordered by
    /// their first index, then by the next.
    ///
    /// Raises `InvalidInputError` where t is not −(u + v), `ParseError` for a text that is no
    /// direction of four indices, `ValueError` for another number of indices, `TypeError` for an
    /// index that is no integer, and `OverflowError` for an index beyond the 64-bit integers.
    ///
    /// Guide: <https://manganite.github.io/symcrys/point-groups.html#directions-and-faces>.
    ///
    /// >>> str(Uvtw(2, -1, -1, 0))
    /// '[2-1-10]'
    /// >>> Uvtw("[2 -1 -1 0]") == Uvtw(2, -1, -1, 0)
    /// True
    /// >>> Uvtw("[20,-10,-10,0]")
    /// Uvtw(20, -10, -10, 0)
    Uvtw(CrateUvtw, "Uvtw"),
    indices: "The indices u, v, t, w, an array.

>>> Uvtw(2, -1, -1, 3).indices()
array([ 2, -1, -1,  3])",
    methods: {
        /// The direction by its three indices [uvw], a `Uvw`, in the smallest integers: [u − t,
        /// v − t, w] divided by their greatest common divisor.
        ///
        /// Raises `ZeroVectorError` for [0000] and `OverflowError` where an index of the result
        /// does not fit.
        ///
        /// >>> Uvtw(2, -1, -1, 0).to_uvw()
        /// Uvw(1, 0, 0)
        fn to_uvw<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Uvw::result(py, self.0.to_uvw().of("Uvtw.to_uvw")?)
        }
    }
);

/// One Miller index in letters, such as ``2k-h``: a sum of the letters h, k, l with integer
/// coefficients, and of an integer constant.
///
/// The indices of the faces of a crystal form are written so (`SymbolicIndices`). In the plane the
/// letters are h and k, on a line h; the index i of hexagonal axes is −h−k. Two indices are equal
/// where their coefficients and constants are, in whatever order the terms were written.
///
/// Made from its `coefficients` of h, k, l, one to three integers, and its `constant`, or from a
/// text with its `dimension`, 1, 2 or 3. The text is read as ``str()`` writes it, with the terms in
/// any order, ``-h+2k``, and with ``i`` for −h−k in space and in the plane; without spaces.
///
/// Raises `ParseError` for a text that is no index of the dimension, `ValueError` for no
/// coefficient or more than three, or for a dimension other than 1, 2 and 3, `TypeError` for an
/// entry that is no integer or a text without its dimension, and `OverflowError` for an integer
/// beyond the 64-bit integers.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
///
/// >>> str(SymbolicIndex([-1, 2, 0], 0))
/// '2k-h'
/// >>> SymbolicIndex("2k-h", dimension=3) == SymbolicIndex([-1, 2, 0], 0)
/// True
/// >>> SymbolicIndex([1, 1], -1)
/// SymbolicIndex([1, 1], -1)
/// >>> str(SymbolicIndex("-h-k", dimension=2))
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
    /// Raises `ValueError` for a dimension other than 1, 2 and 3 and `TypeError` for one that is no
    /// `int`.
    ///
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
    /// >>> SymbolicIndex("h+1", dimension=3).constant()
    /// 1
    fn constant(&self) -> i64 {
        with_dimension!(&self.0, AnyIndex, |x| x.constant())
    }

    /// The index for given values of the letters, those of a face or an edge `values`, an `Hkl`: 3
    /// for ``2k-h`` and (123).
    ///
    /// Raises `TypeError` for a value that is no `Hkl`, `ValueError` for one of another dimension
    /// and `OverflowError` where the index does not fit.
    ///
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
///
/// Made from a `text` and its `dimension`, 1, 2 or 3, with the terms of an index in any order and
/// with white space around the commas; the third index of hexagonal axes is the negative sum of the
/// first two, ``-2h`` after ``h,h``. ``str()`` writes the indices separated by commas, i third, as
/// the letter i where it is −h−k.
///
/// Raises `ParseError` for a text that is no indices of the dimension, `InvalidInputError` for
/// indices of hexagonal axes whose third is not the negative sum of the first two, `ValueError` for
/// a dimension other than 1, 2 and 3, `TypeError` for a text that is no `str` or one without its
/// dimension, and `OverflowError` for a number that does not fit.
///
/// Guide: <https://manganite.github.io/symcrys/point-groups.html#crystal-forms>.
///
/// >>> indices = SymbolicIndices("h,k,-h-k,l", dimension=3)
/// >>> indices.has_i()
/// True
/// >>> str(indices.substitute(Hkl(1, 0, 0)))
/// '(100)'
/// >>> str(SymbolicIndices("h,h,l", dimension=3))
/// 'h,h,l'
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
    /// >>> [str(i) for i in SymbolicIndices("h,k,-h-k,l", dimension=3).indices()]
    /// ['h', 'k', 'l']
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
    /// >>> SymbolicIndices("h,k,l", dimension=3).has_i()
    /// False
    fn has_i(&self) -> bool {
        with_dimension!(&self.0, AnyIndices, |x| x.has_i())
    }

    /// The index i of hexagonal axes, the third index, such as ``-2h`` of ``h,h,-2h,l``, a
    /// `SymbolicIndex`; `None` for indices without it.
    ///
    /// >>> str(SymbolicIndices("h,k,-h-k,l", dimension=3).i())
    /// '-h-k'
    fn i<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyIndices, |x| x
            .i()
            .map(|i| SymbolicIndex::result(py, *i))
            .transpose())
    }

    /// The face for given values of the letters, those of an `Hkl`: (103) for ``h,0,l`` and (123).
    ///
    /// A letter that does not occur is ignored. The indices are not reduced to coprime ones. With
    /// some values, such as h = k, the face can lie on a more special position than the letters
    /// say; this is not checked.
    ///
    /// Raises `InvalidInputError` for values with which every index is zero, which is no face,
    /// `TypeError` for a value that is no `Hkl`, `ValueError` for one of another dimension, and
    /// `OverflowError` where an index does not fit.
    ///
    /// >>> SymbolicIndices("h,h,l", dimension=3).substitute(Hkl(1, 2, 3))
    /// Hkl(1, 1, 3)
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
            let values = Hkl::of_dimension::<N>(values, place, "the indices")?;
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

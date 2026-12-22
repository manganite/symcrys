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
            "{operation}: {n} indices given, where the crate takes {taken}"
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
    /// The indices [uvw] of a lattice direction, the coefficients of a vector in the basis of the
    /// lattice (ITA 2016 § 1.3.2, p. 23), of the dimension 1, 2 or 3; made of the indices, or of a
    /// text with its dimension. ``str()`` writes the crate's text, ``[1-10]``. Two directions of
    /// one dimension compare by their indices in order. The crate's ``Uvw``, with its print
    /// sources: <https://docs.rs/symcrys/latest/symcrys/struct.Uvw.html>.
    ///
    /// The constructor gives the direction of the indices `args`, one to three integers, or read
    /// from a text `args` with its `dimension`: ``[1-10]``, ``[1 -1 0]`` or ``[10,-1,0]``, in the
    /// plane ``[1-1]``; ``[12]`` is [1, 2] in the plane and u = 12 on the line.
    ///
    /// Raises `ParseError` for a text of another form, `ValueError` for no index or more than
    /// three, or a dimension other than 1, 2 or 3, `TypeError` for an index that is no integer or a
    /// text without its dimension, and `OverflowError` for an index beyond the 64-bit integers.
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
    indices: "The indices u, v, w, as many as the dimension.

>>> Uvw(1, -1, 0).indices
array([ 1, -1,  0])",
    reduced: "The direction with its indices divided by their greatest common divisor, signs kept.

Raises `ZeroVectorError` for all zeros and `OverflowError` for a reduced index beyond the 64-bit
integers.

>>> Uvw(2, -4, 0).reduced()
Uvw(1, -2, 0)",
    methods: {
        /// The direction [uvw] of hexagonal axes as its four Bravais–Miller indices [uvtw], reduced:
        /// [2u − v, 2v − u, −(u + v), 3w] divided by their greatest common divisor (Frank, _Acta
        /// Cryst._ 18, 862 (1965), Eq. (20), p. 864). Of the directions of space only.
        ///
        /// Raises `ZeroVectorError` for [000], `OverflowError` where a reduced index does not fit,
        /// and `ValueError` for a direction of another dimension.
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
    /// The Miller indices (hkl) of a face, the coefficients of its normal in the reciprocal basis
    /// (ITA 2016 § 1.3.2, p. 23), of the dimension 1, 2 or 3; made of the indices, or of a text
    /// with its dimension. ``str()`` writes the crate's text, ``(1-10)``. Two faces of one
    /// dimension compare by their indices in order. The crate's ``Hkl``, with its print sources:
    /// <https://docs.rs/symcrys/latest/symcrys/struct.Hkl.html>.
    ///
    /// The constructor gives the face of the indices `args`, one to three integers, or read from a
    /// text `args` with its `dimension`: ``(1-10)``, ``(1 -1 0)`` or ``(10,-1,0)``, in the plane
    /// ``(1-1)``; ``(12)`` is (1, 2) in the plane and h = 12 on the line.
    ///
    /// Raises `ParseError` for a text of another form, `ValueError` for no index or more than
    /// three, or a dimension other than 1, 2 or 3, `TypeError` for an index that is no integer or a
    /// text without its dimension, and `OverflowError` for an index beyond the 64-bit integers.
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
    indices: "The indices h, k, l, as many as the dimension.

>>> Hkl(1, 0, 0).indices
array([1, 0, 0])",
    reduced: "The face with its indices divided by their greatest common divisor, signs kept.

Raises `ZeroVectorError` for all zeros and `OverflowError` for a reduced index beyond the 64-bit
integers.

>>> Hkl(2, 2, -4).reduced()
Hkl(1, 1, -2)",
    methods: {
        /// The face (hkl) of hexagonal axes as its four Bravais–Miller indices (hkil), with
        /// i = −(h + k) (Frank, _Acta Cryst._ 18, 862 (1965), Eq. (22), p. 864). Of the faces of
        /// space only.
        ///
        /// Raises `OverflowError` where i does not fit, and `ValueError` for a face of another
        /// dimension.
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

        /// The zone axis [uvw] of this face and the face `other`, an `Hkl` of space: the solution
        /// of the zone law hu + kv + lw = 0, the cross product of the two reduced, so that its sign
        /// follows the order of the faces; `None` for parallel faces. Of the faces of space only.
        ///
        /// Raises `ZeroVectorError` for (000), which is no face, `OverflowError` where a reduced
        /// index does not fit, `TypeError` for a value that is no `Hkl`, and `ValueError` for a
        /// face of another dimension.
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
    /// The face (hkil) of hexagonal axes: its four Bravais–Miller indices, also called
    /// Miller–Bravais indices, with i = −(h + k) (Frank, _Acta Cryst._ 18, 862 (1965),
    /// Eqs. (21)–(22), p. 864); made of the four indices, or of a text. ``str()`` writes the
    /// crate's text, ``(1-100)``. Two faces compare by their indices in order. The crate's
    /// ``Hkil``, with its print sources:
    /// <https://docs.rs/symcrys/latest/symcrys/struct.Hkil.html>.
    ///
    /// The constructor gives the face of the four indices `args`, h, k, i and l, or read from a
    /// text `args`: ``(1-100)``, ``(1 -1 0 0)`` or ``(10,-10,0,0)``.
    ///
    /// Raises `InvalidInputError` unless i = −(h + k), `ParseError` for a text of another form,
    /// `ValueError` for another number of indices, `TypeError` for an index that is no integer, and
    /// `OverflowError` for an index beyond the 64-bit integers.
    ///
    /// >>> str(Hkil(1, -1, 0, 0))
    /// '(1-100)'
    /// >>> Hkil("(1 -1 0 0)") == Hkil(1, -1, 0, 0)
    /// True
    /// >>> Hkil("(10,-10,0,0)")
    /// Hkil(10, -10, 0, 0)
    Hkil(CrateHkil, "Hkil"),
    indices: "The indices h, k, i, l.

>>> Hkil(1, 0, -1, 2).indices()
array([ 1,  0, -1,  2])",
    methods: {
        /// The face as its three Miller indices (hkl), i left out (Frank, _Acta Cryst._ 18, 862
        /// (1965), Eq. (21), p. 864).
        ///
        /// >>> Hkil(1, 0, -1, 2).to_hkl()
        /// Hkl(1, 0, 2)
        fn to_hkl<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Hkl::result(py, self.0.to_hkl())
        }
    }
);

four_indices_class!(
    /// The direction [uvtw] of hexagonal axes: its four Bravais–Miller indices, with
    /// t = −(u + v) (Frank, _Acta Cryst._ 18, 862 (1965), Eqs. (19)–(20), p. 864), in their
    /// smallest integers or not; made of the four indices, or of a text. ``str()`` writes the
    /// crate's text, ``[2-1-10]``. Two directions compare by their indices in order. The crate's
    /// ``Uvtw``, with its print sources: <https://docs.rs/symcrys/latest/symcrys/struct.Uvtw.html>.
    ///
    /// The constructor gives the direction of the four indices `args`, u, v, t and w, or read from
    /// a text `args`: ``[2-1-10]``, ``[2 -1 -1 0]`` or ``[20,-10,-10,0]``.
    ///
    /// Raises `InvalidInputError` unless t = −(u + v), `ParseError` for a text of another form,
    /// `ValueError` for another number of indices, `TypeError` for an index that is no integer, and
    /// `OverflowError` for an index beyond the 64-bit integers.
    ///
    /// >>> str(Uvtw(2, -1, -1, 0))
    /// '[2-1-10]'
    /// >>> Uvtw("[2 -1 -1 0]") == Uvtw(2, -1, -1, 0)
    /// True
    /// >>> Uvtw("[20,-10,-10,0]")
    /// Uvtw(20, -10, -10, 0)
    Uvtw(CrateUvtw, "Uvtw"),
    indices: "The indices u, v, t, w.

>>> Uvtw(2, -1, -1, 3).indices()
array([ 2, -1, -1,  3])",
    methods: {
        /// The direction as its three indices [uvw], reduced: [u − t, v − t, w] divided by their
        /// greatest common divisor (Frank, _Acta Cryst._ 18, 862 (1965), Eq. (19), p. 864).
        ///
        /// Raises `ZeroVectorError` for [0000] and `OverflowError` where a reduced index does not
        /// fit.
        ///
        /// >>> Uvtw(2, -1, -1, 0).to_uvw()
        /// Uvw(1, 0, 0)
        fn to_uvw<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
            Uvw::result(py, self.0.to_uvw().of("Uvtw.to_uvw")?)
        }
    }
);

/// The index of a crystal form written as a linear expression in the letters of the Miller
/// indices, h, k, l in their order, and a constant: ``2k-h``, ``-h-k``, ``0``, of the dimension of
/// its coefficients, 1, 2 or 3. Made of its coefficients and constant, or of a text with its
/// dimension; ``str()`` writes the crate's text. The crate's ``SymbolicIndex``, with its print
/// sources: <https://docs.rs/symcrys/latest/symcrys/struct.SymbolicIndex.html>.
///
/// The constructor gives the index of the coefficients `coefficients` of h, k, l, an array-like of
/// one to three integers, and the constant `constant`; or read from a text `coefficients` with its
/// `dimension`: the letters h, k, l with their coefficients and a constant (``2k-h``, ``0``).
///
/// Raises `ParseError` for a text of another form, `ValueError` for no coefficient or more
/// than three, or a dimension other than 1, 2 or 3, `TypeError` for an entry that is no integer
/// or a text without its dimension, and `OverflowError` for an integer beyond the 64-bit
/// integers.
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

    /// The index 0 of the dimension `dimension`, 1, 2 or 3: no letter and no constant.
    ///
    /// Raises `ValueError` for a dimension other than 1, 2 or 3 and `TypeError` for one that is no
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

    /// The coefficients of h, k, l, as many as the dimension.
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

    /// The value of the index for the Miller indices `values`, an `Hkl` of its dimension.
    ///
    /// Raises `TypeError` for a value that is no `Hkl`, `ValueError` for one of another dimension
    /// and `OverflowError` where the value does not fit.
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

/// The Miller indices of a crystal form written with the letters h, k, l: one symbolic index per
/// index of the dimension, and for hexagonal axes the fourth index i = −(h + k) of the
/// Bravais–Miller indices (hkil) (ITA 2016 § 3.2.1.2.2, p. 723). Read from the crate's text with
/// its dimension; ``str()`` writes it, its indices separated by commas. The crate's
/// ``SymbolicIndices``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.SymbolicIndices.html>.
///
/// The constructor gives the indices read from the text `text` in the dimension `dimension`: the
/// symbolic indices separated by commas, with the fourth index i of hexagonal axes in third place
/// (``h,k,-h-k,l``).
///
/// Raises `ParseError` for a text of another form, `ValueError` for a dimension other than 1,
/// 2 or 3, and `TypeError` for a text without its dimension.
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

    /// The symbolic indices h, k, l, as many as the dimension, without i.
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

    /// Whether the indices have the fourth index i of hexagonal axes.
    ///
    /// >>> SymbolicIndices("h,k,l", dimension=3).has_i()
    /// False
    fn has_i(&self) -> bool {
        with_dimension!(&self.0, AnyIndices, |x| x.has_i())
    }

    /// The fourth index i = −(h + k) of hexagonal axes, `None` where the indices have none.
    ///
    /// >>> str(SymbolicIndices("h,k,-h-k,l", dimension=3).i())
    /// '-h-k'
    fn i<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        with_dimension!(&self.0, AnyIndices, |x| x
            .i()
            .map(|i| SymbolicIndex::result(py, *i))
            .transpose())
    }

    /// The Miller indices of the face for the values `values` of h, k, l, an `Hkl` of the
    /// dimension of the indices.
    ///
    /// Raises `TypeError` for a value that is no `Hkl`, `ValueError` for one of another dimension,
    /// `InvalidInputError` for values that make every index zero, which is no face, or an index i
    /// that is not −(h + k), and `OverflowError` where an index does not fit.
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

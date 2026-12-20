//! The vectors of direct and of reciprocal space that the questions of directions and faces of
//! `LatticeBasis` and `CoordinateChange` take (`crates/MAPPING.md`, rule S, `DirectVector` and
//! `ReciprocalVector`): a lattice direction, a `Uvw`, or the Miller indices of a face, an `Hkl`;
//! or a vector by its coefficients, an array-like, exact or in floating point by the types of its
//! entries (rule N). A method generic over the kind is called once per kind by
//! `with_coefficients!`.

use pyo3::prelude::{Bound, PyAny};
use symcrys::{Hkl as CrateHkl, Rational, Uvw as CrateUvw, Vector};

use crate::boundary::{
    Kind, Place, Refusal, Result, Takes, VectorInput, is_number, is_sequence, type_name,
};
use crate::dimensions::Pick;
use crate::indices::{AnyHkl, AnyUvw, Hkl, Uvw};

/// A vector of the dimension `N` that a caller passes: the indices `I` of a lattice direction or
/// a face, or coefficients, exact or in floating point.
pub(crate) enum Coefficients<I, const N: usize> {
    /// A `Uvw` or an `Hkl`.
    Indices(I),
    /// An array-like of `int` and `Fraction`.
    Exact(Vector<Rational, N>),
    /// An array-like with a `float`.
    Float(Vector<f64, N>),
}

/// The coefficients of the array-like `value` at `place`, of the dimension `N` of `what`; a value
/// that is neither the indices, named `indices`, nor an array-like is a `TypeError`.
fn coefficients<I, const N: usize>(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    what: &str,
    indices: &str,
) -> Result<Coefficients<I, N>> {
    if !(is_sequence(value)? || is_number(value)?) {
        return Err(Refusal::Type(format!(
            "{}: {place} must be {indices} or a vector, a sequence or an array, not {}",
            place.operation,
            type_name(value)
        )));
    }
    let input = VectorInput::read(value, place, Takes::Number)?;
    Ok(match input.kind()? {
        Kind::Exact => Coefficients::Exact(input.vector::<Rational, N>(what)?),
        Kind::Float => Coefficients::Float(input.vector::<f64, N>(what)?),
    })
}

/// A vector of direct space of the dimension `N` of `what` at `place` (`DirectVector`): a `Uvw`
/// of that dimension or an array-like.
pub(crate) fn direct<const N: usize>(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    what: &str,
) -> Result<Coefficients<CrateUvw<N>, N>>
where
    CrateUvw<N>: Pick<AnyUvw>,
{
    if value.cast::<Uvw>().is_ok() {
        return Ok(Coefficients::Indices(Uvw::of_dimension::<N>(
            value, place, what,
        )?));
    }
    coefficients(value, place, what, "a Uvw")
}

/// A vector of reciprocal space of the dimension `N` of `what` at `place` (`ReciprocalVector`):
/// an `Hkl` of that dimension or an array-like.
pub(crate) fn reciprocal<const N: usize>(
    value: &Bound<'_, PyAny>,
    place: Place<'_>,
    what: &str,
) -> Result<Coefficients<CrateHkl<N>, N>>
where
    CrateHkl<N>: Pick<AnyHkl>,
{
    if value.cast::<Hkl>().is_ok() {
        return Ok(Coefficients::Indices(Hkl::of_dimension::<N>(
            value, place, what,
        )?));
    }
    coefficients(value, place, what, "an Hkl")
}

/// Evaluates `$body` with `$v` the vector of `$value`, a [`Coefficients`], of its kind: the body is
/// written once for every kind.
macro_rules! with_coefficients {
    ($value:expr, |$v:ident| $body:expr) => {
        match $value {
            $crate::vectors::Coefficients::Indices($v) => $body,
            $crate::vectors::Coefficients::Exact($v) => $body,
            $crate::vectors::Coefficients::Float($v) => $body,
        }
    };
}
pub(crate) use with_coefficients;

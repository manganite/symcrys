//! The kinds of argument of a method that takes a direction, a face or a point in several kinds
//! (`crates/MAPPING.md`, rule S): integer indices (`Uvw`, `Hkl`), an exact vector of `Rational`s
//! or a vector in floating point, which the layer in TypeScript tells apart by the type of the
//! argument and names by `kind` (decision 8).

use symcrys::{Rational, Vector};
use wasm_bindgen::JsValue;

use crate::arrays::{integers, numbers, of_value, rationals, rationals_result, vector};
use crate::boundary::{Refusal, layer_text};
use crate::flat::Flat;

/// The coefficients of a vector as a caller passes them, of any length.
pub(crate) enum Coefficients {
    /// The indices of a `Uvw` or an `Hkl`.
    Indices(Vec<i64>),
    /// An exact vector.
    Exact(Vec<Rational>),
    /// A vector in floating point.
    Float(Vec<f64>),
}

/// The coefficients of a vector in the dimension `N`.
pub(crate) enum Fixed<const N: usize> {
    /// The indices of a `Uvw` or an `Hkl`.
    Indices([i64; N]),
    /// An exact vector.
    Exact(Vector<Rational, N>),
    /// A vector in floating point.
    Float(Vector<f64, N>),
}

impl Coefficients {
    /// The coefficients of the input `data`, the argument `name` of `operation`, of the kind
    /// `kind` that the layer gives and wrote them as (`vectorInput` of `ts/vectors.ts`):
    /// `indices`, `exact` or `float`; any other kind is a mismatch, which no caller causes.
    pub(crate) fn read(
        kind: &JsValue,
        data: &[f64],
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        match layer_text(kind, "the kind of the argument", operation)?.as_str() {
            "indices" => integers(data, operation).map(Self::Indices),
            "exact" => rationals(data, operation).map(Self::Exact),
            "float" => numbers(data, operation).map(Self::Float),
            other => Err(Refusal::mismatch(
                operation,
                format!("the kind of {name} is indices, exact or float, not {other}"),
            )),
        }
    }

    /// The refusal of a point of `operation` passed as indices, in one text for every question
    /// of a point: the layer passes a point exact or in floating point only (`pointInput` of
    /// `ts/vectors.ts`), so that this is a mismatch, which no caller causes.
    pub(crate) fn point_as_indices(operation: &str) -> Refusal {
        Refusal::mismatch(operation, "the point is passed as indices")
    }

    /// The number of the coefficients.
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Indices(v) => v.len(),
            Self::Exact(v) => v.len(),
            Self::Float(v) => v.len(),
        }
    }

    /// The coefficients in the dimension `N`: a `RangeError` for another length, of the indices of
    /// an `Hkl` or a `Uvw` as of a value of the package of another dimension.
    pub(crate) fn fixed<const N: usize>(
        self,
        name: &str,
        operation: &str,
    ) -> Result<Fixed<N>, Refusal> {
        Ok(match self {
            Self::Indices(v) => Fixed::Indices(of_value(v, name, operation)?),
            Self::Exact(v) => Fixed::Exact(vector(v, name, operation)?),
            Self::Float(v) => Fixed::Float(vector(v, name, operation)?),
        })
    }
}

/// A result vector exact or in floating point, as a flat result: the parts of the rationals, or
/// the numbers.
pub(crate) enum Image<const N: usize> {
    /// Exact.
    Exact(Vector<Rational, N>),
    /// In floating point.
    Float(Vector<f64, N>),
}

impl<const N: usize> Image<N> {
    /// The vector as a flat result of `operation`: the list of the parts of the rationals, or of
    /// the numbers.
    pub(crate) fn flat(&self, operation: &'static str) -> Result<Vec<f64>, Refusal> {
        Ok(match self {
            Self::Exact(v) => Flat::of(&rationals_result(*v.components(), operation)?, operation)?,
            Self::Float(v) => Flat::of(v.components().as_slice(), operation)?,
        })
    }
}

impl<const N: usize> From<Vector<Rational, N>> for Image<N> {
    fn from(v: Vector<Rational, N>) -> Self {
        Self::Exact(v)
    }
}

impl<const N: usize> From<Vector<f64, N>> for Image<N> {
    fn from(v: Vector<f64, N>) -> Self {
        Self::Float(v)
    }
}

/// Applies `$f` to the vector of direct space that `$c` (a [`Fixed`]) holds, as the crate's type of
/// its kind: a `Uvw`, an exact vector or one in floating point.
macro_rules! direct {
    ($c:expr, |$v:ident| $body:expr) => {
        match $c {
            $crate::vectors::Fixed::Indices(x) => {
                let $v = symcrys::Uvw(x);
                $body
            }
            $crate::vectors::Fixed::Exact(x) => {
                let $v = x;
                $body
            }
            $crate::vectors::Fixed::Float(x) => {
                let $v = x;
                $body
            }
        }
    };
}
pub(crate) use direct;

/// Applies `$f` to the vector of reciprocal space that `$c` (a [`Fixed`]) holds, as the crate's
/// type of its kind: an `Hkl`, an exact vector or one in floating point.
macro_rules! reciprocal {
    ($c:expr, |$v:ident| $body:expr) => {
        match $c {
            $crate::vectors::Fixed::Indices(x) => {
                let $v = symcrys::Hkl(x);
                $body
            }
            $crate::vectors::Fixed::Exact(x) => {
                let $v = x;
                $body
            }
            $crate::vectors::Fixed::Float(x) => {
                let $v = x;
                $body
            }
        }
    };
}
pub(crate) use reciprocal;

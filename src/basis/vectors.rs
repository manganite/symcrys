//! The arguments of the questions of directions and faces asked of a lattice basis
//! ([`LatticeBasis`](crate::lattices::LatticeBasis)) and of a change of coordinates
//! ([`CoordinateChange`](super::CoordinateChange)): a vector of direct space by its coefficients
//! in the basis ([`DirectVector`]), a lattice direction `[uvw]` among them, and a vector of
//! reciprocal space by its coefficients in the reciprocal basis ([`ReciprocalVector`]), the
//! Miller indices of a face (hkl) among them; each exact or in floating point.

use crate::basis::{Hkl, Uvw};
use crate::error::Result;
use crate::math::exact::{self, BigFraction};
use crate::math::matrix::real::Real as _;
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Real, Vector};

mod sealed {
    use crate::error::Result;
    use crate::math::exact::BigFraction;
    use crate::math::{Matrix, Rational, Real, Vector};

    /// What the questions ask of the coefficients of a vector; not part of the public interface.
    pub trait Coefficients<const N: usize>: Copy {
        /// The numbers of the coefficients in another basis.
        type Coefficient: Real;

        /// The coefficients m·v in the basis that the exact matrix m leads to: exact for exact
        /// input, integer indices included, and in floating point for floating-point input.
        fn image(
            self,
            m: &Matrix<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self::Coefficient, N>>;

        /// The coefficients as `f64`: an index or a fraction correctly rounded (an index exactly
        /// below 2⁵³ in magnitude), a number in floating point as it is.
        fn to_f64(self) -> [f64; N];

        /// The coefficients as exact fractions: of an index or a fraction; none for a number in
        /// floating point.
        fn exact(self) -> Option<Fractions<N>>;
    }

    /// The coefficients of a vector as exact fractions.
    pub struct Fractions<const N: usize>(pub(crate) [BigFraction; N]);
}

/// A vector of direct space by its coefficients in the basis a, b, c of a lattice (in the plane a,
/// b; on the line a): a lattice direction [`Uvw`], or a vector, exact ([`Vector<Rational, N>`]) or
/// in floating point ([`Vector<f64, N>`]). The argument of
/// [`LatticeBasis::direction`](crate::lattices::LatticeBasis::direction),
/// [`LatticeBasis::angle_between_directions`](crate::lattices::LatticeBasis::angle_between_directions)
/// and [`CoordinateChange::direction`](super::CoordinateChange::direction).
///
/// The trait is sealed: the kinds are those of the crate.
pub trait DirectVector<const N: usize>:
    sealed::Coefficients<N, Coefficient = <Self as DirectVector<N>>::Number>
{
    /// The numbers of its coefficients in another basis ([`CoordinateChange::direction`](
    /// super::CoordinateChange::direction)): [`Rational`] for exact input, a lattice direction
    /// included, `f64` for floating-point input.
    type Number: Real;
}

/// A vector of reciprocal space by its coefficients in the reciprocal basis a*, b*, c* of a
/// lattice (in the plane a*, b*; on the line a*): the Miller indices of a face [`Hkl`], or a
/// vector, exact ([`Vector<Rational, N>`]) or in floating point ([`Vector<f64, N>`]). The argument
/// of [`LatticeBasis::face_normal`](crate::lattices::LatticeBasis::face_normal),
/// [`LatticeBasis::angle_between_faces`](crate::lattices::LatticeBasis::angle_between_faces) and
/// [`CoordinateChange::face`](super::CoordinateChange::face).
///
/// The trait is sealed: the kinds are those of the crate.
pub trait ReciprocalVector<const N: usize>:
    sealed::Coefficients<N, Coefficient = <Self as ReciprocalVector<N>>::Number>
{
    /// The numbers of its coefficients in another basis ([`CoordinateChange::face`](
    /// super::CoordinateChange::face)): [`Rational`] for exact input, the Miller indices of a face
    /// included, `f64` for floating-point input.
    type Number: Real;
}

/// m·v of integer indices v, exactly: as the rational vector of the indices, whose image is
/// computed again in fractions of integers of any length where a value on the way does not fit
/// ([`Matrix::checked_apply`]); and where an index has no rational (`i64::MIN`, of magnitude
/// 2⁶³), in fractions of integers of any length from the start.
fn image_of_indices<const N: usize>(
    m: &Matrix<Rational, N>,
    v: [i64; N],
    operation: &'static str,
) -> Result<Vector<Rational, N>> {
    if v.contains(&i64::MIN) {
        let x = v.map(|c| BigFraction::integer(&BigInt::from_i64(c)));
        let image = exact::image(&exact::rows(m.rows()), &x);
        return exact::to_rationals(&image, operation).map(Vector::new);
    }
    let mut x = [Rational::ZERO; N];
    for (o, &c) in x.iter_mut().zip(&v) {
        *o = Rational::try_from(c)?;
    }
    m.checked_apply(&Vector::new(x))
}

/// The `f64` of an index, correctly rounded: exact below 2⁵³ in magnitude.
#[allow(clippy::cast_precision_loss)]
fn index_to_f64(x: i64) -> f64 {
    x as f64
}

macro_rules! indices {
    ($t:ident, $trait:ident) => {
        impl<const N: usize> sealed::Coefficients<N> for $t<N> {
            type Coefficient = Rational;

            fn image(
                self,
                m: &Matrix<Rational, N>,
                operation: &'static str,
            ) -> Result<Vector<Rational, N>> {
                image_of_indices(m, self.0, operation)
            }

            fn to_f64(self) -> [f64; N] {
                self.0.map(index_to_f64)
            }

            fn exact(self) -> Option<sealed::Fractions<N>> {
                Some(sealed::Fractions(
                    self.0.map(|c| BigFraction::integer(&BigInt::from_i64(c))),
                ))
            }
        }

        impl<const N: usize> $trait<N> for $t<N> {
            type Number = Rational;
        }
    };
}

indices!(Uvw, DirectVector);
indices!(Hkl, ReciprocalVector);

impl<const N: usize> sealed::Coefficients<N> for Vector<Rational, N> {
    type Coefficient = Rational;

    fn image(
        self,
        m: &Matrix<Rational, N>,
        operation: &'static str,
    ) -> Result<Vector<Rational, N>> {
        Rational::image(m, self, operation)
    }

    fn to_f64(self) -> [f64; N] {
        self.components().map(Rational::to_f64)
    }

    fn exact(self) -> Option<sealed::Fractions<N>> {
        Some(sealed::Fractions(exact::components(self.components())))
    }
}

impl<const N: usize> sealed::Coefficients<N> for Vector<f64, N> {
    type Coefficient = f64;

    fn image(self, m: &Matrix<Rational, N>, operation: &'static str) -> Result<Vector<f64, N>> {
        f64::image(m, self, operation)
    }

    fn to_f64(self) -> [f64; N] {
        *self.components()
    }

    fn exact(self) -> Option<sealed::Fractions<N>> {
        None
    }
}

macro_rules! vectors {
    ($trait:ident) => {
        impl<const N: usize> $trait<N> for Vector<Rational, N> {
            type Number = Rational;
        }

        impl<const N: usize> $trait<N> for Vector<f64, N> {
            type Number = f64;
        }
    };
}

vectors!(DirectVector);
vectors!(ReciprocalVector);

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn indices_are_carried_exactly_even_where_an_index_does_not_fit_a_rational() {
        let half = Matrix::new([[r(1, 2), Rational::ZERO], [Rational::ZERO, Rational::ONE]]);
        assert_eq!(
            sealed::Coefficients::image(Uvw([1, 2]), &half, "test"),
            Ok(Vector::new([r(1, 2), r(2, 1)]))
        );
        // i64::MIN has no rational, its half has: −2⁶², exactly.
        assert_eq!(
            sealed::Coefficients::image(Hkl([i64::MIN, 0]), &half, "test"),
            Ok(Vector::new([r(-(1 << 62), 1), Rational::ZERO]))
        );
        let identity = Matrix::<Rational, 2>::identity();
        assert!(matches!(
            sealed::Coefficients::image(Uvw([i64::MIN, 0]), &identity, "test"),
            Err(crate::Error::Overflow { .. })
        ));
    }

    #[test]
    fn coefficients_convert_to_floating_point_correctly_rounded() {
        assert_eq!(
            sealed::Coefficients::to_f64(Uvw([(1 << 53) + 1, -3])),
            [9_007_199_254_740_992.0, -3.0]
        );
        assert_eq!(
            sealed::Coefficients::to_f64(Vector::new([r(1, 3), r(-1, 2)])),
            [1.0 / 3.0, -0.5]
        );
        assert_eq!(
            sealed::Coefficients::to_f64(Vector::new([0.1, -0.0])),
            [0.1, -0.0]
        );
    }
}

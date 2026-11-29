//! Exact changes of the coordinate system: a change of basis P and a shift of origin p.

use crate::error::{Error, Result};
use crate::math::{Matrix, Rational, Vector};

/// A change of the coordinate system (P, p), exact: the new basis is (a′, b′, c′) = (a, b, c)·P,
/// the columns of P being the new basis vectors in the old basis, and the new origin is
/// O′ = O + p, p in the old basis (ITA 2016 § 1.5.1, eqs. (1.5.1.4) and (1.5.1.5), p. 76).
///
/// P is not singular; its determinant may be negative, a change of handedness, which ITA allows
/// (§ 1.5.1.2, p. 76).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CoordinateChange<const N: usize> {
    linear: Matrix<Rational, N>,
    shift: Vector<Rational, N>,
}

impl<const N: usize> CoordinateChange<N> {
    /// The change (P, p).
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] where det P = 0; [`Error::Overflow`] where the determinant does not fit.
    pub fn new(linear: Matrix<Rational, N>, shift: Vector<Rational, N>) -> Result<Self> {
        if linear.det()?.is_zero() {
            return Err(Error::Singular {
                operation: "change of coordinates",
            });
        }
        Ok(Self { linear, shift })
    }

    /// The change of basis (P, 0), the origin kept.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    pub fn of_basis(linear: Matrix<Rational, N>) -> Result<Self> {
        Self::new(linear, Vector::zero())
    }

    /// The identity (I, 0).
    pub fn identity() -> Self {
        Self {
            linear: Matrix::identity(),
            shift: Vector::zero(),
        }
    }

    /// P, the new basis vectors in the old basis as columns.
    #[must_use]
    pub const fn linear_part(&self) -> &Matrix<Rational, N> {
        &self.linear
    }

    /// p, the new origin in the old basis.
    #[must_use]
    pub const fn origin_shift(&self) -> &Vector<Rational, N> {
        &self.shift
    }

    /// The change back, (Q, q) = (P⁻¹, −P⁻¹p) (ITA 2016 eq. (1.5.1.6), p. 76).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry does not fit.
    pub fn inverse(&self) -> Result<Self> {
        let q = self.linear.inverse()?;
        let shift = -q.checked_apply(&self.shift)?;
        Ok(Self { linear: q, shift })
    }

    /// This change followed by `next`, given in the coordinates this one leads to:
    /// (P, p) then (P′, p′) is (P·P′, p + P·p′).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry does not fit.
    pub fn then(&self, next: &Self) -> Result<Self> {
        let linear = self.linear.checked_mul(&next.linear)?;
        let shift = self
            .shift
            .checked_add(&self.linear.checked_apply(&next.shift)?)?;
        // The product of two non-singular matrices is not singular.
        Ok(Self { linear, shift })
    }
}

impl<const N: usize> Default for CoordinateChange<N> {
    fn default() -> Self {
        Self::identity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    #[test]
    fn a_change_and_its_inverse_compose_to_the_identity() {
        // F → P with an origin shift (ITA 2016 Table 1.5.1.1, p. 77).
        let h = r(1, 2);
        let z = Rational::ZERO;
        let p = Matrix::new([[z, h, h], [h, z, h], [h, h, z]]);
        let change = CoordinateChange::new(p, Vector::new([r(1, 4), z, r(-1, 8)])).unwrap();
        let back = change.inverse().unwrap();
        assert_eq!(
            back.linear_part().map(Rational::numer),
            Matrix::new([[-1, 1, 1], [1, -1, 1], [1, 1, -1]])
        );
        assert_eq!(change.then(&back).unwrap(), CoordinateChange::identity());
        assert_eq!(back.then(&change).unwrap(), CoordinateChange::identity());
    }

    #[test]
    fn a_singular_basis_is_refused_and_a_negative_determinant_accepted() {
        let z = Rational::ZERO;
        let one = Rational::ONE;
        let singular = Matrix::new([[one, one], [one, one]]);
        assert!(matches!(
            CoordinateChange::of_basis(singular),
            Err(Error::Singular { .. })
        ));
        let swap = Matrix::new([[z, one], [one, z]]);
        assert!(CoordinateChange::of_basis(swap).is_ok());
    }
}

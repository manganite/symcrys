//! Exact changes of the coordinate system: a change of basis P and a shift of origin p.

use crate::error::{Error, Result};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Vector};

/// A change of the coordinate system (P, p), exact: the new basis is (a′, b′, c′) = (a, b, c)·P,
/// the columns of P being the new basis vectors in the old basis (ITA 2016 eq. (1.5.1.4), p. 76),
/// and p is the new origin in the old coordinate system (§ 1.5.1.3, p. 83).
///
/// P is not singular. Its determinant may be negative, a change from a right-handed to a
/// left-handed coordinate system or back; ITA prefers a positive one (§ 1.5.1.2, p. 76).
///
/// `N` is 1, 2 or 3; another dimension is refused when the program is built.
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
    /// [`Error::Singular`] where det P = 0, decided exactly for every P.
    pub fn new(linear: Matrix<Rational, N>, shift: Vector<Rational, N>) -> Result<Self> {
        if linear.is_singular() {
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
        assert_small::<N>();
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

    /// The change back, (Q, q) = (P⁻¹, −P⁻¹p) (ITA 2016 § 1.5.1.3, p. 83).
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
        // The product of two matrices that are not singular is not singular.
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

    #[test]
    fn changes_at_the_ends_of_the_range_are_exact_or_overflow() {
        let one = Rational::ONE;
        let z = Rational::ZERO;
        let big = Rational::integer(1 << 62).unwrap();
        let small = Rational::new(1, 1 << 62).unwrap();
        let diag = |x: Rational, y: Rational| Matrix::new([[x, z, z], [z, y, z], [z, z, one]]);
        // det P = 2¹²⁴ (or 2⁻¹²⁴) does not fit, but P is not singular and has an inverse.
        let p = CoordinateChange::of_basis(diag(big, big)).unwrap();
        assert_eq!(p.inverse().unwrap().linear_part(), &diag(small, small));
        assert!(CoordinateChange::of_basis(diag(small, small)).is_ok());
        // Singular, with large entries and with denominators whose common multiple exceeds 2⁶³.
        let large = Matrix::new([[big, big, z], [big, big, z], [z, z, one]]);
        assert!(matches!(
            CoordinateChange::of_basis(large),
            Err(Error::Singular { .. })
        ));
        let (d1, d2) = ((1_i64 << 61) - 1, (1_i64 << 61) - 3);
        let row = [r(1, d1), r(1, d2), z];
        let twice = [r(2, d1), r(2, d2), z];
        let proportional = Matrix::new([row, twice, [z, z, one]]);
        assert!(proportional.is_singular());
        assert!(matches!(
            CoordinateChange::of_basis(proportional),
            Err(Error::Singular { .. })
        ));
        // The shift of the inverse, −2⁶²·3, does not fit.
        let three = Rational::integer(3).unwrap();
        let c = CoordinateChange::new(diag(small, one), Vector::new([three, z, z])).unwrap();
        assert!(matches!(c.inverse(), Err(Error::Overflow { .. })));
        // The product 2⁴⁰ · 2⁴⁰ does not fit.
        let e = Rational::integer(1 << 40).unwrap();
        let x = CoordinateChange::of_basis(diag(e, one)).unwrap();
        assert!(matches!(x.then(&x), Err(Error::Overflow { .. })));
    }
}

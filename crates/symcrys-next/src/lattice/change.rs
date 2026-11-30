//! Exact changes of the coordinate system: a change of basis P and a shift of origin p.

use crate::error::{Error, Result};
use crate::math::fraction::{
    largest_denominator, simplest_rounding_to, simplest_within, written_fraction,
};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::{Operations, Tolerance};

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

    /// The change (P, p) given in floating point, read as fractions: an entry of P is the fraction
    /// it is written to rounding (within
    /// [`EXACT_FRACTION_EPSILON`](crate::tolerances::EXACT_FRACTION_EPSILON), 2/3 as 0.6666666667),
    /// else the simplest fraction within `tolerance` (0.3333333 is 1/3 at the default), which must
    /// have a denominator of at most tolerance^(−1/3) (46 at 10⁻⁵): P is a change between lattice
    /// bases, as in ITA, whose entries are fractions such as 1/2 and 1/3, and an entry such as
    /// cos 30° meets a fraction of a larger denominator by chance. A component of the origin shift
    /// is the fraction it is written to rounding, else the simplest fraction that rounds to the
    /// given number (0.0001 is 1/10000, 0.1234 is 617/5000), so that (P, p) is exact.
    ///
    /// Each decision is exact on the binary values of the numbers and the tolerance.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite; [`Error::InvalidInput`] for an entry
    /// of P without a fraction of a denominator at most tolerance^(−1/3) within the tolerance;
    /// [`Error::Overflow`] for a number whose fraction does not fit (an entry of 2⁶³ or more, a
    /// shift whose simplest fraction does not fit); [`Error::Singular`] where det P = 0.
    pub fn from_f64(
        linear: &Matrix<f64, N>,
        shift: &Vector<f64, N>,
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        let operation = "change of coordinates";
        let largest = largest_denominator(tolerance.value());
        let mut p = Matrix::<Rational, N>::zero();
        for i in 0..N {
            for j in 0..N {
                let x = linear[(i, j)];
                let fraction = if let Some(f) = written_fraction(x) {
                    f
                } else {
                    let f = simplest_within(x, tolerance.value(), operation)?;
                    if f.denom() > largest {
                        return Err(Error::InvalidInput {
                            operation,
                            reason: "an entry of P is no fraction with a denominator of at most \
                                     tolerance^(-1/3) within the tolerance: P is a change between \
                                     lattice bases (entries such as 1, 1/2, 1/3)",
                        });
                    }
                    f
                };
                p[(i, j)] = fraction;
            }
        }
        let mut origin = Vector::<Rational, N>::zero();
        for i in 0..N {
            let x = shift[i];
            origin[i] = match written_fraction(x) {
                Some(f) => f,
                None => simplest_rounding_to(x, operation)?,
            };
        }
        Self::new(p, origin)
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

/// The quantities in the new coordinate system (ITA 2016 § 1.5.2, pp. 83–84): exact for exact
/// input, and in floating point, P and Q rounded once to the nearest `f64`, for floating-point
/// input.
impl<const N: usize> CoordinateChange<N> {
    /// The coordinates x′ = Q(x − p) of a point x (ITA 2016 eq. (1.5.1.7), p. 83).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    pub fn point(&self, x: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        self.linear
            .inverse()?
            .checked_apply(&x.checked_sub(&self.shift)?)
    }

    /// [`point`](Self::point) in floating point.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::OutOfRange`] where a
    /// component exceeds the range of `f64` or a non-zero one underflows to zero; and as
    /// [`inverse`](Self::inverse).
    pub fn point_f64(&self, x: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        let q = self.linear.inverse()?.map(Rational::to_f64);
        q.checked_apply(&x.checked_sub(&self.shift.map(Rational::to_f64))?)
    }

    /// The coefficients `[uvw]′ = Q[uvw]` of a vector, such as a direction; the origin shift does
    /// not change them (ITA 2016 eq. (1.5.2.3), p. 83).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    pub fn direction(&self, u: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        self.linear.inverse()?.checked_apply(u)
    }

    /// [`direction`](Self::direction) in floating point.
    ///
    /// # Errors
    ///
    /// As [`point_f64`](Self::point_f64).
    pub fn direction_f64(&self, u: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        self.linear
            .inverse()?
            .map(Rational::to_f64)
            .checked_apply(u)
    }

    /// The Miller indices (hkl)′ = (hkl)P of a plane, or the coefficients of a vector of the
    /// reciprocal basis; the origin shift does not change them (ITA 2016 eq. (1.5.2.2), p. 83).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    pub fn plane(&self, h: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        self.linear.transpose().checked_apply(h)
    }

    /// [`plane`](Self::plane) in floating point.
    ///
    /// # Errors
    ///
    /// As [`point_f64`](Self::point_f64), without the inverse.
    pub fn plane_f64(&self, h: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        self.linear
            .transpose()
            .map(Rational::to_f64)
            .checked_apply(h)
    }

    /// The metric tensor G′ = `PᵀGP` (ITA 2016 eq. (1.5.2.4), p. 84).
    ///
    /// # Errors
    ///
    /// As [`plane_f64`](Self::plane_f64).
    pub fn metric(&self, g: &Matrix<f64, N>) -> Result<Matrix<f64, N>> {
        let p = self.linear.map(Rational::to_f64);
        p.transpose().checked_mul(g)?.checked_mul(&p)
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

    fn z() -> Rational {
        Rational::ZERO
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

    #[test]
    fn changes_read_from_floats_are_exact() {
        let tolerance = Tolerance::default();
        let f = |rows: [[f64; 3]; 3], shift: [f64; 3]| {
            CoordinateChange::from_f64(&Matrix::new(rows), &Vector::new(shift), tolerance)
        };
        let third = 1.0 / 3.0;
        // Fractions to rounding, the simplest fraction within the tolerance, the exact shift.
        let c = f(
            [
                [0.666_666_666_7, 0.0, 0.0],
                [0.333_333_3, 1.0, 0.0],
                [-2.0 * third, 0.0, 1.0],
            ],
            [0.123_4, 0.25, 1e12],
        )
        .unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(2, 3));
        assert_eq!(c.linear_part()[(1, 0)], r(1, 3));
        assert_eq!(c.linear_part()[(2, 0)], r(-2, 3));
        assert_eq!(c.origin_shift()[0], r(617, 5000));
        assert_eq!(
            c.origin_shift()[2],
            Rational::integer(1_000_000_000_000).unwrap()
        );
        // Integers of P of 10¹² and more are read exactly (#5).
        let big = f(
            [[1e12, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        )
        .unwrap();
        assert_eq!(
            big.linear_part()[(0, 0)],
            Rational::integer(1_000_000_000_000).unwrap()
        );
        let edge = 4_611_686_018_427_387_904.0;
        let big = f(
            [[edge, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        )
        .unwrap();
        assert_eq!(
            big.linear_part()[(0, 0)],
            Rational::integer(1 << 62).unwrap()
        );
        // An entry without a small fraction (cos 30°), a singular P, numbers that do not fit.
        let cos30 = 0.866_025_403_784_438_6;
        let refused = f(
            [[cos30, -0.5, 0.0], [0.5, cos30, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        assert!(matches!(refused, Err(Error::InvalidInput { .. })));
        let singular = f(
            [[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        assert!(matches!(singular, Err(Error::Singular { .. })));
        let huge = f(
            [[1e19, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        assert!(matches!(huge, Err(Error::Overflow { .. })));
        // 10⁻³⁰ is 0 written to rounding; 10⁻⁴ is no fraction written to rounding (1/10000 has a
        // denominator above 1000), and the simplest fraction that rounds to it is 1/10000.
        let unit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let tiny = f(unit, [1e-30, 0.0, 0.0]).unwrap();
        assert_eq!(tiny.origin_shift()[0], Rational::ZERO);
        let fine = f(unit, [1e-4, 0.0, 0.0]).unwrap();
        assert_eq!(fine.origin_shift()[0], r(1, 10_000));
        let nan = f(
            [[f64::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        assert!(matches!(nan, Err(Error::NotFinite { .. })));
        let inf = f(
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [f64::INFINITY, 0.0, 0.0],
        );
        assert!(matches!(inf, Err(Error::NotFinite { .. })));
        // A shift of 617/5000 with a P whose inverse has the denominator 257: q = −Qp exact.
        let odd = f(
            [[257.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.123_4, 0.0, 0.0],
        )
        .unwrap();
        assert_eq!(odd.inverse().unwrap().origin_shift()[0], r(-617, 1_285_000));
    }

    #[test]
    fn tolerances_below_the_internal_constants_read_the_numbers_as_they_are() {
        // At 10⁻³⁰⁰ an entry is its written fraction or its exact value, whatever its denominator.
        let tolerance = Tolerance::new(1e-300).unwrap();
        let rows = [[0.5, 0.0, 0.0], [0.0, 1.0 / 3.0, 0.0], [0.0, 0.0, 0.123_4]];
        let c = CoordinateChange::from_f64(&Matrix::new(rows), &Vector::zero(), tolerance).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(1, 2));
        assert_eq!(c.linear_part()[(1, 1)], r(1, 3));
        assert_eq!(
            c.linear_part()[(2, 2)],
            Rational::from_f64(0.123_4).unwrap()
        );
        // At the bound of the kind (just below 0.1) the denominators are at most 2, but for a
        // fraction written to rounding (0.34 is 17/50).
        let wide = Tolerance::new(0.099).unwrap();
        let rows = [[0.34, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let c = CoordinateChange::from_f64(&Matrix::new(rows), &Vector::zero(), wide).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(17, 50));
        let rows = [
            [0.340_012_345_6, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let refused = CoordinateChange::from_f64(&Matrix::new(rows), &Vector::zero(), wide);
        assert!(matches!(refused, Err(Error::InvalidInput { .. })));
        let rows = [
            [0.450_012_345_6, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let c = CoordinateChange::from_f64(&Matrix::new(rows), &Vector::zero(), wide).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(1, 2));
    }

    #[test]
    fn quantities_change_exactly_and_in_floating_point() {
        // P → C₁ of a hexagonal lattice with an origin shift (Table 1.5.1.1, row 22).
        let p = Matrix::new([[1, 1, 0], [0, 2, 0], [0, 0, 1]])
            .to_rational()
            .unwrap();
        let c = CoordinateChange::new(p, Vector::new([r(1, 2), z(), r(1, 4)])).unwrap();
        let x = Vector::new([r(1, 3), r(2, 3), r(1, 2)]);
        let x2 = c.point(&x).unwrap();
        // x = P x′ + p.
        assert_eq!(
            p.checked_apply(&x2)
                .unwrap()
                .checked_add(c.origin_shift())
                .unwrap(),
            x
        );
        assert_eq!(
            c.point_f64(&x.map(Rational::to_f64)).unwrap(),
            x2.map(Rational::to_f64)
        );
        let u = Vector::new([Rational::ONE, z(), z()]);
        assert_eq!(
            c.direction(&u).unwrap(),
            Vector::new([Rational::ONE, z(), z()])
        );
        let h = Vector::new([Rational::ONE, Rational::ONE, z()]);
        assert_eq!(
            c.plane(&h).unwrap(),
            Vector::new([Rational::ONE, Rational::integer(3).unwrap(), z()])
        );
        assert_eq!(
            c.plane_f64(&Vector::new([1.0, 1.0, 0.0])).unwrap(),
            Vector::new([1.0, 3.0, 0.0])
        );
        // The hexagonal metric (a = 1) becomes that of the orthohexagonal cell: a = 1, b = √3.
        let g = Matrix::new([[1.0, -0.5, 0.0], [-0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(
            c.metric(&g).unwrap(),
            Matrix::new([[1.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])
        );
        assert!(matches!(
            c.point_f64(&Vector::new([f64::NAN, 0.0, 0.0])),
            Err(Error::NotFinite { .. })
        ));
        assert!(matches!(
            c.direction_f64(&Vector::new([f64::MAX, -f64::MAX, 0.0])),
            Err(Error::OutOfRange { .. })
        ));
    }
}

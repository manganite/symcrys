//! Changes of the coordinate system: an exact change of basis P and an exact shift of origin p.

use crate::basis::{DirectVector, ReciprocalVector};
use crate::error::{Error, Result};
use crate::math::exact;
use crate::math::fraction::{WrittenFraction, lies_within, simplest_within, written_fraction};
use crate::math::matrix::assert_small;
use crate::math::matrix::real::ext_rows;
use crate::math::{Ext, Matrix, Rational, Real, Vector, ext};
use crate::tolerances::{FRACTION_BOUND, Operations, Tolerance, largest_denominator};

mod text;

const OPERATION: &str = "change of coordinates";

/// A change of the coordinate system (P, p): to the new basis (a′, b′, c′) = (a, b, c)·P, and to
/// the new origin at p in the old coordinates.
///
/// The columns of P are the new basis vectors in the old basis. The change gives the new
/// coordinates of points, directions, faces and metric tensors, and an operation is changed by its
/// method [`transformed`](crate::SymOp::transformed). P and p are exact fractions, since a change
/// leads from one description of a lattice to another. A shift computed from a structure, such as
/// √2 − 1, is no such fraction; it is subtracted from the points before the change. The determinant
/// of P is not zero; where it is negative, the handedness changes.
///
/// A change is written and read as the new basis vectors in the old ones, followed by the shift of
/// origin: `a-b,a+b,2c;0,0,1/2`. `N` is 1, 2 or 3; another dimension is refused when the program is
/// built.
// (P, p) as ITA 2016 defines it: the new basis eq. (1.5.1.4), p. 76, the new origin § 1.5.1.3,
// p. 83. ITA prefers a positive determinant (§ 1.5.1.2, p. 76); the crate takes either sign.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct CoordinateChange<const N: usize> {
    linear: Matrix<Rational, N>,
    inverse: Matrix<Rational, N>,
    shift: Vector<Rational, N>,
}

impl<const N: usize> CoordinateChange<N> {
    /// The change of the matrix P, `linear`, and the shift of origin p, `shift`.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] where det P = 0; [`Error::Overflow`] where an entry of P⁻¹ does not fit.
    pub fn new(linear: Matrix<Rational, N>, shift: Vector<Rational, N>) -> Result<Self> {
        crate::error::named("CoordinateChange::new", || {
            let inverse = linear.inverse().map_err(|e| match e {
                Error::Singular { .. } => Error::Singular {
                    operation: OPERATION,
                },
                other => other,
            })?;
            Ok(Self {
                linear,
                inverse,
                shift,
            })
        })
    }

    /// The change of basis (P, 0), which keeps the origin.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    pub fn from_linear(linear: Matrix<Rational, N>) -> Result<Self> {
        crate::error::named("CoordinateChange::from_linear", || {
            Self::new(linear, Vector::zero())
        })
    }

    /// The change of a matrix P and a shift of origin in floating point, read as fractions within
    /// the tolerance [`EPSILON`](crate::EPSILON), 10⁻⁵.
    ///
    /// Which number is read as which fraction is stated at [`read_with`](Self::read_with).
    ///
    /// # Errors
    ///
    /// As [`read_with`](Self::read_with).
    pub fn read(linear: Matrix<f64, N>, shift: Vector<f64, N>) -> Result<Self> {
        crate::error::named("CoordinateChange::read", || {
            Self::read_with(linear, shift, Tolerance::default())
        })
    }

    /// The change of a matrix P and a shift of origin in floating point, read as fractions, the
    /// entries of P within a tolerance.
    ///
    /// - An entry of P is the fraction it is written to rounding, within 10⁻⁹ and with a
    ///   denominator of at most 1000: 0.6666666667 is 2/3. Otherwise it is the simplest fraction
    ///   within `tolerance` with a denominator of at most tolerance^(−1/3), 46 at 10⁻⁵: 0.666667 is
    ///   2/3 as well. A number that is no such fraction, such as 0.8660254, the cosine of 30°, is
    ///   refused.
    /// - A component of the shift is the fraction it is written to rounding, 0.25 or 0.3333333333,
    ///   and any other number is refused.
    /// - A third or a sixth rounded to two or three decimals, such as 0.33 or 0.167, could be meant
    ///   as the decimal. In P it is the third or the sixth where that lies within `tolerance`,
    ///   0.333 at 10⁻³, and is refused otherwise; in the shift it is refused.
    ///
    /// The full rules: `docs/process/conventions.md`, "Fractions written to rounding" and "Changes
    /// of coordinates".
    ///
    /// # Errors
    ///
    /// [`Error::NotRational`] for an entry of P that is no such fraction;
    /// [`Error::NotWrittenFraction`] for such a component of the shift; [`Error::NotFinite`] for a
    /// number that is not finite; [`Error::Singular`] where det P = 0; [`Error::Overflow`] for an
    /// entry of P, of P⁻¹ or of the shift that does not fit.
    pub fn read_with(
        linear: Matrix<f64, N>,
        shift: Vector<f64, N>,
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        crate::error::named("CoordinateChange::read_with", || {
            let operation = OPERATION;
            let largest = largest_denominator(tolerance.value());
            let not_rational = |entry: f64| Error::NotRational {
                operation: OPERATION,
                entry,
                tolerance: tolerance.value(),
                largest_denominator: largest,
            };
            let mut p = Matrix::<Rational, N>::zero();
            for i in 0..N {
                for j in 0..N {
                    let x = linear[(i, j)];
                    p[(i, j)] = match written_fraction(x) {
                        WrittenFraction::Fraction(f) => f,
                        // The third or sixth or the decimal, which only the tolerance tells.
                        WrittenFraction::RoundedSixth { sixth, .. } => {
                            if !lies_within(sixth, x, tolerance.value()) {
                                return Err(not_rational(x));
                            }
                            sixth
                        }
                        WrittenFraction::Other => {
                            // A fraction that does not fit has a denominator above 2⁶², above
                            // every bound.
                            let f =
                                simplest_within(x, tolerance.value(), operation).map_err(|e| {
                                    match e {
                                        Error::Overflow { .. } if x.abs() < FRACTION_BOUND => {
                                            not_rational(x)
                                        }
                                        e => e,
                                    }
                                })?;
                            if f.denom() > largest {
                                return Err(not_rational(x));
                            }
                            f
                        }
                    };
                }
            }
            if !shift.is_finite() {
                return Err(Error::NotFinite { operation });
            }
            // P first, so that a singular P is named as such whatever the shift.
            let mut change = Self::new(p, Vector::zero())?;
            for i in 0..N {
                let value = shift[i];
                if value.abs() >= FRACTION_BOUND {
                    return Err(Error::Overflow { operation });
                }
                let WrittenFraction::Fraction(f) = written_fraction(value) else {
                    return Err(Error::NotWrittenFraction {
                        operation: OPERATION,
                        component: i,
                        value,
                    });
                };
                change.shift[i] = f;
            }
            Ok(change)
        })
    }

    /// The identity, which changes neither the basis nor the origin.
    pub fn identity() -> Self {
        assert_small::<N>();
        Self {
            linear: Matrix::identity(),
            inverse: Matrix::identity(),
            shift: Vector::zero(),
        }
    }

    /// The matrix P, whose columns are the new basis vectors in the old basis.
    #[must_use]
    pub const fn linear_part(&self) -> &Matrix<Rational, N> {
        &self.linear
    }

    /// The matrix P⁻¹, whose columns are the old basis vectors in the new basis.
    #[must_use]
    pub const fn inverse_linear_part(&self) -> &Matrix<Rational, N> {
        &self.inverse
    }

    /// The shift of origin p, the new origin in the old coordinates.
    #[must_use]
    pub const fn origin_shift(&self) -> &Vector<Rational, N> {
        &self.shift
    }

    /// The change back, (P⁻¹, −P⁻¹p).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component of the shift does not fit.
    pub fn inverse(&self) -> Result<Self> {
        crate::error::named("CoordinateChange::inverse", || {
            Ok(Self {
                linear: self.inverse,
                inverse: self.linear,
                shift: -self.inverse.checked_apply(&self.shift)?,
            })
        })
    }

    /// This change followed by `next`, which is given in the coordinates to which this one leads:
    /// (P, p) followed by (P′, p′) is (PP′, p + Pp′).
    ///
    /// Changes are composed from left to right, the first step first, whereas the product of two
    /// operations ([`SymOp::compose`](crate::SymOp::compose)) applies the right one first.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry does not fit.
    pub fn then(&self, next: &Self) -> Result<Self> {
        crate::error::named("CoordinateChange::then", || {
            let linear = self.linear.checked_mul(&next.linear)?;
            let inverse = next.inverse.checked_mul(&self.inverse)?;
            let shift = exact::affine_image(
                &self.linear,
                &next.shift,
                &self.shift,
                "change of coordinates",
            )?;
            // The product of two matrices that are not singular is not singular.
            Ok(Self {
                linear,
                inverse,
                shift,
            })
        })
    }
}

/// The quantities in the new coordinate system: exact for exact input, in floating point for
/// floating-point input.
// ITA 2016 § 1.5.2, pp. 83–84. For floating-point input the entries of P and Q are converted by
// `Rational::to_f64`, and every intermediate value has an exponent of 32 bits, so that a result
// within the range of `f64` is given even where a plain computation would overflow or underflow on
// the way.
impl<const N: usize> CoordinateChange<N> {
    /// The new coordinates of a point, x′ = P⁻¹(x − p): exact for fractions, in floating point for
    /// `f64`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an exact coordinate does not fit. For a point in floating point,
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::OutOfRange`] where a new
    /// coordinate exceeds the range of `f64`, or is not zero and would round to zero.
    pub fn point<T: Real>(&self, x: Vector<T, N>) -> Result<Vector<T, N>> {
        crate::error::named("CoordinateChange::point", || {
            // x′ = P⁻¹(x − p): ITA 2016 eq. (1.5.1.7), p. 83.
            T::image_of_difference(&self.inverse, x, &self.shift, OPERATION)
        })
    }

    /// The coefficients of a direction in the new basis, `[uvw]′ = P⁻¹[uvw]`, which a shift of
    /// origin does not change.
    ///
    /// The direction is a [`Uvw`](crate::Uvw) or a vector by its coefficients in the old basis
    /// ([`DirectVector`]); the result is exact for a `Uvw` and for fractions, and in floating point
    /// for `f64`. It is the same vector, with its length, so that its coefficients are in general
    /// fractions and not coprime: with a cell doubled along a, `[100]` becomes 1/2,0,0. The indices
    /// of the lattice direction are the coprime integers in this ratio.
    ///
    /// ```
    /// use symcrys::{CoordinateChange, Hkl, Matrix, Rational, Uvw, Vector};
    ///
    /// // The cell doubled along a, a′ = 2a: [100] is half of a′, (100) is (200) of the new cell.
    /// let (zero, one, two) = (Rational::ZERO, Rational::ONE, Rational::from(2));
    /// let doubled = CoordinateChange::from_linear(Matrix::new([
    ///     [two, zero, zero],
    ///     [zero, one, zero],
    ///     [zero, zero, one],
    /// ]))?;
    /// let half = Rational::new(1, 2)?;
    /// assert_eq!(doubled.direction(Uvw([1, 0, 0]))?, Vector::new([half, zero, zero]));
    /// assert_eq!(doubled.face(Hkl([1, 0, 0]))?, Vector::new([two, zero, zero]));
    /// assert_eq!(doubled.direction(Vector::new([1.0, 0.0, 0.0]))?, Vector::new([0.5, 0.0, 0.0]));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`point`](Self::point).
    pub fn direction<U: DirectVector<N>>(&self, uvw: U) -> Result<Vector<U::Number, N>> {
        crate::error::named("CoordinateChange::direction", || {
            // [uvw]′ = P⁻¹[uvw]: ITA 2016 eq. (1.5.2.3), p. 83.
            uvw.image(&self.inverse, OPERATION)
        })
    }

    /// The coefficients of a face in the new reciprocal basis, (hkl)′ = (hkl)P, which a shift of
    /// origin does not change.
    ///
    /// The face is an [`Hkl`](crate::Hkl) or a vector by its coefficients in the old reciprocal
    /// basis ([`ReciprocalVector`]); the result is exact for an `Hkl` and for fractions, and in
    /// floating point for `f64`. It is the same vector of reciprocal space, so that its
    /// coefficients are in general fractions and not coprime: with a cell doubled along a, (100)
    /// becomes 2,0,0. The Miller indices of the face are the coprime integers in this ratio. An
    /// example is that of [`direction`](Self::direction).
    ///
    /// # Errors
    ///
    /// As [`point`](Self::point).
    pub fn face<H: ReciprocalVector<N>>(&self, hkl: H) -> Result<Vector<H::Number, N>> {
        crate::error::named("CoordinateChange::face", || {
            // (hkl)′ = (hkl)P: ITA 2016 eq. (1.5.2.2), p. 83.
            hkl.image(&self.linear.transpose(), OPERATION)
        })
    }

    /// The metric tensor in the new basis, G′ = `PᵀGP`, of the metric tensor `g` in the old one.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for an entry that is not finite; [`Error::OutOfRange`] where an entry
    /// of G′ exceeds the range of `f64`, or is not zero and would round to zero.
    pub fn metric(&self, g: &Matrix<f64, N>) -> Result<Matrix<f64, N>> {
        crate::error::named("CoordinateChange::metric", || {
            // G′ = PᵀGP: ITA 2016 eq. (1.5.2.4), p. 84.
            let operation = OPERATION;
            let mut ge = [[Ext::ZERO; N]; N];
            for (row, g_row) in ge.iter_mut().zip(g.rows()) {
                *row = ext(g_row, operation)?;
            }
            let p = ext_rows(&self.linear);
            let symmetric =
                (0..N).all(|i| (0..i).all(|j| g[(i, j)].to_bits() == g[(j, i)].to_bits()));
            let mut out = [[0.0; N]; N];
            for i in 0..N {
                for j in 0..N {
                    if symmetric && j < i {
                        out[i][j] = out[j][i];
                        continue;
                    }
                    let mut sum = Ext::ZERO;
                    for k in 0..N {
                        let inner = (0..N).fold(Ext::ZERO, |s, l| s.add(ge[k][l].mul(p[l][j])));
                        sum = sum.add(p[k][i].mul(inner));
                    }
                    out[i][j] = sum.to_f64(operation)?;
                }
            }
            Ok(Matrix::new(out))
        })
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
    use crate::basis::{Hkl, Uvw};

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    fn z() -> Rational {
        Rational::ZERO
    }

    #[test]
    fn values_on_the_way_beyond_i64_are_exact() {
        let big = r(1 << 62, 1);
        // P = diag(2, 1), p = (−2⁶², 0): x′ = Q(x − p) of x = (2⁶², 0) is (2⁶², 0), though
        // x − p = (2⁶³, 0).
        let p = Matrix::new([[r(2, 1), z()], [z(), r(1, 1)]]);
        let change = CoordinateChange::new(p, Vector::new([-big, z()])).unwrap();
        assert_eq!(
            change.point(Vector::new([big, z()])),
            Ok(Vector::new([big, z()]))
        );
        // Followed by (I, (2⁶², 0)): p + P·p′ = (2⁶², 0), though P·p′ = (2⁶³, 0).
        let next = CoordinateChange::new(
            Matrix::new([[r(1, 1), z()], [z(), r(1, 1)]]),
            Vector::new([big, z()]),
        )
        .unwrap();
        let both = change.then(&next).unwrap();
        assert_eq!(both.origin_shift(), &Vector::new([big, z()]));
    }

    #[test]
    fn a_change_and_its_inverse_compose_to_the_identity() {
        // F → P (ITA 2016 Table 1.5.1.1, row 8, p. 77), with an origin shift: the change back has
        // the printed Q.
        let (p, q) = crate::tests::table_1_5_1_1(8);
        let z = Rational::ZERO;
        let change = CoordinateChange::new(p, Vector::new([r(1, 4), z, r(-1, 8)])).unwrap();
        let back = change.inverse().unwrap();
        assert_eq!(back.linear_part(), &q);
        assert_eq!(change.then(&back).unwrap(), CoordinateChange::identity());
        assert_eq!(back.then(&change).unwrap(), CoordinateChange::identity());
    }

    #[test]
    fn a_singular_basis_is_refused_and_a_negative_determinant_accepted() {
        let z = Rational::ZERO;
        let one = Rational::ONE;
        let singular = Matrix::new([[one, one], [one, one]]);
        assert!(matches!(
            CoordinateChange::from_linear(singular),
            Err(Error::Singular { .. })
        ));
        let swap = Matrix::new([[z, one], [one, z]]);
        assert!(CoordinateChange::from_linear(swap).is_ok());
    }

    #[test]
    fn changes_at_the_ends_of_the_range_are_exact_or_overflow() {
        let one = Rational::ONE;
        let z = Rational::ZERO;
        let big = Rational::try_from(1_i64 << 62).unwrap();
        let small = Rational::new(1, 1 << 62).unwrap();
        let diag = |x: Rational, y: Rational| Matrix::new([[x, z, z], [z, y, z], [z, z, one]]);
        // det P = 2¹²⁴ (or 2⁻¹²⁴) does not fit, but P is not singular and has an inverse.
        let p = CoordinateChange::from_linear(diag(big, big)).unwrap();
        assert_eq!(p.inverse().unwrap().linear_part(), &diag(small, small));
        assert!(CoordinateChange::from_linear(diag(small, small)).is_ok());
        // Singular, with large entries and with denominators whose common multiple exceeds 2⁶³.
        let large = Matrix::new([[big, big, z], [big, big, z], [z, z, one]]);
        assert!(matches!(
            CoordinateChange::from_linear(large),
            Err(Error::Singular { .. })
        ));
        let (d1, d2) = ((1_i64 << 61) - 1, (1_i64 << 61) - 3);
        let row = [r(1, d1), r(1, d2), z];
        let twice = [r(2, d1), r(2, d2), z];
        let proportional = Matrix::new([row, twice, [z, z, one]]);
        assert!(proportional.is_singular());
        assert!(matches!(
            CoordinateChange::from_linear(proportional),
            Err(Error::Singular { .. })
        ));
        // The shift of the inverse, −2⁶²·3, does not fit.
        let three = Rational::from(3);
        let c = CoordinateChange::new(diag(small, one), Vector::new([three, z, z])).unwrap();
        assert!(matches!(c.inverse(), Err(Error::Overflow { .. })));
        // The product 2⁴⁰ · 2⁴⁰ does not fit.
        let e = Rational::try_from(1_i64 << 40).unwrap();
        let x = CoordinateChange::from_linear(diag(e, one)).unwrap();
        assert!(matches!(x.then(&x), Err(Error::Overflow { .. })));
    }

    #[test]
    fn an_entry_at_an_end_of_its_interval_is_decided_on_the_binary_values() {
        // Ends of the interval computed in floating point would refuse 0.4877 at 0.0123 and read
        // 0.7363 at 0.0137 as 3/4.
        let f = |entry: f64, tolerance: f64| {
            CoordinateChange::read_with(
                Matrix::new([[entry, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
                Vector::new([0.0; 3]),
                Tolerance::new(tolerance).unwrap(),
            )
        };
        assert_eq!(f(0.4877, 0.0123).unwrap().linear_part()[(0, 0)], r(1, 2));
        assert!(matches!(f(0.7363, 0.0137), Err(Error::NotRational { .. })));
    }

    #[test]
    fn a_change_read_without_a_tolerance_is_read_within_epsilon() {
        let third = 0.333_333_3;
        let rows = Matrix::new([[1.0, third, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let shift = Vector::new([0.5, 0.0, 0.25]);
        let read = CoordinateChange::read(rows, shift).unwrap();
        assert_eq!(
            Ok(read),
            CoordinateChange::read_with(rows, shift, Tolerance::default())
        );
        assert_eq!(read.linear_part()[(0, 1)], r(1, 3));
        // Below the default tolerance 0.3333333 is no fraction of a small denominator.
        let tight = Tolerance::new(1e-9).unwrap();
        assert!(matches!(
            CoordinateChange::read_with(rows, shift, tight),
            Err(Error::NotRational { .. })
        ));
    }

    #[test]
    fn changes_read_from_floats_are_exact() {
        let tolerance = Tolerance::default();
        let f = |rows: [[f64; 3]; 3], shift: [f64; 3]| {
            CoordinateChange::read_with(Matrix::new(rows), Vector::new(shift), tolerance)
        };
        let third = 1.0 / 3.0;
        // Fractions to rounding and the simplest fraction within the tolerance; a shift that is no
        // fraction is kept in floating point.
        let c = f(
            [
                [0.666_666_666_7, 0.0, 0.0],
                [0.333_333_3, 1.0, 0.0],
                [-2.0 * third, 0.0, 1.0],
            ],
            [0.75, 0.25, 1e12],
        )
        .unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(2, 3));
        assert_eq!(c.linear_part()[(1, 0)], r(1, 3));
        assert_eq!(c.linear_part()[(2, 0)], r(-2, 3));
        assert_eq!(
            c.origin_shift(),
            &Vector::new([
                r(3, 4),
                r(1, 4),
                Rational::try_from(1_000_000_000_000_i64).unwrap()
            ])
        );
        // Integers of P of 10¹² and more are read exactly (#5).
        let big = f(
            [[1e12, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        )
        .unwrap();
        assert_eq!(
            big.linear_part()[(0, 0)],
            Rational::try_from(1_000_000_000_000_i64).unwrap()
        );
        let edge = 4_611_686_018_427_387_904.0;
        let big = f(
            [[edge, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        )
        .unwrap();
        assert_eq!(
            big.linear_part()[(0, 0)],
            Rational::try_from(1_i64 << 62).unwrap()
        );
        // An entry without a small fraction (cos 30°), a singular P, numbers that do not fit.
        let cos30 = 0.866_025_403_784_438_6;
        let refused = f(
            [[cos30, -0.5, 0.0], [0.5, cos30, 0.0], [0.0, 0.0, 1.0]],
            [0.0; 3],
        );
        let Err(Error::NotRational {
            entry,
            largest_denominator,
            ..
        }) = refused
        else {
            panic!("{refused:?}")
        };
        assert_eq!(
            (entry.to_bits(), largest_denominator),
            (cos30.to_bits(), 46)
        );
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
        // 10⁻³⁰ is 0 written to rounding, and 1/3, 0.25 are fractions: an exact shift; 10⁻⁴ is no
        // fraction written to rounding (1/10000 has a denominator above 1000).
        let unit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let exact = f(unit, [1e-30, third, 0.25]).unwrap();
        assert_eq!(
            exact.origin_shift(),
            &Vector::new([Rational::ZERO, r(1, 3), r(1, 4)])
        );
        assert!(matches!(
            f(unit, [1e-4, 0.0, 0.0]),
            Err(Error::NotWrittenFraction { .. })
        ));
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
        // A shift that is no fraction written to rounding is refused.
        assert!(matches!(
            f(unit, [0.123_4, 0.0, 0.0]),
            Err(Error::NotWrittenFraction { .. })
        ));
    }

    #[test]
    fn tolerances_below_the_internal_constants_read_the_numbers_as_they_are() {
        // At 10⁻³⁰⁰ an entry is its written fraction or its exact value, whatever its denominator.
        let tolerance = Tolerance::new(1e-300).unwrap();
        let rows = [[0.5, 0.0, 0.0], [0.0, 1.0 / 3.0, 0.0], [0.0, 0.0, 0.123_4]];
        let c = CoordinateChange::read_with(Matrix::new(rows), Vector::zero(), tolerance).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(1, 2));
        assert_eq!(c.linear_part()[(1, 1)], r(1, 3));
        assert_eq!(
            c.linear_part()[(2, 2)],
            Rational::from_f64(0.123_4).unwrap()
        );
        // At a tolerance just below 0.1 the denominators are at most 2, but for a fraction written
        // to rounding (0.34 is 17/50).
        let wide = Tolerance::new(0.099).unwrap();
        let rows = [[0.34, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let c = CoordinateChange::read_with(Matrix::new(rows), Vector::zero(), wide).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(17, 50));
        let rows = [
            [0.340_012_345_6, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let refused = CoordinateChange::read_with(Matrix::new(rows), Vector::zero(), wide);
        let Err(Error::NotRational { entry, .. }) = refused else {
            panic!("{refused:?}")
        };
        assert_eq!(entry.to_bits(), rows[0][0].to_bits());
        let rows = [
            [0.450_012_345_6, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let c = CoordinateChange::read_with(Matrix::new(rows), Vector::zero(), wide).unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(1, 2));
    }

    #[test]
    fn a_rounded_third_or_sixth_is_that_within_the_tolerance_and_never_the_decimal() {
        let read = |entry: f64, tolerance: f64| {
            CoordinateChange::read_with(
                Matrix::new([[entry]]),
                Vector::zero(),
                Tolerance::new(tolerance).unwrap(),
            )
            .map(|c| c.linear_part()[(0, 0)])
        };
        for (entry, sixth) in [
            (0.33, r(1, 3)),
            (0.67, r(2, 3)),
            (0.17, r(1, 6)),
            (0.83, r(5, 6)),
            (0.333, r(1, 3)),
            (0.667, r(2, 3)),
            (0.167, r(1, 6)),
            (0.833, r(5, 6)),
            (-0.667, r(-2, 3)),
            (1.333, r(4, 3)),
        ] {
            // The distance d of the third or sixth lies between two neighbouring doubles: it is
            // read at the upper one and refused at the lower one.
            let exact = Rational::from_f64(entry)
                .unwrap()
                .checked_sub(sixth)
                .unwrap();
            let nearest = exact.to_f64().abs();
            let (below, above) = if Rational::from_f64(nearest).is_ok_and(|n| n > exact.abs()) {
                (nearest.next_down(), nearest)
            } else {
                (nearest, nearest.next_up())
            };
            assert_eq!(read(entry, above), Ok(sixth), "{entry} at {above:e}");
            // At every larger tolerance it is the same: on both sides of 6⁻³ and of 3⁻³, where the
            // largest denominator of another entry falls below 6 and 3, and at 0.2, within which
            // 0 or 1 is the simplest fraction of 0.17 and of 0.83.
            for tolerance in [0.0046, 0.0047, 0.005, 0.01, 0.037, 0.0371, 0.1, 0.2] {
                assert_eq!(read(entry, tolerance), Ok(sixth), "{entry} at {tolerance}");
            }
            // Refused below the distance, at every tolerance, that at which 333/1000 is the
            // simplest fraction and that at which the binary value is one among them.
            for tolerance in [below, 1e-5, 1e-9, 1e-12, 1e-17, 1e-300] {
                assert!(
                    matches!(
                        read(entry, tolerance),
                        Err(Error::NotRational { entry: e, .. }) if e.to_bits() == entry.to_bits()
                    ),
                    "{entry} at {tolerance}"
                );
            }
            // As a shift there is no tolerance: refused.
            assert!(matches!(
                CoordinateChange::read(Matrix::new([[1.0]]), Vector::new([entry])),
                Err(Error::NotWrittenFraction { component: 0, .. })
            ));
        }
        // Every other decimal of up to three places is itself.
        for (entry, fraction) in [
            (0.3, r(3, 10)),
            (0.7, r(7, 10)),
            (0.34, r(17, 50)),
            (0.334, r(167, 500)),
            (0.666, r(333, 500)),
            (0.083, r(83, 1000)),
        ] {
            assert_eq!(read(entry, 1e-5), Ok(fraction), "{entry}");
            let shifted = CoordinateChange::read(Matrix::new([[1.0]]), Vector::new([entry]));
            assert_eq!(shifted.unwrap().origin_shift()[0], fraction, "{entry}");
        }
    }

    #[test]
    fn quantities_change_exactly_and_in_floating_point() {
        // P → C₁ of a hexagonal lattice (ITA 2016 Table 1.5.1.1, row 22, p. 78) with an origin
        // shift.
        let (p, q) = crate::tests::table_1_5_1_1(22);
        let c = CoordinateChange::new(p, Vector::new([r(1, 2), z(), r(1, 4)])).unwrap();
        let x = Vector::new([r(1, 3), r(2, 3), r(1, 2)]);
        let x2 = c.point(x).unwrap();
        // x = P x′ + p.
        assert_eq!(
            p.checked_apply(&x2)
                .unwrap()
                .checked_add(c.origin_shift())
                .unwrap(),
            x
        );
        assert_eq!(
            c.point(x.map(Rational::to_f64)).unwrap(),
            x2.map(Rational::to_f64)
        );
        let u = Vector::new([Rational::ONE, z(), z()]);
        assert_eq!(
            c.direction(u).unwrap(),
            Vector::new([Rational::ONE, z(), z()])
        );
        let h = Vector::new([Rational::ONE, Rational::ONE, z()]);
        assert_eq!(
            c.face(h).unwrap(),
            Vector::new([Rational::ONE, Rational::from(3), z()])
        );
        assert_eq!(
            c.face(Vector::new([1.0, 1.0, 0.0])).unwrap(),
            Vector::new([1.0, 3.0, 0.0])
        );
        // Indices give the exact vectors of their integers, the columns of the printed Q: Q[010] =
        // [−1/2, 1/2, 0], since b = (−a′ + b′)/2, a lattice vector whose coefficients in the
        // centred cell are fractions; (110)P = (130).
        let column = |j: usize| Vector::new(std::array::from_fn(|i| q.rows()[i][j]));
        assert_eq!(c.direction(Uvw([1, 0, 0])), Ok(column(0)));
        assert_eq!(c.direction(Uvw([0, 1, 0])), Ok(column(1)));
        assert_eq!(c.face(Hkl([1, 1, 0])), c.face(h));
        // The hexagonal metric (a = 1) becomes that of the orthohexagonal cell: a = 1, b = √3.
        let g = Matrix::new([[1.0, -0.5, 0.0], [-0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(
            c.metric(&g).unwrap(),
            Matrix::new([[1.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]])
        );
        assert!(matches!(
            c.point(Vector::new([f64::NAN, 0.0, 0.0])),
            Err(Error::NotFinite { .. })
        ));
        assert!(matches!(
            c.direction(Vector::new([f64::MAX, -f64::MAX, 0.0])),
            Err(Error::OutOfRange { .. })
        ));
    }

    #[test]
    fn a_computed_shift_is_refused_and_subtracted_from_the_points_by_the_caller() {
        // F → P with the computed shift (√2 − 1, 0, 0): no change of coordinates.
        let unit = Matrix::new([[0.0, 0.5, 0.5], [0.5, 0.0, 0.5], [0.5, 0.5, 0.0]]);
        let computed = 2.0_f64.sqrt() - 1.0;
        let refused = CoordinateChange::read_with(
            unit,
            Vector::new([computed, 0.0, 0.0]),
            Tolerance::default(),
        );
        let Err(Error::NotWrittenFraction {
            component: 0,
            value,
            ..
        }) = refused
        else {
            panic!("{refused:?}")
        };
        assert_eq!(value.to_bits(), computed.to_bits());
        // The caller subtracts the shift from the point and applies the change of basis: the new
        // origin x = s goes to 0, and x = s + (1/2, 1/2, 0) = s + a′ to (1, 0, 0).
        let c = CoordinateChange::read_with(unit, Vector::zero(), Tolerance::default()).unwrap();
        let s = [computed, 0.0, 0.0];
        let shifted = |x: [f64; 3]| Vector::new(std::array::from_fn(|i| x[i] - s[i]));
        assert_eq!(c.point(shifted(s)).unwrap(), Vector::zero());
        let a = c.point(shifted([computed, 0.5, 0.5])).unwrap();
        assert_eq!(a, Vector::new([1.0, 0.0, 0.0]));
        // A shift of 2⁶³ or more does not fit; with a singular P the singular P is named.
        assert!(matches!(
            CoordinateChange::read_with(unit, Vector::new([1e19, 0.0, 0.0]), Tolerance::default()),
            Err(Error::Overflow { .. })
        ));
        let flat = Matrix::new([[1.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert!(matches!(
            CoordinateChange::read_with(
                flat,
                Vector::new([computed, 0.0, 0.0]),
                Tolerance::default()
            ),
            Err(Error::Singular { .. })
        ));
    }

    #[test]
    fn floating_point_quantities_are_right_where_a_plain_computation_leaves_the_range() {
        let one = Rational::ONE;
        let (big, small) = (
            Rational::try_from(1_i64 << 62).unwrap(),
            Rational::new(1, 1 << 62).unwrap(),
        );
        let diag =
            |x: Rational, y: Rational| Matrix::new([[x, z(), z()], [z(), y, z()], [z(), z(), one]]);
        // G′₀₁ = 2⁻⁶² · 10⁻³⁰⁰ · 2⁶² underflows on the way, 2⁶² · 10³⁰⁰ · 2⁻⁶² overflows.
        let c = CoordinateChange::from_linear(diag(small, big)).unwrap();
        let g = Matrix::new([[1.0, 1e-300, 0.0], [1e-300, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = c.metric(&g).unwrap();
        assert_eq!((m[(0, 1)], m[(1, 0)]), (1e-300, 1e-300));
        let c = CoordinateChange::from_linear(diag(big, small)).unwrap();
        let g = Matrix::new([[1.0, 1e300, 0.0], [1e300, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = c.metric(&g).unwrap();
        assert_eq!((m[(0, 1)], m[(1, 0)]), (1e300, 1e300));
        assert!(matches!(
            c.metric(&Matrix::new([
                [f64::MAX, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0]
            ])),
            Err(Error::OutOfRange { .. })
        ));
        // Q(x − p) with the row (2, −1) of Q: 2·MAX − MAX leaves the range on the way only.
        let h = r(1, 2);
        let wide = Matrix::new([[h, h, z()], [z(), one, z()], [z(), z(), one]]);
        let c = CoordinateChange::from_linear(wide).unwrap();
        assert_eq!(c.inverse_linear_part().rows()[0], [r(2, 1), r(-1, 1), z()]);
        assert_eq!(
            c.point(Vector::new([f64::MAX, f64::MAX, 0.0])).unwrap()[0],
            f64::MAX
        );
        // Planes: (hkl)P with h = 10³⁰⁰ and P₀₀ = 2⁻⁶², then 2⁶² · 2⁻⁶².
        let c = CoordinateChange::from_linear(diag(small, one)).unwrap();
        assert_eq!(
            c.face(Vector::new([1e-300, 0.0, 0.0])).unwrap()[0],
            1e-300 * (1.0 / 4_611_686_018_427_387_904.0)
        );
        assert!(matches!(
            c.face(Vector::new([5e-324, 0.0, 0.0])),
            Err(Error::OutOfRange { .. })
        ));
        // The hR metric of thirds: G′ symmetric bit for bit.
        let t = |n: i64| Rational::new(n, 3).unwrap();
        let hr = Matrix::new([
            [t(2), t(-1), t(-1)],
            [t(1), t(1), t(-2)],
            [t(1), t(1), t(1)],
        ]);
        let g = Matrix::new([[1.0, -0.5, 0.0], [-0.5, 1.0, 0.0], [0.0, 0.0, 7.3]]);
        let m = CoordinateChange::from_linear(hr)
            .unwrap()
            .metric(&g)
            .unwrap();
        assert_eq!(m, m.transpose());
    }

    #[test]
    fn shifts_read_from_floats_are_exact_and_their_inverses_decided_on_use() {
        let tolerance = Tolerance::default();
        // An integer shift whose inverse shift −Qp = −1.2·10¹⁹ does not fit: the change is read,
        // its inverse is an overflow.
        let half = Matrix::new([[0.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let c =
            CoordinateChange::read_with(half, Vector::new([6e18, 0.0, 0.0]), tolerance).unwrap();
        assert_eq!(
            c.origin_shift(),
            &Vector::new([
                Rational::try_from(6_000_000_000_000_000_000_i64).unwrap(),
                z(),
                z()
            ])
        );
        assert!(matches!(c.inverse(), Err(Error::Overflow { .. })));
        // An entry whose fraction within a tolerance far below the internal constants does not
        // fit is no fraction of an admissible denominator.
        let tiny = Matrix::new([[1e-5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let refused =
            CoordinateChange::read_with(tiny, Vector::zero(), Tolerance::new(1e-300).unwrap());
        let Err(Error::NotRational { entry, .. }) = refused else {
            panic!("{refused:?}")
        };
        assert_eq!(entry.to_bits(), 1e-5_f64.to_bits());
    }

    #[test]
    fn changes_compose_with_their_shifts() {
        // (P, p) then (I, p′) is (P, p + P·p′).
        let h = r(1, 2);
        let f_to_p = Matrix::new([[z(), h, h], [h, z(), h], [h, h, z()]]);
        let first = CoordinateChange::new(f_to_p, Vector::new([r(1, 4), z(), z()])).unwrap();
        let second =
            CoordinateChange::new(Matrix::identity(), Vector::new([r(1, 2), z(), z()])).unwrap();
        let both = first.then(&second).unwrap();
        assert_eq!(both.linear_part(), &f_to_p);
        assert_eq!(
            both.origin_shift(),
            &Vector::new([r(1, 4), r(1, 4), r(1, 4)])
        );
        let round = both.then(&both.inverse().unwrap()).unwrap();
        assert_eq!(round, CoordinateChange::identity());
        // A metric that is not symmetric is changed entry by entry.
        let g = Matrix::new([[1.0, 2.0, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = first.metric(&g).unwrap();
        let pf = f_to_p.map(Rational::to_f64);
        let plain = pf
            .transpose()
            .checked_mul(&g.checked_mul(&pf).unwrap())
            .unwrap();
        assert_eq!(m, plain);
        assert_ne!(m, m.transpose());
    }

    #[test]
    fn a_change_of_one_dimension_changes_every_quantity() {
        // P = 2 (the doubled cell a′ = 2a), p = 1/4: x′ = (x − 1/4)/2, [u]′ = u/2, (h)′ = 2h,
        // G′ = 4G.
        let c = CoordinateChange::new(Matrix::new([[r(2, 1)]]), Vector::new([r(1, 4)])).unwrap();
        assert_eq!(c.point(Vector::new([r(3, 4)])), Ok(Vector::new([r(1, 4)])));
        assert_eq!(
            c.direction(Vector::new([r(1, 1)])),
            Ok(Vector::new([r(1, 2)]))
        );
        assert_eq!(c.face(Vector::new([r(1, 1)])), Ok(Vector::new([r(2, 1)])));
        assert_eq!(c.direction(Uvw([1])), Ok(Vector::new([r(1, 2)])));
        assert_eq!(c.face(Hkl([1])), Ok(Vector::new([r(2, 1)])));
        // An index i64::MIN, which no rational holds, is carried where its image fits.
        assert_eq!(
            c.direction(Uvw([i64::MIN])),
            Ok(Vector::new([r(-(1 << 62), 1)]))
        );
        assert_eq!(
            c.face(Hkl([i64::MIN])),
            Err(Error::Overflow {
                operation: "CoordinateChange::face"
            })
        );
        assert_eq!(c.point(Vector::new([0.75])), Ok(Vector::new([0.25])));
        assert_eq!(c.direction(Vector::new([1.0])), Ok(Vector::new([0.5])));
        assert_eq!(c.face(Vector::new([1.0])), Ok(Vector::new([2.0])));
        assert_eq!(c.metric(&Matrix::new([[1.5]])), Ok(Matrix::new([[6.0]])));
        // The inverse (1/2, −1/8) and the composition with it, the identity.
        let back = c.inverse().unwrap();
        assert_eq!(back.linear_part(), &Matrix::new([[r(1, 2)]]));
        assert_eq!(back.origin_shift(), &Vector::new([r(-1, 8)]));
        assert_eq!(c.then(&back).unwrap(), CoordinateChange::identity());
        // Read from floating point: 0.5 and 0.3333333333 are fractions; √2 − 1 is refused.
        let read = CoordinateChange::read_with(
            Matrix::new([[0.5]]),
            Vector::new([0.333_333_333_3]),
            Tolerance::default(),
        )
        .unwrap();
        assert_eq!(read.linear_part(), &Matrix::new([[r(1, 2)]]));
        assert_eq!(read.origin_shift(), &Vector::new([r(1, 3)]));
        assert!(matches!(
            CoordinateChange::read_with(
                Matrix::new([[1.0]]),
                Vector::new([2.0_f64.sqrt() - 1.0]),
                Tolerance::default(),
            ),
            Err(Error::NotWrittenFraction { component: 0, .. })
        ));
    }
}

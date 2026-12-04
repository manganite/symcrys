//! Changes of the coordinate system: an exact change of basis P and a shift of origin p, exact or
//! in floating point.

use crate::error::{Error, Result};
use crate::math::exact;
use crate::math::fraction::{largest_denominator, simplest_within, written_fraction};
use crate::math::matrix::assert_small;
use crate::math::{Ext, Matrix, Rational, Vector, dot_ext, ext};
use crate::tolerances::{FRACTION_BOUND, Operations, Tolerance};

/// The shift of origin p of a change of coordinates: exact, or in floating point (a shift computed
/// from a structure, such as √2 − 1). Equality is that of the variant and its numbers: a shift of
/// 1/4 in floating point is not equal to the exact 1/4.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum OriginShift<const N: usize> {
    /// Exact.
    Exact(Vector<Rational, N>),
    /// In floating point; finite in every [`CoordinateChange`].
    Float(Vector<f64, N>),
}

impl<const N: usize> OriginShift<N> {
    /// The exact shift, `None` for one in floating point.
    #[must_use]
    pub const fn exact(&self) -> Option<&Vector<Rational, N>> {
        match self {
            Self::Exact(p) => Some(p),
            Self::Float(_) => None,
        }
    }

    /// The shift in floating point, an exact one converted per component by
    /// [`Rational::to_f64`].
    #[must_use]
    pub fn to_f64(&self) -> Vector<f64, N> {
        match self {
            Self::Exact(p) => p.map(Rational::to_f64),
            Self::Float(p) => *p,
        }
    }
}

/// A change of the coordinate system (P, p): the new basis is (a′, b′, c′) = (a, b, c)·P, the
/// columns of P being the new basis vectors in the old basis (ITA 2016 eq. (1.5.1.4), p. 76), and
/// p is the new origin in the old coordinate system (§ 1.5.1.3, p. 83). P and its inverse Q are
/// exact; p is exact or in floating point ([`OriginShift`]).
///
/// P is not singular. Its determinant may be negative, a change from a right-handed to a
/// left-handed coordinate system or back; ITA prefers a positive one (§ 1.5.1.2, p. 76).
///
/// `N` is 1, 2 or 3; another dimension is refused when the program is built.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct CoordinateChange<const N: usize> {
    linear: Matrix<Rational, N>,
    inverse: Matrix<Rational, N>,
    shift: OriginShift<N>,
}

/// The entries of a rational matrix as extended floating-point numbers, each converted by
/// [`Rational::to_f64`].
fn ext_rows<const N: usize>(m: &Matrix<Rational, N>) -> [[Ext; N]; N] {
    m.rows().map(|row| row.map(|x| Ext::new(x.to_f64())))
}

impl<const N: usize> CoordinateChange<N> {
    fn with_shift(linear: Matrix<Rational, N>, shift: OriginShift<N>) -> Result<Self> {
        let inverse = linear.inverse().map_err(|e| match e {
            Error::Singular { .. } => Error::Singular {
                operation: "change of coordinates",
            },
            other => other,
        })?;
        Ok(Self {
            linear,
            inverse,
            shift,
        })
    }

    /// The change (P, p), exact.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] where det P = 0, decided exactly for every P; [`Error::Overflow`] where
    /// an entry of Q = P⁻¹ does not fit.
    pub fn new(linear: Matrix<Rational, N>, shift: Vector<Rational, N>) -> Result<Self> {
        Self::with_shift(linear, OriginShift::Exact(shift))
    }

    /// The change (P, p) with p in floating point.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a component of p that is not finite; as [`new`](Self::new).
    pub fn with_float_shift(linear: Matrix<Rational, N>, shift: Vector<f64, N>) -> Result<Self> {
        if !shift.is_finite() {
            return Err(Error::NotFinite {
                operation: "change of coordinates",
            });
        }
        Self::with_shift(linear, OriginShift::Float(shift))
    }

    /// The change of basis (P, 0), the origin kept.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    pub fn of_basis(linear: Matrix<Rational, N>) -> Result<Self> {
        Self::new(linear, Vector::zero())
    }

    /// The change (P, p) given in floating point. An entry of P is the fraction it is written to
    /// rounding (within [`EXACT_FRACTION_EPSILON`](crate::tolerances::EXACT_FRACTION_EPSILON),
    /// 2/3 as 0.6666666667), else the simplest fraction within `tolerance` (0.3333333 is 1/3 at
    /// the default), which must have a denominator of at most tolerance^(−1/3) (46 at 10⁻⁵): P is
    /// a change between lattice bases, as in ITA, whose entries are fractions such as 1/2 and 1/3,
    /// and an entry such as cos 30° meets a fraction of a larger denominator by chance. Each
    /// decision is exact on the binary values of the numbers and the tolerance.
    ///
    /// The origin shift is exact where each component is a fraction written to rounding
    /// (1/4, 0.3333333333) and the shift q = −Qp of the inverse fits; otherwise it is in floating
    /// point, each component that is a fraction written to rounding replaced by that fraction's
    /// `f64` (0.3333333333 by 1/3), as symcrys does.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a number that is not finite; [`Error::NotRational`] for an entry
    /// of P without a fraction of a denominator at most tolerance^(−1/3) within the tolerance;
    /// [`Error::Overflow`] for an entry of P of 2⁶³ or more in magnitude, or an inverse Q that
    /// does not fit; [`Error::Singular`] where det P = 0.
    pub fn from_f64(
        linear: &Matrix<f64, N>,
        shift: &Vector<f64, N>,
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        let operation = "change of coordinates";
        let largest = largest_denominator(tolerance.value());
        let not_rational = |entry: f64| Error::NotRational {
            entry,
            tolerance: tolerance.value(),
            largest_denominator: largest,
        };
        let mut p = Matrix::<Rational, N>::zero();
        for i in 0..N {
            for j in 0..N {
                let x = linear[(i, j)];
                let fraction = if let Some(f) = written_fraction(x) {
                    f
                } else {
                    // A fraction that does not fit has a denominator above 2⁶², above every bound.
                    let f = simplest_within(x, tolerance.value(), operation).map_err(|e| {
                        if matches!(e, Error::Overflow { .. }) && x.abs() < FRACTION_BOUND {
                            not_rational(x)
                        } else {
                            e
                        }
                    })?;
                    if f.denom() > largest {
                        return Err(not_rational(x));
                    }
                    f
                };
                p[(i, j)] = fraction;
            }
        }
        if !shift.is_finite() {
            return Err(Error::NotFinite { operation });
        }
        let fractions = shift.components().map(written_fraction);
        let snapped = Vector::new(std::array::from_fn(|i| {
            fractions[i].map_or(shift[i], Rational::to_f64)
        }));
        if fractions.iter().all(Option::is_some) {
            let exact = Vector::new(fractions.map(|f| f.unwrap_or(Rational::ZERO)));
            let change = Self::new(p, exact)?;
            // An exact shift whose inverse shift does not fit (a shift of 6·10¹⁸) stays in
            // floating point, where the inverse is representable.
            if change.inverse().is_ok() {
                return Ok(change);
            }
        }
        Self::with_float_shift(p, snapped)
    }

    /// The identity (I, 0).
    pub fn identity() -> Self {
        assert_small::<N>();
        Self {
            linear: Matrix::identity(),
            inverse: Matrix::identity(),
            shift: OriginShift::Exact(Vector::zero()),
        }
    }

    /// P, the new basis vectors in the old basis as columns.
    #[must_use]
    pub const fn linear_part(&self) -> &Matrix<Rational, N> {
        &self.linear
    }

    /// Q = P⁻¹, the old basis vectors in the new basis as columns.
    #[must_use]
    pub const fn inverse_linear_part(&self) -> &Matrix<Rational, N> {
        &self.inverse
    }

    /// p, the new origin in the old coordinate system.
    #[must_use]
    pub const fn origin_shift(&self) -> &OriginShift<N> {
        &self.shift
    }

    /// The change back, (Q, q) = (P⁻¹, −P⁻¹p) (ITA 2016 § 1.5.1.3, p. 83); q is exact where p
    /// is, and in floating point otherwise.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an exact component of q does not fit; [`Error::OutOfRange`]
    /// where a floating-point one exceeds the range of `f64` or a non-zero one underflows to zero.
    pub fn inverse(&self) -> Result<Self> {
        let shift = match &self.shift {
            OriginShift::Exact(p) => OriginShift::Exact(-self.inverse.checked_apply(p)?),
            OriginShift::Float(p) => {
                let p = ext(p.components(), "change of coordinates")?;
                let q = ext_rows(&self.inverse);
                let mut out = [0.0; N];
                for (o, row) in out.iter_mut().zip(&q) {
                    *o = dot_ext(row, &p).neg().to_f64("change of coordinates")?;
                }
                OriginShift::Float(Vector::new(out))
            }
        };
        Ok(Self {
            linear: self.inverse,
            inverse: self.linear,
            shift,
        })
    }

    /// This change followed by `next`, given in the coordinates this one leads to:
    /// (P, p) then (P′, p′) is (P·P′, p + P·p′), exact where both shifts are.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an exact entry does not fit; [`Error::OutOfRange`] as
    /// [`inverse`](Self::inverse).
    pub fn then(&self, next: &Self) -> Result<Self> {
        let linear = self.linear.checked_mul(&next.linear)?;
        let inverse = next.inverse.checked_mul(&self.inverse)?;
        let shift = match (&self.shift, &next.shift) {
            (OriginShift::Exact(p), OriginShift::Exact(p2)) => OriginShift::Exact(
                exact::affine_image(&self.linear, p2, p, "change of coordinates")?,
            ),
            (a, b) => {
                let operation = "change of coordinates";
                let (p, p2) = (
                    ext(a.to_f64().components(), operation)?,
                    ext(b.to_f64().components(), operation)?,
                );
                let rows = ext_rows(&self.linear);
                let mut out = [0.0; N];
                for i in 0..N {
                    out[i] = p[i].add(dot_ext(&rows[i], &p2)).to_f64(operation)?;
                }
                OriginShift::Float(Vector::new(out))
            }
        };
        // The product of two matrices that are not singular is not singular.
        Ok(Self {
            linear,
            inverse,
            shift,
        })
    }
}

/// The quantities in the new coordinate system (ITA 2016 § 1.5.2, pp. 83–84): exact for exact
/// input, and in floating point for floating-point input, with the entries of P and Q converted by
/// [`Rational::to_f64`] and every intermediate value with an exponent of 32 bits, so that a result
/// within the range of `f64` is given even where a plain computation would overflow or underflow
/// on the way.
impl<const N: usize> CoordinateChange<N> {
    /// The coordinates x′ = Q(x − p) of a point x (ITA 2016 eq. (1.5.1.7), p. 83).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where the origin shift is in floating point (use
    /// [`point_f64`](Self::point_f64)); [`Error::Overflow`] where a component does not fit.
    pub fn point(&self, x: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        let Some(p) = self.shift.exact() else {
            return Err(Error::InvalidInput {
                operation: "change of coordinates",
                reason: "the origin shift is in floating point: an exact point has no exact \
                         image; use point_f64",
            });
        };
        exact::image_of_difference(&self.inverse, x, p, "change of coordinates")
    }

    /// [`point`](Self::point) in floating point, for either kind of origin shift.
    ///
    /// # Errors
    ///
    /// [`Error::NotFinite`] for a coordinate that is not finite; [`Error::OutOfRange`] where a
    /// component exceeds the range of `f64` or a non-zero one underflows to zero.
    pub fn point_f64(&self, x: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        let operation = "change of coordinates";
        let x = ext(x.components(), operation)?;
        let p = ext(self.shift.to_f64().components(), operation)?;
        let d: [Ext; N] = std::array::from_fn(|j| x[j].sub(p[j]));
        apply(&ext_rows(&self.inverse), &d, operation)
    }

    /// The coefficients `[uvw]′ = Q[uvw]` of a vector, such as a direction; the origin shift does
    /// not change them (ITA 2016 eq. (1.5.2.3), p. 83).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    pub fn direction(&self, u: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        self.inverse.checked_apply(u)
    }

    /// [`direction`](Self::direction) in floating point.
    ///
    /// # Errors
    ///
    /// As [`point_f64`](Self::point_f64).
    pub fn direction_f64(&self, u: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        let operation = "change of coordinates";
        apply(
            &ext_rows(&self.inverse),
            &ext(u.components(), operation)?,
            operation,
        )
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
    /// As [`point_f64`](Self::point_f64).
    pub fn plane_f64(&self, h: &Vector<f64, N>) -> Result<Vector<f64, N>> {
        let operation = "change of coordinates";
        apply(
            &ext_rows(&self.linear.transpose()),
            &ext(h.components(), operation)?,
            operation,
        )
    }

    /// The metric tensor G′ = `PᵀGP` (ITA 2016 eq. (1.5.2.4), p. 84): entry (i, j) is
    /// `Σ_k P_ki · (Σ_l G_kl · P_lj)`, and for a symmetric G the entries below the diagonal are those
    /// above it, so that G′ is symmetric.
    ///
    /// # Errors
    ///
    /// As [`point_f64`](Self::point_f64).
    pub fn metric(&self, g: &Matrix<f64, N>) -> Result<Matrix<f64, N>> {
        let operation = "change of coordinates";
        let mut ge = [[Ext::ZERO; N]; N];
        for (row, g_row) in ge.iter_mut().zip(g.rows()) {
            *row = ext(g_row, operation)?;
        }
        let p = ext_rows(&self.linear);
        let symmetric = (0..N).all(|i| (0..i).all(|j| g[(i, j)].to_bits() == g[(j, i)].to_bits()));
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
    }
}

/// `m · v` with each component rounded once to an `f64`.
fn apply<const N: usize>(
    m: &[[Ext; N]; N],
    v: &[Ext; N],
    operation: &'static str,
) -> Result<Vector<f64, N>> {
    let mut out = [0.0; N];
    for (o, row) in out.iter_mut().zip(m) {
        *o = dot_ext(row, v).to_f64(operation)?;
    }
    Ok(Vector::new(out))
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
    fn values_on_the_way_beyond_i64_are_exact() {
        let big = r(1 << 62, 1);
        // P = diag(2, 1), p = (−2⁶², 0): x′ = Q(x − p) of x = (2⁶², 0) is (2⁶², 0), though
        // x − p = (2⁶³, 0).
        let p = Matrix::new([[r(2, 1), z()], [z(), r(1, 1)]]);
        let change = CoordinateChange::new(p, Vector::new([-big, z()])).unwrap();
        assert_eq!(
            change.point(&Vector::new([big, z()])),
            Ok(Vector::new([big, z()]))
        );
        // Followed by (I, (2⁶², 0)): p + P·p′ = (2⁶², 0), though P·p′ = (2⁶³, 0).
        let next = CoordinateChange::new(
            Matrix::new([[r(1, 1), z()], [z(), r(1, 1)]]),
            Vector::new([big, z()]),
        )
        .unwrap();
        let both = change.then(&next).unwrap();
        assert_eq!(
            both.origin_shift(),
            &OriginShift::Exact(Vector::new([big, z()]))
        );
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
    fn an_entry_at_an_end_of_its_interval_is_decided_on_the_binary_values() {
        // symcrys computes the ends of the interval in floating point: it refuses 0.4877 at
        // 0.0123 and reads 0.7363 at 0.0137 as 3/4.
        let f = |entry: f64, tolerance: f64| {
            CoordinateChange::from_f64(
                &Matrix::new([[entry, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
                &Vector::new([0.0; 3]),
                Tolerance::new(tolerance).unwrap(),
            )
        };
        assert_eq!(f(0.4877, 0.0123).unwrap().linear_part()[(0, 0)], r(1, 2));
        assert!(matches!(f(0.7363, 0.0137), Err(Error::NotRational { .. })));
    }

    #[test]
    fn changes_read_from_floats_are_exact() {
        let tolerance = Tolerance::default();
        let f = |rows: [[f64; 3]; 3], shift: [f64; 3]| {
            CoordinateChange::from_f64(&Matrix::new(rows), &Vector::new(shift), tolerance)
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
            [0.123_4, 0.25, 1e12],
        )
        .unwrap();
        assert_eq!(c.linear_part()[(0, 0)], r(2, 3));
        assert_eq!(c.linear_part()[(1, 0)], r(1, 3));
        assert_eq!(c.linear_part()[(2, 0)], r(-2, 3));
        assert_eq!(
            c.origin_shift(),
            &OriginShift::Float(Vector::new([0.123_4, 0.25, 1e12]))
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
            &OriginShift::Exact(Vector::new([Rational::ZERO, r(1, 3), r(1, 4)]))
        );
        let fine = f(unit, [1e-4, 0.0, 0.0]).unwrap();
        assert_eq!(fine.origin_shift().exact(), None);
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
        // A computed shift with a P whose inverse has the denominator 257: q = −Qp in floating
        // point.
        let odd = f(
            [[257.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [0.123_4, 0.0, 0.0],
        )
        .unwrap();
        assert_eq!(
            odd.inverse().unwrap().origin_shift(),
            &OriginShift::Float(Vector::new([-(1.0 / 257.0_f64) * 0.123_4, 0.0, 0.0]))
        );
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
        let Err(Error::NotRational { entry, .. }) = refused else {
            panic!("{refused:?}")
        };
        assert_eq!(entry.to_bits(), rows[0][0].to_bits());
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
                .checked_add(c.origin_shift().exact().unwrap())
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

    #[test]
    fn a_shift_in_floating_point_changes_points_in_floating_point_only() {
        // F → P with the computed shift (√2 − 1, √3 − 1, √5 − 2).
        let h = r(1, 2);
        let p = Matrix::new([[z(), h, h], [h, z(), h], [h, h, z()]]);
        let shift = [
            2.0_f64.sqrt() - 1.0,
            3.0_f64.sqrt() - 1.0,
            5.0_f64.sqrt() - 2.0,
        ];
        let c = CoordinateChange::with_float_shift(p, Vector::new(shift)).unwrap();
        let back = c.inverse().unwrap();
        // q = −Qp with Q = (−1 1 1; 1 −1 1; 1 1 −1), in this order.
        let [a, b, d] = shift;
        let q = [-(-a + b + d), -(a - b + d), -(a + b - d)];
        assert_eq!(back.origin_shift(), &OriginShift::Float(Vector::new(q)));
        assert!(matches!(
            c.point(&Vector::zero()),
            Err(Error::InvalidInput { .. })
        ));
        let origin = c.point_f64(&Vector::new(shift)).unwrap();
        assert!(origin.components().iter().all(|x| x.abs() < 1e-15));
        // There and back: the composition is the identity up to rounding of the shift.
        let round = c.then(&back).unwrap();
        assert_eq!(round.linear_part(), &Matrix::identity());
        assert!(
            round
                .origin_shift()
                .to_f64()
                .components()
                .iter()
                .all(|x| x.abs() < 1e-15)
        );
        assert!(matches!(
            CoordinateChange::with_float_shift(p, Vector::new([f64::NAN, 0.0, 0.0])),
            Err(Error::NotFinite { .. })
        ));
    }

    #[test]
    fn floating_point_quantities_are_right_where_a_plain_computation_leaves_the_range() {
        let one = Rational::ONE;
        let (big, small) = (
            Rational::integer(1 << 62).unwrap(),
            Rational::new(1, 1 << 62).unwrap(),
        );
        let diag =
            |x: Rational, y: Rational| Matrix::new([[x, z(), z()], [z(), y, z()], [z(), z(), one]]);
        // G′₀₁ = 2⁻⁶² · 10⁻³⁰⁰ · 2⁶² underflows on the way, 2⁶² · 10³⁰⁰ · 2⁻⁶² overflows.
        let c = CoordinateChange::of_basis(diag(small, big)).unwrap();
        let g = Matrix::new([[1.0, 1e-300, 0.0], [1e-300, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = c.metric(&g).unwrap();
        assert_eq!((m[(0, 1)], m[(1, 0)]), (1e-300, 1e-300));
        let c = CoordinateChange::of_basis(diag(big, small)).unwrap();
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
        // x − p = 2 · f64::MAX on the way, Q(x − p) = f64::MAX.
        let two = Rational::integer(2).unwrap();
        let c =
            CoordinateChange::with_float_shift(diag(two, one), Vector::new([-f64::MAX, 0.0, 0.0]))
                .unwrap();
        assert_eq!(
            c.point_f64(&Vector::new([f64::MAX, 0.0, 0.0])).unwrap()[0],
            f64::MAX
        );
        // Planes: (hkl)P with h = 10³⁰⁰ and P₀₀ = 2⁻⁶², then 2⁶² · 2⁻⁶².
        let c = CoordinateChange::of_basis(diag(small, one)).unwrap();
        assert_eq!(
            c.plane_f64(&Vector::new([1e-300, 0.0, 0.0])).unwrap()[0],
            1e-300 * (1.0 / 4_611_686_018_427_387_904.0)
        );
        assert!(matches!(
            c.plane_f64(&Vector::new([5e-324, 0.0, 0.0])),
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
        let m = CoordinateChange::of_basis(hr).unwrap().metric(&g).unwrap();
        assert_eq!(m, m.transpose());
    }

    #[test]
    fn shifts_read_from_floats_follow_symcrys() {
        let unit = Matrix::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let tolerance = Tolerance::default();
        // A shift with a fraction and a computed number: in floating point, the fraction snapped.
        let c = CoordinateChange::from_f64(
            &unit,
            &Vector::new([0.333_333_333_3, 0.123_4, 0.0]),
            tolerance,
        )
        .unwrap();
        let third = 1.0 / 3.0;
        assert_eq!(
            c.origin_shift(),
            &OriginShift::Float(Vector::new([third, 0.123_4, 0.0]))
        );
        assert_eq!(
            c.point_f64(&Vector::zero()).unwrap(),
            Vector::new([-third, -0.123_4, 0.0])
        );
        // An integer shift whose exact inverse shift does not fit stays in floating point.
        let half = Matrix::new([[0.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let c =
            CoordinateChange::from_f64(&half, &Vector::new([6e18, 0.0, 0.0]), tolerance).unwrap();
        assert_eq!(
            c.origin_shift(),
            &OriginShift::Float(Vector::new([6e18, 0.0, 0.0]))
        );
        assert_eq!(
            c.inverse().unwrap().origin_shift(),
            &OriginShift::Float(Vector::new([-1.2e19, 0.0, 0.0]))
        );
        // An entry whose fraction within a tolerance far below the internal constants does not
        // fit is no fraction of an admissible denominator.
        let tiny = Matrix::new([[1e-5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let refused =
            CoordinateChange::from_f64(&tiny, &Vector::zero(), Tolerance::new(1e-300).unwrap());
        let Err(Error::NotRational { entry, .. }) = refused else {
            panic!("{refused:?}")
        };
        assert_eq!(entry.to_bits(), 1e-5_f64.to_bits());
    }

    #[test]
    fn floating_point_shifts_compose_and_invert_within_the_range() {
        let one = Rational::ONE;
        let small = Rational::new(1, 1 << 62).unwrap();
        let p = Matrix::new([[small, z(), z()], [z(), one, z()], [z(), z(), one]]);
        // q = −2⁶² · 10³⁰⁰ exceeds f64::MAX.
        let c = CoordinateChange::with_float_shift(p, Vector::new([1e300, 0.0, 0.0])).unwrap();
        assert!(matches!(c.inverse(), Err(Error::OutOfRange { .. })));
        // Exact then floating point, and floating point then exact: p + P·p′ in floating point.
        let h = r(1, 2);
        let f_to_p = Matrix::new([[z(), h, h], [h, z(), h], [h, h, z()]]);
        let exact = CoordinateChange::new(f_to_p, Vector::new([r(1, 4), z(), z()])).unwrap();
        let float =
            CoordinateChange::with_float_shift(Matrix::identity(), Vector::new([0.1, 0.2, 0.3]))
                .unwrap();
        let ab = exact.then(&float).unwrap();
        assert_eq!(ab.linear_part(), &f_to_p);
        // p + P·p′ = (0.25 + 0.5·0.2 + 0.5·0.3, 0.5·0.1 + 0.5·0.3, 0.5·0.1 + 0.5·0.2), in this order.
        let expected = [
            0.25 + (0.0 * 0.1 + 0.5 * 0.2 + 0.5 * 0.3),
            0.0 + (0.5 * 0.1 + 0.0 * 0.2 + 0.5 * 0.3),
            0.0 + (0.5 * 0.1 + 0.5 * 0.2 + 0.0 * 0.3),
        ];
        assert_eq!(
            ab.origin_shift(),
            &OriginShift::Float(Vector::new(expected))
        );
        let ba = float.then(&exact).unwrap();
        assert_eq!(
            ba.origin_shift(),
            &OriginShift::Float(Vector::new([0.1 + 0.25, 0.2, 0.3]))
        );
        // A metric that is not symmetric is changed entry by entry.
        let g = Matrix::new([[1.0, 2.0, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = exact.metric(&g).unwrap();
        let pf = f_to_p.map(Rational::to_f64);
        let plain = pf
            .transpose()
            .checked_mul(&g.checked_mul(&pf).unwrap())
            .unwrap();
        assert_eq!(m, plain);
        assert_ne!(m, m.transpose());
    }
}

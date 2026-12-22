//! Symmetry operations in one, two and three dimensions: a linear part in the lattice basis, a translation part
//! (none for point operations, rational for affine ones) and a time-reversal part (none for groups
//! without time reversal).
//!
//! An operation (W, w) maps the point x to Wx + w; W is an integer matrix of determinant ±1 in
//! the lattice basis. The product (W₁, w₁)(W₂, w₂) is (W₁W₂, W₁w₂ + w₁), the operation (W₂, w₂)
//! applied first: (W₁, w₁) applied to W₂x + w₂.
//!
//! The arithmetic is exact, every value on the way included. An [`Error::Overflow`] means that an
//! entry of the result does not fit.

use std::fmt::Debug;
use std::hash::Hash;

use crate::basis::{CoordinateChange, Hkl, Uvw};
use crate::error::{Error, Result};
use crate::math::exact;
use crate::math::fraction::{Decimal, written_translation};
use crate::math::matrix::assert_small;
use crate::math::{Matrix, Rational, Real, Vector};

mod text;

mod sealed {
    use crate::error::Result;
    use crate::math::{Matrix, Rational, Vector};

    /// The arithmetic of a time-reversal part.
    pub trait TimeReversalPart: Copy {
        fn identity() -> Self;
        fn compose(self, other: Self) -> Self;
        fn reverses(self) -> bool;
        /// Whether the operations carry a time-reversal part at all.
        const MAGNETIC: bool;
        /// The part that reverses time or not; `None` where time reversal is not a part.
        fn from_reverses(reverses: bool) -> Option<Self>;
    }

    /// The arithmetic of a translation part.
    pub trait TranslationPart<const N: usize>: Copy {
        fn zero() -> Self;
        /// Whether the operations carry a translation part at all.
        #[cfg_attr(not(feature = "serde"), allow(dead_code))]
        const AFFINE: bool;
        /// `linear · other + self`.
        fn compose(&self, linear: &Matrix<i64, N>, other: &Self) -> Result<Self>;
        /// `−inverse · self`.
        fn inverse(&self, inverse: &Matrix<i64, N>) -> Result<Self>;
        fn vector(&self) -> Vector<Rational, N>;
        /// `self + t` for a lattice translation t; a point operation, whose lattice is {0}, takes
        /// t = 0 only.
        fn translated(&self, t: &Vector<i64, N>) -> Result<Self>;
        /// The part of the translation `w`; `None` for a `w` other than zero where the
        /// operations carry no translation.
        fn from_vector(w: Vector<Rational, N>) -> Option<Self>;
    }
}

/// The time-reversal part of an operation: [`NonMagnetic`] in a group without time reversal,
/// [`Magnetic`] in a magnetic group.
///
/// The trait is sealed: these two types alone have it.
pub trait TimeReversal: sealed::TimeReversalPart + Eq + Hash + Debug + 'static {}

/// Whether the operations of a time-reversal part carry time reversal at all.
#[cfg(feature = "serde")]
pub(crate) const fn is_magnetic<T: TimeReversal>() -> bool {
    <T as sealed::TimeReversalPart>::MAGNETIC
}

/// The time-reversal part that reverses time or not; `None` where it is not a part.
#[cfg(feature = "serde")]
pub(crate) fn time_reversal_from<T: TimeReversal>(reverses: bool) -> Option<T> {
    sealed::TimeReversalPart::from_reverses(reverses)
}

/// Whether the operations of a translation part carry a translation at all.
#[cfg(feature = "serde")]
pub(crate) const fn is_affine<const N: usize, W: TranslationPart<N>>() -> bool {
    <W as sealed::TranslationPart<N>>::AFFINE
}

/// The translation part of no translation.
#[cfg(feature = "serde")]
pub(crate) fn no_translation<const N: usize, W: TranslationPart<N>>() -> W {
    sealed::TranslationPart::zero()
}

/// Whether a time-reversal part reverses time.
pub(crate) fn reverses<T: TimeReversal>(t: T) -> bool {
    sealed::TimeReversalPart::reverses(t)
}

/// The time-reversal part of a product.
pub(crate) fn time_reversal_product<T: TimeReversal>(a: T, b: T) -> T {
    sealed::TimeReversalPart::compose(a, b)
}

/// The time-reversal part without time reversal.
pub(crate) fn no_time_reversal<T: TimeReversal>() -> T {
    sealed::TimeReversalPart::identity()
}

/// The translation part of an operation: none, `()`, or a column of fractions,
/// [`Vector<Rational, N>`].
///
/// The trait is sealed: these two types alone have it.
pub trait TranslationPart<const N: usize>:
    sealed::TranslationPart<N> + Eq + Hash + Debug + 'static
{
}

/// The time-reversal part of an operation of a group without time reversal.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[must_use]
pub struct NonMagnetic;

/// The time-reversal part of an operation of a magnetic group: `Magnetic(true)` where the operation
/// is combined with time reversal 1′, so that its symbol carries a prime, `Magnetic(false)` where
/// it is not.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[must_use]
pub struct Magnetic(pub bool);

impl sealed::TimeReversalPart for NonMagnetic {
    fn identity() -> Self {
        Self
    }
    fn compose(self, _: Self) -> Self {
        Self
    }
    fn reverses(self) -> bool {
        false
    }
    const MAGNETIC: bool = false;
    fn from_reverses(reverses: bool) -> Option<Self> {
        (!reverses).then_some(Self)
    }
}

impl TimeReversal for NonMagnetic {}

impl sealed::TimeReversalPart for Magnetic {
    fn identity() -> Self {
        Self(false)
    }
    fn compose(self, other: Self) -> Self {
        Self(self.0 != other.0)
    }
    fn reverses(self) -> bool {
        self.0
    }
    const MAGNETIC: bool = true;
    fn from_reverses(reverses: bool) -> Option<Self> {
        Some(Self(reverses))
    }
}

impl TimeReversal for Magnetic {}

impl<const N: usize> sealed::TranslationPart<N> for () {
    const AFFINE: bool = false;
    fn zero() -> Self {}
    fn compose(&self, _: &Matrix<i64, N>, (): &Self) -> Result<Self> {
        Ok(())
    }
    fn inverse(&self, _: &Matrix<i64, N>) -> Result<Self> {
        Ok(())
    }
    fn vector(&self) -> Vector<Rational, N> {
        Vector::zero()
    }
    fn translated(&self, t: &Vector<i64, N>) -> Result<Self> {
        assert!(
            *t == Vector::zero(),
            "a point operation is translated by the zero vector only: its lattice is {{0}}"
        );
        Ok(())
    }
    fn from_vector(w: Vector<Rational, N>) -> Option<Self> {
        w.is_zero().then_some(())
    }
}

impl<const N: usize> TranslationPart<N> for () {}

impl<const N: usize> sealed::TranslationPart<N> for Vector<Rational, N> {
    const AFFINE: bool = true;
    fn zero() -> Self {
        Vector::zero()
    }
    fn compose(&self, linear: &Matrix<i64, N>, other: &Self) -> Result<Self> {
        exact::affine_image(&linear.to_rational()?, other, self, OPERATION)
    }
    fn inverse(&self, inverse: &Matrix<i64, N>) -> Result<Self> {
        Ok(-inverse.to_rational()?.checked_apply(self)?)
    }
    fn vector(&self) -> Vector<Rational, N> {
        *self
    }
    fn translated(&self, t: &Vector<i64, N>) -> Result<Self> {
        let mut sum = [Rational::ZERO; N];
        for ((s, &w), &x) in sum.iter_mut().zip(self.components()).zip(t.components()) {
            *s = w.checked_add(Rational::try_from(x)?)?;
        }
        Ok(Vector::new(sum))
    }
    fn from_vector(w: Vector<Rational, N>) -> Option<Self> {
        Some(w)
    }
}

impl<const N: usize> TranslationPart<N> for Vector<Rational, N> {}

/// A symmetry operation (W, w) in the basis of a lattice, which carries the point x to Wx + w.
///
/// The linear part W is an integer matrix of determinant 1 or −1, the translation part w a column
/// of fractions. The type tells which parts an operation has. An operation of a point group
/// ([`PointOp`]) has no translation part, `W` = `()`; one of a group with translations
/// ([`AffineOp`]) always has one, also where it is zero. An operation of a magnetic group,
/// `T` = [`Magnetic`], also states whether it is combined with time reversal. Products are exact,
/// and so are the images of directions, faces and points in fractions.
///
/// `N` is 1, 2 or 3; another dimension is refused when the program is built.
///
/// An operation is written and read as a general position, the coordinates of the image of the
/// point x, y, z. That of a magnetic group adds the image of the magnetic moment, in whose signs
/// time reversal shows:
///
/// ```
/// use symcrys::{AffineOp, Magnetic, PointOp};
///
/// let screw: AffineOp<3> = "-x,-y,z+1/2".parse()?;
/// assert_eq!(screw.to_string(), "-x,-y,z+1/2");
/// // 2′ along b, with overbars and spaces as in print.
/// let primed: PointOp<3, Magnetic> = "x̄, y, z̄ [u, v̄, w]".parse()?;
/// assert!(primed.has_time_reversal());
/// assert_eq!(primed.to_string(), "-x,y,-z [u,-v,w]");
/// assert_eq!("-x,y,-z,-1".parse(), Ok(primed));
/// # Ok::<(), symcrys::Error>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[must_use]
pub struct SymOp<const N: usize, T = NonMagnetic, W = ()> {
    linear: Matrix<i64, N>,
    translation: W,
    time_reversal: T,
}

/// An operation of a point group: a linear part, and no translation part.
pub type PointOp<const N: usize, T = NonMagnetic> = SymOp<N, T, ()>;

/// An operation with a translation part, as the groups with translations have them; the translation
/// part may be zero.
pub type AffineOp<const N: usize, T = NonMagnetic> = SymOp<N, T, Vector<Rational, N>>;

const OPERATION: &str = "symmetry operation";

/// The name of the change of basis of an operation, which `transformed` names after itself.
const TRANSFORMED: &str = "change of basis of an operation";

impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> SymOp<N, T, W> {
    /// The operation of its linear part W, its translation part w and its time-reversal part.
    ///
    /// # Errors
    ///
    /// [`Error::NotUnimodular`] for a determinant of W other than 1 and −1; [`Error::Overflow`] for
    /// an entry `i64::MIN`, which has no negation.
    pub fn new(linear: Matrix<i64, N>, translation: W, time_reversal: T) -> Result<Self> {
        crate::error::named("SymOp::new", || {
            assert_small::<N>();
            if !linear.is_unimodular() {
                return Err(Error::NotUnimodular {
                    operation: OPERATION,
                    determinant: linear.det_decimal(),
                });
            }
            if linear.rows().iter().flatten().any(|&x| x == i64::MIN) {
                return Err(Error::Overflow {
                    operation: OPERATION,
                });
            }
            Ok(Self {
                linear,
                translation,
                time_reversal,
            })
        })
    }

    /// The identity, without time reversal.
    pub fn identity() -> Self {
        assert_small::<N>();
        Self {
            linear: Matrix::identity(),
            translation: sealed::TranslationPart::zero(),
            time_reversal: sealed::TimeReversalPart::identity(),
        }
    }

    /// The linear part W.
    #[must_use]
    pub const fn linear_part(&self) -> &Matrix<i64, N> {
        &self.linear
    }

    /// The translation part w: `()` for a point operation.
    #[must_use]
    pub const fn translation_part(&self) -> &W {
        &self.translation
    }

    /// The translation w as a vector: zero for a point operation, which moves a point x to Wx.
    /// The analyses of points are written once over the translation part, for every rank of
    /// lattice, the point groups (r = 0) included, so that a point operation stays one.
    pub(crate) fn translation_vector(&self) -> Vector<Rational, N> {
        sealed::TranslationPart::vector(&self.translation)
    }

    /// The time-reversal part.
    #[must_use]
    pub const fn time_reversal(&self) -> T {
        self.time_reversal
    }

    /// Whether the operation is combined with time reversal; `false` for an operation of a group
    /// without time reversal.
    #[must_use]
    pub fn has_time_reversal(&self) -> bool {
        sealed::TimeReversalPart::reverses(self.time_reversal)
    }

    /// The matrix by which the operation carries a magnetic moment given by its components along
    /// the basis vectors: θ·det(W)·W, θ = −1 where the operation reverses time, as the moment is
    /// an axial vector (ITC Vol. D § 1.5.1.1, p. 107) that time inversion reverses (§ 1.5.2,
    /// p. 110); so ITA 2016 Table 3.6.3.2 (p. 862) prints it.
    pub(crate) fn moment_matrix(&self) -> Matrix<i64, N> {
        let det = self
            .linear
            .det()
            .expect("the linear part of an operation has the determinant 1 or -1");
        if (det < 0) == self.has_time_reversal() {
            self.linear
        } else {
            self.linear
                .checked_neg()
                .expect("the linear part of an operation has no entry i64::MIN")
        }
    }

    /// The operation with the time-reversal part `time_reversal` in place of its own: (W, w)
    /// as a magnetic operation, or a magnetic one with its time reversal dropped.
    pub(crate) fn with_time_reversal<U: TimeReversal>(&self, time_reversal: U) -> SymOp<N, U, W> {
        SymOp {
            linear: self.linear,
            translation: self.translation,
            time_reversal,
        }
    }

    /// The operation followed by the lattice translation t, (W, w + t): an operation of a site
    /// symmetry, which fixes its point exactly where (W, w) fixes it modulo the lattice. A point
    /// operation, whose lattice is {0}, is translated by the zero vector only.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component of w + t does not fit.
    ///
    /// # Panics
    ///
    /// Where a point operation is given a translation other than zero, a fault of the crate.
    pub(crate) fn translated(&self, t: &Vector<i64, N>) -> Result<Self> {
        Ok(Self {
            linear: self.linear,
            translation: sealed::TranslationPart::translated(&self.translation, t)?,
            time_reversal: self.time_reversal,
        })
    }

    /// The product of two operations, `other` applied first: (W₁, w₁)(W₂, w₂) = (W₁W₂, W₁w₂ + w₁).
    ///
    /// It is combined with time reversal where one of the two is and the other is not. The
    /// translation part is not reduced modulo the lattice.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the product does not fit.
    pub fn compose(&self, other: &Self) -> Result<Self> {
        crate::error::named("SymOp::compose", || {
            Ok(Self {
                linear: self.linear.checked_mul(&other.linear)?,
                translation: sealed::TranslationPart::compose(
                    &self.translation,
                    &self.linear,
                    &other.translation,
                )?,
                time_reversal: sealed::TimeReversalPart::compose(
                    self.time_reversal,
                    other.time_reversal,
                ),
            })
        })
    }

    /// The inverse (W⁻¹, −W⁻¹w), with the same time reversal.
    ///
    /// The translation part is not reduced modulo the lattice.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the inverse does not fit.
    pub fn inverse(&self) -> Result<Self> {
        crate::error::named("SymOp::inverse", || {
            let linear = self.linear.unimodular_inverse()?;
            Ok(Self {
                linear,
                translation: sealed::TranslationPart::inverse(&self.translation, &linear)?,
                time_reversal: self.time_reversal,
            })
        })
    }

    /// The image Wx + w of the point x: exact for fractions, in floating point for `f64`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an exact coordinate of the image does not fit. For a point in
    /// floating point, [`Error::NotFinite`] for a coordinate that is not finite;
    /// [`Error::OutOfRange`] where a coordinate of the image exceeds the range of `f64`, or is not
    /// zero and would round to zero.
    pub fn point<X: Real>(&self, x: Vector<X, N>) -> Result<Vector<X, N>> {
        crate::error::named("SymOp::point", || {
            X::affine_image(
                &self.linear.to_rational()?,
                x,
                &sealed::TranslationPart::vector(&self.translation),
                OPERATION,
            )
        })
    }

    /// The image W`[uvw]` of a lattice direction; the translation part does not act on it.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an index of the image does not fit.
    pub fn direction(&self, uvw: Uvw<N>) -> Result<Uvw<N>> {
        crate::error::named("SymOp::direction", || {
            Ok(Uvw(*self
                .linear
                .checked_apply(&Vector::new(uvw.0))?
                .components()))
        })
    }

    /// The image of a face, (hkl)W⁻¹.
    ///
    /// Miller indices are coordinates in the reciprocal basis, so that they change with the inverse
    /// of W, not with W: a direction that lies in the face lies in its image after the operation.
    /// The translation part does not act on a face.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an index of the image does not fit.
    pub fn face(&self, hkl: Hkl<N>) -> Result<Hkl<N>> {
        crate::error::named("SymOp::face", || {
            Ok(Hkl(*self
                .linear
                .unimodular_inverse()?
                .transpose()
                .checked_apply(&Vector::new(hkl.0))?
                .components()))
        })
    }

    /// W′ = P⁻¹WP for the change (P, p) (ITA 2016 § 1.5.2, eq. (1.5.2.12), p. 84), exact.
    fn changed_linear_part(&self, change: &CoordinateChange<N>) -> Result<Matrix<i64, N>> {
        let w = self.linear.to_rational()?;
        exact::conjugated(
            change.inverse_linear_part(),
            &w,
            change.linear_part(),
            TRANSFORMED,
        )?
        .ok_or(Error::InvalidInput {
            operation: TRANSFORMED,
            reason: "in the new basis the linear part has entries that are no integers, so that \
                     the operation does not keep the lattice of the new basis vectors; pass a P \
                     for which P⁻¹WP is an integer matrix",
        })
    }
}

impl<const N: usize, T: TimeReversal> PointOp<N, T> {
    /// The operation in the basis to which a change of coordinates leads, W′ = P⁻¹WP, with the same
    /// time reversal.
    ///
    /// A change with a shift of origin is refused: an operation of a point group fixes the origin,
    /// and from another one it would have a translation part. Such a change is applied to an
    /// [`AffineOp`].
    ///
    /// # Errors
    ///
    /// [`Error::NotChangeOfBasis`] for a change with a shift of origin; [`Error::InvalidInput`]
    /// where W′ is no integer matrix, as the operation does not keep the lattice of the new basis
    /// vectors; [`Error::Overflow`] where an entry of W′ does not fit.
    pub fn transformed(&self, change: &CoordinateChange<N>) -> Result<Self> {
        crate::error::named("PointOp::transformed", || {
            if !change.origin_shift().is_zero() {
                return Err(Error::NotChangeOfBasis {
                    operation: OPERATION,
                });
            }
            Ok(SymOp {
                linear: self.changed_linear_part(change)?,
                translation: (),
                time_reversal: self.time_reversal,
            })
        })
    }
}

impl<const N: usize, T: TimeReversal> AffineOp<N, T> {
    /// The operation of a linear part and a translation part in floating point, as other programs
    /// give the operations of a space group.
    ///
    /// Each component of the translation part is read as a multiple of 1/24, given exactly (0.5),
    /// rounded to three decimals or more, or computed in double precision: 0.333 and
    /// 0.3333333333333333 are 1/3. Any other number is refused; such a translation is given as a
    /// fraction to [`new`](SymOp::new). The full rule: `docs/conventions.md`, "Translations written
    /// as decimals".
    ///
    /// ```
    /// use symcrys::{AffineOp, Matrix, NonMagnetic, Vector};
    ///
    /// let w = Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]);
    /// let screw = AffineOp::read(w, Vector::new([0.0, 0.0, 0.333333]), NonMagnetic)?;
    /// assert_eq!(screw.to_string(), "-y,x-y,z+1/3");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotWrittenTranslation`] for a component that is no such multiple, such as 0.33 or
    /// 0.1; [`Error::NotFinite`] for one that is not finite; [`Error::Overflow`] for one that does
    /// not fit; and the errors of [`new`](SymOp::new).
    pub fn read(
        linear: Matrix<i64, N>,
        translation: Vector<f64, N>,
        time_reversal: T,
    ) -> Result<Self> {
        crate::error::named("AffineOp::read", || {
            let mut op = Self::new(linear, Vector::zero(), time_reversal)?;
            for (component, &value) in translation.components().iter().enumerate() {
                op.translation[component] = written_translation(Decimal::from_f64(value)?)?.ok_or(
                    Error::NotWrittenTranslation {
                        operation: OPERATION,
                        component,
                        value,
                    },
                )?;
            }
            Ok(op)
        })
    }

    /// The operation in the coordinate system to which a change (P, p) leads: W′ = P⁻¹WP and
    /// w′ = P⁻¹(w + (W − I)p), with the same time reversal.
    ///
    /// The translation part is not reduced modulo the lattice.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where W′ is no integer matrix, as the operation does not keep the
    /// lattice of the new basis vectors; [`Error::Overflow`] where an entry of W′ or w′ does not
    /// fit.
    pub fn transformed(&self, change: &CoordinateChange<N>) -> Result<Self> {
        crate::error::named("AffineOp::transformed", || {
            let p = change.origin_shift();
            let linear = self.changed_linear_part(change)?;
            let w = self.linear.to_rational()?;
            // w′ = P⁻¹(w + (W − I)p) (ITA 2016 § 1.5.2, eq. (1.5.2.13), p. 84).
            let translation = exact::shifted_translation(
                change.inverse_linear_part(),
                &w,
                &self.translation,
                p,
                TRANSFORMED,
            )?;
            Ok(SymOp {
                linear,
                translation,
                time_reversal: self.time_reversal,
            })
        })
    }
}

impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> Default for SymOp<N, T, W> {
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

    fn point_op(rows: [[i64; 3]; 3]) -> PointOp<3> {
        SymOp::new(Matrix::new(rows), (), NonMagnetic).unwrap()
    }

    #[test]
    fn values_on_the_way_beyond_i64_are_exact() {
        let big = r(1 << 62, 1);
        let zero = Rational::ZERO;
        // P = [[1, −(2⁶³ − 1)], [0, 1]] and W = [[1, 1], [0, 1]] commute, so W′ = W, though Q·W
        // has the entry 2⁶³.
        let p = Matrix::new([[r(1, 1), r(-i64::MAX, 1)], [zero, r(1, 1)]]);
        let change = CoordinateChange::from_linear(p).unwrap();
        let w = SymOp::new(Matrix::new([[1, 1], [0, 1]]), (), NonMagnetic).unwrap();
        assert_eq!(
            w.transformed(&change).unwrap().linear_part(),
            w.linear_part()
        );
        // P = I, p = (2⁶², 0), W = diag(−1, 1), w = (2⁶², 0): w′ = (−2⁶², 0), though
        // Wp − p = −2⁶³.
        let change = CoordinateChange::new(
            Matrix::new([[r(1, 1), zero], [zero, r(1, 1)]]),
            Vector::new([big, zero]),
        )
        .unwrap();
        let op = SymOp::new(
            Matrix::new([[-1, 0], [0, 1]]),
            Vector::new([big, zero]),
            NonMagnetic,
        )
        .unwrap();
        let t = op.transformed(&change).unwrap();
        assert_eq!(t.translation_part(), &Vector::new([-big, zero]));
        // Wx + w: Wx = (2⁶³, 2⁶²), w = (−2⁶², 0).
        let shear = SymOp::new(
            Matrix::new([[1, 1], [0, 1]]),
            Vector::new([-big, zero]),
            NonMagnetic,
        )
        .unwrap();
        assert_eq!(
            shear.point(Vector::new([big, big])),
            Ok(Vector::new([big, big]))
        );
        // W₁w₂ + w₁ in the product: W₁w₂ = (2⁶³, 2⁶²), w₁ = (−2⁶², 0).
        let other = SymOp::new(
            Matrix::new([[1, 0], [0, 1]]),
            Vector::new([big, big]),
            NonMagnetic,
        )
        .unwrap();
        let product = shear.compose(&other).unwrap();
        assert_eq!(product.linear_part(), &Matrix::new([[1, 1], [0, 1]]));
        assert_eq!(product.translation_part(), &Vector::new([big, big]));
        // A result that does not fit is still an overflow, and a W′ that is not an integer matrix
        // is refused as such, before its size is looked at.
        assert!(matches!(
            shear.point(Vector::new([r(i64::MAX, 1), r(i64::MAX, 1)])),
            Err(Error::Overflow { .. })
        ));
        // P = diag(2, 2⁻⁶²): W′ of the swap has the entries 2⁻⁶³ and 2⁶³, neither of which fits,
        // and the first is no integer.
        let half =
            CoordinateChange::from_linear(Matrix::new([[r(2, 1), zero], [zero, r(1, 1 << 62)]]))
                .unwrap();
        assert!(matches!(
            SymOp::new(Matrix::new([[0, 1], [1, 0]]), (), NonMagnetic)
                .unwrap()
                .transformed(&half),
            Err(Error::InvalidInput { .. })
        ));
    }

    #[test]
    fn the_linear_part_has_determinant_one_or_minus_one() {
        let big = 1 << 62;
        for (rows, determinant) in [
            ([[2, 0, 0], [0, 1, 0], [0, 0, 1]], "2"),
            ([[1, 1, 0], [1, 1, 0], [0, 0, 1]], "0"),
            // Beyond i64: 2¹²⁴; and −2⁶³ from an entry i64::MIN, which the determinant names
            // before the entry overflows.
            (
                [[big, 0, 0], [0, big, 0], [0, 0, 1]],
                "21267647932558653966460912964485513216",
            ),
            (
                [[i64::MIN, 0, 0], [0, 1, 0], [0, 0, 1]],
                "-9223372036854775808",
            ),
        ] {
            let refused = PointOp::<3>::new(Matrix::new(rows), (), NonMagnetic);
            let expected = Error::NotUnimodular {
                operation: "SymOp::new",
                determinant: determinant.into(),
            };
            assert_eq!(refused, Err(expected));
        }
        let message = Error::NotUnimodular {
            operation: "SymOp::new",
            determinant: "0".into(),
        }
        .to_string();
        assert!(
            message.contains("this one has the determinant 0"),
            "{message}"
        );
        let message = Error::NotRational {
            operation: "CoordinateChange::read",
            entry: 1e-7,
            tolerance: 0.25,
            largest_denominator: 2,
        }
        .to_string();
        assert!(
            message.contains(
                "the entry 1e-7 of P lies within the tolerance 0.25 of no fraction with a \
                 denominator of at most 2"
            ),
            "{message}"
        );
        assert!(message.contains("within the tolerance 0.25"), "{message}");
        let det_minus_one = point_op([[0, 1, 0], [1, 0, 0], [0, 0, 1]]);
        assert_eq!(det_minus_one.linear_part().det(), Ok(-1));
    }

    #[test]
    fn a_fourfold_rotation_has_order_four_and_its_inverse_is_its_cube() {
        // The fourfold rotation about [001]: x, y, z → −y, x, z.
        let four = point_op([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
        let two = four.compose(&four).unwrap();
        assert_eq!(two, point_op([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]));
        let cube = two.compose(&four).unwrap();
        assert_eq!(four.inverse(), Ok(cube));
        assert_eq!(cube.compose(&four), Ok(PointOp::identity()));
    }

    #[test]
    fn products_of_affine_operations_compose_the_translations() {
        // The translation (1/2, 0, 0) followed by the screw rotation 2₁ along [001] at x = y = 0,
        // −x, −y, z + 1/2: x, y, z → −x − 1/2, −y, z + 1/2.
        let screw = AffineOp::<3>::new(
            Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]),
            Vector::new([Rational::ZERO, Rational::ZERO, r(1, 2)]),
            NonMagnetic,
        )
        .unwrap();
        let t = AffineOp::<3>::new(
            Matrix::identity(),
            Vector::new([r(1, 2), Rational::ZERO, Rational::ZERO]),
            NonMagnetic,
        )
        .unwrap();
        let product = screw.compose(&t).unwrap();
        assert_eq!(
            product.translation_part(),
            &Vector::new([r(-1, 2), Rational::ZERO, r(1, 2)])
        );
        // Applied to a point, the product is the two applied in turn.
        let x = Vector::new([r(1, 3), r(1, 4), r(1, 5)]);
        assert_eq!(product.point(x), screw.point(t.point(x).unwrap()));
        // The square of the screw rotation is the lattice translation (0, 0, 1).
        let square = screw.compose(&screw).unwrap();
        assert_eq!(square.linear_part(), &Matrix::identity());
        assert_eq!(
            square.translation_part(),
            &Vector::new([Rational::ZERO, Rational::ZERO, Rational::ONE])
        );
        assert_eq!(
            screw.inverse().unwrap().translation_part(),
            &Vector::new([Rational::ZERO, Rational::ZERO, r(-1, 2)])
        );
    }

    #[test]
    fn time_reversals_combine() {
        let primed = PointOp::<3, Magnetic>::new(Matrix::identity(), (), Magnetic(true)).unwrap();
        assert!(primed.has_time_reversal());
        let square = primed.compose(&primed).unwrap();
        assert!(!square.has_time_reversal());
        assert_eq!(square, PointOp::identity());
        assert_eq!(primed.inverse(), Ok(primed));
        assert!(!PointOp::<3>::identity().has_time_reversal());
    }

    #[test]
    fn faces_and_directions_keep_their_incidence() {
        // 3⁺ along [111]: x, y, z → z, x, y; W is orthogonal, so W⁻ᵀ = W.
        let three = point_op([[0, 0, 1], [1, 0, 0], [0, 1, 0]]);
        assert_eq!(three.face(Hkl([1, 2, 3])), Ok(Hkl([3, 1, 2])));
        assert_eq!(three.direction(Uvw([1, 2, 3])), Ok(Uvw([3, 1, 2])));
        // The sixfold rotation of the hexagonal lattice x, y, z → x − y, x, z: W⁻¹ is y, −x + y, z
        // and W⁻ᵀ(hkl) = (−k, h + k, l). (110) holds [1-10]; so do their images.
        let six = point_op([[1, -1, 0], [1, 0, 0], [0, 0, 1]]);
        let (h, u) = (Hkl([1, 1, 0]), Uvw([1, -1, 0]));
        let (h2, u2) = (six.face(h).unwrap(), six.direction(u).unwrap());
        assert_eq!(Vector::new(h2.0).dot(&Vector::new(u2.0)), Ok(0));
        assert_eq!(h2, Hkl([-1, 2, 0]));
        assert_eq!(u2, Uvw([2, 1, 0]));
    }

    #[test]
    fn points_in_floating_point_are_exact_for_binary_fractions_and_finite_or_refused() {
        let screw = AffineOp::<3>::new(
            Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]),
            Vector::new([Rational::ZERO, Rational::ZERO, r(1, 4)]),
            NonMagnetic,
        )
        .unwrap();
        let x = [0.25, 0.5, 0.75];
        let exact = screw
            .point(Vector::new(x.map(|v| Rational::from_f64(v).unwrap())))
            .unwrap();
        assert_eq!(screw.point(Vector::new(x)), Ok(exact.map(Rational::to_f64)));
        // x − y with x = y = 10³⁰⁸ is 0, although x + y would overflow on the way.
        let six = point_op([[1, -1, 0], [1, 0, 0], [0, 0, 1]]);
        assert_eq!(
            six.point(Vector::new([1e308, 1e308, 0.0])),
            Ok(Vector::new([0.0, 1e308, 0.0]))
        );
        let sum = point_op([[1, 1, 0], [0, 1, 0], [0, 0, 1]]);
        assert!(matches!(
            sum.point(Vector::new([1e308, 1e308, 0.0])),
            Err(Error::OutOfRange { .. })
        ));
        assert!(matches!(
            sum.point(Vector::new([f64::NAN, 0.0, 0.0])),
            Err(Error::NotFinite { .. })
        ));
    }

    #[test]
    fn operations_change_with_the_coordinate_system() {
        // An operation with a translation part under an origin shift: the twofold rotation about
        // [001] through the old origin, seen from the new origin p = (1/2, 0, 0), is
        // x, y, z → −x − 1, −y, z, w′ = (W − I)p.
        let two = point_op([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]);
        let affine_two = SymOp::new(
            *two.linear_part(),
            Vector::new([Rational::ZERO; 3]),
            NonMagnetic,
        )
        .unwrap();
        let shift = CoordinateChange::new(
            Matrix::identity(),
            Vector::new([r(1, 2), Rational::ZERO, Rational::ZERO]),
        )
        .unwrap();
        let moved = affine_two.transformed(&shift).unwrap();
        assert_eq!(moved.linear_part(), two.linear_part());
        assert_eq!(
            moved.translation_part(),
            &Vector::new([-Rational::ONE, Rational::ZERO, Rational::ZERO])
        );
        // A point operation stays one: a change that moves the origin is refused, and a change of
        // basis gives P⁻¹WP, here the twofold rotation in the basis (b, a, −c).
        assert_eq!(
            two.transformed(&shift),
            Err(Error::NotChangeOfBasis {
                operation: "PointOp::transformed"
            })
        );
        let swap_basis = CoordinateChange::from_linear(Matrix::new([
            [Rational::ZERO, Rational::ONE, Rational::ZERO],
            [Rational::ONE, Rational::ZERO, Rational::ZERO],
            [Rational::ZERO, Rational::ZERO, -Rational::ONE],
        ]))
        .unwrap();
        let in_basis: PointOp<3> = two.transformed(&swap_basis).unwrap();
        assert_eq!(in_basis, two);
        let four = point_op([[0, -1, 0], [1, 0, 0], [0, 0, 1]]);
        assert_eq!(
            four.transformed(&swap_basis).unwrap(),
            point_op([[0, 1, 0], [-1, 0, 0], [0, 0, 1]])
        );
        // In one and two dimensions: the reflection of the line under the doubled cell, and the
        // fourfold rotation of the plane in the basis (b, a), whose sense turns; both refuse an
        // origin shift.
        let m = SymOp::new(Matrix::new([[-1]]), (), NonMagnetic).unwrap();
        let doubled_line = CoordinateChange::from_linear(Matrix::new([[r(2, 1)]])).unwrap();
        assert_eq!(m.transformed(&doubled_line), Ok(m));
        let line_shift = CoordinateChange::new(Matrix::identity(), Vector::new([r(1, 2)])).unwrap();
        assert_eq!(
            m.transformed(&line_shift),
            Err(Error::NotChangeOfBasis {
                operation: "PointOp::transformed"
            })
        );
        let four_plane = SymOp::new(Matrix::new([[0, -1], [1, 0]]), (), NonMagnetic).unwrap();
        let swap_plane = CoordinateChange::from_linear(Matrix::new([
            [Rational::ZERO, Rational::ONE],
            [Rational::ONE, Rational::ZERO],
        ]))
        .unwrap();
        assert_eq!(
            four_plane.transformed(&swap_plane).unwrap().linear_part(),
            &Matrix::new([[0, 1], [-1, 0]])
        );
        let plane_shift =
            CoordinateChange::new(Matrix::identity(), Vector::new([r(1, 2), Rational::ZERO]))
                .unwrap();
        assert_eq!(
            four_plane.transformed(&plane_shift),
            Err(Error::NotChangeOfBasis {
                operation: "PointOp::transformed"
            })
        );
        // The swap of x and y does not keep the lattice of the doubled cell a′ = 2a: W′ is not
        // integral.
        let swap = point_op([[0, 1, 0], [1, 0, 0], [0, 0, 1]]);
        let two_a = Rational::from(2);
        let doubled = CoordinateChange::from_linear(Matrix::new([
            [two_a, Rational::ZERO, Rational::ZERO],
            [Rational::ZERO, Rational::ONE, Rational::ZERO],
            [Rational::ZERO, Rational::ZERO, Rational::ONE],
        ]))
        .unwrap();
        assert!(matches!(
            swap.transformed(&doubled),
            Err(Error::InvalidInput { .. })
        ));
        // The time reversal is kept.
        let primed = PointOp::<3, Magnetic>::new(*two.linear_part(), (), Magnetic(true)).unwrap();
        assert!(primed.transformed(&swap_basis).unwrap().has_time_reversal());
        let primed_affine = SymOp::new(
            *two.linear_part(),
            Vector::new([Rational::ZERO; 3]),
            Magnetic(true),
        )
        .unwrap();
        assert!(
            primed_affine
                .transformed(&shift)
                .unwrap()
                .has_time_reversal()
        );
    }

    #[test]
    fn entries_that_do_not_fit_are_overflow() {
        assert!(matches!(
            PointOp::<2>::new(Matrix::new([[1, i64::MIN], [0, 1]]), (), NonMagnetic),
            Err(Error::Overflow { .. })
        ));
        let big = 1_i64 << 62;
        let shear = point_op([[1, big, 0], [0, 1, 0], [0, 0, 1]]);
        assert!(matches!(
            shear.compose(&shear).and_then(|s| s.compose(&shear)),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            shear.direction(Uvw([0, 2, 0])),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(
            shear.inverse().map(|s| *s.linear_part()),
            Ok(Matrix::new([[1, -big, 0], [0, 1, 0], [0, 0, 1]]))
        );
    }
}

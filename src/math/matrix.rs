//! Square matrices and vectors of small dimension `N` (1 to 3 for determinants and inverses).
//!
//! The generic part (construction, conversion from and into arrays, indexing, transposition,
//! mapping) holds for every entry type. Integer and rational entries add exact, checked
//! arithmetic: a result that does not fit is [`Error::Overflow`], and decisions (a determinant, a
//! product, unimodularity) are exact for every 64-bit input.
//!
//! Which functions exist for which `N` is said on [`Matrix`].

use std::ops::{Index, IndexMut, Neg};

use super::exact::{self, exactly};
use super::integer::{cross_i128, fit_i64, gcd_u128, lcm_i64};
use super::rational::Rational;
use super::wide::{Wide256, Wide832};
use crate::error::{Error, Result};
use crate::tolerances::LARGEST_DIMENSION;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "arithmetic of matrices and vectors";

/// A square matrix of `N` rows of `N` entries, integers (`i64`), fractions ([`Rational`]) or
/// numbers in floating point (`f64`).
///
/// With integers and fractions the result of a computation is exact, or [`Error::Overflow`] where it
/// does not fit; in floating point it is finite, or an error.
///
/// Determinants, inverses, [`is_unimodular`](Matrix::is_unimodular) and
/// [`is_singular`](Matrix::is_singular) exist for `N` from 1 to 3; with another `N` a program that
/// asks for them is not built:
///
/// ```
/// let m = symcrys::Matrix::<i64, 3>::identity();
/// assert_eq!(m.det(), Ok(1));
/// ```
///
/// ```compile_fail
/// let m = symcrys::Matrix::<i64, 4>::identity();
/// let _ = m.det();
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Matrix<T, const N: usize>([[T; N]; N]);

/// A vector of `N` components, integers (`i64`), fractions ([`Rational`]) or numbers in floating
/// point (`f64`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Vector<T, const N: usize>([T; N]);

impl<T: Copy, const N: usize> Matrix<T, N> {
    /// The matrix of the given rows.
    #[must_use]
    pub const fn new(rows: [[T; N]; N]) -> Self {
        Self(rows)
    }

    /// The rows.
    #[must_use]
    pub const fn rows(&self) -> &[[T; N]; N] {
        &self.0
    }

    /// The entry in row `i` and column `j`, counted from 0, or `None` outside the matrix.
    #[must_use]
    pub fn get(&self, i: usize, j: usize) -> Option<T> {
        self.0.get(i)?.get(j).copied()
    }

    /// The row `i`, counted from 0.
    ///
    /// # Panics
    ///
    /// For `i >= N`.
    #[must_use]
    pub fn row(&self, i: usize) -> Vector<T, N> {
        Vector(self.0[i])
    }

    /// The column `j`, counted from 0.
    ///
    /// # Panics
    ///
    /// For `j >= N`.
    #[must_use]
    pub fn column(&self, j: usize) -> Vector<T, N> {
        Vector(std::array::from_fn(|i| self.0[i][j]))
    }

    /// The transposed matrix.
    #[must_use]
    pub fn transpose(&self) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| self.0[j][i])
        }))
    }

    /// The matrix with `f` applied to every entry.
    #[must_use]
    pub fn map<U>(&self, f: impl Fn(T) -> U) -> Matrix<U, N> {
        Matrix(self.0.map(|row| row.map(&f)))
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for i64 {}
    impl Sealed for super::Rational {}
    impl Sealed for f64 {}
}

/// The numbers with which matrices and vectors compute: `i64`, [`Rational`] and `f64`.
///
/// No other type can implement it.
pub trait Scalar: Copy + PartialEq + sealed::Sealed {
    /// Zero.
    const ZERO: Self;
    /// One.
    const ONE: Self;
}

impl Scalar for i64 {
    const ZERO: Self = 0;
    const ONE: Self = 1;
}

impl Scalar for Rational {
    const ZERO: Self = Rational::ZERO;
    const ONE: Self = Rational::ONE;
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
}

/// The numbers in which the coordinates of a point or the coefficients of a vector are given:
/// [`Rational`], computed exactly, or `f64`, computed in floating point.
///
/// The image of a point or a vector under an exact operation or change of coordinates is given in the
/// numbers of the point. In floating point it can differ from the exact one, correctly rounded, in the
/// last digits. No other type can implement it.
// In floating point the entries of the matrix and of the vector it adds are converted by
// `Rational::to_f64`, and each component is the products and sums in a fixed order, each rounded to
// the 53 bits of an `f64` with an exponent of 32 bits, so that a result within the range of `f64`
// is given even where a plain computation would overflow or underflow on the way.
pub trait Real: Scalar + real::Real {}

impl Real for Rational {}
impl Real for f64 {}

pub(crate) mod real {
    use super::{Matrix, Rational, Vector};
    use crate::error::Result;
    use crate::math::{Ext, dot_ext, exact, ext};

    /// The images of the numbers of a kind under an exact matrix; not part of the public
    /// interface.
    pub trait Real: Sized {
        /// m·v.
        fn image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>>;

        /// m·(v − t).
        fn image_of_difference<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>>;

        /// m·v + t.
        fn affine_image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>>;
    }

    impl Real for Rational {
        fn image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            _operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            m.checked_apply(&v)
        }

        fn image_of_difference<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            exact::image_of_difference(m, &v, t, operation)
        }

        fn affine_image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            exact::affine_image(m, &v, t, operation)
        }
    }

    /// The entries of a rational matrix as extended floating-point numbers, each converted by
    /// [`Rational::to_f64`].
    pub(crate) fn ext_rows<const N: usize>(m: &Matrix<Rational, N>) -> [[Ext; N]; N] {
        m.rows().map(|row| row.map(|x| Ext::new(x.to_f64())))
    }

    /// m·v with each component rounded once to `f64`, after the addition of `t` where there is
    /// one.
    fn apply<const N: usize>(
        m: &Matrix<Rational, N>,
        v: &[Ext; N],
        t: Option<&Vector<Rational, N>>,
        operation: &'static str,
    ) -> Result<Vector<f64, N>> {
        let mut out = [0.0; N];
        for (i, (o, row)) in out.iter_mut().zip(ext_rows(m)).enumerate() {
            let product = dot_ext(&row, v);
            let sum = match t {
                Some(t) => product.add(Ext::new(t[i].to_f64())),
                None => product,
            };
            *o = sum.to_f64(operation)?;
        }
        Ok(Vector::new(out))
    }

    impl Real for f64 {
        fn image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            apply(m, &ext(v.components(), operation)?, None, operation)
        }

        fn image_of_difference<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            let v = ext(v.components(), operation)?;
            let t = ext(t.map(Rational::to_f64).components(), operation)?;
            let d: [Ext; N] = std::array::from_fn(|j| v[j].sub(t[j]));
            apply(m, &d, None, operation)
        }

        fn affine_image<const N: usize>(
            m: &Matrix<Rational, N>,
            v: Vector<Self, N>,
            t: &Vector<Rational, N>,
            operation: &'static str,
        ) -> Result<Vector<Self, N>> {
            apply(m, &ext(v.components(), operation)?, Some(t), operation)
        }
    }
}

impl<T: Scalar, const N: usize> Matrix<T, N> {
    /// The identity.
    #[must_use]
    pub fn identity() -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| if i == j { T::ONE } else { T::ZERO })
        }))
    }

    /// The zero matrix.
    #[must_use]
    pub fn zero() -> Self {
        Self([[T::ZERO; N]; N])
    }

    /// Whether every entry is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0.iter().flatten().all(|&x| x == T::ZERO)
    }
}

impl<T: Scalar, const N: usize> Vector<T, N> {
    /// The zero vector.
    #[must_use]
    pub fn zero() -> Self {
        Self([T::ZERO; N])
    }

    /// Whether every component is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&x| x == T::ZERO)
    }
}

impl<T: Copy, const N: usize> Vector<T, N> {
    /// The vector of the given components.
    #[must_use]
    pub const fn new(components: [T; N]) -> Self {
        Self(components)
    }

    /// The components.
    #[must_use]
    pub const fn components(&self) -> &[T; N] {
        &self.0
    }

    /// The component `i`, counted from 0, or `None` outside the vector.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<T> {
        self.0.get(i).copied()
    }

    /// The vector with `f` applied to every component.
    #[must_use]
    pub fn map<U>(&self, f: impl Fn(T) -> U) -> Vector<U, N> {
        Vector(self.0.map(f))
    }
}

impl<T, const N: usize> From<[[T; N]; N]> for Matrix<T, N> {
    fn from(rows: [[T; N]; N]) -> Self {
        Self(rows)
    }
}

impl<T, const N: usize> From<Matrix<T, N>> for [[T; N]; N] {
    fn from(m: Matrix<T, N>) -> Self {
        m.0
    }
}

impl<T, const N: usize> From<[T; N]> for Vector<T, N> {
    fn from(components: [T; N]) -> Self {
        Self(components)
    }
}

impl<T, const N: usize> From<Vector<T, N>> for [T; N] {
    fn from(v: Vector<T, N>) -> Self {
        v.0
    }
}

impl<T, const N: usize> Index<(usize, usize)> for Matrix<T, N> {
    type Output = T;

    fn index(&self, (i, j): (usize, usize)) -> &T {
        &self.0[i][j]
    }
}

impl<T, const N: usize> IndexMut<(usize, usize)> for Matrix<T, N> {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut T {
        &mut self.0[i][j]
    }
}

impl<T, const N: usize> IndexMut<usize> for Vector<T, N> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.0[i]
    }
}

impl<T, const N: usize> Index<usize> for Vector<T, N> {
    type Output = T;

    fn index(&self, i: usize) -> &T {
        &self.0[i]
    }
}

/// The permutations of `0..k` for `k <= 3`, each with whether it is odd.
pub(super) fn permutations(k: usize) -> &'static [([usize; 3], bool)] {
    const P0: [([usize; 3], bool); 1] = [([0, 0, 0], false)];
    const P1: [([usize; 3], bool); 1] = [([0, 0, 0], false)];
    const P2: [([usize; 3], bool); 2] = [([0, 1, 0], false), ([1, 0, 0], true)];
    const P3: [([usize; 3], bool); 6] = [
        ([0, 1, 2], false),
        ([1, 2, 0], false),
        ([2, 0, 1], false),
        ([0, 2, 1], true),
        ([2, 1, 0], true),
        ([1, 0, 2], true),
    ];
    match k {
        0 => &P0,
        1 => &P1,
        2 => &P2,
        3 => &P3,
        _ => unreachable!("dimensions are checked at compile time"),
    }
}

/// Refuses, at compile time, a dimension other than 1 to [`LARGEST_DIMENSION`], 3.
pub(crate) const fn assert_small<const N: usize>() {
    const {
        assert!(
            N >= 1 && N <= LARGEST_DIMENSION,
            "the crate computes in one, two and three dimensions"
        );
    };
}

/// The arithmetic of the Leibniz formula: a commutative ring whose operations do not fail where
/// it is used (wide integers of a fixed size below their bound, integers of any length, `i128` of
/// small entries, floating point in a fixed order).
pub(crate) trait Ring: Clone {
    /// 0.
    fn zero() -> Self;
    /// 1.
    fn one() -> Self;
    /// `self + other`.
    fn plus(&self, other: &Self) -> Self;
    /// `self − other`.
    fn minus(&self, other: &Self) -> Self;
    /// `self · other`.
    fn times(&self, other: &Self) -> Self;
    /// `−self`.
    fn negated(&self) -> Self;
}

impl Ring for i128 {
    fn zero() -> Self {
        0
    }
    fn one() -> Self {
        1
    }
    fn plus(&self, other: &Self) -> Self {
        self + other
    }
    fn minus(&self, other: &Self) -> Self {
        self - other
    }
    fn times(&self, other: &Self) -> Self {
        self * other
    }
    fn negated(&self) -> Self {
        -self
    }
}

impl Ring for f64 {
    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.0
    }
    fn plus(&self, other: &Self) -> Self {
        self + other
    }
    fn minus(&self, other: &Self) -> Self {
        self - other
    }
    fn times(&self, other: &Self) -> Self {
        self * other
    }
    fn negated(&self) -> Self {
        -self
    }
}

/// The determinant of the `k × k` matrix `entry(r, c)` (`k <= 3`) by the Leibniz formula, in a
/// fixed order: each term the product of its entries row by row, the terms summed in the order of
/// [`permutations`], an odd one subtracted.
pub(crate) fn leibniz<R: Ring>(k: usize, entry: impl Fn(usize, usize) -> R) -> R {
    permutations(k)
        .iter()
        .fold(R::zero(), |sum, &(sigma, odd)| {
            let term = (0..k).fold(R::one(), |p, r| p.times(&entry(r, sigma[r])));
            if odd {
                sum.minus(&term)
            } else {
                sum.plus(&term)
            }
        })
}

/// The cofactor of entry `(i, j)` of the `n × n` matrix `entry(r, c)` (`n <= 3`): the determinant
/// of the minor without row `i` and column `j`, negated where `i + j` is odd.
pub(crate) fn cofactor<R: Ring>(
    n: usize,
    i: usize,
    j: usize,
    entry: impl Fn(usize, usize) -> R,
) -> R {
    let skip = |k: usize, removed: usize| if k < removed { k } else { k + 1 };
    let minor = leibniz(n - 1, |r, c| entry(skip(r, i), skip(c, j)));
    if (i + j).is_multiple_of(2) {
        minor
    } else {
        minor.negated()
    }
}

/// Below this magnitude, products stay below 2⁶², so that an `i128` holds any sum of them.
const SMALL: u64 = 1 << 31;

/// The exact dot product of integer vectors, as an `i64` of magnitude below 2⁶³ if it is one.
fn dot_i64<const N: usize>(a: &[i64; N], b: &[i64; N]) -> Option<i64> {
    let small = |v: &[i64; N]| v.iter().all(|x| x.unsigned_abs() < SMALL);
    if small(a) && small(b) {
        return fit_i64(a.iter().zip(b).map(|(&x, &y)| i128::from(x * y)).sum());
    }
    a.iter()
        .zip(b)
        .fold(Wide256::ZERO, |sum, (&x, &y)| {
            sum.add(Wide256::product(&[x, y]))
        })
        .to_i64()
}

impl<const N: usize> Matrix<i64, N> {
    /// The exact product `self · other`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when an entry does not fit.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_mul", || {
            let columns: [[i64; N]; N] = other.transpose().0;
            let mut out = [[0; N]; N];
            for (row, out_row) in self.0.iter().zip(&mut out) {
                for (column, entry) in columns.iter().zip(out_row.iter_mut()) {
                    *entry = dot_i64(row, column).ok_or(Error::Overflow {
                        operation: OPERATION,
                    })?;
                }
            }
            Ok(Self(out))
        })
    }

    /// The exact image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_apply(&self, v: &Vector<i64, N>) -> Result<Vector<i64, N>> {
        crate::error::named("Matrix::checked_apply", || {
            let mut out = [0; N];
            for (row, component) in self.0.iter().zip(&mut out) {
                *component = dot_i64(row, &v.0).ok_or(Error::Overflow {
                    operation: OPERATION,
                })?;
            }
            Ok(Vector(out))
        })
    }

    /// The exact trace.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit.
    pub fn trace(&self) -> Result<i64> {
        crate::error::named("Matrix::trace", || {
            (0..N)
                .fold(Wide256::ZERO, |sum, i| {
                    sum.add(Wide256::from_i64(self.0[i][i]))
                })
                .to_i64()
                .ok_or(Error::Overflow {
                    operation: OPERATION,
                })
        })
    }

    /// Whether every entry is below 2³¹ in magnitude, so that determinants and cofactors are
    /// exact in `i128`.
    fn is_small(&self) -> bool {
        self.0.iter().flatten().all(|x| x.unsigned_abs() < SMALL)
    }

    /// The determinant, exactly, in decimal digits: also where it does not fit in `i64`.
    pub(crate) fn det_decimal(&self) -> String {
        self.det_wide().to_decimal()
    }

    fn det_wide(&self) -> Wide256 {
        assert_small::<N>();
        if self.is_small() {
            // Entries below 2³¹: each term is below 2⁹³, so `i128` holds the sum.
            return Wide256::from_i128(leibniz(N, |r, c| i128::from(self.0[r][c])));
        }
        leibniz(N, |r, c| Wide256::from_i64(self.0[r][c]))
    }

    /// The exact determinant.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit; whether it is 1 or −1,
    /// [`is_unimodular`](Self::is_unimodular) decides for every matrix.
    pub fn det(&self) -> Result<i64> {
        crate::error::named("Matrix::det", || {
            self.det_wide().to_i64().ok_or(Error::Overflow {
                operation: OPERATION,
            })
        })
    }

    /// Whether the determinant is 1 or −1, as that of an operation in the basis of a lattice;
    /// decided for every matrix, also where the determinant itself does not fit.
    #[must_use]
    pub fn is_unimodular(&self) -> bool {
        matches!(self.det_wide().to_i64(), Some(1 | -1))
    }

    /// The cofactor of entry `(i, j)` (`N <= 3`, so it fits in `i128`).
    fn cofactor(&self, i: usize, j: usize) -> i128 {
        if self.is_small() {
            // Entries below 2³¹: each term is below 2⁹³, so `i128` holds the sum.
            return cofactor(N, i, j, |r, c| i128::from(self.0[r][c]));
        }
        cofactor(N, i, j, |r, c| Wide256::from_i64(self.0[r][c]))
            .to_i128()
            .expect("a minor of order 2 or less of 64-bit integers fits in i128")
    }

    /// The exact inverse, a matrix of fractions.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] for a zero determinant; [`Error::Overflow`] when an entry in lowest
    /// terms does not fit.
    ///
    /// # Panics
    ///
    /// Never: the cofactors of a matrix of order 3 or less of 64-bit integers fit in `i128`.
    pub fn inverse(&self) -> Result<Matrix<Rational, N>> {
        crate::error::named("Matrix::inverse", || {
            let det = self.det_wide();
            if det.is_zero() {
                return Err(Error::Singular {
                    operation: OPERATION,
                });
            }
            let mut out = [[Rational::ZERO; N]; N];
            for (i, row) in out.iter_mut().enumerate() {
                for (j, entry) in row.iter_mut().enumerate() {
                    let cofactor = Wide256::from_i128(self.cofactor(j, i));
                    *entry = Rational::from_wide(cofactor, det, OPERATION)?;
                }
            }
            Ok(Matrix(out))
        })
    }

    /// The exact inverse of a matrix of determinant 1 or −1, again a matrix of integers.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] for another determinant; [`Error::Overflow`] when an entry does not fit.
    ///
    /// # Panics
    ///
    /// Never: the cofactors of a matrix of order 3 or less of 64-bit integers fit in `i128`.
    pub fn unimodular_inverse(&self) -> Result<Self> {
        crate::error::named("Matrix::unimodular_inverse", || {
            let det = match self.det_wide().to_i64() {
                Some(d @ (1 | -1)) => i128::from(d),
                _ => {
                    return Err(Error::Singular {
                        operation: OPERATION,
                    });
                }
            };
            let mut out = [[0; N]; N];
            for (i, row) in out.iter_mut().enumerate() {
                for (j, entry) in row.iter_mut().enumerate() {
                    *entry = i64::try_from(self.cofactor(j, i) * det)
                        .ok()
                        .filter(|&v| v != i64::MIN)
                        .ok_or(Error::Overflow {
                            operation: OPERATION,
                        })?;
                }
            }
            Ok(Self(out))
        })
    }

    /// The exact sum `self + other`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when an entry does not fit.
    pub(crate) fn checked_add(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_add", || {
            let mut out = [[0; N]; N];
            for ((row, other_row), out_row) in self.0.iter().zip(&other.0).zip(&mut out) {
                for ((&a, &b), entry) in row.iter().zip(other_row).zip(out_row.iter_mut()) {
                    *entry =
                        a.checked_add(b)
                            .filter(|&v| v != i64::MIN)
                            .ok_or(Error::Overflow {
                                operation: OPERATION,
                            })?;
                }
            }
            Ok(Self(out))
        })
    }

    /// W − I: the matrix less the identity, whose kernel is the space that W fixes pointwise.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the diagonal does not fit.
    pub(crate) fn checked_minus_identity(&self) -> Result<Self> {
        let mut out = self.0;
        for (i, row) in out.iter_mut().enumerate() {
            row[i] = row[i]
                .checked_sub(1)
                .filter(|&v| v != i64::MIN)
                .ok_or(Error::Overflow {
                    operation: OPERATION,
                })?;
        }
        Ok(Self(out))
    }

    /// The negated matrix.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for an entry `i64::MIN`.
    pub fn checked_neg(&self) -> Result<Self> {
        crate::error::named("Matrix::checked_neg", || {
            let mut out = [[0; N]; N];
            for (row, out_row) in self.0.iter().zip(&mut out) {
                for (&x, entry) in row.iter().zip(out_row.iter_mut()) {
                    *entry = x
                        .checked_neg()
                        .filter(|&v| v != i64::MIN)
                        .ok_or(Error::Overflow {
                            operation: OPERATION,
                        })?;
                }
            }
            Ok(Self(out))
        })
    }

    /// The same matrix with rational entries.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for an entry `i64::MIN`.
    pub fn to_rational(&self) -> Result<Matrix<Rational, N>> {
        crate::error::named("Matrix::to_rational", || {
            let mut out = [[Rational::ZERO; N]; N];
            for (row, out_row) in self.0.iter().zip(&mut out) {
                for (&x, entry) in row.iter().zip(out_row.iter_mut()) {
                    *entry = Rational::try_from(x)?;
                }
            }
            Ok(Matrix(out))
        })
    }
}

impl<const N: usize> Vector<i64, N> {
    /// The exact dot product.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit.
    pub fn dot(&self, other: &Self) -> Result<i64> {
        crate::error::named("Vector::dot", || {
            dot_i64(&self.0, &other.0).ok_or(Error::Overflow {
                operation: OPERATION,
            })
        })
    }

    /// The exact sum.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_add", || {
            let mut out = [0; N];
            for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
                *o = a
                    .checked_add(b)
                    .filter(|&v| v != i64::MIN)
                    .ok_or(Error::Overflow {
                        operation: OPERATION,
                    })?;
            }
            Ok(Self(out))
        })
    }

    /// The exact difference.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_sub", || {
            let mut out = [0; N];
            for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
                *o = a
                    .checked_sub(b)
                    .filter(|&v| v != i64::MIN)
                    .ok_or(Error::Overflow {
                        operation: OPERATION,
                    })?;
            }
            Ok(Self(out))
        })
    }

    /// The negated vector.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for a component `i64::MIN`.
    pub fn checked_neg(&self) -> Result<Self> {
        crate::error::named("Vector::checked_neg", || {
            Self::zero().checked_sub(self).map_err(|_| Error::Overflow {
                operation: OPERATION,
            })
        })
    }

    /// The same vector with rational components.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for a component `i64::MIN`.
    pub fn to_rational(&self) -> Result<Vector<Rational, N>> {
        crate::error::named("Vector::to_rational", || {
            let mut out = [Rational::ZERO; N];
            for (o, &x) in out.iter_mut().zip(&self.0) {
                *o = Rational::try_from(x)?;
            }
            Ok(Vector(out))
        })
    }
}

impl Vector<i64, 3> {
    /// The exact cross product.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn cross(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::cross", || {
            let c = cross_i128(self.0, other.0);
            let mut out = [0; 3];
            for (o, x) in out.iter_mut().zip(c) {
                *o = fit_i64(x).ok_or(Error::Overflow {
                    operation: OPERATION,
                })?;
            }
            Ok(Self(out))
        })
    }
}

impl<const N: usize> Matrix<Rational, N> {
    /// The exact product `self · other`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when an entry does not fit.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        crate::error::named("Matrix::checked_mul", || {
            let operation = OPERATION;
            exactly(
                || {
                    let mut out = [[Rational::ZERO; N]; N];
                    for (row, out_row) in self.0.iter().zip(&mut out) {
                        for (j, entry) in out_row.iter_mut().enumerate() {
                            *entry = dot_rational(row, &other.column(j).0, operation)?;
                        }
                    }
                    Ok(Self(out))
                },
                || {
                    let m = exact::product(&exact::rows(&self.0), &exact::rows(&other.0));
                    let mut out = [[Rational::ZERO; N]; N];
                    for (o, row) in out.iter_mut().zip(&m) {
                        *o = exact::to_rationals(row, operation)?;
                    }
                    Ok(Self(out))
                },
            )
        })
    }

    /// The exact image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_apply(&self, v: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        crate::error::named("Matrix::checked_apply", || {
            let operation = OPERATION;
            exactly(
                || {
                    let mut out = [Rational::ZERO; N];
                    for (row, component) in self.0.iter().zip(&mut out) {
                        *component = dot_rational(row, &v.0, operation)?;
                    }
                    Ok(Vector(out))
                },
                || {
                    let image = exact::image(&exact::rows(&self.0), &exact::components(&v.0));
                    exact::to_rationals(&image, operation).map(Vector)
                },
            )
        })
    }

    /// The integer matrix `K` and the multipliers `L` of
    /// [`scaled_to_integers`](Self::scaled_to_integers) as 64-bit integers, if the multipliers fit
    /// and every entry of `K` is below 2³¹ in magnitude: the common case, computed without wide
    /// arithmetic.
    pub(crate) fn scaled_to_small_integers(&self) -> Option<(Matrix<i64, N>, [i64; N])> {
        let mut k = [[0_i64; N]; N];
        let mut l = [1_i64; N];
        for ((row, k_row), l) in self.0.iter().zip(&mut k).zip(&mut l) {
            for x in row {
                *l = lcm_i64(*l, x.denom())?;
            }
            for (x, entry) in row.iter().zip(k_row.iter_mut()) {
                *entry = x
                    .numer()
                    .checked_mul(*l / x.denom())
                    .filter(|v| v.unsigned_abs() < SMALL)?;
            }
        }
        Some((Matrix(k), l))
    }

    /// The integer matrix `K` whose row `i` is row `i` of `self` times `L_i`, the least common
    /// multiple of the denominators of that row, and the multipliers `L`, exact in 832 bits: for
    /// `N <= 3`, `L_i < 2¹⁸⁹` and the entries of `K`, `n · (L_i / d)`, are below `2¹⁸⁹`.
    fn scaled_to_integers(&self) -> ([[Wide832; N]; N], [Wide832; N]) {
        let mut k = [[Wide832::ZERO; N]; N];
        let mut l = [Wide832::from_i64(1); N];
        for ((row, k_row), l) in self.0.iter().zip(&mut k).zip(&mut l) {
            for x in row {
                *l = l.lcm_i64(x.denom());
            }
            for (x, entry) in row.iter().zip(k_row.iter_mut()) {
                *entry = l.div_exact(Wide832::from_i64(x.denom())).mul_i64(x.numer());
            }
        }
        (k, l)
    }

    /// Whether the determinant is zero, decided also where the determinant itself does not fit.
    // Scaling a row by a positive integer keeps a zero determinant zero and a non-zero one
    // non-zero.
    #[must_use]
    pub fn is_singular(&self) -> bool {
        assert_small::<N>();
        if let Some((k, _)) = self.scaled_to_small_integers() {
            return k.det_wide().is_zero();
        }
        let (k, _) = self.scaled_to_integers();
        leibniz(N, |r, c| k[r][c]).is_zero()
    }

    /// The exact determinant.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when the determinant in lowest terms does not fit; whether it is zero,
    /// [`is_singular`](Self::is_singular) decides for every matrix.
    // `det K / (L₀ · … · L_{N-1})`, where row `i` of the integer matrix `K` is row `i` of `self`
    // times `L_i`, the least common multiple of its denominators.
    pub fn det(&self) -> Result<Rational> {
        crate::error::named("Matrix::det", || {
            assert_small::<N>();
            if let Some((k, l)) = self.scaled_to_small_integers() {
                return Rational::from_wide(k.det_wide(), Wide256::product(&l), OPERATION);
            }
            self.det_in_832_bits()
        })
    }

    /// [`det`](Self::det) without the narrow path.
    fn det_in_832_bits(&self) -> Result<Rational> {
        let (k, l) = self.scaled_to_integers();
        let det = leibniz(N, |r, c| k[r][c]);
        let product = l.iter().fold(Wide832::from_i64(1), |p, &x| p.mul(x));
        Rational::from_wide(det, product, OPERATION)
    }

    /// The exact inverse.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] for a zero determinant; [`Error::Overflow`] when an entry in lowest
    /// terms does not fit.
    // Entry `(i, j)` is `C_ji(K) · L_j / det K` for the cofactors `C` of the integer matrix `K`
    // whose row `i` is row `i` of `self` times `L_i`, the least common multiple of its
    // denominators.
    pub fn inverse(&self) -> Result<Self> {
        crate::error::named("Matrix::inverse", || {
            assert_small::<N>();
            let operation = OPERATION;
            if let Some((k, l)) = self.scaled_to_small_integers() {
                let det = k.det_wide();
                if det.is_zero() {
                    return Err(Error::Singular { operation });
                }
                let mut out = [[Rational::ZERO; N]; N];
                for (i, row) in out.iter_mut().enumerate() {
                    for (j, entry) in row.iter_mut().enumerate() {
                        let numerator = Wide256::from_i128(k.cofactor(j, i)).mul_i64(l[j]);
                        *entry = Rational::from_wide(numerator, det, operation)?;
                    }
                }
                return Ok(Self(out));
            }
            self.inverse_in_832_bits()
        })
    }

    /// [`inverse`](Self::inverse) without the narrow path.
    fn inverse_in_832_bits(&self) -> Result<Self> {
        let operation = OPERATION;
        let (k, l) = self.scaled_to_integers();
        let det = leibniz(N, |r, c| k[r][c]);
        if det.is_zero() {
            return Err(Error::Singular { operation });
        }
        let mut out = [[Rational::ZERO; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                let numerator = cofactor(N, j, i, |r, c| k[r][c]).mul(l[j]);
                *entry = Rational::from_wide(numerator, det, operation)?;
            }
        }
        Ok(Self(out))
    }
}

fn dot_rational<const N: usize>(
    a: &[Rational; N],
    b: &[Rational; N],
    operation: &'static str,
) -> Result<Rational> {
    a.iter().zip(b).try_fold(Rational::ZERO, |sum, (&x, &y)| {
        x.checked_mul(y)
            .and_then(|p| sum.checked_add(p))
            .map_err(|_| Error::Overflow { operation })
    })
}

impl<const N: usize> Matrix<Rational, N> {
    /// The same matrix with integer entries, where each entry is an integer.
    ///
    /// # Errors
    ///
    /// [`Error::NotInteger`] for the first entry, row by row, that is not an integer.
    pub fn to_integer(&self) -> Result<Matrix<i64, N>> {
        crate::error::named("Matrix::to_integer", || {
            let mut out = [[0; N]; N];
            for (row, (o, entries)) in out.iter_mut().zip(&self.0).enumerate() {
                for (column, (o, &x)) in o.iter_mut().zip(entries).enumerate() {
                    if !x.is_integer() {
                        return Err(Error::NotInteger {
                            operation: OPERATION,
                            row,
                            column,
                            entry: x,
                        });
                    }
                    *o = x.numer();
                }
            }
            Ok(Matrix(out))
        })
    }
}

impl<const N: usize> Vector<Rational, N> {
    /// The exact dot product, the products summed in the order of the components.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a product or a partial sum does not fit.
    pub(crate) fn dot(&self, other: &Self) -> Result<Rational> {
        self.0
            .iter()
            .zip(&other.0)
            .try_fold(Rational::ZERO, |sum, (&a, &b)| {
                sum.checked_add(a.checked_mul(b)?)
            })
    }

    /// The exact sum.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_add", || {
            let mut out = [Rational::ZERO; N];
            for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
                *o = a.checked_add(b)?;
            }
            Ok(Self(out))
        })
    }

    /// The exact difference.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        crate::error::named("Vector::checked_sub", || {
            let mut out = [Rational::ZERO; N];
            for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
                *o = a.checked_sub(b)?;
            }
            Ok(Self(out))
        })
    }

    /// The vector modulo the integer translations: every component in `[0, 1)`.
    #[must_use]
    pub fn fract(&self) -> Self {
        self.map(Rational::fract)
    }

    /// The vector as its content times a vector of coprime integers, exact for every vector;
    /// `None` for the zero vector. The content is the greatest common divisor g of the numerators
    /// over the least common multiple l of the denominators, a fraction in lowest terms, since a
    /// prime that divides every numerator divides no denominator. For `N <= 3`, g is below 2⁶³,
    /// l below 2¹⁸⁹, and each integer, (n / g) · (l / d), below 2¹⁸⁹.
    pub(crate) fn content(&self) -> Option<Content<N>> {
        assert_small::<N>();
        let g = self
            .0
            .iter()
            .fold(0, |g, x| gcd_u128(g, u128::from(x.numer().unsigned_abs())));
        if g == 0 {
            return None;
        }
        let numerator = i64::try_from(g).expect("a divisor of a numerator is below 2⁶³");
        let denominator = self
            .0
            .iter()
            .fold(Wide256::from_i64(1), |l, x| l.lcm_i64(x.denom()));
        let primitive = self.0.map(|x| {
            denominator
                .div_exact(Wide256::from_i64(x.denom()))
                .mul_i64(x.numer() / numerator)
        });
        Some(Content {
            numerator,
            denominator,
            primitive,
        })
    }
}

/// A vector of rationals as its content times a vector of coprime integers
/// ([`Vector::content`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Content<const N: usize> {
    /// The numerator of the content, positive.
    pub(crate) numerator: i64,
    /// The denominator of the content, positive.
    pub(crate) denominator: Wide256,
    /// The integers, coprime, whose product with the content is the vector.
    pub(crate) primitive: [Wide256; N],
}

impl<const N: usize> Neg for Matrix<Rational, N> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(Neg::neg)
    }
}

impl<const N: usize> Neg for Vector<Rational, N> {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(Neg::neg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rational_matrix_is_an_integer_one_or_names_its_first_fraction() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let integers = Matrix::new([[r(2, 1), r(-3, 1)], [r(0, 1), r(1, 1)]]);
        assert_eq!(integers.to_integer(), Ok(Matrix::new([[2, -3], [0, 1]])));
        let half = Matrix::new([[r(1, 1), r(1, 2)], [r(1, 3), r(1, 1)]]);
        let refused = half.to_integer().unwrap_err();
        assert_eq!(
            refused,
            Error::NotInteger {
                operation: "Matrix::to_integer",
                row: 0,
                column: 1,
                entry: r(1, 2)
            }
        );
        assert_eq!(
            refused.to_string(),
            "Matrix::to_integer: the entry 1/2 in row 0 and column 1 (counted from 0) is not an \
             integer: only a matrix of integers converts to one"
        );
    }

    /// The adjugate of `a` (the transposed cofactors) times `a` is det(a)·I, for one ring.
    fn adjugate_law<R: Ring + PartialEq + std::fmt::Debug, const N: usize>(
        a: [[i64; N]; N],
        of: impl Fn(i64) -> R,
    ) {
        let det = leibniz(N, |r, c| of(a[r][c]));
        for i in 0..N {
            for j in 0..N {
                let sum = (0..N).fold(R::zero(), |s, k| {
                    s.plus(&cofactor(N, k, i, |r, c| of(a[r][c])).times(&of(a[k][j])))
                });
                let expected = if i == j { det.clone() } else { R::zero() };
                assert_eq!(sum, expected, "{a:?} {i} {j}");
            }
        }
    }

    #[test]
    fn the_cofactors_of_every_ring_give_the_determinant_in_one_two_and_three_dimensions() {
        use super::super::wide::BigInt;
        fn all<const N: usize>(a: [[i64; N]; N]) {
            adjugate_law(a, i128::from);
            adjugate_law(a, BigInt::from_i64);
            adjugate_law(a, Wide256::from_i64);
            #[allow(clippy::cast_precision_loss)]
            adjugate_law(a, |x| x as f64);
        }
        all([[-7]]);
        all([[2, -3], [5, 4]]);
        all([[2, -3, 1], [5, 4, -2], [0, 6, 7]]);
        // The determinant of the empty minor is 1.
        assert_eq!(cofactor(1, 0, 0, |_, _| 5_i128), 1);
        assert_eq!(leibniz(3, |r, c| i128::from(r == c) * 2), 8);
    }

    #[test]
    fn rational_products_and_images_are_exact_on_the_way() {
        let r = |n: i64| Rational::try_from(n).unwrap();
        let big = r(1 << 62);
        // (2⁶², 2⁶², −2⁶²)·(1, 1, 1) = 2⁶², though 2⁶² + 2⁶² does not fit.
        let a = Matrix::new([[big, big, -big], [r(0), r(1), r(0)], [r(0), r(0), r(1)]]);
        let v = Vector::new([r(1), r(1), r(1)]);
        assert_eq!(a.checked_apply(&v), Ok(Vector::new([big, r(1), r(1)])));
        let ones = Matrix::new([[r(1), r(0), r(0)], [r(1), r(1), r(0)], [r(1), r(0), r(1)]]);
        assert_eq!(a.checked_mul(&ones).unwrap().rows()[0], [big, big, -big]);
        // A result that does not fit is an overflow.
        let b = Matrix::new([[big, big, r(0)], [r(0), r(1), r(0)], [r(0), r(0), r(1)]]);
        assert!(matches!(b.checked_apply(&v), Err(Error::Overflow { .. })));
    }

    #[test]
    fn integer_matrices_multiply_and_invert_exactly() {
        let w = Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]);
        let w3 = w.checked_mul(&w).unwrap().checked_mul(&w).unwrap();
        assert_eq!(w3, Matrix::identity());
        assert_eq!(w.det(), Ok(1));
        assert!(w.is_unimodular());
        assert_eq!(w.unimodular_inverse().unwrap(), w.checked_mul(&w).unwrap());
        let p = Matrix::new([[2, 0], [0, 1]]);
        let half = Rational::new(1, 2).unwrap();
        assert_eq!(
            p.inverse().unwrap(),
            Matrix::new([[half, Rational::ZERO], [Rational::ZERO, Rational::ONE]])
        );
        assert!(matches!(
            p.unimodular_inverse(),
            Err(Error::Singular { .. })
        ));
        assert!(matches!(
            Matrix::new([[1, 2], [2, 4]]).inverse(),
            Err(Error::Singular { .. })
        ));
    }

    #[test]
    fn large_entries_are_decided_exactly() {
        // A unimodular matrix whose determinant terms are near 2¹²⁶.
        let n = i64::MAX;
        let u = Matrix::new([[n, n - 1], [n - 1, n - 2]]);
        assert_eq!(u.det(), Ok(-1));
        assert!(u.is_unimodular());
        let inv = u.unimodular_inverse().unwrap();
        assert_eq!(inv, Matrix::new([[-(n - 2), n - 1], [n - 1, -n]]));
        assert!(matches!(
            Matrix::new([[n, 0], [0, n]]).det(),
            Err(Error::Overflow { .. })
        ));
        assert!(!Matrix::new([[n, 0], [0, n]]).is_unimodular());
        assert!(matches!(u.checked_mul(&u), Err(Error::Overflow { .. })));
        assert_eq!(u.checked_mul(&inv), Ok(Matrix::identity()));
    }

    #[test]
    fn the_narrow_and_the_wide_path_agree() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |m: i64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            i64::try_from(state % (2 * m.unsigned_abs() + 1)).unwrap() - m
        };
        for _ in 0..2000 {
            let m: Matrix<Rational, 3> = Matrix::new(std::array::from_fn(|_| {
                std::array::from_fn(|_| r(next(1 << 12), next(40).abs() + 1))
            }));
            assert!(m.scaled_to_small_integers().is_some());
            assert_eq!(m.det(), m.det_in_832_bits(), "{m:?}");
            assert_eq!(m.inverse(), m.inverse_in_832_bits(), "{m:?}");
        }
    }

    #[test]
    fn rational_matrices_invert_exactly() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let m = Matrix::new([
            [r(1, 2), r(1, 3), Rational::ZERO],
            [Rational::ZERO, r(2, 1), r(-1, 4)],
            [Rational::ONE, Rational::ZERO, r(3, 5)],
        ]);
        let inv = m.inverse().unwrap();
        assert_eq!(m.checked_mul(&inv), Ok(Matrix::identity()));
        assert_eq!(inv.checked_mul(&m), Ok(Matrix::identity()));
        let v = Vector::new([r(-7, 2), r(5, 4), Rational::ONE]);
        assert_eq!(v.fract(), Vector::new([r(1, 2), r(1, 4), Rational::ZERO]));
    }

    #[test]
    fn a_rational_vector_is_its_content_times_coprime_integers() {
        let r = |n, d| Rational::new(n, d).unwrap();
        let w = Wide256::from_i64;
        let content = |v: [Rational; 3]| {
            let c = Vector::new(v).content().unwrap();
            (c.numerator, c.denominator, c.primitive)
        };
        assert_eq!(Vector::<Rational, 3>::zero().content(), None);
        assert_eq!(
            content([r(2, 3), r(-1, 3), r(-1, 3)]),
            (1, w(3), [w(2), w(-1), w(-1)])
        );
        assert_eq!(
            content([r(2, 3), r(4, 3), Rational::ZERO]),
            (2, w(3), [w(1), w(2), w(0)])
        );
        assert_eq!(
            content([r(-3, 4), r(1, 6), r(5, 2)]),
            (1, w(12), [w(-9), w(2), w(30)])
        );
        assert_eq!(
            content([r(4, 1), r(-6, 1), Rational::ZERO]),
            (2, w(1), [w(2), w(-3), w(0)])
        );
        // Coprime denominators near 2⁶³: their product, about 2¹⁸⁹, is the denominator of the
        // content, and the integers are the products of the other two.
        let (d1, d2, d3) = (i64::MAX, i64::MAX - 1, i64::MAX - 2);
        let (numerator, denominator, primitive) = content([r(1, d1), r(-1, d2), r(1, d3)]);
        assert_eq!(numerator, 1);
        assert_eq!(denominator, Wide256::product(&[d1, d2, d3]));
        assert_eq!(
            primitive,
            [
                Wide256::product(&[d2, d3]),
                Wide256::product(&[d1, d3]).neg(),
                Wide256::product(&[d1, d2])
            ]
        );
    }
}

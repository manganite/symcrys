//! Square matrices and vectors of small dimension `N` (1 to 3 for determinants and inverses).
//!
//! The generic part (construction, conversion from and into arrays, indexing, transposition,
//! mapping) holds for every entry type. Integer and rational entries add exact, checked
//! arithmetic: a result that does not fit is [`Error::Overflow`], and decisions (a determinant, a
//! product, unimodularity) are exact for every 64-bit input.
//!
//! Determinants and inverses exist for `N` from 1 to 3; another `N` is refused when the program is
//! built (`cargo check` alone does not evaluate the check):
//!
//! ```compile_fail
//! let m = symcrys_next::math::Matrix::<i64, 4>::identity();
//! let _ = m.det();
//! ```

use std::ops::{Index, IndexMut, Neg};

use super::rational::Rational;
use super::wide::Wide;
use crate::error::{Error, Result};

/// A square matrix of `N` rows of `N` entries.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Matrix<T, const N: usize>([[T; N]; N]);

/// A vector of `N` components.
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

    /// Entry `(i, j)`, or `None` outside the matrix.
    #[must_use]
    pub fn get(&self, i: usize, j: usize) -> Option<T> {
        self.0.get(i)?.get(j).copied()
    }

    /// Row `i`.
    ///
    /// # Panics
    ///
    /// For `i >= N`.
    #[must_use]
    pub fn row(&self, i: usize) -> Vector<T, N> {
        Vector(self.0[i])
    }

    /// Column `j`.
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

    /// The matrix of `f` applied to every entry.
    #[must_use]
    pub fn map<U>(&self, f: impl Fn(T) -> U) -> Matrix<U, N> {
        Matrix(self.0.map(|row| row.map(&f)))
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for i64 {}
    impl Sealed for super::Rational {}
}

/// The entry types of matrices and vectors with arithmetic: `i64` and [`Rational`].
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

    /// Component `i`, or `None` outside the vector.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<T> {
        self.0.get(i).copied()
    }

    /// The vector of `f` applied to every component.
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
fn permutations(k: usize) -> &'static [([usize; 3], bool)] {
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

/// Refuses, at compile time, a dimension without determinant and inverse.
const fn assert_small<const N: usize>() {
    const {
        assert!(
            N >= 1 && N <= 3,
            "determinants and inverses are for N from 1 to 3"
        );
    };
}

/// The exact determinant of the `k × k` matrix `entry(r, c)` of 64-bit integers (`k <= 3`).
fn leibniz(k: usize, entry: impl Fn(usize, usize) -> i64) -> Wide {
    permutations(k)
        .iter()
        .fold(Wide::ZERO, |sum, &(sigma, odd)| {
            let mut factors = [0_i64; 3];
            for r in 0..k {
                factors[r] = entry(r, sigma[r]);
            }
            let term = Wide::product(&factors[..k]);
            sum.add(if odd { term.neg() } else { term })
        })
}

/// Below this magnitude, products stay below 2⁶², so that an `i128` holds any sum of them.
const SMALL: u64 = 1 << 31;

/// The value as an `i64` of magnitude below 2⁶³, if it is one.
fn to_i64(v: i128) -> Option<i64> {
    i64::try_from(v).ok().filter(|&v| v != i64::MIN)
}

/// The exact dot product of integer vectors, as an `i64` of magnitude below 2⁶³ if it is one.
fn dot_i64<const N: usize>(a: &[i64; N], b: &[i64; N]) -> Option<i64> {
    let small = |v: &[i64; N]| v.iter().all(|x| x.unsigned_abs() < SMALL);
    if small(a) && small(b) {
        return to_i64(a.iter().zip(b).map(|(&x, &y)| i128::from(x * y)).sum());
    }
    a.iter()
        .zip(b)
        .fold(Wide::ZERO, |sum, (&x, &y)| sum.add(Wide::product(&[x, y])))
        .to_i64()
}

impl<const N: usize> Matrix<i64, N> {
    /// The exact product `self · other`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when an entry does not fit.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        let columns: [[i64; N]; N] = other.transpose().0;
        let mut out = [[0; N]; N];
        for (row, out_row) in self.0.iter().zip(&mut out) {
            for (column, entry) in columns.iter().zip(out_row.iter_mut()) {
                *entry = dot_i64(row, column).ok_or(Error::Overflow {
                    operation: "integer matrix product",
                })?;
            }
        }
        Ok(Self(out))
    }

    /// The exact image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_apply(&self, v: &Vector<i64, N>) -> Result<Vector<i64, N>> {
        let mut out = [0; N];
        for (row, component) in self.0.iter().zip(&mut out) {
            *component = dot_i64(row, &v.0).ok_or(Error::Overflow {
                operation: "integer matrix application",
            })?;
        }
        Ok(Vector(out))
    }

    /// The exact trace.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit.
    pub fn trace(&self) -> Result<i64> {
        (0..N)
            .fold(Wide::ZERO, |sum, i| sum.add(Wide::product(&[self.0[i][i]])))
            .to_i64()
            .ok_or(Error::Overflow {
                operation: "integer matrix trace",
            })
    }

    fn det_wide(&self) -> Wide {
        assert_small::<N>();
        leibniz(N, |r, c| self.0[r][c])
    }

    /// The exact determinant.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit; [`Matrix::is_unimodular`] decides for every input.
    pub fn det(&self) -> Result<i64> {
        self.det_wide().to_i64().ok_or(Error::Overflow {
            operation: "integer determinant",
        })
    }

    /// Whether the determinant is `1` or `-1`, decided exactly for every input.
    #[must_use]
    pub fn is_unimodular(&self) -> bool {
        matches!(self.det_wide().to_i64(), Some(1 | -1))
    }

    /// The cofactor of entry `(i, j)` (`N <= 3`, so it fits in `i128`).
    fn cofactor(&self, i: usize, j: usize) -> i128 {
        let skip = |k: usize, removed: usize| if k < removed { k } else { k + 1 };
        let minor = leibniz(N - 1, |r, c| self.0[skip(r, i)][skip(c, j)])
            .to_i128()
            .expect("a minor of order 2 or less of 64-bit integers fits in i128");
        if (i + j).is_multiple_of(2) {
            minor
        } else {
            -minor
        }
    }

    /// The exact inverse, rational.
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
        let det = self.det_wide();
        if det.is_zero() {
            return Err(Error::Singular {
                operation: "integer matrix inverse",
            });
        }
        let mut out = [[Rational::ZERO; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                let cofactor = Wide::from_i128(self.cofactor(j, i));
                *entry = Rational::from_wide(cofactor, det, "integer matrix inverse")?;
            }
        }
        Ok(Matrix(out))
    }

    /// The exact inverse of a unimodular matrix, an integer matrix.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] when the matrix is not unimodular (its inverse is not integral or does
    /// not exist); [`Error::Overflow`] when an entry does not fit.
    ///
    /// # Panics
    ///
    /// Never: the cofactors of a matrix of order 3 or less of 64-bit integers fit in `i128`.
    pub fn unimodular_inverse(&self) -> Result<Self> {
        let det = match self.det_wide().to_i64() {
            Some(d @ (1 | -1)) => i128::from(d),
            _ => {
                return Err(Error::Singular {
                    operation: "unimodular inverse",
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
                        operation: "unimodular inverse",
                    })?;
            }
        }
        Ok(Self(out))
    }

    /// The same matrix with rational entries.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for an entry `i64::MIN`.
    pub fn to_rational(&self) -> Result<Matrix<Rational, N>> {
        let mut out = [[Rational::ZERO; N]; N];
        for (row, out_row) in self.0.iter().zip(&mut out) {
            for (&x, entry) in row.iter().zip(out_row.iter_mut()) {
                *entry = Rational::integer(x)?;
            }
        }
        Ok(Matrix(out))
    }
}

impl<const N: usize> Vector<i64, N> {
    /// The exact dot product.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when it does not fit.
    pub fn dot(&self, other: &Self) -> Result<i64> {
        dot_i64(&self.0, &other.0).ok_or(Error::Overflow {
            operation: "integer dot product",
        })
    }

    /// The exact sum.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        let mut out = [0; N];
        for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
            *o = a
                .checked_add(b)
                .filter(|&v| v != i64::MIN)
                .ok_or(Error::Overflow {
                    operation: "integer vector addition",
                })?;
        }
        Ok(Self(out))
    }

    /// The exact difference.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        let mut out = [0; N];
        for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
            *o = a
                .checked_sub(b)
                .filter(|&v| v != i64::MIN)
                .ok_or(Error::Overflow {
                    operation: "integer vector subtraction",
                })?;
        }
        Ok(Self(out))
    }

    /// The negated vector.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for a component `i64::MIN`.
    pub fn checked_neg(&self) -> Result<Self> {
        Self::zero().checked_sub(self)
    }

    /// The same vector with rational components.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for a component `i64::MIN`.
    pub fn to_rational(&self) -> Result<Vector<Rational, N>> {
        let mut out = [Rational::ZERO; N];
        for (o, &x) in out.iter_mut().zip(&self.0) {
            *o = Rational::integer(x)?;
        }
        Ok(Vector(out))
    }
}

impl<const N: usize> Matrix<Rational, N> {
    /// The exact product `self · other`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when an entry, or a value on the way to it, does not fit.
    pub fn checked_mul(&self, other: &Self) -> Result<Self> {
        let mut out = [[Rational::ZERO; N]; N];
        for (row, out_row) in self.0.iter().zip(&mut out) {
            for (j, entry) in out_row.iter_mut().enumerate() {
                *entry = dot_rational(row, &other.column(j).0, "rational matrix product")?;
            }
        }
        Ok(Self(out))
    }

    /// The exact image `self · v`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component, or a value on the way to it, does not fit.
    pub fn checked_apply(&self, v: &Vector<Rational, N>) -> Result<Vector<Rational, N>> {
        let mut out = [Rational::ZERO; N];
        for (row, component) in self.0.iter().zip(&mut out) {
            *component = dot_rational(row, &v.0, "rational matrix application")?;
        }
        Ok(Vector(out))
    }

    /// The integer matrix `K` whose row `i` is row `i` of `self` times `L[i]`, the least common
    /// multiple of the denominators of that row, with the multipliers `L`.
    fn scaled_to_integers(&self, operation: &'static str) -> Result<(Matrix<i64, N>, [i64; N])> {
        let overflow = || Error::Overflow { operation };
        let mut k = [[0_i64; N]; N];
        let mut l = [1_i64; N];
        for ((row, k_row), l) in self.0.iter().zip(&mut k).zip(&mut l) {
            for x in row {
                let d = x.denom();
                let g = gcd_i64(*l, d);
                *l = (*l / g)
                    .checked_mul(d)
                    .filter(|&v| v != i64::MIN)
                    .ok_or_else(overflow)?;
            }
            for (x, entry) in row.iter().zip(k_row.iter_mut()) {
                *entry = x
                    .numer()
                    .checked_mul(*l / x.denom())
                    .filter(|&v| v != i64::MIN)
                    .ok_or_else(overflow)?;
            }
        }
        Ok((Matrix(k), l))
    }

    /// The exact determinant: `det K / (L₀ · … · L_{N-1})`, where row `i` of the integer matrix
    /// `K` is row `i` of `self` times `L_i`, the least common multiple of its denominators.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when the determinant in lowest terms, a least common multiple of the
    /// denominators of a row, or an entry scaled by it does not fit.
    pub fn det(&self) -> Result<Rational> {
        let operation = "rational determinant";
        let (k, l) = self.scaled_to_integers(operation)?;
        Rational::from_wide(k.det_wide(), Wide::product(&l), operation)
    }

    /// The exact inverse: entry `(i, j)` is `C_ji(K) · L_j / det K` for the cofactors `C` of the
    /// integer matrix `K` whose row `i` is row `i` of `self` times `L_i`, the least common
    /// multiple of its denominators.
    ///
    /// # Errors
    ///
    /// [`Error::Singular`] for a zero determinant; [`Error::Overflow`] when an entry in lowest
    /// terms, a least common multiple of the denominators of a row, or an entry scaled by it does
    /// not fit.
    pub fn inverse(&self) -> Result<Self> {
        let operation = "rational matrix inverse";
        let (k, l) = self.scaled_to_integers(operation)?;
        let det = k.det_wide();
        if det.is_zero() {
            return Err(Error::Singular { operation });
        }
        let mut out = [[Rational::ZERO; N]; N];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                let numerator = Wide::from_i128(k.cofactor(j, i)).mul_i64(l[j]);
                *entry = Rational::from_wide(numerator, det, operation)?;
            }
        }
        Ok(Self(out))
    }
}

/// The greatest common divisor of positive integers.
fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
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

impl<const N: usize> Vector<Rational, N> {
    /// The exact sum.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_add(&self, other: &Self) -> Result<Self> {
        let mut out = [Rational::ZERO; N];
        for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
            *o = a.checked_add(b)?;
        }
        Ok(Self(out))
    }

    /// The exact difference.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] when a component does not fit.
    pub fn checked_sub(&self, other: &Self) -> Result<Self> {
        let mut out = [Rational::ZERO; N];
        for ((o, &a), &b) in out.iter_mut().zip(&self.0).zip(&other.0) {
            *o = a.checked_sub(b)?;
        }
        Ok(Self(out))
    }

    /// The vector modulo the integer lattice: every component in `[0, 1)`.
    #[must_use]
    pub fn fract(&self) -> Self {
        self.map(Rational::fract)
    }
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
}

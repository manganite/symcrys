//! The numbers a + b√3 with a and b exact fractions, the field ℚ(√3) in which the hexagonal axes of
//! every dimension meet a Cartesian frame: a ring for [`exact::product`](super::exact::product),
//! with the reciprocal of a number that is not zero and the inverse of a matrix.

use super::exact::BigFraction;
use super::matrix::{Ring, cofactor, leibniz};
use super::rational::Rational;

/// A number a + b√3, a and b exact fractions.
#[derive(Debug, Clone)]
pub(crate) struct Root3 {
    a: BigFraction,
    b: BigFraction,
}

impl Root3 {
    /// a + b√3.
    pub(crate) fn new(a: Rational, b: Rational) -> Self {
        Self {
            a: BigFraction::of(a),
            b: BigFraction::of(b),
        }
    }

    /// The rational number a.
    pub(crate) fn rational(a: Rational) -> Self {
        Self::new(a, Rational::ZERO)
    }

    /// The reciprocal of a number that is not zero: (a − b√3)/(a² − 3b²), whose denominator is
    /// not zero, as √3 is irrational.
    ///
    /// # Panics
    ///
    /// For zero, a fault of the caller in the crate.
    pub(crate) fn reciprocal(&self) -> Self {
        let three = BigFraction::of(Rational::from(3));
        let norm = self.a.mul(&self.a).sub(&three.mul(&self.b).mul(&self.b));
        let divide = |x: &BigFraction| x.div(&norm).expect("a number that is not zero");
        Self {
            a: divide(&self.a),
            b: divide(&self.b.negated()),
        }
    }

    /// The number as a fraction, where it is rational (b = 0).
    pub(crate) fn to_fraction(&self) -> Option<BigFraction> {
        self.b.is_zero().then(|| self.a.clone())
    }

    /// Whether the number is zero.
    pub(crate) fn is_zero(&self) -> bool {
        self.a.is_zero() && self.b.is_zero()
    }

    /// The nearest `f64`, ties to even: a rational a, or b√3 as the square root of 3b², computed
    /// exactly, with the sign of b. The entries of the bases of the hexagonal and rhombohedral
    /// axes, and of the operations of the catalogue in the Cartesian frame, are of these two kinds.
    ///
    /// # Panics
    ///
    /// For a number with a and b both not zero, which the frames of the catalogue do not give.
    pub(crate) fn to_f64(&self) -> f64 {
        if self.b.is_zero() {
            return self.a.to_f64();
        }
        assert!(
            self.a.is_zero(),
            "an entry of a frame of the catalogue is rational or a rational multiple of √3"
        );
        let three = BigFraction::of(Rational::from(3));
        let magnitude = self.b.mul(&self.b).mul(&three).sqrt_to_f64();
        if self.b.cmp_value(&BigFraction::zero()).is_lt() {
            -magnitude
        } else {
            magnitude
        }
    }
}

impl Ring for Root3 {
    fn zero() -> Self {
        Self::rational(Rational::ZERO)
    }
    fn one() -> Self {
        Self::rational(Rational::ONE)
    }
    fn plus(&self, other: &Self) -> Self {
        if other.is_zero() {
            return self.clone();
        }
        if self.is_zero() {
            return other.clone();
        }
        Self {
            a: self.a.add(&other.a),
            b: self.b.add(&other.b),
        }
    }
    fn minus(&self, other: &Self) -> Self {
        Self {
            a: self.a.sub(&other.a),
            b: self.b.sub(&other.b),
        }
    }
    /// (a + b√3)(c + d√3) = ac + 3bd + (ad + bc)√3; the terms of a part that is zero are left
    /// out, which gives the same number: the entries of the frames are mostly rational, and many
    /// are zero.
    fn times(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        if self.b.is_zero() && other.b.is_zero() {
            return Self {
                a: self.a.mul(&other.a),
                b: BigFraction::zero(),
            };
        }
        let three = BigFraction::of(Rational::from(3));
        Self {
            a: self.a.mul(&other.a).add(&three.mul(&self.b).mul(&other.b)),
            b: self.a.mul(&other.b).add(&self.b.mul(&other.a)),
        }
    }
    fn negated(&self) -> Self {
        Self {
            a: self.a.negated(),
            b: self.b.negated(),
        }
    }
}

/// The inverse of a matrix of numbers of ℚ(√3) that is not singular: its adjugate divided by its
/// determinant.
///
/// # Panics
///
/// For a singular matrix, a fault of the caller in the crate.
pub(crate) fn inverse<const N: usize>(m: &[[Root3; N]; N]) -> [[Root3; N]; N] {
    let det = leibniz(N, |r, c| m[r][c].clone());
    assert!(!det.is_zero(), "a basis is not singular");
    let reciprocal = det.reciprocal();
    // The adjugate is the transpose of the cofactors.
    std::array::from_fn(|i| {
        std::array::from_fn(|j| cofactor(N, j, i, |r, c| m[r][c].clone()).times(&reciprocal))
    })
}

#[cfg(test)]
mod tests {
    use super::{Root3, inverse};
    use crate::math::Rational;
    use crate::math::exact::product;
    use crate::math::matrix::Ring;

    fn r(n: i64, d: i64) -> Rational {
        Rational::new(n, d).unwrap()
    }

    fn same(x: &Root3, y: &Root3) -> bool {
        x.minus(y).is_zero()
    }

    #[test]
    fn a_number_times_its_reciprocal_is_one() {
        for (a, b) in [(r(1, 1), r(0, 1)), (r(0, 1), r(1, 2)), (r(-3, 4), r(5, 7))] {
            let x = Root3::new(a, b);
            assert!(same(&x.times(&x.reciprocal()), &Root3::one()));
        }
    }

    #[test]
    fn root_3_squared_is_three() {
        let root = Root3::new(Rational::ZERO, Rational::ONE);
        assert!(same(&root.times(&root), &Root3::rational(r(3, 1))));
    }

    /// The hexagonal basis of the plane, [[1, −1/2], [0, √3/2]], and its inverse
    /// [[1, √3/3], [0, 2√3/3]], in one, two and three dimensions.
    #[test]
    fn a_matrix_times_its_inverse_is_the_identity_in_every_dimension() {
        let q = |a: Rational, b: Rational| Root3::new(a, b);
        let zero = Root3::zero;
        let hexagonal2 = [
            [Root3::one(), q(r(-1, 2), Rational::ZERO)],
            [zero(), q(Rational::ZERO, r(1, 2))],
        ];
        let inverse2 = inverse(&hexagonal2);
        assert!(same(&inverse2[0][1], &q(Rational::ZERO, r(1, 3))));
        assert!(same(&inverse2[1][1], &q(Rational::ZERO, r(2, 3))));
        let check = |p: &[[Root3; 2]; 2]| {
            for (i, row) in p.iter().enumerate() {
                for (j, x) in row.iter().enumerate() {
                    let expected = if i == j { Root3::one() } else { zero() };
                    assert!(same(x, &expected));
                }
            }
        };
        check(&product(&hexagonal2, &inverse2));
        let hexagonal3 = [
            [Root3::one(), q(r(-1, 2), Rational::ZERO), zero()],
            [zero(), q(Rational::ZERO, r(1, 2)), zero()],
            [zero(), zero(), q(r(2, 1), r(1, 1))],
        ];
        let p = product(&hexagonal3, &inverse(&hexagonal3));
        for (i, row) in p.iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                let expected = if i == j { Root3::one() } else { zero() };
                assert!(same(x, &expected));
            }
        }
        let one = [[q(r(2, 1), r(1, 1))]];
        assert!(same(&product(&one, &inverse(&one))[0][0], &Root3::one()));
    }

    /// Sums and products of zero, rational numbers, multiples of √3 and numbers of both parts, each
    /// pair compared with the formulas (a + c) + (b + d)√3 and ac + 3bd + (ad + bc)√3 in exact
    /// fractions.
    #[test]
    fn sums_and_products_are_those_of_the_formulas_for_every_kind_of_number() {
        use crate::math::exact::BigFraction;
        let numbers = [
            (r(0, 1), r(0, 1)),
            (r(1, 1), r(0, 1)),
            (r(-3, 4), r(0, 1)),
            (r(0, 1), r(1, 2)),
            (r(0, 1), r(-2, 3)),
            (r(5, 7), r(-1, 2)),
        ];
        let three = BigFraction::of(r(3, 1));
        for &(a, b) in &numbers {
            for &(c, d) in &numbers {
                let (x, y) = (Root3::new(a, b), Root3::new(c, d));
                let [a, b, c, d] = [a, b, c, d].map(BigFraction::of);
                let sum = Root3 {
                    a: a.add(&c),
                    b: b.add(&d),
                };
                let product = Root3 {
                    a: a.mul(&c).add(&three.mul(&b).mul(&d)),
                    b: a.mul(&d).add(&b.mul(&c)),
                };
                assert!(same(&x.plus(&y), &sum), "{x:?} + {y:?}");
                assert!(same(&x.times(&y), &product), "{x:?} · {y:?}");
            }
        }
    }

    #[test]
    fn a_multiple_of_root_3_is_correctly_rounded_with_its_sign() {
        assert_eq!(
            Root3::new(Rational::ZERO, r(1, 2)).to_f64(),
            3.0_f64.sqrt() / 2.0
        );
        assert_eq!(
            Root3::new(Rational::ZERO, r(-1, 3)).to_f64(),
            -(3.0_f64.sqrt() / 3.0)
        );
        assert_eq!(Root3::rational(r(-1, 2)).to_f64(), -0.5);
    }
}

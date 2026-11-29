//! Integer and rational matrices are exact: products, images, determinants and inverses equal
//! the exact values, decisions (unimodularity) hold for every 64-bit input, and results out of
//! range are errors, never panics or wrapped values.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::math::{Matrix, Rational, Vector};

/// Integers of every size, as for the rationals: small, products near the range, any, the ends.
fn integer() -> impl Strategy<Value = i64> + Clone {
    prop_oneof![
        3 => -(1_i64 << 10)..=(1 << 10),
        3 => -(1_i64 << 40)..=(1 << 40),
        2 => any::<i64>(),
        1 => prop::sample::select(vec![i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX]),
    ]
}

fn matrix(entries: impl Strategy<Value = i64> + Clone) -> impl Strategy<Value = [[i64; 3]; 3]> {
    prop::array::uniform3(prop::array::uniform3(entries))
}

/// The determinant by the Leibniz formula in i128; exact for entries up to 2⁴⁰ in magnitude.
fn det_i128(m: &[[i64; 3]; 3]) -> i128 {
    let e = |r: usize, c: usize| i128::from(m[r][c]);
    e(0, 0) * (e(1, 1) * e(2, 2) - e(1, 2) * e(2, 1))
        - e(0, 1) * (e(1, 0) * e(2, 2) - e(1, 2) * e(2, 0))
        + e(0, 2) * (e(1, 0) * e(2, 1) - e(1, 1) * e(2, 0))
}

/// The determinant modulo the prime `p`, by Gaussian elimination: independent of the Leibniz
/// formula and of any wide arithmetic.
fn det_mod(m: &[[i64; 3]; 3], p: u64) -> u64 {
    let p128 = u128::from(p);
    let to_mod = |x: i64| u64::try_from(i128::from(x).rem_euclid(i128::from(p))).unwrap();
    let mut a = m.map(|row| row.map(to_mod));
    let pow = |mut b: u64, mut e: u64| {
        let mut r = 1_u64;
        while e > 0 {
            if e & 1 == 1 {
                r = u64::try_from(u128::from(r) * u128::from(b) % p128).unwrap();
            }
            b = u64::try_from(u128::from(b) * u128::from(b) % p128).unwrap();
            e >>= 1;
        }
        r
    };
    let mut det = 1_u64;
    for c in 0..3 {
        let Some(pivot) = (c..3).find(|&r| a[r][c] != 0) else {
            return 0;
        };
        if pivot != c {
            a.swap(pivot, c);
            det = (p - det) % p;
        }
        det = u64::try_from(u128::from(det) * u128::from(a[c][c]) % p128).unwrap();
        let inv = pow(a[c][c], p - 2);
        for r in c + 1..3 {
            let f = u128::from(a[r][c]) * u128::from(inv) % p128;
            for k in c..3 {
                let sub = f * u128::from(a[c][k]) % p128;
                a[r][k] = u64::try_from((u128::from(a[r][k]) + p128 - sub) % p128).unwrap();
            }
        }
    }
    det
}

const PRIMES: [u64; 3] = [(1 << 61) - 1, 1_000_000_007, 998_244_353];

fn to_mod(x: i64, p: u64) -> u64 {
    u64::try_from(i128::from(x).rem_euclid(i128::from(p))).unwrap()
}

/// A unimodular matrix: a product of shears with the given multipliers and a signed permutation,
/// so that its entries can be huge while its determinant is ±1.
fn unimodular() -> impl Strategy<Value = Matrix<i64, 3>> {
    (
        prop::collection::vec((0_usize..3, 0_usize..3, integer()), 1..6),
        prop::sample::select(vec![
            [0, 1, 2],
            [1, 2, 0],
            [2, 0, 1],
            [0, 2, 1],
            [2, 1, 0],
            [1, 0, 2],
        ]),
        prop::array::uniform3(prop::bool::ANY),
    )
        .prop_filter_map("product in range", |(shears, perm, signs)| {
            let mut m = Matrix::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| {
                    if perm[i] == j {
                        if signs[i] { -1 } else { 1 }
                    } else {
                        0
                    }
                })
            }));
            for (i, j, k) in shears {
                if i == j {
                    continue;
                }
                let mut s = Matrix::<i64, 3>::identity().rows().to_owned();
                s[i][j] = k;
                m = Matrix::new(s).checked_mul(&m).ok()?;
            }
            Some(m)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn determinants_of_entries_up_to_2_pow_40_are_exact(m in matrix(-(1_i64 << 40)..=(1 << 40))) {
        let exact = det_i128(&m);
        match Matrix::new(m).det() {
            Ok(d) => prop_assert_eq!(i128::from(d), exact),
            Err(Error::Overflow { .. }) => prop_assert!(exact.unsigned_abs() >= 1 << 63),
            Err(e) => prop_assert!(false, "{e}"),
        }
        prop_assert_eq!(Matrix::new(m).is_unimodular(), exact.abs() == 1);
    }

    #[test]
    fn determinants_of_any_entries_agree_modulo_primes(m in matrix(integer())) {
        if let Ok(d) = Matrix::new(m).det() {
            for p in PRIMES {
                prop_assert_eq!(to_mod(d, p), det_mod(&m, p), "modulo {}", p);
            }
            prop_assert_eq!(Matrix::new(m).is_unimodular(), d.abs() == 1);
        } else {
            // An overflow is never a determinant ±1.
            prop_assert!(!Matrix::new(m).is_unimodular());
        }
    }

    #[test]
    fn unimodular_matrices_are_recognised_and_inverted_exactly(u in unimodular()) {
        prop_assert!(u.is_unimodular());
        prop_assert!(matches!(u.det(), Ok(1 | -1)));
        match u.unimodular_inverse() {
            Ok(inv) => {
                prop_assert_eq!(u.checked_mul(&inv), Ok(Matrix::identity()));
                prop_assert_eq!(inv.checked_mul(&u), Ok(Matrix::identity()));
            }
            Err(Error::Overflow { .. }) => {}
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn products_and_images_are_exact_and_associative(
        a in matrix(integer()),
        b in matrix(integer()),
        v in prop::array::uniform3(integer()),
    ) {
        let (a, b, v) = (Matrix::new(a), Matrix::new(b), Vector::new(v));
        if let Ok(ab) = a.checked_mul(&b) {
            for p in PRIMES {
                for i in 0..3 {
                    for j in 0..3 {
                        let expected = (0..3).fold(0_u128, |s, k| {
                            (s + u128::from(to_mod(a[(i, k)], p)) * u128::from(to_mod(b[(k, j)], p)))
                                % u128::from(p)
                        });
                        prop_assert_eq!(u128::from(to_mod(ab[(i, j)], p)), expected);
                    }
                }
            }
            if let (Ok(left), Ok(bv)) = (ab.checked_apply(&v), b.checked_apply(&v))
                && let Ok(right) = a.checked_apply(&bv)
            {
                prop_assert_eq!(left, right);
            }
        }
    }

    #[test]
    fn inverses_of_small_matrices_are_exact(m in matrix(-(1_i64 << 10)..=(1 << 10))) {
        let m = Matrix::new(m);
        match m.inverse() {
            Ok(inv) => {
                let r = m.to_rational().unwrap();
                prop_assert_eq!(r.checked_mul(&inv), Ok(Matrix::identity()));
                prop_assert_eq!(inv.checked_mul(&r), Ok(Matrix::identity()));
                prop_assert_eq!(inv.inverse(), Ok(r));
                let det = Rational::try_from(m.det().unwrap()).unwrap();
                prop_assert_eq!(inv.det().and_then(|d| d.checked_mul(det)), Ok(Rational::ONE));
            }
            Err(Error::Singular { .. }) => prop_assert_eq!(m.det(), Ok(0)),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn determinants_multiply(a in matrix(-(1_i64 << 10)..=(1 << 10)), b in matrix(-(1_i64 << 10)..=(1 << 10))) {
        let (a, b) = (Matrix::new(a), Matrix::new(b));
        let ab = a.checked_mul(&b).unwrap();
        prop_assert_eq!(
            i128::from(ab.det().unwrap()),
            i128::from(a.det().unwrap()) * i128::from(b.det().unwrap())
        );
    }
}

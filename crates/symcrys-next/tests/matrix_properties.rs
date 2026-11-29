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
        2 => -(1_i64 << 32)..=(1 << 32),
        2 => -(1_i64 << 40)..=(1 << 40),
        2 => any::<i64>(),
        2 => prop::sample::select(vec![
            i64::MIN, i64::MIN + 1, -(1 << 31), -(1 << 31) + 1, -(1 << 30), -1, 0, 1, 1 << 30,
            (1 << 31) - 1, 1 << 31, i64::MAX - 1, i64::MAX,
        ]),
    ]
}

/// Distinct primes below 2³⁰.
const LARGE_PRIMES: [i64; 8] = [
    1_073_741_789,
    1_073_741_783,
    1_073_741_741,
    1_073_741_723,
    1_073_741_719,
    1_073_741_717,
    1_073_741_689,
    1_073_741_671,
];

/// Unimodular matrices with entries below 2²: products of a few shears by -1, 0 or 1.
fn small_unimodular() -> impl Strategy<Value = Matrix<i64, 3>> {
    prop::collection::vec((0_usize..3, 0_usize..3, -1_i64..=1), 0..4).prop_map(|shears| {
        shears.into_iter().fold(Matrix::identity(), |m, (i, j, k)| {
            let mut s = Matrix::<i64, 3>::identity();
            if i != j {
                s[(i, j)] = k;
            }
            s.checked_mul(&m).unwrap()
        })
    })
}

/// Rationals of every size, with denominators up to the end of the range.
fn rational() -> impl Strategy<Value = Rational> {
    (
        integer(),
        prop_oneof![
            1_i64..=1000,
            (1_i64 << 61)..=i64::MAX,
            Just(i64::MAX),
            Just((1 << 61) - 1)
        ],
    )
        .prop_filter_map("in range", |(n, d)| Rational::new(n, d).ok())
}

fn gcd128(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// An exact fraction of i128, reduced, with a positive denominator.
type Fraction = (i128, i128);

fn reduce((n, d): Fraction) -> Fraction {
    let g = gcd128(n, d).max(1) * d.signum();
    (n / g, d / g)
}

fn add(a: Fraction, b: Fraction) -> Fraction {
    reduce((a.0 * b.1 + b.0 * a.1, a.1 * b.1))
}

fn mul(a: Fraction, b: Fraction) -> Fraction {
    reduce((a.0 * b.0, a.1 * b.1))
}

fn to_rational((n, d): Fraction) -> Option<Rational> {
    let fits = |x: i128| x.abs() <= i128::from(i64::MAX);
    (fits(n) && fits(d))
        .then(|| Rational::new(i64::try_from(n).unwrap(), i64::try_from(d).unwrap()).unwrap())
}

/// The determinant of the `k × k` matrix `e(r, c)` of fractions (`k <= 3`), by the Leibniz
/// formula, reduced at every step. For numerators up to 2²⁰ and denominators up to 30, every
/// intermediate value fits in i128.
fn det_of(k: usize, e: &dyn Fn(usize, usize) -> Fraction) -> Fraction {
    let perms: &[(&[usize], i128)] = match k {
        1 => &[(&[0], 1)],
        2 => &[(&[0, 1], 1), (&[1, 0], -1)],
        _ => &[
            (&[0, 1, 2], 1),
            (&[1, 2, 0], 1),
            (&[2, 0, 1], 1),
            (&[0, 2, 1], -1),
            (&[2, 1, 0], -1),
            (&[1, 0, 2], -1),
        ],
    };
    perms.iter().fold((0, 1), |sum, (sigma, sign)| {
        let term = sigma
            .iter()
            .enumerate()
            .fold((*sign, 1), |t, (r, &c)| mul(t, e(r, c)));
        add(sum, term)
    })
}

fn fraction(x: Rational) -> Fraction {
    (i128::from(x.numer()), i128::from(x.denom()))
}

/// The exact determinant, or `None` when it does not fit the range of `Rational`.
fn det_fraction(m: &Matrix<Rational, 3>) -> Option<Rational> {
    to_rational(det_of(3, &|r, c| fraction(m[(r, c)])))
}

/// The exact inverse: `Err(true)` for a singular matrix, `Err(false)` when an entry does not fit.
fn inverse_fraction(m: &Matrix<Rational, 3>) -> Result<Matrix<Rational, 3>, bool> {
    let det = det_of(3, &|r, c| fraction(m[(r, c)]));
    if det.0 == 0 {
        return Err(true);
    }
    let skip = |k: usize, removed: usize| if k < removed { k } else { k + 1 };
    let mut out = [[Rational::ZERO; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, entry) in row.iter_mut().enumerate() {
            let minor = det_of(2, &|r, c| fraction(m[(skip(r, j), skip(c, i))]));
            let sign = if (i + j) % 2 == 0 { 1 } else { -1 };
            *entry =
                to_rational(mul((sign * minor.0 * det.1, minor.1), (1, det.0))).ok_or(false)?;
        }
    }
    Ok(Matrix::new(out))
}

/// The exact dot product as an i128, or `None` when it is beyond i128 and so beyond i64.
fn dot_exact(a: [i64; 3], b: [i64; 3]) -> Option<i128> {
    a.iter().zip(b).try_fold(0_i128, |s, (&x, y)| {
        s.checked_add(i128::from(x) * i128::from(y))
    })
}

/// The value of `exact` as a result of the crate: in range, or an overflow.
fn as_result(exact: Option<i128>) -> Option<i64> {
    i64::try_from(exact?).ok().filter(|&v| v != i64::MIN)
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
    let multiplier = prop_oneof![-(1_i64 << 20)..=(1 << 20), integer()];
    (
        prop::collection::vec((0_usize..3, 0_usize..3, multiplier), 1..6),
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
            // An overflow is never a determinant ±1, and only possible where Hadamard's bound,
            // the product of the lengths of the rows, reaches 2⁶³ (with a margin for rounding).
            prop_assert!(!Matrix::new(m).is_unimodular());
            #[allow(clippy::cast_precision_loss)]
            let bound: f64 = m.iter().map(|row| row.iter().map(|&x| (x as f64).powi(2)).sum::<f64>().sqrt()).product();
            prop_assert!(bound * 1.000_001 >= 2_f64.powi(63), "overflow below Hadamard's bound {bound:e}");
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
    fn products_images_and_dot_products_are_exact_or_overflow(
        a in matrix(integer()),
        b in matrix(integer()),
        v in prop::array::uniform3(integer()),
    ) {
        let (ma, mb, mv) = (Matrix::new(a), Matrix::new(b), Vector::new(v));
        let columns = mb.transpose();
        let exact: Option<[[i64; 3]; 3]> = (0..3)
            .map(|i| (0..3).map(|j| as_result(dot_exact(a[i], *columns.rows().get(j)?))).collect::<Option<Vec<_>>>())
            .collect::<Option<Vec<_>>>()
            .map(|rows| std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j])));
        prop_assert_eq!(ma.checked_mul(&mb).ok().map(<[[i64; 3]; 3]>::from), exact);
        let image: Option<[i64; 3]> = (0..3)
            .map(|i| as_result(dot_exact(a[i], v)))
            .collect::<Option<Vec<_>>>()
            .map(|c| [c[0], c[1], c[2]]);
        prop_assert_eq!(ma.checked_apply(&mv).ok().map(<[i64; 3]>::from), image);
        prop_assert_eq!(Vector::new(a[0]).dot(&mv).ok(), as_result(dot_exact(a[0], v)));
        if let Ok(ab) = ma.checked_mul(&mb)
            && let (Ok(left), Ok(bv)) = (ab.checked_apply(&mv), mb.checked_apply(&mv))
            && let Ok(right) = ma.checked_apply(&bv)
        {
            prop_assert_eq!(left, right);
        }
    }

    #[test]
    fn rational_inverses_of_integer_matrices_equal_the_integer_inverses(m in matrix(-(1_i64 << 31)..=(1 << 31))) {
        let m = Matrix::new(m);
        let rational = m.to_rational().unwrap().inverse();
        match (m.inverse(), rational) {
            (Ok(a), Ok(b)) => prop_assert_eq!(a, b),
            (Err(Error::Singular { .. }), Err(Error::Singular { .. }))
            | (Err(Error::Overflow { .. }), Err(Error::Overflow { .. })) => {}
            (a, b) => prop_assert!(false, "integer {a:?}, rational {b:?}"),
        }
    }

    #[test]
    fn rational_determinants_and_inverses_equal_an_exact_fraction_oracle(
        entries in prop::array::uniform3(prop::array::uniform3((-(1_i64 << 20)..=(1 << 20), 1_i64..=30))),
    ) {
        let m = Matrix::new(entries.map(|row| row.map(|(n, d)| Rational::new(n, d).unwrap())));
        let exact = det_fraction(&m);
        match (m.det(), exact) {
            (Ok(d), Some(e)) => prop_assert_eq!(d, e),
            (Err(Error::Overflow { .. }), None) => {}
            (got, e) => prop_assert!(false, "{got:?}, exact {e:?}"),
        }
        match (m.inverse(), inverse_fraction(&m)) {
            (Ok(inv), Ok(exact)) => {
                prop_assert_eq!(inv, exact);
                prop_assert_eq!(inv.inverse(), Ok(m));
            }
            (Err(Error::Singular { .. }), Err(true)) | (Err(Error::Overflow { .. }), Err(false)) => {}
            (got, exact) => prop_assert!(false, "{got:?}, exact {exact:?}"),
        }
    }

    #[test]
    fn triangular_matrices_with_any_entries_have_the_product_of_their_diagonal(
        entries in prop::array::uniform3(prop::array::uniform3(rational())),
        zero_on_diagonal in prop::option::of(0_usize..3),
    ) {
        let mut rows = entries;
        for (i, row) in rows.iter_mut().enumerate() {
            for entry in &mut row[..i] {
                *entry = Rational::ZERO;
            }
        }
        if let Some(k) = zero_on_diagonal {
            rows[k][k] = Rational::ZERO;
        }
        let m = Matrix::new(rows);
        let diagonal = rows[0][0]
            .checked_mul(rows[1][1])
            .and_then(|p| p.checked_mul(rows[2][2]));
        if zero_on_diagonal.is_some() {
            prop_assert_eq!(m.det(), Ok(Rational::ZERO));
            let singular = matches!(m.inverse(), Err(Error::Singular { .. }));
            prop_assert!(singular, "{:?}", m.inverse());
        } else {
            if let Ok(d) = diagonal {
                prop_assert_eq!(m.det(), Ok(d));
            }
            // The inverse is upper triangular with the reciprocals on its diagonal.
            if let Ok(inv) = m.inverse() {
                for i in 0..3 {
                    prop_assert_eq!(inv[(i, i)].checked_mul(rows[i][i]), Ok(Rational::ONE));
                    for j in 0..i {
                        prop_assert_eq!(inv[(i, j)], Rational::ZERO);
                    }
                }
                prop_assert_eq!(inv.inverse(), Ok(m));
            }
        }
    }

    #[test]
    fn scaled_unimodular_matrices_invert_exactly_in_wide_integers(
        u in small_unimodular().prop_filter("a row with two non-zero entries", |u| {
            (0..3).any(|i| u.row(i).components().iter().filter(|&&x| x != 0).count() >= 2)
        }),
        p in prop::sample::subsequence(LARGE_PRIMES.to_vec(), 3).prop_shuffle(),
        q in prop::array::uniform3((1_i64 << 28)..(1 << 31)),
    ) {
        // M = diag(1/q) · U · diag(1/p) for distinct primes p: a row of U with two non-zero entries
        // has denominators q_i·p_a and q_i·p_b, whose least common multiple is above 2⁸⁸, beyond
        // i64, so that the wide path computes M⁻¹ = diag(p) · U⁻¹ · diag(q). The determinant
        // ±1/(q₀q₁q₂ · p₀p₁p₂) has a denominator above 2¹⁶⁸ and does not fit.
        let r = |n: i64, d: i64| Rational::new(n, d).unwrap();
        let m: Matrix<Rational, 3> =
            Matrix::new(std::array::from_fn(|i| std::array::from_fn(|j| r(u[(i, j)], q[i] * p[j]))));
        let u_inv = u.unimodular_inverse().unwrap();
        let expected: Option<Vec<Rational>> = (0..9)
            .map(|k| {
                let (i, j) = (k / 3, k % 3);
                let v = i128::from(p[i]) * i128::from(u_inv[(i, j)]) * i128::from(q[j]);
                i64::try_from(v).ok().and_then(|v| Rational::integer(v).ok())
            })
            .collect();
        match (m.inverse(), expected) {
            (Ok(inv), Some(e)) => {
                prop_assert_eq!(inv, Matrix::new(std::array::from_fn(|i| std::array::from_fn(|j| e[3 * i + j]))));
            }
            (Err(Error::Overflow { .. }), None) => {}
            (got, e) => prop_assert!(false, "{got:?}, expected {e:?}"),
        }
        let overflow = matches!(m.det(), Err(Error::Overflow { .. }));
        prop_assert!(overflow, "{:?}", m.det());
    }

    #[test]
    fn singular_matrices_with_any_entries_are_singular(
        first in prop::array::uniform3(rational()),
        third in prop::array::uniform3(rational()),
        k in -3_i32..=3,
    ) {
        let Ok(second) = first
            .iter()
            .map(|x| x.checked_mul(Rational::from(k)))
            .collect::<Result<Vec<_>, _>>()
        else {
            return Ok(());
        };
        let m = Matrix::new([first, [second[0], second[1], second[2]], third]);
        prop_assert_eq!(m.det(), Ok(Rational::ZERO));
        let singular = matches!(m.inverse(), Err(Error::Singular { .. }));
        prop_assert!(singular, "{:?}", m.inverse());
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

#[test]
fn the_cases_found_in_review_are_exact() {
    // Three products near 2⁶² exceed i64 together.
    let x = (1_i64 << 31) - 1;
    assert!(matches!(
        Vector::new([x, x, x]).dot(&Vector::new([x, x, x])),
        Err(Error::Overflow { .. })
    ));
    // A dot product of exactly -2⁶³ is out of range.
    assert!(matches!(
        Vector::new([-x, -x, -65537]).dot(&Vector::new([x, x, 131_070])),
        Err(Error::Overflow { .. })
    ));
    // An inverse that fits, whose Gauss–Jordan intermediate values do not.
    let m = Matrix::new([
        [1, 384_365_263, -2_665_237],
        [-31, 0, -4574],
        [-63, 587_765, 1],
    ]);
    assert_eq!(m.det(), Ok(159_336_590_461_324));
    assert_eq!(m.to_rational().unwrap().inverse(), m.inverse());
    assert!(m.inverse().is_ok());
    // Determinants and inverses beyond i64 whose entries fit.
    let d = Matrix::new([[1_i64 << 32, 0], [0, 1 << 32]]);
    assert!(d.to_rational().unwrap().inverse().is_ok());
    let tiny = Rational::new(1, 1 << 62).unwrap();
    let big = Matrix::new([[1_i64 << 62, 0, 0], [0, 1 << 62, 0], [0, 0, 1 << 62]]);
    assert_eq!(
        big.inverse(),
        Ok(Matrix::new([
            [tiny, Rational::ZERO, Rational::ZERO],
            [Rational::ZERO, tiny, Rational::ZERO],
            [Rational::ZERO, Rational::ZERO, tiny]
        ]))
    );
    // Rational matrices whose row scaling is huge but whose results fit (second review).
    let r = |n, d| Rational::new(n, d).unwrap();
    let z = Rational::ZERO;
    let half = r(1, 2);
    let max = Rational::integer(i64::MAX).unwrap();
    assert_eq!(Matrix::new([[half, max], [z, z]]).det(), Ok(z));
    assert!(matches!(
        Matrix::new([[half, max], [z, z]]).inverse(),
        Err(Error::Singular { .. })
    ));
    let m = Matrix::new([[max, half], [z, half]]);
    assert_eq!(m.det(), Ok(r(i64::MAX, 2)));
    assert_eq!(
        m.inverse(),
        Ok(Matrix::new([
            [r(1, i64::MAX), r(-1, i64::MAX)],
            [z, r(2, 1)]
        ]))
    );
    let m = Matrix::new([
        [r(1, (1 << 61) - 1), r(1, 1_000_000_007)],
        [z, Rational::ONE],
    ]);
    assert_eq!(m.det(), Ok(r(1, (1 << 61) - 1)));
    assert_eq!(m.inverse().and_then(|inv| inv.inverse()), Ok(m));
    // A singular matrix is singular, also with entries whose products do not fit.
    let s = Matrix::new([[1_i64 << 40, 0, 0], [0, 1 << 40, 0], [0, 0, 0]]);
    assert!(matches!(
        s.to_rational().unwrap().inverse(),
        Err(Error::Singular { .. })
    ));
    assert!(matches!(s.inverse(), Err(Error::Singular { .. })));
}

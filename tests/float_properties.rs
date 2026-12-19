//! Floating-point matrices and vectors give finite results or refuse, the same bits for inputs
//! that differ by a power of two, the exact value where it is representable, and the correctly
//! rounded quotient of exact integers.

#![allow(clippy::float_cmp)] // exact comparisons are the point of these tests

use proptest::prelude::*;
use symcrys::{Error, Matrix, Rational, Vector};

/// `2^k` for `k` from -1022 to 1023, exactly.
fn pow2(k: i32) -> f64 {
    f64::from_bits(u64::try_from(k + 1023).unwrap() << 52)
}

/// Floats of moderate size, so that scaling by `2^k` for `|k| <= 500` stays normal.
fn moderate() -> impl Strategy<Value = f64> + Clone {
    prop_oneof![
        -1e3..1e3_f64,
        (-1e3..1e3_f64).prop_map(|x| x * 1e-20),
        (-100_i32..=100).prop_map(f64::from),
    ]
}

/// Any finite float, the ends of the range and subnormal numbers included.
fn any_finite() -> impl Strategy<Value = f64> + Clone {
    prop_oneof![
        3 => moderate(),
        2 => any::<f64>().prop_filter("finite", |x| x.is_finite()),
        1 => prop::sample::select(vec![
            0.0, -0.0, f64::MAX, -f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1), -f64::from_bits(1), 1e300, 1e-300,
        ]),
    ]
}

/// Zero or a number of magnitude from 2⁻²⁰⁰ to 2²⁰⁰, so that entries of one row span a wide range
/// while products of three and their sums stay normal.
fn spanning() -> impl Strategy<Value = f64> + Clone {
    prop_oneof![
        1 => Just(0.0),
        6 => (1.0..2.0_f64, -200_i32..=200, prop::bool::ANY)
            .prop_map(|(m, e, negative)| if negative { -m * pow2(e) } else { m * pow2(e) }),
    ]
}

/// Equal bits, or both zero.
fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a == 0.0 && b == 0.0)
}

/// The distance of two finite numbers of one sign in units in the last place.
fn ulps(a: f64, b: f64) -> u64 {
    if a == b {
        return 0;
    }
    a.abs().to_bits().abs_diff(b.abs().to_bits())
        + u64::from(a.signum() != b.signum()) * u64::MAX / 2
}

/// Whether the plain computation stayed normal: finite, and zero or normal.
fn normal(x: f64) -> bool {
    x == 0.0 || x.is_normal()
}

const PERMUTATIONS: [([usize; 3], bool); 6] = [
    ([0, 1, 2], false),
    ([1, 2, 0], false),
    ([2, 0, 1], false),
    ([0, 2, 1], true),
    ([2, 1, 0], true),
    ([1, 0, 2], true),
];

/// The plain f64 computations, in the order the crate states for each operation: the definition
/// that the crate's results must equal bit for bit wherever these stay in the normal range.
mod plain {
    use super::PERMUTATIONS;

    pub fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
        a.iter().zip(b).fold(0.0, |s, (x, y)| s + x * y)
    }

    pub fn det(m: &[[f64; 3]; 3]) -> f64 {
        PERMUTATIONS.iter().fold(0.0, |s, &(p, odd)| {
            let t = 1.0 * m[0][p[0]] * m[1][p[1]] * m[2][p[2]];
            if odd { s - t } else { s + t }
        })
    }

    pub fn inverse(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let d = det(m);
        let skip = |k: usize, removed: usize| if k < removed { k } else { k + 1 };
        std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let e = |r: usize, c: usize| m[skip(r, j)][skip(c, i)];
                let minor = (0.0 + 1.0 * e(0, 0) * e(1, 1)) - 1.0 * e(0, 1) * e(1, 0);
                let cofactor = if (i + j).is_multiple_of(2) {
                    minor
                } else {
                    -minor
                };
                cofactor / d
            })
        })
    }

    pub fn cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }
}

fn matrix(entries: impl Strategy<Value = f64> + Clone) -> impl Strategy<Value = Matrix<f64, 3>> {
    prop::array::uniform3(prop::array::uniform3(entries)).prop_map(Matrix::new)
}

fn vector(entries: impl Strategy<Value = f64> + Clone) -> impl Strategy<Value = Vector<f64, 3>> {
    prop::array::uniform3(entries).prop_map(Vector::new)
}

fn bits(m: &Matrix<f64, 3>) -> [[u64; 3]; 3] {
    m.rows().map(|row| row.map(f64::to_bits))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn scaling_by_a_power_of_two_scales_every_result_exactly(
        m in matrix(moderate()),
        v in vector(moderate()),
        k in -500_i32..=500,
    ) {
        // Where the results are normal numbers, scaling them by a power of two is exact, step by
        // step, so the scaled results must be the same bits.
        let s = pow2(k);
        let normal = |x: f64| x == 0.0 || x.is_normal();
        let ms = m.map(|x| x * s);
        if let (Ok(d), Ok(ds)) = (m.det(), ms.det())
            && normal(d)
            && normal(ds)
        {
            prop_assert_eq!(ds.to_bits(), (d * s * s * s).to_bits());
        }
        if let (Ok(inv), Ok(invs)) = (m.inverse(), ms.inverse())
            && inv.rows().iter().flatten().chain(invs.rows().iter().flatten()).all(|&x| normal(x))
        {
            prop_assert_eq!(bits(&invs), bits(&inv.map(|x| x / s)));
        }
        let vs = v.map(|x| x * s);
        if let (Ok(n), Ok(ns)) = (v.norm(), vs.norm())
            && normal(n)
            && normal(ns)
        {
            prop_assert_eq!(ns.to_bits(), (n * s).to_bits());
        }
        if let (Ok(u), Ok(us)) = (v.normalised(), vs.normalised()) {
            prop_assert_eq!(u.components().map(f64::to_bits), us.components().map(f64::to_bits));
        }
    }

    #[test]
    fn results_equal_the_plain_f64_computation_where_it_stays_normal(
        m in matrix(spanning()),
        b in matrix(spanning()),
        u in vector(spanning()),
        v in vector(spanning()),
    ) {
        let (rows, (a, w)) = (*m.rows(), (*u.components(), *v.components()));
        let d = plain::det(&rows);
        // Every intermediate value of the plain determinant is normal for these inputs, so the
        // crate's must be the same bits, zero included.
        prop_assert!(normal(d));
        prop_assert!(m.det().is_ok_and(|x| same(x, d)), "{:?}, plain {d:e}", m.det());
        let inv = plain::inverse(&rows);
        if d != 0.0 && inv.iter().flatten().all(|&x| normal(x)) {
            let got = m.inverse();
            prop_assert!(got.is_ok(), "{got:?}");
            let got = got.unwrap();
            for (x, y) in got.rows().iter().flatten().zip(inv.iter().flatten()) {
                prop_assert!(same(*x, *y), "inverse {x:e}, plain {y:e}");
            }
        }
        let p = m.checked_mul(&b);
        for i in 0..3 {
            for j in 0..3 {
                let expected = plain::dot(&rows[i], &b.column(j).components().clone());
                if normal(expected) {
                    prop_assert!(p.as_ref().is_ok_and(|p| same(p[(i, j)], expected)), "{p:?}");
                }
            }
        }
        let dot = plain::dot(&a, &w);
        if normal(dot) {
            prop_assert!(u.dot(&v).is_ok_and(|x| same(x, dot)));
        }
        let c = plain::cross(&a, &w);
        if c.iter().all(|&x| normal(x)) {
            let got = u.cross(&v).unwrap();
            prop_assert!(got.components().iter().zip(c).all(|(&x, y)| same(x, y)), "{got:?}, plain {c:?}");
        }
        let n2 = plain::dot(&a, &a);
        if normal(n2) && n2 != 0.0 {
            // The norm is computed more accurately than the plain formula (double-double sum of
            // squares), so it lies within two units in the last place of it.
            let n = u.norm().unwrap();
            prop_assert!(ulps(n, n2.sqrt()) <= 2, "{n:e}, plain {:e}", n2.sqrt());
            let unit = u.normalised().unwrap();
            for (x, y) in unit.components().iter().zip(a) {
                let expected = y / n2.sqrt() + 0.0;
                if normal(expected) {
                    prop_assert!(ulps(*x, expected) <= 2, "{x:e}, plain {expected:e}");
                }
            }
        }
    }

    #[test]
    fn beyond_the_plain_range_results_are_the_plain_ones_scaled(
        m in matrix(spanning()),
        b in matrix(spanning()),
        u in vector(spanning()),
        v in vector(spanning()),
        k in prop_oneof![-700_i32..=-301, 301_i32..=700],
    ) {
        // The inputs are in the plain range; scaled by 2^k they leave it, so the crate computes on
        // its wide numbers, which must give the plain result scaled by 2^k (2^nk for a product of
        // n), bit for bit, wherever that is a normal number.
        // x · 2^(n·k), by steps of 2^(±k/2) that are exact while the values stay normal.
        let scale = |x: f64, n: i32| -> f64 {
            let (half, rest) = if n >= 0 { (k / 2, k - k / 2) } else { (-(k / 2), -(k - k / 2)) };
            (0..n.abs()).fold(x, |y, _| y * pow2(half) * pow2(rest))
        };
        let up = |x: f64| scale(x, 1);
        let (rows, (a, w)) = (*m.rows(), (*u.components(), *v.components()));
        let (ms, bs, us, vs) = (m.map(up), b.map(up), u.map(up), v.map(up));
        // A scaled plain result to compare with: normal, or zero because the plain one is.
        let comparable = |plain: f64, scaled: f64| if plain == 0.0 { scaled == 0.0 } else { scaled.is_normal() };
        let check = |got: symcrys::Result<f64>, plain: f64, n: i32| -> bool {
            let expected = scale(plain, n);
            !comparable(plain, expected) || got.is_ok_and(|x| same(x, expected))
        };
        prop_assert!(check(ms.det(), plain::det(&rows), 3));
        prop_assert!(check(us.dot(&vs), plain::dot(&a, &w), 2));
        // The norm is not the plain formula, but it scales exactly by a power of two.
        if let (Ok(n), Ok(ns)) = (u.norm(), us.norm())
            && comparable(n, scale(n, 1))
        {
            prop_assert!(same(ns, scale(n, 1)), "{ns:e}, {:e}", scale(n, 1));
        }
        prop_assert!(check(ms.trace(), rows[0][0] + rows[1][1] + rows[2][2], 1));
        let c = plain::cross(&a, &w);
        if c.iter().all(|&x| comparable(x, scale(x, 2))) {
            let got = us.cross(&vs).unwrap();
            prop_assert!((0..3).all(|i| same(got[i], scale(c[i], 2))), "{got:?}");
        }
        let unscaled: Vec<f64> = (0..9)
            .map(|k| plain::dot(&rows[k / 3], b.column(k % 3).components()))
            .collect();
        let expected: Vec<f64> = unscaled.iter().map(|&x| scale(x, 2)).collect();
        if unscaled.iter().zip(&expected).all(|(&p, &e)| comparable(p, e)) {
            let p = ms.checked_mul(&bs).unwrap();
            prop_assert!((0..9).all(|k| same(p[(k / 3, k % 3)], expected[k])), "{p:?}");
        }
        let inv = plain::inverse(&rows);
        if plain::det(&rows) != 0.0
            && inv.iter().flatten().all(|&x| normal(x) && comparable(x, scale(x, -1)))
        {
            let got = ms.inverse().unwrap();
            for (x, y) in got.rows().iter().flatten().zip(inv.iter().flatten()) {
                prop_assert!(same(*x, scale(*y, -1)), "{x:e}, {:e}", scale(*y, -1));
            }
        }
        if let Ok(unit) = u.normalised() {
            prop_assert_eq!(us.normalised().map(|x| x.components().map(f64::to_bits)), Ok(unit.components().map(f64::to_bits)));
        }
        let dev = m.max_deviation(&b);
        prop_assert!(!comparable(dev, scale(dev, 1)) || same(ms.max_deviation(&bs), scale(dev, 1)));
    }

    #[test]
    fn norms_of_integer_vectors_are_correctly_rounded(v in prop::array::uniform3(-(1_i64 << 25)..(1 << 25))) {
        // Σ v_i² < 3·2⁵⁰ is exact in f64, and its IEEE square root is the correctly rounded norm.
        let s: i64 = v.iter().map(|x| x * x).sum();
        #[allow(clippy::cast_precision_loss)]
        let (exact, float) = ((s as f64).sqrt(), Vector::new(v.map(|x| x as f64)));
        prop_assert_eq!(float.norm().map(f64::to_bits), Ok(exact.to_bits()));
    }

    #[test]
    fn norms_whose_sum_of_squares_is_not_a_double_are_correctly_rounded(
        v in prop::array::uniform3(-(1_i64 << 30)..(1 << 30)),
    ) {
        // Σ v_i² < 3·2⁶⁰ is exact in u128 but not in f64. The norm n = m·2^e is correctly rounded
        // iff the exact sum lies between the squares of the midpoints (2m ± 1)·2^(e-1).
        let s: u128 = v.iter().map(|&x| u128::from(x.unsigned_abs()).pow(2)).sum();
        #[allow(clippy::cast_precision_loss)]
        let n = Vector::new(v.map(|x| x as f64)).norm().unwrap();
        if s == 0 {
            prop_assert_eq!(n, 0.0);
        } else {
            let bits = n.to_bits();
            let e = i32::try_from((bits >> 52) & 0x7ff).unwrap() - 1075;
            let m = u128::from((bits & ((1 << 52) - 1)) | (1 << 52));
            // n = m·2^e with e < 0 here; compare (2m ± 1)² with s·2^(2 - 2e).
            let shift = u32::try_from(2 - 2 * e).unwrap();
            let scaled = s << shift;
            prop_assert!((2 * m - 1).pow(2) < scaled && scaled < (2 * m + 1).pow(2), "{v:?}: {n}");
        }
    }

    #[test]
    fn integer_entries_give_the_exact_determinant_and_the_correctly_rounded_inverse(
        m in prop::array::uniform3(prop::array::uniform3(-(1_i64 << 16)..(1 << 16))),
    ) {
        let exact = Matrix::new(m);
        #[allow(clippy::cast_precision_loss)]
        let float = Matrix::new(m.map(|row| row.map(|x| x as f64)));
        #[allow(clippy::cast_precision_loss)]
        let det = exact.det().unwrap() as f64;
        prop_assert_eq!(float.det(), Ok(det));
        match (float.inverse(), exact.inverse()) {
            (Ok(inv), Ok(r)) => {
                // Cofactors and determinant are exact integers, so each entry is one correctly
                // rounded division, the f64 of the exact rational entry.
                prop_assert_eq!(bits(&inv), bits(&r.map(Rational::to_f64)));
            }
            (Err(Error::Singular { .. }), Err(Error::Singular { .. })) => {}
            (a, b) => prop_assert!(false, "float {a:?}, exact {b:?}"),
        }
    }

    #[test]
    fn any_finite_input_gives_a_finite_result_or_an_error(
        m in matrix(any_finite()),
        a in vector(any_finite()),
        b in vector(any_finite()),
    ) {
        let finite = |x: &f64| x.is_finite();
        let refused = |e: &Error| matches!(e, Error::OutOfRange { .. } | Error::Singular { .. } | Error::ZeroVector { .. });
        match m.det() {
            Ok(d) => prop_assert!(finite(&d)),
            Err(e) => prop_assert!(refused(&e), "{e}"),
        }
        match m.inverse() {
            Ok(inv) => prop_assert!(inv.is_finite()),
            Err(e) => prop_assert!(refused(&e), "{e}"),
        }
        match m.checked_mul(&m) {
            Ok(p) => prop_assert!(p.is_finite()),
            Err(e) => prop_assert!(refused(&e), "{e}"),
        }
        for result in [a.norm(), a.dot(&b)] {
            match result {
                Ok(x) => prop_assert!(finite(&x)),
                Err(e) => prop_assert!(refused(&e), "{e}"),
            }
        }
        for result in [a.normalised(), a.cross(&b), a.checked_add(&b)] {
            match result {
                Ok(v) => prop_assert!(v.is_finite()),
                Err(e) => prop_assert!(refused(&e), "{e}"),
            }
        }
        if let Ok(u) = a.normalised() {
            let n = u.norm().unwrap();
            prop_assert!((n - 1.0).abs() <= 2.0 * f64::EPSILON, "|u| = {n}");
        }
    }

    #[test]
    fn a_number_that_is_not_finite_is_refused(
        m in matrix(moderate()),
        i in 0_usize..3,
        j in 0_usize..3,
        x in prop::sample::select(vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY]),
    ) {
        let mut m = m;
        m[(i, j)] = x;
        let not_finite = |e: Error| matches!(e, Error::NotFinite { .. });
        prop_assert!(m.det().is_err_and(not_finite));
        prop_assert!(m.inverse().is_err_and(not_finite));
        prop_assert!(m.row(i).norm().is_err_and(not_finite));
        prop_assert!(m.row(i).normalised().is_err_and(not_finite));
        prop_assert!(m.max_deviation(&Matrix::zero()).is_nan());
        prop_assert!(m.orthogonality_deviation().is_nan());
    }

    #[test]
    fn unit_vectors_and_norms_agree_with_the_plain_computation(v in vector(moderate())) {
        let (Ok(u), Ok(n)) = (v.normalised(), v.norm()) else { return Ok(()) };
        let plain_n = plain::dot(v.components(), v.components()).sqrt();
        // The plain sum of squares rounds at each product and sum, the square root and the quotient
        // once more: both are within a few units in the last place.
        for (a, x) in u.components().iter().zip(v.components()) {
            let b = x / plain_n;
            prop_assert!((a - b).abs() <= 4.0 * f64::EPSILON, "{u:?} against {b} of {v:?}");
        }
        prop_assert!((n - plain_n).abs() <= 4.0 * f64::EPSILON * n, "{n} against {plain_n}");
    }
}

#[test]
#[allow(clippy::float_cmp)]
fn the_fused_multiply_add_is_correctly_rounded() {
    // 0.1 · 10 − 1 is 2⁻⁵⁴ exactly, which only a single rounding gives.
    assert_eq!(0.1_f64.mul_add(10.0, -1.0), pow2(-54));
    // The exact error of a product: x² − RN(x²) for x = 1 + 2⁻²⁷.
    let x = 1.0 + pow2(-27);
    assert_eq!(x.mul_add(x, -(x * x)), pow2(-54));
}

#[test]
fn the_zero_vector_has_no_unit_vector() {
    // (#10)
    assert!(matches!(
        Vector::new([0.0, -0.0, 0.0]).normalised(),
        Err(Error::ZeroVector { .. })
    ));
    assert_eq!(Vector::new([0.0, 0.0, 0.0]).norm(), Ok(0.0));
}

#[test]
#[allow(clippy::float_cmp)]
fn small_terms_beside_large_ones_count() {
    // Entries far below the largest of their row or vector, which a scaling by that largest one
    // flushed to zero.
    let a = Vector::new([1e100, 1e-250, 0.0]);
    assert_eq!(a.dot(&Vector::new([0.0, 1e100, 0.0])), Ok(1e-250 * 1e100));
    assert_eq!(
        a.cross(&Vector::new([0.0, 0.0, 1e100])).map(|c| c[0]),
        Ok(1e-250 * 1e100)
    );
    let m = Matrix::new([[pow2(600), pow2(-600)], [pow2(600), 0.0]]);
    assert_eq!(m.det(), Ok(-1.0));
    assert_eq!(
        m.inverse(),
        Ok(Matrix::new([[0.0, pow2(-600)], [pow2(600), -pow2(600)]]))
    );
    // An inverse whose cofactor/determinant is in range though both are far apart.
    let t = pow2(-530);
    let big = Matrix::new([[t, 1.0, 0.0], [0.0, t, 1.0], [0.0, 0.0, 1.0]]).map(|x| x * pow2(1000));
    let inv = big.inverse().unwrap();
    assert!(inv.is_finite());
    assert_eq!(inv[(0, 0)], pow2(-470));
    // A result below the subnormal range is refused, not zero.
    let tiny = Matrix::new([
        [pow2(-400), 0.0, 0.0],
        [0.0, pow2(-400), 0.0],
        [0.0, 0.0, pow2(-400)],
    ]);
    assert!(matches!(tiny.det(), Err(Error::OutOfRange { .. })));
    // Measures of large matrices are finite where they are.
    let large = Matrix::new([[1e200, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    assert_eq!(large.orthogonality_deviation(), f64::INFINITY);
    assert_eq!(large.max_deviation(&Matrix::zero()), 1e200);
    assert_eq!(
        Matrix::new([[f64::MAX]]).max_deviation(&Matrix::new([[-f64::MAX]])),
        f64::INFINITY
    );
}

#[test]
#[allow(clippy::float_cmp)]
fn exact_cases() {
    assert_eq!(Vector::new([1.0, 2.0, 2.0]).norm(), Ok(3.0));
    assert_eq!(
        Vector::new([1.0, 0.0, 0.0]).cross(&Vector::new([0.0, 1.0, 0.0])),
        Ok(Vector::new([0.0, 0.0, 1.0]))
    );
    let tiny = f64::from_bits(1);
    assert_eq!(
        Vector::new([tiny, 0.0, 0.0]).normalised(),
        Ok(Vector::new([1.0, 0.0, 0.0]))
    );
    assert!(matches!(
        Vector::new([tiny, 0.0, 0.0]).dot(&Vector::new([tiny, 0.0, 0.0])),
        Err(Error::OutOfRange { .. })
    ));
    assert_eq!(
        Vector::new([f64::MAX, 0.0]).dot(&Vector::new([0.5, 0.0])),
        Ok(f64::MAX / 2.0)
    );
}

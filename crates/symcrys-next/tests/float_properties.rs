//! Floating-point matrices and vectors give finite results or refuse, the same bits for inputs
//! that differ by a power of two, the exact value where it is representable, and the correctly
//! rounded quotient of exact integers.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::math::{Matrix, Rational, Vector};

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
        if let (Ok(u), Ok(us)) = (v.normalize(), vs.normalize()) {
            prop_assert_eq!(u.components().map(f64::to_bits), us.components().map(f64::to_bits));
        }
    }

    #[test]
    fn integer_entries_give_the_exact_determinant_and_the_correctly_rounded_inverse(
        m in prop::array::uniform3(prop::array::uniform3(-(1_i64 << 17)..(1 << 17))),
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
        for result in [a.normalize(), a.cross(&b), a.checked_add(&b)] {
            match result {
                Ok(v) => prop_assert!(v.is_finite()),
                Err(e) => prop_assert!(refused(&e), "{e}"),
            }
        }
        if let Ok(u) = a.normalize() {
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
        prop_assert!(m.row(i).normalize().is_err_and(not_finite));
        prop_assert!(m.max_deviation(&Matrix::zero()).is_nan());
        prop_assert!(m.orthogonality_defect().is_nan());
    }

    #[test]
    fn unit_vectors_and_norms_agree_with_the_current_crate(v in vector(moderate())) {
        let (Ok(u), Ok(n)) = (v.normalize(), v.norm()) else { return Ok(()) };
        let old_u = symcrys::linalg::normalize(*v.components());
        let old_n = symcrys::linalg::norm(*v.components());
        // The current crate uses hypot; both are within a few units in the last place.
        for (a, b) in u.components().iter().zip(old_u) {
            prop_assert!((a - b).abs() <= 4.0 * f64::EPSILON, "{u:?} against {old_u:?}");
        }
        prop_assert!((n - old_n).abs() <= 4.0 * f64::EPSILON * n, "{n} against {old_n}");
    }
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
        Vector::new([tiny, 0.0, 0.0]).normalize(),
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

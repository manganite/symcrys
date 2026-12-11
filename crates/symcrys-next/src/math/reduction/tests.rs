use super::{decomposition, determinant, integer as int, reduced_basis};
use crate::math::Rational;
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use std::cmp::Ordering;

fn r(n: i64, d: i64) -> BigFraction {
    BigFraction::of(Rational::new(n, d).unwrap())
}

#[test]
fn the_determinant_is_expanded_exactly() {
    let m = |rows: &[&[i64]]| -> Vec<Vec<BigInt>> {
        rows.iter()
            .map(|r| r.iter().map(|&x| BigInt::from_i64(x)).collect())
            .collect()
    };
    assert_eq!(determinant(&[]), BigInt::from_i64(1));
    assert_eq!(determinant(&m(&[&[-7]])), BigInt::from_i64(-7));
    assert_eq!(
        determinant(&m(&[&[2, 1, 1], &[9, 5, 4], &[6, -7, 3]])),
        BigInt::from_i64(-10)
    );
    let big = i64::MAX;
    // (2⁶³ − 1)² + 2⁶³ − 1, beyond an i64.
    assert_eq!(
        determinant(&m(&[&[big, -big], &[1, big]])),
        BigInt::from_i64(big)
            .mul(&BigInt::from_i64(big))
            .add(&BigInt::from_i64(big))
    );
}

#[test]
fn a_basis_is_reduced_by_a_unimodular_change_to_one_lll_reduced() {
    // Size-reduced, |μᵢⱼ| ≤ 1/2, and Lovász's condition dₖ ≥ (3/4 − μₖ,ₖ₋₁²)·dₖ₋₁, whatever
    // the basis given, by a change of determinant ±1; in two dimensions a basis of Lagrange and
    // Gauss, |g₁₂| ≤ g₁₁/2.
    let gram = |b: &[[i64; 3]]| -> Vec<Vec<BigFraction>> {
        b.iter()
            .map(|x| {
                b.iter()
                    .map(|y| int(x.iter().zip(y).map(|(p, q)| p * q).sum()))
                    .collect()
            })
            .collect()
    };
    let bases: Vec<Vec<[i64; 3]>> = vec![
        vec![[1, 0, 0], [8, 1, 0]],
        vec![[3, 1, 0], [7, 2, 0]],
        vec![[1, 0, 0], [987, 1, 0]],
        vec![[1, 0, 0], [5, 1, 0], [17, 3, 1]],
        vec![[2, 1, 1], [9, 5, 4], [6, -7, 3]],
        vec![[1, 0, 0], [832_040, 1, 0], [514_229, 317_811, 1]],
    ];
    let half = r(1, 2);
    let three_quarters = r(3, 4);
    for b in bases {
        let a = gram(&b);
        let (u, g) = reduced_basis(&a);
        assert_eq!(determinant(&u).abs(), BigInt::from_i64(1), "{b:?}");
        let (d, l) = decomposition(&g);
        for k in 1..g.len() {
            for coefficient in &l[k][..k] {
                assert_ne!(
                    coefficient.abs().cmp_value(&half),
                    Ordering::Greater,
                    "{b:?}"
                );
            }
            let mu = &l[k][k - 1];
            let bound = three_quarters.sub(&mu.mul(mu)).mul(&d[k - 1]);
            assert_ne!(d[k].cmp_value(&bound), Ordering::Less, "{b:?}");
        }
    }
}

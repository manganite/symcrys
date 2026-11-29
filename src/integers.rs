//! Exact integer arithmetic and integer subspace helpers.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::IntVec3;

/// Greatest common divisor of `a` and `b`, non-negative (`gcd(0, 0) == 0`).
#[inline]
#[must_use]
pub(crate) fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Converts an `i128` into `i64`, returning [`ErrorKind::ArithmeticOverflow`] on overflow.
#[inline]
pub(crate) fn checked_i64(value: i128, who: &str, what: &str) -> Result<i64> {
    i64::try_from(value).map_err(|_| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: {what} exceeds 64-bit signed integer bounds"),
        )
    })
}

/// Checked `a + b` in `i64`.
#[inline]
pub(crate) fn checked_add(a: i64, b: i64, who: &str, what: &str) -> Result<i64> {
    a.checked_add(b).ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: {what} exceeds 64-bit signed integer bounds"),
        )
    })
}

/// Checked `-a` in `i64`.
#[inline]
pub(crate) fn checked_neg(a: i64, who: &str, what: &str) -> Result<i64> {
    a.checked_neg().ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: {what} exceeds 64-bit signed integer bounds"),
        )
    })
}

/// Reduces a non-empty integer slice by the GCD of its components, preserving signs.
pub(crate) fn primitive_slice(v: &[i64]) -> Vec<i64> {
    let g = v.iter().fold(0_u128, |acc, &x| {
        gcd_u128(acc, u128::from(x.unsigned_abs()))
    });
    if g == 0 {
        return v.to_vec();
    }
    let g_i128 = i128::try_from(g).expect("gcd of i64 inputs fits in i128");
    v.iter()
        .map(|&x| i64::try_from(i128::from(x) / g_i128).expect("reduced value fits in i64"))
        .collect()
}

/// Reduces a 3-component integer vector by its GCD, preserving signs.
#[must_use]
pub(crate) fn primitive_vec3(v: IntVec3) -> IntVec3 {
    let g = gcd_u128(
        gcd_u128(
            u128::from(v[0].unsigned_abs()),
            u128::from(v[1].unsigned_abs()),
        ),
        u128::from(v[2].unsigned_abs()),
    );
    if g == 0 {
        return v;
    }
    let g_i128 = i128::try_from(g).expect("gcd of i64 inputs fits in i128");
    [
        i64::try_from(i128::from(v[0]) / g_i128).expect("reduced component fits in i64"),
        i64::try_from(i128::from(v[1]) / g_i128).expect("reduced component fits in i64"),
        i64::try_from(i128::from(v[2]) / g_i128).expect("reduced component fits in i64"),
    ]
}

/// Primitive integer vector along `v` with its first non-zero component positive (for non-zero `v`).
#[must_use]
#[allow(dead_code)]
pub(crate) fn signed_primitive_vec3(v: IntVec3) -> IntVec3 {
    let mut p = primitive_vec3(v);
    if let Some(&first) = p.iter().find(|&&x| x != 0)
        && first < 0
    {
        p = [-p[0], -p[1], -p[2]];
    }
    p
}

/// Reduced row echelon form (rows, pivot columns) of integer 3-vectors, each row primitive with
/// a positive pivot.
#[allow(dead_code)]
pub(crate) fn echelon_vec3(vectors: &[IntVec3]) -> (Vec<IntVec3>, Vec<usize>) {
    let mut m: Vec<[i128; 3]> = vectors
        .iter()
        .filter(|v| v.iter().any(|&x| x != 0))
        .map(|v| [i128::from(v[0]), i128::from(v[1]), i128::from(v[2])])
        .collect();
    let reduce_i128 = |row: [i128; 3]| -> [i128; 3] {
        let g = gcd_u128(
            gcd_u128(row[0].unsigned_abs(), row[1].unsigned_abs()),
            row[2].unsigned_abs(),
        );
        if g == 0 {
            return row;
        }
        let g = i128::try_from(g).unwrap_or(1);
        [row[0] / g, row[1] / g, row[2] / g]
    };

    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..3 {
        if r >= m.len() {
            break;
        }
        let Some(p) = (r..m.len()).find(|&i| m[i][c] != 0) else {
            continue;
        };
        m.swap(r, p);
        if m[r][c] < 0 {
            m[r] = [-m[r][0], -m[r][1], -m[r][2]];
        }
        for i in 0..m.len() {
            if i == r || m[i][c] == 0 {
                continue;
            }
            let a = m[r][c];
            let b = m[i][c];
            let updated = [
                a * m[i][0] - b * m[r][0],
                a * m[i][1] - b * m[r][1],
                a * m[i][2] - b * m[r][2],
            ];
            m[i] = reduce_i128(updated);
        }
        m[r] = reduce_i128(m[r]);
        pivots.push(c);
        r += 1;
    }

    let rows = m[..r]
        .iter()
        .map(|row| {
            [
                i64::try_from(row[0]).expect("echelon entry fits in i64"),
                i64::try_from(row[1]).expect("echelon entry fits in i64"),
                i64::try_from(row[2]).expect("echelon entry fits in i64"),
            ]
        })
        .collect();
    (rows, pivots)
}

/// Basis of integer vectors `v` with `A · v = 0` for the given rows `A`.
#[allow(dead_code)]
pub(crate) fn nullspace_vec3(rows: &[IntVec3]) -> Vec<IntVec3> {
    let (e, pivots) = echelon_vec3(rows);
    let free: Vec<usize> = (0..3).filter(|c| !pivots.contains(c)).collect();
    let lcm_pivots = e.iter().enumerate().fold(1_i128, |acc, (i, row)| {
        let p = i128::from(row[pivots[i]]);
        let g = i128::try_from(gcd_u128(acc.unsigned_abs(), p.unsigned_abs())).unwrap_or(1);
        (acc / g) * p
    });
    free.into_iter()
        .map(|f| {
            let mut v = [0_i128; 3];
            v[f] = lcm_pivots;
            for (i, row) in e.iter().enumerate() {
                v[pivots[i]] = (-i128::from(row[f]) * lcm_pivots) / i128::from(row[pivots[i]]);
            }
            let g = gcd_u128(
                gcd_u128(v[0].unsigned_abs(), v[1].unsigned_abs()),
                v[2].unsigned_abs(),
            );
            let g = i128::try_from(g).unwrap_or(1);
            [
                i64::try_from(v[0] / g).expect("nullspace entry fits in i64"),
                i64::try_from(v[1] / g).expect("nullspace entry fits in i64"),
                i64::try_from(v[2] / g).expect("nullspace entry fits in i64"),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echelon_and_nullspace_match_subspaces() {
        let (rows, pivots) = echelon_vec3(&[[2, -2, 0], [0, 0, 3]]);
        assert_eq!(rows, vec![[1, -1, 0], [0, 0, 1]]);
        assert_eq!(pivots, vec![0, 2]);
        assert_eq!(nullspace_vec3(&rows), vec![[1, 1, 0]]);
    }
}

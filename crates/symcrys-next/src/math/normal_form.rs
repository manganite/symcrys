//! Hermite and Smith normal forms of integer matrices, with the unimodular transformations that
//! reach them and their inverses.
//!
//! The Hermite normal form H = U·A of an m × n matrix A (rows the generators of a lattice) is in
//! row echelon form: its first r rows (r the rank) are not zero, the first non-zero entry of each
//! (its pivot) is positive and lies right of the pivot of the row above, and every entry above a
//! pivot lies in [0, pivot). The rows of H are a basis of the lattice the rows of A span, and H is
//! the same for every A that spans that lattice. The Smith normal form D = U·A·V is diagonal, with
//! non-negative entries each dividing the next. U and V are integer matrices of determinant ±1.
//!
//! The arithmetic is exact, in `i128`; [`Error::Overflow`] means that an entry of a result or of
//! a transformation, or a value on the way to it, does not fit.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the lattices of translations of the group type use it"
    )
)]

use crate::error::{Error, Result};

const OPERATION: &str = "normal form";

type Rows = Vec<Vec<i128>>;

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

fn identity(m: usize) -> Rows {
    (0..m)
        .map(|i| (0..m).map(|j| i128::from(i == j)).collect())
        .collect()
}

/// `(g, s, t)` with s·x + t·y = g = gcd(x, y) ≥ 0; s = ±1 and t = 0 where x divides y, so that a
/// combination keeps a pivot that divides the entry it clears, and the reductions end.
fn extended_gcd(x: i128, y: i128) -> Result<(i128, i128, i128)> {
    if x != 0 && y % x == 0 {
        return Ok((x.checked_abs().ok_or_else(overflow)?, x.signum(), 0));
    }
    let (mut r0, mut r1) = (x, y);
    let (mut s0, mut s1) = (1_i128, 0_i128);
    let (mut t0, mut t1) = (0_i128, 1_i128);
    while r1 != 0 {
        let q = r0.checked_div_euclid(r1).ok_or_else(overflow)?;
        let step = |a: i128, b: i128| {
            q.checked_mul(b)
                .and_then(|p| a.checked_sub(p))
                .ok_or_else(overflow)
        };
        (r0, r1) = (r1, step(r0, r1)?);
        (s0, s1) = (s1, step(s0, s1)?);
        (t0, t1) = (t1, step(t0, t1)?);
    }
    if r0 < 0 {
        let neg = |v: i128| v.checked_neg().ok_or_else(overflow);
        return Ok((neg(r0)?, neg(s0)?, neg(t0)?));
    }
    Ok((r0, s0, t0))
}

/// `a·x + b·y`, checked.
fn combine(a: i128, x: i128, b: i128, y: i128) -> Result<i128> {
    a.checked_mul(x)
        .zip(b.checked_mul(y))
        .and_then(|(p, q)| p.checked_add(q))
        .ok_or_else(overflow)
}

/// A matrix with its rows transformed by a unimodular U, keeping U and U⁻¹: after every step,
/// `matrix = U · original` and `U · inverse = I`.
struct RowReduction {
    matrix: Rows,
    u: Rows,
    u_inverse: Rows,
}

impl RowReduction {
    fn new(matrix: Rows) -> Self {
        let m = matrix.len();
        Self {
            matrix,
            u: identity(m),
            u_inverse: identity(m),
        }
    }

    /// Rows i and k replaced by (s·rᵢ + t·rₖ, −y/g·rᵢ + x/g·rₖ), rᵢ and rₖ the rows, the unimodular
    /// combination of determinant (s·x + t·y)/g = 1.
    fn combine_rows(
        &mut self,
        i: usize,
        k: usize,
        (g, s, t): (i128, i128, i128),
        x: i128,
        y: i128,
    ) -> Result<()> {
        let (a, b) = (y.checked_neg().ok_or_else(overflow)? / g, x / g);
        let minus_t = t.checked_neg().ok_or_else(overflow)?;
        for m in [&mut self.matrix, &mut self.u] {
            for c in 0..m[i].len() {
                let (ri, rk) = (m[i][c], m[k][c]);
                m[i][c] = combine(s, ri, t, rk)?;
                m[k][c] = combine(a, ri, b, rk)?;
            }
        }
        // U⁻¹ is multiplied on the right by the inverse [[x/g, −t], [y/g, s]] of the combination.
        let (yg, xg) = (y / g, x / g);
        for row in &mut self.u_inverse {
            let (ci, ck) = (row[i], row[k]);
            row[i] = combine(ci, xg, ck, yg)?;
            row[k] = combine(ci, minus_t, ck, s)?;
        }
        Ok(())
    }

    fn negate_row(&mut self, i: usize) -> Result<()> {
        for m in [&mut self.matrix, &mut self.u] {
            for v in &mut m[i] {
                *v = v.checked_neg().ok_or_else(overflow)?;
            }
        }
        for row in &mut self.u_inverse {
            row[i] = row[i].checked_neg().ok_or_else(overflow)?;
        }
        Ok(())
    }

    /// Row i minus q times row k.
    fn subtract_row(&mut self, i: usize, k: usize, q: i128) -> Result<()> {
        let minus_q = q.checked_neg().ok_or_else(overflow)?;
        for m in [&mut self.matrix, &mut self.u] {
            for c in 0..m[i].len() {
                m[i][c] = combine(1, m[i][c], minus_q, m[k][c])?;
            }
        }
        // The inverse of the step adds q·column_i to column_k on the right.
        for row in &mut self.u_inverse {
            row[k] = combine(1, row[k], q, row[i])?;
        }
        Ok(())
    }
}

/// The Hermite normal form of a matrix with the transformation that reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hermite {
    /// H = U·A, in row echelon form; its first `pivots.len()` rows are not zero.
    pub(crate) form: Vec<Vec<i64>>,
    /// The column of the pivot of each non-zero row.
    pub(crate) pivots: Vec<usize>,
    /// U, unimodular.
    pub(crate) u: Vec<Vec<i64>>,
    /// U⁻¹.
    pub(crate) u_inverse: Vec<Vec<i64>>,
}

fn narrow(m: &Rows) -> Result<Vec<Vec<i64>>> {
    m.iter()
        .map(|row| {
            row.iter()
                .map(|&v| {
                    i64::try_from(v)
                        .ok()
                        .filter(|&v| v != i64::MIN)
                        .ok_or_else(overflow)
                })
                .collect()
        })
        .collect()
}

fn widen(rows: &[Vec<i64>]) -> Rows {
    rows.iter()
        .map(|row| row.iter().map(|&v| i128::from(v)).collect())
        .collect()
}

/// The Hermite normal form of the matrix whose rows are `rows`, all of one length.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the form or of U or U⁻¹, or a value on the way to it,
/// does not fit.
pub(crate) fn hermite(rows: &[Vec<i64>]) -> Result<Hermite> {
    let columns = rows.first().map_or(0, Vec::len);
    debug_assert!(rows.iter().all(|r| r.len() == columns));
    let mut r = RowReduction::new(widen(rows));
    let m = rows.len();
    let mut pivots = Vec::new();
    let mut row = 0;
    for column in 0..columns {
        if row == m {
            break;
        }
        // Gather the gcd of the column below `row` into `row`.
        for k in row + 1..m {
            let (x, y) = (r.matrix[row][column], r.matrix[k][column]);
            if y == 0 {
                continue;
            }
            let gst = extended_gcd(x, y)?;
            r.combine_rows(row, k, gst, x, y)?;
        }
        let pivot = r.matrix[row][column];
        if pivot == 0 {
            continue;
        }
        if pivot < 0 {
            r.negate_row(row)?;
        }
        let pivot = r.matrix[row][column];
        for i in 0..row {
            let q = r.matrix[i][column].div_euclid(pivot);
            if q != 0 {
                r.subtract_row(i, row, q)?;
            }
        }
        pivots.push(column);
        row += 1;
    }
    Ok(Hermite {
        form: narrow(&r.matrix)?,
        pivots,
        u: narrow(&r.u)?,
        u_inverse: narrow(&r.u_inverse)?,
    })
}

/// The Smith normal form of a matrix with the transformations that reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Smith {
    /// The diagonal d₁, d₂, … of D = U·A·V (min(m, n) entries), each non-negative and dividing
    /// the next.
    pub(crate) diagonal: Vec<i64>,
    /// U, unimodular, m × m.
    pub(crate) u: Vec<Vec<i64>>,
    /// U⁻¹.
    pub(crate) u_inverse: Vec<Vec<i64>>,
    /// V, unimodular, n × n.
    pub(crate) v: Vec<Vec<i64>>,
    /// V⁻¹.
    pub(crate) v_inverse: Vec<Vec<i64>>,
}

fn transpose(m: &Rows, columns: usize) -> Rows {
    (0..columns)
        .map(|j| m.iter().map(|row| row[j]).collect())
        .collect()
}

/// The Smith normal form of the matrix whose rows are `rows`, all of one length: row operations
/// act on A, column operations on Aᵀ, alternately, until A is diagonal; then each diagonal entry
/// is made to divide the next.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of D, U, V or their inverses, or a value on the way to it,
/// does not fit.
pub(crate) fn smith(rows: &[Vec<i64>]) -> Result<Smith> {
    let m = rows.len();
    let n = rows.first().map_or(0, Vec::len);
    debug_assert!(rows.iter().all(|r| r.len() == n));
    // Row operations on `left`; column operations as row operations on the transpose `right`.
    let mut left = RowReduction::new(widen(rows));
    let mut right = RowReduction::new(identity(n));
    let k = m.min(n);
    for t in 0..k {
        loop {
            // Rows: gather the gcd of column t below t into row t.
            for i in t + 1..m {
                let (x, y) = (left.matrix[t][t], left.matrix[i][t]);
                if y != 0 {
                    let gst = extended_gcd(x, y)?;
                    left.combine_rows(t, i, gst, x, y)?;
                }
            }
            // Columns: the same on the transpose. The matrix acted on is A·V; keep it in `left`.
            let mut changed = false;
            for j in t + 1..n {
                let (x, y) = (left.matrix[t][t], left.matrix[t][j]);
                if y != 0 {
                    let gst = extended_gcd(x, y)?;
                    let mut at = RowReduction {
                        matrix: transpose(&left.matrix, n),
                        u: std::mem::take(&mut right.u),
                        u_inverse: std::mem::take(&mut right.u_inverse),
                    };
                    at.combine_rows(t, j, gst, x, y)?;
                    left.matrix = transpose(&at.matrix, m);
                    right.u = at.u;
                    right.u_inverse = at.u_inverse;
                    changed = true;
                }
            }
            let column_clear = (t + 1..m).all(|i| left.matrix[i][t] == 0);
            if !changed && column_clear {
                break;
            }
        }
        if left.matrix[t][t] < 0 {
            left.negate_row(t)?;
        }
    }
    // Divisibility: for dₜ ∤ dₜ₊₁, the pair becomes (gcd, lcm) by the unimodular steps: row t plus
    // row t + 1, then a column combination and a row combination.
    let mut sorted = false;
    while !sorted {
        sorted = true;
        for t in 0..k.saturating_sub(1) {
            let (a, b) = (left.matrix[t][t], left.matrix[t + 1][t + 1]);
            if (a == 0 && b == 0) || (a != 0 && b % a == 0) {
                continue;
            }
            sorted = false;
            // [[a, 0], [0, b]] → row_t += row_{t+1}: [[a, b], [0, b]].
            left.subtract_row(t, t + 1, -1)?;
            // Columns t, t+1 on the transpose: gather gcd(a, b) into (t, t).
            let (x, y) = (left.matrix[t][t], left.matrix[t][t + 1]);
            let gst = extended_gcd(x, y)?;
            let mut at = RowReduction {
                matrix: transpose(&left.matrix, n),
                u: std::mem::take(&mut right.u),
                u_inverse: std::mem::take(&mut right.u_inverse),
            };
            at.combine_rows(t, t + 1, gst, x, y)?;
            left.matrix = transpose(&at.matrix, m);
            right.u = at.u;
            right.u_inverse = at.u_inverse;
            // Row t+1 now has a multiple of g at (t+1, t): clear it.
            let (x, y) = (left.matrix[t][t], left.matrix[t + 1][t]);
            if y != 0 {
                let q = y / x;
                left.subtract_row(t + 1, t, q)?;
            }
            for s in [t, t + 1] {
                if left.matrix[s][s] < 0 {
                    left.negate_row(s)?;
                }
            }
        }
    }
    debug_assert!((0..m).all(|i| (0..n).all(|j| i == j || left.matrix[i][j] == 0)));
    let diagonal = (0..k)
        .map(|t| {
            i64::try_from(left.matrix[t][t])
                .ok()
                .filter(|&v| v != i64::MIN)
                .ok_or_else(overflow)
        })
        .collect::<Result<_>>()?;
    // The column operations act on V from the right: V = (row operations of the transpose)ᵀ.
    Ok(Smith {
        diagonal,
        u: narrow(&left.u)?,
        u_inverse: narrow(&left.u_inverse)?,
        v: narrow(&transpose(&right.u, n))?,
        v_inverse: narrow(&transpose(&right.u_inverse, n))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn product(a: &[Vec<i64>], b: &[Vec<i64>]) -> Vec<Vec<i64>> {
        let inner = b.len();
        let columns = b.first().map_or(0, Vec::len);
        a.iter()
            .map(|row| {
                (0..columns)
                    .map(|j| (0..inner).map(|k| row[k] * b[k][j]).sum())
                    .collect()
            })
            .collect()
    }

    fn unit(m: usize) -> Vec<Vec<i64>> {
        (0..m)
            .map(|i| (0..m).map(|j| i64::from(i == j)).collect())
            .collect()
    }

    /// The Hermite normal form as the module documentation defines it.
    fn is_hermite(h: &Hermite) -> bool {
        let rank = h.pivots.len();
        h.form.iter().enumerate().all(|(i, row)| {
            if i >= rank {
                return row.iter().all(|&v| v == 0);
            }
            let p = h.pivots[i];
            let pivot = row[p];
            row[..p].iter().all(|&v| v == 0)
                && pivot > 0
                && (i == 0 || h.pivots[i - 1] < p)
                && (0..i).all(|k| (0..pivot).contains(&h.form[k][p]))
        })
    }

    #[test]
    fn the_hermite_form_of_a_lattice_is_its_echelon_basis() {
        // The rows (2, 4), (3, 3) span a lattice of index |det| = 6: (3, 3) − (2, 4) = (1, −1),
        // (2, 4) − 2·(1, −1) = (0, 6), and (1, −1) + (0, 6) = (1, 5) has its entry above the pivot 6
        // in [0, 6).
        let h = hermite(&[vec![2, 4], vec![3, 3]]).unwrap();
        assert_eq!(h.form, vec![vec![1, 5], vec![0, 6]]);
        assert_eq!(h.pivots, vec![0, 1]);
        // A dependent row vanishes: ℤ × {0} from (2, 0) and (3, 0).
        let h = hermite(&[vec![2, 0], vec![3, 0]]).unwrap();
        assert_eq!(h.form, vec![vec![1, 0], vec![0, 0]]);
        assert_eq!(h.pivots, vec![0]);
        // No rows, and rows of zeros.
        assert_eq!(hermite(&[]).unwrap().pivots, Vec::<usize>::new());
        let h = hermite(&[vec![0, 0, 0]]).unwrap();
        assert_eq!(h.form, vec![vec![0, 0, 0]]);
        assert_eq!(h.pivots, Vec::<usize>::new());
        // A pivot in the second column: the lattice ℤ(0, 2, 1).
        let h = hermite(&[vec![0, -2, -1]]).unwrap();
        assert_eq!(h.form, vec![vec![0, 2, 1]]);
        assert_eq!(h.pivots, vec![1]);
    }

    #[test]
    fn the_smith_form_has_the_elementary_divisors() {
        // diag(2, 3) has the divisors 1, 6; the lattice of (2, 4), (3, 3) has the index
        // |det| = 6, divisors 1, 6.
        assert_eq!(
            smith(&[vec![2, 0], vec![0, 3]]).unwrap().diagonal,
            vec![1, 6]
        );
        assert_eq!(
            smith(&[vec![2, 4], vec![3, 3]]).unwrap().diagonal,
            vec![1, 6]
        );
        // diag(2, 4, 0): divisors 2, 4, 0.
        let s = smith(&[vec![4, 0, 0], vec![0, 0, 0], vec![0, 0, 2]]).unwrap();
        assert_eq!(s.diagonal, vec![2, 4, 0]);
        // A pivot that divides the entries it clears stays: the reduction of this matrix
        // ends, with the divisors 2, 2 (|det| = 4).
        assert_eq!(
            smith(&[vec![0, -2], vec![-2, -2]]).unwrap().diagonal,
            vec![2, 2]
        );
        // A non-square matrix: (2, 4, 6) has the divisor 2.
        assert_eq!(smith(&[vec![2, 4, 6]]).unwrap().diagonal, vec![2]);
    }

    #[test]
    fn entries_that_do_not_fit_are_overflow() {
        // The pivot of (−2⁶³) is 2⁶³, which does not fit.
        assert!(matches!(
            hermite(&[vec![i64::MIN]]),
            Err(Error::Overflow { .. })
        ));
    }

    /// Products of elementary integer matrices: row i plus k times row j (i ≠ j), and the negation
    /// of a row.
    fn unimodular() -> impl Strategy<Value = Vec<Vec<i64>>> {
        prop::collection::vec((0_usize..3, 0_usize..3, -2_i64..=2), 0..8).prop_map(|steps| {
            let mut w = unit(3);
            for (i, j, k) in steps {
                if i == j {
                    w[i].iter_mut().for_each(|v| *v = -*v);
                } else {
                    for c in 0..3 {
                        w[i][c] += k * w[j][c];
                    }
                }
            }
            w
        })
    }

    fn matrix(m: usize, n: usize) -> impl Strategy<Value = Vec<Vec<i64>>> {
        prop::collection::vec(prop::collection::vec(-6_i64..=6, n), m)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(500))]

        #[test]
        fn hermite_forms_are_reached_by_unimodular_rows(
            a in (1_usize..=4, 1_usize..=3).prop_flat_map(|(m, n)| matrix(m, n)),
        ) {
            let m = a.len();
            let h = hermite(&a).unwrap();
            prop_assert!(is_hermite(&h), "{h:?}");
            prop_assert_eq!(product(&h.u, &a), h.form.clone());
            prop_assert_eq!(product(&h.u, &h.u_inverse), unit(m));
            prop_assert_eq!(product(&h.u_inverse, &h.form), a.clone());
        }

        #[test]
        fn hermite_forms_depend_on_the_lattice_only(
            a in matrix(3, 3),
            w in unimodular(),
        ) {
            // W·A spans the lattice A spans.
            let wa = product(&w, &a);
            prop_assert_eq!(hermite(&wa).unwrap().form, hermite(&a).unwrap().form);
        }

        #[test]
        fn smith_forms_are_reached_by_unimodular_rows_and_columns(
            a in (1_usize..=3, 1_usize..=3).prop_flat_map(|(m, n)| matrix(m, n)),
        ) {
            let (m, n) = (a.len(), a[0].len());
            let s = smith(&a).unwrap();
            let d = product(&product(&s.u, &a), &s.v);
            for (i, row) in d.iter().enumerate() {
                for (j, &v) in row.iter().enumerate() {
                    let expected = if i == j { s.diagonal[i] } else { 0 };
                    prop_assert_eq!(v, expected, "{:?}", d);
                }
            }
            prop_assert!(s.diagonal.iter().all(|&v| v >= 0));
            for pair in s.diagonal.windows(2) {
                prop_assert!(
                    (pair[0] == 0 && pair[1] == 0) || (pair[0] != 0 && pair[1] % pair[0] == 0),
                    "{:?}",
                    s.diagonal
                );
            }
            prop_assert_eq!(product(&s.u, &s.u_inverse), unit(m));
            prop_assert_eq!(product(&s.v, &s.v_inverse), unit(n));
        }
    }
}

//! The Hermite normal form of integer matrices, and the reduced echelon form and null space of
//! the small subspaces of a point group.
//!
//! The Hermite normal form H of an m × n matrix A (rows the generators of a lattice) is the matrix
//! U·A, U an integer matrix of determinant ±1, in row echelon form: its first r rows (r the rank)
//! are not zero, the first non-zero entry of each (its pivot) is positive and lies right of the
//! pivot of the row above, and every entry above a pivot lies in [0, pivot); the other rows are
//! zero. The rows of H span the lattice the rows of A span, and H is the same for every A that
//! spans that lattice. U itself is not formed.
//!
//! The matrices have any number of rows, more than the dimension where a lattice is given by more
//! generators than its rank, so they are vectors of rows rather than the fixed matrices of
//! [`Matrix`](super::Matrix). Each column is reduced as in Euclid's algorithm, the row with the
//! least entry the pivot, which keeps the values on the way small in practice. The arithmetic is
//! exact, in `i128` and, where a value on the way does not fit, again in integers of any length,
//! so that [`Error::Overflow`] means only that an entry of H does not fit in an `i64`.

use std::cmp::Ordering;

use super::exact;
use super::reduction::determinant;
use super::wide::BigInt;
use crate::error::{Error, Result};

const OPERATION: &str = "Hermite normal form";

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

/// The integers the form is computed in: `i128`, where `None` is a value that does not fit, and
/// integers of any length, where every value fits.
trait Integer: Sized {
    fn of(v: i128) -> Self;
    fn is_zero(&self) -> bool;
    fn is_negative(&self) -> bool;
    fn cmp_magnitude(&self, other: &Self) -> Ordering;
    fn negated(&self) -> Option<Self>;
    /// `self − q·x`.
    fn minus_product(&self, q: &Self, x: &Self) -> Option<Self>;
    /// The Euclidean quotient by a non-zero `d`.
    fn quotient(&self, d: &Self) -> Option<Self>;
    fn to_i64(&self) -> Option<i64>;
    fn wide(&self) -> BigInt;
}

impl Integer for i128 {
    fn of(v: i128) -> Self {
        v
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn cmp_magnitude(&self, other: &Self) -> Ordering {
        self.unsigned_abs().cmp(&other.unsigned_abs())
    }
    fn negated(&self) -> Option<Self> {
        self.checked_neg()
    }
    fn minus_product(&self, q: &Self, x: &Self) -> Option<Self> {
        self.checked_sub(q.checked_mul(*x)?)
    }
    fn quotient(&self, d: &Self) -> Option<Self> {
        self.checked_div_euclid(*d)
    }
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self).ok().filter(|&v| v != i64::MIN)
    }
    fn wide(&self) -> BigInt {
        BigInt::from_i128(*self)
    }
}

impl Integer for BigInt {
    fn of(v: i128) -> Self {
        BigInt::from_i128(v)
    }
    fn is_zero(&self) -> bool {
        BigInt::is_zero(self)
    }
    fn is_negative(&self) -> bool {
        BigInt::is_negative(self)
    }
    fn cmp_magnitude(&self, other: &Self) -> Ordering {
        BigInt::cmp_magnitude(self, other)
    }
    fn negated(&self) -> Option<Self> {
        Some(self.neg())
    }
    fn minus_product(&self, q: &Self, x: &Self) -> Option<Self> {
        Some(self.sub(&q.mul(x)))
    }
    fn quotient(&self, d: &Self) -> Option<Self> {
        Some(self.div_rem_euclid(d).0)
    }
    fn to_i64(&self) -> Option<i64> {
        BigInt::to_i64(self)
    }
    fn wide(&self) -> BigInt {
        self.clone()
    }
}

/// Row `target` minus q times row `source`, from column `from` on.
fn subtract<T: Integer>(
    m: &mut [Vec<T>],
    target: usize,
    q: &T,
    source: usize,
    from: usize,
) -> Option<()> {
    for c in from..m[target].len() {
        m[target][c] = m[target][c].minus_product(q, &m[source][c])?;
    }
    Some(())
}

/// The Hermite normal form of a matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
// Used from block 5 on, through the lattices of translations; until then unused outside the tests.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Hermite {
    /// The non-zero rows of H, in order.
    pub(crate) basis: Vec<Vec<i64>>,
    /// The column of the pivot of each row of `basis`.
    pub(crate) pivots: Vec<usize>,
}

/// The integer relations of the rows: a basis of the lattice of the integer vectors c with
/// Σ cₖ·rowₖ = 0, each row `columns` entries. They are the parts in I of the rows of the Hermite
/// form of [rows | I] whose part in the rows is zero: the form is U·[rows | I] = [U·rows | U] with
/// U unimodular, so these rows of U span every relation.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the form does not fit in an `i64`.
///
/// # Panics
///
/// Where a row does not have `columns` entries, a fault of the caller in the crate.
pub(crate) fn relations(rows: &[Vec<i64>], columns: usize) -> Result<Vec<Vec<i64>>> {
    let m = rows.len();
    let augmented: Vec<Vec<i64>> = rows
        .iter()
        .enumerate()
        .map(|(k, row)| {
            assert_eq!(
                row.len(),
                columns,
                "every row has the given number of columns"
            );
            row.iter()
                .copied()
                .chain((0..m).map(|i| i64::from(i == k)))
                .collect()
        })
        .collect();
    let form = hermite(&augmented, columns + m)?;
    Ok(form
        .basis
        .iter()
        .zip(&form.pivots)
        .filter(|&(_, &p)| p >= columns)
        .map(|(row, _)| row[columns..].to_vec())
        .collect())
}

/// The integer relations of the rows as [`relations`] gives them, for rows of entries up to the
/// size of an `i128`, with entries of any length: nothing overflows.
///
/// # Panics
///
/// Where a row does not have `columns` entries, a fault of the caller in the crate.
pub(crate) fn relations_wide(rows: &[Vec<i128>], columns: usize) -> Vec<Vec<BigInt>> {
    let m = rows.len();
    let augmented: Vec<Vec<i128>> = rows
        .iter()
        .enumerate()
        .map(|(k, row)| {
            assert_eq!(
                row.len(),
                columns,
                "every row has the given number of columns"
            );
            row.iter()
                .copied()
                .chain((0..m).map(|i| i128::from(i == k)))
                .collect()
        })
        .collect();
    let (basis, pivots) = echelon::<i128>(of(&augmented), columns + m).map_or_else(
        || {
            let (b, p) = echelon::<BigInt>(of(&augmented), columns + m)
                .expect("integers of any length do not overflow");
            (wide(&b), p)
        },
        |(b, p)| (wide(&b), p),
    );
    basis
        .into_iter()
        .zip(pivots)
        .filter(|&(_, p)| p >= columns)
        .map(|(row, _)| row[columns..].to_vec())
        .collect()
}

fn of<T: Integer>(rows: &[Vec<i128>]) -> Vec<Vec<T>> {
    rows.iter()
        .map(|row| row.iter().map(|&v| T::of(v)).collect())
        .collect()
}

/// A basis of the integers of `rank` coordinates whose first vectors are `rows`, which extend to
/// one: the rows of a unimodular matrix. With U·[Rᵀ | I] = [H | U] in Hermite normal form, H has
/// the identity above zeros, as the rows extend to a basis, so that R·Uᵀ = [I | 0] and the rows
/// of (U⁻¹)ᵀ, the cofactors of U times det U = ±1, are a basis that begins with R.
///
/// # Panics
///
/// Where the rows do not extend to a basis, or a row does not have `rank` entries, a fault of the
/// caller in the crate.
pub(crate) fn completed(rows: &[Vec<BigInt>], rank: usize) -> Vec<Vec<BigInt>> {
    let m = rows.len();
    let transposed: Vec<Vec<BigInt>> = (0..rank)
        .map(|i| {
            rows.iter()
                .map(|r| r[i].clone())
                .chain((0..rank).map(|j| BigInt::from_i64(i64::from(i == j))))
                .collect()
        })
        .collect();
    let (form, pivots) =
        echelon::<BigInt>(transposed, m + rank).expect("integers of any length do not overflow");
    assert!(
        (0..m).all(|i| pivots[i] == i && form[i][i] == BigInt::from_i64(1)),
        "the rows extend to a basis"
    );
    let u: Vec<Vec<BigInt>> = form.iter().map(|r| r[m..].to_vec()).collect();
    let det = determinant(&u);
    let basis: Vec<Vec<BigInt>> = (0..rank)
        .map(|i| {
            (0..rank)
                .map(|j| {
                    let minor: Vec<Vec<BigInt>> = u
                        .iter()
                        .enumerate()
                        .filter(|&(k, _)| k != i)
                        .map(|(_, r)| {
                            r.iter()
                                .enumerate()
                                .filter(|&(l, _)| l != j)
                                .map(|(_, x)| x.clone())
                                .collect()
                        })
                        .collect();
                    let cofactor = determinant(&minor).mul(&det);
                    if (i + j) % 2 == 0 {
                        cofactor
                    } else {
                        cofactor.neg()
                    }
                })
                .collect()
        })
        .collect();
    assert_eq!(
        &basis[..m],
        rows,
        "the completed basis begins with the rows"
    );
    basis
}

fn wide<T: Integer>(rows: &[Vec<T>]) -> Vec<Vec<BigInt>> {
    rows.iter()
        .map(|r| r.iter().map(Integer::wide).collect())
        .collect()
}

/// The Hermite normal form of the matrix whose rows are `rows`, each of `columns` entries.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the form does not fit in an `i64`; an entry −2⁶³ counts
/// as not fitting, since it has no negation.
///
/// # Panics
///
/// Where a row does not have `columns` entries, a fault of the caller in the crate.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn hermite(rows: &[Vec<i64>], columns: usize) -> Result<Hermite> {
    assert!(
        rows.iter().all(|r| r.len() == columns),
        "every row of the matrix has the given number of columns"
    );
    match form::<i128>(rows, columns) {
        Some(result) => result,
        None => form::<BigInt>(rows, columns).expect("integers of any length do not overflow"),
    }
}

/// The form computed in the integers `T`: `None` where a value on the way does not fit in them,
/// [`Error::Overflow`] where an entry of the form does not fit in an `i64`.
fn form<T: Integer>(rows: &[Vec<i64>], columns: usize) -> Option<Result<Hermite>> {
    let rows: Vec<Vec<i128>> = rows
        .iter()
        .map(|row| row.iter().map(|&v| i128::from(v)).collect())
        .collect();
    let (basis, pivots) = echelon::<T>(of(&rows), columns)?;
    let basis = basis
        .iter()
        .map(|r| r.iter().map(|v| v.to_i64().ok_or_else(overflow)).collect())
        .collect::<Result<_>>();
    Some(basis.map(|basis| Hermite { basis, pivots }))
}

/// The non-zero rows of the form computed in the integers `T`, and the columns of their pivots:
/// `None` where a value on the way does not fit in them.
fn echelon<T: Integer>(mut m: Vec<Vec<T>>, columns: usize) -> Option<(Vec<Vec<T>>, Vec<usize>)> {
    let mut pivots = Vec::new();
    let mut row = 0;
    for column in 0..columns {
        if row == m.len() {
            break;
        }
        // Euclid's algorithm on the column from `row` down, by unimodular row steps: the row with
        // the least non-zero entry is swapped into `row`, and every row below is reduced by it to a
        // remainder, until no entry below is left. Each pass makes the least entry smaller.
        loop {
            let least = (row..m.len())
                .filter(|&k| !m[k][column].is_zero())
                .min_by(|&a, &b| m[a][column].cmp_magnitude(&m[b][column]));
            let Some(least) = least else { break };
            m.swap(row, least);
            let mut cleared = true;
            for k in row + 1..m.len() {
                if m[k][column].is_zero() {
                    continue;
                }
                let q = m[k][column].quotient(&m[row][column])?;
                subtract(&mut m, k, &q, row, column)?;
                cleared &= m[k][column].is_zero();
            }
            if cleared {
                break;
            }
        }
        if m[row][column].is_zero() {
            continue;
        }
        if m[row][column].is_negative() {
            for v in &mut m[row][column..] {
                *v = v.negated()?;
            }
        }
        // The entries above the pivot into [0, pivot).
        for i in 0..row {
            let q = m[i][column].quotient(&m[row][column])?;
            if !q.is_zero() {
                subtract(&mut m, i, &q, row, column)?;
            }
        }
        pivots.push(column);
        row += 1;
    }
    m.truncate(pivots.len());
    Some((m, pivots))
}

/// The vectors of a point group are small.
const SMALL: &str = "the vectors of a point group have small entries";

/// The reduced row echelon form of a set of vectors of dimension N over the rationals, each row
/// scaled to coprime integers with a positive pivot, and the columns of the pivots: the same for
/// every set that spans the same subspace. Unlike the Hermite normal form it describes a subspace,
/// not a lattice. For the small vectors of a point group, by
/// [`exact::integer_primitive_echelon`].
///
/// # Panics
///
/// Where an entry of the form does not fit, a fault of the caller in the crate.
pub(crate) fn primitive_echelon<const N: usize>(
    vectors: &[[i64; N]],
) -> (Vec<[i64; N]>, Vec<usize>) {
    exact::integer_primitive_echelon(vectors, "echelon form of a point group").expect(SMALL)
}

/// A basis of the integer vectors v of dimension N with A·v = 0 for the rows A, each primitive,
/// one for each free column of the echelon form, positive there, by [`exact::integer_nullspace`].
///
/// # Panics
///
/// Where a component does not fit, a fault of the caller in the crate.
pub(crate) fn nullspace<const N: usize>(rows: &[[i64; N]]) -> Vec<[i64; N]> {
    exact::integer_nullspace(rows, "null space of a point group").expect(SMALL)
}

#[cfg(test)]
mod tests {
    use super::{nullspace, primitive_echelon, relations};

    #[test]
    fn the_relations_of_rows_are_a_basis_of_the_integer_combinations_that_vanish() {
        // 2·(1, 2) − (2, 4) = 0, and (3, 6) − 3·(1, 2) = 0: a basis of the relations
        // of the three rows spans both, (2, −1, 0) and (3, 0, −1).
        let rows = [vec![1, 2], vec![2, 4], vec![3, 6]];
        let found = relations(&rows, 2).unwrap();
        assert_eq!(found.len(), 2);
        for c in &found {
            let sum = c.iter().zip(&rows).fold([0, 0], |s, (&k, row)| {
                [s[0] + k * row[0], s[1] + k * row[1]]
            });
            assert_eq!(sum, [0, 0]);
        }
        // Two bases span one lattice of rank 2 where their 2 × 2 minors agree up to the sign:
        // those of (2, −1, 0), (3, 0, −1) are 3, −2, 1.
        let minors =
            |a: &[i64], b: &[i64]| [(0, 1), (0, 2), (1, 2)].map(|(i, j)| a[i] * b[j] - a[j] * b[i]);
        let m = minors(&found[0], &found[1]);
        assert!(m == [3, -2, 1] || m == [-3, 2, -1], "{m:?}");
        // Rows independent over the rationals have no relation; (2) and (3) have (3, −2), not
        // (6, −4).
        assert_eq!(
            relations(&[vec![1, 0], vec![0, 1]], 2).unwrap(),
            Vec::<Vec<i64>>::new()
        );
        let found = relations(&[vec![2], vec![3]], 1).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].iter().map(|x| x.abs()).collect::<Vec<_>>(), [3, 2]);
    }

    #[test]
    fn the_echelon_form_is_the_same_for_every_basis_of_a_subspace() {
        let plane = primitive_echelon(&[[1, 1, 0], [0, 0, 1]]);
        assert_eq!(plane, (vec![[1, 1, 0], [0, 0, 1]], vec![0, 2]));
        assert_eq!(
            primitive_echelon(&[[2, 2, 3], [-1, -1, 1], [0, 0, 0]]),
            plane
        );
        assert_eq!(
            primitive_echelon(&[[0, -2, 4]]),
            (vec![[0, 1, -2]], vec![1])
        );
        assert_eq!(primitive_echelon::<3>(&[]), (vec![], vec![]));
        let full = [[0, 2, 0], [3, 0, 0], [1, 1, -1]];
        assert_eq!(
            primitive_echelon(&full),
            (vec![[1, 0, 0], [0, 1, 0], [0, 0, 1]], vec![0, 1, 2])
        );
        assert_eq!(nullspace(&full), Vec::<[i64; 3]>::new());
    }

    #[test]
    fn the_echelon_form_describes_a_subspace_in_one_and_two_dimensions() {
        assert_eq!(primitive_echelon(&[[-4]]), (vec![[1]], vec![0]));
        assert_eq!(primitive_echelon(&[[0], [0]]), (vec![], vec![]));
        let line = (vec![[1, -1]], vec![0]);
        assert_eq!(primitive_echelon(&[[2, -2]]), line);
        assert_eq!(primitive_echelon(&[[-3, 3], [1, -1]]), line);
        assert_eq!(
            primitive_echelon(&[[1, 1], [1, -1]]),
            (vec![[1, 0], [0, 1]], vec![0, 1])
        );
        assert_eq!(primitive_echelon(&[[0, 5]]), (vec![[0, 1]], vec![1]));
    }

    /// The rows have the given rank, their null space the dimension N less it, and each of its
    /// vectors is primitive and normal to every row.
    fn holds_for<const N: usize>(rows: &[[i64; N]], rank: usize) {
        let basis = nullspace(rows);
        assert_eq!(primitive_echelon(rows).0.len(), rank, "{rows:?}");
        assert_eq!(basis.len(), N - rank, "{rows:?}");
        for v in &basis {
            let g = v.iter().fold(0, |g: u128, &x| {
                crate::math::integer::gcd_u128(g, u128::from(x.unsigned_abs()))
            });
            assert_eq!(g, 1, "{v:?} of {rows:?}");
            for r in rows {
                assert_eq!((0..N).map(|i| r[i] * v[i]).sum::<i64>(), 0, "{rows:?}");
            }
        }
    }

    #[test]
    fn the_null_space_is_normal_to_the_rows() {
        for (rows, rank) in [
            (vec![[1, 1, 0]], 1),
            (vec![[1, -1, 0], [0, 1, -1]], 2),
            (vec![[2, 1, 0], [0, 0, 3]], 2),
            (vec![[1, 1, 0], [2, 2, 0], [-1, -1, 0]], 1),
            (vec![[1, 2, 3], [0, 1, 4], [5, 6, 0]], 3),
            (vec![], 0),
        ] {
            holds_for::<3>(&rows, rank);
        }
        for (rows, rank) in [
            (vec![[2, -2]], 1),
            (vec![[1, 1], [1, -1]], 2),
            (vec![[0, 3]], 1),
            (vec![], 0),
        ] {
            holds_for::<2>(&rows, rank);
        }
        for (rows, rank) in [(vec![[2]], 1), (vec![[0]], 0), (vec![], 0)] {
            holds_for::<1>(&rows, rank);
        }
        assert_eq!(nullspace(&[[1, -1, 0], [0, 1, -1]]), vec![[1, 1, 1]]);
        assert_eq!(nullspace(&[[2, -2]]), vec![[1, 1]]);
        assert_eq!(nullspace(&[[0, 3]]), vec![[1, 0]]);
        assert_eq!(nullspace::<2>(&[]), vec![[1, 0], [0, 1]]);
        assert_eq!(nullspace(&[[-2]]), Vec::<[i64; 1]>::new());
        assert_eq!(nullspace(&[[0]]), vec![[1]]);
    }

    use super::*;
    use proptest::prelude::*;

    /// The Hermite normal form as the module documentation defines it.
    fn is_hermite(h: &Hermite) -> bool {
        h.basis.iter().enumerate().all(|(i, row)| {
            let p = h.pivots[i];
            let pivot = row[p];
            row[..p].iter().all(|&v| v == 0)
                && pivot > 0
                && (i == 0 || h.pivots[i - 1] < p)
                && (0..i).all(|k| (0..pivot).contains(&h.basis[k][p]))
        })
    }

    /// Whether the integer vector v is an integer combination of the rows of the echelon basis h:
    /// solved from the first pivot on, exactly.
    fn in_span(h: &Hermite, v: &[i64]) -> bool {
        let mut v: Vec<i128> = v.iter().map(|&x| i128::from(x)).collect();
        for (row, &p) in h.basis.iter().zip(&h.pivots) {
            if v[..p].iter().any(|&x| x != 0) {
                return false;
            }
            let pivot = i128::from(row[p]);
            if v[p] % pivot != 0 {
                return false;
            }
            let q = v[p] / pivot;
            for (x, &b) in v.iter_mut().zip(row) {
                *x -= q * i128::from(b);
            }
        }
        v.iter().all(|&x| x == 0)
    }

    /// The determinant of the n × n matrix of the rows `rows`, n ≤ 3.
    fn det(rows: &[&Vec<i64>]) -> i128 {
        let e = |i: usize, j: usize| i128::from(rows[i][j]);
        match rows.len() {
            1 => e(0, 0),
            2 => e(0, 0) * e(1, 1) - e(0, 1) * e(1, 0),
            _ => {
                e(0, 0) * (e(1, 1) * e(2, 2) - e(1, 2) * e(2, 1))
                    - e(0, 1) * (e(1, 0) * e(2, 2) - e(1, 2) * e(2, 0))
                    + e(0, 2) * (e(1, 0) * e(2, 1) - e(1, 1) * e(2, 0))
            }
        }
    }

    /// The gcd of the n × n minors of an m × n matrix, n ≤ 3: the index in ℤⁿ of the lattice its
    /// rows span where that lattice has rank n, 0 otherwise.
    fn index(a: &[Vec<i64>], n: usize) -> i128 {
        fn visit(a: &[Vec<i64>], n: usize, start: usize, chosen: &mut Vec<usize>, g: &mut i128) {
            if chosen.len() == n {
                let rows: Vec<&Vec<i64>> = chosen.iter().map(|&i| &a[i]).collect();
                *g = i128::try_from(crate::math::integer::gcd_u128(
                    g.unsigned_abs(),
                    det(&rows).unsigned_abs(),
                ))
                .unwrap();
                return;
            }
            for i in start..a.len() {
                chosen.push(i);
                visit(a, n, i + 1, chosen, g);
                chosen.pop();
            }
        }
        let mut g = 0;
        visit(a, n, 0, &mut Vec::new(), &mut g);
        g
    }

    fn pivot_product(h: &Hermite) -> i128 {
        h.basis
            .iter()
            .zip(&h.pivots)
            .map(|(r, &p)| i128::from(r[p]))
            .product()
    }

    #[test]
    fn the_hermite_form_of_a_lattice_is_its_echelon_basis() {
        // The rows (2, 4), (3, 3) span a lattice of index |det| = 6: (3, 3) − (2, 4) = (1, −1),
        // (2, 4) − 2·(1, −1) = (0, 6), and (1, −1) + (0, 6) = (1, 5) has its entry above the pivot 6
        // in [0, 6).
        let h = hermite(&[vec![2, 4], vec![3, 3]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![1, 5], vec![0, 6]]);
        assert_eq!(h.pivots, vec![0, 1]);
        // A dependent row vanishes: ℤ × {0} from (2, 0) and (3, 0).
        let h = hermite(&[vec![2, 0], vec![3, 0]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0]]);
        assert_eq!(h.pivots, vec![0]);
        // No rows, and rows of zeros.
        assert_eq!(hermite(&[], 3).unwrap().pivots, Vec::<usize>::new());
        let h = hermite(&[vec![0, 0, 0]], 3).unwrap();
        assert_eq!(h.basis, Vec::<Vec<i64>>::new());
        // A pivot in the second column: the lattice ℤ(0, 2, 1).
        let h = hermite(&[vec![0, -2, -1]], 3).unwrap();
        assert_eq!(h.basis, vec![vec![0, 2, 1]]);
        assert_eq!(h.pivots, vec![1]);
        // A pivot that divides the entry it clears stays.
        let h = hermite(&[vec![0, -2], vec![-2, -2]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![2, 0], vec![0, 2]]);
    }

    #[test]
    fn more_generators_than_the_rank_give_a_small_basis() {
        // Six and four generators of lattices of rank 3: the forms are small, whatever the size
        // of a transformation that reaches them.
        let six = [
            vec![4, -10, 10],
            vec![-7, -2, 10],
            vec![5, -4, -8],
            vec![8, 9, 9],
            vec![5, 4, 6],
            vec![-9, -2, 9],
        ];
        let h = hermite(&six, 3).unwrap();
        assert!(is_hermite(&h));
        assert_eq!(h.pivots.len(), 3);
        assert_eq!(pivot_product(&h), index(&six, 3));
        let four = [
            vec![-248, 971, 903],
            vec![-527, -17, -801],
            vec![565, 502, -146],
            vec![-105, -250, -605],
        ];
        let h = hermite(&four, 3).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]]);
    }

    #[test]
    fn entries_that_do_not_fit_are_overflow() {
        // The pivot of (−2⁶³) is 2⁶³, which does not fit.
        assert!(matches!(
            hermite(&[vec![i64::MIN]], 1),
            Err(Error::Overflow { .. })
        ));
        // Entries near 2⁶³ in the input and in the form.
        let big = i64::MAX;
        let h = hermite(&[vec![1, big], vec![0, big]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0], vec![0, big]]);
        let h = hermite(&[vec![big, 1], vec![big - 1, 1]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0], vec![0, 1]]);
    }

    #[test]
    fn forms_with_large_values_on_the_way_are_exact() {
        // Seven generators of entries up to 602: gathering the gcd of a column row by row takes
        // the later columns beyond i128.
        let a = vec![
            vec![-8, -212, 0],
            vec![476, -144, 402],
            vec![562, -60, 0],
            vec![419, -188, 407],
            vec![206, -602, 108],
            vec![159, 515, 522],
            vec![-504, -22, -36],
        ];
        let h = hermite(&a, 3).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0, 1], vec![0, 1, 1], vec![0, 0, 2]]);
        assert_eq!(pivot_product(&h), index(&a, 3));
        // Both arithmetics give the same form where both apply.
        assert_eq!(form::<BigInt>(&a, 3), form::<i128>(&a, 3));
        // Generators at the end of the range.
        let big = i64::MAX;
        let h = hermite(&[vec![big, big - 1], vec![big - 1, big - 2]], 2).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0], vec![0, 1]]);
        let h = hermite(&[vec![big, 0, 0], vec![0, big, 0], vec![0, 0, big]], 3).unwrap();
        assert_eq!(
            h.basis,
            vec![vec![big, 0, 0], vec![0, big, 0], vec![0, 0, big]]
        );
        // An entry −2⁶³ of the form, not a pivot, does not fit.
        assert_eq!(hermite(&[vec![1, i64::MIN]], 2), Err(overflow()));
    }

    #[test]
    fn a_value_beyond_i128_on_the_way_is_computed_in_integers_of_any_length() {
        // Four generators of entries below 10⁹ that span ℤ³, whose Euclidean steps take a later
        // column beyond i128.
        let a = vec![
            vec![-386_261_371, 28_089_572, 387_807_013],
            vec![-588_337_361, 41_063_373, -328_014_418],
            vec![-261_238_919, -677_959_141, -234_024_437],
            vec![570_979_795, 485_013_704, -6_866_243],
        ];
        assert_eq!(form::<i128>(&a, 3), None);
        let h = hermite(&a, 3).unwrap();
        assert_eq!(h.basis, vec![vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]]);
        assert_eq!(pivot_product(&h), index(&a, 3));
    }

    fn matrix(m: usize, n: usize, size: i64) -> impl Strategy<Value = Vec<Vec<i64>>> {
        prop::collection::vec(prop::collection::vec(-size..=size, n), m)
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1000))]

        #[test]
        fn hermite_forms_are_bases_of_the_lattice(
            (a, n) in (0_usize..=8, 1_usize..=3, prop::sample::select(vec![6_i64, 100, 1000]))
                .prop_flat_map(|(m, n, size)| (matrix(m, n, size), Just(n))),
        ) {
            let h = hermite(&a, n).unwrap();
            prop_assert!(is_hermite(&h), "{h:?}");
            // Every generator lies in the span of the form; the form lies in the lattice of the
            // generators (it comes from them by unimodular steps), and for rank n both have the
            // index that the gcd of the minors of the generators gives.
            for row in &a {
                prop_assert!(in_span(&h, row), "{row:?} not in {h:?}");
            }
            if h.pivots.len() == n {
                prop_assert_eq!(pivot_product(&h), index(&a, n));
            } else {
                prop_assert_eq!(index(&a, n), 0);
            }
        }

        #[test]
        fn hermite_forms_depend_on_the_lattice_only(
            a in matrix(3, 3, 6),
            steps in prop::collection::vec((0_usize..3, 0_usize..3, -2_i64..=2), 0..8),
        ) {
            // Unimodular row steps: row i plus k times row j (i ≠ j), the negation of a row.
            let mut b = a.clone();
            for (i, j, k) in steps {
                if i == j {
                    b[i].iter_mut().for_each(|v| *v = -*v);
                } else {
                    for c in 0..3 {
                        b[i][c] += k * b[j][c];
                    }
                }
            }
            prop_assert_eq!(hermite(&b, 3), hermite(&a, 3));
        }
    }
}

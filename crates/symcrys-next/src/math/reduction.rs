//! The reduction of a basis of a lattice and the integer vectors at which a positive definite
//! quadratic form stays below a bound, exactly: the reduction of Lenstra, Lenstra and Lovász (in
//! two dimensions that of Lagrange and Gauss), and the enumeration of Fincke and Pohst in a reduced
//! basis. Every value is a fraction of integers of any length, so that nothing overflows.

use std::cmp::Ordering;

use super::exact::{BigFraction, Equation, reduced};
use super::wide::BigInt;

/// The parameter δ = 3/4 of the condition of Lovász, dₖ ≥ (δ − μₖ,ₖ₋₁²)·dₖ₋₁, part of the
/// definition of an LLL-reduced basis (Lenstra, Lenstra and Lovász, Math. Ann. 261 (1982),
/// 515–534): with it the reduction ends after a number of swaps bounded by the sizes of the basis.
/// No tolerance: every comparison is exact.
const LOVASZ: (i64, i64) = (3, 4);

pub(crate) fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

/// The scalar product, in lowest terms: the values of nested computations would grow with each
/// step otherwise.
pub(crate) fn dot(a: &[BigFraction], b: &[BigFraction]) -> BigFraction {
    a.iter()
        .zip(b)
        .fold(integer(0), |s, (x, y)| s.add(&x.mul(y)))
        .lowest()
}

/// The solution of the square system a·x = b of `a.len()` unknowns, none where a is singular.
/// The system is solved in the exact echelon form of the core, its unknowns padded to N.
pub(crate) fn solve<const N: usize>(
    a: &[Vec<BigFraction>],
    b: &[BigFraction],
) -> Option<Vec<BigFraction>> {
    let n = a.len();
    let system: Vec<Equation<N>> = a
        .iter()
        .zip(b)
        .map(|(row, value)| {
            let padded: [BigFraction; N] =
                std::array::from_fn(|j| row.get(j).cloned().unwrap_or_else(|| integer(0)));
            (padded, value.clone())
        })
        .collect();
    let (equations, pivots) = reduced(system)?;
    if pivots.len() != n || pivots.iter().enumerate().any(|(i, &p)| i != p) {
        return None;
    }
    Some(equations.into_iter().map(|e| e.1.lowest()).collect())
}

/// The determinant of a square integer matrix, by expansion along the first row; 1 for the matrix
/// of no rows.
pub(crate) fn determinant(rows: &[Vec<BigInt>]) -> BigInt {
    let Some((first, rest)) = rows.split_first() else {
        return BigInt::from_i64(1);
    };
    first
        .iter()
        .enumerate()
        .fold(BigInt::from_i64(0), |s, (j, x)| {
            let minor: Vec<Vec<BigInt>> = rest
                .iter()
                .map(|row| {
                    row.iter()
                        .enumerate()
                        .filter(|&(k, _)| k != j)
                        .map(|(_, y)| y.clone())
                        .collect()
                })
                .collect();
            let term = x.mul(&determinant(&minor));
            if j % 2 == 0 {
                s.add(&term)
            } else {
                s.sub(&term)
            }
        })
}

/// A positive definite quadratic form zᵀ·A·z − 2·hᵀ·z + c on integer vectors z, with its
/// decomposition L·D·Lᵀ for the enumeration of the z below a bound.
pub(crate) struct Quadratic {
    a: Vec<Vec<BigFraction>>,
    /// The real minimum A⁻¹·h.
    pub(crate) centre: Vec<BigFraction>,
    /// The diagonal D and the unit lower triangle L of A = L·D·Lᵀ.
    d: Vec<BigFraction>,
    l: Vec<Vec<BigFraction>>,
}

impl Quadratic {
    /// The form with the matrix A and its real minimum c = A⁻¹·h.
    pub(crate) fn new(a: Vec<Vec<BigFraction>>, centre: Vec<BigFraction>) -> Self {
        let (d, l) = decomposition(&a);
        Self { a, centre, d, l }
    }

    /// (z − c)ᵀ·A·(z − c) for the real minimum c.
    pub(crate) fn excess(&self, z: &[BigInt]) -> BigFraction {
        let r: Vec<BigFraction> = z
            .iter()
            .zip(&self.centre)
            .map(|(x, c)| BigFraction::integer(x).sub(c))
            .collect();
        let ar: Vec<BigFraction> = self.a.iter().map(|row| dot(row, &r)).collect();
        dot(&r, &ar)
    }

    /// The integer vector of the rounded real minimum.
    pub(crate) fn rounded(&self) -> Vec<BigInt> {
        self.centre.iter().map(nearest_integer).collect()
    }

    /// Every integer z with (z − c)ᵀ·A·(z − c) ≤ bound: per coordinate from the last, the integers
    /// within the bound left by those after it, as (z − c)ᵀA(z − c) = Σᵢ dᵢ·(Σ_{j≥i} Lⱼᵢ(zⱼ − cⱼ))².
    pub(crate) fn within(&self, bound: &BigFraction) -> Vec<Vec<BigInt>> {
        let n = self.d.len();
        let mut out = Vec::new();
        let mut z = vec![BigInt::from_i64(0); n];
        self.descend(n, bound, &mut z, &mut out);
        out
    }

    fn descend(
        &self,
        i: usize,
        left: &BigFraction,
        z: &mut Vec<BigInt>,
        out: &mut Vec<Vec<BigInt>>,
    ) {
        if i == 0 {
            out.push(z.clone());
            return;
        }
        let i = i - 1;
        // The centre of coordinate i given those after it: cᵢ − Σ_{j>i} Lⱼᵢ(zⱼ − cⱼ).
        let centre = (i + 1..self.d.len())
            .fold(self.centre[i].clone(), |s, j| {
                s.sub(&self.l[j][i].mul(&BigFraction::integer(&z[j]).sub(&self.centre[j])))
            })
            .lowest();
        let cost = |x: &BigInt| {
            let r = BigFraction::integer(x).sub(&centre);
            self.d[i].mul(&r).mul(&r).lowest()
        };
        let start = nearest_integer(&centre);
        for direction in [1_i64, -1] {
            let mut x = if direction == 1 {
                start.clone()
            } else {
                start.add(&BigInt::from_i64(-1))
            };
            loop {
                let c = cost(&x);
                if c.cmp_value(left) == Ordering::Greater {
                    break;
                }
                z[i] = x.clone();
                self.descend(i, &left.sub(&c).lowest(), z, out);
                x = x.add(&BigInt::from_i64(direction));
            }
        }
    }
}

/// The decomposition A = L·D·Lᵀ of a positive definite form: the diagonal D and the unit lower
/// triangle L, the Gram–Schmidt coefficients of its basis.
pub(crate) fn decomposition(a: &[Vec<BigFraction>]) -> (Vec<BigFraction>, Vec<Vec<BigFraction>>) {
    let n = a.len();
    let mut d: Vec<BigFraction> = Vec::with_capacity(n);
    let mut l = vec![vec![integer(0); n]; n];
    for j in 0..n {
        let dj = (0..j)
            .fold(a[j][j].clone(), |s, k| {
                s.sub(&l[j][k].mul(&l[j][k]).mul(&d[k]))
            })
            .lowest();
        for i in j + 1..n {
            let v = (0..j).fold(a[i][j].clone(), |s, k| {
                s.sub(&l[i][k].mul(&l[j][k]).mul(&d[k]))
            });
            l[i][j] = v
                .div(&dj)
                .expect("a positive definite form has positive pivots")
                .lowest();
        }
        l[j][j] = integer(1);
        d.push(dj);
    }
    (d, l)
}

/// The form U·A·Uᵀ in the basis whose vectors are the rows of U.
fn transformed(a: &[Vec<BigFraction>], u: &[Vec<BigInt>]) -> Vec<Vec<BigFraction>> {
    let rows: Vec<Vec<BigFraction>> = u
        .iter()
        .map(|r| r.iter().map(BigFraction::integer).collect())
        .collect();
    let ar: Vec<Vec<BigFraction>> = rows
        .iter()
        .map(|r| a.iter().map(|column| dot(column, r)).collect())
        .collect();
    rows.iter()
        .map(|r| ar.iter().map(|x| dot(r, x)).collect())
        .collect()
}

/// A basis of the integer vectors reduced in the positive definite form A (Lenstra, Lenstra and
/// Lovász, with δ = 3/4), exactly: the unimodular U whose rows are the new basis vectors, and
/// U·A·Uᵀ. In a reduced basis the integer vectors near the real minimum of a form are few, so that
/// the enumeration below stays small however oblique the basis given (in two dimensions the
/// reduction of Lagrange and Gauss).
pub(crate) fn reduced_basis(a: &[Vec<BigFraction>]) -> (Vec<Vec<BigInt>>, Vec<Vec<BigFraction>>) {
    let n = a.len();
    let mut u: Vec<Vec<BigInt>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| BigInt::from_i64(i64::from(i == j)))
                .collect()
        })
        .collect();
    let mut g = a.to_vec();
    let delta = integer(LOVASZ.0)
        .div(&integer(LOVASZ.1))
        .expect("the parameter is a fraction");
    let mut k = 1;
    while k < n {
        for j in (0..k).rev() {
            let (_, l) = decomposition(&g);
            let q = nearest_integer(&l[k][j]);
            if !q.is_zero() {
                let step: Vec<BigInt> = u[j].iter().map(|x| x.mul(&q)).collect();
                for (x, s) in u[k].iter_mut().zip(step) {
                    *x = x.sub(&s);
                }
                g = transformed(a, &u);
            }
        }
        let (d, l) = decomposition(&g);
        let mu = &l[k][k - 1];
        let lovasz = delta.sub(&mu.mul(mu)).mul(&d[k - 1]);
        if d[k].cmp_value(&lovasz) == Ordering::Less {
            u.swap(k, k - 1);
            g = transformed(a, &u);
            k = (k - 1).max(1);
        } else {
            k += 1;
        }
    }
    (u, g)
}

/// The nearest integer, ⌊x + 1/2⌋.
pub(crate) fn nearest_integer(x: &BigFraction) -> BigInt {
    let half = integer(1).div(&integer(2)).expect("2 is not zero");
    x.add(&half).floor_quotient(1)
}

#[cfg(test)]
mod tests;

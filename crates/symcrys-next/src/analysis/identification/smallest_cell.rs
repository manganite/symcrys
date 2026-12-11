//! The change of basis that carries the default setting of a point group onto a caller's linear
//! parts: the smallest cell of the form of the default setting in the caller's lattice
//! (`docs/conventions.md`, "Groups of a list of operations").
//!
//! The change is found through Q = P⁻¹, whose columns are the basis vectors of the default setting
//! written in the caller's basis: W′ = P⁻¹WP is W′Q = QW. For an isomorphism φ of the default
//! group onto the caller's that keeps determinant and trace, the solutions Q of W′·Q = Q·W, for
//! each operation W of the default setting and its image W′ under φ, form a space over ℚ that holds an invertible Q, since two rational representations of a finite
//! group with one character are equivalent over ℚ; its integer solutions, the cells of the form of
//! the default setting whose basis vectors are lattice vectors, form a lattice, and |det Q| is the
//! number of lattice points in such a cell.
//!
//! The smallest cell is found in parts. The basis vectors of the default setting fall into blocks,
//! the classes of the indices that some generator couples (a non-zero entry in row j and column
//! k couples j and k); the blocks of
//! one vector, which every operation maps onto ±itself, with equal signs form one part, and each
//! larger block is a part of its own. A part spans the space of a constituent of the
//! representation, and Q carries it into the space of the caller's matching constituent, so that
//! |det Q| is the index in ℤᴺ of the sum of the lattices of the caller's constituents times the
//! index of the image of each part in the lattice of its constituent:
//!
//! - on a part of single vectors each operation is a sign, and any basis of the integer vectors
//!   of the caller's common eigenspace with these signs is an image of index 1;
//! - a larger block is an irreducible constituent that occurs once, so that by Schur's lemma each
//!   solution that is not zero on it is invertible there: the solutions on it are a space of
//!   dimension 1 over ℚ, ℚ(i) or ℚ(ω), the only fields of such solutions in at most three
//!   dimensions, of dimension 1 or 2 over ℚ. In dimension 1 the least index is that of the
//!   primitive solution X and of −X; in dimension 2 the index is a definite binary quadratic form
//!   of the coefficients, whose least values lie among ±u, ±v, ±(u ± v) for a basis (u, v)
//!   reduced by Lagrange's reduction.
//!
//! The least index over every φ is the smallest cell. Among its Q the one taken has the least
//! largest entry and then comes first in reading order (−1 < 0 < 1); a part of single vectors has
//! infinitely many bases, but only finitely many within a bound on the entries; the least bound
//! with a choice is found by bisection below the largest entry of a first choice of every
//! candidate, which has one.

use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::math::integer::gcd_u128;
use crate::math::normal_form::{hermite, relations};

const OPERATION: &str = "change of basis of a point group";

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

/// The matrices of a finite group with the index of each product.
struct Table<const N: usize> {
    matrices: Vec<Matrix<i64, N>>,
    product: Vec<Vec<usize>>,
    identity: usize,
}

impl<const N: usize> Table<N> {
    /// # Panics
    ///
    /// Where the matrices are no group, a fault of the crate.
    fn of(matrices: &[Matrix<i64, N>]) -> Self {
        let index = |m: &Matrix<i64, N>| {
            matrices
                .iter()
                .position(|x| x == m)
                .expect("the matrices of a point group are closed under products")
        };
        let product = matrices
            .iter()
            .map(|a| {
                matrices
                    .iter()
                    .map(|b| {
                        index(
                            &a.checked_mul(b)
                                .expect("the product of two operations of a group fits"),
                        )
                    })
                    .collect()
            })
            .collect();
        Self {
            matrices: matrices.to_vec(),
            product,
            identity: index(&Matrix::identity()),
        }
    }

    /// The determinant and trace of the matrix `i`.
    fn kind(&self, i: usize) -> (i64, i64) {
        let w = &self.matrices[i];
        (
            w.det().expect("a point operation has determinant ±1"),
            w.trace().expect("a point operation has a small trace"),
        )
    }
}

/// A part of the basis vectors of the default setting: their indices, and the signs of the
/// generators on them where each is a single vector that every operation maps onto ±itself.
struct Part {
    columns: Vec<usize>,
    signs: Option<Vec<i64>>,
}

/// The parts of the basis of the default setting with the generators `generators`.
fn parts<const N: usize>(generators: &[Matrix<i64, N>]) -> Vec<Part> {
    // The blocks: the classes of the indices some generator couples.
    let mut block: Vec<usize> = (0..N).collect();
    let root = |block: &[usize], mut i: usize| {
        while block[i] != i {
            i = block[i];
        }
        i
    };
    for w in generators {
        for (j, row) in w.rows().iter().enumerate() {
            for (k, &x) in row.iter().enumerate() {
                if x != 0 {
                    let (a, b) = (root(&block, j), root(&block, k));
                    block[a.max(b)] = a.min(b);
                }
            }
        }
    }
    let mut parts: Vec<Part> = Vec::new();
    for j in 0..N {
        let r = root(&block, j);
        let members: Vec<usize> = (0..N).filter(|&k| root(&block, k) == r).collect();
        if members[0] != j {
            continue;
        }
        if members.len() > 1 {
            parts.push(Part {
                columns: members,
                signs: None,
            });
            continue;
        }
        let signs: Vec<i64> = generators.iter().map(|w| w.rows()[j][j]).collect();
        match parts.iter_mut().find(|p| p.signs.as_ref() == Some(&signs)) {
            Some(part) => part.columns.push(j),
            None => parts.push(Part {
                columns: members,
                signs: Some(signs),
            }),
        }
    }
    parts
}

/// The isomorphisms of the default group onto the caller's that keep determinant and trace: for
/// each, the index of the caller's matrix of each matrix of the default group.
fn isomorphisms<const N: usize>(
    default: &Table<N>,
    generators: &[usize],
    caller: &Table<N>,
) -> Vec<Vec<usize>> {
    let n = default.matrices.len();
    let candidates: Vec<Vec<usize>> = generators
        .iter()
        .map(|&g| {
            (0..n)
                .filter(|&c| caller.kind(c) == default.kind(g))
                .collect()
        })
        .collect();
    let mut found = Vec::new();
    if candidates.iter().any(Vec::is_empty) {
        return found;
    }
    let mut choice = vec![0_usize; generators.len()];
    loop {
        let images: Vec<usize> = choice.iter().zip(&candidates).map(|(&k, c)| c[k]).collect();
        if let Some(map) = extended(default, generators, caller, &images) {
            found.push(map);
        }
        // The next choice, the last generator counting fastest.
        let mut i = generators.len();
        loop {
            if i == 0 {
                return found;
            }
            i -= 1;
            choice[i] += 1;
            if choice[i] < candidates[i].len() {
                break;
            }
            choice[i] = 0;
        }
    }
}

/// The isomorphism that maps the generators onto `images`, where it exists and keeps determinant
/// and trace: φ(g·x) = φ(g)·φ(x) for each generator g, from the identity on.
fn extended<const N: usize>(
    default: &Table<N>,
    generators: &[usize],
    caller: &Table<N>,
    images: &[usize],
) -> Option<Vec<usize>> {
    let n = default.matrices.len();
    let mut map = vec![usize::MAX; n];
    map[default.identity] = caller.identity;
    let mut queue = vec![default.identity];
    while let Some(x) = queue.pop() {
        for (&g, &c) in generators.iter().zip(images) {
            let gx = default.product[g][x];
            let image = caller.product[c][map[x]];
            if map[gx] == usize::MAX {
                map[gx] = image;
                queue.push(gx);
            } else if map[gx] != image {
                return None;
            }
        }
    }
    let mut seen = vec![false; n];
    for (d, &c) in map.iter().enumerate() {
        if c == usize::MAX || seen[c] || caller.kind(c) != default.kind(d) {
            return None;
        }
        seen[c] = true;
    }
    Some(map)
}

/// The columns of one part of Q, each a vector of N entries.
type Columns<const N: usize> = Vec<[i64; N]>;

/// The choices of a part for one isomorphism.
enum Choices<const N: usize> {
    /// Any basis of the lattice with the rows `basis`, in row echelon form with positive pivots
    /// in the columns `pivots`; `reduced` is a basis of short vectors.
    Bases {
        basis: Vec<[i64; N]>,
        pivots: Vec<usize>,
        reduced: Vec<[i64; N]>,
    },
    /// The columns of least index.
    Least(Vec<Columns<N>>),
}

/// The choices of each part for an isomorphism, with the least |det Q|.
struct Candidate<const N: usize> {
    map: Vec<usize>,
    choices: Vec<Choices<N>>,
    index: i64,
}

/// The matrix Q of the columns of each part.
fn assembled<const N: usize>(parts: &[Part], columns: &[&Columns<N>]) -> Matrix<i64, N> {
    let mut q = [[0_i64; N]; N];
    for (part, cols) in parts.iter().zip(columns) {
        for (&j, col) in part.columns.iter().zip(cols.iter()) {
            for (row, &x) in q.iter_mut().zip(col) {
                row[j] = x;
            }
        }
    }
    Matrix::new(q)
}

fn to_vector<const N: usize>(row: &[i64]) -> [i64; N] {
    std::array::from_fn(|i| row[i])
}

/// The integer vectors x with W′·x = s·x for each matrix W′ and sign s: a basis in row echelon
/// form with positive pivots, and the columns of the pivots.
fn eigenlattice<const N: usize>(
    matrices: &[&Matrix<i64, N>],
    signs: &[i64],
) -> Result<(Vec<[i64; N]>, Vec<usize>)> {
    // One row per component of x, one entry per equation.
    let rows: Vec<Vec<i64>> = (0..N)
        .map(|l| {
            matrices
                .iter()
                .zip(signs)
                .flat_map(|(w, &s)| {
                    (0..N).map(move |k| {
                        w.rows()[k][l]
                            .checked_sub(if k == l { s } else { 0 })
                            .ok_or_else(overflow)
                    })
                })
                .collect()
        })
        .collect::<Result<_>>()?;
    let lattice = relations(&rows, matrices.len() * N)?;
    let form = hermite(&lattice, N)?;
    Ok((
        form.basis.iter().map(|r| to_vector(r)).collect(),
        form.pivots,
    ))
}

/// The integer solutions X, of N rows and one column per index of `columns`, of
/// W′·X = X·W restricted to those indices, for each pair of matrices (W of the default, W′ of
/// the caller): a basis, each as its columns.
fn intertwiners<const N: usize>(
    pairs: &[(&Matrix<i64, N>, &Matrix<i64, N>)],
    columns: &[usize],
) -> Result<Vec<Columns<N>>> {
    let k = columns.len();
    // The unknown X[l][s] is entry l·k + s; one row per unknown, one entry per equation (a, t)
    // of each pair: Σ_l W′[a][l]·X[l][t] − Σ_s X[a][s]·W[columns[s]][columns[t]] = 0.
    let rows: Vec<Vec<i64>> = (0..N * k)
        .map(|u| {
            let (l, s) = (u / k, u % k);
            pairs
                .iter()
                .flat_map(|&(w, w_caller)| {
                    (0..N).flat_map(move |a| {
                        (0..k).map(move |t| {
                            let left = if s == t { w_caller.rows()[a][l] } else { 0 };
                            let right = if l == a {
                                w.rows()[columns[s]][columns[t]]
                            } else {
                                0
                            };
                            left.checked_sub(right).ok_or_else(overflow)
                        })
                    })
                })
                .collect()
        })
        .collect::<Result<_>>()?;
    let basis = relations(&rows, pairs.len() * N * k)?;
    Ok(basis
        .iter()
        .map(|x| {
            (0..k)
                .map(|s| std::array::from_fn(|l| x[l * k + s]))
                .collect()
        })
        .collect())
}

/// t₁·X₁ + t₂·X₂, exactly.
fn combination<const N: usize>(x: &[Columns<N>], t: (i64, i64)) -> Result<Columns<N>> {
    x[0].iter()
        .zip(&x[1])
        .map(|(a, b)| {
            let mut col = [0_i64; N];
            for ((c, &p), &q) in col.iter_mut().zip(a).zip(b) {
                *c =
                    t.0.checked_mul(p)
                        .and_then(|p| t.1.checked_mul(q).and_then(|q| p.checked_add(q)))
                        .ok_or_else(overflow)?;
            }
            Ok(col)
        })
        .collect()
}

/// The columns of least |det Q| of a part whose solutions have the basis `x`, the other parts'
/// columns `others` fixed (`None` at this part).
///
/// # Panics
///
/// Where the solutions are of dimension other than 1 and 2, or of dimension 2 on a part of more
/// than two vectors, or the index is no definite form: no constituent of a point group in at most
/// three dimensions has such solutions.
fn least<const N: usize>(
    parts: &[Part],
    at: usize,
    others: &[Option<&Columns<N>>],
    x: &[Columns<N>],
) -> Result<Vec<Columns<N>>> {
    match x.len() {
        1 => Ok(vec![x[0].clone(), negated(&x[0])?]),
        2 => {
            // The solutions with short entries first, so that the values of the index stay small.
            let flat = |c: &Columns<N>| -> Vec<i64> { c.iter().flatten().copied().collect() };
            let (u, v) = lagrange(&flat(&x[0]), &flat(&x[1]))?;
            let columns = |f: &[i64]| -> Columns<N> { f.chunks(N).map(to_vector).collect() };
            let x = &[columns(&u), columns(&v)][..];
            assert_eq!(
                parts[at].columns.len(),
                2,
                "a constituent whose commutant is an imaginary quadratic field has dimension 2"
            );
            // The index as a function of the coefficients t: |det Q|, a definite quadratic form.
            let index = |t: (i64, i64)| -> Result<i128> {
                let mine = combination(x, t)?;
                let columns: Vec<&Columns<N>> = others.iter().map(|o| o.unwrap_or(&mine)).collect();
                Ok(i128::from(assembled(parts, &columns).det()?).abs())
            };
            let add = |u: (i64, i64), v: (i64, i64), m: i64| -> Result<(i64, i64)> {
                let f = |a: i64, b: i64| {
                    m.checked_mul(b)
                        .and_then(|b| a.checked_add(b))
                        .ok_or_else(overflow)
                };
                Ok((f(u.0, v.0)?, f(u.1, v.1)?))
            };
            // Lagrange's reduction: v less u times the nearest integer to B(u, v)/f(u).
            let (mut u, mut v) = ((1, 0), (0, 1));
            loop {
                if index(v)? < index(u)? {
                    std::mem::swap(&mut u, &mut v);
                }
                let a = index(u)?;
                let twice = index(add(u, v, 1)?)? - a - index(v)?;
                // The nearest integer to twice/(2a), a > 0.
                let mu = (twice + a).div_euclid(2 * a);
                if mu == 0 {
                    break;
                }
                let mu = i64::try_from(mu).map_err(|_| overflow())?;
                v = add(v, u, mu.checked_neg().ok_or_else(overflow)?)?;
            }
            let a = index(u)?;
            let twice = index(add(u, v, 1)?)? - a - index(v)?;
            assert!(
                4 * a * index(v)? > twice * twice,
                "the index on an irreducible constituent is a definite form (Schur's lemma)"
            );
            // The least vectors of a reduced definite form are among ±u, ±v, ±(u ± v).
            let mut found = Vec::new();
            for (p, q) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, -1),
                (1, -1),
                (-1, 1),
            ] {
                let t = add(add((0, 0), u, p)?, v, q)?;
                if index(t)? == a {
                    found.push(combination(x, t)?);
                }
            }
            Ok(found)
        }
        _ => panic!(
            "the solutions on an irreducible constituent of a point group in at most three \
             dimensions form ℚ, ℚ(i) or ℚ(ω)"
        ),
    }
}

/// The candidate of an isomorphism: the choices of each part and the least index.
fn candidate<const N: usize>(
    parts: &[Part],
    default: &Table<N>,
    generators: &[usize],
    caller: &Table<N>,
    map: Vec<usize>,
) -> Result<Candidate<N>> {
    let pairs: Vec<(&Matrix<i64, N>, &Matrix<i64, N>)> = generators
        .iter()
        .map(|&g| (&default.matrices[g], &caller.matrices[map[g]]))
        .collect();
    let images: Vec<&Matrix<i64, N>> = pairs.iter().map(|&(_, c)| c).collect();
    // A first choice of each part, and the solutions of the larger blocks.
    let mut first: Vec<Columns<N>> = Vec::new();
    let mut solutions: Vec<Option<Vec<Columns<N>>>> = Vec::new();
    let mut choices: Vec<Option<Choices<N>>> = Vec::new();
    for part in parts {
        if let Some(signs) = &part.signs {
            let (basis, pivots) = eigenlattice(&images, signs)?;
            assert_eq!(
                basis.len(),
                part.columns.len(),
                "corresponding constituents of equivalent representations have one dimension"
            );
            solutions.push(None);
            if let [b] = basis[..] {
                // A lattice of rank 1 has the bases ±b.
                first.push(vec![b]);
                choices.push(Some(Choices::Least(vec![vec![b], negated(&[b])?])));
            } else {
                let reduced = reduced(&basis)?;
                first.push(reduced.clone());
                choices.push(Some(Choices::Bases {
                    basis,
                    pivots,
                    reduced,
                }));
            }
        } else {
            let x = intertwiners(&pairs, &part.columns)?;
            first.push(
                x.first().cloned().expect(
                    "equivalent representations have a non-zero solution on each constituent",
                ),
            );
            solutions.push(Some(x));
            choices.push(None);
        }
    }
    let mut chosen = first.clone();
    for (at, x) in solutions.iter().enumerate() {
        let Some(x) = x else { continue };
        let others: Vec<Option<&Columns<N>>> = first
            .iter()
            .enumerate()
            .map(|(i, c)| (i != at).then_some(c))
            .collect();
        let least = least(parts, at, &others, x)?;
        chosen[at].clone_from(&least[0]);
        choices[at] = Some(Choices::Least(least));
    }
    let columns: Vec<&Columns<N>> = chosen.iter().collect();
    let index = assembled(parts, &columns).det()?.abs();
    assert_ne!(
        index, 0,
        "a solution that is invertible on each constituent is invertible"
    );
    Ok(Candidate {
        map,
        choices: choices
            .into_iter()
            .map(|c| c.expect("every part has its choices"))
            .collect(),
        index,
    })
}

/// The columns negated.
fn negated<const N: usize>(columns: &[[i64; N]]) -> Result<Columns<N>> {
    columns
        .iter()
        .map(|c| {
            let mut n = [0_i64; N];
            for (o, &v) in n.iter_mut().zip(c) {
                *o = v.checked_neg().ok_or_else(overflow)?;
            }
            Ok(n)
        })
        .collect()
}

/// A basis of the lattice of `basis` of short vectors: for two vectors, reduced by Lagrange's
/// reduction (|u| ≤ |v| and |2u·v| ≤ u·u); a basis of another number is kept.
fn reduced<const N: usize>(basis: &[[i64; N]]) -> Result<Columns<N>> {
    let [u, v] = basis[..] else {
        return Ok(basis.to_vec());
    };
    let (u, v) = lagrange(&u, &v)?;
    Ok(vec![to_vector(&u), to_vector(&v)])
}

/// The basis (u, v) of a lattice of rank 2 reduced by Lagrange's reduction: |u| ≤ |v| and
/// |2u·v| ≤ u·u, so that u is a shortest vector and the entries are small.
fn lagrange(u: &[i64], v: &[i64]) -> Result<(Vec<i64>, Vec<i64>)> {
    let dot = |a: &[i64], b: &[i64]| -> Result<i128> {
        a.iter().zip(b).try_fold(0_i128, |s, (&x, &y)| {
            i128::from(x)
                .checked_mul(i128::from(y))
                .and_then(|p| s.checked_add(p))
                .ok_or_else(overflow)
        })
    };
    let (mut u, mut v) = (u.to_vec(), v.to_vec());
    loop {
        if dot(&v, &v)? < dot(&u, &u)? {
            std::mem::swap(&mut u, &mut v);
        }
        let (uu, uv) = (dot(&u, &u)?, dot(&u, &v)?);
        // The nearest integer to u·v / u·u.
        let twice = uv
            .checked_mul(2)
            .and_then(|x| x.checked_add(uu))
            .ok_or_else(overflow)?;
        let mu = twice.div_euclid(uu.checked_mul(2).ok_or_else(overflow)?);
        if mu == 0 {
            return Ok((u, v));
        }
        let mu = i64::try_from(mu).map_err(|_| overflow())?;
        for (w, &x) in v.iter_mut().zip(&u) {
            *w = mu
                .checked_mul(x)
                .and_then(|p| w.checked_sub(p))
                .ok_or_else(overflow)?;
        }
    }
}

/// The primitive vectors of the lattice with the rows `basis` in row echelon form (positive pivots
/// in the columns `pivots`) whose entries are at most `bound` in magnitude: those whose
/// coefficients are coprime, the only ones a basis holds.
fn within<const N: usize>(
    basis: &[[i64; N]],
    pivots: &[usize],
    bound: i64,
) -> Result<Vec<[i64; N]>> {
    fn walk<const N: usize>(
        basis: &[[i64; N]],
        pivots: &[usize],
        bound: i64,
        (partial, divisor): ([i64; N], u128),
        found: &mut Vec<[i64; N]>,
    ) -> Result<()> {
        let Some((row, rest)) = basis.split_first() else {
            if divisor == 1
                && partial
                    .iter()
                    .all(|x| x.unsigned_abs() <= bound.unsigned_abs())
            {
                found.push(partial);
            }
            return Ok(());
        };
        // The entry at the pivot is partial + c·h, within ±bound; later rows are zero there.
        let (p, h) = (pivots[0], i128::from(row[pivots[0]]));
        let (b, x) = (i128::from(bound), i128::from(partial[p]));
        let low = -(b + x).div_euclid(h);
        let high = (b - x).div_euclid(h);
        let (Ok(low), Ok(high)) = (i64::try_from(low), i64::try_from(high)) else {
            return Err(overflow());
        };
        for c in low..=high {
            let mut next = partial;
            for (n, &r) in next.iter_mut().zip(row) {
                *n = c
                    .checked_mul(r)
                    .and_then(|v| n.checked_add(v))
                    .ok_or_else(overflow)?;
            }
            let divisor = gcd_u128(divisor, u128::from(c.unsigned_abs()));
            walk(rest, &pivots[1..], bound, (next, divisor), found)?;
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(basis, pivots, bound, ([0; N], 0), &mut found)?;
    Ok(found)
}

/// The ordered tuples of `count` distinct vectors of `vectors`.
fn tuples<const N: usize>(vectors: &[[i64; N]], count: usize) -> Vec<Columns<N>> {
    let mut out: Vec<Columns<N>> = vec![Vec::new()];
    for _ in 0..count {
        let mut next = Vec::new();
        for t in &out {
            for v in vectors.iter().filter(|v| !t.contains(v)) {
                let mut longer = t.clone();
                longer.push(*v);
                next.push(longer);
            }
        }
        out = next;
    }
    out
}

fn largest<const N: usize>(columns: &Columns<N>) -> i64 {
    columns
        .iter()
        .flatten()
        .map(|x| x.unsigned_abs())
        .max()
        .map_or(0, |m| i64::try_from(m).unwrap_or(i64::MAX))
}

/// The first Q of determinant `least` among the choices of the candidates whose entries are at
/// most `bound` in magnitude, by reading order, with the isomorphism of its candidate.
fn first_within<'a, const N: usize>(
    parts: &[Part],
    candidates: &'a [Candidate<N>],
    least: i64,
    bound: i64,
) -> Result<Option<(Matrix<i64, N>, &'a [usize])>> {
    let mut best: Option<(Matrix<i64, N>, &[usize])> = None;
    for c in candidates {
        // The choices of each part within the bound.
        let mut per_part: Vec<Vec<Columns<N>>> = Vec::new();
        for (part, choice) in parts.iter().zip(&c.choices) {
            per_part.push(match choice {
                Choices::Bases { basis, pivots, .. } => {
                    tuples(&within(basis, pivots, bound)?, part.columns.len())
                }
                Choices::Least(columns) => columns
                    .iter()
                    .filter(|x| largest(x) <= bound)
                    .cloned()
                    .collect(),
            });
        }
        if per_part.iter().any(Vec::is_empty) {
            continue;
        }
        let mut pick = vec![0_usize; parts.len()];
        loop {
            let columns: Vec<&Columns<N>> = pick
                .iter()
                .zip(&per_part)
                .map(|(&k, choices)| &choices[k])
                .collect();
            let q = assembled(parts, &columns);
            if q.det()? == least && best.as_ref().is_none_or(|(b, _)| q.rows() < b.rows()) {
                best = Some((q, &c.map));
            }
            let mut i = parts.len();
            let done = loop {
                if i == 0 {
                    break true;
                }
                i -= 1;
                pick[i] += 1;
                if pick[i] < per_part[i].len() {
                    break false;
                }
                pick[i] = 0;
            };
            if done {
                break;
            }
        }
    }
    Ok(best)
}

/// The matrix Q = P⁻¹ of the smallest cell of the form of the default setting in the caller's
/// lattice, and for each of the caller's matrices `linear`, in order, the index of the matrix of
/// the default setting, `default`, that P carries onto it: W′ = P⁻¹WP. `generators` are the
/// generators of the default setting.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of Q, or of a basis of the solutions it is chosen from, does
/// not fit. Every value on the way is exact.
///
/// # Panics
///
/// Where the caller's matrices are no group of the point group of `default`, a fault of the crate.
pub(super) fn smallest_cell<const N: usize>(
    default: &[Matrix<i64, N>],
    generators: &[Matrix<i64, N>],
    linear: &[Matrix<i64, N>],
) -> Result<(Matrix<i64, N>, Box<[usize]>)> {
    let position = |set: &[Matrix<i64, N>], m: &Matrix<i64, N>| set.iter().position(|x| x == m);
    // The identity where it carries the default setting onto the caller's matrices.
    if default.len() == linear.len() && linear.iter().all(|w| position(default, w).is_some()) {
        let correspondence = linear
            .iter()
            .map(|w| position(default, w).expect("the sets are equal"))
            .collect();
        return Ok((Matrix::identity(), correspondence));
    }
    let parts = parts(generators);
    let table = Table::of(default);
    let caller = Table::of(linear);
    let generators: Vec<usize> = generators
        .iter()
        .map(|g| position(default, g).expect("a generator is an operation of its setting"))
        .collect();
    let mut candidates = Vec::new();
    for map in isomorphisms(&table, &generators, &caller) {
        candidates.push(candidate(&parts, &table, &generators, &caller, map)?);
    }
    let least =
        candidates.iter().map(|c| c.index).min().expect(
            "a group of a point group is the image of an isomorphism of its default setting",
        );
    candidates.retain(|c| c.index == least);
    // A bound on the entries within which every candidate has its first choices.
    let high = candidates
        .iter()
        .flat_map(|c| &c.choices)
        .map(|choice| match choice {
            Choices::Bases { reduced, .. } => largest(reduced),
            Choices::Least(columns) => columns.iter().map(largest).max().unwrap_or(0),
        })
        .max()
        .unwrap_or(1)
        .max(1);
    let within_bound = |bound: i64| first_within(&parts, &candidates, least, bound);
    // The least bound with a choice, by bisection: the choices within a bound are among those
    // within every larger one, and `high` has one.
    let (mut low, mut high) = (1, high);
    assert!(
        within_bound(high)?.is_some(),
        "with each Q of the least index the candidates hold one of the other sign and the same \
         entries up to their order and signs: −Q in odd dimension, and in the plane Q times a \
         reflection, a signed permutation, that normalises the default setting"
    );
    while low < high {
        let middle = low + (high - low) / 2;
        if within_bound(middle)?.is_some() {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    let (q, map) = within_bound(low)?.expect("the least bound has a choice");
    let mut correspondence = vec![0_usize; linear.len()];
    for (d, &c) in map.iter().enumerate() {
        correspondence[c] = d;
    }
    Ok((q, correspondence.into()))
}

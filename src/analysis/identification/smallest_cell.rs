//! The change of basis that carries the standard setting of a point group onto a caller's linear
//! parts: the smallest cell of the form of the standard setting in the caller's lattice, its
//! columns the shortest (`docs/conventions.md`, "Groups of a list of operations").
//!
//! The change is found through Q = P⁻¹, whose columns are the basis vectors of the standard setting
//! written in the caller's basis: W′ = P⁻¹WP is W′Q = QW. For an isomorphism φ of the group of the
//! standard setting onto the caller's that keeps determinant, trace and time reversal, the
//! solutions Q of W′·Q = Q·W, for each operation W of the standard setting and its image W′ under φ
//! (the matrices of the operations of a magnetic group, time reversal aside), form a space over ℚ
//! that holds an invertible Q, since two rational representations of a finite group with one
//! character are equivalent over ℚ; its integer solutions, the cells of the form of the standard
//! setting whose basis vectors are lattice vectors, form a lattice, and |det Q| is the number of
//! lattice points in such a cell.
//!
//! The basis vectors of the standard setting fall into parts. They fall into blocks, the classes of
//! the indices that some generator couples (a non-zero entry in row j and column k couples j and
//! k); the blocks of one vector, which every operation maps onto ±itself, with equal signs form one
//! part, and each larger block is a part of its own. A part spans the space of a constituent of the
//! representation, and Q carries it into the space of the caller's matching constituent, so that
//! |det Q| is the index in ℤᴺ of the sum of the lattices of the caller's constituents times the
//! index of the image of each part in the lattice of its constituent:
//!
//! - on a part of single vectors each operation is a sign, and any basis of the integer vectors of
//!   the caller's common eigenspace with these signs is an image of index 1;
//! - a larger block is an irreducible constituent that occurs once, so that by Schur's lemma each
//!   solution that is not zero on it is invertible there: the solutions on it are a space of
//!   dimension 1 over ℚ, ℚ(i) or ℚ(ω), the only fields of such solutions in at most three
//!   dimensions, of dimension 1 or 2 over ℚ. In dimension 1 the least index is that of the
//!   primitive solution X and of −X; in dimension 2 the index is a definite binary quadratic form
//!   of the coefficients, whose least values are found by enumeration in a reduced basis of the
//!   form.
//!
//! Of the Q of the least index over every φ the one taken has det Q > 0 and its columns, one after
//! another, each the shortest, then the first in reading order with 1 before 0 before −1. As the
//! order compares the columns one after another, the choice of each part is the least by its own
//! columns; only the sign of det Q joins the parts, and where their least choices give a negative
//! one, one part takes its least choice of the other orientation. On a part of single vectors the
//! least basis is built column by column: each the least of the lattice vectors that extend the
//! columns before it to a basis, the last to a basis of the orientation asked, found coset by coset
//! of the span of the columns before it (`next_column`). Every value on the way is an integer or
//! a fraction of any length, so that only an entry of Q can fail to fit.

use std::cmp::Ordering;

use crate::error::{Error, Result};
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
use crate::math::exact::BigFraction;
use crate::math::matrix::leibniz;
use crate::math::normal_form::{completed, relations_wide};
use crate::math::reduction::{
    Quadratic, decomposition, dot, integer, nearest_integer, reduced_basis, solve,
};
use crate::math::wide::BigInt;
use crate::op::{PointOp, TimeReversal};

/// The group of the operations of a point group, each with its time reversal.
type Points<const N: usize, T> = Group<PointLaw<N, T>>;

/// A column of Q: the coordinates of a basis vector of the standard setting in the caller's basis.
type Column = Vec<BigInt>;

/// The columns of one part of Q, in the order of its basis vectors.
type Choice = Vec<Column>;

/// A part of the basis vectors of the standard setting: their indices, and the signs of the
/// generators on them where each is a single vector that every operation maps onto ±itself.
struct Part {
    columns: Vec<usize>,
    signs: Option<Vec<i64>>,
}

/// The parts of the basis of the standard setting with the generators `generators`.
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

/// The group of the operations `operations`.
///
/// # Errors
///
/// [`Error::Overflow`] where a product does not fit.
///
/// # Panics
///
/// Where the operations are no group, a fault of the crate.
fn group_of<const N: usize, T: TimeReversal>(operations: &[PointOp<N, T>]) -> Result<Points<N, T>> {
    match Group::from_elements(PointLaw::default(), operations, operations.len().max(1)) {
        Err(e @ Error::Overflow { .. }) => Err(e),
        other => Ok(other.expect("the operations of a point group are a group")),
    }
}

/// The determinant and trace of the matrix of an operation, and whether it reverses time.
type Kind = (i64, i64, bool);

/// The determinant and trace of each matrix of a group, and whether it reverses time.
fn kinds<const N: usize, T: TimeReversal>(group: &Points<N, T>) -> Vec<Kind> {
    group
        .elements()
        .iter()
        .map(|op| {
            let w = op.linear_part();
            (
                w.det().expect("a point operation has determinant ±1"),
                w.trace().expect("a point operation has a small trace"),
                op.has_time_reversal(),
            )
        })
        .collect()
}

/// The isomorphisms of the group of the standard setting onto the caller's that keep determinant,
/// trace and time reversal: for each, the index of the caller's operation of each operation of the
/// group of the standard setting.
///
/// # Errors
///
/// [`Error::Overflow`] where a product of the caller's matrices does not fit.
fn isomorphisms<const N: usize, T: TimeReversal>(
    standard: &Points<N, T>,
    generators: &[u16],
    caller: &Points<N, T>,
) -> Result<Vec<Vec<u16>>> {
    let kinds = (kinds(standard), kinds(caller));
    let candidates: Vec<Vec<u16>> = generators
        .iter()
        .map(|&g| {
            (0..caller.order())
                .filter(|&c| kinds.1[c] == kinds.0[usize::from(g)])
                .map(|c| u16::try_from(c).expect("group indices are u16"))
                .collect()
        })
        .collect();
    let mut found = Vec::new();
    if candidates.iter().any(Vec::is_empty) {
        return Ok(found);
    }
    let mut choice = vec![0_usize; generators.len()];
    loop {
        let images: Vec<u16> = choice.iter().zip(&candidates).map(|(&k, c)| c[k]).collect();
        if let Some(map) = extended(standard, generators, caller, &images, &kinds.0, &kinds.1)? {
            found.push(map);
        }
        // The next choice, the last generator counting fastest.
        let mut i = generators.len();
        loop {
            if i == 0 {
                return Ok(found);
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

/// The isomorphism that maps the generators onto `images`, where it exists and keeps determinant,
/// trace and time reversal (the kinds of the group of the standard setting and of the caller's): φ(g·x) = φ(g)·φ(x) for each
/// generator g, from the identity on.
fn extended<const N: usize, T: TimeReversal>(
    standard: &Points<N, T>,
    generators: &[u16],
    caller: &Points<N, T>,
    images: &[u16],
    standard_kinds: &[Kind],
    caller_kinds: &[Kind],
) -> Result<Option<Vec<u16>>> {
    let mut map: Vec<Option<u16>> = vec![None; standard.order()];
    map[usize::from(standard.identity())] = Some(caller.identity());
    let mut queue = vec![standard.identity()];
    while let Some(x) = queue.pop() {
        let image_of_x = map[usize::from(x)].expect("an element in the queue has its image");
        for (&g, &c) in generators.iter().zip(images) {
            let gx = standard.product(g, x)?;
            let image = caller.product(c, image_of_x)?;
            match map[usize::from(gx)] {
                None => {
                    map[usize::from(gx)] = Some(image);
                    queue.push(gx);
                }
                Some(m) if m != image => return Ok(None),
                Some(_) => {}
            }
        }
    }
    let mut seen = vec![false; caller.order()];
    let mut isomorphism = Vec::with_capacity(map.len());
    for (d, image) in map.into_iter().enumerate() {
        let Some(c) = image else { return Ok(None) };
        let c_index = usize::from(c);
        if seen[c_index] || caller_kinds[c_index] != standard_kinds[d] {
            return Ok(None);
        }
        seen[c_index] = true;
        isomorphism.push(c);
    }
    Ok(Some(isomorphism))
}

/// The determinant of the matrix of the columns, that of Q.
fn determinant(columns: &[Column]) -> BigInt {
    leibniz(columns.len(), |r, c| columns[c][r].clone())
}

/// The scalar product of two integer vectors.
fn scalar(a: &[BigInt], b: &[BigInt]) -> BigInt {
    a.iter()
        .zip(b)
        .fold(BigInt::from_i64(0), |s, (x, y)| s.add(&x.mul(y)))
}

/// The order of columns: the shorter first, then the first in reading order with 1 before 0
/// before −1.
fn column_order(a: &Column, b: &Column) -> Ordering {
    let norm = |c: &Column| scalar(c, c);
    norm(a).cmp(&norm(b)).then_with(|| b.cmp(a))
}

/// The order of lists of columns: column by column.
fn columns_order(a: &[Column], b: &[Column]) -> Ordering {
    a.iter()
        .zip(b)
        .map(|(x, y)| column_order(x, y))
        .find(|o| o.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// The columns of Q from the choice of each part.
fn assembled<const N: usize>(parts: &[Part], choices: &[&Choice]) -> Vec<Column> {
    let mut q: Vec<Column> = vec![Vec::new(); N];
    for (part, choice) in parts.iter().zip(choices) {
        for (&j, column) in part.columns.iter().zip(choice.iter()) {
            q[j].clone_from(column);
        }
    }
    q
}

/// Σ cₖ·vₖ for the coefficients c and the vectors v, of the length of the vectors: without
/// vectors the empty vector, which a caller with no vectors does not add.
fn combination(coefficients: &[BigInt], vectors: &[Column]) -> Column {
    let length = vectors.first().map_or(0, Vec::len);
    coefficients
        .iter()
        .zip(vectors)
        .fold(vec![BigInt::from_i64(0); length], |s, (c, v)| {
            s.iter().zip(v).map(|(x, y)| x.add(&c.mul(y))).collect()
        })
}

/// The integer vectors x with W′·x = s·x for each matrix W′ and sign s: a basis.
fn eigenlattice<const N: usize>(matrices: &[Matrix<i64, N>], signs: &[i64]) -> Vec<Column> {
    // One row per component of x, one entry per equation.
    let rows: Vec<Vec<i128>> = (0..N)
        .map(|l| {
            matrices
                .iter()
                .zip(signs)
                .flat_map(|(w, &s)| {
                    (0..N).map(move |k| {
                        i128::from(w.rows()[k][l]) - if k == l { i128::from(s) } else { 0 }
                    })
                })
                .collect()
        })
        .collect();
    relations_wide(&rows, matrices.len() * N)
}

/// The integer solutions X, of N rows and one column per index of `columns`, of W′·X = X·W
/// restricted to those indices, for each pair of matrices (W of the standard setting, W′ of the
/// caller): a basis, each as its columns.
fn intertwiners<const N: usize>(
    pairs: &[(Matrix<i64, N>, Matrix<i64, N>)],
    columns: &[usize],
) -> Vec<Choice> {
    let k = columns.len();
    // The unknown X[l][s] is entry l·k + s; one row per unknown, one entry per equation (a, t)
    // of each pair: Σ_l W′[a][l]·X[l][t] − Σ_s X[a][s]·W[columns[s]][columns[t]] = 0.
    let rows: Vec<Vec<i128>> = (0..N * k)
        .map(|u| {
            let (l, s) = (u / k, u % k);
            pairs
                .iter()
                .flat_map(|(w, w_caller)| {
                    (0..N).flat_map(move |a| {
                        (0..k).map(move |t| {
                            let left = if s == t { w_caller.rows()[a][l] } else { 0 };
                            let right = if l == a {
                                w.rows()[columns[s]][columns[t]]
                            } else {
                                0
                            };
                            i128::from(left) - i128::from(right)
                        })
                    })
                })
                .collect()
        })
        .collect();
    relations_wide(&rows, pairs.len() * N * k)
        .iter()
        .map(|x| {
            (0..k)
                .map(|s| (0..N).map(|l| x[l * k + s].clone()).collect())
                .collect()
        })
        .collect()
}

/// The Gram matrix of vectors, the scalar products of each two.
fn gram(vectors: &[Column]) -> Vec<Vec<BigFraction>> {
    vectors.iter().map(|x| products(vectors, x)).collect()
}

/// The scalar products of `vectors` with `x`.
fn products(vectors: &[Column], x: &Column) -> Vec<BigFraction> {
    vectors
        .iter()
        .map(|v| BigFraction::integer(&scalar(v, x)))
        .collect()
}

/// A lattice vector with its coordinates in a basis of the lattice.
#[derive(Clone)]
struct Member {
    vector: Column,
    coordinates: Vec<BigInt>,
}

impl Member {
    /// The sum of the member and Σ cₖ·mₖ of `members`.
    fn plus(&self, coefficients: &[BigInt], members: &[Member]) -> Member {
        let add = |x: &[BigInt], terms: Vec<&Vec<BigInt>>| -> Vec<BigInt> {
            x.iter()
                .enumerate()
                .map(|(i, a)| {
                    coefficients
                        .iter()
                        .zip(&terms)
                        .fold(a.clone(), |s, (c, t)| s.add(&c.mul(&t[i])))
                })
                .collect()
        };
        Member {
            vector: add(&self.vector, members.iter().map(|m| &m.vector).collect()),
            coordinates: add(
                &self.coordinates,
                members.iter().map(|m| &m.coordinates).collect(),
            ),
        }
    }

    fn norm(&self) -> BigFraction {
        BigFraction::integer(&scalar(&self.vector, &self.vector))
    }
}

/// The span of the columns chosen: their members and the Gram matrix of their vectors.
struct Chosen<'a, const N: usize> {
    members: &'a [Member],
    vectors: Vec<Column>,
    gram: Vec<Vec<BigFraction>>,
}

impl<'a, const N: usize> Chosen<'a, N> {
    fn new(members: &'a [Member]) -> Self {
        let vectors: Vec<Column> = members.iter().map(|m| m.vector.clone()).collect();
        let gram = gram(&vectors);
        Self {
            members,
            vectors,
            gram,
        }
    }

    /// The real coefficients of the projection of x onto the span.
    fn coefficients(&self, x: &Column) -> Vec<BigFraction> {
        if self.vectors.is_empty() {
            return Vec::new();
        }
        solve::<N>(&self.gram, &products(&self.vectors, x))
            .expect("independent vectors have a regular Gram matrix")
    }

    /// The member less the nearest integer combination of the chosen ones to its projection.
    fn reduced(&self, member: &Member) -> Member {
        let t: Vec<BigInt> = self
            .coefficients(&member.vector)
            .iter()
            .map(|c| nearest_integer(c).neg())
            .collect();
        member.plus(&t, self.members)
    }

    /// The Gram matrix of the projections of the members normal to the span.
    fn normal_gram(&self, members: &[Member]) -> Vec<Vec<BigFraction>> {
        let vectors: Vec<Column> = members.iter().map(|m| m.vector.clone()).collect();
        let t: Vec<Vec<BigFraction>> = vectors.iter().map(|v| self.coefficients(v)).collect();
        gram(&vectors)
            .iter()
            .enumerate()
            .map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .map(|(j, g)| {
                        g.sub(&dot(&t[i], &products(&self.vectors, &vectors[j])))
                            .lowest()
                    })
                    .collect()
            })
            .collect()
    }

    /// The members of the coset of the span through p nearest to the origin.
    fn nearest(&self, p: &Member) -> Vec<Member> {
        let centre: Vec<BigFraction> = self
            .coefficients(&p.vector)
            .iter()
            .map(|t| integer(0).sub(t).lowest())
            .collect();
        let form = Quadratic::new(self.gram.clone(), centre);
        let bound = form.excess(&form.rounded());
        form.within(&bound)
            .iter()
            .map(|s| p.plus(s, self.members))
            .collect()
    }
}

/// The lattice vector that comes first in the order of columns among those that extend `chosen`
/// to a basis of the lattice with the basis `reduced`, the last to a basis of determinant `sign`
/// in its coordinates.
///
/// The vectors are taken in the cosets of the span of `chosen`, as those of a completion of
/// `chosen` to a basis, its further vectors reduced in their projection normal to `chosen` and then
/// by `chosen`. One of them extends `chosen`, so that the vector sought is no longer than the
/// shortest; the cosets whose projection is within that bound are enumerated in the projection,
/// and of each the vectors nearest to the origin, so that a short vector of `chosen` does not make
/// the count grow with the bound.
fn next_column<const N: usize>(reduced: &[Column], chosen: &[Member], sign: &BigInt) -> Member {
    let (rank, m) = (reduced.len(), chosen.len());
    let span = Chosen::<N>::new(chosen);
    let coordinates: Vec<Vec<BigInt>> = chosen.iter().map(|c| c.coordinates.clone()).collect();
    let zero = Member {
        vector: vec![BigInt::from_i64(0); N],
        coordinates: vec![BigInt::from_i64(0); rank],
    };
    let reduced_members: Vec<Member> = (0..rank)
        .map(|i| Member {
            vector: reduced[i].clone(),
            coordinates: (0..rank)
                .map(|j| BigInt::from_i64(i64::from(i == j)))
                .collect(),
        })
        .collect();
    let further: Vec<Member> = completed(&coordinates, rank)[m..]
        .iter()
        .map(|z| span.reduced(&zero.plus(z, &reduced_members)))
        .collect();
    let (u, _) = reduced_basis(&span.normal_gram(&further));
    let further: Vec<Member> = u
        .iter()
        .map(|row| span.reduced(&zero.plus(row, &further)))
        .collect();
    let bound = further
        .iter()
        .map(Member::norm)
        .min_by(BigFraction::cmp_value)
        .expect("a completion of fewer vectors than the rank has further vectors");
    let mut found: Vec<Member> = Vec::new();
    for y in Quadratic::new(span.normal_gram(&further), vec![integer(0); rank - m]).within(&bound) {
        let p = zero.plus(&y, &further);
        let extends = if m + 1 == rank {
            let rows: Vec<Vec<BigInt>> = coordinates
                .iter()
                .cloned()
                .chain([p.coordinates.clone()])
                .collect();
            leibniz(rows.len(), |r, c| rows[r][c].clone()) == *sign
        } else {
            y.iter().fold(BigInt::from_i64(0), |g, c| g.gcd(c)) == BigInt::from_i64(1)
        };
        if extends {
            found.extend(span.nearest(&p));
        }
    }
    found
        .into_iter()
        .min_by(|a, b| column_order(&a.vector, &b.vector))
        .expect("the shortest further vector, or its negative, extends the chosen ones")
}

/// The basis of the lattice with the basis `basis` whose vectors, one after another, are each the
/// least in the order of columns of those that extend the vectors before it to a basis, the last
/// to a basis of determinant `sign` (±1) in the coordinates of a reduced basis.
fn least_basis<const N: usize>(basis: &[Column], sign: i64) -> Choice {
    let (u, _) = reduced_basis(&gram(basis));
    let reduced: Vec<Column> = u.iter().map(|row| combination(row, basis)).collect();
    let sign = BigInt::from_i64(sign);
    let mut chosen: Vec<Member> = Vec::new();
    while chosen.len() < reduced.len() {
        let next = next_column::<N>(&reduced, &chosen, &sign);
        chosen.push(next);
    }
    chosen.into_iter().map(|m| m.vector).collect()
}

/// The solutions of least index of the block `at`, whose integer solutions have the basis `x`, the
/// other parts at `others`.
///
/// # Panics
///
/// Where the solutions are of dimension 2 on a block of other than two vectors, or the index is
/// no definite form: no constituent of a point group in at most three dimensions has such
/// solutions.
fn least_solutions<const N: usize>(
    parts: &[Part],
    at: usize,
    others: &[&Choice],
    x: &[Choice],
) -> Vec<Choice> {
    let d = x.len();
    assert!(
        d == 1 || parts[at].columns.len() == 2,
        "the solutions on an irreducible constituent of a point group in at most three dimensions \
         form ℚ, or ℚ(i) or ℚ(ω) on a constituent of dimension 2"
    );
    let solution = |t: &[BigInt]| -> Choice {
        (0..parts[at].columns.len())
            .map(|s| {
                let columns: Vec<Column> = x.iter().map(|c| c[s].clone()).collect();
                combination(t, &columns)
            })
            .collect()
    };
    // The index |det Q| as a function of the coefficients t: in dimension 2 a definite quadratic
    // form; in dimension 1 it rises with |t|.
    let index = |t: &[BigInt]| -> BigInt {
        let mine = solution(t);
        let choices: Vec<&Choice> = others
            .iter()
            .enumerate()
            .map(|(i, &c)| if i == at { &mine } else { c })
            .collect();
        determinant(&assembled::<N>(parts, &choices)).abs()
    };
    let unit = |i: usize| -> Vec<BigInt> {
        (0..d)
            .map(|j| BigInt::from_i64(i64::from(i == j)))
            .collect()
    };
    let sum = |a: &[BigInt], b: &[BigInt]| -> Vec<BigInt> {
        a.iter().zip(b).map(|(p, q)| p.add(q)).collect()
    };
    let half = integer(1).div(&integer(2)).expect("2 is not zero");
    let form: Vec<Vec<BigFraction>> = (0..d)
        .map(|i| {
            (0..d)
                .map(|j| {
                    let (ei, ej) = (unit(i), unit(j));
                    if i == j {
                        BigFraction::integer(&index(&ei))
                    } else {
                        let twice = index(&sum(&ei, &ej)).sub(&index(&ei)).sub(&index(&ej));
                        BigFraction::integer(&twice).mul(&half)
                    }
                })
                .collect()
        })
        .collect();
    assert!(
        decomposition(&form)
            .0
            .iter()
            .all(|p| p.cmp_value(&integer(0)) == Ordering::Greater),
        "the index on an irreducible constituent is a definite form (Schur's lemma)"
    );
    let (u, g) = reduced_basis(&form);
    let bound = g
        .iter()
        .enumerate()
        .map(|(i, row)| row[i].clone())
        .min_by(BigFraction::cmp_value)
        .expect("a block has solutions");
    let candidates: Vec<(BigInt, Vec<BigInt>)> = Quadratic::new(g, vec![integer(0); d])
        .within(&bound)
        .into_iter()
        .filter(|z| z.iter().any(|c| !c.is_zero()))
        .map(|z| {
            let t = combination(&z, &u);
            (index(&t), t)
        })
        .collect();
    let least = candidates
        .iter()
        .map(|(i, _)| i.clone())
        .min()
        .expect("the bound is a value of the form");
    candidates
        .iter()
        .filter(|(i, _)| *i == least)
        .map(|(_, t)| solution(t))
        .collect()
}

/// The choices of each part for an isomorphism, its generators paired with their images: for a part
/// of single vectors its least basis of each orientation, for a larger block its solutions of least
/// index.
fn choices<const N: usize>(
    parts: &[Part],
    pairs: &[(Matrix<i64, N>, Matrix<i64, N>)],
) -> Vec<Vec<Choice>> {
    let images: Vec<Matrix<i64, N>> = pairs.iter().map(|&(_, c)| c).collect();
    let mut choices: Vec<Vec<Choice>> = Vec::new();
    let mut solutions: Vec<Option<Vec<Choice>>> = Vec::new();
    for part in parts {
        if let Some(signs) = &part.signs {
            let basis = eigenlattice(&images, signs);
            assert_eq!(
                basis.len(),
                part.columns.len(),
                "corresponding constituents of equivalent representations have one dimension"
            );
            choices.push(vec![
                least_basis::<N>(&basis, 1),
                least_basis::<N>(&basis, -1),
            ]);
            solutions.push(None);
        } else {
            let x = intertwiners(pairs, &part.columns);
            choices.push(vec![x.first().cloned().expect(
                "equivalent representations have a non-zero solution on each constituent",
            )]);
            solutions.push(Some(x));
        }
    }
    let first: Vec<Choice> = choices.iter().map(|c| c[0].clone()).collect();
    let others: Vec<&Choice> = first.iter().collect();
    for (at, x) in solutions.iter().enumerate() {
        if let Some(x) = x {
            choices[at] = least_solutions::<N>(parts, at, &others, x);
        }
    }
    choices
}

/// The columns of the first Q of positive determinant of the choices, and |det Q|, the same for
/// every choice; no Q where none has a positive determinant.
fn first_of<const N: usize>(
    parts: &[Part],
    choices: &[Vec<Choice>],
) -> (Option<Vec<Column>>, BigInt) {
    let least: Vec<&Choice> = choices
        .iter()
        .map(|c| {
            c.iter()
                .min_by(|a, b| columns_order(a, b))
                .expect("every part has a choice")
        })
        .collect();
    let q = assembled::<N>(parts, &least);
    let det = determinant(&q);
    assert!(
        !det.is_zero(),
        "a solution that is invertible on each constituent is invertible"
    );
    let index = det.abs();
    if !det.is_negative() {
        return (Some(q), index);
    }
    // One part of the other orientation: the order compares column by column, so that a part at
    // its least choice comes before it at any other.
    let mut best: Option<Vec<Column>> = None;
    for (p, part_choices) in choices.iter().enumerate() {
        for choice in part_choices {
            let mut picked = least.clone();
            picked[p] = choice;
            let q = assembled::<N>(parts, &picked);
            if !determinant(&q).is_negative()
                && best.as_ref().is_none_or(|b| columns_order(&q, b).is_lt())
            {
                best = Some(q);
            }
        }
    }
    (best, index)
}

/// The matrix Q = P⁻¹ of the smallest cell of the form of the standard setting in the caller's
/// lattice, with the shortest columns, and for each of the caller's operations `linear`, in order,
/// the index of the operation of the standard setting, `standard`, that P carries onto it:
/// W′ = P⁻¹WP, with the same time reversal. `generators` are the generators of the standard
/// setting; `group` is the group of `linear`, its elements in their order, where it is built.
/// With time reversal the isomorphisms keep it, so that the change carries each operation of the
/// standard setting onto one of the same time reversal.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of Q does not fit. Every value on the way is exact.
///
/// # Panics
///
/// Where the caller's operations are no group of the point group of `standard`, a fault of the
/// crate.
pub(super) fn smallest_cell<const N: usize, T: TimeReversal>(
    standard: &[PointOp<N, T>],
    generators: &[PointOp<N, T>],
    linear: &[PointOp<N, T>],
    group: Option<&Points<N, T>>,
) -> Result<(Matrix<i64, N>, Box<[usize]>)> {
    let position = |set: &[PointOp<N, T>], w: &PointOp<N, T>| set.iter().position(|x| x == w);
    // The identity where it carries the standard setting onto the caller's operations.
    if standard.len() == linear.len() && linear.iter().all(|w| position(standard, w).is_some()) {
        let correspondence = linear
            .iter()
            .map(|w| position(standard, w).expect("the sets are equal"))
            .collect();
        return Ok((Matrix::identity(), correspondence));
    }
    let standard_group = group_of(standard)?;
    let built;
    let caller = if let Some(group) = group {
        group
    } else {
        built = group_of(linear)?;
        &built
    };
    let matrices: Vec<Matrix<i64, N>> = generators.iter().map(|g| *g.linear_part()).collect();
    let parts = parts(&matrices);
    let generators: Vec<u16> = generators
        .iter()
        .map(|g| {
            standard_group
                .find(g)
                .ok()
                .flatten()
                .expect("a generator is an operation of its setting")
        })
        .collect();
    let mut candidates: Vec<(Option<Vec<Column>>, BigInt, Vec<u16>)> = Vec::new();
    for map in isomorphisms(&standard_group, &generators, caller)? {
        let pairs: Vec<(Matrix<i64, N>, Matrix<i64, N>)> = generators
            .iter()
            .map(|&g| {
                (
                    *standard_group.elements()[usize::from(g)].linear_part(),
                    *caller.elements()[usize::from(map[usize::from(g)])].linear_part(),
                )
            })
            .collect();
        let (q, index) = first_of::<N>(&parts, &choices(&parts, &pairs));
        candidates.push((q, index, map));
    }
    let least = candidates
        .iter()
        .map(|(_, index, _)| index.clone())
        .min()
        .expect("a group of a point group is the image of an isomorphism of its standard setting");
    let (q, map) = candidates
        .into_iter()
        .filter_map(|(q, index, map)| q.filter(|_| index == least).map(|q| (q, map)))
        .min_by(|a, b| columns_order(&a.0, &b.0))
        .expect(
            "with each Q of the least index the isomorphisms hold one of the other sign: −Q in odd \
             dimension, and in the plane Q times a reflection that normalises the standard setting",
        );
    let mut entries = [[0_i64; N]; N];
    for (j, column) in q.iter().enumerate() {
        for (row, x) in entries.iter_mut().zip(column) {
            row[j] = x.to_i64().ok_or(Error::Overflow {
                operation: "change of basis of a point group",
            })?;
        }
    }
    let mut correspondence = vec![0_usize; linear.len()];
    for (d, &c) in map.iter().enumerate() {
        correspondence[usize::from(c)] = d;
    }
    Ok((Matrix::new(entries), correspondence.into()))
}

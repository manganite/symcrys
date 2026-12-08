//! The points of a flat and of its lattice translates nearest to a point, decided exactly, in every
//! dimension: per coordinate, in the maximum norm of the lattice coordinates, or in the metric of a
//! basis (`docs/conventions.md`, "Points in floating point").
//!
//! A flat c + V, V spanned by integer directions, with its translates c + ℓ + V by the vectors ℓ of
//! a lattice L: the distance of q to c + ℓ + V depends only on y = N·(q − c − ℓ) for the integer
//! normals N of V, so the translates that matter are those of the lattice N·L, of which a basis in
//! Hermite normal form, each vector with a lattice vector ℓ it is the image of, is found once. The
//! translates nearest in a metric are those of the closest vectors of N·L to N·(q − c), found by
//! enumeration (Fincke and Pohst) in a reduced basis around the real minimum. Per coordinate the
//! translates nearest are those of the least distance per coordinate and, of those, of the least
//! Euclidean distance in the lattice coordinates (`docs/conventions.md`, "Points in floating
//! point"): they lie among the translates whose Euclidean distance is at most √N times the
//! distance per coordinate of any one of them, ‖v‖₂ ≤ √N·‖v‖∞, or, where one is as near per
//! coordinate as the span of the flat and the lattice allows, at most its Euclidean distance.

use crate::error::{Error, Result};
use crate::group::translations::TranslationLattice;
use crate::math::exact::{self, BigFraction, Equation, Rows};
use crate::math::normal_form::{hermite, nullspace};
use crate::math::wide::BigInt;
use std::cmp::Ordering;

const OPERATION: &str = "nearest point of a flat";

/// How a distance is measured.
#[derive(Clone, Copy)]
pub(crate) enum Measure<'a, const N: usize> {
    /// Per coordinate: the maximum norm of the lattice coordinates. Of the points equally near, those
    /// nearest in the Euclidean norm of the lattice coordinates.
    PerCoordinate,
    /// In the metric G, exact and positive definite: the Euclidean distance in a basis whose metric
    /// it is.
    Metric(&'a Rows<N>),
}

/// A point of a flat or of one of its translates nearest to the given one, not reduced modulo the
/// lattice, with its distance: per coordinate the distance itself, in a metric its square.
#[derive(Debug, Clone)]
pub(crate) struct Near<const N: usize> {
    pub(crate) point: [BigFraction; N],
    pub(crate) distance: BigFraction,
}

fn integer(n: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(n))
}

fn zero<const N: usize>() -> [BigFraction; N] {
    std::array::from_fn(|_| integer(0))
}

/// The scalar product, in lowest terms: the values of the nested systems below would grow with
/// each step otherwise.
fn dot(a: &[BigFraction], b: &[BigFraction]) -> BigFraction {
    a.iter()
        .zip(b)
        .fold(integer(0), |s, (x, y)| s.add(&x.mul(y)))
        .lowest()
}

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

/// The solution of the square system a·x = b of `a.len()` unknowns, none where a is singular.
/// The system is solved in the exact echelon form of the core, its unknowns padded to N.
fn solve<const N: usize>(a: &[Vec<BigFraction>], b: &[BigFraction]) -> Option<Vec<BigFraction>> {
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
    let (equations, pivots) = exact::reduced(system)?;
    if pivots.len() != n || pivots.iter().enumerate().any(|(i, &p)| i != p) {
        return None;
    }
    Some(equations.into_iter().map(|e| e.1.lowest()).collect())
}

/// The point of the affine set a·v = b nearest to x in the Euclidean norm, none where the set is
/// empty: v = x − aᵀ·μ with (a·aᵀ)·μ = a·x − b, the rows of a made independent first.
fn projection<const N: usize>(
    x: &[BigFraction; N],
    system: Vec<Equation<N>>,
) -> Option<[BigFraction; N]> {
    let (rows, _) = exact::reduced(system)?;
    if rows.is_empty() {
        return Some(x.clone());
    }
    let gram: Vec<Vec<BigFraction>> = rows
        .iter()
        .map(|(a, _)| rows.iter().map(|(b, _)| dot(a, b)).collect())
        .collect();
    let rhs: Vec<BigFraction> = rows.iter().map(|(a, b)| dot(a, x).sub(b)).collect();
    let mu = solve::<N>(&gram, &rhs).expect("independent rows have a regular Gram matrix");
    Some(std::array::from_fn(|i| {
        rows.iter()
            .zip(&mu)
            .fold(x[i].clone(), |s, ((a, _), m)| s.sub(&a[i].mul(m)))
            .lowest()
    }))
}

/// The point v of the subspace with the integer normals `normals` nearest to x per coordinate,
/// and the distance ‖x − v‖∞; of the points equally near, the one nearest in the Euclidean norm.
///
/// The distance is the least t of the linear program ‖x − v‖∞ ≤ t over v in the subspace, of
/// dimension k = N − `normals.len()`: at a vertex k + 1 of the constraints ±(xᵢ − vᵢ) ≤ t hold with
/// equality, so it is the least t ≥ 0 of the solutions of those systems that keep every other
/// constraint. The points at that distance form a polytope, the subspace within the box
/// |xᵢ − vᵢ| ≤ t; the one nearest to x lies in the relative interior of a face, and is the
/// projection of x onto the affine hull of that face: of the projections of x onto the sets
/// vᵢ = xᵢ − sᵢ·t for the coordinates i with sᵢ = ±1, within the subspace, the nearest that lies in
/// the box.
fn per_coordinate<const N: usize>(
    x: &[BigFraction; N],
    normals: &[[i64; N]],
) -> ([BigFraction; N], BigFraction) {
    let k = N - normals.len();
    let in_subspace = || -> Vec<Equation<N>> {
        normals
            .iter()
            .map(|n| (n.map(integer), integer(0)))
            .collect()
    };
    if k == 0 {
        let d = x
            .iter()
            .map(BigFraction::abs)
            .max_by(BigFraction::cmp_value)
            .unwrap_or_else(|| integer(0));
        return (zero(), d);
    }
    let one = integer(1);
    let deviation = |v: &[BigFraction; N]| {
        x.iter()
            .zip(v)
            .map(|(a, b)| a.sub(b).abs())
            .max_by(BigFraction::cmp_value)
            .expect("a dimension of at least 1")
    };
    // The vertices: k + 1 coordinates S with |xᵢ − vᵢ| = t, each other with xᵢ − vᵢ equal to that
    // of the first or its negative.
    let mut best: Option<BigFraction> = None;
    for subset in subsets(N, k + 1) {
        for signs in 0..(1_usize << k) {
            let mut system = in_subspace();
            let s0 = subset[0];
            for (j, &i) in subset[1..].iter().enumerate() {
                // (x_{s0} − v_{s0}) = σ (xᵢ − vᵢ): −v_{s0} + σ·vᵢ = −x_{s0} + σ·xᵢ.
                let sigma = if signs >> j & 1 == 1 {
                    integer(-1)
                } else {
                    one.clone()
                };
                let mut row = zero::<N>();
                row[s0] = integer(-1);
                row[i] = sigma.clone();
                let value = sigma.mul(&x[i]).sub(&x[s0]);
                system.push((row, value));
            }
            let Some(v) = unique(system) else {
                continue;
            };
            let t = x[s0].sub(&v[s0]).abs();
            if deviation(&v).cmp_value(&t) == Ordering::Greater {
                continue;
            }
            if best
                .as_ref()
                .is_none_or(|b| t.cmp_value(b) == Ordering::Less)
            {
                best = Some(t);
            }
        }
    }
    let d = best.expect("a linear program bounded below has an optimal vertex");
    if d.is_zero() {
        return (x.clone(), d);
    }
    // The faces of the box: sᵢ ∈ {−1, 0, 1} per coordinate.
    let mut nearest: Option<([BigFraction; N], BigFraction)> = None;
    let faces = 3_usize.pow(u32::try_from(N).expect("a small dimension"));
    for face in 0..faces {
        let mut system = in_subspace();
        let mut code = face;
        for i in 0..N {
            let s = code % 3;
            code /= 3;
            if s == 0 {
                continue;
            }
            let mut row = zero::<N>();
            row[i] = one.clone();
            let value = if s == 1 { x[i].sub(&d) } else { x[i].add(&d) };
            system.push((row, value));
        }
        let Some(v) = projection(x, system) else {
            continue;
        };
        if deviation(&v).cmp_value(&d) == Ordering::Greater {
            continue;
        }
        let r: Vec<BigFraction> = x.iter().zip(&v).map(|(a, b)| a.sub(b)).collect();
        let squared = dot(&r, &r);
        if nearest
            .as_ref()
            .is_none_or(|(_, s)| squared.cmp_value(s) == Ordering::Less)
        {
            nearest = Some((v, squared));
        }
    }
    let (v, _) = nearest.expect("the point at the least distance lies on a face of the box");
    (v, d)
}

/// The one solution of a square system of N equations, none where it has none or many.
fn unique<const N: usize>(system: Vec<Equation<N>>) -> Option<[BigFraction; N]> {
    let (equations, pivots) = exact::reduced(system)?;
    if pivots.len() != N {
        return None;
    }
    let mut v = zero::<N>();
    for ((_, value), p) in equations.into_iter().zip(pivots) {
        v[p] = value.lowest();
    }
    Some(v)
}

/// The subsets of {0, …, n − 1} of `size` elements, each ascending.
fn subsets(n: usize, size: usize) -> Vec<Vec<usize>> {
    if size == 0 {
        return vec![Vec::new()];
    }
    if size > n {
        return Vec::new();
    }
    let mut out = subsets(n - 1, size);
    for mut s in subsets(n - 1, size - 1) {
        s.push(n - 1);
        out.push(s);
    }
    out
}

/// The lattice of the translates of a flat that matter: the images N·ℓ of the lattice vectors under
/// the normals N of the flat, a basis of them in Hermite normal form, each with a lattice vector it
/// is the image of.
struct Translates<const N: usize> {
    /// The basis vectors of N·L, each of `normals.len()` entries.
    images: Vec<Vec<BigFraction>>,
    /// Per basis vector, a lattice vector whose image it is.
    vectors: Vec<[i64; N]>,
}

fn translates<const N: usize>(
    normals: &[[i64; N]],
    lattice: &TranslationLattice<N>,
) -> Result<Translates<N>> {
    let m = normals.len();
    let basis = lattice.basis();
    let r = basis.len();
    // [N·b | e]: the image of each basis vector b of the lattice and its index; the rows of the
    // Hermite normal form with a pivot among the images are a basis of N·L with their preimages.
    let mut rows = Vec::with_capacity(r);
    for (j, b) in basis.iter().enumerate() {
        let mut row = Vec::with_capacity(m + r);
        for n in normals {
            let value = n.iter().zip(b.components()).try_fold(0_i64, |s, (&a, &x)| {
                a.checked_mul(x).and_then(|p| s.checked_add(p))
            });
            row.push(value.ok_or_else(overflow)?);
        }
        row.extend((0..r).map(|i| i64::from(i == j)));
        rows.push(row);
    }
    let form = hermite(&rows, m + r)?;
    let mut images = Vec::new();
    let mut vectors = Vec::new();
    for (row, &pivot) in form.basis.iter().zip(&form.pivots) {
        if pivot >= m {
            break;
        }
        images.push(row[..m].iter().map(|&x| integer(x)).collect());
        let mut v = [0_i64; N];
        for (c, b) in row[m..].iter().zip(basis) {
            for (vi, &bi) in v.iter_mut().zip(b.components()) {
                *vi = c
                    .checked_mul(bi)
                    .and_then(|p| vi.checked_add(p))
                    .ok_or_else(overflow)?;
            }
        }
        vectors.push(v);
    }
    Ok(Translates { images, vectors })
}

/// A positive definite quadratic form zᵀ·A·z − 2·hᵀ·z + c on integer vectors z, with its
/// decomposition L·D·Lᵀ for the enumeration of the z below a bound.
struct Quadratic {
    a: Vec<Vec<BigFraction>>,
    /// The real minimum A⁻¹·h.
    centre: Vec<BigFraction>,
    /// The diagonal D and the unit lower triangle L of A = L·D·Lᵀ.
    d: Vec<BigFraction>,
    l: Vec<Vec<BigFraction>>,
}

impl Quadratic {
    fn new<const N: usize>(a: Vec<Vec<BigFraction>>, h: &[BigFraction]) -> Self {
        let centre = if a.is_empty() {
            Vec::new()
        } else {
            solve::<N>(&a, h).expect("a positive definite form is regular")
        };
        let (d, l) = decomposition(&a);
        Self { a, centre, d, l }
    }

    /// (z − c)ᵀ·A·(z − c) for the real minimum c.
    fn excess(&self, z: &[BigInt]) -> BigFraction {
        let r: Vec<BigFraction> = z
            .iter()
            .zip(&self.centre)
            .map(|(x, c)| BigFraction::integer(x).sub(c))
            .collect();
        let ar: Vec<BigFraction> = self.a.iter().map(|row| dot(row, &r)).collect();
        dot(&r, &ar)
    }

    /// The integer vector of the rounded real minimum.
    fn rounded(&self) -> Vec<BigInt> {
        self.centre.iter().map(nearest_integer).collect()
    }

    /// Every integer z with (z − c)ᵀ·A·(z − c) ≤ bound: per coordinate from the last, the integers
    /// within the bound left by those after it, as (z − c)ᵀA(z − c) = Σᵢ dᵢ·(Σ_{j≥i} Lⱼᵢ(zⱼ − cⱼ))².
    fn within(&self, bound: &BigFraction) -> Vec<Vec<BigInt>> {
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
fn decomposition(a: &[Vec<BigFraction>]) -> (Vec<BigFraction>, Vec<Vec<BigFraction>>) {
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
fn reduced_basis(a: &[Vec<BigFraction>]) -> (Vec<Vec<BigInt>>, Vec<Vec<BigFraction>>) {
    let n = a.len();
    let mut u: Vec<Vec<BigInt>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| BigInt::from_i64(i64::from(i == j)))
                .collect()
        })
        .collect();
    let mut g = a.to_vec();
    let three_quarters = integer(3).div(&integer(4)).expect("4 is not zero");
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
        let lovasz = three_quarters.sub(&mu.mul(mu)).mul(&d[k - 1]);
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
fn nearest_integer(x: &BigFraction) -> BigInt {
    let half = integer(1).div(&integer(2)).expect("2 is not zero");
    x.add(&half).floor_quotient(1)
}

/// The difference a − b of two points.
fn difference<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> [BigFraction; N] {
    std::array::from_fn(|i| a[i].sub(&b[i]))
}

/// The search for the translate of a flat nearest to q: the quotient metric M = N·G⁻¹·Nᵀ on the
/// images y = N·x under the normals N of the flat, and the quadratic form of the squared distance
/// in the coordinates of a reduced basis of the images N·L of the lattice.
struct Problem<'a, const N: usize> {
    q: &'a [BigFraction; N],
    through: &'a [BigFraction; N],
    normals: Vec<[i64; N]>,
    normal_rows: Vec<[BigFraction; N]>,
    /// G⁻¹·nᵀ for each normal n.
    inverse_normals: Vec<[BigFraction; N]>,
    quotient: Vec<Vec<BigFraction>>,
    translates: Translates<N>,
    /// The rows of U: the coordinates z of the basis of N·L are Uᵀ·z′ in the reduced basis.
    u: Vec<Vec<BigInt>>,
    /// N·(q − through).
    target: Vec<BigFraction>,
    /// U·h.
    h: Vec<BigFraction>,
    form: Quadratic,
}

impl<'a, const N: usize> Problem<'a, N> {
    fn new(
        q: &'a [BigFraction; N],
        through: &'a [BigFraction; N],
        directions: &[[i64; N]],
        lattice: &TranslationLattice<N>,
        g: &Rows<N>,
    ) -> Result<Self> {
        let normals = nullspace(directions);
        let normal_rows: Vec<[BigFraction; N]> = normals.iter().map(|n| n.map(integer)).collect();
        let translates = translates(&normals, lattice)?;
        let g_rows: Vec<Vec<BigFraction>> = g.iter().map(|r| r.to_vec()).collect();
        let inverse_normals: Vec<[BigFraction; N]> = normal_rows
            .iter()
            .map(|n| {
                let u = solve::<N>(&g_rows, n).expect("a metric is regular");
                std::array::from_fn(|i| u[i].clone())
            })
            .collect();
        let quotient: Vec<Vec<BigFraction>> = normal_rows
            .iter()
            .map(|a| inverse_normals.iter().map(|u| dot(a, u)).collect())
            .collect();
        let inverse = |w: &[BigFraction]| -> Vec<BigFraction> {
            solve::<N>(&quotient, w).expect("the quotient metric is regular")
        };
        let x = difference(q, through);
        let target: Vec<BigFraction> = normal_rows.iter().map(|n| dot(n, &x)).collect();
        // In the coordinates z of the basis of N·L: Q(z) = (t − Σ zᵢbᵢ)ᵀM⁻¹(t − Σ zᵢbᵢ).
        let inverse_images: Vec<Vec<BigFraction>> =
            translates.images.iter().map(|b| inverse(b)).collect();
        let a: Vec<Vec<BigFraction>> = translates
            .images
            .iter()
            .map(|bi| inverse_images.iter().map(|w| dot(bi, w)).collect())
            .collect();
        let h: Vec<BigFraction> = inverse_images.iter().map(|w| dot(w, &target)).collect();
        // In a reduced basis, the rows of U: z = Uᵀ·z′, the form U·A·Uᵀ and U·h.
        let (u, a) = reduced_basis(&a);
        let h: Vec<BigFraction> = u
            .iter()
            .map(|r| dot(&r.iter().map(BigFraction::integer).collect::<Vec<_>>(), &h))
            .collect();
        let form = Quadratic::new::<N>(a, &h);
        Ok(Self {
            q,
            through,
            normals,
            normal_rows,
            inverse_normals,
            quotient,
            translates,
            u,
            target,
            h,
            form,
        })
    }

    /// M⁻¹·w for a vector w of images.
    fn apply_inverse(&self, w: &[BigFraction]) -> Vec<BigFraction> {
        solve::<N>(&self.quotient, w).expect("the quotient metric is regular")
    }

    /// The image N·x.
    fn y_of(&self, x: &[BigFraction; N]) -> Vec<BigFraction> {
        self.normal_rows.iter().map(|n| dot(n, x)).collect()
    }

    /// The residual x = q − through − ℓ of the translate by ℓ = Σ zᵢ·ℓᵢ, z = Uᵀ·z′.
    fn residual(&self, reduced: &[BigInt]) -> [BigFraction; N] {
        let z: Vec<BigInt> = (0..self.u.len())
            .map(|j| {
                self.u
                    .iter()
                    .zip(reduced)
                    .fold(BigInt::from_i64(0), |s, (r, c)| s.add(&r[j].mul(c)))
            })
            .collect();
        let mut x = difference(self.q, self.through);
        for (zi, vector) in z.iter().zip(&self.translates.vectors) {
            for (xi, &c) in x.iter_mut().zip(vector) {
                *xi = xi.sub(&BigFraction::integer(zi).mul(&integer(c)));
            }
        }
        x
    }

    /// The translates nearest in the metric G, with the feet of q on them and the squared
    /// distances.
    fn in_metric(&self) -> Vec<Near<N>> {
        let form = &self.form;
        let bound = form.excess(&form.rounded());
        let mut found: Vec<(BigFraction, Vec<BigInt>)> = form
            .within(&bound)
            .into_iter()
            .map(|z| (form.excess(&z), z))
            .collect();
        let least = found
            .iter()
            .map(|(e, _)| e.clone())
            .min_by(BigFraction::cmp_value)
            .expect("the rounded minimum lies within its own bound");
        found.retain(|(e, _)| e.cmp_value(&least) == Ordering::Equal);
        found
            .into_iter()
            .map(|(_, z)| {
                let x = self.residual(&z);
                // The foot: q − G⁻¹·Nᵀ·M⁻¹·N·x, at the squared distance (N·x)ᵀ·M⁻¹·(N·x).
                let y = self.y_of(&x);
                let w = self.apply_inverse(&y);
                let step: [BigFraction; N] = std::array::from_fn(|i| {
                    self.inverse_normals
                        .iter()
                        .zip(&w)
                        .fold(integer(0), |s, (u, wk)| s.add(&u[i].mul(wk)))
                });
                Near {
                    point: difference(self.q, &step),
                    distance: dot(&y, &w),
                }
            })
            .collect()
    }

    /// The point of the translate by z nearest to q per coordinate, of those the nearest in the
    /// Euclidean norm of the lattice coordinates.
    fn at(&self, z: &[BigInt]) -> Near<N> {
        let x = self.residual(z);
        let (v, d) = per_coordinate(&x, &self.normals);
        // The point through + ℓ + v = q − (x − v).
        let step = difference(&x, &v);
        Near {
            point: difference(self.q, &step),
            distance: d,
        }
    }

    /// The squared Euclidean distance of the point set onto, the tie-break.
    fn euclidean(&self, near: &Near<N>) -> BigFraction {
        let r = difference(self.q, &near.point);
        dot(&r, &r)
    }

    /// The translates nearest per coordinate, of those at the least distance the Euclidean
    /// nearest in the lattice coordinates (here G = I).
    fn per_coordinate(
        &self,
        directions: &[[i64; N]],
        lattice: &TranslationLattice<N>,
    ) -> Vec<Near<N>> {
        let form = &self.form;
        let first = self.at(&form.rounded());
        let real_minimum =
            dot(&self.target, &self.apply_inverse(&self.target)).sub(&dot(&self.h, &form.centre));
        // No translate is nearer per coordinate than the span U of the flat and the lattice.
        let mut spanning: Vec<[i64; N]> = directions.to_vec();
        spanning.extend(lattice.basis().iter().map(|b| *b.components()));
        let normals_of_span = nullspace(&spanning);
        let least = if normals_of_span.is_empty() {
            integer(0)
        } else {
            per_coordinate(&difference(self.q, self.through), &normals_of_span).1
        };
        // Where the first is as near as U, every translate as near is a candidate, and those
        // that matter, the Euclidean nearest of them, lie within its Euclidean distance; else
        // every translate at most as near lies within √N times its distance per coordinate,
        // ‖v‖₂ ≤ √N·‖v‖∞. The squared Euclidean distance of a translate is Q(z) plus the real
        // minimum.
        let bound = if first.distance.cmp_value(&least) == Ordering::Equal {
            self.euclidean(&first).sub(&real_minimum)
        } else {
            first
                .distance
                .mul(&first.distance)
                .mul(&integer(i64::try_from(N).expect("a small dimension")))
                .sub(&real_minimum)
        };
        let mut found: Vec<(Near<N>, BigFraction)> = Vec::new();
        for z in form.within(&bound) {
            let near = self.at(&z);
            let e = self.euclidean(&near);
            let order = found.first().map(|(f, fe)| {
                near.distance
                    .cmp_value(&f.distance)
                    .then_with(|| e.cmp_value(fe))
            });
            match order {
                Some(Ordering::Greater) => {}
                Some(Ordering::Equal) => found.push((near, e)),
                _ => found = vec![(near, e)],
            }
        }
        if found.is_empty() {
            return vec![first];
        }
        found.into_iter().map(|(near, _)| near).collect()
    }
}

/// Every point of the flat `through` + span `directions` and of its translates by the lattice
/// nearest to q in the measure, each once per translate, with the distance (in a metric its
/// square); per coordinate, of the points at the least distance those of the least Euclidean
/// distance in the lattice coordinates. The directions are linearly independent integer vectors.
///
/// # Errors
///
/// [`Error::Overflow`] where an image of a lattice vector under the normals of the flat, or an
/// entry of its Hermite normal form, does not fit.
pub(crate) fn nearest<const N: usize>(
    q: &[BigFraction; N],
    through: &[BigFraction; N],
    directions: &[[i64; N]],
    lattice: &TranslationLattice<N>,
    measure: Measure<'_, N>,
) -> Result<Vec<Near<N>>> {
    if directions.len() == N {
        return Ok(vec![Near {
            point: q.clone(),
            distance: integer(0),
        }]);
    }
    // The quotient metric on y = N·x: the squared distance of x to the subspace is yᵀ·M⁻¹·y with
    // M = N·G⁻¹·Nᵀ (G = I per coordinate, for the enumeration).
    let identity: Rows<N> =
        std::array::from_fn(|i| std::array::from_fn(|j| integer(i64::from(i == j))));
    Ok(match measure {
        Measure::PerCoordinate => Problem::new(q, through, directions, lattice, &identity)?
            .per_coordinate(directions, lattice),
        Measure::Metric(g) => Problem::new(q, through, directions, lattice, g)?.in_metric(),
    })
}

#[cfg(test)]
mod tests;

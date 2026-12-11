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
use crate::math::exact::{BigFraction, Rows, difference};
use crate::math::matrix::assert_small;
use crate::math::normal_form::{hermite, nullspace};
use crate::math::reduction::{Quadratic, dot, integer, reduced_basis, solve};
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
/// lattice, with its distance: per coordinate the distance itself, in a metric its square; and
/// the square of its Euclidean distance, the tie-break of points equally near: per coordinate in
/// the lattice coordinates, in a metric the square of the distance itself.
#[derive(Debug, Clone)]
pub(crate) struct Near<const N: usize> {
    pub(crate) point: [BigFraction; N],
    pub(crate) distance: BigFraction,
    pub(crate) euclidean: BigFraction,
}

fn zero<const N: usize>() -> [BigFraction; N] {
    std::array::from_fn(|_| integer(0))
}

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

/// The point v of the subspace with the integer normals `normals`, linearly independent, nearest
/// to x per coordinate, and the distance ‖x − v‖∞; of the points equally near, the one nearest in
/// the Euclidean norm. The subspace is the space (no normal), a hyperplane (one normal,
/// [`onto_hyperplane`]), the origin or a line ([`onto_line`]); in the dimensions the crate computes
/// in (at most 3) there is no other.
fn per_coordinate<const N: usize>(
    x: &[BigFraction; N],
    normals: &[[i64; N]],
) -> ([BigFraction; N], BigFraction) {
    assert_small::<N>();
    match normals {
        [] => (x.clone(), integer(0)),
        [n] => onto_hyperplane(x, n),
        _ => match nullspace(normals).as_slice() {
            [] => (zero(), largest(x.iter().map(BigFraction::abs))),
            [u] => onto_line(x, u),
            _ => unreachable!(
                "a subspace of dimension and codimension at least 2 needs four dimensions"
            ),
        },
    }
}

/// The largest of values, of which there is at least one.
fn largest(values: impl Iterator<Item = BigFraction>) -> BigFraction {
    values
        .max_by(BigFraction::cmp_value)
        .expect("a dimension of at least 1")
}

/// The least of values, of which there is at least one.
fn least(values: impl Iterator<Item = BigFraction>) -> BigFraction {
    values
        .min_by(BigFraction::cmp_value)
        .expect("a dimension of at least 1")
}

/// The hyperplane n·v = 0: for every v on it |n·x| = |n·(x − v)| ≤ ‖n‖₁·‖x − v‖∞, so that the
/// distance is at least t = |n·x|/‖n‖₁, with equality exactly where xᵢ − vᵢ = sign(n·x)·sign(nᵢ)·t
/// for every nᵢ ≠ 0; the other differences are free within [−t, t], and 0 for the Euclidean
/// nearest.
fn onto_hyperplane<const N: usize>(
    x: &[BigFraction; N],
    n: &[i64; N],
) -> ([BigFraction; N], BigFraction) {
    let s = n
        .iter()
        .zip(x)
        .fold(integer(0), |s, (&ni, xi)| s.add(&integer(ni).mul(xi)))
        .lowest();
    if s.is_zero() {
        return (x.clone(), s);
    }
    let length = n.iter().fold(BigInt::from_i64(0), |s, &ni| {
        s.add(&BigInt::from_i64(ni).abs())
    });
    let t = s
        .abs()
        .div(&BigFraction::integer(&length))
        .expect("a normal is not zero")
        .lowest();
    let sign = if s.cmp_value(&integer(0)) == Ordering::Less {
        -1
    } else {
        1
    };
    let v = std::array::from_fn(|i| match n[i].signum() * sign {
        0 => x[i].clone(),
        1 => x[i].sub(&t).lowest(),
        _ => x[i].add(&t).lowest(),
    });
    (v, t)
}

/// The line of the integer direction u: f(s) = maxᵢ |xᵢ − s·uᵢ| is convex and piecewise linear,
/// and the ends of the interval of its least values are points where two of the |xᵢ − s·uᵢ| meet,
/// xᵢ − s·uᵢ = ±(xⱼ − s·uⱼ), or one vanishes; of the points of that interval the Euclidean nearest
/// to x is the projection s = u·x/u·u held within it.
fn onto_line<const N: usize>(
    x: &[BigFraction; N],
    u: &[i64; N],
) -> ([BigFraction; N], BigFraction) {
    let u: [BigFraction; N] = u.map(integer);
    let mut candidates: Vec<BigFraction> = Vec::new();
    for i in 0..N {
        if let Some(s) = x[i].div(&u[i]) {
            candidates.push(s.lowest());
        }
        for j in i + 1..N {
            for sign in [1, -1] {
                let sign = integer(sign);
                if let Some(s) = x[i].sub(&sign.mul(&x[j])).div(&u[i].sub(&sign.mul(&u[j]))) {
                    candidates.push(s.lowest());
                }
            }
        }
    }
    let f = |s: &BigFraction| largest(x.iter().zip(&u).map(|(xi, ui)| xi.sub(&s.mul(ui)).abs()));
    let values: Vec<(BigFraction, BigFraction)> = candidates
        .into_iter()
        .map(|s| {
            let d = f(&s).lowest();
            (s, d)
        })
        .collect();
    let d = least(values.iter().map(|(_, d)| d.clone()));
    let ends: Vec<&BigFraction> = values
        .iter()
        .filter(|(_, v)| v.cmp_value(&d) == Ordering::Equal)
        .map(|(s, _)| s)
        .collect();
    let low = ends
        .iter()
        .copied()
        .min_by(|a, b| a.cmp_value(b))
        .expect("a least value is taken at a candidate");
    let high = ends
        .iter()
        .copied()
        .max_by(|a, b| a.cmp_value(b))
        .expect("a least value is taken at a candidate");
    let projected = dot(x, &u)
        .div(&dot(&u, &u))
        .expect("a direction is not zero");
    let s = if projected.cmp_value(low) == Ordering::Less {
        low.clone()
    } else if projected.cmp_value(high) == Ordering::Greater {
        high.clone()
    } else {
        projected
    };
    (std::array::from_fn(|i| s.mul(&u[i]).lowest()), d)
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
        let centre = if a.is_empty() {
            Vec::new()
        } else {
            solve::<N>(&a, &h).expect("a positive definite form is regular")
        };
        let form = Quadratic::new(a, centre);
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
                let distance = dot(&y, &w);
                Near {
                    point: difference(self.q, &step),
                    euclidean: distance.clone(),
                    distance,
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
            euclidean: dot(&step, &step),
        }
    }

    /// The translates nearest per coordinate, of those at the least distance the Euclidean
    /// nearest in the lattice coordinates (here G = I).
    ///
    /// The search covers the translates within the Euclidean reach of the first one found. Its
    /// cost is bounded where the lattice is spanned by coordinate unit vectors, as the lattices
    /// of every family are (ℤᴺ, and the unit vectors of the periodic coordinates for a lattice of
    /// lower rank): the reach then grows with the distance along the lattice only. For a lattice of
    /// lower rank in an oblique direction and a point far from the span of the flat and the
    /// lattice, the number of translates searched grows with the square root of that distance.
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
            first.euclidean.sub(&real_minimum)
        } else {
            first
                .distance
                .mul(&first.distance)
                .mul(&integer(i64::try_from(N).expect("a small dimension")))
                .sub(&real_minimum)
        };
        let rounded = form.rounded();
        let mut found: Vec<Near<N>> = Vec::new();
        for z in form.within(&bound) {
            let near = if z == rounded {
                first.clone()
            } else {
                self.at(&z)
            };
            let order = found.first().map(|f| {
                near.distance
                    .cmp_value(&f.distance)
                    .then_with(|| near.euclidean.cmp_value(&f.euclidean))
            });
            match order {
                Some(Ordering::Greater) => {}
                Some(Ordering::Equal) => found.push(near),
                _ => found = vec![near],
            }
        }
        if found.is_empty() {
            return vec![first];
        }
        found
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
            euclidean: integer(0),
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

/// A lower bound of the distance of q to the flat `through` + span `directions` and its
/// translates by the lattice, in the measure of [`nearest`] (per coordinate the distance, in a
/// metric its square), at the cost of a few scalar products. For a normal n of the flat the
/// values n·ℓ of the lattice vectors are the multiples of g = gcd(n·bⱼ) over the basis, so that
/// |n·(q − v)| ≥ dist(n·(q − through), gℤ) for every point v of every translate; and
/// |n·w| ≤ ‖n‖₁·‖w‖∞, (n·w)² ≤ (n·G⁻¹·nᵀ)·(wᵀ·G·w). The largest over the normals; per coordinate
/// it is the distance itself for a hyperplane ([`onto_hyperplane`]).
pub(crate) fn lower_bound<const N: usize>(
    q: &[BigFraction; N],
    through: &[BigFraction; N],
    directions: &[[i64; N]],
    lattice: &TranslationLattice<N>,
    measure: Measure<'_, N>,
) -> BigFraction {
    let x = difference(q, through);
    let mut bound = integer(0);
    for n in nullspace(directions) {
        let y = n
            .iter()
            .zip(&x)
            .fold(integer(0), |s, (&ni, xi)| s.add(&integer(ni).mul(xi)));
        let g = lattice.basis().iter().fold(BigInt::from_i64(0), |g, b| {
            let image = n
                .iter()
                .zip(b.components())
                .fold(BigInt::from_i64(0), |s, (&ni, &bi)| {
                    s.add(&BigInt::from_i64(ni).mul(&BigInt::from_i64(bi)))
                });
            g.gcd(&image)
        });
        let off = if g.is_zero() {
            y.abs()
        } else {
            let g = BigFraction::integer(&g);
            let f = y.div(&g).expect("g is not zero").fract();
            let rest = integer(1).sub(&f);
            let f = if rest.cmp_value(&f) == Ordering::Less {
                rest
            } else {
                f
            };
            f.mul(&g)
        };
        let value = match measure {
            Measure::PerCoordinate => {
                let length = n.iter().fold(BigInt::from_i64(0), |s, &ni| {
                    s.add(&BigInt::from_i64(ni).abs())
                });
                off.div(&BigFraction::integer(&length))
                    .expect("a normal is not zero")
            }
            Measure::Metric(g) => {
                let rows: Vec<Vec<BigFraction>> = g.iter().map(|r| r.to_vec()).collect();
                let n = n.map(integer);
                let u = solve::<N>(&rows, &n).expect("a metric is regular");
                off.mul(&off)
                    .div(&dot(&n, &u))
                    .expect("a metric is positive definite")
            }
        }
        .lowest();
        if value.cmp_value(&bound) == Ordering::Greater {
            bound = value;
        }
    }
    bound
}

#[cfg(test)]
mod tests;

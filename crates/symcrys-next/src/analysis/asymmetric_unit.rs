//! The asymmetric unit of a group with translations, in every dimension: the inequalities its
//! family prints (convention data, in the basis of the conventional cell) and the convex region
//! they bound, computed from them exactly (ITA 2016 § 2.1.3.8, pp. 159–160; ITC Vol. E § 1.2.8.1,
//! p. 15).
//!
//! The region is given by its vertices, its facets and the directions in which it is unbounded,
//! so that it is the set of the points v + Σ tᵢ dᵢ, v in the convex hull of the vertices and
//! every tᵢ ≥ 0 (Minkowski and Weyl). A region that holds whole lines (the strip of a frieze group
//! bounded in x only) has no vertex of its own: its vertices are those of its section with the
//! coordinate subspace through the origin that meets those lines once, the coordinates of the free
//! columns of its inequalities 0, and its directions hold both senses of the lines. The order of
//! the boundary in the plane is computed in [`boundary`].

mod boundary;

use crate::catalogue::{AffineGroupKey, Setting};
use crate::math::exact::{self, BigFraction};
use crate::math::normal_form;
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;
use std::cmp::Ordering;

/// An inequality a·x ≤ c of an asymmetric unit in the basis of the conventional cell: in the plane
/// a·x + b·y ≤ c, its coefficients `[a, b]` and its bound c. Those of the asymmetric units the
/// crate gives are integers without a common factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct Inequality<const N: usize> {
    /// The coefficients of the coordinates x, y (in space x, y, z).
    #[cfg_attr(feature = "serde", serde(with = "crate::serde::array"))]
    pub coefficients: [i64; N],
    /// The bound c.
    pub bound: i64,
}

/// A facet of an asymmetric unit: a face of one dimension less than the space, on the line (the
/// plane, the point) of an inequality that holds it with equality.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct Facet {
    /// The index into [`AsymmetricUnit::inequalities`] of the first inequality, in their order,
    /// that holds the facet with equality.
    pub inequality: usize,
    /// The indices into [`AsymmetricUnit::vertices`] of the vertices of the facet, ascending; for
    /// a unit that holds whole lines those of the section, so that a line of a strip has one.
    pub vertices: Box<[usize]>,
}

/// The asymmetric unit of a group as its family prints it: its inequalities, and the convex
/// region they bound, given by its vertices, its facets and the directions in which it is
/// unbounded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct AsymmetricUnit<const N: usize> {
    inequalities: Box<[Inequality<N>]>,
    vertices: Box<[Vector<Rational, N>]>,
    facets: Box<[Facet]>,
    directions: Box<[Vector<i64, N>]>,
}

/// The data of the asymmetric units have small coefficients.
const DATA: &str = "an inequality of an asymmetric unit has small integer coefficients";

impl<const N: usize> AsymmetricUnit<N> {
    /// The printed inequalities, all of them in their printed order, also those that hold no facet
    /// (`x ≤ 2/3` of `p3`): a double inequality gives one per bound (0 ≤ x ≤ 1/2: −x ≤ 0, then
    /// 2x ≤ 1), a bound by a `min` or a `max` one per argument.
    #[must_use]
    pub fn inequalities(&self) -> &[Inequality<N>] {
        &self.inequalities
    }

    /// The vertices, exactly, in the basis of the conventional cell; for a unit that holds whole
    /// lines (a strip) those of its section with the coordinates of the free columns of its
    /// inequalities 0. In the plane in the order of the boundary, counter-clockwise (from a
    /// towards b): for a bounded unit from the vertex with the smallest y and, of those, the
    /// smallest x; for an unbounded one with an edge from the vertex where the boundary comes in
    /// from infinity. Vertices that share no edge (those of a strip, or a single one) and those of
    /// every other dimension are ordered by the last coordinate, then by the one before it (on the
    /// line by x).
    #[must_use]
    pub fn vertices(&self) -> &[Vector<Rational, N>] {
        &self.vertices
    }

    /// The facets, in the order of their inequalities: on the line the end points, in the plane
    /// the edges (segments and rays, and for a strip its two lines), in space the faces.
    #[must_use]
    pub fn facets(&self) -> &[Facet] {
        &self.facets
    }

    /// The directions in which the unit is unbounded, the edges of the cone of its unbounded
    /// directions, each the shortest integer vector along it and in its sense, ordered as the
    /// vertices are in every dimension but the plane; empty for a bounded unit (`0, 1` for the
    /// half-strip 0 ≤ x ≤ 1/2, 0 ≤ y of `p2mm`; `0, 1` and `0, −1` for the strip 0 ≤ x ≤ 1 of
    /// `p1`).
    #[must_use]
    pub fn directions(&self) -> &[Vector<i64, N>] {
        &self.directions
    }

    /// The asymmetric unit of the inequalities, in their order, its vertices ordered by the last
    /// coordinate, then by the one before it.
    ///
    /// # Panics
    ///
    /// Where the inequalities bound no region or their coefficients are not small: a fault of the
    /// crate's data.
    pub(crate) fn new(inequalities: Box<[Inequality<N>]>) -> Self {
        let rows: Vec<[i64; N]> = inequalities.iter().map(|e| e.coefficients).collect();
        let (_, pivots) = normal_form::primitive_echelon(&rows);
        let rank = pivots.len();
        assert!(rank > 0, "an asymmetric unit is bounded in some direction");
        // The section with the coordinates of the free columns 0 meets every line of the region
        // once.
        let section: Vec<[i64; N]> = (0..N)
            .filter(|c| !pivots.contains(c))
            .map(|c| std::array::from_fn(|j| i64::from(j == c)))
            .collect();
        let mut vertices: Vec<Vector<Rational, N>> = Vec::new();
        for chosen in subsets(inequalities.len(), rank) {
            let mut m = section.clone();
            m.extend(chosen.iter().map(|&k| inequalities[k].coefficients));
            let mut rhs = vec![0; section.len()];
            rhs.extend(chosen.iter().map(|&k| inequalities[k].bound));
            let Ok(inverse) = Matrix::new(std::array::from_fn(|i| m[i])).inverse() else {
                continue;
            };
            let c = Vector::new(std::array::from_fn(|i| {
                Rational::integer(rhs[i]).expect(DATA)
            }));
            let v = inverse.checked_apply(&c).expect(DATA);
            if !vertices.contains(&v)
                && inequalities.iter().all(|e| excess(e, &v) <= Rational::ZERO)
            {
                vertices.push(v);
            }
        }
        assert!(
            !vertices.is_empty(),
            "the inequalities of an asymmetric unit bound a region"
        );
        vertices.sort_by(|p, q| from_the_last(p.components(), q.components()));
        let directions = directions(&inequalities, &section, rank);
        let facets = facets(&inequalities, &vertices, &directions);
        Self {
            inequalities,
            vertices: vertices.into(),
            facets,
            directions,
        }
    }
}

/// The directions of the region: the edges of the cone of the directions d with a·d ≤ 0 for every
/// inequality, within the section, each where N − 1 independent equations hold, and both senses of
/// the lines the region holds.
fn directions<const N: usize>(
    inequalities: &[Inequality<N>],
    section: &[[i64; N]],
    rank: usize,
) -> Box<[Vector<i64, N>]> {
    let unbounded = |d: &[i64; N]| inequalities.iter().all(|e| dot(&e.coefficients, d) <= 0);
    let mut out: Vec<[i64; N]> = Vec::new();
    for chosen in subsets(inequalities.len(), rank - 1) {
        let mut m = section.to_vec();
        m.extend(chosen.iter().map(|&k| inequalities[k].coefficients));
        let along = normal_form::nullspace(&m);
        if let [d] = along[..] {
            for d in [d, d.map(|x| -x)] {
                if unbounded(&d) && !out.contains(&d) {
                    out.push(d);
                }
            }
        }
    }
    let rows: Vec<[i64; N]> = inequalities.iter().map(|e| e.coefficients).collect();
    for line in normal_form::nullspace(&rows) {
        out.push(line);
        out.push(line.map(|x| -x));
    }
    out.sort_by(from_the_last);
    out.into_iter().map(Vector::new).collect()
}

/// The facets: for each inequality in order, the face where it holds with equality, where that
/// face spans one dimension less than the space and no earlier inequality holds the same.
fn facets<const N: usize>(
    inequalities: &[Inequality<N>],
    vertices: &[Vector<Rational, N>],
    directions: &[Vector<i64, N>],
) -> Box<[Facet]> {
    let mut out: Vec<Facet> = Vec::new();
    let mut faces: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    for (k, e) in inequalities.iter().enumerate() {
        let on: Vec<usize> = (0..vertices.len())
            .filter(|&i| excess(e, &vertices[i]) == Rational::ZERO)
            .collect();
        let along: Vec<usize> = (0..directions.len())
            .filter(|&i| dot(&e.coefficients, directions[i].components()) == 0)
            .collect();
        let Some(&first) = on.first() else {
            continue;
        };
        let spanning: Vec<[BigFraction; N]> = on
            .iter()
            .map(|&i| {
                let d = vertices[i].checked_sub(&vertices[first]).expect(DATA);
                exact::components(d.components())
            })
            .chain(along.iter().map(|&i| {
                exact::components(
                    &directions[i]
                        .components()
                        .map(|x| Rational::integer(x).expect(DATA)),
                )
            }))
            .collect();
        let (span, _) =
            exact::primitive_echelon(&spanning, "facets of an asymmetric unit").expect(DATA);
        let face = (on, along);
        // A facet is a face of codimension 1.
        if N.checked_sub(span.len()) == Some(1) && !faces.contains(&face) {
            out.push(Facet {
                inequality: k,
                vertices: face.0.clone().into(),
            });
            faces.push(face);
        }
    }
    out.into()
}

/// The order of the vertices and directions in every dimension but the plane: by the last
/// coordinate, then by the one before it.
fn from_the_last<T: Ord, const N: usize>(p: &[T; N], q: &[T; N]) -> Ordering {
    p.iter().rev().cmp(q.iter().rev())
}

/// Every set of `k` of the indices `0..n`, each ascending, in lexicographic order.
fn subsets(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![Vec::new()];
    }
    if k > n {
        return Vec::new();
    }
    let mut out = Vec::new();
    for last in k - 1..n {
        for mut s in subsets(last, k - 1) {
            s.push(last);
            out.push(s);
        }
    }
    out.sort();
    out
}

/// a·p − c, exactly.
fn excess<const N: usize>(e: &Inequality<N>, p: &Vector<Rational, N>) -> Rational {
    let integer = |n: i64| Rational::integer(n).expect(DATA);
    Vector::new(e.coefficients.map(integer))
        .dot(p)
        .and_then(|ap| ap.checked_sub(integer(e.bound)))
        .expect(DATA)
}

/// a·d, exactly.
fn dot<const N: usize>(a: &[i64; N], d: &[i64; N]) -> i64 {
    Vector::new(*a).dot(&Vector::new(*d)).expect(DATA)
}

impl<K: AffineGroupKey> Setting<K> {
    /// The asymmetric unit as the family prints it in the block "Asymmetric unit": its inequalities
    /// in their printed order, and the convex region they bound, its vertices, facets and the
    /// directions in which it is unbounded; in the basis of the conventional cell.
    ///
    /// - The plane groups: ITA 2016 Chapter 2.2, pp. 176–192 (§ 2.1.3.8, pp. 159–160). `p3`:
    ///   0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ (1 + y)/2; y ≤ min(1 − x, (1 + x)/2), with the vertices
    ///   0,0; 1/2,0; 2/3,1/3; 1/3,2/3; 0,1/2.
    /// - The frieze groups: ITC Vol. E (2nd ed., 2010) Part 2, pp. 32–38 (§ 1.2.8.1, p. 15). The
    ///   translations of a frieze are those of a line: Vol. E bounds x between 0 and an upper limit
    ///   and y, where at all, from below by 0, so that the unit is a strip or a half-strip. `p2mm`:
    ///   0 ≤ x ≤ 1/2; 0 ≤ y, with the vertices 0,0; 1/2,0 and the direction 0,1.
    /// - The line groups: D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D. `pm`:
    ///   0 ≤ x ≤ 1/2.
    ///
    /// ```
    /// use symcrys_next::frieze_groups::FriezeGroup;
    /// use symcrys_next::plane_groups::PlaneGroup;
    /// use symcrys_next::Vector;
    ///
    /// let unit = PlaneGroup::P4mm.default_setting().asymmetric_unit();
    /// assert_eq!(unit.vertices().len(), 3); // 0,0; 1/2,1/2; 0,1/2
    /// assert_eq!(unit.inequalities()[4].coefficients, [1, -1]); // x ≤ y
    /// assert_eq!(unit.edges(), [4, 3, 0]);
    ///
    /// let unit = FriezeGroup::P2mm.default_setting().asymmetric_unit();
    /// assert_eq!(unit.inequalities().len(), 3);
    /// let upper = unit.inequalities()[1];
    /// assert_eq!((upper.coefficients, upper.bound), ([2, 0], 1)); // 2x ≤ 1
    /// assert_eq!(unit.directions(), [Vector::new([0, 1])]);
    /// ```
    #[must_use]
    pub fn asymmetric_unit<const N: usize>(self) -> &'static AsymmetricUnit<N>
    where
        K: AffineGroupKey<Operation = AffineOp<N>>,
    {
        <K as crate::catalogue::affine_group::sealed::Affine>::affine_of(self)
            .asymmetric_unit
            .get_or_init(|| {
                <K as crate::catalogue::affine_group::sealed::Affine>::asymmetric_unit_of(self)
            })
    }
}

#[cfg(test)]
mod tests;

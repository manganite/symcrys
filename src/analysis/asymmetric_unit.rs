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
mod conditions;

pub use conditions::AsymmetricUnitCondition;

use crate::catalogue::{AffineGroupKey, Setting};
use crate::math::exact::{self, BigFraction};
use crate::math::normal_form;
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;
use std::cmp::Ordering;

/// An inequality a·x ≤ c that bounds an asymmetric unit, in the coordinates of the conventional
/// cell: in the plane a₁x + a₂y ≤ c.
///
/// The numbers are integers without a common factor, so that x ≤ 1/2 is 2x ≤ 1. Given by
/// [`AsymmetricUnit::inequalities`], or read from its text:
///
/// ```
/// use symcrys::Inequality;
///
/// let e: Inequality<2> = "x <= (1 + y)/2".parse()?;
/// assert_eq!((e.coefficients, e.bound), ([2, -1], 1));
/// assert_eq!(e.to_string(), "x ≤ (1 + y)/2");
/// # Ok::<(), symcrys::Error>(())
/// ```
///
/// `N` is 1, 2 or 3; reading and writing an inequality of another dimension is refused at compile
/// time:
///
/// ```compile_fail,E0080
/// use symcrys::Inequality;
///
/// let four: Inequality<4> = "x ≤ 1".parse().unwrap();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Inequality<const N: usize> {
    /// The factors a of the coordinates x, y, z, as many as the dimension.
    pub coefficients: [i64; N],
    /// The bound c.
    pub bound: i64,
}

/// A side of an asymmetric unit: in the plane an edge, on the line an end point.
///
/// Given by [`AsymmetricUnit::facets`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct Facet {
    /// The index of the inequality on whose limit the side lies, in
    /// [`AsymmetricUnit::inequalities`], counted from 0; of several the first.
    pub inequality: usize,
    /// The indices of the corners on the side, in [`AsymmetricUnit::vertices`], counted from 0 and
    /// ascending.
    ///
    /// An edge that runs to infinity has one, and so has each line of a strip.
    pub vertices: Box<[usize]>,
}

/// The asymmetric unit of a group with translations: a region that holds a point of every orbit,
/// and two points of one orbit only on its boundary.
///
/// It is given by its inequalities and by the region they bound: its vertices, its sides (facets)
/// and the directions in which it extends to infinity, all exact, in the coordinates of the
/// conventional cell. Another region would serve as well; this is the one printed for the group.
/// Its text is the printed one, `0 ≤ x ≤ 1/2; 0 ≤ y ≤ 1/2; x ≤ y`, and
/// [`conditions`](Self::conditions) gives its parts. Given by [`Setting::asymmetric_unit`].
///
/// # Printed source
///
/// ITA 2016 Chapter 2.2 (pp. 176–192) for the plane groups, ITC Vol. E (2010) Part 2 (pp. 32–38)
/// for the frieze groups, D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D for the line
/// groups.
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
    /// The inequalities that bound the unit, two for a condition such as 0 ≤ x ≤ 1/2: −x ≤ 0 and
    /// 2x ≤ 1.
    ///
    /// They are those printed for the group, also where one touches no side, such as x ≤ 2/3 of
    /// `p3`. [`conditions`](Self::conditions) joins them as print does.
    #[must_use]
    pub fn inequalities(&self) -> &[Inequality<N>] {
        &self.inequalities
    }

    /// The corners of the unit, in the plane counter-clockwise (from a towards b), on the line its
    /// end points.
    ///
    /// In the plane they begin with the lowest corner, the smallest y and then the smallest x; in a
    /// half-strip with the corner where the boundary comes in from infinity. A strip has no
    /// corners: given is the point with y = 0 on each of its two lines, 0,0 and 1,0 for 0 ≤ x ≤ 1.
    // The vertices of a region that holds whole lines are those of its section with the coordinates
    // of the free columns of its inequalities 0; vertices that share no edge, and those of every
    // other dimension than the plane, are ordered by the last coordinate, then by the one before it
    // (`docs/process/conventions.md`, "Asymmetric units").
    #[must_use]
    pub fn vertices(&self) -> &[Vector<Rational, N>] {
        &self.vertices
    }

    /// The sides of the unit, in the order of their inequalities: in the plane its edges, those
    /// that run to infinity included, on the line its end points.
    #[must_use]
    pub fn facets(&self) -> &[Facet] {
        &self.facets
    }

    /// The directions in which the unit extends to infinity, each the shortest integer vector along
    /// it; empty for a bounded unit.
    ///
    /// A half-strip of a frieze group has one, 0,1; a strip has both senses, 0,−1 and 0,1.
    // The edges of the cone of the unbounded directions, ordered by the last coordinate, then by
    // the one before it.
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
                Rational::try_from(rhs[i]).expect(DATA)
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
                        .map(|x| Rational::try_from(x).expect(DATA)),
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
    let integer = |n: i64| Rational::try_from(n).expect(DATA);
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
    /// The asymmetric unit of a group with translations: a region that holds a point of every
    /// orbit, and two points of one orbit only on its boundary.
    ///
    /// It is given by inequalities in the coordinates of the conventional cell, and by its
    /// vertices, edges and unbounded directions: that of `p2mm` as a plane group is a rectangle,
    /// 0 ≤ x ≤ 1/2, 0 ≤ y ≤ 1/2, as a frieze group the half-strip 0 ≤ x ≤ 1/2, 0 ≤ y.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_groups::PlaneGroup;
    /// use symcrys::Vector;
    ///
    /// let unit = PlaneGroup::P4mm.standard_setting().asymmetric_unit();
    /// assert_eq!(unit.vertices().len(), 3); // 0,0; 1/2,1/2; 0,1/2
    /// assert_eq!(unit.inequalities()[4].coefficients, [1, -1]); // x ≤ y
    /// assert_eq!(unit.edges(), [4, 3, 0]);
    ///
    /// let unit = FriezeGroup::P2mm.standard_setting().asymmetric_unit();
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

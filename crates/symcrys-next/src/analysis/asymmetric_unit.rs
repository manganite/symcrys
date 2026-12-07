//! The asymmetric unit of a plane group: ITA's inequalities and the convex polygon they bound (ITA
//! 2016 § 2.1.3.8, pp. 159–160); of a frieze group: the inequalities of ITC Vol. E, which bound an
//! unbounded region (§ 1.2.8.1, p. 15). Exact, in the basis of the conventional cell.
//!
//! The inequalities are convention data of the catalogue; the polygon of a plane group is computed
//! from them: its vertices are the points where two of the lines a·x = c meet and every inequality
//! holds, and each edge lies on the first inequality, in ITA's order, that holds both of its ends
//! with equality.

use crate::catalogue::{Cache, FriezeGroup, PlaneGroup, Setting};
use crate::math::{Rational, Vector};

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

/// The asymmetric unit of a group as ITA gives it: its inequalities, and the convex region they
/// bound, given by its vertices and, in the plane, its edges.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct AsymmetricUnit<const N: usize> {
    inequalities: Box<[Inequality<N>]>,
    vertices: Box<[Vector<Rational, N>]>,
    edges: Box<[usize]>,
}

impl<const N: usize> AsymmetricUnit<N> {
    /// ITA's inequalities, all of them in ITA's order, also those that hold no edge (`x ≤ 2/3` of
    /// `p3`): a double inequality gives one per bound (0 ≤ x ≤ 1/2: −x ≤ 0, then 2x ≤ 1), a bound
    /// by a `min` one per argument.
    #[must_use]
    pub fn inequalities(&self) -> &[Inequality<N>] {
        &self.inequalities
    }

    /// The vertices, exactly, in the basis of the conventional cell; in the plane counter-clockwise
    /// (from a towards b), from the vertex with the smallest y and, of those, the smallest x.
    #[must_use]
    pub fn vertices(&self) -> &[Vector<Rational, N>] {
        &self.vertices
    }
}

impl AsymmetricUnit<2> {
    /// Per edge, from vertex i to vertex i + 1 (from the last to the first), the index into
    /// [`inequalities`](Self::inequalities) of the first inequality that holds both of its ends
    /// with equality.
    #[must_use]
    pub fn edges(&self) -> &[usize] {
        &self.edges
    }

    /// The asymmetric unit of the inequalities `[a, b, c]`, a·x + b·y ≤ c.
    ///
    /// # Panics
    ///
    /// Where the inequalities bound no polygon (a bounded region with three vertices or more), or
    /// their coefficients are not small: a fault of the crate's data.
    fn new(bounds: &[[i64; 3]]) -> Self {
        let inequalities: Box<[Inequality<2>]> = bounds
            .iter()
            .map(|&[a, b, c]| Inequality {
                coefficients: [a, b],
                bound: c,
            })
            .collect();
        let mut vertices: Vec<Vector<Rational, 2>> = Vec::new();
        for (i, p) in inequalities.iter().enumerate() {
            for q in &inequalities[i + 1..] {
                if let Some(v) = meet(p, q)
                    && !vertices.contains(&v)
                    && inequalities.iter().all(|e| excess(e, &v).signum() <= 0)
                {
                    vertices.push(v);
                }
            }
        }
        // An unbounded region with three vertices or more is refused below: the segment between
        // the two ends of its chain of edges is an edge of the polygon of its vertices and lies on
        // no line of an inequality, since a convex region whose boundary holds it is bounded.
        assert!(
            vertices.len() >= 3,
            "the inequalities of an asymmetric unit bound a polygon"
        );
        // In the plane a point where every inequality holds and two independent ones hold with
        // equality is a vertex, so that no three of the points lie on a line and the order by the
        // turn about the lowest is total.
        let lowest = (0..vertices.len())
            .min_by_key(|&i| (vertices[i][1], vertices[i][0]))
            .expect("a polygon has vertices");
        vertices.swap(0, lowest);
        let o = vertices[0];
        vertices[1..].sort_by(|p, q| 0.cmp(&turn(&o, p, q).signum()));
        let n = vertices.len();
        let edges = (0..n)
            .map(|i| {
                let (p, q) = (&vertices[i], &vertices[(i + 1) % n]);
                inequalities
                    .iter()
                    .position(|e| excess(e, p).is_zero() && excess(e, q).is_zero())
                    .expect("every edge of an asymmetric unit lies on one of its inequalities")
            })
            .collect();
        Self {
            inequalities,
            vertices: vertices.into(),
            edges,
        }
    }
}

/// The data of the asymmetric units have small coefficients.
const DATA: &str = "an inequality of an asymmetric unit has small integer coefficients";

/// a·p − c, exactly.
fn excess<const N: usize>(e: &Inequality<N>, p: &Vector<Rational, N>) -> Rational {
    let integer = |n: i64| Rational::integer(n).expect(DATA);
    e.coefficients
        .iter()
        .zip(p.components())
        .fold(-integer(e.bound), |sum, (&a, &x)| {
            sum.checked_add(integer(a).checked_mul(x).expect(DATA))
                .expect(DATA)
        })
}

/// The point where the lines of two inequalities meet, by Cramer's rule; none where they are
/// parallel.
fn meet(p: &Inequality<2>, q: &Inequality<2>) -> Option<Vector<Rational, 2>> {
    let ([a1, b1], c1) = (p.coefficients, p.bound);
    let ([a2, b2], c2) = (q.coefficients, q.bound);
    let det = a1 * b2 - a2 * b1;
    (det != 0).then(|| {
        let ratio = |n: i64| Rational::new(n, det).expect(DATA);
        Vector::new([ratio(c1 * b2 - c2 * b1), ratio(a1 * c2 - a2 * c1)])
    })
}

/// The cross product (p − o) × (q − o): positive where q lies counter-clockwise of p, seen from o.
fn turn(o: &Vector<Rational, 2>, p: &Vector<Rational, 2>, q: &Vector<Rational, 2>) -> Rational {
    let u = p.checked_sub(o).expect(DATA);
    let v = q.checked_sub(o).expect(DATA);
    let product = |x: Rational, y: Rational| x.checked_mul(y).expect(DATA);
    product(u[0], v[1])
        .checked_sub(product(u[1], v[0]))
        .expect(DATA)
}

static UNITS: Cache<PlaneGroup, AsymmetricUnit<2>> = Cache::new();

impl Setting<PlaneGroup> {
    /// The asymmetric unit as ITA gives it in the block "Asymmetric unit" (ITA 2016 Chapter 2.2,
    /// pp. 176–192; § 2.1.3.8, pp. 159–160): ITA's inequalities in ITA's order, and the convex
    /// polygon they bound, with its vertices counter-clockwise and, per edge, the inequality that
    /// holds it. In the basis of the conventional cell; `p3`:
    /// 0 ≤ x ≤ 2/3; 0 ≤ y ≤ 2/3; x ≤ (1 + y)/2; y ≤ min(1 − x, (1 + x)/2), with the vertices
    /// 0,0; 1/2,0; 2/3,1/3; 1/3,2/3; 0,1/2.
    ///
    /// ```
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// let unit = PlaneGroup::P4mm.default_setting().asymmetric_unit();
    /// assert_eq!(unit.vertices().len(), 3); // 0,0; 1/2,1/2; 0,1/2
    /// assert_eq!(unit.inequalities()[4].coefficients, [1, -1]); // x ≤ y
    /// assert_eq!(unit.edges(), [4, 3, 0]);
    /// ```
    #[must_use]
    pub fn asymmetric_unit(self) -> &'static AsymmetricUnit<2> {
        // A plane group has one setting.
        UNITS.get(self.key(), |key| {
            AsymmetricUnit::new(key.default_setting().asymmetric_unit_bounds())
        })
    }
}

static FRIEZE_UNITS: Cache<FriezeGroup, Box<[Inequality<2>]>> = Cache::new();

impl Setting<FriezeGroup> {
    /// The asymmetric unit as ITC Vol. E gives it in the block "Asymmetric unit" (Part 2,
    /// pp. 32–38; § 1.2.8.1, p. 15): its inequalities in their printed order. The region is
    /// unbounded, since the translations of a frieze are those of a line: Vol. E bounds x between 0
    /// and an upper limit and y, where at all, from below by 0, so the asymmetric unit is the
    /// inequalities themselves, a strip or a half-strip without a polygon. `p2mm`:
    /// 0 ≤ x ≤ 1/2; 0 ≤ y.
    ///
    /// ```
    /// use symcrys_next::frieze_groups::FriezeGroup;
    ///
    /// let unit = FriezeGroup::P2mm.default_setting().asymmetric_unit();
    /// assert_eq!(unit.len(), 3);
    /// assert_eq!((unit[1].coefficients, unit[1].bound), ([2, 0], 1)); // 2x ≤ 1
    /// assert_eq!((unit[2].coefficients, unit[2].bound), ([0, -1], 0)); // 0 ≤ y
    /// ```
    #[must_use]
    pub fn asymmetric_unit(self) -> &'static [Inequality<2>] {
        FRIEZE_UNITS.get(self.key(), |key| {
            key.default_setting()
                .asymmetric_unit_bounds()
                .iter()
                .map(|&[a, b, c]| Inequality {
                    coefficients: [a, b],
                    bound: c,
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests;

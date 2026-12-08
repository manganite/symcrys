//! The order of the boundary of an asymmetric unit in the plane: its vertices counter-clockwise,
//! decided by the orientation of the plane (the sign of a 2 × 2 determinant), and its edges between
//! consecutive vertices. Of the plane only: a boundary in space is no sequence.

use super::{AsymmetricUnit, DATA, dot, excess};
use crate::math::{Rational, Vector};

impl AsymmetricUnit<2> {
    /// The unit with its vertices in the order of the boundary, counter-clockwise (from a towards
    /// b), the indices of its facets following them: a bounded unit from its lowest vertex, the
    /// first of the generic order; an unbounded one from the vertex where the boundary comes in
    /// from infinity along a ray, the inside on its left. A unit whose vertices share no facet
    /// (a strip) keeps the generic order.
    ///
    /// # Panics
    ///
    /// Where the boundary through the vertices is no chain: a fault of the crate's data.
    pub(crate) fn in_boundary_order(mut self) -> Self {
        let n = self.vertices.len();
        let neighbours: Vec<Vec<usize>> = (0..n)
            .map(|i| {
                self.facets
                    .iter()
                    .filter(|f| f.vertices.len() == 2 && f.vertices.contains(&i))
                    .map(|f| f.vertices[usize::from(f.vertices[0] == i)])
                    .collect()
            })
            .collect();
        if neighbours.iter().all(Vec::is_empty) {
            return self;
        }
        let v = &self.vertices;
        let (start, next) = if self.directions.is_empty() {
            // The lowest vertex, then the neighbour after which the other lies counter-clockwise.
            let [p, q] = neighbours[0][..] else {
                panic!("a vertex of a bounded unit in the plane has two neighbours");
            };
            let first = if turn(&v[0], &v[p], &v[q]) > Rational::ZERO {
                p
            } else {
                q
            };
            (0, first)
        } else {
            // An end of the chain, where coming in along its ray against the direction d, the
            // walk to its neighbour w turns left: d × (w − v) < 0.
            let ends = (0..n).filter(|&i| neighbours[i].len() == 1);
            ends.into_iter()
                .find(|&i| {
                    let w = neighbours[i][0];
                    self.ray_at(i).is_some_and(|d| {
                        let d = d.map(|x| Rational::integer(x).expect(DATA));
                        let step = v[w].checked_sub(&v[i]).expect(DATA);
                        turn(&Vector::zero(), &Vector::new(d), &step) < Rational::ZERO
                    })
                })
                .map(|i| (i, neighbours[i][0]))
                .expect("an unbounded unit in the plane has an end where its boundary comes in")
        };
        let mut order = vec![start, next];
        while let Some(&after) = neighbours[*order.last().expect("a walk")]
            .iter()
            .find(|&&w| !order.contains(&w))
        {
            order.push(after);
        }
        assert_eq!(
            order.len(),
            n,
            "the boundary of a unit in the plane is one chain"
        );
        let position = |i: usize| order.iter().position(|&o| o == i).expect("every vertex");
        self.vertices = order.iter().map(|&i| self.vertices[i]).collect();
        for facet in &mut self.facets {
            let mut indices: Vec<usize> = facet.vertices.iter().map(|&i| position(i)).collect();
            indices.sort_unstable();
            facet.vertices = indices.into();
        }
        self
    }

    /// The direction of the ray from vertex `i`: a direction along a facet that holds `i` and no
    /// other vertex.
    fn ray_at(&self, i: usize) -> Option<[i64; 2]> {
        self.facets
            .iter()
            .filter(|f| *f.vertices == [i])
            .find_map(|f| {
                let e = &self.inequalities[f.inequality];
                self.directions
                    .iter()
                    .find(|d| dot(&e.coefficients, d.components()) == 0)
                    .map(|d| *d.components())
            })
    }

    /// Per edge between consecutive vertices, from vertex i to vertex i + 1 (for a bounded unit
    /// also from the last to the first), the index into [`inequalities`](Self::inequalities) of the
    /// first inequality that holds both of its ends with equality; empty for a strip, whose
    /// vertices share no edge.
    #[must_use]
    pub fn edges(&self) -> Vec<usize> {
        let n = self.vertices.len();
        let pairs = if self.directions.is_empty() { n } else { n - 1 };
        (0..pairs)
            .filter_map(|i| {
                let (p, q) = (&self.vertices[i], &self.vertices[(i + 1) % n]);
                self.inequalities
                    .iter()
                    .position(|e| excess(e, p) == Rational::ZERO && excess(e, q) == Rational::ZERO)
            })
            .collect()
    }
}

/// The cross product (p − o) × (q − o): positive where q lies counter-clockwise of p, seen from o.
pub(super) fn turn(
    o: &Vector<Rational, 2>,
    p: &Vector<Rational, 2>,
    q: &Vector<Rational, 2>,
) -> Rational {
    let u = p.checked_sub(o).expect(DATA);
    let v = q.checked_sub(o).expect(DATA);
    let product = |x: Rational, y: Rational| x.checked_mul(y).expect(DATA);
    product(u[0], v[1])
        .checked_sub(product(u[1], v[0]))
        .expect(DATA)
}

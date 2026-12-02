use super::{AsymmetricUnit, Inequality, excess, turn};
use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::math::{Rational, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn point(x: Rational, y: Rational) -> Vector<Rational, 2> {
    Vector::new([x, y])
}

/// Twice the area of a polygon given counter-clockwise, by the shoelace formula, exactly.
fn twice_area(vertices: &[Vector<Rational, 2>]) -> Rational {
    let origin = point(r(0, 1), r(0, 1));
    (0..vertices.len()).fold(r(0, 1), |sum, i| {
        let (p, q) = (&vertices[i], &vertices[(i + 1) % vertices.len()]);
        sum.checked_add(turn(&origin, p, q)).unwrap()
    })
}

#[test]
fn the_vertices_are_counter_clockwise_from_the_lowest_and_shared_corners_count_once() {
    // A triangle with a corner on three lines and a bound that holds no edge, in no order:
    // y ≤ 1 − x, x ≤ 2y, −y ≤ 0, y ≤ 2x, −x ≤ 0, 3x ≤ 2.
    let unit = AsymmetricUnit::new(&[
        [1, 1, 1],
        [1, -2, 0],
        [0, -1, 0],
        [-2, 1, 0],
        [-1, 0, 0],
        [3, 0, 2],
    ]);
    assert_eq!(
        unit.vertices(),
        [
            point(r(0, 1), r(0, 1)),
            point(r(2, 3), r(1, 3)),
            point(r(1, 3), r(2, 3)),
        ]
    );
    // Of the three lines through 0,0 the edge to 2/3,1/3 lies on x ≤ 2y, the one back on y ≤ 2x.
    assert_eq!(unit.edges(), [1, 0, 3]);
    assert_eq!(
        unit.inequalities()[5],
        Inequality {
            coefficients: [3, 0],
            bound: 2
        }
    );
}

#[test]
fn of_two_lowest_vertices_the_left_one_comes_first() {
    let unit = AsymmetricUnit::new(&[[0, 1, 1], [1, 0, 1], [0, -1, 0], [-1, 0, 0]]);
    assert_eq!(unit.vertices()[0], point(r(0, 1), r(0, 1)));
    assert_eq!(unit.vertices()[1], point(r(1, 1), r(0, 1)));
    assert_eq!(unit.edges(), [2, 1, 0, 3]);
}

#[test]
fn an_edge_on_two_inequalities_lies_on_the_first() {
    // y ≤ 1 holds the top edge twice, first at index 0.
    let unit = AsymmetricUnit::new(&[[0, 1, 1], [1, 0, 1], [0, -1, 0], [-1, 0, 0], [0, 1, 1]]);
    assert_eq!(unit.vertices().len(), 4);
    assert_eq!(unit.edges(), [2, 1, 0, 3]);
}

#[test]
#[should_panic(expected = "the inequalities of an asymmetric unit bound a polygon")]
fn inequalities_that_bound_no_polygon_are_a_fault_of_the_data() {
    let _ = AsymmetricUnit::new(&[[-1, 0, 0], [1, 0, 1], [0, -1, 0]]);
}

#[test]
fn every_asymmetric_unit_is_a_convex_polygon_on_its_inequalities() {
    for group in PlaneGroup::ALL {
        let unit = group.default_setting().asymmetric_unit();
        let v = unit.vertices();
        let n = v.len();
        assert!(n >= 3, "{group:?}");
        for (i, p) in v.iter().enumerate() {
            assert!(
                unit.inequalities()
                    .iter()
                    .all(|e| excess(e, p).signum() <= 0),
                "{group:?}: vertex {i} outside"
            );
            // A strict left turn at every vertex: convex and counter-clockwise.
            let (q, s) = (&v[(i + 1) % n], &v[(i + 2) % n]);
            assert_eq!(
                turn(p, q, s).signum(),
                1,
                "{group:?}: turn after vertex {i}"
            );
            let e = &unit.inequalities()[unit.edges()[i]];
            assert!(
                excess(e, p).is_zero() && excess(e, q).is_zero(),
                "{group:?}: edge {i}"
            );
        }
        assert!(
            v.iter().all(|p| (p[1], p[0]) >= (v[0][1], v[0][0])),
            "{group:?}: the first vertex is the lowest"
        );
    }
}

#[test]
fn every_asymmetric_unit_times_the_operations_of_its_cell_fills_the_cell() {
    // An asymmetric unit is a region that, with its images under the operations of one cell,
    // fills the cell: its area is 1 over their number (p3: 1/3, c2mm with the centring: 1/8).
    for group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let count = i64::try_from(setting.operations().len()).unwrap();
        let area = twice_area(setting.asymmetric_unit().vertices())
            .checked_mul(r(count, 2))
            .unwrap();
        assert_eq!(area, r(1, 1), "{group:?}");
    }
}

#[test]
fn every_inequality_of_the_data_has_integers_without_a_common_factor() {
    for group in PlaneGroup::ALL {
        for e in group.default_setting().asymmetric_unit().inequalities() {
            let [a, b] = e.coefficients;
            let g = [b, e.bound]
                .iter()
                .fold(a.unsigned_abs(), |g, &x| gcd(g, x.unsigned_abs()));
            assert_eq!(g, 1, "{group:?}: {e:?}");
        }
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

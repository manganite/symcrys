use super::{AsymmetricUnit, Inequality, excess, turn};
use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::math::integer::gcd_u128;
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
    // A triangle with a corner on four lines and a bound that holds no edge, in no order:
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
    // Of the four lines through 0,0 the edge to 2/3,1/3 lies on x ≤ 2y, the one back on y ≤ 2x.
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
#[should_panic(expected = "every edge of an asymmetric unit lies on one of its inequalities")]
fn an_unbounded_region_with_three_vertices_is_a_fault_of_the_data() {
    // 0 ≤ x ≤ 2, y ≥ 0, x + y ≥ 1: the vertices 1,0; 2,0; 0,1, open upwards.
    let _ = AsymmetricUnit::new(&[[-1, 0, 0], [0, -1, 0], [1, 0, 2], [-1, -1, -1]]);
}

#[test]
#[should_panic(expected = "every edge of an asymmetric unit lies on one of its inequalities")]
fn an_unbounded_region_open_downwards_is_a_fault_of_the_data() {
    // y ≤ 1, y ≤ x + 1, y ≤ 2x + 2, y ≤ 2 − x: the vertices −1,0; 0,1; 1,1, open downwards, so
    // that the segment between the ends of the chain is the edge from the first to the second.
    let _ = AsymmetricUnit::new(&[[-2, 1, 2], [-1, 1, 1], [0, 1, 1], [1, 1, 2]]);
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
fn every_asymmetric_unit_has_the_area_of_the_cell_over_the_number_of_operations() {
    // An asymmetric unit with its images under the operations of one cell fills the cell once, so
    // that its area is 1 over their number (p3: 1/3, c2mm with the centring: 1/8).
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
                .fold(u128::from(a.unsigned_abs()), |g, &x| {
                    gcd_u128(g, u128::from(x.unsigned_abs()))
                });
            assert_eq!(g, 1, "{group:?}: {e:?}");
        }
    }
}

/// Whether two convex polygons, each given by its vertices in order, have no inner point in
/// common: some line through an edge of one of them has the other on or beyond it (the theorem of
/// the separating axis for convex polygons). Exact.
fn without_common_inside(p: &[Vector<Rational, 2>], q: &[Vector<Rational, 2>]) -> bool {
    let separates = |a: &[Vector<Rational, 2>], b: &[Vector<Rational, 2>]| {
        (0..a.len()).any(|i| {
            let (s, t) = (&a[i], &a[(i + 1) % a.len()]);
            // The side of the edge line on which a lies, from a vertex of a off that line.
            let own = a
                .iter()
                .map(|x| turn(s, t, x).signum())
                .find(|&side| side != 0)
                .unwrap();
            b.iter().all(|x| turn(s, t, x).signum() * own <= 0)
        })
    };
    separates(p, q) || separates(q, p)
}

#[test]
fn the_images_of_an_asymmetric_unit_under_the_other_operations_do_not_overlap_it() {
    // Every operation of the cell with every lattice translation, except the identity without
    // one, maps the unit onto a polygon that has no inner point in common with it: with the area
    // of the cell over the number of operations, the unit is a fundamental region. The images of
    // a unit in [0, 1]² lie in [−2, 3)², so translations in [−3, 3]² reach every image that can
    // meet it.
    for group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let unit = setting.asymmetric_unit().vertices();
        assert_eq!(setting.operations()[0], crate::op::AffineOp::identity());
        for (k, op) in setting.operations().iter().enumerate() {
            let image: Vec<Vector<Rational, 2>> =
                unit.iter().map(|v| op.point(v).unwrap()).collect();
            for i in -3..=3 {
                for j in -3..=3 {
                    if k == 0 && i == 0 && j == 0 {
                        continue;
                    }
                    let shift = point(r(i, 1), r(j, 1));
                    let shifted: Vec<Vector<Rational, 2>> = image
                        .iter()
                        .map(|v| v.checked_add(&shift).unwrap())
                        .collect();
                    assert!(
                        without_common_inside(unit, &shifted),
                        "{group:?}: operation {k} + ({i}, {j}) overlaps the unit"
                    );
                }
            }
        }
    }
}

#[test]
fn polygons_that_overlap_have_a_common_inside_and_those_that_touch_have_none() {
    let square = |x: i64, y: i64| {
        [(0, 0), (2, 0), (2, 2), (0, 2)].map(|(a, b)| point(r(x + a, 1), r(y + b, 1)))
    };
    assert!(!without_common_inside(&square(0, 0), &square(1, 1)));
    assert!(without_common_inside(&square(0, 0), &square(2, 0)));
    assert!(without_common_inside(&square(0, 0), &square(2, 2)));
    // A triangle with its corner inside the square, its edges crossing none of the square's lines
    // as a separating line.
    let triangle = [
        point(r(1, 1), r(1, 1)),
        point(r(5, 1), r(-1, 1)),
        point(r(5, 1), r(3, 1)),
    ];
    assert!(!without_common_inside(&square(0, 0), &triangle));
}

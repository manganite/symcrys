use super::boundary::turn;
use super::{AsymmetricUnit, Facet, Inequality, excess, subsets};
use crate::catalogue::{CatalogueKey, FriezeGroup, LineGroup, PlaneGroup};
use crate::math::integer::{gcd_u128, lcm_i64};
use crate::math::{Rational, Vector};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn point(x: Rational, y: Rational) -> Vector<Rational, 2> {
    Vector::new([x, y])
}

/// The inequalities `[a, b, c]`, a·x + b·y ≤ c.
fn plane(rows: &[[i64; 3]]) -> Box<[Inequality<2>]> {
    rows.iter()
        .map(|&[a, b, c]| Inequality {
            coefficients: [a, b],
            bound: c,
        })
        .collect()
}

/// The unit of the plane in the order of its boundary.
fn oriented(rows: &[[i64; 3]]) -> AsymmetricUnit<2> {
    AsymmetricUnit::new(plane(rows)).in_boundary_order()
}

fn facet(inequality: usize, vertices: &[usize]) -> Facet {
    Facet {
        inequality,
        vertices: vertices.into(),
    }
}

// --- reading printed inequalities ----------------------------------------------------------------

/// A linear form in the coordinates: its coefficients and its constant.
type Form<const N: usize> = ([Rational; N], Rational);

/// A reader of the linear expressions of a printed asymmetric unit (`0`, `-1/8`, `2x`, `1 - x`,
/// `(1 + x)/2`, `x/2`), with the index of each coordinate letter.
struct Reader<'a, const N: usize> {
    text: Vec<char>,
    at: usize,
    coordinate: &'a dyn Fn(char) -> Option<usize>,
}

impl<const N: usize> Reader<'_, N> {
    fn peek(&mut self) -> Option<char> {
        while self.text.get(self.at) == Some(&' ') {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    fn number(&mut self) -> Option<i64> {
        self.peek()?;
        let start = self.at;
        while self.text.get(self.at).is_some_and(char::is_ascii_digit) {
            self.at += 1;
        }
        (self.at > start).then(|| {
            self.text[start..self.at]
                .iter()
                .collect::<String>()
                .parse()
                .unwrap()
        })
    }

    fn scaled(form: Form<N>, k: Rational) -> Form<N> {
        (
            form.0.map(|a| a.checked_mul(k).unwrap()),
            form.1.checked_mul(k).unwrap(),
        )
    }

    fn added(a: Form<N>, b: Form<N>) -> Form<N> {
        (
            std::array::from_fn(|i| a.0[i].checked_add(b.0[i]).unwrap()),
            a.1.checked_add(b.1).unwrap(),
        )
    }

    fn term(&mut self) -> Form<N> {
        let mut form = if self.peek() == Some('(') {
            self.at += 1;
            let inner = self.sum();
            assert_eq!(self.peek(), Some(')'));
            self.at += 1;
            inner
        } else {
            let k = self.number();
            match self.peek().and_then(|c| (self.coordinate)(c)) {
                Some(i) => {
                    self.at += 1;
                    let mut a = [Rational::ZERO; N];
                    a[i] = r(k.unwrap_or(1), 1);
                    (a, Rational::ZERO)
                }
                None => ([Rational::ZERO; N], r(k.expect("a number"), 1)),
            }
        };
        if self.peek() == Some('/') {
            self.at += 1;
            let d = self.number().expect("a denominator");
            form = Self::scaled(form, r(1, d));
        }
        form
    }

    fn sum(&mut self) -> Form<N> {
        let mut sign = 1;
        if self.peek() == Some('-') {
            self.at += 1;
            sign = -1;
        }
        let mut form = Self::scaled(self.term(), r(sign, 1));
        while let Some(c @ ('+' | '-')) = self.peek() {
            self.at += 1;
            let t = self.term();
            form = Self::added(form, Self::scaled(t, r(if c == '-' { -1 } else { 1 }, 1)));
        }
        form
    }
}

/// The forms of one side of a printed inequality: one per argument of a `min` or `max`.
fn forms<const N: usize>(side: &str, coordinate: &dyn Fn(char) -> Option<usize>) -> Vec<Form<N>> {
    let side = side.trim();
    let arguments: Vec<&str> = match side
        .strip_prefix("min(")
        .or_else(|| side.strip_prefix("max("))
    {
        Some(inner) => inner.strip_suffix(')').unwrap().split(',').collect(),
        None => vec![side],
    };
    arguments
        .into_iter()
        .map(|text| {
            let mut reader = Reader::<N> {
                text: text.chars().collect(),
                at: 0,
                coordinate,
            };
            let form = reader.sum();
            assert_eq!(reader.peek(), None, "read all of {text:?}");
            form
        })
        .collect()
}

/// The inequalities of a printed asymmetric unit (`0 <= x <= 1/2; y <= min(1 - x, 2x)`), in
/// print's order: one per bound of a double inequality, one per argument of a `min` or `max`, each
/// scaled to coprime integers.
fn printed<const N: usize>(
    text: &str,
    coordinate: &dyn Fn(char) -> Option<usize>,
) -> Box<[Inequality<N>]> {
    let mut out = Vec::new();
    for part in text.split("; ") {
        let sides: Vec<&str> = part.split("<=").collect();
        for pair in sides.windows(2) {
            for left in forms::<N>(pair[0], coordinate) {
                for right in forms::<N>(pair[1], coordinate) {
                    let a: [Rational; N] =
                        std::array::from_fn(|i| left.0[i].checked_sub(right.0[i]).unwrap());
                    let c = right.1.checked_sub(left.1).unwrap();
                    let scale = a
                        .iter()
                        .chain([&c])
                        .fold(1, |l, x| lcm_i64(l, x.denom()).unwrap());
                    let integer = |x: Rational| x.checked_mul(r(scale, 1)).unwrap().numer();
                    let (a, c) = (a.map(integer), integer(c));
                    let g = a
                        .iter()
                        .chain([&c])
                        .fold(0, |g, &x| gcd_u128(g, u128::from(x.unsigned_abs())));
                    let g = i64::try_from(g).unwrap();
                    out.push(Inequality {
                        coefficients: a.map(|x| x / g),
                        bound: c / g,
                    });
                }
            }
        }
    }
    out.into()
}

#[test]
fn printed_inequalities_are_read_one_per_bound_and_argument() {
    let xy = |c: char| "xy".find(c);
    let read = printed::<2>("0 <= x <= 2/3; x <= (1 + y)/2; y <= min(1 - x, x/2)", &xy);
    assert_eq!(
        read,
        plane(&[[-1, 0, 0], [3, 0, 2], [2, -1, 1], [1, 1, 1], [-1, 2, 0]])
    );
    let xyz = |c: char| "xyz".find(c);
    let read = printed::<3>("-1/8 <= x; max(x, -y) <= z", &xyz);
    assert_eq!(
        read.iter()
            .map(|e| (e.coefficients, e.bound))
            .collect::<Vec<_>>(),
        [([-8, 0, 0], 1), ([1, 0, -1], 0), ([0, -1, -1], 0)]
    );
}

// --- the generic region --------------------------------------------------------------------------

#[test]
fn the_subsets_of_indices_are_every_choice_once_in_lexicographic_order() {
    assert_eq!(
        subsets(4, 2),
        [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]]
    );
    assert_eq!(subsets(3, 0), [Vec::<usize>::new()]);
    assert_eq!(subsets(2, 3), [] as [std::vec::Vec<usize>; 0]);
}

#[test]
fn a_unit_of_the_line_is_its_interval_and_the_length_is_one_over_the_operations() {
    // Litvin, Magnetic Space Groups (2007), Table 3-1D: p1 "0 <= z <= 1" (z the coordinate of the
    // line), pm "0 <= x <= 1/2": the vertices are the ends, each a facet, and the length is 1
    // over the number of operations of the group.
    let printed_groups = crate::tests::line_groups();
    let printed_units: Vec<&str> = printed_groups
        .iter()
        .map(|g| {
            g.field("Asymmetric unit")
                .unwrap()
                .trim_end_matches(" (printed with z)")
        })
        .collect();
    let line = |c: char| (c == 'x' || c == 'z').then_some(0);
    for (group, text) in [LineGroup::P1, LineGroup::Pm]
        .into_iter()
        .zip(printed_units)
    {
        let setting = group.standard_setting();
        let unit = setting.asymmetric_unit();
        assert_eq!(
            unit.inequalities(),
            &*printed::<1>(text, &line),
            "{group:?}"
        );
        let length = unit.vertices()[1][0]
            .checked_sub(unit.vertices()[0][0])
            .unwrap();
        let count = i64::try_from(setting.operations().len()).unwrap();
        assert_eq!(
            unit.vertices()[0],
            Vector::new([Rational::ZERO]),
            "{group:?}"
        );
        assert_eq!(length, r(1, count), "{group:?}");
        assert_eq!(unit.facets(), [facet(0, &[0]), facet(1, &[1])], "{group:?}");
        assert!(unit.directions().is_empty(), "{group:?}");
    }
}

#[test]
fn the_vertices_are_counter_clockwise_from_the_lowest_and_shared_corners_count_once() {
    // A triangle with a corner on four lines and a bound that holds no edge, in no order:
    // y ≤ 1 − x, x ≤ 2y, −y ≤ 0, y ≤ 2x, −x ≤ 0, 3x ≤ 2.
    let unit = oriented(&[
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
        unit.facets(),
        [facet(0, &[1, 2]), facet(1, &[0, 1]), facet(3, &[0, 2])]
    );
    assert_eq!(unit.directions(), []);
}

#[test]
fn of_two_lowest_vertices_the_left_one_comes_first() {
    let unit = oriented(&[[0, 1, 1], [1, 0, 1], [0, -1, 0], [-1, 0, 0]]);
    assert_eq!(unit.vertices()[0], point(r(0, 1), r(0, 1)));
    assert_eq!(unit.vertices()[1], point(r(1, 1), r(0, 1)));
    assert_eq!(unit.edges(), [2, 1, 0, 3]);
}

#[test]
fn an_edge_on_two_inequalities_lies_on_the_first() {
    // y ≤ 1 holds the top edge twice, first at index 0; the facet is named once, by it.
    let unit = oriented(&[[0, 1, 1], [1, 0, 1], [0, -1, 0], [-1, 0, 0], [0, 1, 1]]);
    assert_eq!(unit.vertices().len(), 4);
    assert_eq!(unit.edges(), [2, 1, 0, 3]);
    assert_eq!(unit.facets().len(), 4);
}

#[test]
#[should_panic(expected = "the inequalities of an asymmetric unit bound a region")]
fn inequalities_that_bound_no_region_are_a_fault_of_the_data() {
    let _ = oriented(&[[-1, 0, 0], [1, 0, -1]]);
}

#[test]
fn an_unbounded_unit_runs_from_where_its_boundary_comes_in_with_the_inside_on_its_left() {
    // 0 ≤ x ≤ 2, 0 ≤ y, 1 ≤ x + y: open upwards. The boundary comes down x = 0 to 0,1, runs to
    // 1,0 and 2,0 and leaves up x = 2.
    let unit = oriented(&[[-1, 0, 0], [0, -1, 0], [1, 0, 2], [-1, -1, -1]]);
    assert_eq!(
        unit.vertices(),
        [
            point(r(0, 1), r(1, 1)),
            point(r(1, 1), r(0, 1)),
            point(r(2, 1), r(0, 1)),
        ]
    );
    assert_eq!(unit.edges(), [3, 1]);
    assert_eq!(unit.directions(), [Vector::new([0, 1])]);
    assert_eq!(
        unit.facets(),
        [
            facet(0, &[0]),
            facet(1, &[1, 2]),
            facet(2, &[2]),
            facet(3, &[0, 1]),
        ]
    );
    // y ≤ 2x + 2, y ≤ x + 1, y ≤ 1, y ≤ 2 − x: open downwards, along −1,−2 and 1,−1. The boundary
    // comes in along x + y = 2 to 1,1, runs left to 0,1 and −1,0 and leaves down y = 2x + 2.
    let unit = oriented(&[[-2, 1, 2], [-1, 1, 1], [0, 1, 1], [1, 1, 2]]);
    assert_eq!(
        unit.vertices(),
        [
            point(r(1, 1), r(1, 1)),
            point(r(0, 1), r(1, 1)),
            point(r(-1, 1), r(0, 1)),
        ]
    );
    assert_eq!(unit.edges(), [2, 1]);
    assert_eq!(
        unit.directions(),
        [Vector::new([-1, -2]), Vector::new([1, -1])]
    );
}

#[test]
fn every_frieze_unit_is_its_printed_strip_or_half_strip() {
    // ITC Vol. E (2010) Part 2, pp. 32–38: "0 <= x <= u" bounds a strip, open both ways along b;
    // "0 <= x <= u; 0 <= y" a half-strip, open upwards. Either has the vertices 0,0 and u,0 (of
    // the strip those of its section y = 0); the half-strip has the edge on 0 ≤ y between them.
    let printed_groups = crate::tests::frieze_groups();
    let units: Vec<&str> = printed_groups
        .iter()
        .map(|g| g.field("Asymmetric unit").unwrap())
        .collect();
    assert_eq!(units.len(), FriezeGroup::ALL.len());
    let xy = |c: char| "xy".find(c);
    for (&group, text) in FriezeGroup::ALL.iter().zip(units) {
        let unit = group.standard_setting().asymmetric_unit();
        let inequalities = printed::<2>(text, &xy);
        assert_eq!(unit.inequalities(), &*inequalities, "{group:?}");
        let upper = r(inequalities[1].bound, inequalities[1].coefficients[0]);
        let corners = [point(r(0, 1), r(0, 1)), point(upper, r(0, 1))];
        assert_eq!(unit.vertices(), corners, "{group:?}");
        if text.contains("0 <= y") {
            assert_eq!(unit.directions(), [Vector::new([0, 1])], "{group:?}");
            assert_eq!(unit.edges(), [2], "{group:?}");
            assert_eq!(
                unit.facets(),
                [facet(0, &[0]), facet(1, &[1]), facet(2, &[0, 1])],
                "{group:?}"
            );
        } else {
            assert_eq!(
                unit.directions(),
                [Vector::new([0, -1]), Vector::new([0, 1])],
                "{group:?}"
            );
            assert!(unit.edges().is_empty(), "{group:?}");
            assert_eq!(unit.facets(), [facet(0, &[0]), facet(1, &[1])], "{group:?}");
        }
    }
}

// --- the plane groups ----------------------------------------------------------------------------

/// Twice the area of a polygon given counter-clockwise, by the shoelace formula, exactly.
fn twice_area(vertices: &[Vector<Rational, 2>]) -> Rational {
    let origin = point(r(0, 1), r(0, 1));
    (0..vertices.len()).fold(r(0, 1), |sum, i| {
        let (p, q) = (&vertices[i], &vertices[(i + 1) % vertices.len()]);
        sum.checked_add(turn(&origin, p, q)).unwrap()
    })
}

#[test]
fn every_asymmetric_unit_is_a_convex_polygon_on_its_inequalities() {
    for group in PlaneGroup::ALL {
        let unit = group.standard_setting().asymmetric_unit();
        let v = unit.vertices();
        let n = v.len();
        assert!(n >= 3, "{group:?}");
        assert!(unit.directions().is_empty(), "{group:?}");
        assert_eq!(unit.facets().len(), n, "{group:?}: one facet per edge");
        let edges = unit.edges();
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
            let e = &unit.inequalities()[edges[i]];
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
        let setting = group.standard_setting();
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
        for e in group.standard_setting().asymmetric_unit().inequalities() {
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
        let setting = group.standard_setting();
        let unit = setting.asymmetric_unit().vertices();
        assert_eq!(setting.operations()[0], crate::op::AffineOp::identity());
        for (k, op) in setting.operations().iter().enumerate() {
            let image: Vec<Vector<Rational, 2>> =
                unit.iter().map(|v| op.point(*v).unwrap()).collect();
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

// --- space ---------------------------------------------------------------------------------------

/// A coordinate triplet as printed, `1/8,-1/8,1/4`.
fn triplet(text: &str) -> Vector<Rational, 3> {
    let parts: Vec<Rational> = text.split(',').map(|x| x.parse().unwrap()).collect();
    Vector::new([parts[0], parts[1], parts[2]])
}

#[test]
fn the_asymmetric_units_of_four_space_groups_have_the_vertices_and_facets_of_print() {
    // ITA 2006 Part 7, pp. 298, 468, 600, 716: the region of each printed asymmetric unit, from
    // its inequalities. Where print lists the vertices (P6_3/mmc, Ia-3d) they are the vertices
    // computed; for Pnma the box [0, 1/2] × [0, 1/4] × [0, 1], for P4_2/mnm the prism on the
    // triangle 0,0; 0,1/2; 1/2,1/2 between z = 0 and z = 1/2, derived from the inequalities by
    // hand. Every facet holds three vertices or more, all on its inequality, and every vertex lies
    // on three facets or more: the facets are 6, 5, 5 and 9 (Ia-3d: the four sides x, y = ±1/8,
    // the top z = 1/4 and the four slopes ±x, ±y = z).
    let xyz = |c: char| "xyz".find(c);
    let mut sections = crate::tests::space_group_sections().into_iter();
    let by_hand = [
        "0,0,0; 1/2,0,0; 0,1/4,0; 1/2,1/4,0; 0,0,1; 1/2,0,1; 0,1/4,1; 1/2,1/4,1",
        "0,0,0; 0,1/2,0; 1/2,1/2,0; 0,0,1/2; 0,1/2,1/2; 1/2,1/2,1/2",
    ];
    let facets = [6, 5, 5, 9];
    for (k, count) in facets.into_iter().enumerate() {
        let section = sections.next().unwrap();
        let heading = section.heading;
        let field = |name: &str| {
            section
                .lines
                .iter()
                .find_map(|l| l.strip_prefix(name))
                .map(|l| l.split_once("): ").unwrap().1)
        };
        let inequalities = printed::<3>(field("Asymmetric unit (p. ").unwrap(), &xyz);
        let unit = AsymmetricUnit::new(inequalities);
        // The text is the printed one as well, but for the `max` of Ia-3d, a lower bound by the
        // greatest of several values, which no unit of the catalogue has: each is a condition.
        let text = unit.to_string().replace('≤', "<=");
        let line = field("Asymmetric unit (p. ").unwrap();
        let line = line.replace("max(x, -x, y, -y) <= z", "x <= z; -x <= z; y <= z; -y <= z");
        assert_eq!(text, line, "{heading}");
        let vertices = field("Vertices (p. ").unwrap_or_else(|| by_hand[k]);
        let mut expected: Vec<Vector<Rational, 3>> = vertices.split("; ").map(triplet).collect();
        expected.sort_by(|p, q| p.components().iter().rev().cmp(q.components().iter().rev()));
        assert_eq!(unit.vertices(), expected, "{heading}");
        assert!(unit.directions().is_empty(), "{heading}");
        assert_eq!(unit.facets().len(), count, "{heading}");
        for f in unit.facets() {
            let e = &unit.inequalities()[f.inequality];
            assert!(f.vertices.len() >= 3, "{heading}: facet on {e:?}");
            assert!(
                f.vertices
                    .iter()
                    .all(|&i| excess(e, &unit.vertices()[i]).is_zero()),
                "{heading}: facet on {e:?}"
            );
        }
        for i in 0..unit.vertices().len() {
            let on = unit
                .facets()
                .iter()
                .filter(|f| f.vertices.contains(&i))
                .count();
            assert!(on >= 3, "{heading}: vertex {i} on {on} facets");
        }
    }
}

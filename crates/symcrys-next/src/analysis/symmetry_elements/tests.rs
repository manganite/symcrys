use super::LineKind;
use crate::analysis::elements::plane::{PlaneElement, elements, fixing_translation};
use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::error::Error;
use crate::group::translations::TranslationLattice;
use crate::lattice::Coordinates;
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::SYMMETRY_ELEMENTS;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn point(x: Rational, y: Rational) -> Vector<Rational, 2> {
    Vector::new([x, y])
}

#[test]
fn each_rotation_point_has_the_highest_order_of_a_rotation_about_it() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        for p in &setting.symmetry_elements().rotation_points {
            let orders: Vec<u8> = setting
                .operations()
                .iter()
                .filter(|op| {
                    *op.linear_part() != Matrix::identity()
                        && op.linear_part().det() == Ok(1)
                        && fixing_translation(op, &p.point, &TranslationLattice::full())
                            .unwrap()
                            .is_some()
                })
                .map(|op| op.describe().unwrap().linear.n)
                .collect();
            assert_eq!(orders.iter().max(), Some(&p.n), "{group:?} {p:?}");
            // The order of the site group's rotations: n − 1 rotations besides the identity.
            assert_eq!(orders.len(), usize::from(p.n) - 1, "{group:?} {p:?}");
        }
    }
}

#[test]
fn the_rotation_points_and_mirror_lines_are_those_the_wyckoff_positions_are_built_on() {
    // The elements of the Wyckoff positions, computed independently modulo ℤ², against the
    // rotation points and mirror lines given here with their centred translates.
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let own = elements(setting.operations(), &TranslationLattice::full()).unwrap();
        let mut taus = vec![Vector::zero()];
        taus.extend_from_slice(group.centring_translations());
        let found = setting.symmetry_elements();
        let mut expected: Vec<PlaneElement> = Vec::new();
        for tau in &taus {
            for p in &found.rotation_points {
                expected.push(PlaneElement::Point(
                    p.point.checked_add(tau).unwrap().fract(),
                ));
            }
            for l in found.lines.iter().filter(|l| l.kind == LineKind::Mirror) {
                let d = l.direction().0;
                let normal = [-d[1], d[0]];
                let on = l.point().checked_add(tau).unwrap();
                let c = Rational::integer(normal[0])
                    .unwrap()
                    .checked_mul(on[0])
                    .unwrap()
                    .checked_add(
                        Rational::integer(normal[1])
                            .unwrap()
                            .checked_mul(on[1])
                            .unwrap(),
                    )
                    .unwrap();
                expected.push(PlaneElement::line(&TranslationLattice::full(), normal, c).unwrap());
            }
        }
        for e in &own {
            assert!(expected.contains(e), "{group:?}: {e:?} is missing");
        }
        for e in &expected {
            assert!(own.contains(e), "{group:?}: {e:?} is no element");
        }
    }
}

#[test]
fn each_line_is_kept_by_a_reflection_with_its_glide() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        for line in &setting.symmetry_elements().lines {
            // An operation (W, w + t) whose description is this line with this glide.
            let d = line.direction();
            let kept = setting.operations().iter().any(|op| {
                (-3..=3).any(|t0| {
                    (-3..=3).any(|t1| {
                        let shift = Vector::new([r(t0, 1), r(t1, 1)]);
                        let shifted = crate::op::AffineOp::new(
                            *op.linear_part(),
                            op.translation_part().checked_add(&shift).unwrap(),
                            crate::op::NonMagnetic,
                        )
                        .unwrap();
                        let description = shifted.describe().unwrap();
                        description.line_direction() == Some(d)
                            && description.location == Some(line.location)
                            && description.glide == line.glide
                    })
                })
            });
            assert!(kept, "{group:?} {line:?}");
        }
    }
}

#[test]
fn a_box_far_from_the_origin_gives_distinct_exact_points() {
    // p2 in the cell at 10¹⁷: its nine twofold points, distinct.
    let p2 = PlaneGroup::P2.default_setting();
    let far = r(100_000_000_000_000_000, 1);
    let elements = p2
        .symmetry_elements_in(
            point(far, far),
            point(
                far.checked_add(r(1, 1)).unwrap(),
                far.checked_add(r(1, 1)).unwrap(),
            ),
        )
        .unwrap();
    assert_eq!(elements.rotation_points.len(), 9);
    for (i, a) in elements.rotation_points.iter().enumerate() {
        for b in &elements.rotation_points[i + 1..] {
            assert_ne!(a.point, b.point);
        }
    }
    // Near the end of the integers a box of one point gives its elements, which fit, although
    // values on the way to the count do not fit an i64.
    let two62 = r(1 << 62, 1);
    let p6 = PlaneGroup::P6
        .default_setting()
        .symmetry_elements_in(point(two62, two62), point(two62, two62))
        .unwrap();
    assert_eq!(p6.rotation_points.len(), 1);
    assert_eq!(p6.rotation_points[0].n, 6);
    let near = r(i64::MAX - 1, 1);
    for group in [
        PlaneGroup::P2,
        PlaneGroup::P2mm,
        PlaneGroup::Cm,
        PlaneGroup::P3,
    ] {
        let found = group
            .default_setting()
            .symmetry_elements_in(point(near, near), point(near, near))
            .unwrap();
        for p in &found.rotation_points {
            assert_eq!(p.point, point(near, near), "{group:?}");
        }
    }
    let p2mm = PlaneGroup::P2mm
        .default_setting()
        .symmetry_elements_in(point(near, near), point(near, near))
        .unwrap();
    assert_eq!((p2mm.rotation_points.len(), p2mm.lines.len()), (1, 2));
    // An element that does not fit is an overflow: the twofold point 1/2 beyond the last integer.
    let last = r(i64::MAX, 1);
    assert!(matches!(
        PlaneGroup::P2
            .default_setting()
            .symmetry_elements_in(point(near, near), point(last, last)),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn an_element_that_fits_is_given_where_its_offset_or_translation_does_not() {
    // p6mm at (3·2⁶¹, 0): the line along [12] has the offset −2x + y = −3·2⁶², beyond the
    // integers, and the point 3·2⁶¹ on y = 0, which fits.
    let x = r(3 << 61, 1);
    let at = point(x, Rational::ZERO);
    let p6mm = PlaneGroup::P6mm
        .default_setting()
        .symmetry_elements_in(at, at)
        .unwrap();
    assert_eq!(p6mm.rotation_points.len(), 1);
    assert_eq!(p6mm.rotation_points[0].n, 6);
    assert_eq!(p6mm.lines.len(), 6);
    let small = PlaneGroup::P6mm
        .default_setting()
        .symmetry_elements_in(
            point(r(6, 1), Rational::ZERO),
            point(r(6, 1), Rational::ZERO),
        )
        .unwrap();
    assert_eq!(small.lines.len(), 6);
    // c2mm at (−(2⁶³ − 1), 1/2): the twofold point (1, 1/2) translated by −2⁶³, which fits.
    let min = r(-i64::MAX, 1);
    let at = point(min, r(1, 2));
    let c2mm = PlaneGroup::C2mm
        .default_setting()
        .symmetry_elements_in(at, at)
        .unwrap();
    assert_eq!(c2mm.rotation_points.len(), 1);
    assert_eq!(c2mm.rotation_points[0].point, at);
}

#[test]
fn an_empty_range_of_one_coordinate_is_not_walked() {
    // p2 on a segment y = 1/3 of length 2·10¹⁸ meets no twofold point; the range of x is long,
    // the range of y empty, and the call returns at once.
    let p2 = PlaneGroup::P2.default_setting();
    let far = r(1_000_000_000_000_000_000, 1);
    let found = p2
        .symmetry_elements_in(point(-far, r(1, 3)), point(far, r(1, 3)))
        .unwrap();
    assert_eq!(found.rotation_points, []);
}

#[test]
fn a_box_that_meets_more_elements_than_the_bound_is_refused_and_one_at_it_is_not() {
    // pm: mirror lines x = k/2. The box [0, X] × [0, 1] meets 2X + 1 of them.
    let pm = PlaneGroup::Pm.default_setting();
    let lines = |x: Rational| pm.symmetry_elements_in(Vector::zero(), point(x, r(1, 1)));
    let at = lines(r(999_999, 2)).unwrap();
    assert_eq!(at.lines.len(), SYMMETRY_ELEMENTS);
    assert_eq!(
        lines(r(500_000, 1)),
        Err(Error::ElementsExceeded {
            count: 1_000_001,
            bound: SYMMETRY_ELEMENTS
        })
    );
    // p6mm in a box of 10¹⁸ cells: a count beyond u64, refused before anything is listed.
    let huge = r(1_000_000_000_000_000_000, 1);
    assert!(matches!(
        PlaneGroup::P6mm
            .default_setting()
            .symmetry_elements_in(point(-huge, -huge), point(huge, huge)),
        Err(Error::ElementsExceeded { count, .. }) if count > u128::from(u64::MAX)
    ));
    // The whole range of the integers: counted without an overflow on the way.
    let max = r(i64::MAX, 1);
    for group in [
        PlaneGroup::P2,
        PlaneGroup::Pm,
        PlaneGroup::C2mm,
        PlaneGroup::P6mm,
    ] {
        assert!(
            matches!(
                group
                    .default_setting()
                    .symmetry_elements_in(point(-max, -max), point(max, max)),
                Err(Error::ElementsExceeded { .. })
            ),
            "{group:?}"
        );
    }
}

#[test]
fn rotation_points_and_lines_are_counted_together_against_the_bound() {
    // p2 on the segment from 0,0 to 0,250000: 500 001 twofold points, listed. symcrys estimates
    // the rotation points of a box as (x₁ − x₀ + 2)(y₁ − y₀ + 2) per class and centring, beyond
    // 10⁶ here, and refuses it.
    let p2 = PlaneGroup::P2.default_setting();
    let found = p2
        .symmetry_elements_in(Vector::zero(), point(r(0, 1), r(250_000, 1)))
        .unwrap();
    assert_eq!(found.rotation_points.len(), 500_001);
    assert_eq!(found.lines, []);
    // p6mm on the segment from 0,0 to 83331,0: rotation points and lines together exceed 10⁶,
    // each kind alone does not; symcrys checks each against its own estimate and lists them.
    assert_eq!(
        PlaneGroup::P6mm
            .default_setting()
            .symmetry_elements_in(Vector::zero(), point(r(83_331, 1), r(0, 1))),
        Err(Error::ElementsExceeded {
            count: 1_166_641,
            bound: SYMMETRY_ELEMENTS
        })
    );
}

#[test]
fn a_box_is_two_ordered_corners_and_may_be_a_line_or_a_point() {
    let p4mm = PlaneGroup::P4mm.default_setting();
    assert!(matches!(
        p4mm.symmetry_elements_in(point(r(1, 1), r(0, 1)), point(r(0, 1), r(1, 1))),
        Err(Error::InvalidInput { .. })
    ));
    // The point 1/2,0: one twofold point, and the four mirror lines through it, by direction
    // ([01], [1-1], [10], [11]), each written from its point on y = 0 or x = 0.
    let at = point(r(1, 2), r(0, 1));
    let elements = p4mm.symmetry_elements_in(at, at).unwrap();
    assert_eq!(elements.rotation_points.len(), 1);
    assert_eq!(elements.rotation_points[0].n, 2);
    let lines: Vec<String> = elements
        .lines
        .iter()
        .map(|l| l.location.to_string())
        .collect();
    assert_eq!(lines, ["1/2,y", "x+1/2,-x", "x,0", "x+1/2,x"]);
}

#[test]
fn a_box_translated_by_a_lattice_vector_translates_its_elements() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let lower = point(r(-1, 3), r(1, 4));
        let upper = point(r(5, 4), r(3, 2));
        let shift = point(r(2, 1), r(-3, 1));
        let here = setting.symmetry_elements_in(lower, upper).unwrap();
        let there = setting
            .symmetry_elements_in(
                lower.checked_add(&shift).unwrap(),
                upper.checked_add(&shift).unwrap(),
            )
            .unwrap();
        let moved: Vec<Vector<Rational, 2>> = here
            .rotation_points
            .iter()
            .map(|p| p.point.checked_add(&shift).unwrap())
            .collect();
        let got: Vec<Vector<Rational, 2>> = there.rotation_points.iter().map(|p| p.point).collect();
        assert_eq!(moved, got, "{group:?}");
        // A line moved by the shift: the line through its point moved, written from its point on
        // y = 0, or x = 0 for a line along a.
        let moved_lines: Vec<String> = here
            .lines
            .iter()
            .map(|l| {
                let d = l.direction().0;
                let on = l.point().checked_add(&shift).unwrap();
                let c = Rational::integer(-d[1])
                    .unwrap()
                    .checked_mul(on[0])
                    .unwrap()
                    .checked_add(Rational::integer(d[0]).unwrap().checked_mul(on[1]).unwrap())
                    .unwrap();
                let p = if d[1] == 0 {
                    point(Rational::ZERO, c.checked_div(r(d[0], 1)).unwrap())
                } else {
                    point((-c).checked_div(r(d[1], 1)).unwrap(), Rational::ZERO)
                };
                format!(
                    "{:?} {} {:?} {:?}",
                    l.kind,
                    Coordinates {
                        linear: l.location.linear,
                        constant: p
                    },
                    l.normal,
                    l.glide
                )
            })
            .collect();
        let got_lines: Vec<String> = there
            .lines
            .iter()
            .map(|l| format!("{:?} {} {:?} {:?}", l.kind, l.location, l.normal, l.glide))
            .collect();
        let mut a = moved_lines;
        let mut b = got_lines;
        a.sort();
        b.sort();
        assert_eq!(a, b, "{group:?}");
    }
}

#[test]
fn each_glide_line_carries_the_glide_of_an_operation_of_the_group() {
    // Independent of the descriptions: some element (W, w) with a lattice translation t maps two
    // points x of the line to x + g, and none maps them to x (a mirror) unless the line is one.
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        for line in &setting.symmetry_elements().lines {
            let d = line.direction().0;
            let x0 = line.point();
            let x1 = x0.checked_add(&point(r(d[0], 1), r(d[1], 1))).unwrap();
            let g = line.glide.unwrap_or(Vector::zero());
            // One element and one lattice translation for both points.
            let moves = |shift: &Vector<Rational, 2>| {
                setting.operations().iter().any(|op| {
                    let [t0, t1] = [x0, x1].map(|x| {
                        let image = op.point(&x).unwrap();
                        image.checked_sub(&x.checked_add(shift).unwrap()).unwrap()
                    });
                    op.linear_part().det() == Ok(-1) && t0 == t1 && t0.fract() == Vector::zero()
                })
            };
            assert!(moves(&g), "{group:?} {line:?}");
            if line.kind == LineKind::Glide {
                assert!(!moves(&Vector::zero()), "{group:?} {line:?}: a mirror line");
            }
        }
    }
}

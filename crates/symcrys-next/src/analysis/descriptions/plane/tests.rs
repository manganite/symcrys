//! The descriptions of the operations of the plane obey the laws of their kinds: a rotation fixes
//! its centre, a reflection or glide reflection maps each point of its line onto the point shifted
//! by its glide vector, which lies along the line; the linear part is described as the plane point
//! group describes it; and an operation that is no crystallographic one, or whose location does
//! not fit, is refused.

use super::*;
use crate::analysis::Sense;
use crate::catalogue::CatalogueKey;
use crate::error::Error;
use crate::op::NonMagnetic;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn op(w: [[i64; 2]; 2], t: [Rational; 2]) -> AffineOp<2> {
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

/// The point of the coordinates at the parameters `p`.
fn point(c: &Coordinates<2>, p: [i64; 2]) -> Vector<Rational, 2> {
    let p = Vector::new(p).to_rational().unwrap();
    c.linear
        .to_rational()
        .unwrap()
        .checked_apply(&p)
        .unwrap()
        .checked_add(&c.constant)
        .unwrap()
}

#[test]
fn every_operation_of_a_plane_group_obeys_the_law_of_its_kind() {
    let zero = Vector::new([Rational::ZERO; 2]);
    let mut counted = 0;
    for &g in PlaneGroup::ALL {
        let s = g.default_setting();
        for (op, d) in s.operations().iter().zip(s.describe_operations()) {
            let w = op.linear_part();
            let t = *op.translation_part();
            assert_eq!(d.linear, describe_point(w).unwrap());
            match d.kind {
                AffineOperationKind::Identity => {
                    assert_eq!(
                        (t, d.translation, d.location, d.glide),
                        (zero, None, None, None)
                    );
                }
                AffineOperationKind::Translation => {
                    assert_eq!(d.linear.kind, OperationKind::Identity);
                    assert_eq!((d.translation, d.location, d.glide), (Some(t), None, None));
                }
                AffineOperationKind::Rotation => {
                    let location = d.location.unwrap();
                    assert!(location.linear == Matrix::zero() && d.glide.is_none());
                    let centre = location.constant;
                    assert_eq!(op.point(&centre).unwrap(), centre, "{g:?}");
                }
                AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => {
                    let location = d.location.unwrap();
                    let glide = d.glide.unwrap_or(zero);
                    assert_eq!(
                        d.kind == AffineOperationKind::GlideReflection,
                        glide != zero
                    );
                    assert_eq!(w.to_rational().unwrap().checked_apply(&glide), Ok(glide));
                    for p in [[0, 0], [1, 0], [0, 1], [-3, 2]] {
                        let x = point(&location, p);
                        assert_eq!(op.point(&x), x.checked_add(&glide), "{g:?}");
                    }
                    // The line meets y = 0, or x = 0 for a line along a, at the constant.
                    let direction = d.line_direction().unwrap();
                    let c = location.constant.components();
                    if direction.0[1] == 0 {
                        assert!(c[0].is_zero());
                    } else {
                        assert!(c[1].is_zero());
                    }
                }
                other => panic!("no operation of the plane is a {other:?}"),
            }
            counted += 1;
        }
    }
    assert_eq!(counted, 84);
}

#[test]
fn the_linear_part_of_a_plane_group_is_described_as_its_point_group_describes_it() {
    for &g in PlaneGroup::ALL {
        let point_group = g.default_setting().point_group();
        let ops = point_group.operations();
        let descriptions = point_group.describe_operations();
        for (op, d) in g
            .default_setting()
            .operations()
            .iter()
            .zip(g.default_setting().describe_operations())
        {
            let i = ops
                .iter()
                .position(|p| p.linear_part() == op.linear_part())
                .unwrap();
            assert_eq!(d.linear, descriptions[i], "{g:?}");
        }
    }
}

#[test]
fn a_rotation_is_described_where_it_lies_not_reduced_modulo_the_lattice() {
    // −y, x + 1/2: the fourfold rotation about (−1/4, 1/4).
    let d = describe_plane(&op([[0, -1], [1, 0]], [Rational::ZERO, r(1, 2)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::Rotation);
    assert_eq!(d.linear.sense, Some(Sense::Plus));
    assert_eq!(d.location.unwrap().to_string(), "-1/4,1/4");
}

#[test]
fn a_glide_vector_in_the_lattice_still_makes_a_glide_reflection() {
    // −x, y + 1: the reflection in x = 0 followed by the lattice translation b.
    let d = describe_plane(&op([[-1, 0], [0, 1]], [Rational::ZERO, r(1, 1)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(d.glide, Some(Vector::new([Rational::ZERO, r(1, 1)])));
    assert_eq!(d.location.unwrap().to_string(), "0,y");
    assert_eq!(d.line_direction(), Some(Uvw([0, 1])));
    assert_eq!(d.linear.axis, Some(Uvw([1, 0])));
}

#[test]
fn an_operation_that_is_no_crystallographic_one_is_refused() {
    // A shear has the trace of the identity or of −I, and a matrix of determinant −1 and trace 1
    // is of infinite order; with large entries their powers do not fit, and the decision needs
    // none. The last has determinant 1 and the trace 2⁶³, beyond the range.
    let big = 1_i64 << 62;
    for w in [
        [[1, 1], [0, 1]],
        [[0, 1], [1, 1]],
        [[2, 1], [1, 1]],
        [[-1, 1], [0, -1]],
        [[-1, big], [0, -1]],
        [[-1, 5_000_000_000_000_000_000], [0, -1]],
        [[big, big - 1], [big + 1, big]],
    ] {
        let m = Matrix::new(w);
        assert!(
            matches!(describe_point(&m), Err(Error::InvalidInput { .. })),
            "{w:?}"
        );
        let shear = op(w, [Rational::ZERO; 2]);
        assert!(matches!(
            describe_plane(&shear),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn a_location_that_does_not_fit_is_an_overflow() {
    // The centre of −y + w₁, x + w₂ is ((w₁ − w₂)/2, (w₁ + w₂)/2), whose denominators here exceed
    // the range.
    let big = i64::MAX;
    let t = [r(1, big), r(1, big - 1)];
    assert!(matches!(
        describe_plane(&op([[0, -1], [1, 0]], t)),
        Err(Error::Overflow { .. })
    ));
    // The glide (w + W·w)/2 of the reflection y, x in the same way.
    assert!(matches!(
        describe_plane(&op([[0, 1], [1, 0]], t)),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn the_point_groups_describe_every_setting() {
    let mut counted = 0;
    for &p in PlanePointGroup::ALL {
        for &s in p.settings() {
            let d = s.describe_operations();
            assert_eq!(d.len(), s.operations().len());
            counted += d.len();
        }
    }
    assert_eq!(counted, 56);
}

#[test]
fn a_glide_and_a_location_that_fit_are_given_where_a_sum_on_the_way_does_not() {
    // y + 2⁶², x + 2⁶²: t + W·t = (2⁶³, 2⁶³) does not fit, the glide (2⁶², 2⁶²) and the line
    // x,x do.
    let big = Rational::integer(1 << 62).unwrap();
    let d = describe_plane(&op([[0, 1], [1, 0]], [big, big])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(d.glide, Some(Vector::new([big, big])));
    assert_eq!(d.location.unwrap().to_string(), "x,x");
}

#[test]
fn the_point_of_a_line_is_given_where_a_value_on_the_way_to_it_does_not_fit() {
    let big = Rational::integer(1 << 62).unwrap();
    // x + 2⁶², −y + 1/2: (I + W)·t = (2⁶³, 0) does not fit; the glide (2⁶², 0) and the line
    // x,1/4 along a, whose point is (I − W)·t = (0, 1) over the coefficient 2 of y, do.
    let d = describe_plane(&op([[1, 0], [0, -1]], [big, r(1, 2)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(d.glide, Some(Vector::new([big, Rational::ZERO])));
    assert_eq!(d.location.unwrap().to_string(), "x,1/4");
    // y + 2⁶², x − 2⁶²: (I − W)·t = (2⁶³, −2⁶³) does not fit; the reflection in the line through
    // (2⁶², 0) along [11] does.
    let d = describe_plane(&op([[0, 1], [1, 0]], [big, -big])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::Reflection);
    let location = d.location.unwrap();
    assert_eq!(location.constant, Vector::new([big, Rational::ZERO]));
    assert_eq!(location.to_string(), "x+4611686018427387904,x");
}

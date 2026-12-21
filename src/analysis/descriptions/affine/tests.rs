//! The descriptions of the operations of one, two and three dimensions obey the laws of their
//! kinds: an operation maps each point of its location onto the point shifted by its intrinsic
//! translation, which W fixes, and the location has the dimension of the element of its kind; a
//! rotoinversion fixes its inversion point, on its axis, which its square fixes pointwise; the
//! location is written by its rule; the linear part is described as the point group describes it;
//! and an operation that is no crystallographic one, or whose location does not fit, is refused.

use super::*;
use crate::analysis::Sense;
use crate::catalogue::{CatalogueKey, CrystalClass, LinePointGroup, PlaneGroup, PlanePointGroup};
use crate::error::Error;
use crate::op::NonMagnetic;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn op(w: [[i64; 2]; 2], t: [Rational; 2]) -> AffineOp<2> {
    AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

/// The point of the coordinates at the parameters `p`.
fn point<const N: usize>(c: &Coordinates<N>, p: [i64; N]) -> Vector<Rational, N> {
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
        let s = g.standard_setting();
        for (op, d) in s.operations().iter().zip(s.describe_operations()) {
            let w = op.linear_part();
            let t = *op.translation_part();
            assert_eq!(d.linear, describe_point(w).unwrap());
            match d.kind {
                AffineOperationKind::Identity => {
                    assert_eq!(
                        (t, d.translation, d.location, d.intrinsic_translation),
                        (zero, None, None, None)
                    );
                }
                AffineOperationKind::Translation => {
                    assert_eq!(d.linear.kind, OperationKind::Identity);
                    assert_eq!(
                        (d.translation, d.location, d.intrinsic_translation),
                        (Some(t), None, None)
                    );
                }
                AffineOperationKind::Rotation => {
                    let location = d.location.unwrap();
                    assert!(location.linear == Matrix::zero() && d.intrinsic_translation.is_none());
                    let centre = location.constant;
                    assert_eq!(op.point(centre).unwrap(), centre, "{g:?}");
                }
                AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => {
                    let location = d.location.unwrap();
                    let glide = d.intrinsic_translation.unwrap_or(zero);
                    assert_eq!(
                        d.kind == AffineOperationKind::GlideReflection,
                        glide != zero
                    );
                    assert_eq!(w.to_rational().unwrap().checked_apply(&glide), Ok(glide));
                    for p in [[0, 0], [1, 0], [0, 1], [-3, 2]] {
                        let x = point(&location, p);
                        assert_eq!(op.point(x), x.checked_add(&glide), "{g:?}");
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

/// The rank of rows of rationals.
fn rank(mut rows: Vec<Vec<Rational>>) -> usize {
    let width = rows.first().map_or(0, Vec::len);
    let mut rank = 0;
    for column in 0..width {
        let Some(pivot) = (rank..rows.len()).find(|&r| !rows[r][column].is_zero()) else {
            continue;
        };
        rows.swap(rank, pivot);
        let head = rows[rank].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            if r != rank && !row[column].is_zero() {
                let f = row[column].checked_div(head[column]).unwrap();
                for (x, h) in row.iter_mut().zip(&head) {
                    *x = x.checked_sub(f.checked_mul(*h).unwrap()).unwrap();
                }
            }
        }
        rank += 1;
    }
    rank
}

/// Whether some point of `location` has the coordinates `zero` equal to zero.
fn meets_zero<const N: usize>(location: &Coordinates<N>, zero: &[usize]) -> bool {
    let rows = location.linear.rows();
    let c = location.constant.components();
    let system = |with_constant: bool| {
        zero.iter()
            .map(|&k| {
                let mut row: Vec<Rational> = rows[k]
                    .iter()
                    .map(|&x| Rational::try_from(x).unwrap())
                    .collect();
                if with_constant {
                    row.push(-c[k]);
                }
                row
            })
            .collect::<Vec<_>>()
    };
    rank(system(false)) == rank(system(true))
}

/// Checks that a location is written by its rule, and gives the dimension of its element: the
/// directions an echelon basis of primitive lattice vectors, the column of each named after its
/// first non-zero coordinate, which is positive; the constant zero from the last coordinate
/// backwards, as far as the element allows.
fn written_by_its_rule<const N: usize>(location: &Coordinates<N>) -> usize {
    let rows = location.linear.rows();
    let mut dimension = 0;
    for j in 0..N {
        let column: Vec<i64> = (0..N).map(|i| rows[i][j]).collect();
        if column.iter().all(|&x| x == 0) {
            continue;
        }
        dimension += 1;
        assert!(
            column[..j].iter().all(|&x| x == 0) && column[j] > 0,
            "{location}"
        );
        let gcd = column.iter().fold(0, |g, &x| {
            crate::math::integer::gcd_u128(g, u128::from(x.unsigned_abs()))
        });
        assert_eq!(gcd, 1, "{location}");
        // Reduced: no other direction has a component at the coordinate that names this one.
        assert!((0..N).all(|k| k == j || rows[j][k] == 0), "{location}");
    }
    // The constant: zero from the last coordinate backwards, as far as the element allows.
    let c = location.constant.components();
    for i in (0..N).rev() {
        if !c[i].is_zero() {
            let mut zero: Vec<usize> = (i + 1..N).filter(|&j| c[j].is_zero()).collect();
            zero.push(i);
            assert!(!meets_zero(location, &zero), "{location}");
        }
    }
    dimension
}

/// Checks the description of `op` against the law of its kind and the rule of its location.
fn obeys_the_law_of_its_kind<const N: usize>(op: &AffineOp<N>) {
    let d = describe_affine(op).unwrap();
    let w = op.linear_part();
    let t = *op.translation_part();
    let zero = Vector::zero();
    assert_eq!(d.linear, describe_point(w).unwrap(), "{op:?}");
    match d.kind {
        AffineOperationKind::Identity => {
            assert_eq!(
                (
                    t,
                    d.translation,
                    d.location,
                    d.intrinsic_translation,
                    d.inversion_point
                ),
                (zero, None, None, None, None)
            );
            return;
        }
        AffineOperationKind::Translation => {
            assert_eq!(d.linear.kind, OperationKind::Identity);
            assert_eq!(
                (
                    d.translation,
                    d.location,
                    d.intrinsic_translation,
                    d.inversion_point
                ),
                (Some(t), None, None, None)
            );
            return;
        }
        _ => {}
    }
    assert_eq!(d.translation, None, "{op:?}");
    let location = d.location.unwrap();
    let dimension = written_by_its_rule(&location);
    let samples: [[i64; 3]; 5] = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1], [-3, 2, 5]];
    let points = samples.map(|p| point(&location, std::array::from_fn(|i| p[i])));
    let g = d.intrinsic_translation.unwrap_or(zero);
    assert_eq!(w.to_rational().unwrap().checked_apply(&g), Ok(g), "{op:?}");
    assert_eq!(
        matches!(
            d.kind,
            AffineOperationKind::ScrewRotation | AffineOperationKind::GlideReflection
        ),
        g != zero,
        "{op:?}"
    );
    let expected = match d.kind {
        AffineOperationKind::Inversion => 0,
        AffineOperationKind::Rotation | AffineOperationKind::ScrewRotation => N - 2,
        AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => N - 1,
        AffineOperationKind::Rotoinversion => 1,
        _ => unreachable!(),
    };
    assert_eq!(dimension, expected, "{op:?}");
    if d.kind == AffineOperationKind::Rotoinversion {
        let q = d.inversion_point.unwrap();
        assert_eq!(op.point(q), Ok(q), "{op:?}");
        let shifted = Coordinates {
            linear: location.linear,
            constant: location.constant.checked_sub(&q).unwrap(),
        };
        assert!(
            meets_zero(&shifted, &(0..N).collect::<Vec<_>>()),
            "{op:?}: q on the axis"
        );
        let square = op.compose(op).unwrap();
        for x in &points {
            assert_eq!(square.point(*x).as_ref(), Ok(x), "{op:?}");
        }
    } else {
        assert_eq!(d.inversion_point, None, "{op:?}");
        for x in &points {
            assert_eq!(op.point(*x), x.checked_add(&g), "{op:?}");
        }
    }
}

/// The operations (W, w) of the linear parts of every setting of the point groups `settings` and
/// a few translations, of which some are lattice vectors and some not.
fn operations<const N: usize>(linear: impl Iterator<Item = Matrix<i64, N>>) -> Vec<AffineOp<N>> {
    let translations = [
        [r(0, 1), r(0, 1), r(0, 1)],
        [r(1, 2), r(0, 1), r(0, 1)],
        [r(0, 1), r(1, 2), r(1, 2)],
        [r(1, 4), r(1, 3), r(1, 2)],
        [r(-3, 4), r(1, 6), r(5, 8)],
        [r(1, 1), r(2, 1), r(-1, 1)],
    ];
    let mut seen = std::collections::HashSet::new();
    linear
        .filter(|w| seen.insert(*w))
        .flat_map(|w| {
            translations.iter().map(move |t| {
                AffineOp::new(w, Vector::new(std::array::from_fn(|i| t[i])), NonMagnetic).unwrap()
            })
        })
        .collect()
}

#[test]
fn every_operation_of_every_dimension_obeys_the_law_of_its_kind() {
    let line = operations(LinePointGroup::ALL.iter().flat_map(|g| {
        g.settings()
            .iter()
            .flat_map(|s| s.operations().iter().map(|o| *o.linear_part()))
    }));
    let plane = operations(PlanePointGroup::ALL.iter().flat_map(|g| {
        g.settings()
            .iter()
            .flat_map(|s| s.operations().iter().map(|o| *o.linear_part()))
    }));
    let space = operations(CrystalClass::ALL.iter().flat_map(|g| {
        g.settings()
            .iter()
            .flat_map(|s| s.operations().iter().map(|o| *o.linear_part()))
    }));
    line.iter().for_each(obeys_the_law_of_its_kind);
    plane.iter().for_each(obeys_the_law_of_its_kind);
    space.iter().for_each(obeys_the_law_of_its_kind);
    // Every kind of operation of space is met.
    let kinds: std::collections::HashSet<_> = space
        .iter()
        .map(|o| describe_affine(o).unwrap().kind)
        .collect();
    assert_eq!(kinds.len(), 8);
    assert_eq!(
        (line.len(), plane.is_empty(), space.is_empty()),
        (12, false, false)
    );
}

#[test]
fn the_linear_part_of_a_plane_group_is_described_as_its_point_group_describes_it() {
    for &g in PlaneGroup::ALL {
        let point_group = g.standard_setting().point_group();
        let ops = point_group.operations();
        let descriptions = point_group.describe_operations();
        for (op, d) in g
            .standard_setting()
            .operations()
            .iter()
            .zip(g.standard_setting().describe_operations())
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
    let d = describe_affine(&op([[0, -1], [1, 0]], [Rational::ZERO, r(1, 2)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::Rotation);
    assert_eq!(d.linear.sense, Some(Sense::Plus));
    assert_eq!(d.location.unwrap().to_string(), "-1/4,1/4");
}

#[test]
fn a_glide_vector_in_the_lattice_still_makes_a_glide_reflection() {
    // −x, y + 1: the reflection in x = 0 followed by the lattice translation b.
    let d = describe_affine(&op([[-1, 0], [0, 1]], [Rational::ZERO, r(1, 1)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(
        d.intrinsic_translation,
        Some(Vector::new([Rational::ZERO, r(1, 1)]))
    );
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
            describe_affine(&shear),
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
        describe_affine(&op([[0, -1], [1, 0]], t)),
        Err(Error::Overflow { .. })
    ));
    // The glide (w + W·w)/2 of the reflection y, x in the same way.
    assert!(matches!(
        describe_affine(&op([[0, 1], [1, 0]], t)),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn a_glide_and_a_location_that_fit_are_given_where_a_sum_on_the_way_does_not() {
    // y + 2⁶², x + 2⁶²: t + W·t = (2⁶³, 2⁶³) does not fit, the glide (2⁶², 2⁶²) and the line
    // x,x do.
    let big = Rational::try_from(1_i64 << 62).unwrap();
    let d = describe_affine(&op([[0, 1], [1, 0]], [big, big])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(d.intrinsic_translation, Some(Vector::new([big, big])));
    assert_eq!(d.location.unwrap().to_string(), "x,x");
}

#[test]
fn the_point_of_a_line_is_given_where_a_value_on_the_way_to_it_does_not_fit() {
    let big = Rational::try_from(1_i64 << 62).unwrap();
    // x + 2⁶², −y + 1/2: (I + W)·t = (2⁶³, 0) does not fit; the glide (2⁶², 0) and the line
    // x,1/4 along a, whose point is (I − W)·t = (0, 1) over the coefficient 2 of y, do.
    let d = describe_affine(&op([[1, 0], [0, -1]], [big, r(1, 2)])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::GlideReflection);
    assert_eq!(
        d.intrinsic_translation,
        Some(Vector::new([big, Rational::ZERO]))
    );
    assert_eq!(d.location.unwrap().to_string(), "x,1/4");
    // y + 2⁶², x − 2⁶²: (I − W)·t = (2⁶³, −2⁶³) does not fit; the reflection in the line through
    // (2⁶², 0) along [11] does.
    let d = describe_affine(&op([[0, 1], [1, 0]], [big, -big])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::Reflection);
    let location = d.location.unwrap();
    assert_eq!(location.constant, Vector::new([big, Rational::ZERO]));
    assert_eq!(location.to_string(), "x+4611686018427387904,x");
}

#[test]
fn a_location_of_space_that_does_not_fit_is_an_overflow_and_one_that_fits_is_given() {
    let big = i64::MAX;
    let space = |w: [[i64; 3]; 3], t: [Rational; 3]| {
        AffineOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
    };
    // The axis of −y + w₁, x + w₂, z passes through ((w₁ − w₂)/2, (w₁ + w₂)/2, 0), whose
    // denominators here exceed the range; so does the inversion point of y + w₁, −x + w₂, −z.
    let t = [r(1, big), r(1, big - 1), Rational::ZERO];
    assert!(matches!(
        describe_affine(&space([[0, -1, 0], [1, 0, 0], [0, 0, 1]], t)),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        describe_affine(&space([[0, 1, 0], [-1, 0, 0], [0, 0, -1]], t)),
        Err(Error::Overflow { .. })
    ));
    // z + 2⁶², x + 2⁶², y + 2⁶²: the threefold screw along [111] whose screw part (2⁶², 2⁶², 2⁶²)
    // fits although the sum t + Wt + W²t on the way does not.
    let half = Rational::try_from(1_i64 << 62).unwrap();
    let d = describe_affine(&space([[0, 0, 1], [1, 0, 0], [0, 1, 0]], [half; 3])).unwrap();
    assert_eq!(d.kind, AffineOperationKind::ScrewRotation);
    assert_eq!(d.intrinsic_translation, Some(Vector::new([half; 3])));
    assert_eq!(d.location.unwrap().to_string(), "x,x,x");
}

#[test]
fn an_operation_of_space_without_a_setting_has_the_axis_of_its_own() {
    // The rows z,-x,-y and -z,-x,y of ITA 2016 Table 1.4.2.1 (p. 52) print their axes along the
    // symmetry directions of the cube; without them the axis has its first non-zero component
    // positive, so that an axis printed with its first component negative is reversed and its
    // sense with it.
    for triplet in ["z,-x,-y", "-z,-x,y"] {
        let row = crate::tests::seitz::<3>("1.4.2.1", triplet);
        let mut axis = row.direction.unwrap();
        let mut sense = row.sense.unwrap();
        if axis.iter().find(|&&x| x != 0).is_some_and(|&x| x < 0) {
            axis = axis.map(|x| -x);
            sense = match sense {
                Sense::Plus => Sense::Minus,
                Sense::Minus => Sense::Plus,
            };
        }
        let op = AffineOp::new(row.linear, Vector::new([Rational::ZERO; 3]), NonMagnetic).unwrap();
        let d = describe_affine(&op).unwrap();
        assert_eq!(
            ((d.linear.kind, d.linear.n), d.linear.axis, d.linear.sense),
            (row.kind(), Some(Uvw(axis)), Some(sense)),
            "{triplet}"
        );
    }
}

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, LinePointGroup, PlanePointGroup};

fn m<const N: usize>(rows: [[i64; N]; N]) -> Matrix<i64, N> {
    Matrix::new(rows)
}

#[test]
fn the_order_of_an_angle_is_that_of_its_cosine() {
    // 2 cos(360°/n) for n = 1, 2, 3, 4, 6.
    for (tau, n) in [(2_i32, 1), (-2, 2), (-1, 3), (0, 4), (1, 6)] {
        assert_eq!(order_of_angle(i128::from(tau)), Some(n));
        let angle = 360.0 / f64::from(n);
        assert!(((angle.to_radians().cos() * 2.0) - f64::from(tau)).abs() < 1e-12);
    }
    for tau in [-3, 3, i128::MAX, i128::MIN] {
        assert_eq!(order_of_angle(tau), None);
    }
}

#[test]
fn the_two_operations_of_one_dimension_are_the_identity_and_the_reflection() {
    let identity = classify(&m([[1]])).unwrap();
    assert_eq!(
        (identity.kind, identity.n, identity.axis),
        (OperationKind::Identity, 1, None)
    );
    let reflection = classify(&m([[-1]])).unwrap();
    assert_eq!(
        (reflection.kind, reflection.n, reflection.axis),
        (OperationKind::Reflection, 2, Some([1]))
    );
    for w in [[[0]], [[2]], [[i64::MIN]], [[i64::MAX]]] {
        assert_eq!(classify(&m(w)), Err(not_crystallographic()), "{w:?}");
    }
}

/// The kind and n that a row of ITA 2016 Tables 1.4.2.1–1.4.2.5 (pp. 52–53) prints: by its
/// symbol, `1` the identity, `-1` the inversion, `m` a reflection, an n with an overbar a
/// rotoinversion, otherwise a rotation.
fn printed_kind<const N: usize>(row: &crate::tests::Seitz<N>) -> (OperationKind, u8) {
    match (row.bar, row.symbol.as_str()) {
        (false, "1") => (OperationKind::Identity, 1),
        (true, "1") => (OperationKind::Inversion, 1),
        (false, "m") => (OperationKind::Reflection, 2),
        (true, n) => (OperationKind::Rotoinversion, n.parse().unwrap()),
        (false, n) => (OperationKind::Rotation, n.parse().unwrap()),
    }
}

#[test]
fn the_operations_of_the_plane_are_classified_by_kind_order_normal_and_sense() {
    // Rows of ITA 2016 Tables 1.4.2.4 (square axes) and 1.4.2.5 (hexagonal axes), p. 53, by their
    // coordinate doublets: the kind and n of the symbol, the sense of a rotation, the subscript of
    // a reflection its normal; a rotation of the plane has no axis.
    for (table, doublet) in [
        ("1.4.2.4", "x,y"),
        ("1.4.2.4", "-x,-y"),
        ("1.4.2.5", "-y,x-y"),
        ("1.4.2.5", "-x+y,-x"),
        ("1.4.2.4", "-y,x"),
        ("1.4.2.5", "x-y,x"),
        ("1.4.2.5", "y,x"),
        ("1.4.2.5", "x-y,-y"),
    ] {
        let row = crate::tests::seitz::<2>(table, doublet);
        let (kind, n) = printed_kind(&row);
        let axis = (kind == OperationKind::Reflection).then(|| row.direction.unwrap());
        let c = classify(&row.linear).unwrap();
        assert_eq!(
            (c.kind, c.n, c.axis, c.sense(None)),
            (kind, n, axis, row.sense),
            "{doublet}"
        );
    }
}

#[test]
fn every_operation_of_every_plane_point_group_is_classified_with_its_order() {
    for group in PlanePointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                let w = op.linear_part();
                let c = classify(w).unwrap();
                let wn = (1..c.n).fold(*w, |p, _| p.checked_mul(w).unwrap());
                assert_eq!(wn, Matrix::identity(), "{group:?} {w:?}");
                assert_eq!(c.is_proper(), w.det() == Ok(1));
            }
        }
    }
}

#[test]
fn every_operation_of_every_crystal_class_is_classified_with_its_axis_and_sense() {
    for class in CrystalClass::ALL {
        for setting in class.settings() {
            for op in setting.operations() {
                let w = op.linear_part();
                let c = classify(w).unwrap();
                let r = if c.is_proper() {
                    *w
                } else {
                    w.checked_neg().unwrap()
                };
                let rn = (1..c.n).fold(r, |p, _| p.checked_mul(&r).unwrap());
                assert_eq!(rn, Matrix::identity(), "{class:?} {w:?}");
                match c.axis {
                    Some(a) => {
                        // The rotation part keeps its axis; a reflection reverses its normal.
                        let image = r.checked_apply(&a.into()).unwrap();
                        assert_eq!(image.components(), &a, "{class:?} {w:?}");
                        if c.kind == OperationKind::Reflection {
                            let reflected = w.checked_apply(&a.into()).unwrap();
                            assert_eq!(reflected.components(), &a.map(|x| -x));
                        }
                        let reversed = a.map(|x| -x);
                        if c.n >= 3 {
                            // The sense flips with the axis.
                            assert_ne!(c.sense(Some(&a)), c.sense(Some(&reversed)));
                        }
                    }
                    None => assert_eq!(c.n, 1, "{class:?} {w:?}"),
                }
            }
        }
    }
}

/// Whether W is classified in i64, where it is classified as in integers of any length.
fn agree<const N: usize>(w: &Matrix<i64, N>) -> bool {
    match classify_in::<Matrix<i64, N>, N>(w) {
        Ok(found) => {
            let exact = classify_in::<[[BigInt; N]; N], N>(w)
                .unwrap_or_else(|_| unreachable!("integers of any length always fit"));
            assert_eq!(found, exact, "{w:?}");
            true
        }
        Err(DoesNotFit) => false,
    }
}

#[test]
fn the_classification_in_i64_is_that_in_integers_of_any_length_on_the_line_and_in_the_plane() {
    for group in LinePointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                assert!(agree(op.linear_part()), "{group:?} {op:?}");
            }
        }
    }
    for group in PlanePointGroup::ALL {
        for setting in group.settings() {
            for op in setting.operations() {
                assert!(agree(op.linear_part()), "{group:?} {op:?}");
            }
        }
    }
    // A sixfold rotation with entries near 2³¹, whose products are computed wide inside the
    // products of i64 and fit: classified in i64.
    let k = 1_i64 << 31;
    assert!(agree(&Matrix::new([[1 - k, -1 - k * k + k], [1, k]])));
    // A matrix whose square has an entry 2⁶³: answered in integers of any length.
    let big = 1_i64 << 62;
    let w = Matrix::new([[-1, big], [0, -1]]);
    assert!(!agree(&w));
    let exact = classify_in::<[[BigInt; 2]; 2], 2>(&w)
        .unwrap_or_else(|_| unreachable!("integers of any length always fit"));
    assert_eq!(classify(&w), exact);
}

#[test]
fn the_classification_in_i64_is_that_in_integers_of_any_length() {
    // Every operation of the crystal classes is classified in i64.
    for class in CrystalClass::ALL {
        for setting in class.settings() {
            for op in setting.operations() {
                assert!(agree(op.linear_part()), "{class:?} {op:?}");
            }
        }
    }
    // Refused matrices, and a fourfold rotation with entries near 2⁶², whose products are
    // computed wide inside the products of i64 and fit: classified in i64.
    let k = 1_i64 << 31;
    for w in [
        [[1, 1, 0], [0, 1, 0], [0, 0, 1]],
        [[2, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[-1, -1, 0], [0, -1, 0], [0, 0, -1]],
        [[0, 1, 0], [1, 0, 0], [0, 0, 1]],
        [[-k, -1 - k * k, 0], [1, k, 0], [0, 0, 1]],
    ] {
        assert!(agree(&m(w)), "{w:?}");
    }
    // Matrices whose square has an entry 2⁶³: answered in integers of any length.
    let big = 1_i64 << 62;
    for w in [
        [[-1, big, 0], [0, -1, 0], [0, 0, 1]],
        [[1, big, 0], [0, 1, 0], [0, 0, -1]],
    ] {
        assert!(!agree(&m(w)), "{w:?}");
        let exact = classify_in::<[[BigInt; 3]; 3], 3>(&m(w))
            .unwrap_or_else(|_| unreachable!("integers of any length always fit"));
        assert_eq!(classify(&m(w)), exact, "{w:?}");
    }
}

#[test]
fn the_rotation_part_of_a_twofold_rotation_and_of_a_mirror_reverses_the_vectors_normal_to_its_axis()
{
    let two_z = classify(&m([[-1, 0, 0], [0, -1, 0], [0, 0, 1]])).unwrap();
    let m_z = classify(&m([[1, 0, 0], [0, 1, 0], [0, 0, -1]])).unwrap();
    for c in [two_z, m_z] {
        assert_eq!(c.axis, Some([0, 0, 1]));
        assert!(c.reverses(&[1, 0, 0]) && c.reverses(&[1, -1, 0]));
        assert!(!c.reverses(&[0, 0, 1]) && !c.reverses(&[1, 0, 1]));
    }
    // A reflection of the plane has no rotation part.
    assert!(!classify(&m([[1, 0], [0, -1]])).unwrap().reverses(&[1, 0]));
}

#[test]
fn a_rotation_and_its_inverse_have_opposite_senses() {
    // Rows of ITA 2016 Table 1.4.2.1 (p. 52) by their coordinate triplets: the threefold
    // rotations 3⁺ and 3⁻ about [111], the inversion and the rotoinversion 3̄⁺ about [111].
    for triplet in ["z,x,y", "y,z,x", "-x,-y,-z", "-z,-x,-y"] {
        let row = crate::tests::seitz::<3>("1.4.2.1", triplet);
        let (kind, n) = printed_kind(&row);
        let c = classify(&row.linear).unwrap();
        assert_eq!((c.kind, c.n, c.axis), (kind, n, row.direction), "{triplet}");
        assert_eq!(c.sense(c.axis.as_ref()), row.sense, "{triplet}");
    }
}

#[test]
fn operations_of_infinite_order_and_large_entries_are_refused_without_overflow() {
    // Shears have the trace of a rotation of finite order; their powers are not the identity.
    let big = 1_i64 << 62;
    for w in [
        [[1, 1], [0, 1]],
        [[-1, big], [0, -1]],
        [[-1, i64::MAX], [0, -1]],
        [[0, 1], [1, 1]],
        [[big, big - 1], [big + 1, big]],
        [[i64::MIN, 0], [0, 1]],
    ] {
        assert_eq!(classify(&m(w)), Err(not_crystallographic()), "{w:?}");
    }
    for w in [
        [[1, 1, 0], [0, 1, 0], [0, 0, 1]],
        [[-1, big, 0], [0, -1, 0], [0, 0, 1]],
        [[2, 0, 0], [0, 1, 0], [0, 0, 1]],
        [[-1, 0, 0], [0, -1, 0], [0, 0, 1 << 40]],
        // det W = −1 with −W a shear: the trace of the inversion, and of the twofold
        // rotoinversion with W² ≠ I, whose square has an entry 2⁶³.
        [[-1, -1, 0], [0, -1, 0], [0, 0, -1]],
        [[1, big, 0], [0, 1, 0], [0, 0, -1]],
    ] {
        assert_eq!(classify(&m(w)), Err(not_crystallographic()), "{w:?}");
    }
}

#[test]
fn a_rotation_with_large_entries_is_classified_exactly() {
    // P⁻¹RP for the fourfold rotation R = [[0, −1], [1, 0]] and P = [[1, k], [0, 1]]: entries near
    // 2⁶², whose square does not fit in an i64.
    let k = 1_i64 << 31;
    let w = m([[-k, -1 - k * k], [1, k]]);
    let c = classify(&w).unwrap();
    assert_eq!(
        (c.kind, c.n, c.sense(None)),
        (OperationKind::Rotation, 4, Some(Sense::Plus))
    );
    // The reflection P⁻¹MP for M = [[1, 0], [0, −1]]: its normal P⁻¹(0, 1) = (−k, 1), the first
    // component made positive.
    let r = m([[1, 2 * k], [0, -1]]);
    let c = classify(&r).unwrap();
    assert_eq!((c.kind, c.axis), (OperationKind::Reflection, Some([k, -1])));
}

#[test]
fn the_rotation_order_of_a_trace_is_found_within_the_bound() {
    let quarter = Matrix::new([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    assert_eq!(rotation_order_of_trace(&quarter, 1e-9), Ok(4));
    let plane = Matrix::new([[0.5, -0.75_f64.sqrt()], [0.75_f64.sqrt(), 0.5]]);
    assert_eq!(rotation_order_of_trace(&plane, 1e-9), Ok(6));
    let off = Matrix::new([[1.0 + 1e-3, 0.0], [0.0, 1.0]]);
    assert!(rotation_order_of_trace(&off, 1e-6).is_err());
    assert_eq!(rotation_order_of_trace(&off, 1e-2), Ok(1));
    let line = Matrix::new([[1.0]]);
    assert_eq!(rotation_order_of_trace(&line, 1e-9), Ok(1));
    // A trace that is not a number, or beyond ±N, is that of no rotation.
    let nan = Matrix::new([[f64::NAN, 0.0], [0.0, 1.0]]);
    assert!(rotation_order_of_trace(&nan, 1e-9).is_err());
    let huge = Matrix::new([[-1e300, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    assert!(rotation_order_of_trace(&huge, f64::INFINITY).is_err());
    assert!(rotation_order_of_trace(&Matrix::new([[f64::INFINITY]]), f64::INFINITY).is_err());
}

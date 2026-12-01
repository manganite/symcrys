//! Groups of every catalogue setting, exact, turned and rounded, are identified with their key,
//! setting and orientation; lists that are no crystallographic group, or not orthogonal, or that
//! do not settle within the tolerance, are answered or refused as such.

use super::operation::{Rows, distance, mul, transpose};
use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::error::{Error, ToleranceDefect};
use crate::op::{Magnetic, NonMagnetic, TimeReversal};
use crate::tolerances::Tolerance;

/// The rotation by `angle` (radians) about the unit vector along `axis`.
fn turn(axis: [f64; 3], angle: f64) -> Rows {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let [x, y, z] = axis.map(|v| v / n);
    let (s, c) = angle.sin_cos();
    let k = 1.0 - c;
    [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ]
}

fn rounded(m: &Rows, decimals: i32) -> Rows {
    let f = 10f64.powi(decimals);
    m.map(|r| r.map(|x| (x * f).round() / f))
}

/// The operations turned by `r` and rounded.
fn turned<T: TimeReversal>(ops: &[CartesianOp<T>], r: &Rows, decimals: i32) -> Vec<CartesianOp<T>> {
    ops.iter()
        .map(|o| {
            let m = mul(&mul(r, o.matrix().rows()), &transpose(r));
            CartesianOp::new(rounded(&m, decimals), o.time_reversal()).unwrap()
        })
        .collect()
}

/// The orientation and correspondence reproduce the caller's operations from the catalogue.
fn check<T: TimeReversal, K: CatalogueKey>(
    caller: &[CartesianOp<T>],
    identified: &Identified<K>,
    catalogue: &[CartesianOp<T>],
    tolerance: f64,
) {
    let r = identified.orientation().rows();
    assert!((super::operation::det(r) - 1.0).abs() < 1e-9);
    for (g, &j) in caller.iter().zip(identified.correspondence()) {
        let c = catalogue[j].matrix().rows();
        let back = mul(&mul(r, c), &transpose(r));
        assert!(
            distance(&back, g.matrix().rows()) < tolerance,
            "{identified:?}"
        );
        assert_eq!(g.time_reversal(), catalogue[j].time_reversal());
    }
}

#[test]
fn every_setting_of_every_class_is_identified_in_any_orientation() {
    let tolerance = Tolerance::default();
    let r = turn([1.0, 2.0, 3.0], 0.7);
    for &class in CrystalClass::ALL {
        let catalogue = class.default_setting().cartesian_operations();
        for &s in class.settings() {
            let ops = s.cartesian_operations();
            let g = CartesianGroup::new(ops, tolerance).unwrap();
            let p = g.point_group().unwrap();
            assert_eq!(p.key(), class);
            // The rhombohedral settings share the Cartesian operations of setting 1.
            let expected = if s.axes() == Some(crate::catalogue::LatticeAxes::Rhombohedral) {
                1
            } else {
                s.index()
            };
            assert_eq!(
                p.setting().map(crate::catalogue::Setting::index),
                Some(expected),
                "{class:?} {s:?}"
            );
            check(ops, &p, catalogue, 1e-9);
            // Turned and rounded to 6 decimals: the key, no setting, an orientation.
            let rough = turned(ops, &r, 6);
            let g = CartesianGroup::new(&rough, tolerance).unwrap();
            let p = g.point_group().unwrap();
            assert_eq!(p.key(), class, "{s:?}");
            if ops.len() > 2 {
                assert_eq!(p.setting(), None, "{s:?}");
            }
            check(&rough, &p, catalogue, tolerance.value());
            assert_eq!(g.is_centrosymmetric(), class.is_centrosymmetric());
            assert_eq!(g.is_enantiomorphic(), class.is_enantiomorphic());
        }
    }
}

#[test]
fn every_magnetic_point_group_is_identified_in_any_orientation() {
    let tolerance = Tolerance::default();
    let r = turn([-2.0, 1.0, 5.0], 2.1);
    for &group in MagneticPointGroup::ALL {
        let catalogue = group.default_setting().cartesian_operations();
        let ops = catalogue;
        let p = CartesianGroup::new(ops, tolerance)
            .unwrap()
            .point_group()
            .unwrap();
        assert_eq!(p.key(), group);
        assert_eq!(
            p.setting().map(crate::catalogue::Setting::index),
            Some(1),
            "{group:?}"
        );
        let rough = turned(ops, &r, 6);
        let p = CartesianGroup::new(&rough, tolerance)
            .unwrap()
            .point_group()
            .unwrap();
        assert_eq!(p.key(), group);
        check(&rough, &p, catalogue, tolerance.value());
    }
}

#[test]
fn the_cartesian_operations_of_a_setting_are_an_orthogonal_group() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let ops = s.cartesian_operations();
            for a in ops {
                assert!(a.matrix().orthogonality_defect() < 1e-15, "{s:?}");
                let ab = mul(a.matrix().rows(), ops[1 % ops.len()].matrix().rows());
                assert!(ops.iter().any(|c| distance(c.matrix().rows(), &ab) < 1e-15));
            }
        }
    }
    // √3/2 is the correctly rounded value.
    let six = CrystalClass::_6.default_setting().cartesian_operations();
    assert!(
        six.iter()
            .any(|o| o.matrix().rows()[1][0].to_bits() == 0.866_025_403_784_438_6_f64.to_bits())
    );
}

#[test]
fn a_finite_group_that_is_not_crystallographic_has_no_point_group() {
    let five = CartesianOp::new(
        turn([0.0, 0.0, 1.0], std::f64::consts::TAU / 5.0),
        NonMagnetic,
    )
    .unwrap();
    let g = CartesianGroup::new(&[five], Tolerance::default()).unwrap();
    assert_eq!(g.exact_operations().len(), 5);
    assert!(g.point_group().is_none());
    assert!(!g.is_centrosymmetric() && g.is_enantiomorphic());
    assert!(matches!(
        g.describe_operations(),
        Err(Error::NotCrystallographic { index: 0, .. })
    ));
}

#[test]
fn lists_that_are_no_group_within_the_tolerance_are_refused() {
    let t = |v: f64| Tolerance::new(v).unwrap();
    let skew = CartesianOp::new(
        [[1.0, 0.1, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        NonMagnetic,
    )
    .unwrap();
    assert!(matches!(
        CartesianGroup::new(&[skew], t(1e-5)),
        Err(Error::NotOrthogonal { index: 0, .. })
    ));
    // A rotation by 1°: no finite group within the tolerance.
    let small = CartesianOp::new(turn([0.0, 0.0, 1.0], 1f64.to_radians()), NonMagnetic).unwrap();
    assert!(matches!(
        CartesianGroup::new(&[small], t(1e-5)),
        Err(Error::OrderExceeded { bound: 240 })
    ));
    // m-3m rounded to 3 decimals at the default tolerance: errors too large for it.
    let r = turn([1.0, 2.0, 3.0], 0.7);
    let rough = turned(
        CrystalClass::MBar3M
            .default_setting()
            .cartesian_operations(),
        &r,
        3,
    );
    let refused = CartesianGroup::new(&rough, t(1e-5));
    assert!(
        matches!(
            refused,
            Err(Error::NotOrthogonal { .. }
                | Error::OrderExceeded { .. }
                | Error::NoGroupWithin(_))
        ),
        "{refused:?}"
    );
    // With a tolerance about ten times their rounding they pass.
    let g = CartesianGroup::new(&rough, t(1e-2)).unwrap();
    assert_eq!(g.point_group().map(|p| p.key()), Some(CrystalClass::MBar3M));
    let _ = ToleranceDefect::Unsettled;
}

#[test]
fn a_description_signs_its_axis_and_names_its_sense() {
    let tolerance = Tolerance::default();
    // −4⁻ about z read as the rotoinversion about the axis +z.
    let m = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
    let d = CartesianOp::new(m, Magnetic(true))
        .unwrap()
        .describe(tolerance)
        .unwrap();
    assert_eq!(d.kind, crate::analysis::OperationKind::Rotoinversion);
    assert_eq!(d.n, 4);
    assert_eq!(d.axis.map(|a| *a.components()), Some([0.0, 0.0, 1.0]));
    assert!(d.reverses_time && d.sense.is_some());
    // A mirror normal to −x is named by +x.
    let mirror = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let d = CartesianOp::new(mirror, NonMagnetic)
        .unwrap()
        .describe(tolerance)
        .unwrap();
    assert_eq!(d.axis.map(|a| *a.components()), Some([1.0, 0.0, 0.0]));
    // The inversion with time reversal is not the inversion of a centrosymmetric group.
    let inversion = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
    let primed = CartesianOp::new(inversion, Magnetic(true)).unwrap();
    let g = CartesianGroup::new(&[primed], tolerance).unwrap();
    assert!(!g.is_centrosymmetric());
    assert_eq!(
        g.point_group().map(|p| p.key().to_string()),
        Some("-1'".to_string())
    );
}

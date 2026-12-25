//! Groups of every catalogue setting, exact, turned and rounded, are identified with their key,
//! setting and orientation; lists that are no crystallographic group, or not orthogonal, or that
//! do not settle within the tolerance, are answered or refused as such.

use super::*;
use crate::analysis::Sense;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup, PointGroupKey};
use crate::error::{Error, ToleranceDefect};
use crate::math::{Matrix, Vector};
use crate::op::{Magnetic, NonMagnetic, TimeReversal};
use crate::tolerances::Tolerance;

type Rows = [[f64; 3]; 3];

const IDENTITY: Rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn mul(a: &Rows, b: &Rows) -> Rows {
    *Matrix::new(*a)
        .checked_mul(&Matrix::new(*b))
        .unwrap()
        .rows()
}

fn transpose(a: &Rows) -> Rows {
    *Matrix::new(*a).transpose().rows()
}

fn distance(a: &Rows, b: &Rows) -> f64 {
    Matrix::new(*a).max_deviation(&Matrix::new(*b))
}

/// The rotation by `angle` (radians) about the unit vector along `axis`.
pub(crate) fn turn(axis: [f64; 3], angle: f64) -> Rows {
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
fn turned<T: TimeReversal>(
    ops: &[CartesianOp<3, T>],
    r: &Rows,
    decimals: i32,
) -> Vec<CartesianOp<3, T>> {
    ops.iter()
        .map(|o| {
            let m = mul(&mul(r, o.matrix().rows()), &transpose(r));
            CartesianOp::new(rounded(&m, decimals), o.time_reversal()).unwrap()
        })
        .collect()
}

/// The orientation and correspondence reproduce the caller's operations from the catalogue.
fn check<T: TimeReversal, K: PointGroupKey>(
    caller: &[CartesianOp<3, T>],
    identified: &CartesianIdentified<K, 3>,
    catalogue: &[CartesianOp<3, T>],
    tolerance: f64,
) {
    let r = identified.orientation().rows();
    assert!((Matrix::new(*r).det().unwrap() - 1.0).abs() < 1e-9);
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
fn every_setting_of_every_class_is_identified_turned_and_rounded() {
    let tolerance = Tolerance::default();
    let rotations = [turn([1.0, 2.0, 3.0], 0.7), turn([-3.0, 0.5, 1.0], 2.9)];
    for &class in CrystalClass::ALL {
        let catalogue = class.standard_setting().cartesian_operations();
        for &s in class.settings() {
            let ops = s.cartesian_operations();
            let g = CartesianGroup::new_with(ops, tolerance).unwrap();
            let p = g.point_group().unwrap();
            assert_eq!(p.key(), class);
            // The rhombohedral settings share the Cartesian operations of setting 1.
            let expected = if s.axes() == Some(crate::catalogue::AxialSystem::Rhombohedral) {
                1
            } else {
                s.number()
            };
            assert_eq!(
                p.setting().map(crate::catalogue::Setting::number),
                Some(expected),
                "{class:?} {s:?}"
            );
            check(ops, &p, catalogue, 1e-9);
            // Turned and rounded to 6 decimals: the key, no setting, an orientation.
            for r in &rotations {
                let rough = turned(ops, r, 6);
                let g = CartesianGroup::new_with(&rough, tolerance).unwrap();
                let p = g.point_group().unwrap();
                assert_eq!(p.key(), class, "{s:?}");
                if ops.len() > 2 {
                    assert_eq!(p.setting(), None, "{s:?}");
                }
                check(&rough, &p, catalogue, tolerance.value());
                assert_eq!(g.is_centrosymmetric(), class.is_centrosymmetric());
                assert_eq!(g.is_polar(), class.is_polar());
                assert_eq!(g.is_enantiomorphic(), class.is_enantiomorphic());
            }
        }
    }
}

#[test]
fn every_magnetic_point_group_is_identified_turned_and_rounded() {
    let tolerance = Tolerance::default();
    let r = turn([-2.0, 1.0, 5.0], 2.1);
    for &group in MagneticPointGroup::ALL {
        let catalogue = group.standard_setting().cartesian_operations();
        let ops = catalogue;
        let p = CartesianGroup::new_with(ops, tolerance)
            .unwrap()
            .point_group()
            .unwrap();
        assert_eq!(p.key(), group);
        assert_eq!(
            p.setting().map(crate::catalogue::Setting::number),
            Some(1),
            "{group:?}"
        );
        let rough = turned(ops, &r, 6);
        let p = CartesianGroup::new_with(&rough, tolerance)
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
                assert!(a.matrix().orthogonality_deviation() < 1e-15, "{s:?}");
                for b in ops {
                    let ab = mul(a.matrix().rows(), b.matrix().rows());
                    assert!(ops.iter().any(|c| distance(c.matrix().rows(), &ab) < 1e-15));
                }
            }
        }
    }
    // √3/2 is the correctly rounded value.
    let six = CrystalClass::_6.standard_setting().cartesian_operations();
    assert!(
        six.iter()
            .any(|o| o.matrix().rows()[1][0].to_bits() == 0.866_025_403_784_438_6_f64.to_bits())
    );
}

#[test]
fn a_finite_group_that_is_not_crystallographic_has_no_point_group() {
    use std::f64::consts::TAU;
    let five = CartesianOp::new(turn([0.0, 0.0, 1.0], TAU / 5.0), NonMagnetic).unwrap();
    let g = CartesianGroup::new(&[five]).unwrap();
    assert_eq!(g.exact_operations().len(), 5);
    assert!(g.point_group().is_none());
    assert!(!g.is_centrosymmetric() && g.is_enantiomorphic());
    assert!(matches!(
        g.describe_operations(),
        Err(Error::NotCrystallographic { index: 0, .. })
    ));
    // Within three times 0.15 of a sixfold rotation in its trace and entries, which a single
    // matrix is described by; its group describes the fivefold rotation made exact, at every
    // tolerance.
    let wide = Tolerance::new(0.15).unwrap();
    assert_eq!(five.describe_with(wide).map(|d| d.n), Ok(6));
    let g = CartesianGroup::new_with(&[five], wide).unwrap();
    assert_eq!(g.exact_operations().len(), 5);
    assert!(matches!(
        g.describe_operations(),
        Err(Error::NotCrystallographic { index: 0, .. })
    ));
    let (c, s) = ((TAU / 5.0).cos(), (TAU / 5.0).sin());
    let five = CartesianOp::new([[c, -s], [s, c]], NonMagnetic).unwrap();
    let widest = Tolerance::new(crate::tolerances::HALF_LEAST_DISTANCE.next_down()).unwrap();
    assert_eq!(five.describe_with(widest).map(|d| d.n), Ok(6));
    let g = CartesianGroup::new_with(&[five], widest).unwrap();
    assert_eq!(g.exact_operations().len(), 5);
    assert!(matches!(
        g.describe_operations(),
        Err(Error::NotCrystallographic { index: 0, .. })
    ));
}

/// The operations of a group described by their counterparts made exact, as each operation alone
/// is described: kind, order, sense and time reversal alike, the axes within the rounding, for
/// every crystal class and magnetic point group turned and rounded to six decimals, in a general
/// orientation and in one whose axes have components of 3·10⁻⁶, below the tolerance, which sign
/// no axis.
#[test]
fn a_turned_and_rounded_group_describes_its_operations_as_each_is_described_alone() {
    fn compare<T: TimeReversal>(ops: &[CartesianOp<3, T>], name: &str) {
        let g = CartesianGroup::new(ops).unwrap();
        let described = g.describe_operations().unwrap();
        for (i, (op, d)) in ops.iter().zip(&described).enumerate() {
            let alone = op.describe().unwrap();
            assert_eq!(
                (alone.kind, alone.n, alone.sense, alone.has_time_reversal),
                (d.kind, d.n, d.sense, d.has_time_reversal),
                "{name} {i}"
            );
            match (alone.axis, d.axis) {
                (Some(a), Some(b)) => assert!(
                    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-5),
                    "{name} {i}: {a:?} {b:?}"
                ),
                (a, b) => assert_eq!(a, b, "{name} {i}"),
            }
        }
    }
    for r in [turn([1.0, 2.0, 3.0], 0.7), turn([0.0, -1.0, 0.0], 3e-6)] {
        for &c in CrystalClass::ALL {
            let ops = c.standard_setting().cartesian_operations();
            compare(&turned(ops, &r, 6), &format!("{c:?}"));
        }
        for &m in MagneticPointGroup::ALL {
            let ops = m.standard_setting().cartesian_operations();
            compare(&turned(ops, &r, 6), &format!("{m:?}"));
        }
    }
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
        CartesianGroup::new_with(&[skew], t(1e-5)),
        Err(Error::NotOrthogonal { index: 0, .. })
    ));
    // A rotation by 1°: of order 360, no rotation of a Cartesian group.
    let small = CartesianOp::new(turn([0.0, 0.0, 1.0], 1f64.to_radians()), NonMagnetic).unwrap();
    assert!(matches!(
        CartesianGroup::new_with(&[small], t(1e-5)),
        Err(Error::NotCrystallographicOrder { index: Some(0), .. })
    ));
    // m-3m turned and rounded to 3 decimals: not orthogonal at 10⁻⁵, near copies at 0.002, the
    // class at 0.01, about ten times the rounding.
    let r = turn([1.0, 2.0, 3.0], 0.7);
    let rough = turned(
        CrystalClass::MBar3M
            .standard_setting()
            .cartesian_operations(),
        &r,
        3,
    );
    assert!(matches!(
        CartesianGroup::new_with(&rough, t(1e-5)),
        Err(Error::NotOrthogonal { .. })
    ));
    assert!(matches!(
        CartesianGroup::new_with(&rough, t(0.002)),
        Err(Error::NoGroupWithin {
            tolerance_defect: ToleranceDefect::NearCopies { .. },
            ..
        })
    ));
    let g = CartesianGroup::new_with(&rough, t(1e-2)).unwrap();
    assert_eq!(g.point_group().map(|p| p.key()), Some(CrystalClass::MBar3M));
}

#[test]
fn the_ends_of_the_tolerance_and_of_the_numbers_are_decided() {
    let t = |v: f64| Tolerance::new(v).unwrap();
    let cubic = CrystalClass::MBar3M
        .standard_setting()
        .cartesian_operations();
    for tolerance in [5e-324, 1e-15, 0.099_999] {
        let g = CartesianGroup::new_with(cubic, t(tolerance)).unwrap();
        assert_eq!(
            g.point_group().map(|p| p.key()),
            Some(CrystalClass::MBar3M),
            "{tolerance}"
        );
    }
    // The rounding of √3/2 is too large for a tolerance of 10⁻¹⁶, not for 10⁻¹⁵.
    let hexagonal = CrystalClass::_6OverMmm
        .standard_setting()
        .cartesian_operations();
    assert!(CartesianGroup::new_with(hexagonal, t(1e-16)).is_err());
    assert!(CartesianGroup::new_with(hexagonal, t(1e-15)).is_ok());
    // Entries that cannot be orthogonal, at either end of the range, and no number.
    for x in [1e200, f64::MAX, 5e-324, 1e-310] {
        let m = [[x, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let op = CartesianOp::new(m, NonMagnetic).unwrap();
        assert!(
            matches!(
                CartesianGroup::new_with(&[op], t(1e-5)),
                Err(Error::NotOrthogonal { index: 0, .. })
            ),
            "{x}"
        );
    }
    assert!(matches!(
        CartesianOp::new(
            [[f64::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            NonMagnetic
        ),
        Err(Error::NotFinite { .. })
    ));
    // An empty list is the group 1.
    let empty: [CartesianOp<3>; 0] = [];
    let g = CartesianGroup::new_with(&empty, t(1e-5)).unwrap();
    assert_eq!(g.point_group().map(|p| p.key()), Some(CrystalClass::_1));
}

#[test]
fn the_icosahedral_group_with_time_reversal_has_240_elements() {
    // The fivefold axis through the vertex (0, 1, φ) of an icosahedron and the threefold axis
    // [111] generate I; with the inversion Ih, with time reversal 240 elements.
    let phi = f64::midpoint(1.0, 5f64.sqrt());
    let five = turn([0.0, 1.0, phi], std::f64::consts::TAU / 5.0);
    let three = turn([1.0, 1.0, 1.0], std::f64::consts::TAU / 3.0);
    let inversion = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
    let ops: Vec<CartesianOp<3, Magnetic>> = [
        (five, false),
        (three, false),
        (inversion, false),
        (IDENTITY, true),
    ]
    .into_iter()
    .map(|(m, t)| CartesianOp::new(m, Magnetic(t)).unwrap())
    .collect();
    let g = CartesianGroup::new(&ops).unwrap();
    assert_eq!(g.exact_operations().len(), 240);
    assert!(g.point_group().is_none());
    assert!(g.is_centrosymmetric() && !g.is_enantiomorphic());
}

/// A list that generates no finite group is no `CartesianGroup`, though each of its operations is
/// described on its own.
#[test]
fn a_list_that_generates_an_infinite_group_is_described_operation_by_operation() {
    let tolerance = Tolerance::default();
    let a = CartesianOp::new(
        turn([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2),
        NonMagnetic,
    )
    .unwrap();
    let b = CartesianOp::new(
        turn([1.0, 2.0, 0.5], std::f64::consts::FRAC_PI_2),
        NonMagnetic,
    )
    .unwrap();
    assert!(CartesianGroup::new_with(&[a, b], tolerance).is_err());
    for op in [a, b] {
        assert_eq!(op.describe_with(tolerance).unwrap().n, 4);
    }
}

#[test]
fn a_description_signs_its_axis_and_names_its_sense() {
    let tolerance = Tolerance::default();
    // −4⁻ about z read as the rotoinversion about the axis +z.
    let m = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
    let d = CartesianOp::new(m, Magnetic(true))
        .unwrap()
        .describe_with(tolerance)
        .unwrap();
    assert_eq!(d.kind, crate::analysis::OperationKind::Rotoinversion);
    assert_eq!(d.n, 4);
    assert_eq!(d.axis.map(|a| *a.components()), Some([0.0, 0.0, 1.0]));
    assert!(d.has_time_reversal && d.sense.is_some());
    // A mirror normal to −x is named by +x.
    let mirror = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let d = CartesianOp::new(mirror, NonMagnetic)
        .unwrap()
        .describe_with(tolerance)
        .unwrap();
    assert_eq!(d.axis.map(|a| *a.components()), Some([1.0, 0.0, 0.0]));
    // The inversion with time reversal is not the inversion of a centrosymmetric group.
    let inversion = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
    let primed = CartesianOp::new(inversion, Magnetic(true)).unwrap();
    let g = CartesianGroup::new_with(&[primed], tolerance).unwrap();
    assert!(!g.is_centrosymmetric());
    assert_eq!(
        g.point_group().map(|p| p.key().to_string()),
        Some("-1'".to_string())
    );
}

#[test]
fn the_sign_of_an_axis_and_its_sense_follow_a_tolerance_below_epsilon() {
    // The rotation by +90° about (−3·10⁻⁷, 1, 0). At 10⁻⁸ its first component reaches the tolerance
    // and is made positive, so that the sense refers to the opposite axis; from 10⁻⁶ on it does not,
    // and the second component decides.
    let x = 3e-7;
    let r = turn([-x, 1.0, 0.0], std::f64::consts::FRAC_PI_2);
    let op = CartesianOp::new(r, NonMagnetic).unwrap();
    for (tolerance, axis, sense) in [
        (1e-8, [x, -1.0, 0.0], Sense::Minus),
        (1e-7, [x, -1.0, 0.0], Sense::Minus),
        (1e-6, [-x, 1.0, 0.0], Sense::Plus),
        (1e-5, [-x, 1.0, 0.0], Sense::Plus),
    ] {
        let t = Tolerance::new(tolerance).unwrap();
        let alone = op.describe_with(t).unwrap();
        let group = CartesianGroup::new_with(&[op], t).unwrap();
        for d in [alone, group.describe_operations().unwrap()[0]] {
            assert_eq!((d.n, d.sense), (4, Some(sense)), "{tolerance}");
            let off = distance_v(d.axis.unwrap().components(), &axis);
            assert!(off < 1e-12, "{tolerance}: {off}");
        }
    }
}

#[test]
fn the_axis_of_a_rounded_operation_is_estimated_from_its_powers_and_in_a_group_from_the_exact_one()
{
    // R, the fourfold rotation about z with the entries e in xz and zx. To first order in e:
    // - the mean of 1, R, R² and R³ maps z onto (e/2, e/2, 1), which R fixes;
    // - the orthogonal matrix nearest to R has the entries e/2 in xz, zx and zy and −e/2 in yz;
    //   its trace is 1, so that its order is 4, and it fixes (e/2, 0, 1), the axis in the group
    //   made exact.
    // The antisymmetric part of R would give z.
    let e = 1e-6;
    let r = [[0.0, -1.0, e], [1.0, 0.0, 0.0], [e, 0.0, 1.0]];
    let op = CartesianOp::new(r, NonMagnetic).unwrap();
    let alone = op.describe().unwrap();
    let group = CartesianGroup::new(&[op]).unwrap();
    let within = group.describe_operations().unwrap()[0];
    for (d, axis) in [
        (alone, [e / 2.0, e / 2.0, 1.0]),
        (within, [e / 2.0, 0.0, 1.0]),
    ] {
        assert_eq!((d.n, d.sense), (4, Some(Sense::Plus)));
        let off = distance_v(d.axis.unwrap().components(), &axis);
        assert!(off < 2.0 * e * e, "{axis:?}: {off}");
    }
}

/// The Cartesian vector B·u of a lattice direction in the Cartesian frame of the crate
/// (`docs/process/conventions.md`, "Cartesian frame"), edges of length 1: x ∥ a, y ∥ b, z ∥ c, for
/// hexagonal axes b at 120° from a in the plane z = 0 (not for rhombohedral axes).
fn cartesian_of(u: [i64; 3], hexagonal: bool) -> crate::math::Vector<f64, 3> {
    #[allow(clippy::cast_precision_loss)]
    let [a, b, c] = u.map(|x| x as f64);
    let v = if hexagonal {
        [a - 0.5 * b, 3f64.sqrt() / 2.0 * b, c]
    } else {
        [a, b, c]
    };
    crate::math::Vector::new(v)
}

/// The site symmetry and orbit of a lattice direction given as a Cartesian vector are those the
/// exact analysis gives, index for index: the list of a setting is the whole group and keeps its
/// order.
#[test]
fn cartesian_directions_agree_with_the_exact_analysis() {
    use crate::basis::Uvw;
    use crate::catalogue::{AxialSystem, CrystalSystem};
    let tolerance = Tolerance::default();
    let directions = [
        [1, 0, 0],
        [0, 0, 1],
        [1, 1, 0],
        [1, -1, 0],
        [1, 1, 1],
        [1, 2, 0],
        [2, 1, 3],
        [1, 0, 1],
    ];
    for &class in CrystalClass::ALL {
        let hexagonal = matches!(
            class.crystal_system(),
            CrystalSystem::Trigonal | CrystalSystem::Hexagonal
        );
        for &s in class.settings() {
            if s.axes() == Some(AxialSystem::Rhombohedral) {
                continue;
            }
            let g = CartesianGroup::new_with(s.cartesian_operations(), tolerance).unwrap();
            for u in directions {
                let v = cartesian_of(u, hexagonal);
                let exact = s.site_symmetry(Uvw(u)).unwrap();
                let site = g.site_symmetry(v).unwrap();
                assert_eq!(site.operations, exact.operations, "{s:?} {u:?}");
                assert_eq!(site.multiplicity, exact.multiplicity);
                assert_eq!(site.is_general, exact.is_general);
                let orbit = g.orbit(v).unwrap();
                let exact_orbit = s.orbit(Uvw(u)).unwrap();
                assert_eq!(orbit.len(), exact_orbit.len(), "{s:?} {u:?}");
                for (a, b) in orbit.iter().zip(&exact_orbit) {
                    assert_eq!(a.operations, b.operations, "{s:?} {u:?}");
                    let w = cartesian_of(b.image.0, hexagonal).normalised().unwrap();
                    assert!(distance_v(a.image.components(), w.components()) < 1e-12);
                }
            }
        }
    }
}

fn distance_v(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)
}

#[test]
fn the_tolerance_decides_on_which_element_a_direction_lies() {
    let class = CrystalClass::_4Mm.standard_setting();
    let g = CartesianGroup::new(class.cartesian_operations()).unwrap();
    // A unit vector at the distance d from the fourfold axis z.
    let d = 1e-3_f64;
    let v = crate::math::Vector::new([d, 0.0, (1.0 - d * d).sqrt()]);
    let below = g
        .site_symmetry_with(v, Tolerance::new(0.9 * d).unwrap())
        .unwrap();
    let above = g
        .site_symmetry_with(v, Tolerance::new(1.1 * d).unwrap())
        .unwrap();
    // Below: on the mirror x z only; above: on the axis, set onto it.
    assert_eq!(below.multiplicity, 4);
    assert_eq!(above.multiplicity, 1);
    assert_eq!(*above.site.components(), [0.0, 0.0, 1.0]);
    assert!(matches!(
        g.site_symmetry(crate::math::Vector::new([0.0; 3])),
        Err(Error::ZeroVector { .. })
    ));
}

#[test]
fn a_tolerance_below_the_deviation_of_the_operations_is_refused() {
    let r = turn([1.0, 2.0, 3.0], 0.7);
    let rough = turned(
        CrystalClass::_6OverMmm
            .standard_setting()
            .cartesian_operations(),
        &r,
        6,
    );
    let g = CartesianGroup::new(&rough).unwrap();
    let deviation = g.operator_deviation();
    assert!(deviation > 1e-7 && deviation < 1e-5, "{deviation}");
    let v = crate::math::Vector::new([1.0, 2.0, 3.0]);
    assert!(matches!(
        g.site_symmetry_with(v, Tolerance::new(0.5 * deviation).unwrap()),
        Err(Error::ToleranceBelowDeviation { .. })
    ));
    assert_eq!(g.site_symmetry(v).unwrap().multiplicity, 24);
}

#[test]
fn a_tolerance_below_epsilon_is_used_as_given() {
    // The operations of m-3m turned and rounded to six decimals deviate from orthogonality by
    // about 10⁻⁶: accepted at tolerances above that, refused below it, never measured at EPSILON
    // instead of the caller's tolerance.
    let t = |v: f64| Tolerance::new(v).unwrap();
    let r = turn([1.0, 2.0, 3.0], 0.7);
    let rough = turned(
        CrystalClass::MBar3M
            .standard_setting()
            .cartesian_operations(),
        &r,
        6,
    );
    let defect = rough
        .iter()
        .map(|o| o.matrix().orthogonality_deviation())
        .fold(0.0, f64::max);
    assert!(defect > 1e-7 && defect < 1e-5, "{defect}");
    for tolerance in [1e-5, 2.0 * defect] {
        let g = CartesianGroup::new_with(&rough, t(tolerance)).unwrap();
        assert_eq!(
            g.point_group().map(|p| p.key()),
            Some(CrystalClass::MBar3M),
            "{tolerance}"
        );
        for op in &rough {
            assert!(op.describe_with(t(tolerance)).is_ok(), "{tolerance}");
        }
    }
    for tolerance in [0.5 * defect, 1e-12] {
        assert!(
            matches!(
                CartesianGroup::new_with(&rough, t(tolerance)),
                Err(Error::NotOrthogonal { .. })
            ),
            "{tolerance}"
        );
        assert!(
            rough.iter().any(|op| matches!(
                op.describe_with(t(tolerance)),
                Err(Error::NotOrthogonal { .. })
            )),
            "{tolerance}"
        );
    }
    // The exact operation a matrix is compared with is computed in f64 and carries its rounding,
    // up to f64::EPSILON per entry: exact operations are described at 10⁻¹⁶, where N times the
    // tolerance exceeds it, and some are refused below.
    let exact = CrystalClass::MBar3M
        .standard_setting()
        .cartesian_operations();
    for op in exact {
        assert!(op.describe_with(t(1e-16)).is_ok());
    }
    let refused: Vec<f64> = exact
        .iter()
        .filter_map(|op| match op.describe_with(t(1e-17)) {
            Err(Error::NotCrystallographic { deviation, .. }) => Some(deviation),
            _ => None,
        })
        .collect();
    assert_ne!(refused.len(), 0);
    assert!(refused.iter().all(|&d| d <= f64::EPSILON), "{refused:?}");
}

#[test]
fn directions_in_a_fivefold_group_have_their_site_symmetry_and_orbit() {
    let five = CartesianOp::new(
        turn([0.0, 0.0, 1.0], std::f64::consts::TAU / 5.0),
        NonMagnetic,
    )
    .unwrap();
    let g = CartesianGroup::new(&[five]).unwrap();
    let axis = crate::math::Vector::new([0.0, 0.0, 2.0]);
    assert_eq!(g.site_symmetry(axis).unwrap().multiplicity, 1);
    let general = crate::math::Vector::new([1.0, 0.0, 1.0]);
    let orbit = g.orbit(general).unwrap();
    assert_eq!(orbit.len(), 5);
    // |orbit| · |stabiliser| = |G|, and the cosets partition the group.
    let mut all: Vec<usize> = orbit.iter().flat_map(|e| e.operations.clone()).collect();
    all.sort_unstable();
    assert_eq!(all, (0..5).collect::<Vec<_>>());
}

/// A list that repeats an operation is no whole group, though its closure can have as many
/// elements: it is closed, as a list of generators is.
#[test]
fn a_list_with_a_repeated_operation_is_closed() {
    let t = Tolerance::default();
    let two = [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];
    let four = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let four_3 = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let op = |m| CartesianOp::new(m, NonMagnetic).unwrap();
    let g = CartesianGroup::new_with(&[op(two), op(two)], t).unwrap();
    assert_eq!(g.point_group().map(|p| p.key()), Some(CrystalClass::_2));
    let g = CartesianGroup::new_with(&[op(four), op(two), op(four_3), op(four)], t).unwrap();
    assert_eq!(g.point_group().map(|p| p.key()), Some(CrystalClass::_4));
    let primed = CartesianOp::new(IDENTITY, Magnetic(true)).unwrap();
    let g = CartesianGroup::new_with(&[primed, primed], t).unwrap();
    assert_eq!(g.exact_operations().len(), 2);
    assert_eq!(
        g.point_group().map(|p| p.key().to_string()),
        Some("11'".to_string())
    );
}

/// A whole group in another order keeps its order: the indices of a site symmetry are the
/// caller's.
#[test]
fn a_whole_group_in_any_order_keeps_its_indices() {
    let ops = CrystalClass::_4Mm.standard_setting().cartesian_operations();
    let mut reversed: Vec<CartesianOp<3>> = ops.to_vec();
    reversed.reverse();
    let g = CartesianGroup::new(&reversed).unwrap();
    assert_eq!(g.exact_operations().len(), 8);
    for (a, b) in g.exact_operations().iter().zip(&reversed) {
        assert!(distance(a.matrix().rows(), b.matrix().rows()) < 1e-15);
    }
    // [100] lies on the mirror normal to y; its site symmetry is the identity (index 7 now) and
    // that mirror.
    let site = g
        .site_symmetry(crate::math::Vector::new([1.0, 0.0, 0.0]))
        .unwrap();
    let forward = CartesianGroup::new(ops).unwrap();
    let site_forward = forward
        .site_symmetry(crate::math::Vector::new([1.0, 0.0, 0.0]))
        .unwrap();
    let mut mapped: Vec<usize> = site_forward.operations.iter().map(|&i| 7 - i).collect();
    mapped.sort_unstable();
    assert_eq!(site.operations, mapped);
}

#[test]
fn directions_at_the_ends_of_the_range_and_the_tolerance_are_answered() {
    let g =
        CartesianGroup::new(CrystalClass::_4Mm.standard_setting().cartesian_operations()).unwrap();
    // An element perpendicular to the direction is no candidate, also just below 1.
    let v = crate::math::Vector::new([0.483_323_018_895_411_96, 0.141_052_312_516_887, 0.0]);
    let near_one = Tolerance::new(1.0 - f64::EPSILON / 2.0).unwrap();
    let site = g.site_symmetry_with(v, near_one).unwrap();
    assert!(site.site.is_finite());
    assert!(
        g.orbit_with(v, near_one)
            .unwrap()
            .iter()
            .all(|e| e.image.is_finite())
    );
    // Huge and subnormal directions; no number is refused.
    for d in [
        [f64::MAX, f64::MAX, f64::MAX],
        [5e-324, 0.0, 0.0],
        [1e-310, 1.0, 0.0],
    ] {
        let s = g.site_symmetry(crate::math::Vector::new(d)).unwrap();
        assert!(s.site.is_finite(), "{d:?}");
    }
    for d in [[f64::NAN, 0.0, 1.0], [f64::INFINITY, 0.0, 0.0]] {
        assert!(matches!(
            g.site_symmetry(crate::math::Vector::new(d)),
            Err(Error::NotFinite { .. })
        ));
    }
    // A tolerance equal to the deviation is accepted.
    let r = turn([1.0, 2.0, 3.0], 0.7);
    let rough = turned(
        CrystalClass::_6OverMmm
            .standard_setting()
            .cartesian_operations(),
        &r,
        6,
    );
    let rough = CartesianGroup::new(&rough).unwrap();
    let at = Tolerance::new(rough.operator_deviation()).unwrap();
    assert!(
        rough
            .site_symmetry_with(crate::math::Vector::new([1.0, 2.0, 3.0]), at)
            .is_ok()
    );
    // The empty list is the group 1, whose one element is the identity.
    let empty: [CartesianOp<3>; 0] = [];
    let one = CartesianGroup::new(&empty).unwrap();
    let site = one
        .site_symmetry(crate::math::Vector::new([0.0, 0.0, 1.0]))
        .unwrap();
    assert_eq!(site.operations, vec![0]);
    assert!(site.is_general && site.multiplicity == 1);
    let orbit = one
        .orbit(crate::math::Vector::new([0.0, 0.0, 1.0]))
        .unwrap();
    assert_eq!(orbit.len(), 1);
    assert_eq!(orbit[0].operations, vec![0]);
}

#[test]
fn the_first_element_of_an_orbit_carries_the_site_symmetry_at_a_large_tolerance() {
    // The direction itself is the first element of its orbit, the first coset that of its site
    // stabiliser: its operations are those of its site symmetry at the same tolerance, [0, 12].
    let g = CartesianGroup::new(
        CrystalClass::Bar43M
            .standard_setting()
            .cartesian_operations(),
    )
    .unwrap();
    for (d, t) in [
        ([-0.875, -0.5, -0.125], 0.3),
        ([-0.875, -0.5, -0.125], 0.5),
        ([-0.875, -0.5, 0.125], 0.3),
    ] {
        let v = crate::math::Vector::new(d);
        let t = Tolerance::new(t).unwrap();
        let site = g.site_symmetry_with(v, t).unwrap();
        let orbit = g.orbit_with(v, t).unwrap();
        assert_eq!(site.operations, [0, 12], "{d:?}");
        assert_eq!(orbit[0].operations, site.operations, "{d:?}");
        assert_eq!(orbit.len(), site.multiplicity);
    }
}

/// The operations of one and two dimensions are described as `classify` describes their integer
/// matrices: the reflection of a line, a rotation of the plane without an axis and with its sense,
/// the reflection of the plane with its normal.
#[test]
fn operations_of_one_and_two_dimensions_are_described() {
    use crate::analysis::{OperationKind, Sense};
    let t = Tolerance::default();
    let line = |x: f64| {
        CartesianOp::new([[x]], NonMagnetic)
            .unwrap()
            .describe_with(t)
            .unwrap()
    };
    assert_eq!(line(1.0).kind, OperationKind::Identity);
    let m = line(-1.0);
    assert_eq!((m.kind, m.n), (OperationKind::Reflection, 2));
    assert_eq!(m.axis.map(|a| *a.components()), Some([1.0]));
    let plane = |rows: [[f64; 2]; 2]| {
        CartesianOp::new(rows, NonMagnetic)
            .unwrap()
            .describe_with(t)
    };
    let four = plane([[0.0, -1.0], [1.0, 0.0]]).unwrap();
    assert_eq!((four.kind, four.n), (OperationKind::Rotation, 4));
    assert_eq!((four.axis, four.sense), (None, Some(Sense::Plus)));
    let minus = plane([[0.0, 1.0], [-1.0, 0.0]]).unwrap();
    assert_eq!(minus.sense, Some(Sense::Minus));
    let two = plane([[-1.0, 0.0], [0.0, -1.0]]).unwrap();
    assert_eq!(
        (two.kind, two.n, two.axis, two.sense),
        (OperationKind::Rotation, 2, None, None)
    );
    // The sixfold rotation rounded to 6 decimals, within the tolerance 10⁻⁵.
    let six = CartesianOp::new([[0.5, -0.866_025], [0.866_025, 0.5]], NonMagnetic)
        .unwrap()
        .describe_with(Tolerance::new(1e-5).unwrap())
        .unwrap();
    assert_eq!((six.n, six.sense), (6, Some(Sense::Plus)));
    // The reflection across the line y = x, its normal along −x + y, named by x − y.
    let mirror = plane([[0.0, 1.0], [1.0, 0.0]]).unwrap();
    assert_eq!(mirror.kind, OperationKind::Reflection);
    let half = 2.0_f64.sqrt() / 2.0;
    let normal = mirror.axis.unwrap();
    assert!((normal[0] - half).abs() < 1e-15 && (normal[1] + half).abs() < 1e-15);
    // A rotation by 72° is none of a crystallographic point group.
    let (s, c) = (std::f64::consts::TAU / 5.0).sin_cos();
    assert!(matches!(
        plane([[c, -s], [s, c]]),
        Err(Error::NotCrystallographic { index: 0, .. })
    ));
}

/// A caller's group of the plane is closed and made exact, and its directions have their site
/// symmetry and orbit; a group of the line too.
#[test]
fn caller_groups_of_one_and_two_dimensions_have_sites_and_orbits() {
    let t = Tolerance::default();
    let four = CartesianOp::new([[0.0, -1.0], [1.0, 0.0]], NonMagnetic).unwrap();
    let mirror = CartesianOp::new([[1.0, 0.0], [0.0, -1.0]], NonMagnetic).unwrap();
    let g = CartesianGroup::new_with(&[four, mirror], t).unwrap();
    assert_eq!(g.exact_operations().len(), 8);
    assert!(g.is_centrosymmetric() && !g.is_enantiomorphic());
    // On the mirror x: two elements, four directions; a general direction: eight.
    let site = g
        .site_symmetry(crate::math::Vector::new([2.0, 1e-9]))
        .unwrap();
    assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    assert_eq!(*site.site.components(), [1.0, 0.0]);
    // A Cartesian group has no lattice: every translation is zero.
    assert_eq!(site.translations, [crate::math::Vector::zero(); 2]);
    let orbit = g.orbit(crate::math::Vector::new([3.0, 1.0])).unwrap();
    assert_eq!(orbit.len(), 8);
    assert!(
        orbit
            .iter()
            .all(|e| (e.image.norm().unwrap() - 1.0).abs() < 1e-15)
    );
    let descriptions = g.describe_operations().unwrap();
    assert_eq!(descriptions.len(), 2);
    // The line: m has two elements, the direction +x is moved to −x.
    let m = CartesianOp::new([[-1.0]], NonMagnetic).unwrap();
    let line = CartesianGroup::new_with(&[m], t).unwrap();
    assert_eq!(line.exact_operations().len(), 2);
    let orbit = line.orbit(crate::math::Vector::new([5.0])).unwrap();
    assert_eq!(
        orbit
            .iter()
            .map(|e| *e.image.components())
            .collect::<Vec<_>>(),
        [[1.0], [-1.0]]
    );
}

/// Orthogonal matrices, and the group made exact and its deviations, of a group without and of one
/// with time reversal, in one and two dimensions.
#[test]
fn orthogonal_matrices_and_exact_groups_of_one_and_two_dimensions() {
    use crate::cartesian::OrthogonalMatrix;
    use crate::op::Magnetic;
    let t = Tolerance::default();
    // One dimension: ±1 are orthogonal, −1 improper; 2 is not orthogonal.
    assert!(!OrthogonalMatrix::new_with([[-1.0]], t).unwrap().is_proper());
    assert!(OrthogonalMatrix::new_with([[1.0]], t).unwrap().is_proper());
    assert!(matches!(
        OrthogonalMatrix::new_with([[2.0]], t),
        Err(Error::NotOrthogonal { .. })
    ));
    // Two dimensions: a mirror is improper, a shear not orthogonal.
    assert!(
        !OrthogonalMatrix::new_with([[1.0, 0.0], [0.0, -1.0]], t)
            .unwrap()
            .is_proper()
    );
    assert!(matches!(
        OrthogonalMatrix::new_with([[1.0, 0.5], [0.0, 1.0]], t),
        Err(Error::NotOrthogonal { .. })
    ));
    // The sixfold rotation rounded to six decimals generates the group 6, made exact: its entries
    // are 0, ±1/2, ±√3/2 and ±1. Its deviation from the operations generated is at least that of
    // the generator, |0.866025 − √3/2| ≈ 4·10⁻⁷, and below the tolerance.
    let six = CartesianOp::new([[0.5, -0.866_025], [0.866_025, 0.5]], NonMagnetic).unwrap();
    let g = CartesianGroup::new_with(&[six], Tolerance::new(1e-5).unwrap()).unwrap();
    let half_root = 3.0_f64.sqrt() / 2.0;
    let allowed = [0.0, 0.5, half_root, 1.0];
    for op in g.exact_operations() {
        assert!(
            op.matrix()
                .rows()
                .iter()
                .flatten()
                .all(|x| allowed.iter().any(|a| (x.abs() - a).abs() < 1e-15)),
            "{op:?}"
        );
    }
    let generator = (0.866_025 - half_root).abs();
    assert!(
        g.max_deviation() >= generator && g.max_deviation() < 1e-5,
        "{}",
        g.max_deviation()
    );
    assert!(g.operator_deviation() >= generator && g.operator_deviation() < 1e-5);
    // The magnetic group 4' of the plane: the identity, 4', its square the rotation 2, and 4'³.
    let four_primed = CartesianOp::new([[0.0, -1.0], [1.0, 0.0]], Magnetic(true)).unwrap();
    let g = CartesianGroup::new_with(&[four_primed], t).unwrap();
    assert_eq!(g.exact_operations().len(), 4);
}

/// A tensor of the plane turned by the fourfold rotation: t′ = R t Rᵀ.
#[test]
fn a_tensor_of_the_plane_is_rotated() {
    use crate::cartesian::OrthogonalMatrix;
    use crate::tensor::IntrinsicSymmetry as Intrinsic;
    use crate::tensor::{Tensor, TensorKind, TensorRank, TensorSpec};
    let spec = TensorSpec::new(TensorRank::Two, TensorKind::Polar, Intrinsic::General).unwrap();
    let t = Tensor::<2>::new(spec, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
    let four = OrthogonalMatrix::new([[0.0, -1.0], [1.0, 0.0]]).unwrap();
    // R t Rᵀ = [[d, −c], [−b, a]] for t = [[a, b], [c, d]].
    assert_eq!(
        t.rotated(&four).unwrap().components(),
        &[4.0, -3.0, -2.0, 1.0]
    );
    assert!(Tensor::<2>::new(spec, vec![1.0; 9]).is_err());
}

/// The orientation and correspondence reproduce the caller's operations from the standard setting
/// in every dimension.
fn check_turned<const N: usize, K: PointGroupKey>(
    caller: &[CartesianOp<N, NonMagnetic>],
    identified: &CartesianIdentified<K, N>,
    catalogue: &[CartesianOp<N, NonMagnetic>],
    tolerance: f64,
) {
    let r = identified.orientation();
    assert!((r.rounded_det() - 1.0).abs() < 1e-9);
    assert!(r.orthogonality_deviation() < 1e-9);
    for (g, &j) in caller.iter().zip(identified.correspondence()) {
        let back = r
            .rounded_mul(catalogue[j].matrix())
            .rounded_mul(&r.transpose());
        assert!(back.max_deviation(g.matrix()) < tolerance, "{identified:?}");
    }
}

/// Each operation turned by `r`, R·C·Rᵀ, and rounded to 6 decimals.
fn turned_by<const N: usize>(
    ops: &[CartesianOp<N, NonMagnetic>],
    r: &Matrix<f64, N>,
) -> Vec<CartesianOp<N, NonMagnetic>> {
    ops.iter()
        .map(|o| {
            let m = r.rounded_mul(o.matrix()).rounded_mul(&r.transpose());
            let m = m.rows().map(|row| row.map(|x| (x * 1e6).round() / 1e6));
            CartesianOp::new(m, NonMagnetic).unwrap()
        })
        .collect()
}

#[test]
fn every_setting_of_every_plane_point_group_is_identified_turned_and_rounded() {
    use crate::catalogue::PlanePointGroup;
    let tolerance = Tolerance::default();
    let rotations = [0.7_f64, 2.9].map(|angle| {
        let (s, c) = angle.sin_cos();
        Matrix::new([[c, -s], [s, c]])
    });
    for &group in PlanePointGroup::ALL {
        let catalogue = group.standard_setting().cartesian_operations();
        for &s in group.settings() {
            let ops = s.cartesian_operations();
            let p = CartesianGroup::new_with(ops, tolerance)
                .unwrap()
                .point_group()
                .unwrap();
            assert_eq!(p.key(), group);
            // The first setting with the same Cartesian operations.
            let found = p.setting().unwrap();
            assert!(found.number() <= s.number());
            assert!(found.cartesian_operations().iter().all(|c| {
                ops.iter()
                    .any(|o| o.matrix().max_deviation(c.matrix()) < 1e-15)
            }));
            check_turned(ops, &p, catalogue, 1e-9);
            let reflects = ops.iter().any(|o| o.matrix().rounded_det() < 0.0);
            for r in &rotations {
                let rough = turned_by(ops, r);
                let p = CartesianGroup::new_with(&rough, tolerance)
                    .unwrap()
                    .point_group()
                    .unwrap();
                assert_eq!(p.key(), group, "{s:?}");
                // The rotations of the plane commute: a group without reflections keeps its
                // setting when turned.
                assert_eq!(p.setting().is_none(), reflects, "{s:?}");
                check_turned(&rough, &p, catalogue, tolerance.value());
            }
        }
    }
}

#[test]
fn the_point_groups_of_one_dimension_are_identified() {
    use crate::catalogue::LinePointGroup;
    for &group in LinePointGroup::ALL {
        let ops = group.standard_setting().cartesian_operations();
        let p = CartesianGroup::new(ops).unwrap().point_group().unwrap();
        assert_eq!(p.key(), group);
        assert_eq!(p.setting(), Some(group.standard_setting()));
        assert_eq!(p.orientation(), &Matrix::identity());
        let expected: Vec<usize> = (0..ops.len()).collect();
        assert_eq!(p.correspondence(), &expected[..]);
    }
    // The reflection of the line, a little off.
    let m = CartesianOp::new([[-1.0 + 1e-12]], NonMagnetic).unwrap();
    let p = CartesianGroup::new(&[m]).unwrap().point_group().unwrap();
    assert_eq!(p.key(), LinePointGroup::M);
    assert_eq!(p.correspondence(), &[1]);
}

#[test]
fn a_cartesian_group_has_the_predicates_of_its_point_group_in_every_dimension() {
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    fn same<const N: usize, T: TimeReversal>(ops: &[CartesianOp<N, T>], key: [bool; 3], at: &str) {
        let g = CartesianGroup::new(ops).unwrap();
        let found = [g.is_centrosymmetric(), g.is_polar(), g.is_enantiomorphic()];
        assert_eq!(found, key, "{at}");
    }
    for &g in LinePointGroup::ALL {
        let key = [g.is_centrosymmetric(), g.is_polar(), g.is_enantiomorphic()];
        same(
            g.standard_setting().cartesian_operations(),
            key,
            &format!("{g:?}"),
        );
    }
    let (s, c) = 0.7_f64.sin_cos();
    let turn_plane = Matrix::new([[c, -s], [s, c]]);
    for &g in PlanePointGroup::ALL {
        let key = [g.is_centrosymmetric(), g.is_polar(), g.is_enantiomorphic()];
        let ops = g.standard_setting().cartesian_operations();
        same(&turned_by(ops, &turn_plane), key, &format!("{g:?}"));
    }
    let r = turn([-2.0, 1.0, 5.0], 2.1);
    for &g in CrystalClass::ALL {
        let key = [g.is_centrosymmetric(), g.is_polar(), g.is_enantiomorphic()];
        let ops = g.standard_setting().cartesian_operations();
        same(&turned(ops, &r, 12), key, &format!("{g:?}"));
    }
    // Time reversal changes no polar vector and no handedness; the inversion counts only without
    // it (m'm'm' holds −1' and is not centrosymmetric).
    for &g in MagneticPointGroup::ALL {
        let key = [g.is_centrosymmetric(), g.is_polar(), g.is_enantiomorphic()];
        let ops = g.standard_setting().cartesian_operations();
        same(&turned(ops, &r, 12), key, &format!("{g:?}"));
    }
}

/// The groups of a family are told apart by how often each combination of determinant, trace and
/// time reversal occurs, which identification relies on.
#[test]
fn the_signatures_of_the_groups_of_each_family_differ() {
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    use crate::op::PointOp;
    fn distinct<K: PointGroupKey<Operation = PointOp<N, T>>, const N: usize, T: TimeReversal>()
    -> usize {
        let signatures: Vec<Vec<(i64, i64, bool)>> = K::ALL
            .iter()
            .map(|&k| {
                let mut s: Vec<_> = crate::catalogue::Setting::operations(K::settings_of(k)[0])
                    .iter()
                    .map(|op| {
                        let w = op.linear_part();
                        (w.det().unwrap(), w.trace().unwrap(), op.has_time_reversal())
                    })
                    .collect();
                s.sort_unstable();
                s
            })
            .collect();
        for (i, a) in signatures.iter().enumerate() {
            assert!(
                signatures[i + 1..].iter().all(|b| a != b),
                "{:?}",
                K::ALL[i]
            );
        }
        signatures.len()
    }
    assert_eq!(distinct::<LinePointGroup, 1, NonMagnetic>(), 2);
    assert_eq!(distinct::<PlanePointGroup, 2, NonMagnetic>(), 10);
    assert_eq!(distinct::<CrystalClass, 3, NonMagnetic>(), 32);
    assert_eq!(distinct::<MagneticPointGroup, 3, Magnetic>(), 122);
}

/// The figures of the construction of a group made exact and of its identification, the largest
/// over the groups measured.
#[derive(Debug, Default)]
struct Margins {
    passes: usize,
    root_passes: usize,
    /// The largest change of an entry by setting it to an exact value, for exact input.
    snapped: f64,
    orthogonality: f64,
    closure: f64,
    /// The largest deviation of a power of an element at its order from the identity.
    drift: f64,
    /// The largest deviation of an operation of the standard setting, turned by the orientation
    /// found, from the element of the group made exact that it corresponds to.
    orientation: f64,
    /// The largest deviation of the axis of such an operation, turned, from the axis of its
    /// element, up to sign: the error of the dot products of axes.
    axes: f64,
    /// The most sweeps of Jacobi rotations for the deviation of an operation of the caller.
    sweeps: usize,
    /// The largest deviation of the trace of the rotation part of an operation of the caller, an
    /// element of the closure and an element of the group made exact from that of a rotation of
    /// order 1 to 6, over the window it is checked in: N times the tolerance, the distance of
    /// near copies and `EXACT_GROUP_MATCH`.
    orders: [f64; 3],
}

/// How far the trace of the rotation part of `m` lies from that of a rotation of order 1 to 6.
fn order_deviation<const N: usize>(m: &Matrix<f64, N>) -> f64 {
    match super::operation::check_crystallographic_order(m, None, 0.0) {
        Ok(()) => 0.0,
        Err(Error::NotCrystallographicOrder { deviation, .. }) => deviation,
        Err(other) => panic!("{other:?}"),
    }
}

impl Margins {
    /// Measures one list, a whole group, and its identification as `key`, whose standard setting
    /// has the operations `catalogue`.
    fn measure<const N: usize, T, K>(
        &mut self,
        ops: &[CartesianOp<N, T>],
        exact_input: bool,
        tolerance: f64,
        key: K,
        catalogue: &[CartesianOp<N, T>],
    ) where
        T: crate::catalogue::point_group::family::PointGroups<N, Key = K>,
        K: PointGroupKey + super::sites::family::CartesianFrame<N, T>,
    {
        self.construct(ops, exact_input, tolerance);
        let group = CartesianGroup::new_with(ops, Tolerance::new(tolerance).unwrap()).unwrap();
        let found = group.point_group().unwrap();
        assert_eq!(found.key(), key);
        let r = found.orientation();
        let exact = group.exact_operations();
        assert_eq!(exact.len(), ops.len());
        for (g, &j) in exact.iter().zip(found.correspondence()) {
            let turned = r
                .rounded_mul(catalogue[j].matrix())
                .rounded_mul(&r.transpose());
            self.orientation = self.orientation.max(turned.max_deviation(g.matrix()));
            let axis =
                |op: &CartesianOp<N, T>, n| super::group::axis_of(op, n).map(|a| a.direction);
            if let (Some(a), Some(c)) = (axis(g, exact.len()), axis(&catalogue[j], exact.len())) {
                let c = r.rounded_apply(&c);
                let deviation =
                    |v: Vector<f64, N>| (0..N).fold(0.0_f64, |d, i| d.max((a[i] - v[i]).abs()));
                self.axes = self.axes.max(deviation(c).min(deviation(-c)));
            }
        }
    }

    /// Measures the construction of the group made exact of one list.
    fn construct<const N: usize, T: TimeReversal>(
        &mut self,
        ops: &[CartesianOp<N, T>],
        exact_input: bool,
        tolerance: f64,
    ) {
        let closed = super::exact_group::close(ops, tolerance).unwrap();
        let made = super::exact_group::make_exact(ops, &closed, tolerance).unwrap();
        #[allow(clippy::cast_precision_loss)]
        let dimension = N as f64;
        let near = (crate::tolerances::NEAR_COPIES_FACTOR * tolerance)
            .min(crate::tolerances::HALF_LEAST_DISTANCE);
        let windows = [
            (ops, dimension * tolerance),
            (closed.as_slice(), dimension * near),
            (
                made.operations.as_slice(),
                dimension * crate::tolerances::EXACT_GROUP_MATCH,
            ),
        ];
        for (k, (list, window)) in windows.into_iter().enumerate() {
            for op in list {
                self.orders[k] = self.orders[k].max(order_deviation(op.matrix()) / window);
            }
        }
        let m = made.measures;
        assert!(m.nearest_table, "{ops:?}");
        self.passes = self.passes.max(m.passes);
        self.root_passes = self.root_passes.max(m.root_passes);
        if exact_input {
            self.snapped = self.snapped.max(m.snapped);
        }
        self.orthogonality = self.orthogonality.max(m.orthogonality);
        self.closure = self.closure.max(m.closure);
        let identity = Matrix::identity();
        for op in &made.operations {
            let order = super::operation::order_of(op.matrix(), made.operations.len()).unwrap();
            let mut power = *op.matrix();
            for _ in 1..order {
                power = power.rounded_mul(op.matrix());
            }
            self.drift = self.drift.max(power.max_deviation(&identity));
        }
        // The operator norm of the deviation of each operation of the list from its element.
        for op in ops {
            let (_, sweeps) = made
                .operations
                .iter()
                .filter(|g| g.time_reversal() == op.time_reversal())
                .map(|g| op.matrix().rounded_sub(g.matrix()))
                .min_by(|a, b| {
                    let zero = Matrix::zero();
                    a.max_deviation(&zero).total_cmp(&b.max_deviation(&zero))
                })
                .unwrap()
                .operator_norm_and_sweeps();
            self.sweeps = self.sweeps.max(sweeps);
        }
    }
}

/// Pseudo-random numbers in [0, 1), the same in every run.
pub(crate) fn uniform() -> impl FnMut() -> f64 {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (state >> 11) as f64 / (1_u64 << 53) as f64;
        x
    }
}

/// The operations turned by `r`, R·C·Rᵀ, rounded to `decimals` unless that is `None`.
pub(crate) fn turned_rounded<const N: usize, T: TimeReversal>(
    ops: &[CartesianOp<N, T>],
    r: &Matrix<f64, N>,
    decimals: Option<i32>,
) -> Vec<CartesianOp<N, T>> {
    ops.iter()
        .map(|o| {
            let m = r.rounded_mul(o.matrix()).rounded_mul(&r.transpose());
            let m = decimals.map_or(m, |d| {
                let f = 10f64.powi(d);
                m.map(|x| (x * f).round() / f)
            });
            CartesianOp::new(m, o.time_reversal()).unwrap()
        })
        .collect()
}

/// Generators of the icosahedral group with time reversal, of 240 elements: a fivefold and a
/// threefold rotation, the inversion and time reversal.
fn icosahedral_generators() -> [CartesianOp<3, Magnetic>; 4] {
    let phi = f64::midpoint(1.0, 5f64.sqrt());
    [
        CartesianOp::new(
            turn([0.0, 1.0, phi], std::f64::consts::TAU / 5.0),
            Magnetic(false),
        )
        .unwrap(),
        CartesianOp::new(
            turn([1.0, 1.0, 1.0], std::f64::consts::TAU / 3.0),
            Magnetic(false),
        )
        .unwrap(),
        CartesianOp::new(
            [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
            Magnetic(false),
        )
        .unwrap(),
        CartesianOp::new(IDENTITY, Magnetic(true)).unwrap(),
    ]
}

#[test]
fn the_thresholds_of_a_group_made_exact_have_their_margins() {
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    use crate::tolerances::{
        EXACT_GROUP_MATCH, EXACT_GROUP_PASSES, EXACT_GROUP_RESIDUAL, EXACT_GROUP_SNAP,
        JACOBI_SWEEPS, ORIENTATION_MATCH,
    };
    // Every setting of every point group of one, two and three dimensions, the magnetic point
    // groups included, and the icosahedral group with time reversal, whole and from its
    // generators, in their own orientation and six random ones: exact, rounded to six decimals at
    // EPSILON and to four at 10⁻³.
    let mut next = uniform();
    let space: Vec<Matrix<f64, 3>> = std::iter::once(Matrix::identity())
        .chain((0..6).map(|_| {
            let axis = [next() - 0.5, next() - 0.5, next() - 0.5];
            Matrix::new(turn(axis, std::f64::consts::TAU * next()))
        }))
        .collect();
    let plane: Vec<Matrix<f64, 2>> = std::iter::once(Matrix::identity())
        .chain((0..6).map(|_| {
            let (s, c) = (std::f64::consts::TAU * next()).sin_cos();
            Matrix::new([[c, -s], [s, c]])
        }))
        .collect();
    let generators = icosahedral_generators();
    let icosahedral = CartesianGroup::new(&generators).unwrap();
    assert_eq!(icosahedral.exact_operations().len(), 240);
    let roundings = [(None, 1e-9), (Some(6), 1e-5), (Some(4), 1e-3)];
    let mut m = Margins::default();
    for (decimals, tolerance) in roundings {
        for &class in CrystalClass::ALL {
            let catalogue = class.standard_setting().cartesian_operations();
            for s in class.settings() {
                for r in &space {
                    let ops = turned_rounded(s.cartesian_operations(), r, decimals);
                    m.measure(&ops, decimals.is_none(), tolerance, class, catalogue);
                }
            }
        }
        for &group in MagneticPointGroup::ALL {
            let catalogue = group.standard_setting().cartesian_operations();
            for s in group.settings() {
                for r in &space {
                    let ops = turned_rounded(s.cartesian_operations(), r, decimals);
                    m.measure(&ops, decimals.is_none(), tolerance, group, catalogue);
                }
            }
        }
        // The whole group, and its generators, whose closure takes products of up to 240
        // factors.
        for r in &space {
            m.construct(
                &turned_rounded(icosahedral.exact_operations(), r, decimals),
                decimals.is_none(),
                tolerance,
            );
            m.construct(
                &turned_rounded(&generators, r, decimals),
                decimals.is_none(),
                tolerance,
            );
        }
        for &group in PlanePointGroup::ALL {
            let catalogue = group.standard_setting().cartesian_operations();
            for s in group.settings() {
                for r in &plane {
                    let ops = turned_rounded(s.cartesian_operations(), r, decimals);
                    m.measure(&ops, decimals.is_none(), tolerance, group, catalogue);
                }
            }
        }
        for &group in LinePointGroup::ALL {
            let catalogue = group.standard_setting().cartesian_operations();
            m.measure(catalogue, decimals.is_none(), tolerance, group, catalogue);
        }
    }
    eprintln!("{m:?}");
    // The conventions of the crate, far from what the catalogue needs.
    assert!(m.passes <= EXACT_GROUP_PASSES / 4, "{m:?}");
    assert!(m.root_passes <= EXACT_GROUP_PASSES / 4, "{m:?}");
    assert!(m.snapped <= EXACT_GROUP_SNAP / 100.0, "{m:?}");
    assert!(
        m.orthogonality.max(m.closure) <= EXACT_GROUP_RESIDUAL / 1000.0,
        "{m:?}"
    );
    assert!(
        m.orientation.max(m.axes) <= ORIENTATION_MATCH / 1000.0,
        "{m:?}"
    );
    assert!(m.sweeps <= JACOBI_SWEEPS / 4, "{m:?}");
    // The derived bound holds: the drift of the powers stays far below it.
    assert!(m.drift <= EXACT_GROUP_MATCH / 1000.0, "{m:?}");
    // The orders of the rotations are told within their windows with a wide margin.
    assert!(m.orders[0] <= 0.25, "{m:?}");
    assert!(m.orders[1] <= 0.1, "{m:?}");
    assert!(m.orders[2] <= 1e-6, "{m:?}");
}

/// A rotation of the plane by `degrees`.
fn plane_turn(degrees: f64) -> CartesianOp<2, NonMagnetic> {
    let (s, c) = degrees.to_radians().sin_cos();
    CartesianOp::new([[c, -s], [s, c]], NonMagnetic).unwrap()
}

/// A reflection of the plane in the line at `degrees` to x.
fn plane_mirror(degrees: f64) -> CartesianOp<2, NonMagnetic> {
    let (s, c) = (2.0 * degrees).to_radians().sin_cos();
    CartesianOp::new([[c, s], [s, -c]], NonMagnetic).unwrap()
}

/// A rotation of space by `degrees` about [1, 2, 3], and its product with the inversion.
fn space_turns(degrees: f64) -> (CartesianOp<3, NonMagnetic>, CartesianOp<3, NonMagnetic>) {
    let r = turn([1.0, 2.0, 3.0], degrees.to_radians());
    (
        CartesianOp::new(r, NonMagnetic).unwrap(),
        CartesianOp::new(r.map(|row| row.map(|x| -x)), NonMagnetic).unwrap(),
    )
}

/// The groups with one fivefold axis, along z: the rotation part of the product of the fivefold
/// rotation and the reflection in the plane normal to it has order 10.
#[test]
fn a_group_with_a_fivefold_axis_has_no_mirror_plane_normal_to_it() {
    let diagonal = |[x, y, z]: [f64; 3]| [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]];
    let five = turn([0.0, 0.0, 1.0], std::f64::consts::TAU / 5.0);
    let (inversion, two) = (diagonal([-1.0; 3]), diagonal([1.0, -1.0, -1.0]));
    let (vertical, normal) = (diagonal([-1.0, 1.0, 1.0]), diagonal([1.0, 1.0, -1.0]));
    let order = |generators: &[[[f64; 3]; 3]]| {
        let ops: Vec<_> = generators
            .iter()
            .map(|&m| CartesianOp::new(m, NonMagnetic).unwrap())
            .collect();
        CartesianGroup::new(&ops).map(|g| g.exact_operations().len())
    };
    assert_eq!(order(&[five]), Ok(5), "C5");
    assert_eq!(order(&[five, vertical]), Ok(10), "C5v");
    assert_eq!(order(&[five, two]), Ok(10), "D5");
    assert_eq!(order(&[five, inversion]), Ok(10), "S10");
    assert_eq!(order(&[five, inversion, two]), Ok(20), "D5d");
    for (name, generators) in [
        ("C5h", vec![five, normal]),
        ("D5h", vec![five, normal, two]),
    ] {
        assert!(
            matches!(
                order(&generators),
                Err(Error::NotCrystallographicOrder { index: None, .. })
            ),
            "{name}"
        );
    }
}

#[test]
fn a_cartesian_group_has_rotations_of_order_one_to_six_only() {
    let t = |v: f64| Tolerance::new(v).unwrap();
    // The orders 1 to 6 in the plane and in space, 5 as in the icosahedral groups.
    for n in 1_u32..=6 {
        let angle = 360.0 / f64::from(n);
        assert_eq!(
            CartesianGroup::new(&[plane_turn(angle)]).map(|g| g.exact_operations().len()),
            Ok(n as usize),
            "{n}"
        );
        let (rotation, rotoinversion) = space_turns(angle);
        assert_eq!(
            CartesianGroup::new(&[rotation, rotoinversion]).map(|g| g.exact_operations().len()),
            Ok(2 * n as usize),
            "{n}"
        );
    }
    // A rotation of order 7 or 13, proper or combined with the inversion, is refused as itself.
    for n in [7_u32, 13] {
        let angle = 360.0 / f64::from(n);
        assert!(
            matches!(
                CartesianGroup::new(&[plane_turn(angle)]),
                Err(Error::NotCrystallographicOrder { index: Some(0), .. })
            ),
            "{n}"
        );
        let identity = CartesianOp::new(Matrix::<f64, 3>::identity(), NonMagnetic).unwrap();
        assert!(
            matches!(
                CartesianGroup::new(&[identity, space_turns(angle).1]),
                Err(Error::NotCrystallographicOrder { index: Some(1), .. })
            ),
            "{n}"
        );
        // At a tolerance of 0.03 the operation is still told by itself.
        assert!(
            matches!(
                CartesianGroup::new_with(&[plane_turn(angle)], t(0.03)),
                Err(Error::NotCrystallographicOrder { index: Some(0), .. })
            ),
            "{n}"
        );
    }
    // Two reflections whose lines meet at 360°/14 generate a rotation of order 7: refused as an
    // element of the group, in the closure at the default tolerance, and at one of 0.03, where
    // the traces of the elements of the closure lie within its window, in the group made exact.
    for tolerance in [1e-5, 0.03] {
        assert!(
            matches!(
                CartesianGroup::new_with(
                    &[plane_mirror(0.0), plane_mirror(180.0 / 7.0)],
                    t(tolerance)
                ),
                Err(Error::NotCrystallographicOrder { index: None, .. })
            ),
            "{tolerance}"
        );
    }
    // Two reflections at 36° generate the fivefold group 5m.
    assert_eq!(
        CartesianGroup::new(&[plane_mirror(0.0), plane_mirror(36.0)])
            .map(|g| g.exact_operations().len()),
        Ok(10)
    );
    // The closure stops at the first element of another order rather than at the largest order
    // of a group: two reflections at 1° at the default tolerance (their product turns by 2°), a
    // rotation by 1° at 10⁻³ (from 9° on the trace leaves the window of the closure).
    assert!(matches!(
        CartesianGroup::new(&[plane_mirror(0.0), plane_mirror(1.0)]),
        Err(Error::NotCrystallographicOrder { index: None, .. })
    ));
    assert!(matches!(
        CartesianGroup::new_with(&[plane_turn(1.0)], t(1e-3)),
        Err(Error::NotCrystallographicOrder { index: None, .. })
    ));
    // A rotation by 3·10⁻⁵, three times the default tolerance, has powers whose traces stay within
    // the window of the closure up to the largest order of a group: refused as that.
    let tiny = 3e-5_f64.to_degrees();
    assert_eq!(
        CartesianGroup::new(&[plane_turn(tiny)]).map(|g| g.exact_operations().len()),
        Err(Error::OrderExceeded {
            operation: "CartesianGroup::new",
            bound: 240
        })
    );
    assert_eq!(
        CartesianGroup::new(&[space_turns(tiny).0]).map(|g| g.exact_operations().len()),
        Err(Error::OrderExceeded {
            operation: "CartesianGroup::new",
            bound: 240
        })
    );
}

#[test]
fn a_rotation_of_order_four_turned_a_little_further_is_one_within_the_tolerance_only() {
    // Turned by 10⁻⁴ beyond 90°, the trace lies about 2·10⁻⁴ from that of the quarter turn: within
    // N times a tolerance of 10⁻³, whose closure takes its fourth power for the identity, and not
    // within N times 10⁻⁵.
    let t = |v: f64| Tolerance::new(v).unwrap();
    let angle = 90.0 + 1e-4_f64.to_degrees();
    let (rotation, _) = space_turns(angle);
    assert_eq!(
        CartesianGroup::new_with(&[plane_turn(angle)], t(1e-3)).map(|g| g.exact_operations().len()),
        Ok(4)
    );
    assert_eq!(
        CartesianGroup::new_with(&[rotation], t(1e-3)).map(|g| g.exact_operations().len()),
        Ok(4)
    );
    assert!(matches!(
        CartesianGroup::new_with(&[plane_turn(angle)], t(1e-5)),
        Err(Error::NotCrystallographicOrder { index: Some(0), .. })
    ));
    assert!(matches!(
        CartesianGroup::new_with(&[rotation], t(1e-5)),
        Err(Error::NotCrystallographicOrder { index: Some(0), .. })
    ));
}

#[test]
fn an_operation_of_another_order_is_named_by_its_index_at_a_large_tolerance() {
    // A rotation by 45° in space at 0.2: its trace lies within N times the tolerance of that of a
    // rotation of order 1 to 6, so that only the group made exact refuses it, by the operation of
    // the caller whose counterpart it is.
    let (rotation, _) = space_turns(45.0);
    assert!(matches!(
        CartesianGroup::new_with(&[rotation], Tolerance::new(0.2).unwrap()),
        Err(Error::NotCrystallographicOrder { index: Some(0), .. })
    ));
}

#[test]
fn a_product_far_from_its_entry_of_the_derived_table_is_unsettled() {
    // C4 in the plane with R² = −0.8·I: each product with the generator R lies 0.2 or less from
    // an element, within half the least distance √2/6 ≈ 0.236, but R²·R² = 0.64·I, whose entry
    // derived as (R²·R)·R is I, lies 0.36 from it.
    let op = |m: [[f64; 2]; 2]| CartesianOp::new(m, NonMagnetic).unwrap();
    let ops = [
        op([[1.0, 0.0], [0.0, 1.0]]),
        op([[0.0, -1.0], [1.0, 0.0]]),
        op([[-0.8, 0.0], [0.0, -0.8]]),
        op([[0.0, 1.0], [-1.0, 0.0]]),
    ];
    assert!(matches!(
        super::exact_group::make_exact(&ops, &ops, 1e-3),
        Err(Error::NoGroupWithin {
            tolerance_defect: ToleranceDefect::Unsettled,
            ..
        })
    ));
}

/// The Cartesian group of a setting, its operations taken as their own group made exact, and the
/// group [`CartesianGroup::new`] makes of them: the same elements, bit for bit, in the same order,
/// the same counterparts of the operations and the same deviations.
fn same_as_new<const N: usize, T: TimeReversal>(g: &CartesianGroup<N, T>, name: &str) {
    // Made within the default tolerance, which `new` uses.
    assert_eq!(g.tolerance(), Tolerance::default(), "{name}");
    let made = CartesianGroup::new(g.operations()).unwrap();
    let bits = |ops: &[CartesianOp<N, T>]| -> Vec<(Vec<u64>, T)> {
        ops.iter()
            .map(|op| {
                let m = op.matrix().rows();
                (
                    m.iter().flatten().map(|x| x.to_bits()).collect(),
                    op.time_reversal(),
                )
            })
            .collect()
    };
    assert_eq!(
        bits(g.exact_operations()),
        bits(made.exact_operations()),
        "{name}"
    );
    assert_eq!(bits(g.exact_operations()), bits(g.operations()), "{name}");
    assert_eq!(g.counterparts(), made.counterparts(), "{name}");
    assert_eq!(
        g.max_deviation().to_bits(),
        made.max_deviation().to_bits(),
        "{name}"
    );
    assert_eq!(
        g.operator_deviation().to_bits(),
        made.operator_deviation().to_bits(),
        "{name}"
    );
}

#[test]
fn the_cartesian_group_of_a_setting_is_its_operations_made_exact_unchanged() {
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            same_as_new(s.cartesian_group::<3, Magnetic>(), &format!("{s:?}"));
        }
    }
    for &group in CrystalClass::ALL {
        for &s in group.settings() {
            same_as_new(s.cartesian_group::<3, NonMagnetic>(), &format!("{s:?}"));
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            same_as_new(s.cartesian_group::<2, NonMagnetic>(), &format!("{s:?}"));
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            same_as_new(s.cartesian_group::<1, NonMagnetic>(), &format!("{s:?}"));
        }
    }
}

#[test]
fn the_point_group_of_a_magnetic_cartesian_site_keeps_its_time_reversal() {
    // The setting m'm'm: the direction along c is fixed by 2 and the two primed mirrors, m'm'2.
    let s: crate::Setting<MagneticPointGroup> = "m'm'm".parse().unwrap();
    let group = s.cartesian_group::<3, Magnetic>();
    let mut site = group.site_symmetry(Vector::new([0.0, 0.0, 1.0])).unwrap();
    let found = site
        .point_group()
        .unwrap()
        .expect("a crystallographic group");
    let expected: MagneticPointGroup = "m'm'2".parse().unwrap();
    assert_eq!(found.key(), expected);
    assert_eq!(found.setting(), Some(expected.standard_setting()));
    // A group a caller edits is taken as the group its operations generate, and refused where
    // `CartesianGroup::new` refuses them: here a matrix that is not orthogonal.
    let _ = site.group.remove(0);
    let again = site
        .point_group()
        .unwrap()
        .expect("a crystallographic group");
    assert_eq!(again.key(), expected);
    site.group[0] = CartesianOp::new(
        Matrix::new([[2.0, 0.0, 0.0], IDENTITY[1], IDENTITY[2]]),
        Magnetic(false),
    )
    .unwrap();
    assert!(matches!(
        site.point_group(),
        Err(Error::NotOrthogonal { .. })
    ));
}

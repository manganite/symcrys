//! Every operation of every setting has a description, whose axis is fixed by it and whose sense
//! turns as its name says; in the plane it is the description without symmetry directions.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup, PlanePointGroup};

#[test]
fn every_operation_is_described_with_an_axis_it_keeps() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let described = s.describe_operations();
            assert_eq!(described.len(), s.operations().len(), "{group:?}");
            for (d, op) in described.iter().zip(s.operations()) {
                assert_eq!(d.reverses_time, op.reverses_time());
                if let Some(axis) = d.axis {
                    assert!(axis.0.iter().any(|&x| x > 0), "{group:?} {d:?}");
                    let w = op.linear_part();
                    let rotation = if w.det() == Ok(1) {
                        *w
                    } else {
                        w.checked_neg().unwrap()
                    };
                    let image: [i64; 3] = std::array::from_fn(|i| {
                        (0..3).map(|k| rotation.rows()[i][k] * axis.0[k]).sum()
                    });
                    assert_eq!(image, axis.0, "{group:?} {d:?}");
                }
            }
        }
    }
}

#[test]
fn every_operation_of_the_plane_is_described_along_a_symmetry_direction_as_without_one() {
    // Along the symmetry directions of its setting, the normal of a reflection is the vector that
    // describe_point gives without them: the shortest one with its first non-zero component
    // positive.
    let mut counted = 0;
    for &p in PlanePointGroup::ALL {
        for &s in p.settings() {
            let described = s.describe_operations();
            assert_eq!(described.len(), s.operations().len(), "{p:?}");
            for (d, op) in described.iter().zip(s.operations()) {
                assert_eq!(*d, describe_point(op.linear_part()).unwrap(), "{p:?} {d:?}");
            }
            counted += described.len();
        }
    }
    assert_eq!(counted, 56);
}

#[test]
fn the_fourfold_rotation_about_c_is_positive_and_its_inverse_negative() {
    let s = CrystalClass::_4.default_setting();
    let d = s.describe_operations();
    // ITA's general position of 4: x,y,z; -x,-y,z; -y,x,z (4+); y,-x,z (4-).
    assert_eq!(d[2].sense, Some(Sense::Plus));
    assert_eq!(d[3].sense, Some(Sense::Minus));
    assert_eq!(d[2].axis, Some(Uvw([0, 0, 1])));
}

#[test]
fn a_point_operation_is_described_in_one_two_and_three_dimensions() {
    let line = describe_point(&Matrix::new([[-1]])).unwrap();
    assert_eq!(
        (line.kind, line.n, line.axis, line.sense),
        (OperationKind::Reflection, 2, Some(Uvw([1])), None)
    );
    let plane = describe_point(&Matrix::new([[0, -1], [1, 0]])).unwrap();
    assert_eq!(
        (plane.kind, plane.n, plane.axis, plane.sense),
        (OperationKind::Rotation, 4, None, Some(Sense::Plus))
    );
    // −y, x, z is 4⁺ about [001] (ITA 2016 Table 1.4.2.1, p. 52).
    let space = describe_point(&Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]])).unwrap();
    assert_eq!(
        (space.kind, space.n, space.axis, space.sense),
        (
            OperationKind::Rotation,
            4,
            Some(Uvw([0, 0, 1])),
            Some(Sense::Plus)
        )
    );
    assert!(describe_point(&Matrix::new([[1, 1], [0, 1]])).is_err());
}

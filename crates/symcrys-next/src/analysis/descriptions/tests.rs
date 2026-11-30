//! Every operation of every setting has a description, whose axis is fixed by it and whose sense
//! turns as its name says.

use super::*;
use crate::catalogue::CatalogueKey;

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
                    let rotation = op.rotation_part().unwrap();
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
fn the_fourfold_rotation_about_c_is_positive_and_its_inverse_negative() {
    let s = CrystalClass::_4.default_setting();
    let d = s.describe_operations();
    // ITA's general position of 4: x,y,z; -x,-y,z; -y,x,z (4+); y,-x,z (4-).
    assert_eq!(d[2].sense, Some(Sense::Plus));
    assert_eq!(d[3].sense, Some(Sense::Minus));
    assert_eq!(d[2].axis, Some(Uvw([0, 0, 1])));
}

//! Every setting of every magnetic point group: the same operations, generators and properties as
//! the current crate, operations that form a group with their generators, and the operations of
//! the setting of the class in the same order.

use symcrys::SettingOptions;
use symcrys::magnetic::{MagneticPointGroupKey, PointGroupType};
use symcrys_next::catalogue::{
    BlackWhitePointGroup, CatalogueKey, CrystalClass, LatticeAxes, MagneticPointGroup,
};
use symcrys_next::lattice::UniqueAxis;
use symcrys_next::op::{Magnetic, PointOp};

fn old_key(group: MagneticPointGroup) -> MagneticPointGroupKey {
    symcrys::magnetic::MAGNETIC_POINT_GROUP_KEYS[group.ordinal()]
}

fn old_class(class: CrystalClass) -> symcrys::PointGroupKey {
    symcrys::POINT_GROUP_KEYS[class.ordinal()]
}

fn with_time_reversal(ops: &[PointOp<3, Magnetic>]) -> Vec<([[i64; 3]; 3], bool)> {
    ops.iter()
        .map(|op| (*op.linear_part().rows(), op.reverses_time()))
        .collect()
}

#[test]
fn every_setting_agrees_with_the_current_crate() {
    for &group in MagneticPointGroup::ALL {
        let key = old_key(group);
        let old_settings = symcrys::magnetic::settings(key);
        assert_eq!(group.settings().len(), old_settings.len(), "{group:?}");
        for (setting, old) in group.settings().iter().zip(&old_settings) {
            assert_eq!(setting.index(), old.index, "{group:?}");
            assert_eq!(setting.is_default(), old.is_default, "{group:?}");
            let unique_axis = old.unique_axis.map(|a| match a {
                symcrys::UniqueAxis::A => UniqueAxis::A,
                symcrys::UniqueAxis::B => UniqueAxis::B,
                symcrys::UniqueAxis::C => UniqueAxis::C,
            });
            assert_eq!(setting.unique_axis(), unique_axis, "{group:?}");
            let axes = old.axes.map(|a| match a {
                symcrys::LatticeAxes::Hexagonal => LatticeAxes::Hexagonal,
                symcrys::LatticeAxes::Rhombohedral => LatticeAxes::Rhombohedral,
            });
            assert_eq!(setting.axes(), axes, "{group:?}");
            let options = SettingOptions::new().with_index(old.index);
            let old_ops: Vec<_> = symcrys::magnetic::operations_with(key, &options)
                .unwrap()
                .iter()
                .map(|op| (op.matrix, op.time_reversal))
                .collect();
            assert_eq!(
                with_time_reversal(setting.operations()),
                old_ops,
                "{group:?} {}",
                old.index
            );
            let old_generators: Vec<_> = symcrys::magnetic::generators_with(key, &options)
                .unwrap()
                .iter()
                .map(|op| (op.matrix, op.time_reversal))
                .collect();
            assert_eq!(
                with_time_reversal(setting.generators()),
                old_generators,
                "{group:?} {}",
                old.index
            );
        }
        let old = symcrys::magnetic::point_group(key);
        let kind = match group {
            MagneticPointGroup::White(_) => PointGroupType::I,
            MagneticPointGroup::Grey(_) => PointGroupType::II,
            MagneticPointGroup::BlackWhite(_) => PointGroupType::III,
        };
        assert_eq!(kind, old.group_type, "{group:?}");
        assert_eq!(old_class(group.crystal_class()), old.crystal_class);
        assert_eq!(group.order(), old.order, "{group:?}");
        assert_eq!(group.is_centrosymmetric(), old.centrosymmetric, "{group:?}");
        assert_eq!(group.is_polar(), old.polar, "{group:?}");
        assert_eq!(group.is_enantiomorphic(), old.enantiomorphic, "{group:?}");
        assert_eq!(old_class(group.laue_class()), old.laue_class, "{group:?}");
    }
}

#[test]
fn every_setting_is_a_group_with_the_operations_of_its_class_setting() {
    for &group in MagneticPointGroup::ALL {
        let class = group.crystal_class();
        for setting in group.settings() {
            let ops = setting.operations();
            let class_ops = setting.class_setting().operations();
            assert_eq!(setting.class_setting().key(), class, "{group:?}");
            assert_eq!(ops.len(), group.order(), "{group:?}");
            assert_eq!(ops[0], PointOp::identity(), "{group:?}");
            for a in ops {
                assert!(ops.contains(&a.inverse().unwrap()), "{group:?}");
                for b in ops {
                    assert!(ops.contains(&a.compose(b).unwrap()), "{group:?}");
                }
            }
            for g in setting.generators() {
                assert!(ops.contains(g), "{group:?}");
            }
            for (i, a) in ops.iter().enumerate() {
                assert!(!ops[..i].contains(a), "{group:?}");
            }
            let reversed = ops.iter().filter(|op| op.reverses_time()).count();
            match group {
                MagneticPointGroup::White(_) => {
                    assert_eq!(reversed, 0);
                    assert_eq!(ops.len(), class_ops.len());
                }
                MagneticPointGroup::Grey(_) => {
                    assert_eq!(2 * reversed, ops.len());
                    assert_eq!(ops.len(), 2 * class_ops.len());
                }
                MagneticPointGroup::BlackWhite(_) => {
                    assert_eq!(2 * reversed, ops.len(), "{group:?}");
                    assert_eq!(ops.len(), class_ops.len());
                }
            }
            // Operation k is operation k of the class, then (grey) the same combined with time
            // reversal.
            for (k, op) in ops.iter().enumerate() {
                let class_op = class_ops[k % class_ops.len()];
                assert_eq!(op.linear_part(), class_op.linear_part(), "{group:?} {k}");
                if !matches!(group, MagneticPointGroup::BlackWhite(_)) {
                    assert_eq!(op.reverses_time(), k >= class_ops.len(), "{group:?} {k}");
                }
            }
        }
    }
}

#[test]
fn the_keys_convert_into_magnetic_point_groups() {
    assert_eq!(
        MagneticPointGroup::from(CrystalClass::_32),
        MagneticPointGroup::White(CrystalClass::_32)
    );
    let group = BlackWhitePointGroup::_4POverMmmP;
    assert_eq!(
        MagneticPointGroup::from(group),
        MagneticPointGroup::BlackWhite(group)
    );
    assert_eq!(group.crystal_class(), CrystalClass::_4OverMmm);
    assert_eq!(
        MagneticPointGroup::from(group).crystal_class(),
        CrystalClass::_4OverMmm
    );
}

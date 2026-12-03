//! The keys of the magnetic point groups are in their order, and the time-reversal assignment of
//! every black-and-white group is a valid one.

use super::*;
use crate::error::Error;

#[test]
fn every_group_is_at_its_ordinal() {
    assert_eq!(BlackWhitePointGroup::ALL.len(), BLACK_WHITE);
    for (i, &group) in BlackWhitePointGroup::ALL.iter().enumerate() {
        assert_eq!(group.ordinal(), i);
    }
    assert_eq!(MagneticPointGroup::ALL.len(), 122);
    for (i, &group) in MagneticPointGroup::ALL.iter().enumerate() {
        assert_eq!(group.ordinal(), i, "{group:?}");
    }
    assert_eq!(CrystalClass::ALL.len(), CLASSES);
    let mut sorted = MagneticPointGroup::ALL.to_vec();
    sorted.sort();
    assert_eq!(sorted, MagneticPointGroup::ALL);
}

#[test]
fn every_assignment_reverses_time_on_half_of_the_operations_of_the_class() {
    for &group in BlackWhitePointGroup::ALL {
        let assignment = data::assignment(group);
        let class = assignment.class.setting(assignment.setting).unwrap();
        // The settings of a monoclinic group are those of its class from setting 1 on, so its
        // default is setting 1 of the class.
        if assignment.class.crystal_system() == CrystalSystem::Monoclinic {
            assert_eq!(assignment.setting, 1, "{group:?}");
        }
        assert_eq!(
            assignment.reversed.len(),
            class.generators().len(),
            "{group:?}"
        );
        let generators: Vec<_> = class
            .generators()
            .iter()
            .zip(assignment.reversed)
            .map(|(g, &r)| magnetic(g, r))
            .collect();
        let operations = generate(&generators).elements().to_vec();
        assert_eq!(operations.len(), class.operations().len(), "{group:?}");
        let reversed = operations.iter().filter(|op| op.reverses_time()).count();
        assert_eq!(2 * reversed, operations.len(), "{group:?}");
    }
}

#[test]
fn no_two_groups_have_the_same_default() {
    for (i, &a) in BlackWhitePointGroup::ALL.iter().enumerate() {
        for &b in &BlackWhitePointGroup::ALL[i + 1..] {
            let (x, y) = (data::assignment(a), data::assignment(b));
            assert!(
                x.class != y.class || x.setting != y.setting || x.reversed != y.reversed,
                "{a:?} {b:?}"
            );
        }
    }
}

#[test]
fn setting_indices_outside_the_range_are_refused() {
    let group = MagneticPointGroup::BlackWhite(BlackWhitePointGroup::_2PMPM);
    assert_eq!(
        group.setting(7),
        Err(Error::UnknownSetting { index: 7, count: 6 })
    );
    assert_eq!(
        group.setting(0),
        Err(Error::UnknownSetting { index: 0, count: 6 })
    );
    assert_eq!(group.setting(6).unwrap().index(), 6);
}

#[test]
fn a_printed_spelling_of_a_key_names_every_setting_whose_symbol_the_key_is() {
    use crate::lattice::UniqueAxis;
    // 21'/m is the printed spelling of the key 2/m1', the short symbol of all three settings of
    // the grey group; each unique axis chooses one of them, as the key itself does.
    let grey: MagneticPointGroup = "2/m1'".parse().unwrap();
    for axis in [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C] {
        let by_key = grey.setting_named_with_unique_axis("2/m1'", axis).unwrap();
        let by_spelling = grey.setting_named_with_unique_axis("21'/m", axis).unwrap();
        assert_eq!(by_spelling, by_key, "{axis}");
        assert_eq!(by_spelling.unique_axis(), Some(axis));
    }
    assert!(grey.setting_named("21'/m").unwrap().is_default());
}

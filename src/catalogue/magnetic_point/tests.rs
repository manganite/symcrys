//! The keys of the magnetic point groups are in their order, and the time-reversal assignment of
//! every black-and-white group is a valid one.

use super::*;
use crate::SettingQuery;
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
        // standard setting is setting 1 of the class.
        if assignment.class.crystal_system() == CrystalSystem::Monoclinic {
            assert_eq!(assignment.setting, 1, "{group:?}");
        }
        assert_eq!(
            assignment.reversed.len(),
            class.generators().len(),
            "{group:?}"
        );
        let generators = crate::group::magnetic::generators(
            class.generators(),
            Member::BlackWhite(assignment.reversed),
        );
        let operations = crate::group::Group::from_generators(
            crate::group::PointLaw::default(),
            &generators,
            MAGNETIC_POINT_GROUP_ORDER,
        )
        .unwrap()
        .elements()
        .to_vec();
        assert_eq!(operations.len(), class.operations().len(), "{group:?}");
        let reversed = operations
            .iter()
            .filter(|op| op.has_time_reversal())
            .count();
        assert_eq!(2 * reversed, operations.len(), "{group:?}");
    }
}

#[test]
fn no_two_groups_have_the_same_standard_setting() {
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
        Err(Error::UnknownSetting {
            operation: "MagneticPointGroup::setting",
            number: 7,
            count: 6
        })
    );
    assert_eq!(
        group.setting(0),
        Err(Error::UnknownSetting {
            operation: "MagneticPointGroup::setting",
            number: 0,
            count: 6
        })
    );
    assert_eq!(group.setting(6).unwrap().number(), 6);
}

#[test]
fn a_printed_spelling_of_a_key_names_every_setting_whose_symbol_the_key_is() {
    use crate::basis::UniqueAxis;
    // 21'/m is the printed spelling of the key 2/m1', the short symbol of all three settings of
    // the grey group; each unique axis chooses one of them, as the key itself does.
    let grey: MagneticPointGroup = "2/m1'".parse().unwrap();
    for axis in [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C] {
        let by_key = grey
            .setting_with(SettingQuery::new().symbol("2/m1'").unique_axis(axis))
            .unwrap();
        let by_spelling = grey
            .setting_with(SettingQuery::new().symbol("21'/m").unique_axis(axis))
            .unwrap();
        assert_eq!(by_spelling, by_key, "{axis}");
        assert_eq!(by_spelling.unique_axis(), Some(axis));
    }
    assert!(
        grey.setting_with(SettingQuery::new().symbol("21'/m"))
            .unwrap()
            .is_standard()
    );
}

#[test]
fn the_standard_setting_of_a_trigonal_group_is_also_read_by_its_symbol_with_three_positions() {
    // The short symbol of a trigonal setting by the rule of ITA (the first position as it stands,
    // every other one by its element after the `/`) keeps the `1` that fixes the orientation: `-3m'1`
    // of `-3 2'/m' 1`, as `-3m1` of the class (ITA Table 3.2.3.2). The standard setting writes its
    // key (`-3m'`) and is read by both.
    let three_positions = |full: &str| -> String {
        full.split(' ')
            .enumerate()
            .map(|(i, t)| match t.split_once('/') {
                Some((_, after)) if i > 0 => after,
                _ => t,
            })
            .collect()
    };
    let mut counted = 0;
    for &group in MagneticPointGroup::ALL {
        let s = group.standard_setting();
        let positions = s.full_symbol().split(' ').count();
        let text = three_positions(s.full_symbol());
        // The trigonal groups of hexagonal axes: a `1` that fixes the orientation among three
        // positions of the class, the grey group's `1'` after them.
        let first = s.full_symbol().split(' ').next().unwrap_or_default();
        let trigonal = matches!(first.trim_end_matches('\''), "3" | "-3");
        if !trigonal || positions < 3 || text == s.symbol() {
            continue;
        }
        counted += 1;
        assert_eq!(s.symbol(), group.to_string(), "{group}");
        assert_eq!(
            group.setting_with(SettingQuery::new().symbol(&text)),
            Ok(s),
            "{group} {text}"
        );
        assert_eq!(text.parse::<Setting<MagneticPointGroup>>(), Ok(s), "{text}");
    }
    // The grey and black-and-white groups of 32, 3m and -3m: 1 + 1, 1 + 1, 1 + 3.
    assert_eq!(counted, 8);
    let bar3mp: MagneticPointGroup = "-3m'".parse().unwrap();
    assert_eq!(
        "-3m'1".parse::<Setting<MagneticPointGroup>>(),
        Ok(bar3mp.standard_setting())
    );
}

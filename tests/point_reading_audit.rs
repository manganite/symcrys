//! Every symbol the crate writes reads back: the short, full and Schoenflies symbol of every
//! setting of every crystal class and magnetic point group as its group, the short and full symbol
//! as its setting (or, where several settings share it, as the standard setting, from which the
//! axes or the unique axis of the setting choose it); a Shubnikov symbol is refused or read as its
//! own group; and no symbol is read as another group. The crystal classes read no symbol with time
//! reversal.

use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::{CatalogueKey, Error, Setting, SettingQuery};

#[test]
fn every_symbol_of_a_crystal_class_reads_back_as_its_class_and_setting() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            for written in [s.symbol(), s.full_symbol(), class.schoenflies_symbol()] {
                assert_eq!(written.parse::<CrystalClass>(), Ok(class), "{written}");
            }
            for written in [s.symbol(), s.full_symbol()] {
                let read: Setting<CrystalClass> = written.parse().unwrap();
                let chosen = match (s.axes(), s.unique_axis()) {
                    (Some(axes), _) => class.setting_with(SettingQuery::new().axes(axes)).unwrap(),
                    (_, Some(axis)) => class
                        .setting_with(SettingQuery::new().unique_axis(axis))
                        .unwrap(),
                    _ => s,
                };
                assert!(
                    read == s || (read.is_standard() && chosen == s),
                    "{written}"
                );
            }
            assert!(
                matches!(
                    class.schoenflies_symbol().parse::<Setting<CrystalClass>>(),
                    Err(Error::Parse { .. })
                ),
                "a Schoenflies symbol names no setting"
            );
            match class.shubnikov_symbol().parse::<CrystalClass>() {
                Ok(read) => assert_eq!(read, class, "{}", class.shubnikov_symbol()),
                Err(e) => assert!(matches!(e, Error::Parse { .. }), "{e}"),
            }
        }
    }
}

#[test]
fn every_symbol_of_a_magnetic_point_group_reads_back_as_its_group_and_setting() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for written in [s.symbol(), s.full_symbol(), group.schoenflies_symbol()] {
                assert_eq!(
                    written.parse::<MagneticPointGroup>(),
                    Ok(group),
                    "{written}"
                );
            }
            for written in [s.symbol(), s.full_symbol()] {
                let read: Setting<MagneticPointGroup> = written.parse().unwrap();
                let chosen = match (s.axes(), s.unique_axis()) {
                    (Some(axes), _) => group.setting_with(SettingQuery::new().axes(axes)).unwrap(),
                    (_, Some(axis)) => group
                        .setting_with(SettingQuery::new().unique_axis(axis))
                        .unwrap(),
                    _ => s,
                };
                assert!(
                    read == s || (read.is_standard() && chosen == s),
                    "{written}"
                );
            }
            match group.shubnikov_symbol().parse::<MagneticPointGroup>() {
                Ok(read) => assert_eq!(read, group, "{}", group.shubnikov_symbol()),
                Err(e) => assert!(matches!(e, Error::Parse { .. }), "{e}"),
            }
            // The crystal classes read no symbol of a group with time reversal.
            if !matches!(group, MagneticPointGroup::White(_)) {
                for written in [s.symbol(), s.full_symbol(), group.schoenflies_symbol()] {
                    assert!(written.parse::<CrystalClass>().is_err(), "{written}");
                }
            }
        }
        assert_eq!(group.to_string().parse::<MagneticPointGroup>(), Ok(group));
    }
    for &g in BlackWhitePointGroup::ALL {
        assert_eq!(g.to_string().parse::<BlackWhitePointGroup>(), Ok(g));
    }
    assert!("32".parse::<BlackWhitePointGroup>().is_err());
}

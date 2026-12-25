//! Every setting of every family: its text is its full symbol, followed after a comma by a
//! qualifier exactly where the full symbol alone names another setting, and reads back as the same
//! setting (`docs/process/conventions.md`, "Settings"); a query of its full symbol and of its axes
//! and unique axis selects it; a query without a symbol and choices selects the standard setting;
//! and the readers of a setting answer the criterion of every query that selects it.

mod common;

use common::markdown::Document;
use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, Error, Setting, SettingQuery};

/// For every setting of the families: the text, whether it has a qualifier, and whether the full
/// symbol alone reads back as the setting.
macro_rules! texts {
    ($($family:ty),*) => {{
        let mut texts: Vec<(String, bool, bool)> = Vec::new();
        $(
            for &key in <$family as CatalogueKey>::ALL {
                for &s in key.settings() {
                    let text = s.to_string();
                    assert_eq!(text.parse::<Setting<$family>>(), Ok(s), "{text}");
                    assert!(text.starts_with(s.full_symbol()), "{text}");
                    let alone = s.full_symbol().parse::<Setting<$family>>() == Ok(s);
                    let qualified = text != s.full_symbol();
                    texts.push((text, qualified, alone));
                }
            }
        )*
        texts
    }};
}

#[test]
fn the_text_of_every_setting_reads_back_as_the_setting() {
    let texts = texts!(
        CrystalClass,
        MagneticPointGroup,
        PlanePointGroup,
        PlaneGroup,
        FriezeGroup,
        LinePointGroup,
        LineGroup
    );
    // 50 settings of the crystal classes, 206 of the magnetic point groups, 12 of the plane point
    // groups, 17 plane groups, 7 frieze groups, 2 + 2 groups of one dimension.
    assert_eq!(texts.len(), 50 + 206 + 12 + 17 + 7 + 2 + 2);
    for (text, qualified, alone) in &texts {
        assert_eq!(*qualified, !alone, "{text}");
    }
}

/// ITA 2016 Table 3.2.3.2 (pp. 753–759; `references/itc/vol-a-table-3.2.3.2-headlines.md`) prints
/// the trigonal classes also with rhombohedral axes, some with a full symbol, the others with
/// none, as their full symbol is the short one. The full symbol of each of the others is, spaces
/// aside, the key of its class, which names the standard setting, with hexagonal axes; so the
/// text of each of them carries the qualifier of its heading, and that of a printed full symbol
/// none: it is the printed full symbol.
#[test]
fn the_settings_with_rhombohedral_axes_whose_full_symbol_names_the_standard_setting_are_qualified()
{
    let qualified: Vec<String> = texts!(CrystalClass)
        .into_iter()
        .filter(|(_, qualified, _)| *qualified)
        .map(|(text, ..)| text)
        .collect();
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-headlines.md",
    ));
    let table = doc.tables().unwrap().remove(0);
    let column = |name: &str| table.column(name).unwrap();
    let (short, full, axes) = (column("Short"), column("Full"), column("Axes"));
    let rhombohedral: Vec<&Vec<String>> = table
        .rows
        .iter()
        .filter(|r| r[axes] == "rhombohedral axes")
        .collect();
    assert!(
        !rhombohedral.is_empty(),
        "no entries with rhombohedral axes"
    );
    let mut expected = Vec::new();
    for row in rhombohedral {
        let class: CrystalClass = row[short].parse().unwrap();
        let setting = class
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap();
        if row[full].is_empty() {
            // The text is the full symbol with the qualifier of the heading.
            let text = setting.to_string();
            let (symbol, qualifier) = text.split_once(", ").unwrap_or((&text, ""));
            assert_eq!(symbol.replace(' ', ""), row[short], "{text}");
            assert_eq!(qualifier, row[axes], "{text}");
            expected.push(text);
        } else {
            assert_eq!(setting.to_string(), row[full], "{}", row[short]);
        }
    }
    assert_eq!(qualified, expected);
    // Of the magnetic point groups, only settings with rhombohedral axes are qualified as well.
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let text = s.to_string();
            if text != s.full_symbol() {
                assert_eq!(s.axes(), Some(AxialSystem::Rhombohedral), "{text}");
                assert!(text.ends_with(", rhombohedral axes"), "{text}");
            }
        }
    }
}

#[test]
fn every_qualifier_is_read_and_one_that_no_named_setting_meets_is_refused() {
    let class = |text: &str| text.parse::<Setting<CrystalClass>>();
    let two = CrystalClass::_2.settings();
    // The settings of 2 with unique axis b, c and a: by their full symbols, with or without the
    // qualifier, and by the key with it.
    assert_eq!(class("1 1 2, unique axis c"), Ok(two[1]));
    assert_eq!(class("2, unique axis a"), Ok(two[2]));
    assert_eq!(class("2, unique axis b"), Ok(two[0]));
    assert_eq!(class("2"), Ok(two[0]));
    // White space and case do not matter in a qualifier.
    let thirty_two = CrystalClass::_32.settings();
    assert_eq!(class("32,Rhombohedral   AXES"), Ok(thirty_two[2]));
    assert_eq!(class("3 2 1, hexagonal axes"), Ok(thirty_two[0]));
    assert_eq!(
        class("6/mmm, hexagonal axes"),
        Ok(CrystalClass::_6OverMmm.standard_setting())
    );
    // A qualifier of a setting the symbol does not name, of no setting of the group, or that the
    // family does not read.
    for text in [
        "3 1 2, rhombohedral axes",
        "1 1 2, unique axis b",
        "4mm, hexagonal axes",
        "6/mmm, rhombohedral axes",
        "32, cubic axes",
        "32, rhombohedral axes, hexagonal axes",
        "32,",
    ] {
        assert!(matches!(class(text), Err(Error::Parse { .. })), "{text}");
    }
    assert_eq!(
        class("3 1 2, rhombohedral axes").unwrap_err().to_string(),
        "Setting::from_str: \"3 1 2, rhombohedral axes\" is not the symbol of a setting of 32 with \
         rhombohedral axes"
    );
    // The magnetic point groups read the qualifiers of their settings of the class.
    let grey: MagneticPointGroup = "321'".parse().unwrap();
    assert_eq!(
        "3 2 1', rhombohedral axes".parse::<Setting<MagneticPointGroup>>(),
        Ok(grey.settings()[2])
    );
    // The families of the plane and of one dimension read no qualifier.
    assert!(matches!(
        "3 m 1, hexagonal axes".parse::<Setting<PlanePointGroup>>(),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        "p2mg, unique axis b".parse::<Setting<PlaneGroup>>(),
        Err(Error::Parse { .. })
    ));
}

/// The query of a crystal class or a magnetic point group with the given criteria.
macro_rules! query {
    ($symbol:expr, $axes:expr, $unique:expr) => {{
        let mut query = SettingQuery::new();
        if let Some(symbol) = $symbol {
            query = query.symbol(symbol);
        }
        if let Some(axes) = $axes {
            query = query.axes(axes);
        }
        if let Some(axis) = $unique {
            query = query.unique_axis(axis);
        }
        query
    }};
}

#[test]
fn a_query_of_the_full_symbol_and_the_criteria_of_a_setting_selects_it() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let query = query!(Some(s.full_symbol()), s.axes(), s.unique_axis());
            assert_eq!(class.setting_with(query), Ok(s), "{s}");
        }
    }
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let query = query!(Some(s.full_symbol()), s.axes(), s.unique_axis());
            assert_eq!(group.setting_with(query), Ok(s), "{s}");
        }
    }
    macro_rules! by_symbol {
        ($($family:ty),*) => {$(
            for &key in <$family as CatalogueKey>::ALL {
                for &s in key.settings() {
                    let query = SettingQuery::new().symbol(s.full_symbol());
                    assert_eq!(key.setting_with(query), Ok(s), "{s}");
                }
            }
        )*};
    }
    by_symbol!(
        PlanePointGroup,
        PlaneGroup,
        FriezeGroup,
        LinePointGroup,
        LineGroup
    );
}

#[test]
fn a_query_without_a_symbol_and_choices_selects_the_standard_setting() {
    macro_rules! standard {
        ($($family:ty),*) => {$(
            for &key in <$family as CatalogueKey>::ALL {
                assert_eq!(key.setting_with(SettingQuery::new()), Ok(key.standard_setting()));
            }
        )*};
    }
    standard!(
        CrystalClass,
        MagneticPointGroup,
        PlanePointGroup,
        PlaneGroup,
        FriezeGroup,
        LinePointGroup,
        LineGroup
    );
}

/// The criteria of the point groups of three dimensions, each as a query of no symbol.
const AXES: [AxialSystem; 2] = [AxialSystem::Hexagonal, AxialSystem::Rhombohedral];
const UNIQUE_AXES: [UniqueAxis; 3] = [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C];

#[test]
fn a_reader_answers_the_criterion_of_every_query_that_selects_the_setting() {
    macro_rules! readers {
        ($family:ty) => {
            for &key in <$family as CatalogueKey>::ALL {
                let system = key.crystal_system();
                let with_axes =
                    matches!(system, CrystalSystem::Trigonal | CrystalSystem::Hexagonal);
                let monoclinic = system == CrystalSystem::Monoclinic;
                for axes in AXES {
                    match key.setting_with(SettingQuery::new().axes(axes)) {
                        Ok(s) => assert_eq!(s.axes(), Some(axes), "{key} {axes:?}"),
                        Err(Error::InvalidInput { .. }) => assert!(
                            key.settings().iter().all(|s| s.axes() != Some(axes)),
                            "{key} {axes:?}"
                        ),
                        Err(e) => panic!("{key} {axes:?}: {e}"),
                    }
                }
                for axis in UNIQUE_AXES {
                    match key.setting_with(SettingQuery::new().unique_axis(axis)) {
                        Ok(s) => assert_eq!(s.unique_axis(), Some(axis), "{key} {axis}"),
                        Err(Error::InvalidInput { .. }) => assert!(
                            key.settings().iter().all(|s| s.unique_axis() != Some(axis)),
                            "{key} {axis}"
                        ),
                        Err(e) => panic!("{key} {axis}: {e}"),
                    }
                }
                // A group answers the criteria that apply to it, for every setting, and no others.
                for &s in key.settings() {
                    assert_eq!(s.axes().is_some(), with_axes, "{s}");
                    assert_eq!(s.unique_axis().is_some(), monoclinic, "{s}");
                }
                // Every setting of a hexagonal group has hexagonal axes.
                if system == CrystalSystem::Hexagonal {
                    for &s in key.settings() {
                        assert_eq!(s.axes(), Some(AxialSystem::Hexagonal), "{s}");
                    }
                }
            }
        };
    }
    readers!(CrystalClass);
    readers!(MagneticPointGroup);
}

#[test]
fn a_criterion_that_does_not_apply_to_the_group_is_refused() {
    let refused = |result: symcrys::Result<Setting<CrystalClass>>| {
        matches!(result, Err(Error::InvalidInput { .. }))
    };
    assert!(refused(
        CrystalClass::_4Mm.setting_with(SettingQuery::new().axes(AxialSystem::Hexagonal))
    ));
    assert!(refused(
        CrystalClass::_3.setting_with(SettingQuery::new().unique_axis(UniqueAxis::B))
    ));
    // Hexagonal axes and a unique axis: no group is both trigonal or hexagonal and monoclinic.
    for &class in CrystalClass::ALL {
        let query = SettingQuery::new()
            .axes(AxialSystem::Hexagonal)
            .unique_axis(UniqueAxis::B);
        assert!(refused(class.setting_with(query)), "{class}");
    }
    // A symbol and a criterion of no setting of the group: refused as the criterion.
    assert!(refused(
        CrystalClass::_6OverMmm.setting_with(
            SettingQuery::new()
                .symbol("6/mmm")
                .axes(AxialSystem::Rhombohedral)
        )
    ));
}

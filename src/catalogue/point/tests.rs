//! The keys of the crystal classes are in their order, the cache gives one value per key, and the
//! data hold what the derivations rely on.

use super::*;
use crate::SettingQuery;
use crate::error::Error;

#[test]
fn every_class_is_at_its_ordinal() {
    assert_eq!(CrystalClass::ALL.len(), 32);
    for (i, &class) in CrystalClass::ALL.iter().enumerate() {
        assert_eq!(class.ordinal(), i);
    }
}

#[test]
fn the_cache_computes_each_value_once_and_hands_out_the_same_reference() {
    static CACHE: Cache<CrystalClass, usize> = Cache::new();
    let mut calls = 0;
    let first: *const usize = CACHE.get(CrystalClass::_32, |c| {
        calls += 1;
        c.ordinal()
    });
    let again: *const usize = CACHE.get(CrystalClass::_32, |_| {
        calls += 1;
        0
    });
    assert_eq!(calls, 1);
    assert_eq!(first, again);
    assert_eq!(*CACHE.get(CrystalClass::M, CatalogueKey::ordinal), 3);
}

#[test]
fn a_derived_setting_comes_after_the_one_it_is_derived_from() {
    for &class in CrystalClass::ALL {
        for (i, setting) in data::settings(class).iter().enumerate() {
            if let Source::Changed { from, .. } = *setting {
                assert!(from >= 1 && from <= i, "{class:?} setting {}", i + 1);
            }
        }
    }
}

#[test]
fn setting_indices_outside_the_range_are_refused() {
    assert_eq!(
        CrystalClass::_32.setting(0),
        Err(Error::UnknownSetting {
            operation: "CrystalClass::setting",
            number: 0,
            count: 3
        })
    );
    assert_eq!(
        CrystalClass::_1.setting(2),
        Err(Error::UnknownSetting {
            operation: "CrystalClass::setting",
            number: 2,
            count: 1
        })
    );
    assert_eq!(
        CrystalClass::_32.setting(usize::MAX),
        Err(Error::UnknownSetting {
            operation: "CrystalClass::setting",
            number: usize::MAX,
            count: 3
        })
    );
    let s = CrystalClass::_32.setting(3).unwrap();
    assert_eq!(
        (s.key(), s.number(), s.is_standard()),
        (CrystalClass::_32, 3, false)
    );
    assert_eq!(s.axes(), Some(AxialSystem::Rhombohedral));
}

#[test]
fn a_symbol_names_a_setting_of_its_class_among_those_with_the_criterion() {
    use crate::basis::UniqueAxis;
    let m = CrystalClass::Bar3M;
    // −3m is the symbol of the standard setting (hexagonal axes) and of the setting with
    // rhombohedral axes; each spelling of the overbar is read.
    for symbol in ["-3m", "−3m", "-3 m"] {
        assert!(
            m.setting_with(SettingQuery::new().symbol(symbol))
                .unwrap()
                .is_standard(),
            "{symbol}"
        );
        let r = m
            .setting_with(
                SettingQuery::new()
                    .symbol(symbol)
                    .axes(AxialSystem::Rhombohedral),
            )
            .unwrap();
        assert_eq!(r.axes(), Some(AxialSystem::Rhombohedral), "{symbol}");
        assert_eq!(
            m.setting_with(
                SettingQuery::new()
                    .symbol(symbol)
                    .axes(AxialSystem::Hexagonal)
            ),
            Ok(m.standard_setting()),
            "{symbol}"
        );
    }
    // A symbol of another class, a Schoenflies symbol, and criteria that do not apply.
    assert!(matches!(
        m.setting_with(SettingQuery::new().symbol("mm2")),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        m.setting_with(SettingQuery::new().symbol("D3d")),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        m.setting_with(SettingQuery::new().symbol("-3m").unique_axis(UniqueAxis::B)),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        CrystalClass::MBar3M.setting_with(
            SettingQuery::new()
                .symbol("m-3m")
                .axes(AxialSystem::Hexagonal)
        ),
        Err(Error::InvalidInput { .. })
    ));
    // 3 1 2 has hexagonal axes only: no setting it names has rhombohedral axes; 6/mmm has no
    // setting with rhombohedral axes at all.
    assert_eq!(
        CrystalClass::_32
            .setting_with(
                SettingQuery::new()
                    .symbol("312")
                    .axes(AxialSystem::Rhombohedral)
            )
            .unwrap_err()
            .to_string(),
        "CrystalClass::setting_with: \"312\" is not the symbol of a setting of 32 with \
         rhombohedral axes"
    );
    assert!(matches!(
        CrystalClass::_6OverMmm.setting_with(
            SettingQuery::new()
                .symbol("6/mmm")
                .axes(AxialSystem::Rhombohedral)
        ),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(
        m.setting_with(SettingQuery::new().symbol("mm2"))
            .unwrap_err()
            .to_string(),
        "CrystalClass::setting_with: \"mm2\" is not the symbol of a setting of -3m"
    );
    // A Shubnikov symbol that reads as another group in Hermann–Mauguin is refused, as reading
    // the class refuses it.
    assert!(matches!(
        CrystalClass::Bar6.setting_with(SettingQuery::new().symbol("6\u{305}")),
        Err(Error::Parse { .. })
    ));
    assert!("6\u{305}".parse::<CrystalClass>().is_err());
    // 2 names its settings with unique axis b, c and a; each criterion chooses one of them.
    for axis in [UniqueAxis::A, UniqueAxis::B, UniqueAxis::C] {
        let s = CrystalClass::_2
            .setting_with(SettingQuery::new().symbol("2").unique_axis(axis))
            .unwrap();
        assert_eq!(s.unique_axis(), Some(axis));
    }
}

#[test]
fn the_printed_spellings_of_a_key_are_the_key() {
    let spelled =
        |text: &str| symbols::cubic_spelling(text).or_else(|| symbols::grey_spelling(text));
    for (text, key) in [
        ("m3m", Some("m-3m")),
        ("m'3m", Some("m'-3'm")),
        ("m'-3", Some("m'-3'")),
        ("m'-3m'", Some("m'-3'm'")),
        ("21'/m", Some("2/m1'")),
        ("-11'/m", Some("-1/m1'")),
        ("1'", Some("11'")),
        ("m-3'm", None),
        ("é1'/m", None),
    ] {
        assert_eq!(spelled(text).as_deref(), key, "{text}");
    }
    assert_eq!(symbols::schoenflies_in_vol_d("D3d(C3i)"), "D3d(S6)");
    assert_eq!(symbols::schoenflies_in_ita("S6R"), "C3iR");
}

#[test]
fn every_axial_system_reads_back_from_its_text() {
    for axes in AxialSystem::ALL {
        assert_eq!(axes.to_string().parse::<AxialSystem>(), Ok(axes), "{axes}");
    }
    assert_eq!(AxialSystem::Hexagonal.to_string(), "hexagonal axes");
    assert_eq!(AxialSystem::Rhombohedral.to_string(), "rhombohedral axes");
    // Any white space between and around the words, in any case, as a qualifier is read.
    assert_eq!(
        "\tHexagonal \n AXES ".parse::<AxialSystem>(),
        Ok(AxialSystem::Hexagonal)
    );
}

#[test]
fn a_text_of_no_axial_system_is_refused() {
    for text in [
        "",
        "hexagonal",
        "rhombohedral",
        "hexagonal-axes",
        "hexagonalaxes",
        "rhombohedral axes axes",
        "unique axis c",
        "Hexagonal",
    ] {
        let error = text.parse::<AxialSystem>().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Parse {
                    operation: "AxialSystem::from_str",
                    input,
                    ..
                } if input == text
            ),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn the_qualifier_of_the_text_of_a_setting_is_the_text_of_its_axial_system() {
    let mut qualified = 0;
    for class in CrystalClass::ALL {
        for &setting in class.settings() {
            let text = setting.to_string();
            if let Some(axes) = setting.axes()
                && let Some((_, qualifier)) = text.split_once(", ")
            {
                assert_eq!(qualifier, axes.to_string(), "{text}");
                assert_eq!(qualifier.parse::<AxialSystem>(), Ok(axes), "{text}");
                qualified += 1;
            }
        }
    }
    assert!(qualified > 0);
    // The qualifier is read as the axial system reads its text.
    let setting: Setting<CrystalClass> = "3 2,  Rhombohedral\tAxes".parse().unwrap();
    assert_eq!(setting.axes(), Some(AxialSystem::Rhombohedral));
}

#[test]
fn every_qualifier_reads_back_as_its_choice_and_the_unique_axes_in_any_case() {
    use sealed::Choice;
    let qualified: Vec<AxesChoice> = <AxesChoice as Choice<CrystalClass>>::qualified().collect();
    assert_eq!(qualified.len(), 5);
    for choice in qualified {
        let text = <AxesChoice as Choice<CrystalClass>>::qualifier(choice)
            .map(|q: AxesQualifier| q.to_string())
            .unwrap();
        assert_eq!(
            <AxesChoice as Choice<CrystalClass>>::read(&text),
            Some(choice),
            "{text}"
        );
        let shouted = format!("  {}  ", text.to_uppercase().replace(' ', "\t "));
        assert_eq!(
            <AxesChoice as Choice<CrystalClass>>::read(&shouted),
            Some(choice),
            "{shouted:?}"
        );
    }
    assert_eq!(
        <AxesChoice as Choice<CrystalClass>>::read("unique axis d"),
        None
    );
    assert_eq!(
        <AxesChoice as Choice<CrystalClass>>::read("unique axis"),
        None
    );
    assert_eq!(
        <AxesChoice as Choice<CrystalClass>>::read("unique axis cc"),
        None
    );
}

#[test]
fn a_qualifier_is_compared_in_one_normal_form_whether_or_not_it_is_written_in_it() {
    use std::borrow::Cow;
    let words = |text: &str| {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        words.join(" ")
    };
    // In the normal form already (borrowed) and not (made anew): the words in lower case,
    // separated by one space.
    for text in [
        "unique axis c",
        " rhombohedral axes ",
        "2/m",
        "",
        "Unique axis C",
        "hexagonal  axes",
        "hexagonal\taxes",
        "hexagonal\u{b}axes",
        "hexagonal\u{a0}axes",
        "\u{397}exagonal axes",
        "unique axis \u{212a}",
        " \n ",
    ] {
        assert_eq!(crate::catalogue::normal(text), words(text), "{text:?}");
    }
    assert!(matches!(
        crate::catalogue::normal(" unique axis c "),
        Cow::Borrowed(_)
    ));
    assert!(matches!(
        crate::catalogue::normal("unique  axis c"),
        Cow::Owned(_)
    ));
    assert!(matches!(
        crate::catalogue::normal("unique axis C"),
        Cow::Owned(_)
    ));
}

/// Every member of `all` reads back from the text its `Display` writes, a name in lower case, in
/// any case and with any white space around it.
fn reads_back_from_its_name<T>(all: &[T])
where
    T: Copy + PartialEq + std::fmt::Debug + std::fmt::Display + FromStr<Err = Error>,
{
    for &member in all {
        let name = member.to_string();
        assert_eq!(name, name.to_lowercase(), "{member:?}");
        assert!(!name.contains(char::is_whitespace), "{member:?}");
        let capitalised = name[..1].to_uppercase() + &name[1..];
        for text in [
            name.clone(),
            name.to_uppercase(),
            format!(" \t{capitalised}\n "),
        ] {
            assert_eq!(text.parse::<T>(), Ok(member), "{text:?}");
        }
    }
}

/// `text` is refused by `T::from_str`, the error naming the method.
fn refused<T: std::fmt::Debug + FromStr<Err = Error>>(text: &str, operation: &str) {
    let error = text.parse::<T>().unwrap_err();
    assert!(
        matches!(
            &error,
            Error::Parse { operation: o, input, .. } if *o == operation && input == text
        ),
        "{text:?}: {error}"
    );
}

#[test]
fn every_crystal_system_crystal_family_and_lattice_system_reads_back_from_its_name() {
    use crate::catalogue::{PlaneCrystalFamily, PlaneCrystalSystem, PlaneLatticeSystem};
    reads_back_from_its_name(&CrystalSystem::ALL);
    reads_back_from_its_name(&CrystalFamily::ALL);
    reads_back_from_its_name(&LatticeSystem::ALL);
    reads_back_from_its_name(&PlaneCrystalSystem::ALL);
    reads_back_from_its_name(&PlaneCrystalFamily::ALL);
    reads_back_from_its_name(&PlaneLatticeSystem::ALL);
    assert_eq!(CrystalSystem::Trigonal.to_string(), "trigonal");
    assert_eq!(LatticeSystem::Rhombohedral.to_string(), "rhombohedral");
    assert_eq!(PlaneCrystalFamily::Rectangular.to_string(), "rectangular");
}

#[test]
fn the_second_names_read_as_their_members_and_name_no_other_classification() {
    use crate::catalogue::{PlaneCrystalFamily, PlaneCrystalSystem, PlaneLatticeSystem};
    for text in ["anorthic", "Anorthic", " ANORTHIC "] {
        assert_eq!(text.parse(), Ok(CrystalFamily::Triclinic), "{text:?}");
        assert_eq!(text.parse(), Ok(LatticeSystem::Triclinic), "{text:?}");
        assert_eq!(text.parse(), Ok(CrystalSystem::Triclinic), "{text:?}");
    }
    for (text, family) in [
        ("monoclinic", PlaneCrystalFamily::Oblique),
        ("Orthorhombic", PlaneCrystalFamily::Rectangular),
        ("TETRAGONAL", PlaneCrystalFamily::Square),
    ] {
        assert_eq!(text.parse(), Ok(family), "{text:?}");
        refused::<PlaneCrystalSystem>(text, "PlaneCrystalSystem::from_str");
        refused::<PlaneLatticeSystem>(text, "PlaneLatticeSystem::from_str");
    }
}

#[test]
fn a_text_of_no_crystal_system_crystal_family_or_lattice_system_is_refused() {
    use crate::catalogue::{PlaneCrystalFamily, PlaneCrystalSystem, PlaneLatticeSystem};
    for text in [
        "",
        "trigon",
        "tri clinic",
        "triclinic-",
        "cubic cubic",
        "trigonal",
    ] {
        refused::<CrystalFamily>(text, "CrystalFamily::from_str");
    }
    for text in ["", "rhombohedral", "hexagonal axes", "Trigonal axes"] {
        refused::<CrystalSystem>(text, "CrystalSystem::from_str");
        refused::<PlaneLatticeSystem>(text, "PlaneLatticeSystem::from_str");
    }
    for text in ["trigonal", "hP", "Triclinic (anorthic)"] {
        refused::<LatticeSystem>(text, "LatticeSystem::from_str");
    }
    for text in ["cubic", "oblique rectangular", "o"] {
        refused::<PlaneCrystalSystem>(text, "PlaneCrystalSystem::from_str");
        refused::<PlaneCrystalFamily>(text, "PlaneCrystalFamily::from_str");
    }
}

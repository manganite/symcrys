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

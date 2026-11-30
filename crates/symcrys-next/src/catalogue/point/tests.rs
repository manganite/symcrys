//! The keys of the crystal classes are in their order, the cache gives one value per key, and the
//! data hold what the derivations rely on.

use super::*;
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
        Err(Error::UnknownSetting { index: 0, count: 3 })
    );
    assert_eq!(
        CrystalClass::_1.setting(2),
        Err(Error::UnknownSetting { index: 2, count: 1 })
    );
    assert_eq!(
        CrystalClass::_32.setting(usize::MAX),
        Err(Error::UnknownSetting {
            index: usize::MAX,
            count: 3
        })
    );
    let s = CrystalClass::_32.setting(3).unwrap();
    assert_eq!(
        (s.key(), s.index(), s.is_default()),
        (CrystalClass::_32, 3, false)
    );
    assert_eq!(s.axes(), Some(LatticeAxes::Rhombohedral));
}

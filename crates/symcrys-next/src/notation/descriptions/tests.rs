//! A Seitz symbol reads back as the description it was written from, and malformed ones are
//! refused.

use super::*;
use crate::catalogue::CatalogueKey;

#[test]
fn every_seitz_symbol_reads_back() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for d in s.describe_operations() {
                assert_eq!(
                    d.to_string().parse::<OperationDescription<3>>(),
                    Ok(*d),
                    "{d}"
                );
            }
        }
    }
    assert_eq!(
        " 2_110 "
            .parse::<OperationDescription<3>>()
            .map(|d| d.to_string()),
        Ok("2_110".into())
    );
    for bad in [
        "",
        "5",
        "2+_001",
        "3_111",
        "2",
        "1_001",
        "m_000",
        "3+111",
        "-2_001",
        "4-",
        "2_002",
        "4+_00-1",
        "2_-1-10",
        "2_-9223372036854775808,0,0",
    ] {
        assert!(bad.parse::<OperationDescription<3>>().is_err(), "{bad}");
    }
}

#[test]
fn a_position_left_out_of_the_full_symbol_has_no_entry() {
    let s = CrystalClass::_4.default_setting();
    let positions = s.symmetry_directions();
    assert_eq!(positions.len(), 3);
    assert_eq!(positions[0].symbol, Some("4"));
    assert_eq!((positions[1].symbol, positions[2].symbol), (None, None));
    assert_eq!(
        CrystalClass::_1.default_setting().symmetry_directions(),
        &[] as &[SymmetryPosition]
    );
}

#[test]
fn every_seitz_symbol_of_the_plane_reads_back() {
    use crate::catalogue::PlanePointGroup;
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            for d in s.describe_operations() {
                assert_eq!(
                    d.to_string().parse::<OperationDescription<2>>(),
                    Ok(*d),
                    "{d}"
                );
            }
        }
    }
    assert_eq!(
        " m_1-1 "
            .parse::<OperationDescription<2>>()
            .map(|d| d.to_string()),
        Ok("m_1-1".into())
    );
    for bad in [
        "", "-1", "-4+", "2'", "m'_10", "2_10", "4+_01", "m", "m_20", "m_-11", "m_00", "m_100",
        "3", "2+", "4",
    ] {
        assert!(bad.parse::<OperationDescription<2>>().is_err(), "{bad}");
    }
}

//! A Seitz symbol reads back as the description it was written from, a symbol of no operation of
//! the dimension is refused, and a setting has the entries of its full symbol along its symmetry
//! directions.

use super::*;
use crate::analysis::descriptions::SymmetryPosition;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup, PlanePointGroup};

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
        &[] as &[SymmetryPosition<3>]
    );
    // In the plane the positions are those after the rotation point.
    let p4 = PlanePointGroup::_4.default_setting().symmetry_directions();
    assert_eq!(p4.len(), 2);
    assert_eq!((p4[0].symbol, p4[1].symbol), (None, None));
    let p3m1 = PlanePointGroup::_3M.default_setting().symmetry_directions();
    assert_eq!((p3m1[0].symbol, p3m1[1].symbol), (Some("m"), Some("1")));
    assert!(
        p3m1[0]
            .directions
            .iter()
            .all(|d| d.mirror && d.rotation == 1)
    );
    assert!(p3m1[1].directions.iter().all(|d| !d.mirror));
    assert_eq!(
        PlanePointGroup::_2.default_setting().symmetry_directions(),
        &[]
    );
}

#[test]
fn every_seitz_symbol_of_the_plane_reads_back() {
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
        "", "-1", "-4+", "2_10", "4+_01", "m", "m_20", "m_00", "m_100", "m_-1-1", "3", "2+", "4",
    ] {
        assert!(bad.parse::<OperationDescription<2>>().is_err(), "{bad}");
    }
    // Time reversal and the sign of an axis are no question of the dimension.
    for good in ["2'", "m'_10", "m_-11", "4+'"] {
        assert!(good.parse::<OperationDescription<2>>().is_ok(), "{good}");
    }
}

#[test]
fn a_seitz_symbol_of_a_line_is_one_of_its_operations() {
    for good in [
        "1",
        "1'",
        &describe_point(&Matrix::new([[-1]])).unwrap().to_string(),
    ] {
        assert!(good.parse::<OperationDescription<1>>().is_ok(), "{good}");
    }
    for bad in ["2", "-1_1", "m", "3+", "m_2", "-3+_1"] {
        assert!(bad.parse::<OperationDescription<1>>().is_err(), "{bad}");
    }
}

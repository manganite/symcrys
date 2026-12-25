//! A Seitz symbol reads back as the description it was written from, and a symbol of no
//! operation of the dimension is refused.

use super::*;
use crate::catalogue::{CatalogueKey, MagneticPointGroup, PlanePointGroup};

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
    // On a line −1 is the reflection m_1, the normal [1] (docs/process/conventions.md, "One
    // dimension").
    assert_eq!(
        "m_1".parse::<OperationDescription<1>>(),
        Ok(describe_point(&Matrix::new([[-1]])).unwrap())
    );
    for good in ["1", "1'", "m_1", "m'_1"] {
        assert_eq!(
            good.parse::<OperationDescription<1>>()
                .map(|d| d.to_string()),
            Ok(good.to_string())
        );
    }
    for bad in [
        "2", "-1", "-1'", "-1_1", "m", "m_-1", "m_2", "3+", "-3+_1", "m_10",
    ] {
        assert!(bad.parse::<OperationDescription<1>>().is_err(), "{bad}");
    }
    // An axis of several digits with a leading zero is a text of more dimensions: `m_001` is the
    // reflection with the normal [001] in space, no symbol of the line.
    for space in ["m_001", "m_01", "m'_001"] {
        assert!(
            matches!(
                space.parse::<OperationDescription<1>>(),
                Err(Error::Parse { .. })
            ),
            "{space}"
        );
    }
    // The reason of the axis is kept.
    assert_eq!(
        "m_001"
            .parse::<OperationDescription<1>>()
            .unwrap_err()
            .to_string(),
        "OperationDescription::from_str: \"m_001\" is not a Seitz symbol of a point operation of \
         dimension 1, such as 1, 1' or m_1; an index of several digits does not begin with 0, and \
         001 are 3 indices of one digit each"
    );
    assert!(
        "m_1-0"
            .parse::<OperationDescription<2>>()
            .unwrap_err()
            .to_string()
            .ends_with("; an index 0 has no sign: write 0")
    );
    assert!("m_001".parse::<OperationDescription<3>>().is_ok());
    assert!("m_01".parse::<OperationDescription<2>>().is_ok());
}

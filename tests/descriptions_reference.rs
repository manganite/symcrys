//! The Seitz symbols of ITA 2016 Tables 1.4.2.1–1.4.2.3 (p. 52): every operation of m-3m, of 6/mmm
//! and of -3m with rhombohedral axes, in the order of the general position, has the printed
//! coordinate triplet and the printed Seitz symbol, written plainly (`3^+_{-11-1}` is `3+_-11-1`).
//! Table 1.4.2.1 prints No. 32 without the overbar of its type (erratum in the transcription),
//! read corrected.

mod common;

use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::AxialSystem;
use symcrys::{OperationDescription, Setting, SettingQuery};

fn check(table: &str, setting: Setting<CrystalClass>) {
    let rows = common::seitz::rows(table);
    assert_eq!(rows.len(), setting.operations().len(), "{table}");
    for ((row, op), d) in rows
        .iter()
        .zip(setting.operations())
        .zip(setting.describe_operations())
    {
        assert_eq!(
            op.linear_part(),
            &common::seitz::linear(&row.coordinates),
            "{table} No. {}",
            row.number
        );
        // The erratum of No. 32: 3^+ printed for the rotoinversion -3^+.
        let plain = if table == "Table 1.4.2.1" && row.number == "32" {
            format!("-{}", row.plain_symbol())
        } else {
            row.plain_symbol()
        };
        assert_eq!(d.to_string(), plain, "{table} No. {}", row.number);
        assert_eq!(plain.parse::<OperationDescription<3>>(), Ok(*d));
    }
}

#[test]
fn every_operation_of_the_tables_of_seitz_symbols_has_its_printed_symbol() {
    check("Table 1.4.2.1", CrystalClass::MBar3M.standard_setting());
    check("Table 1.4.2.2", CrystalClass::_6OverMmm.standard_setting());
    check(
        "Table 1.4.2.3",
        CrystalClass::Bar3M
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap(),
    );
}

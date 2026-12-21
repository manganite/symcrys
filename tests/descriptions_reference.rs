//! The Seitz symbols of ITA 2016 Tables 1.4.2.1–1.4.2.3 (p. 52): every operation of m-3m, of 6/mmm
//! and of -3m with rhombohedral axes, in the order of the general position, has the printed
//! coordinate triplet and the printed Seitz symbol, written plainly (`3^+_{-11-1}` is `3+_-11-1`).
//! Table 1.4.2.1 prints No. 32 without the overbar of its type (erratum in the transcription),
//! read corrected.

mod common;

use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::AxialSystem;
use symcrys::{OperationDescription, Setting, SettingQuery};

/// A coordinate triplet such as `-x+y,-x,z` as the rows of its matrix.
fn triplet(s: &str) -> [[i64; 3]; 3] {
    let mut rows = [[0; 3]; 3];
    for (row, component) in rows.iter_mut().zip(s.split(',')) {
        let mut sign = 1;
        for c in component.chars() {
            match c {
                '-' => sign = -1,
                '+' => sign = 1,
                'x' | 'y' | 'z' => {
                    row[usize::from(c as u8 - b'x')] += sign;
                    sign = 1;
                }
                _ => panic!("a triplet of x, y, z: {s}"),
            }
        }
    }
    rows
}

fn check(table: &str, setting: Setting<CrystalClass>) {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-2016-tables-1.4.2-seitz.md",
    ));
    let rows = &doc.section(table).unwrap().tables().unwrap()[0].rows;
    assert_eq!(rows.len(), setting.operations().len(), "{table}");
    for ((row, op), d) in rows
        .iter()
        .zip(setting.operations())
        .zip(setting.describe_operations())
    {
        assert_eq!(
            op.linear_part().rows(),
            &triplet(&row[1]),
            "{table} No. {}",
            row[0]
        );
        // The erratum of No. 32: 3^+ printed for the rotoinversion -3^+.
        let printed = if table == "Table 1.4.2.1" && row[0] == "32" {
            format!("-{}", row[4])
        } else {
            row[4].clone()
        };
        let plain: String = printed
            .chars()
            .filter(|c| !matches!(c, '^' | '{' | '}'))
            .collect();
        assert_eq!(d.to_string(), plain, "{table} No. {}", row[0]);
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

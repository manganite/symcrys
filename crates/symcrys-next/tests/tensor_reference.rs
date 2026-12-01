//! The tensor forms have ITC's numbers of independent components: for every crystal class, the
//! fourth-rank tensors symmetric in both index pairs (p, π, Q) and those whose pairs are also
//! interchangeable (c, s), ITC Vol. D § 1.1.4.10.6, pp. 27–29.

mod common;

use common::markdown::Document;
use symcrys_next::catalogue::{CrystalClass, Setting};
use symcrys_next::tensor::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec, TimeParity};

/// A group as the table prints it, read as a class.
fn printed(group: &str) -> CrystalClass {
    let symbol = match group {
        "4/mm" => "4/mmm",
        "6/mm" => "6/mmm",
        "2mm" => "mm2",
        // Erratum of the table (see the transcription): "3m" in the cubic row is m-3.
        "3m" => "m-3",
        other => other,
    };
    symbol.parse().unwrap()
}

fn count(s: Setting<CrystalClass>, intrinsic: IntrinsicSymmetry) -> usize {
    let spec = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        TimeParity::Even,
        intrinsic,
    )
    .unwrap();
    s.tensor_form(spec).unwrap().parameters().len()
}

#[test]
fn every_class_has_the_printed_numbers_of_fourth_rank_components() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-d-table-1.1.4.10.6-rank-4-counts.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let mut classes = 0;
    for row in rows
        .iter()
        .filter(|r| r[1] != "all tensors (spherical system)")
    {
        let (p, c): (usize, usize) = (row[2].parse().unwrap(), row[3].parse().unwrap());
        let cubic_row = row[0].starts_with("1.1.4.10.6.7");
        for group in row[1].split(", ") {
            let class = if cubic_row && group == "3m" {
                printed("3m")
            } else {
                group.parse().unwrap_or_else(|_| printed(group))
            };
            // Every setting: the numbers do not depend on the orientation.
            for &s in class.settings() {
                assert_eq!(
                    count(s, IntrinsicSymmetry::SymmetricPairs),
                    p,
                    "{group} {s:?}"
                );
                assert_eq!(
                    count(s, IntrinsicSymmetry::SymmetricPairsExchangeable),
                    c,
                    "{group} {s:?}"
                );
            }
            classes += 1;
        }
    }
    assert_eq!(classes, 32);
}

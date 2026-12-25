//! Every operation of every setting of every family reads back from its text as the same operation
//! (`docs/process/conventions.md`, "Text form of operations"), in one, two and three dimensions:
//! point and affine operations, without time reversal and, as the operations of a magnetic group,
//! with time reversal and without; a magnetic one also from its time reversal written as a last
//! entry ±1. The text of an operation of one kind is refused as an operation of the other, where
//! the kinds differ in what the text gives.

mod common;

use std::fmt::{Debug, Display};
use std::str::FromStr;

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{
    AffineOp, CatalogueKey, Error, Magnetic, NonMagnetic, PointOp, Rational, SymOp, TimeReversal,
    TranslationPart, Vector,
};

use common::markdown::Document;

/// The operations of every setting of a family, each with the setting it belongs to.
macro_rules! operations {
    ($family:ty) => {{
        let mut ops = Vec::new();
        for &key in <$family as CatalogueKey>::ALL {
            for &s in key.settings() {
                for &op in s.operations() {
                    ops.push((s.to_string(), op));
                }
            }
        }
        ops
    }};
}

/// The operation reads back from its text; with time reversal also from the last entry ±1.
fn reads_back<const N: usize, T, W>(setting: &str, op: SymOp<N, T, W>)
where
    T: TimeReversal,
    W: TranslationPart<N>,
    SymOp<N, T, W>: Display + FromStr<Err = Error> + Debug + PartialEq,
{
    let text = op.to_string();
    assert_eq!(text.parse(), Ok(op), "{setting}: {text}");
    if let Some((coordinates, _)) = text.split_once(" [") {
        let entry = if op.has_time_reversal() { "-1" } else { "+1" };
        let spelled = format!("{coordinates},{entry}");
        assert_eq!(spelled.parse(), Ok(op), "{setting}: {spelled}");
    }
}

/// The operation without time reversal, with time reversal as an operation of a magnetic group
/// both without and with it, read back; the text of each refused as the other kind.
fn reads_back_in_both_kinds<const N: usize, W: TranslationPart<N>>(
    setting: &str,
    op: SymOp<N, NonMagnetic, W>,
) where
    SymOp<N, NonMagnetic, W>: Display + FromStr<Err = Error> + Debug + PartialEq,
    SymOp<N, Magnetic, W>: Display + FromStr<Err = Error> + Debug + PartialEq,
{
    reads_back(setting, op);
    assert!(
        matches!(
            op.to_string().parse::<SymOp<N, Magnetic, W>>(),
            Err(Error::Parse { .. })
        ),
        "{setting}: {op}"
    );
    for reverses in [false, true] {
        let magnetic: SymOp<N, Magnetic, W> = SymOp::new(
            *op.linear_part(),
            *op.translation_part(),
            Magnetic(reverses),
        )
        .unwrap();
        reads_back(setting, magnetic);
        assert!(
            matches!(
                magnetic.to_string().parse::<SymOp<N, NonMagnetic, W>>(),
                Err(Error::Parse { .. })
            ),
            "{setting}: {magnetic}"
        );
    }
}

/// A point operation reads as the affine one without translation.
fn reads_as_affine<const N: usize>(setting: &str, op: PointOp<N>)
where
    PointOp<N>: Display + Debug,
    AffineOp<N>: FromStr<Err = Error> + Debug + PartialEq,
{
    let affine = AffineOp::new(*op.linear_part(), Vector::zero(), NonMagnetic).unwrap();
    assert_eq!(op.to_string().parse(), Ok(affine), "{setting}: {op}");
}

/// The coordinates of a general position whose constant term, with a centring added, is not zero
/// modulo the lattice, its first `periodic` coordinates taken modulo 1.
fn translated(coordinates: &[&str], centrings: &[[Rational; 2]], periodic: usize) -> usize {
    let mut count = 0;
    for c in centrings {
        for text in coordinates {
            let (_, t) = common::coordinates::coordinates(text);
            let nonzero = (0..2).any(|i| {
                let x = t[i].checked_add(c[i]).unwrap();
                let reduced = if i < periodic { x.fract() } else { x };
                !reduced.is_zero()
            });
            count += usize::from(nonzero);
        }
    }
    count
}

/// The operations with a translation part that the plane groups of ITA 2016 Chapter 2.2
/// (pp. 176–192) and the frieze groups of ITC Vol. E (2010) Part 2 (pp. 32–38) print: the
/// coordinates of each general position with each centring of the page, whose constant term is
/// not zero modulo the lattice (ℤ² in the plane, ℤa of a frieze group).
fn printed_translated() -> usize {
    let mut count = 0;
    let document = Document::parse(&common::read(common::plane_groups::PLANE_GROUPS));
    for page in common::plane_groups::pages(&document) {
        let positions = page.positions();
        let general = &positions.column_cells("Coordinates").unwrap()[0];
        let centrings: Vec<[Rational; 2]> = match page.section.field("Centring") {
            Some(field) => field
                .split_whitespace()
                .map(|c| {
                    let inner = c.trim_start_matches('(').trim_end_matches(")+");
                    let (_, t) = common::coordinates::coordinates(inner);
                    [t[0], t[1]]
                })
                .collect(),
            None => vec![[Rational::ZERO; 2]],
        };
        let coordinates: Vec<&str> = general.split("; ").collect();
        count += translated(&coordinates, &centrings, 2);
    }
    let document = Document::parse(&common::read(common::frieze::FRIEZE_GROUPS));
    for (_, page) in common::frieze::pages(&document) {
        let table = page.tables().unwrap().remove(0);
        let general = &table.column_cells("Coordinates").unwrap()[0];
        let coordinates: Vec<&str> = general.split("; ").collect();
        count += translated(&coordinates, &[[Rational::ZERO; 2]], 1);
    }
    count
}

#[test]
fn every_operation_of_the_catalogue_reads_back_from_its_text() {
    let mut count = 0;
    for (setting, op) in operations!(CrystalClass) {
        reads_back_in_both_kinds(&setting, op);
        reads_as_affine(&setting, op);
        count += 1;
    }
    for (setting, op) in operations!(MagneticPointGroup) {
        reads_back(&setting, op);
        count += 1;
    }
    for (setting, op) in operations!(PlanePointGroup) {
        reads_back_in_both_kinds(&setting, op);
        reads_as_affine(&setting, op);
        count += 1;
    }
    for (setting, op) in operations!(LinePointGroup) {
        reads_back_in_both_kinds(&setting, op);
        reads_as_affine(&setting, op);
        count += 1;
    }
    let mut translated = 0;
    for (setting, op) in operations!(PlaneGroup)
        .into_iter()
        .chain(operations!(FriezeGroup))
    {
        reads_back_in_both_kinds(&setting, op);
        if !op.translation_part().is_zero() {
            assert!(op.to_string().parse::<PointOp<2>>().is_err(), "{setting}");
            translated += 1;
        }
        count += 1;
    }
    for (setting, op) in operations!(LineGroup) {
        reads_back_in_both_kinds(&setting, op);
        count += 1;
    }
    // The operations with a translation of the plane and frieze groups, as their pages print
    // them.
    let printed = printed_translated();
    assert!(printed > 0);
    assert_eq!(translated, printed);
    // 50 settings of the crystal classes, 206 of the magnetic point groups, 12 of the plane point
    // groups, 2 of the line point groups, 17 plane groups, 7 frieze groups and 2 line groups, with
    // all their operations.
    assert_eq!(count, 3021);
}

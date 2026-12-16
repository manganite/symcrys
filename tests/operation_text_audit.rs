//! Every operation of every setting of every family reads back from its text as the same operation
//! (`docs/conventions.md`, "Text form of operations"), in one, two and three dimensions: point and
//! affine operations, without time reversal and, as the operations of a magnetic group, with time
//! reversal and without; a magnetic one also from its time reversal written as a last entry ±1.
//! The text of an operation of one kind is refused as an operation of the other, where the kinds
//! differ in what the text gives.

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
    AffineOp, CatalogueKey, Error, Magnetic, NonMagnetic, PointOp, SymOp, TimeReversal,
    TranslationPart, Vector,
};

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
    // The operations with a translation of the plane and frieze groups: of pg 1, pmg 2, pgg 2,
    // cm 2, c2mm 4, p4gm 4 (ITA 2016 Chapter 2.2), of p11g 1 and p2mg 2 (ITC Vol. E, Part 2).
    assert_eq!(translated, 18);
    // 50 settings of the crystal classes, 206 of the magnetic point groups, 12 of the plane point
    // groups, 2 of the line point groups, 17 plane groups, 7 frieze groups and 2 line groups, with
    // all their operations.
    assert_eq!(count, 3021);
}

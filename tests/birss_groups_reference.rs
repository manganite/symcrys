//! The point groups and magnetic point groups of R. R. Birss, _Symmetry and Magnetism_ (1966), a
//! second print check (`GUIDE.md` §2), read from `references/birss/`: the generating matrices
//! σ(0)–σ(9) of eq. (2.17) (pp. 48–49), the 32 classes of Table 3 (pp. 36–38) and the 90 magnetic
//! point groups of Table 6 (pp. 91–98), with the errata the transcriptions record.
//!
//! Each group is generated from its printed generating matrices in Birss's Cartesian frame, has
//! the printed order and the printed operations, and is carried into the Cartesian frame of the
//! crate's standard setting by a proper orthogonal change of frame Q found from the operations
//! alone (`common::birss::candidate_frames`): Q·W·Qᵀ, for the operations W of Birss, are exactly
//! the Cartesian operations of that setting, with their time reversal. Birss's frame itself is
//! the frame of one setting of the crate for every group (Q the identity). Its symbols are read
//! as the same group, its Schoenflies symbol is the crate's, and its Shubnikov symbol, in the
//! notation of the crate, is the crate's.

mod common;

use std::collections::BTreeSet;
use std::str::FromStr;

use common::birss::{
    self, Class3, Magnetic6, Op, Operator, element, frame_onto, generate, ops_of, same_group,
    table_3, table_6,
};
use symcrys::crystal_classes::CrystalClass;
use symcrys::magnetic_point_groups::MagneticPointGroup;

/// Every operation of the group is named by exactly one printed operator, and every operator
/// names as many operations as it says.
fn check_operators(printed: &str, group: &[Op], what: &str) {
    let operators: Vec<Operator> = printed.split(", ").map(Operator::parse).collect();
    let mut named = vec![0; operators.len()];
    for op in group {
        let e = element(op);
        let by: Vec<usize> = (0..operators.len())
            .filter(|&k| operators[k].names(&e))
            .collect();
        assert_eq!(by.len(), 1, "{what}: {e:?} is named by {by:?} of {printed}");
        named[by[0]] += 1;
    }
    for (o, n) in operators.iter().zip(named) {
        assert_eq!(n, o.count, "{what}: the operations of {}", o.text);
    }
}

/// A Shubnikov symbol of Birss in the notation of the crate: the overbar (`-` before its digit)
/// as U+0305 and the underline (`'`) as U+0332 after the character, the underline first, and `·`
/// for the centred dot.
fn shubnikov(birss: &str) -> String {
    let mut out = String::new();
    let mut chars = birss.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => out.push('·'),
            ':' | '/' => out.push(c),
            '-' => {
                let digit = chars.next().expect("a digit after an overbar");
                out.push(digit);
                if chars.next_if_eq(&'\'').is_some() {
                    out.push('\u{332}');
                }
                out.push('\u{305}');
            }
            '0'..='9' | 'm' => {
                out.push(c);
                if chars.next_if_eq(&'\'').is_some() {
                    out.push('\u{332}');
                }
            }
            _ => panic!("unreadable Shubnikov symbol: {birss}"),
        }
    }
    out
}

/// A Schoenflies symbol of Table 3 with subscripts inline, and the alternatives Birss gives in
/// parentheses: `C<sub>i</sub>(S<sub>2</sub>)` → `Ci`, `[S2]`.
fn schoenflies(printed: &str) -> (String, Vec<String>) {
    let plain = printed.replace("<sub>", "").replace("</sub>", "");
    match plain.split_once('(') {
        Some((main, rest)) => (
            main.to_string(),
            vec![
                rest.strip_suffix(')')
                    .expect("a closing bracket")
                    .to_string(),
            ],
        ),
        None => (plain, Vec::new()),
    }
}

/// A full symbol without its spaces and its entries `1`, as Birss writes the full symbols: `-3 1
/// 2/m` → `-32/m`, `1 2/m 1` → `2/m`; `1` stays.
fn without_ones(full: &str) -> String {
    let kept: String = full.split(' ').filter(|e| *e != "1").collect();
    if kept.is_empty() {
        "1".to_string()
    } else {
        kept
    }
}

// --- σ(0)–σ(9) -----------------------------------------------------------------------------------

/// Birss eq. (2.17), pp. 48–49: each generating matrix is orthogonal and is the operation its
/// symbol names; σ(9), printed without a symbol, is a threefold rotation about [111].
#[test]
fn the_generating_matrices_are_the_operations_their_symbols_name() {
    let sigmas = birss::sigmas();
    assert_eq!(sigmas.len(), 10);
    for (n, s) in sigmas.iter().enumerate() {
        let m = &s.matrix;
        assert!(
            birss::close(&birss::mul(m, &birss::transpose(m)), &birss::IDENTITY),
            "σ({n}) is orthogonal"
        );
        let op = Op {
            matrix: *m,
            primed: false,
        };
        let group = generate(&[op]);
        if s.symbol.is_empty() {
            assert_eq!(n, 9);
            assert!(s.operation.starts_with("threefold rotation about [111]"));
            let e = element(&op);
            let third = 1.0 / 3f64.sqrt();
            assert!(e.det == 1 && e.order == 3, "σ(9): {e:?}");
            let dot: f64 = e.axis.unwrap().iter().map(|x| x * third).sum();
            assert!((dot.abs() - 1.0).abs() < birss::CLOSE, "σ(9): {e:?}");
            // (x, y, z) → (y, z, x), as printed.
            assert!(birss::close(
                m,
                &[[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]]
            ));
            continue;
        }
        let symbol = s
            .symbol
            .strip_prefix('[')
            .and_then(|x| x.strip_suffix(']'))
            .unwrap_or_else(|| panic!("σ({n}): unreadable symbol {}", s.symbol));
        // The operator names σ(N) itself; a rotation of order 3 or more named without ± names
        // one of the two senses, so that σ(N) and its inverse are named together.
        let named = if element(&op).order > 2 {
            format!("±{symbol}")
        } else {
            symbol.to_string()
        };
        let operator = Operator::parse(&named);
        assert!(operator.names(&element(&op)), "σ({n}): {symbol}");
        let others: Vec<&Op> = group
            .iter()
            .filter(|g| operator.names(&element(g)))
            .collect();
        assert_eq!(others.len(), operator.count, "σ({n}): {symbol}");
    }
}

// --- Table 3: the 32 classes ---------------------------------------------------------------------

/// Birss Table 3 (pp. 36–38): each of the 32 rows generates a group of the printed number of
/// operations, named by the printed symmetry operations.
#[test]
fn the_32_classes_have_the_printed_operations_and_orders() {
    let classes = table_3();
    assert_eq!(classes.len(), 32);
    for c in &classes {
        assert_eq!(c.group.len(), c.number, "{}: the order", c.short);
        check_operators(&c.operations, &c.group, &c.short);
    }
}

/// The crystal class a row of Table 3 names: its abbreviated and its full symbol name it, and the
/// full symbol is the crate's of the standard setting as Birss writes full symbols, without spaces
/// and entries `1` (`without_ones`). Birss's symbol names the class, not his frame: the class -6m2
/// has his frame in the setting -62m.
fn class_of_row(c: &Class3) -> CrystalClass {
    let class = CrystalClass::from_str(&c.short)
        .unwrap_or_else(|e| panic!("{}: not a class: {e}", c.short));
    assert_eq!(
        CrystalClass::from_str(&c.full).ok(),
        Some(class),
        "{}: the full symbol {}",
        c.short,
        c.full
    );
    assert_eq!(
        without_ones(class.standard_setting().full_symbol()),
        c.full.replace(' ', ""),
        "{}: the full symbol",
        c.short
    );
    class
}

/// Birss Table 3 (pp. 36–38): each row is a crystal class of the crate, once each. A change of
/// frame found from the operations carries Birss's group onto the Cartesian operations of the
/// standard setting, and Birss's frame is that of a setting of the class: the monoclinic classes
/// have their axis along z (unique axis c), 32, 3m and -3m their twofold axes and mirror normals
/// along y (the settings 312, 31m, -31m), -6m2 its twofold axes along x (the setting -62m), as
/// Table 4a states the axes. Its system, order, Schoenflies symbol (without the alternatives Birss
/// gives in parentheses) and Shubnikov symbol are the crate's.
#[test]
fn the_32_classes_are_the_crystal_classes_in_a_frame_found_from_their_operations() {
    let classes = table_3();
    let mut seen = BTreeSet::new();
    let mut own_frame = Vec::new();
    for c in &classes {
        let class = class_of_row(c);
        assert!(seen.insert(class), "{}: a class twice", c.short);
        assert_eq!(
            class.crystal_system(),
            birss::system(&c.system),
            "{}",
            c.short
        );
        assert_eq!(class.order(), c.number, "{}", c.short);
        assert_eq!(
            schoenflies(&c.schoenflies).0,
            class.schoenflies_symbol(),
            "{}",
            c.short
        );
        assert_eq!(
            shubnikov(&c.shubnikov),
            class.shubnikov_symbol(),
            "{}",
            c.short
        );
        let target = ops_of(class.standard_setting().cartesian_operations());
        assert!(
            frame_onto(&c.group, &target).is_some(),
            "{}: no frame onto the standard setting",
            c.short
        );
        let own = class
            .settings()
            .iter()
            .find(|s| same_group(&c.group, &ops_of(s.cartesian_operations())))
            .unwrap_or_else(|| panic!("{}: Birss's frame is no setting", c.short));
        if !own.is_standard() {
            own_frame.push(format!("{} {own}", c.short));
        }
    }
    assert_eq!(seen.len(), 32);
    // The classes whose frame in Birss is not that of the standard setting.
    assert_eq!(
        own_frame,
        [
            "2 1 1 2",
            "m 1 1 m",
            "2/m 1 1 2/m",
            "32 3 1 2",
            "3m 3 1 m",
            "-3m -3 1 2/m",
            "-6m2 -6 2 m",
        ]
    );
}

/// Of the Schoenflies symbols Birss gives in parentheses beside the first, the crate reads those
/// that ITC Vol. D Table 1.5.2.3 (pp. 111–112) writes for a class (`S6` for -3,
/// `docs/process/conventions.md`, "Symbols"), as the class of its row, and none of the others.
#[test]
fn the_schoenflies_alternatives_of_table_3_are_read_where_itc_writes_them() {
    let classes = table_3();
    let mut alternatives = Vec::new();
    for c in &classes {
        let class = class_of_row(c);
        for a in schoenflies(&c.schoenflies).1 {
            let read = CrystalClass::from_str(&a).ok();
            assert!(read.is_none() || read == Some(class), "{a}");
            alternatives.push((a, read.is_some()));
        }
    }
    let table = common::magnetic::table_1_5_2_3();
    let itc: BTreeSet<&str> = table
        .column_cells("Schoenflies")
        .unwrap()
        .into_iter()
        .filter(|s| !common::magnetic::is_black_white(s))
        .collect();
    for (a, read) in &alternatives {
        assert_eq!(*read, itc.contains(a.as_str()), "{a}");
    }
    assert!(alternatives.iter().any(|(_, read)| *read));
    assert!(alternatives.iter().any(|(_, read)| !*read));
}

// --- Table 6: the 90 magnetic point groups -----------------------------------------------------

/// Birss Table 6 (pp. 91–98): 90 rows, 32 classical groups and 58 with time reversal. The
/// generating matrices of a classical group generate it; for the others the additional matrix
/// with time reversal doubles the classical subgroup, whose operations are those without time
/// reversal, and no operation occurs with and without it. Every operation is named by the printed
/// operators.
#[test]
fn the_90_magnetic_point_groups_have_the_printed_operators() {
    let groups = table_6();
    assert_eq!(groups.len(), 90);
    let mut magnetic = 0;
    for g in &groups {
        let what = &g.symbol;
        if g.additional.is_some() {
            magnetic += 1;
            assert_eq!(g.group.len(), 2 * g.subgroup.len(), "{what}: the order");
            let unprimed: Vec<Op> = g.group.iter().filter(|o| !o.primed).copied().collect();
            assert!(
                same_group(&unprimed, &g.subgroup),
                "{what}: the classical subgroup"
            );
            for o in g.group.iter().filter(|o| o.primed) {
                assert!(
                    !unprimed.iter().any(|u| birss::close(&u.matrix, &o.matrix)),
                    "{what}: an operation with and without time reversal"
                );
            }
        } else {
            assert_eq!(g.subgroup_symbol, "-", "{what}");
            assert_eq!(g.subgroup_shubnikov, "-", "{what}");
            assert!(same_group(&g.group, &g.subgroup), "{what}");
        }
        check_operators(&g.operators, &g.group, what);
    }
    assert_eq!(magnetic, 58);
}

/// The magnetic point group a row of Table 6 names.
fn group_of_row(g: &Magnetic6) -> MagneticPointGroup {
    MagneticPointGroup::from_str(&g.symbol)
        .unwrap_or_else(|e| panic!("{}: not a magnetic point group: {e}", g.symbol))
}

/// Birss Table 6 (pp. 91–98): each row is a white or black-and-white group of the crate, the 90
/// once each. A change of frame found from the operations carries Birss's group, with its time
/// reversal, onto the Cartesian operations of the standard setting, and Birss's frame is that of a
/// setting of the group: as for the classes, the monoclinic groups have their axis along z, the
/// trigonal and hexagonal ones the elements of the second position of Birss's symbol along y and
/// those of the third along x, so that a symbol of Birss read along ITC's symmetry directions
/// names the setting turned by 30° (`-6'2m'` is in the frame of `-6' m' 2`; `6'/mm'm`, the
/// crate's `6'/mmm'`, in that of its standard setting `6'/m 2'/m 2/m'`). Its system and Shubnikov
/// symbol are the crate's; its classical subgroup, by both its symbols, is the crate's unitary
/// subgroup.
#[test]
fn the_90_magnetic_point_groups_are_the_crates_in_a_frame_found_from_their_operations() {
    let groups = table_6();
    let mut seen = BTreeSet::new();
    let mut own_frame = Vec::new();
    for g in &groups {
        let what = &g.symbol;
        let group = group_of_row(g);
        assert!(
            !matches!(group, MagneticPointGroup::Grey(_)),
            "{what}: a grey group"
        );
        assert!(seen.insert(group), "{what}: a group twice");
        assert_eq!(group.crystal_system(), birss::system(&g.system), "{what}");
        assert_eq!(group.order(), g.group.len(), "{what}");
        assert_eq!(shubnikov(&g.shubnikov), group.shubnikov_symbol(), "{what}");
        let target = ops_of(group.standard_setting().cartesian_operations());
        assert!(
            frame_onto(&g.group, &target).is_some(),
            "{what}: no frame onto the standard setting"
        );
        let own = group
            .settings()
            .iter()
            .find(|s| same_group(&g.group, &ops_of(s.cartesian_operations())))
            .unwrap_or_else(|| panic!("{what}: Birss's frame is no setting"));
        if !own.is_standard() {
            own_frame.push(format!("{what} {own}"));
        }
        let unitary = group.standard_setting().unitary_subgroup().key();
        if g.additional.is_some() {
            let printed = CrystalClass::from_str(&g.subgroup_symbol)
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(printed, unitary, "{what}: the classical subgroup");
            assert_eq!(
                shubnikov(&g.subgroup_shubnikov),
                unitary.shubnikov_symbol(),
                "{what}"
            );
        } else {
            assert_eq!(group, MagneticPointGroup::White(unitary), "{what}");
        }
    }
    assert_eq!(seen.len(), 90);
    // The groups whose frame in Birss is not that of the standard setting.
    assert_eq!(
        own_frame,
        [
            "2 1 1 2",
            "2' 1 1 2'",
            "m 1 1 m",
            "m' 1 1 m'",
            "2/m 1 1 2/m",
            "2'/m' 1 1 2'/m'",
            "2/m' 1 1 2/m'",
            "2'/m 1 1 2'/m",
            "m'm'm 2'/m' 2'/m' 2/m",
            "32 3 1 2",
            "32' 3 1 2'",
            "3m 3 1 m",
            "3m' 3 1 m'",
            "-3m -3 1 2/m",
            "-3m' -3 1 2'/m'",
            "-3'm' -3' 1 2/m'",
            "-3'm -3' 1 2'/m",
            "6'22' 6' 2' 2",
            "6'mm' 6' m' m",
            "-6m2 -6 2 m",
            "-6'2m' -6' m' 2",
            "-6'm2' -6' 2' m",
            "-6m'2' -6 2' m'",
            "6'/m'mm' 6'/m' 2'/m' 2/m",
        ]
    );
}

// --- Errata ------------------------------------------------------------------------------------

/// The erratum of the row `key` of an errata table, the only one.
fn erratum(errata: &common::markdown::Table, key: &str) -> Vec<String> {
    let mut found = errata.rows.iter().filter(|e| e[0] == key);
    let e = found
        .next()
        .unwrap_or_else(|| panic!("an erratum of {key}"))
        .clone();
    assert!(found.next().is_none(), "one erratum of {key}");
    e
}

/// The printed row of a table of Birss whose symbol, in its second column, is `symbol`.
fn printed_row(table: &common::markdown::Table, symbol: &str) -> Vec<String> {
    table
        .rows
        .iter()
        .find(|r| r[1] == symbol)
        .unwrap_or_else(|| panic!("no row {symbol}"))
        .clone()
}

/// The errata of Table 3 correct entries that contradict their row or another table: as printed,
/// the generating matrices of 6mm give fewer operations than the printed order; those of -6m2
/// give a group of the class without an element along the axes of reference that Table 4a prints
/// for it (`-2//y`), where Table 6 prints the generating matrices of the correction. Each printed
/// entry is that of its erratum.
#[test]
fn the_printed_entries_the_errata_of_table_3_correct_contradict_their_row_or_another_table() {
    let sigmas = birss::sigmas();
    let printed_3 = birss::table(birss::TABLE_3, &birss::TABLE_3_HEADER);
    let errata_3 = birss::errata(birss::TABLE_3, "Class");
    let row = |symbol: &str| printed_row(&printed_3, symbol);
    let six_mm = row("6mm");
    let e = erratum(&errata_3, "6mm");
    assert_eq!(e[1], "Generating matrices");
    assert_eq!(six_mm[7], e[2]);
    let order: usize = six_mm[6].parse().unwrap();
    assert!(generate(&birss::generators(&six_mm[7], &sigmas)).len() < order);
    assert_eq!(generate(&birss::generators(&e[3], &sigmas)).len(), order);

    let d3h = row("-6m2");
    let correction = erratum(&errata_3, "-6m2");
    assert_eq!(correction[1], "Generating matrices");
    assert_eq!(d3h[7], correction[2]);
    let printed = generate(&birss::generators(&d3h[7], &sigmas));
    assert_eq!(printed.len().to_string(), d3h[6]);
    check_operators(&d3h[5], &printed, "-6m2 as printed");
    // The operators of the orientation that Table 4a prints for -6m2, `n//a` as `±n_a` (`n_a` for
    // a twofold element): the printed generating matrices miss one of them, the correction has
    // them all.
    let table_4a = birss::table(birss::TABLE_4A, &birss::TABLE_4A_HEADER);
    let orientation = table_4a
        .rows
        .iter()
        .find(|r| r[1] == "-6m2")
        .map(|r| r[2].clone())
        .expect("a row -6m2 of Table 4a");
    let operators: Vec<Operator> = orientation
        .split(", ")
        .map(|statement| {
            let (op, axis) = statement
                .split_once("//")
                .unwrap_or_else(|| panic!("unreadable orientation: {statement}"));
            let both = if op.trim_start_matches('-') == "2" {
                ""
            } else {
                "±"
            };
            Operator::parse(&format!("{both}{op}_{axis}"))
        })
        .collect();
    let corrected = generate(&birss::generators(&correction[3], &sigmas));
    let names = |group: &[Op], o: &Operator| group.iter().any(|g| o.names(&element(g)));
    assert!(
        operators.iter().any(|o| !names(&printed, o)),
        "{orientation}"
    );
    assert!(
        operators.iter().all(|o| names(&corrected, o)),
        "{orientation}"
    );
    let table_6 = table_6();
    let in_table_6 = table_6
        .iter()
        .find(|g| g.symbol == "-6m2")
        .expect("a row -6m2");
    assert!(same_group(&in_table_6.group, &corrected));
}

/// The errata of Table 6 correct entries that contradict their row: the printed operator of
/// 4/m'mm names no operation of the group its generating matrices give (which has `±4_z` without
/// time reversal), and the printed additional matrix of 6'/m'mm' adds time reversal itself (the
/// grey group of its classical subgroup). Each printed entry is that of its erratum.
#[test]
fn the_printed_entries_the_errata_of_table_6_correct_contradict_their_row() {
    let sigmas = birss::sigmas();
    let printed_6 = birss::table(birss::TABLE_6, &birss::TABLE_6_HEADER);
    let errata_6 = birss::errata(birss::TABLE_6, "Group");
    let row6 = |symbol: &str| printed_row(&printed_6, symbol);
    let r = row6("4/m'mm");
    let e = erratum(&errata_6, "4/m'mm");
    assert_eq!(e[1], "Symmetry operators");
    let group = generate(
        &[r[6].as_str(), r[7].as_str()]
            .map(|t| birss::generators(t, &sigmas))
            .concat(),
    );
    assert!(r[5].split(", ").any(|t| t == e[2]));
    let printed = Operator::parse(&e[2]);
    assert!(!group.iter().any(|o| printed.names(&element(o))));
    assert!(
        group
            .iter()
            .any(|o| Operator::parse(&e[3]).names(&element(o)))
    );

    let r = row6("6'/m'mm'");
    let e = erratum(&errata_6, "6'/m'mm'");
    assert_eq!(e[1], "Additional generating matrix");
    assert_eq!(r[7], e[2]);
    let classical = generate(&birss::generators(&r[6], &sigmas));
    let group = generate(
        &[r[6].as_str(), r[7].as_str()]
            .map(|t| birss::generators(t, &sigmas))
            .concat(),
    );
    assert_eq!(group.len(), 2 * classical.len());
    assert!(
        group
            .iter()
            .any(|o| o.primed && birss::close(&o.matrix, &birss::IDENTITY))
    );
}

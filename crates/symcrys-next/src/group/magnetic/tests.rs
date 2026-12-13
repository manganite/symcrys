//! The construction gives the magnetic superfamilies of the point groups of one, two and three
//! dimensions and of the line groups with the numbers of types that ITA 2016 Table 3.6.2.1
//! (p. 853) prints, and the magnetic line groups with the operations and the magnetic point groups
//! that Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D prints.

use super::*;
use crate::catalogue::frieze::FriezeGroup;
use crate::catalogue::line::LineGroup;
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::plane::PlanePointGroup;
use crate::catalogue::point::CrystalClass;
use crate::catalogue::point_group::PointGroupKey;
use crate::catalogue::{CatalogueKey, Setting};
use crate::group::{Group, PointLaw};
use crate::math::{Matrix, Rational};
use crate::op::PointOp;
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../../../references/itc/vol-a-2016-table-3.6.2.1.md");

/// The printed numbers of types of groups F, F1′ and F(D) of a row of the table.
fn printed(row: &str) -> [usize; 3] {
    let line = TABLE
        .lines()
        .find(|l| l.starts_with(&format!("| {row} ")))
        .unwrap_or_else(|| panic!("the table has the row {row}"));
    let cells: Vec<usize> = line
        .split('|')
        .skip(2)
        .filter_map(|c| c.trim().parse().ok())
        .collect();
    let [f, grey, black_white, total] = cells[..] else {
        panic!("the row {row} has four numbers");
    };
    assert_eq!(f + grey + black_white, total, "the row {row} adds up");
    [f, grey, black_white]
}

/// The group of `member` of the superfamily of F, closed from the constructed generators.
fn closed<const N: usize>(
    family: &[PointOp<N>],
    member: Member<'_>,
    bound: usize,
) -> Group<PointLaw<N, Magnetic>> {
    Group::from_generators(PointLaw::default(), &generators(family, member), bound).unwrap()
}

/// The determinant and trace of the linear part of each operation, sorted: invariant under every
/// change of basis.
fn signature<const N: usize, T: crate::op::TimeReversal>(ops: &[PointOp<N, T>]) -> Vec<(i64, i64)> {
    let mut s: Vec<(i64, i64)> = ops
        .iter()
        .map(|op| {
            (
                op.linear_part().det().unwrap(),
                op.linear_part().trace().unwrap(),
            )
        })
        .collect();
    s.sort_unstable();
    s
}

/// The numbers of types of groups F, F1′ and F(D) of the superfamilies of the default settings of
/// the family `K`, one group F of each type.
///
/// For each F, every assignment of time reversal to its generators is closed: it gives a group
/// F(D) where the group it generates has the order of F, and otherwise F1′, since then time
/// reversal itself is a product of the generators. The pairs (F, D) are told apart by the
/// signature of D, which an equivalence of pairs keeps, so that the count can only merge types;
/// that it meets the printed number shows that it merges none.
fn counted<const N: usize, K>() -> [usize; 3]
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let mut types = [0; 3];
    for &key in K::ALL {
        let setting: Setting<K> = K::settings_of(key)[0];
        let family = setting.generators();
        let order = setting.operations().len();
        let bound = 2 * order;

        let white = closed(family, Member::White, bound);
        assert_eq!(white.order(), order, "{setting:?}: F has the order of F");
        assert!(white.elements().iter().all(|e| !e.has_time_reversal()));
        types[0] += 1;

        let grey = closed(family, Member::Grey, bound);
        assert_eq!(
            grey.order(),
            2 * order,
            "{setting:?}: F1′ has twice the order of F"
        );
        let reversal = PointOp::<N, Magnetic>::new(Matrix::identity(), (), Magnetic(true)).unwrap();
        assert!(
            grey.find(&reversal).unwrap().is_some(),
            "{setting:?}: 1′ lies in F1′"
        );
        types[1] += 1;

        let mut subgroups = BTreeSet::new();
        let mut classes = BTreeSet::new();
        for flags in 1_u32..(1 << family.len()) {
            let reversed: Vec<bool> = (0..family.len()).map(|i| flags >> i & 1 == 1).collect();
            let group = closed(family, Member::BlackWhite(&reversed), bound);
            if group.order() != order {
                assert_eq!(group.order(), 2 * order, "{setting:?} {reversed:?}: F1′");
                continue;
            }
            let unitary: Vec<PointOp<N>> = group
                .elements()
                .iter()
                .filter(|e| !e.has_time_reversal())
                .map(|e| e.with_time_reversal(crate::op::NonMagnetic))
                .collect();
            assert_eq!(
                2 * unitary.len(),
                order,
                "{setting:?} {reversed:?}: D has index 2"
            );
            // The family group F: time reversal dropped, the operations of the setting.
            let mut dropped: Vec<_> = group
                .elements()
                .iter()
                .map(|e| *e.linear_part().rows())
                .collect();
            let mut expected: Vec<_> = setting
                .operations()
                .iter()
                .map(|e| *e.linear_part().rows())
                .collect();
            dropped.sort_unstable();
            expected.sort_unstable();
            assert_eq!(
                dropped, expected,
                "{setting:?} {reversed:?}: the family group is F"
            );
            let mut members: Vec<_> = unitary.iter().map(|e| *e.linear_part().rows()).collect();
            members.sort_unstable();
            assert!(
                subgroups.insert(members),
                "{setting:?} {reversed:?}: one assignment per D"
            );
            classes.insert(signature(&unitary));
        }
        types[2] += classes.len();
    }
    types
}

#[test]
fn one_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<1, LinePointGroup>(),
        printed("One-dimensional magnetic point groups")
    );
}

#[test]
fn two_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<2, PlanePointGroup>(),
        printed("Two-dimensional magnetic point groups")
    );
}

#[test]
fn three_dimensional_point_groups_have_the_printed_magnetic_types() {
    assert_eq!(
        counted::<3, CrystalClass>(),
        printed("Three-dimensional magnetic point groups")
    );
}

#[test]
fn the_reflection_of_the_line_gives_its_superfamily() {
    // m = {1, m}: m1′ adds 1′ and m′; m(1) = {1, m′}.
    let reflection = [PointOp::<1>::new(Matrix::new([[-1]]), (), crate::op::NonMagnetic).unwrap()];
    let primed = |g: &Group<PointLaw<1, Magnetic>>| {
        let mut p: Vec<(i64, bool)> = g
            .elements()
            .iter()
            .map(|e| (e.linear_part().rows()[0][0], e.has_time_reversal()))
            .collect();
        p.sort_unstable();
        p
    };
    assert_eq!(
        primed(&closed(&reflection, Member::White, 4)),
        [(-1, false), (1, false)]
    );
    assert_eq!(
        primed(&closed(&reflection, Member::Grey, 4)),
        [(-1, false), (-1, true), (1, false), (1, true)]
    );
    assert_eq!(
        primed(&closed(&reflection, Member::BlackWhite(&[true]), 4)),
        [(-1, true), (1, false)]
    );
    assert_eq!(Member::Grey.order(2), 4);
    assert_eq!(Member::BlackWhite(&[true]).order(2), 2);
}

#[test]
#[should_panic(expected = "one entry per generator")]
fn an_assignment_of_the_wrong_length_is_a_fault_of_the_data() {
    let reflection = [PointOp::<1>::new(Matrix::new([[-1]]), (), crate::op::NonMagnetic).unwrap()];
    let _ = generators(&reflection, Member::BlackWhite(&[true, false]));
}

/// The magnetic line groups as Litvin, _Magnetic Space Groups_ (2007), Table 3 - 1D prints them
/// (pages "TABLE 3 - 1D -2", "-3", "-5", "-6", "-7").
const LINE_GROUPS: &str = include_str!(
    "../../../../../references/litvin/magnetic-space-groups-2007-magnetic-line-groups.md"
);

/// An operation (W|w) of the line with its time reversal.
type LineOperation = (i64, Rational, bool);

/// An operation as printed, `(1|0)`, `(m|1)'`.
fn printed_operation(text: &str) -> LineOperation {
    let reversed = text.ends_with('\'');
    let inner = text
        .trim_end_matches('\'')
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(')'))
        .expect("an operation is (W|w)");
    let (linear, translation) = inner.split_once('|').expect("W|w");
    let w = match linear {
        "1" => 1,
        "m" => -1,
        other => panic!("no operation {other} of the line"),
    };
    (
        w,
        Rational::integer(translation.parse().unwrap()).unwrap(),
        reversed,
    )
}

/// The operations (W, θ) of a magnetic point group of the line by its printed symbol: `1`, `m`,
/// a prime on `m`, `1'` appended for a grey group.
fn printed_point_group(symbol: &str) -> BTreeSet<(i64, bool)> {
    let (symbol, grey) = match symbol.strip_suffix("1'") {
        Some(rest) if !rest.is_empty() => (rest, true),
        _ if symbol == "1'" => ("1", true),
        _ => (symbol, false),
    };
    let mut out = BTreeSet::from([(1, false)]);
    match symbol {
        "1" => {}
        "m" => {
            out.insert((-1, false));
        }
        "m'" => {
            out.insert((-1, true));
        }
        other => panic!("no point group {other} of the line"),
    }
    if grey {
        out = out
            .into_iter()
            .flat_map(|(w, _)| [(w, false), (w, true)])
            .collect();
    }
    out
}

/// An operation of the line, as F has it.
fn line_operation(w: i64, t: i64) -> AffineOp<1> {
    AffineOp::new(
        Matrix::new([[w]]),
        Vector::new([Rational::integer(t).unwrap()]),
        crate::op::NonMagnetic,
    )
    .unwrap()
}

/// The group built from the printed generators: `t(1)` the translation of F, a prime for time
/// reversal; `(k)` the operation No. k of the first set of the group, with its time reversal
/// (`(2)` of `pm'` is (m|0)′); `1'` time reversal itself, of the grey group.
fn built_from(generators: &str, first_set: &[LineOperation]) -> Group<AffineLaw<1, Magnetic>> {
    let mut family = Vec::new();
    let mut reversed = Vec::new();
    let mut grey = false;
    for g in generators.split("; ").map(str::trim) {
        if g == "1'" {
            grey = true;
            continue;
        }
        if let Some(k) = g.strip_prefix('(').and_then(|k| k.strip_suffix(')')) {
            let (w, t, primed) = first_set[k.parse::<usize>().unwrap() - 1];
            if w == 1 && t.is_zero() {
                continue;
            }
            family.push(line_operation(w, t.numer()));
            reversed.push(primed);
        } else {
            let primed = g.ends_with('\'');
            assert_eq!(g.trim_end_matches('\''), "t(1)", "a generator");
            family.push(line_operation(1, 1));
            reversed.push(primed);
        }
    }
    let member = if grey {
        Member::Grey
    } else {
        Member::BlackWhite(&reversed)
    };
    with_translations(&family, &TranslationLattice::full(), member, 16).unwrap()
}

#[test]
fn the_magnetic_line_groups_are_built_from_their_printed_generators() {
    let sections: Vec<&str> = LINE_GROUPS.split("\n## ").skip(1).collect();
    assert_eq!(
        sections.len(),
        5,
        "the five groups F1′ and F(D) are printed"
    );
    for section in sections {
        let field = |name: &str| {
            section
                .lines()
                .find_map(|l| l.strip_prefix(name))
                .unwrap_or_else(|| panic!("{name} in {section}"))
        };
        let heading = section.lines().next().unwrap();
        // The operations as printed, by set, the first set first.
        let mut rows: Vec<(String, LineOperation)> = Vec::new();
        for line in section.lines().filter(|l| l.starts_with("| ")) {
            // The escaped bar of (W\|w) is no border of a cell.
            let row = line.replace("\\|", "/");
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            if let [_, set, _, _, op, _] = cells[..]
                && (op.starts_with("(1/") || op.starts_with("(m/"))
            {
                rows.push((set.to_owned(), printed_operation(&op.replace('/', "|"))));
            }
        }
        let first = rows[0].0.clone();
        let first_set: Vec<LineOperation> = rows
            .iter()
            .filter(|(set, _)| *set == first)
            .map(|(_, op)| *op)
            .collect();
        let group = built_from(field("Generators selected: "), &first_set);
        let lattice = group.law().lattice();
        let mut printed: Vec<LineOperation> = rows
            .iter()
            .map(|&(_, (w, t, reversed))| {
                (w, lattice.reduce(&Vector::new([t])).unwrap()[0], reversed)
            })
            .collect();
        printed.sort();
        let mut built: Vec<LineOperation> = group
            .elements()
            .iter()
            .map(|e| {
                (
                    e.linear_part().rows()[0][0],
                    e.translation_vector()[0],
                    e.has_time_reversal(),
                )
            })
            .collect();
        built.sort();
        assert_eq!(built, printed, "{heading}");
        // An anti-translation halves the lattice of the translations without time reversal.
        let anti = section.contains("| (1)' + |");
        assert_eq!(
            lattice.basis()[0].components()[0],
            if anti { 2 } else { 1 },
            "{heading}"
        );
        // The magnetic point group, (W, w, θ) ↦ (W, θ), as the headline prints it.
        let symbol = field("Headline: ")
            .split("| point group ")
            .nth(1)
            .unwrap()
            .trim();
        let (point, _) = crate::group::point_group_map::point_images(group.elements());
        let image: BTreeSet<(i64, bool)> = point
            .iter()
            .map(|p| (p.linear_part().rows()[0][0], p.has_time_reversal()))
            .collect();
        assert_eq!(
            image.len(),
            point.len(),
            "{heading}: the images are distinct"
        );
        assert_eq!(image, printed_point_group(symbol), "{heading}");
    }
}

/// The numbers of types of the magnetic line groups, F, F1′ and F(D), from the two line groups:
/// their generators with the translation t(1) of their lattice, each assignment of time reversal
/// closed. An F(D) is told apart by the index of the lattice of its translations without time
/// reversal and by its magnetic point group, which an equivalence of groups keeps, so that the
/// count can only merge types; that it meets the printed number shows that it merges none.
#[test]
fn line_groups_have_the_printed_magnetic_types() {
    let lattice = TranslationLattice::full();
    let mut types = [0; 3];
    for &key in LineGroup::ALL {
        let setting: Setting<LineGroup> = key.default_setting();
        let mut family: Vec<AffineOp<1>> = vec![line_operation(1, 1)];
        family.extend_from_slice(setting.generators());
        let order = setting.operations().len();
        let white = with_translations(&family, &lattice, Member::White, 16).unwrap();
        assert_eq!(white.order(), order, "{key:?}: F");
        assert_eq!(white.law().lattice(), &lattice, "{key:?}: F");
        types[0] += 1;
        let grey = with_translations(&family, &lattice, Member::Grey, 16).unwrap();
        assert_eq!(grey.order(), 2 * order, "{key:?}: F1′");
        types[1] += 1;
        let mut classes = BTreeSet::new();
        for flags in 1_u32..(1 << family.len()) {
            let reversed: Vec<bool> = (0..family.len()).map(|i| flags >> i & 1 == 1).collect();
            let group =
                with_translations(&family, &lattice, Member::BlackWhite(&reversed), 16).unwrap();
            let index = group.law().lattice().basis()[0].components()[0];
            let (point, _) = crate::group::point_group_map::point_images(group.elements());
            let mut image: Vec<(i64, bool)> = point
                .iter()
                .map(|p| (p.linear_part().rows()[0][0], p.has_time_reversal()))
                .collect();
            image.sort_unstable();
            // The line groups have no centring, so that 1′ in the image with the lattice of F is
            // time reversal itself.
            if image.contains(&(1, true)) && index == 1 {
                // Time reversal itself is a product of the generators: F1′.
                assert_eq!(group.order(), 2 * order, "{key:?} {reversed:?}: F1′");
                continue;
            }
            // D has index 2: the order of F with the lattice of F, twice it with L_D.
            let expected = if index == 2 { 2 * order } else { order };
            assert_eq!(group.order(), expected, "{key:?} {reversed:?}");
            classes.insert((index, image));
        }
        types[2] += classes.len();
    }
    assert_eq!(types, printed("One-dimensional magnetic space groups"));
}

/// An operation of N-dimensional space, as F has it, its translation in halves.
fn operation<const N: usize>(w: [[i64; N]; N], halves: [i64; N]) -> AffineOp<N> {
    AffineOp::new(
        Matrix::new(w),
        Vector::new(halves.map(|h| Rational::new(h, 2).unwrap())),
        crate::op::NonMagnetic,
    )
    .unwrap()
}

/// The operations (W, w, θ) of a group, sorted.
fn elements<const N: usize>(
    group: &Group<AffineLaw<N, Magnetic>>,
) -> Vec<([[i64; N]; N], [Rational; N], bool)> {
    let mut out: Vec<_> = group
        .elements()
        .iter()
        .map(|e| {
            (
                *e.linear_part().rows(),
                *e.translation_vector().components(),
                e.has_time_reversal(),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn an_anti_centring_keeps_the_lattice_and_an_anti_translation_halves_it() {
    let one = [[1, 0], [0, 1]];
    let two = [[-1, 0], [0, -1]];
    let m = [[-1, 0], [0, 1]];
    let lattice = TranslationLattice::full();
    let t10 = operation(one, [2, 0]);
    let t01 = operation(one, [0, 2]);
    let centring = operation(one, [1, 1]);
    let half = Rational::new(1, 2).unwrap();
    let zero = Rational::ZERO;
    // c2mm with the centring combined with time reversal: modulo ℤ² the operations (W|0) and
    // (W|1/2,1/2)′ for the four W of 2mm, each W with and without time reversal.
    let family = [
        t10,
        t01,
        centring,
        operation(two, [0, 0]),
        operation(m, [0, 0]),
    ];
    let group = with_translations(
        &family,
        &lattice,
        Member::BlackWhite(&[false, false, true, false, false]),
        16,
    )
    .unwrap();
    assert_eq!(group.law().lattice(), &lattice);
    let mut expected: Vec<_> = [one, two, m, [[1, 0], [0, -1]]]
        .into_iter()
        .flat_map(|w| [(w, [zero, zero], false), (w, [half, half], true)])
        .collect();
    expected.sort();
    assert_eq!(elements(&group), expected);
    let (point, _) = crate::group::point_group_map::point_images(group.elements());
    assert_eq!(point.len(), 8, "the magnetic point group 2mm1′ is grey");
    // p2 with t(1,0) combined with time reversal: the lattice spanned by (2,0) and (0,1), the
    // operations (W|0) and (W|1,0)′ for W = 1, 2.
    let family = [t10, t01, operation(two, [0, 0])];
    let group = with_translations(
        &family,
        &lattice,
        Member::BlackWhite(&[true, false, false]),
        16,
    )
    .unwrap();
    let basis: Vec<[i64; 2]> = group
        .law()
        .lattice()
        .basis()
        .iter()
        .map(|b| *b.components())
        .collect();
    assert_eq!(basis, [[2, 0], [0, 1]]);
    let mut expected: Vec<_> = [one, two]
        .into_iter()
        .flat_map(|w| [(w, [zero, zero], false), (w, [Rational::ONE, zero], true)])
        .collect();
    expected.sort();
    assert_eq!(elements(&group), expected);
}

#[test]
fn a_lattice_without_its_translations_among_the_generators_or_a_group_above_the_bound_is_refused() {
    let lattice = TranslationLattice::full();
    let reflection = line_operation(-1, 0);
    assert!(matches!(
        with_translations(&[reflection], &lattice, Member::White, 16),
        Err(Error::InvalidInput { .. })
    ));
    let family = [line_operation(1, 1), reflection];
    assert!(matches!(
        with_translations(&family, &lattice, Member::Grey, 3),
        Err(Error::OrderExceeded { bound: 3 })
    ));
}

/// The lattice of a group, by the vectors of its basis.
fn basis<const N: usize>(group: &Group<AffineLaw<N, Magnetic>>) -> Vec<[i64; N]> {
    group
        .law()
        .lattice()
        .basis()
        .iter()
        .map(|b| *b.components())
        .collect()
}

#[test]
fn a_lattice_of_lower_rank_keeps_or_halves_its_one_vector() {
    let lattice = FriezeGroup::lattice();
    let one = [[1, 0], [0, 1]];
    let m = [[1, 0], [0, -1]];
    let zero = Rational::ZERO;
    // p11m, its reflection x,−y in the line along a (ITC Vol. E, p. 35): with t(1,0) combined
    // with time reversal the lattice of (2,0) and the operations (W|0) and (W|1,0)′; with the
    // reflection combined with time reversal the lattice of F and (1|0), (m|0)′.
    let family = [operation(one, [2, 0]), operation(m, [0, 0])];
    let group =
        with_translations(&family, &lattice, Member::BlackWhite(&[true, false]), 16).unwrap();
    assert_eq!(basis(&group), [[2, 0]]);
    let mut expected: Vec<_> = [one, m]
        .into_iter()
        .flat_map(|w| [(w, [zero, zero], false), (w, [Rational::ONE, zero], true)])
        .collect();
    expected.sort();
    assert_eq!(elements(&group), expected);
    let group =
        with_translations(&family, &lattice, Member::BlackWhite(&[false, true]), 16).unwrap();
    assert_eq!(group.law().lattice(), &lattice);
    let mut expected = [(one, [zero, zero], false), (m, [zero, zero], true)];
    expected.sort();
    assert_eq!(elements(&group), expected);
}

/// The operations (W, θ) of a group, each with its intrinsic translation v/k, (W, w)ᵏ = (I, v)
/// for k the order of W, modulo the lattice of the group; sorted. A shift p of the origin keeps
/// v, (I − Wᵏ)p = 0, and a vector of the lattice added to w changes v/k by its projection onto
/// the vectors W fixes, which for the operations of a frieze group is a vector of the lattice.
/// Unlike the magnetic point group, it tells apart groups with an anti-translation.
fn intrinsic<const N: usize>(
    group: &Group<AffineLaw<N, Magnetic>>,
) -> Vec<([[i64; N]; N], bool, [Rational; N])> {
    let mut out: Vec<_> = group
        .elements()
        .iter()
        .map(|e| {
            let (mut power, mut k) = (*e, 1);
            while *power.linear_part() != Matrix::identity() {
                power = power.compose(e).unwrap();
                k += 1;
            }
            let k = Rational::integer(k).unwrap();
            let v = Vector::new(
                power
                    .translation_vector()
                    .components()
                    .map(|x| x.checked_div(k).unwrap()),
            );
            let v = group.law().lattice().reduce(&v).unwrap();
            (
                *e.linear_part().rows(),
                e.has_time_reversal(),
                *v.components(),
            )
        })
        .collect();
    out.sort();
    out
}

/// The frieze groups have as many magnetic types as ITA prints (Table 3.6.2.1, p. 853): one F
/// and one F1′ each, and the groups F(D) of all time-reversal assignments of the translation and
/// the generators of F, counted by the lattice of the group and by its operations (W, θ) with
/// their intrinsic translations. An equivalence of two groups maps a onto ±a, and its matrix is
/// diagonal where the groups hold a reflection, so that it keeps each W (diagonal, or ±I, which
/// commutes with every matrix) and each intrinsic translation v/k, a multiple of a, up to its
/// sign, and −v/k ≡ v/k modulo the lattice: for k = 1 v lies in the lattice of F, of index 1 or 2
/// over that of the group, and for k = 2 v is a translation without time reversal, a vector of
/// the lattice of the group. So the count can only merge types, and that it meets the printed
/// number shows that it merges none.
#[test]
fn frieze_groups_have_the_printed_magnetic_types() {
    let lattice = FriezeGroup::lattice();
    let mut types = [0; 3];
    for &key in FriezeGroup::ALL {
        let setting: Setting<FriezeGroup> = key.default_setting();
        let mut family: Vec<AffineOp<2>> = vec![operation([[1, 0], [0, 1]], [2, 0])];
        family.extend_from_slice(setting.generators());
        let order = setting.operations().len();
        let white = with_translations(&family, &lattice, Member::White, 16).unwrap();
        assert_eq!(white.order(), order, "{key:?}: F");
        assert_eq!(white.law().lattice(), &lattice, "{key:?}: F");
        types[0] += 1;
        let grey = with_translations(&family, &lattice, Member::Grey, 16).unwrap();
        assert_eq!(grey.order(), 2 * order, "{key:?}: F1′");
        types[1] += 1;
        let mut classes = BTreeSet::new();
        for flags in 1_u32..(1 << family.len()) {
            let reversed: Vec<bool> = (0..family.len()).map(|i| flags >> i & 1 == 1).collect();
            let group =
                with_translations(&family, &lattice, Member::BlackWhite(&reversed), 16).unwrap();
            let index = basis(&group)[0][0];
            // The frieze groups have no centring, so that 1′ with the lattice of F is time
            // reversal itself: F1′.
            if index == 1
                && group
                    .elements()
                    .iter()
                    .any(|e| *e.linear_part() == Matrix::identity() && e.has_time_reversal())
            {
                assert_eq!(group.order(), 2 * order, "{key:?} {reversed:?}: F1′");
                continue;
            }
            // D has index 2: the order of F with the lattice of F, twice it with L_D.
            let expected = if index == 2 { 2 * order } else { order };
            assert_eq!(group.order(), expected, "{key:?} {reversed:?}");
            classes.insert((index, intrinsic(&group)));
        }
        types[2] += classes.len();
    }
    assert_eq!(types, printed("Magnetic frieze groups"));
}

#[test]
fn a_lattice_of_space_keeps_an_anti_centring_and_halves_at_an_anti_translation() {
    let lattice = TranslationLattice::full();
    let one = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let inversion = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]];
    let zero = Rational::ZERO;
    let half = Rational::new(1, 2).unwrap();
    let translations = [
        operation(one, [2, 0, 0]),
        operation(one, [0, 2, 0]),
        operation(one, [0, 0, 2]),
    ];
    // I-1 with the body centring combined with time reversal: modulo ℤ³ the operations (W|0) and
    // (W|1/2,1/2,1/2)′ for W = 1, −1; its magnetic point group −11′ is grey.
    let mut family = translations.to_vec();
    family.push(operation(one, [1, 1, 1]));
    family.push(operation(inversion, [0, 0, 0]));
    let group = with_translations(
        &family,
        &lattice,
        Member::BlackWhite(&[false, false, false, true, false]),
        16,
    )
    .unwrap();
    assert_eq!(group.law().lattice(), &lattice);
    let mut expected: Vec<_> = [one, inversion]
        .into_iter()
        .flat_map(|w| [(w, [zero; 3], false), (w, [half; 3], true)])
        .collect();
    expected.sort();
    assert_eq!(elements(&group), expected);
    let (point, _) = crate::group::point_group_map::point_images(group.elements());
    assert_eq!(point.len(), 4, "the magnetic point group −11′ is grey");
    // P-1 with t(0,0,1) combined with time reversal: the lattice of (1,0,0), (0,1,0) and (0,0,2),
    // the operations (W|0) and (W|0,0,1)′.
    let mut family = translations.to_vec();
    family.push(operation(inversion, [0, 0, 0]));
    let group = with_translations(
        &family,
        &lattice,
        Member::BlackWhite(&[false, false, true, false]),
        16,
    )
    .unwrap();
    assert_eq!(basis(&group), [[1, 0, 0], [0, 1, 0], [0, 0, 2]]);
    let mut expected: Vec<_> = [one, inversion]
        .into_iter()
        .flat_map(|w| {
            [
                (w, [zero; 3], false),
                (w, [zero, zero, Rational::ONE], true),
            ]
        })
        .collect();
    expected.sort();
    assert_eq!(elements(&group), expected);
}

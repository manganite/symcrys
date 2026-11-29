//! The changes of cell are those of ITA 2016 Table 1.5.1.1, pp. 77–80, re-parsed from
//! `references/itc/vol-a-2016-table-1.5.1.1.md`: each printed row is written out here as the
//! cells it joins (from its printed statements), and `cell_transformation` gives the printed P
//! from the first cell to the second and the printed Q back, exactly. Checks that do not use the
//! crate: Q = P⁻¹ for every printed row, det P the ratio of the volumes of the cells, and the
//! centrings that rows 1–3 print for the monoclinic cell choices.

mod common;

use common::markdown::Document;
use symcrys_next::lattice::{
    BodyCentredTetragonalCell as Ti, CellChoice, CentredCubicCell as Cubic,
    CentredOrthorhombicCell as Centred, HexagonalCell as Hp, LatticeCell, MonoclinicCell,
    OrthorhombicSetting, PrimitiveTetragonalCell as Tp, RhombohedralCell as Hr,
    RhombohedralSetting, TripleHexagonalCell, UniqueAxis, cell_transformation,
};
use symcrys_next::math::{Matrix, Rational};

/// A fraction of the test's own, numerator and denominator in lowest terms.
type Q = (i64, i64);

const fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn q(n: i64, d: i64) -> Q {
    let g = gcd(n, d) * d.signum();
    (n / g, d / g)
}

fn plus(a: Q, b: Q) -> Q {
    q(a.0 * b.1 + b.0 * a.1, a.1 * b.1)
}

fn times(a: Q, b: Q) -> Q {
    q(a.0 * b.0, a.1 * b.1)
}

fn fraction(s: &str) -> Q {
    match s.split_once('/') {
        Some((n, d)) => q(n.parse().unwrap(), d.parse().unwrap()),
        None => q(s.parse().unwrap(), 1),
    }
}

fn parse(s: &str) -> [[Q; 3]; 3] {
    let rows: Vec<Vec<Q>> = s
        .split(';')
        .map(|r| r.split_whitespace().map(fraction).collect())
        .collect();
    std::array::from_fn(|i| std::array::from_fn(|j| rows[i][j]))
}

fn product(a: &[[Q; 3]; 3], b: &[[Q; 3]; 3]) -> [[Q; 3]; 3] {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).fold((0, 1), |s, k| plus(s, times(a[i][k], b[k][j]))))
    })
}

fn det(m: &[[Q; 3]; 3]) -> Q {
    let minor = |i: usize, j: usize, k: usize, l: usize| {
        plus(
            times(m[i][j], m[k][l]),
            times((-1, 1), times(m[i][l], m[k][j])),
        )
    };
    [
        times(m[0][0], minor(1, 1, 2, 2)),
        times((-1, 1), times(m[0][1], minor(1, 0, 2, 2))),
        times(m[0][2], minor(1, 0, 2, 1)),
    ]
    .into_iter()
    .fold((0, 1), plus)
}

fn exact(m: &[[Q; 3]; 3]) -> Matrix<Rational, 3> {
    Matrix::new(m.map(|row| row.map(|(n, d)| Rational::new(n, d).unwrap())))
}

const UNIT: [[Q; 3]; 3] = [
    [(1, 1), (0, 1), (0, 1)],
    [(0, 1), (1, 1), (0, 1)],
    [(0, 1), (0, 1), (1, 1)],
];

type Change = (LatticeCell, LatticeCell);

fn mono(unique_axis: UniqueAxis, k: u8) -> MonoclinicCell {
    MonoclinicCell {
        unique_axis,
        cell_choice: CellChoice::try_from(k).unwrap(),
    }
}

fn both(from: MonoclinicCell, to: MonoclinicCell) -> [Change; 2] {
    [
        (LatticeCell::MP(from), LatticeCell::MP(to)),
        (LatticeCell::MS(from), LatticeCell::MS(to)),
    ]
}

/// Cell choice 1 → 2, 2 → 3, 3 → 1 of one unique axis.
fn cycle(axis: UniqueAxis) -> Vec<Change> {
    (1..=3)
        .flat_map(|k| both(mono(axis, k), mono(axis, k % 3 + 1)))
        .collect()
}

/// One unique axis to another, the cell choice kept.
fn invariant(from: UniqueAxis, to: UniqueAxis) -> Vec<Change> {
    (1..=3)
        .flat_map(|k| both(mono(from, k), mono(to, k)))
        .collect()
}

/// A setting of the orthorhombic lattices to the standard one.
fn orthorhombic(s: OrthorhombicSetting) -> Vec<Change> {
    let abc = OrthorhombicSetting::Abc;
    vec![
        (LatticeCell::OP(s), LatticeCell::OP(abc)),
        (LatticeCell::OS(s), LatticeCell::OS(abc)),
        (
            LatticeCell::OI(Centred::Setting(s)),
            LatticeCell::OI(Centred::default()),
        ),
        (
            LatticeCell::OF(Centred::Setting(s)),
            LatticeCell::OF(Centred::default()),
        ),
    ]
}

fn hr(from: Hr, to: Hr) -> Vec<Change> {
    vec![(LatticeCell::HR(from), LatticeCell::HR(to))]
}

fn hp(to: Hp) -> Vec<Change> {
    vec![(LatticeCell::HP(Hp::Conventional), LatticeCell::HP(to))]
}

fn triple(r: TripleHexagonalCell, setting: RhombohedralSetting) -> Hr {
    Hr::Hexagonal(r, setting)
}

/// What each printed row states, as the cells it joins, and the ratio of the volumes of the two
/// cells (new over old), read from their centrings: a primitive cell of an I lattice has 1/2 of
/// the volume, of an F lattice 1/4, a C-centred cell of a P lattice twice, a triple cell three
/// times.
fn meaning() -> Vec<(Vec<Change>, Q)> {
    use RhombohedralSetting::{Obverse, Reverse};
    use TripleHexagonalCell::{R1, R2, R3};
    use UniqueAxis::{A, B, C};
    let rh = Hr::Rhombohedral;
    let r1 = Hr::default();
    vec![
        (cycle(B), (1, 1)),
        (cycle(C), (1, 1)),
        (cycle(A), (1, 1)),
        (invariant(B, C), (1, 1)),
        (invariant(B, A), (1, 1)),
        (invariant(C, A), (1, 1)),
        (
            vec![
                (
                    LatticeCell::OI(Centred::default()),
                    LatticeCell::OI(Centred::Primitive),
                ),
                (
                    LatticeCell::TI(Ti::Conventional),
                    LatticeCell::TI(Ti::Primitive),
                ),
                (
                    LatticeCell::CI(Cubic::Conventional),
                    LatticeCell::CI(Cubic::Primitive),
                ),
            ],
            (1, 2),
        ),
        (
            vec![
                (
                    LatticeCell::OF(Centred::default()),
                    LatticeCell::OF(Centred::Primitive),
                ),
                (
                    LatticeCell::CF(Cubic::Conventional),
                    LatticeCell::CF(Cubic::Primitive),
                ),
            ],
            (1, 4),
        ),
        (orthorhombic(OrthorhombicSetting::BaMinusC), (1, 1)),
        (orthorhombic(OrthorhombicSetting::Cab), (1, 1)),
        (orthorhombic(OrthorhombicSetting::MinusCba), (1, 1)),
        (orthorhombic(OrthorhombicSetting::Bca), (1, 1)),
        (orthorhombic(OrthorhombicSetting::AMinusCb), (1, 1)),
        (
            vec![
                (LatticeCell::TP(Tp::Conventional), LatticeCell::TP(Tp::C1)),
                (LatticeCell::TI(Ti::Conventional), LatticeCell::TI(Ti::F1)),
            ],
            (2, 1),
        ),
        (
            vec![
                (LatticeCell::TP(Tp::Conventional), LatticeCell::TP(Tp::C2)),
                (LatticeCell::TI(Ti::Conventional), LatticeCell::TI(Ti::F2)),
            ],
            (2, 1),
        ),
        (hr(rh, r1), (3, 1)),
        (hr(rh, triple(R2, Obverse)), (3, 1)),
        (hr(rh, triple(R3, Obverse)), (3, 1)),
        (hr(rh, triple(R1, Reverse)), (3, 1)),
        (hr(rh, triple(R2, Reverse)), (3, 1)),
        (hr(rh, triple(R3, Reverse)), (3, 1)),
        (hp(Hp::C1), (2, 1)),
        (hp(Hp::C2), (2, 1)),
        (hp(Hp::C3), (2, 1)),
        (hp(Hp::H1), (3, 1)),
        (hp(Hp::H2), (3, 1)),
        (hp(Hp::H3), (3, 1)),
        (hp(Hp::D1), (3, 1)),
        (hp(Hp::D2), (3, 1)),
        (hr(r1, Hr::C1), (2, 3)),
        (hr(r1, Hr::C2), (2, 3)),
        (hr(r1, Hr::C3), (2, 3)),
        (hr(r1, Hr::A1), (2, 3)),
        (hr(r1, Hr::A2), (2, 3)),
        (hr(r1, Hr::A3), (2, 3)),
        (hr(rh, Hr::C1), (2, 1)),
        (hr(rh, Hr::C2), (2, 1)),
        (hr(rh, Hr::C3), (2, 1)),
        (hr(rh, Hr::A1), (2, 1)),
        (hr(rh, Hr::A2), (2, 1)),
        (hr(rh, Hr::A3), (2, 1)),
    ]
}

struct Row {
    number: u32,
    p: [[Q; 3]; 3],
    q: [[Q; 3]; 3],
}

fn rows() -> Vec<Row> {
    let doc = Document::parse(&common::read("references/itc/vol-a-2016-table-1.5.1.1.md"));
    let table = doc.tables().unwrap().into_iter().next().expect("the table");
    let (no, p, q) = (
        table.column("No.").unwrap(),
        table.column("P").unwrap(),
        table.column("Q").unwrap(),
    );
    table
        .rows
        .iter()
        .map(|r| Row {
            number: r[no].parse().unwrap(),
            p: parse(&r[p]),
            q: parse(&r[q]),
        })
        .collect()
}

#[test]
fn every_printed_row_is_the_change_between_its_cells() {
    let rows = rows();
    assert_eq!(
        rows.iter().map(|r| r.number).collect::<Vec<_>>(),
        (1..=41).collect::<Vec<_>>()
    );
    let meaning = meaning();
    assert_eq!(meaning.len(), 41);
    for (row, (changes, volume)) in rows.iter().zip(meaning) {
        let n = row.number;
        assert_eq!(product(&row.p, &row.q), UNIT, "row {n}: Q = P⁻¹");
        assert_eq!(det(&row.p), volume, "row {n}: det P");
        assert_ne!(changes.len(), 0);
        for (from, to) in changes {
            let forward = cell_transformation(from, to).unwrap();
            assert_eq!(
                forward.linear_part(),
                &exact(&row.p),
                "row {n}: {from:?} → {to:?}"
            );
            assert!(forward.origin_shift().is_zero());
            let back = cell_transformation(to, from).unwrap();
            assert_eq!(
                back.linear_part(),
                &exact(&row.q),
                "row {n}: {to:?} → {from:?}"
            );
        }
    }
}

/// The centring vector of a cell, in its own coordinates, reduced to [0, 1).
fn centring_in(cell: LatticeCell, vector: [Q; 3]) -> [Q; 3] {
    let p = cell_transformation(LatticeCell::MS(MonoclinicCell::default()), cell).unwrap();
    let back = p.inverse().unwrap();
    let m = back.linear_part();
    std::array::from_fn(|i| {
        let x = (0..3).fold((0, 1), |s, k| {
            let e = m.get(i, k).unwrap();
            plus(s, times((e.numer(), e.denom()), vector[k]))
        });
        q(x.0.rem_euclid(x.1), x.1)
    })
}

#[test]
fn the_monoclinic_cell_choices_are_centred_as_printed() {
    // Rows 1–3 (p. 77): cell choices 1, 2, 3 of unique axis b are C, A, I centred, of c A, B, I,
    // of a B, C, I. The standard mS cell is C centred, (1/2, 1/2, 0).
    let h = (1, 2);
    let o = (0, 1);
    let letter = |c: char| match c {
        'A' => [o, h, h],
        'B' => [h, o, h],
        'C' => [h, h, o],
        'I' => [h, h, h],
        _ => unreachable!(),
    };
    for (axis, centrings) in [
        (UniqueAxis::B, "CAI"),
        (UniqueAxis::C, "ABI"),
        (UniqueAxis::A, "BCI"),
    ] {
        for (k, c) in (1..=3).zip(centrings.chars()) {
            let cell = LatticeCell::MS(mono(axis, k));
            assert_eq!(centring_in(cell, letter('C')), letter(c), "{axis} {k}");
        }
    }
}

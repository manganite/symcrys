//! The changes of cell are those of ITA 2016 Table 1.5.1.1, pp. 77–80, re-parsed from
//! `references/itc/vol-a-2016-table-1.5.1.1.md`: each printed row is written out here as the
//! cells it joins (from its printed statements), and `cell_transformation` gives the printed P
//! from the first cell to the second and the printed Q back, exactly. Checks that do not use the
//! crate: Q = P⁻¹ for every printed row, det P the ratio of the volumes of the cells, the
//! centrings that rows 1–3 print for the monoclinic cell choices, and the lattice points of the
//! cells that the captions of Figs. 1.5.1.5–1.5.1.9 (pp. 81–82) print.

mod common;

use common::markdown::Document;
use symcrys_next::lattice::{
    BodyCentredTetragonalCell as Ti, CellChoice, CentredCubicCell as Cubic,
    CentredOrthorhombicCell as Centred, HexagonalCell as Hp, LatticeCell, MonoclinicCell,
    OrthorhombicSetting, PrimitiveTetragonalCell as Tp, RhombohedralCell as Hr,
    RhombohedralSetting, TripleHexagonalCell, UniqueAxis, cell_transformation,
};
use symcrys_next::math::{Matrix, Rational, Vector};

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
            assert_eq!(
                forward.origin_shift().exact().map(Vector::is_zero),
                Some(true)
            );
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

/// The lattice points of a cell in its own coordinates, reduced to [0, 1): the images of the unit
/// vectors and the given centring vectors of the conventional cell, closed under addition.
fn points_of(conventional: LatticeCell, centrings: &[[Q; 3]], cell: LatticeCell) -> Vec<[Q; 3]> {
    let back = cell_transformation(conventional, cell)
        .unwrap()
        .inverse()
        .unwrap();
    let m = back.linear_part();
    let image = |v: [Q; 3]| -> [Q; 3] {
        std::array::from_fn(|i| {
            let x = (0..3).fold((0, 1), |s, k| {
                let e = m.get(i, k).unwrap();
                plus(s, times((e.numer(), e.denom()), v[k]))
            });
            q(x.0.rem_euclid(x.1), x.1)
        })
    };
    let o = (0, 1);
    let unit = |i: usize| std::array::from_fn(|k| if k == i { (1, 1) } else { o });
    let generators: Vec<[Q; 3]> = (0..3)
        .map(unit)
        .chain(centrings.iter().copied())
        .map(image)
        .collect();
    let mut points = vec![[o; 3]];
    loop {
        let mut grown = points.clone();
        for p in &points {
            for g in &generators {
                let sum: [Q; 3] = std::array::from_fn(|i| {
                    let x = plus(p[i], g[i]);
                    q(x.0.rem_euclid(x.1), x.1)
                });
                if !grown.contains(&sum) {
                    grown.push(sum);
                }
            }
        }
        if grown.len() == points.len() {
            break;
        }
        points = grown;
    }
    points.sort_unstable();
    points
}

/// The lattice points 0, 0, 0 and the given ones, sorted.
fn with_origin(given: &[[Q; 3]]) -> Vec<[Q; 3]> {
    let mut points = vec![[(0, 1); 3]];
    points.extend_from_slice(given);
    points.sort_unstable();
    points
}

#[test]
fn the_cells_are_centred_as_the_figures_print() {
    use RhombohedralSetting::{Obverse, Reverse};
    use TripleHexagonalCell::{R1, R2, R3};
    let (o, h, t, tt) = ((0, 1), (1, 2), (1, 3), (2, 3));
    let c_centred = with_origin(&[[h, h, o]]);
    let a_centred = with_origin(&[[o, h, h]]);
    let f_centred = with_origin(&[[o, h, h], [h, o, h], [h, h, o]]);
    let primitive = with_origin(&[]);
    // Fig. 1.5.1.6 (p. 81): obverse 0,0,0; 2/3,1/3,1/3; 1/3,2/3,2/3, reverse 0,0,0; 1/3,2/3,1/3;
    // 2/3,1/3,2/3.
    let obverse = with_origin(&[[tt, t, t], [t, tt, tt]]);
    let reverse = with_origin(&[[t, tt, t], [tt, t, tt]]);
    let hr = LatticeCell::HR(Hr::default());
    let hr_points = [[tt, t, t], [t, tt, tt]];
    for r in [R1, R2, R3] {
        let cell = LatticeCell::HR(Hr::Hexagonal(r, Obverse));
        assert_eq!(points_of(hr, &hr_points, cell), obverse, "{cell:?}");
        let cell = LatticeCell::HR(Hr::Hexagonal(r, Reverse));
        assert_eq!(points_of(hr, &hr_points, cell), reverse, "{cell:?}");
    }
    let rhombohedral = LatticeCell::HR(Hr::Rhombohedral);
    assert_eq!(points_of(hr, &hr_points, rhombohedral), primitive);
    // Fig. 1.5.1.9 (p. 82): C₁–C₃ C-centred, A₁–A₃ A-centred.
    for cell in [Hr::C1, Hr::C2, Hr::C3] {
        assert_eq!(
            points_of(hr, &hr_points, LatticeCell::HR(cell)),
            c_centred,
            "{cell:?}"
        );
    }
    for cell in [Hr::A1, Hr::A2, Hr::A3] {
        assert_eq!(
            points_of(hr, &hr_points, LatticeCell::HR(cell)),
            a_centred,
            "{cell:?}"
        );
    }
    // Fig. 1.5.1.5 (p. 81): the C-centred cells of tP and the F-centred cells of tI.
    let tp = LatticeCell::TP(Tp::Conventional);
    let ti = LatticeCell::TI(Ti::Conventional);
    let body = [[h, h, h]];
    for (c, f) in [(Tp::C1, Ti::F1), (Tp::C2, Ti::F2)] {
        assert_eq!(points_of(tp, &[], LatticeCell::TP(c)), c_centred, "{c:?}");
        assert_eq!(points_of(ti, &body, LatticeCell::TI(f)), f_centred, "{f:?}");
    }
    assert_eq!(
        points_of(ti, &body, LatticeCell::TI(Ti::Primitive)),
        primitive
    );
    // Fig. 1.5.1.7 (p. 82): the C-centred orthohexagonal cells of hP.
    let hp = LatticeCell::HP(Hp::Conventional);
    for c in [Hp::C1, Hp::C2, Hp::C3] {
        assert_eq!(points_of(hp, &[], LatticeCell::HP(c)), c_centred, "{c:?}");
    }
    // Figs. 1.5.1.3 and 1.5.1.4: the primitive cells of the I and F lattices.
    let faces = [[o, h, h], [h, o, h], [h, h, o]];
    for (lattice, centrings) in [
        (LatticeCell::OI(Centred::default()), &body[..]),
        (LatticeCell::CI(Cubic::Conventional), &body[..]),
        (LatticeCell::OF(Centred::default()), &faces[..]),
        (LatticeCell::CF(Cubic::Conventional), &faces[..]),
    ] {
        let cell = match lattice {
            LatticeCell::OI(_) => LatticeCell::OI(Centred::Primitive),
            LatticeCell::OF(_) => LatticeCell::OF(Centred::Primitive),
            LatticeCell::CI(_) => LatticeCell::CI(Cubic::Primitive),
            _ => LatticeCell::CF(Cubic::Primitive),
        };
        assert_eq!(points_of(lattice, centrings, cell), primitive, "{cell:?}");
    }
}

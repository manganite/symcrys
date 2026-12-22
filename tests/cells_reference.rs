//! The changes of cell are those of ITA 2016 Table 1.5.1.1, pp. 77–80, re-parsed from
//! `references/itc/vol-a-2016-table-1.5.1.1.md`: the statements of each printed row are read as
//! the cells they join, and `LatticeCell::change_to` gives the printed P from the first cell to
//! the second and the printed Q back, exactly. Checks that do not use the crate: Q = P⁻¹ for every
//! printed row, and det P the ratio of the numbers of lattice points of the two cells, which
//! Table 2.1.1.2 (p. 144) prints for each centring type. The monoclinic cell choices are centred
//! as rows 1–6 print them, and the cells of the captions of Figs. 1.5.1.3–1.5.1.9 (pp. 80–82,
//! `references/itc/vol-a-2016-figs-1.5.1.3-1.5.1.9.md`) have the lattice points the captions and
//! Table 2.1.1.2 print. The text form of a cell that the table prints by a symbol (C₁, F₂, H₃, D₁,
//! R₁) is the symbol in ASCII, and the cell reads both.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::cells::{self, CellChange, Figure, FigureCell, centring_type, subscript};
use symcrys::lattices::{
    BodyCentredTetragonalCell as Ti, CellChoice, CentredCubicCell as Cubic,
    CentredOrthorhombicCell as Centred, HexagonalCell as Hp, LatticeCell, MonoclinicCell,
    OrthorhombicSetting, PrimitiveTetragonalCell as Tp, RhombohedralCell as Hr,
    RhombohedralSetting, TripleHexagonalCell, UniqueAxis,
};
use symcrys::{Matrix, Rational};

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

/// A printed matrix of Table 1.5.1.1 in the test's own fractions.
fn parse(s: &str) -> [[Q; 3]; 3] {
    cells::fractions(s).map(|row| row.map(|(n, d)| q(n, d)))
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

/// A point in coordinates of a cell, each reduced to [0, 1).
type Point = [Q; 3];

fn reduced(x: Q) -> Q {
    q(x.0.rem_euclid(x.1), x.1)
}

/// Printed lattice points, each a list of three fractions.
fn points(printed: &[Vec<String>]) -> Vec<Point> {
    printed
        .iter()
        .map(|p| {
            assert_eq!(p.len(), 3, "a point of three coordinates: {p:?}");
            std::array::from_fn(|i| reduced(fraction(&p[i])))
        })
        .collect()
}

/// The lattice points of a centring type of Table 2.1.1.2 (`setting` for `R` with hexagonal
/// axes), sorted.
fn printed_points(symbol: &str, axes: Option<&str>, setting: Option<&str>) -> Vec<Point> {
    let mut found = points(&centring_type(symbol, axes).lattice_points(setting));
    found.sort_unstable();
    found
}

/// The centring vectors of a centring type: its lattice points other than the origin.
fn centrings(symbol: &str, axes: Option<&str>, setting: Option<&str>) -> Vec<Point> {
    let mut found = printed_points(symbol, axes, setting);
    let origin = [(0, 1); 3];
    assert!(found.contains(&origin), "{symbol}: the origin is printed");
    found.retain(|p| *p != origin);
    found
}

type Change = (LatticeCell, LatticeCell);

fn mono(unique_axis: UniqueAxis, k: u32) -> MonoclinicCell {
    MonoclinicCell {
        unique_axis,
        cell_choice: CellChoice::try_from(u8::try_from(k).unwrap()).unwrap(),
    }
}

fn both(from: MonoclinicCell, to: MonoclinicCell) -> [Change; 2] {
    [
        (LatticeCell::MP(from), LatticeCell::MP(to)),
        (LatticeCell::MS(from), LatticeCell::MS(to)),
    ]
}

/// A printed symbol with its subscript written as a digit: `C₁` is `C1`.
fn name(symbol: &str) -> String {
    symbol
        .chars()
        .map(|c| match subscript(&c.to_string()) {
            Some(k) => char::from_digit(k, 10).unwrap(),
            None => c,
        })
        .collect()
}

/// A number of a printed statement, `1`.
fn number(s: &str) -> u32 {
    s.trim().parse().unwrap_or_else(|_| panic!("a number: {s}"))
}

/// The variant of `all` named as the printed symbol (`C₁` is `C1`).
fn variant<T: Copy + std::fmt::Debug>(all: &[T], symbol: &str) -> T {
    let name = name(symbol);
    all.iter()
        .copied()
        .find(|v| format!("{v:?}") == name)
        .unwrap_or_else(|| panic!("no cell {symbol}"))
}

/// The cell of `all` that print names by the symbol (`C₁`): its text form is the symbol in ASCII
/// (`C1`), which it reads, as it reads the printed symbol.
fn printed_cell<T>(all: &[T], symbol: &str) -> T
where
    T: Copy + PartialEq + std::fmt::Debug + std::fmt::Display + std::str::FromStr,
{
    let cell = variant(all, symbol);
    let name = name(symbol);
    assert_eq!(cell.to_string(), name, "{symbol}");
    assert!(name.parse::<T>().ok() == Some(cell), "{name}");
    assert!(symbol.parse::<T>().ok() == Some(cell), "{symbol}");
    cell
}

/// The unique axis of a printed `Unique axis b` (`unique axis c`).
fn unique_axis(text: &str) -> UniqueAxis {
    let letter = text
        .to_lowercase()
        .strip_prefix("unique axis ")
        .unwrap_or_else(|| panic!("a unique axis: {text}"))
        .to_string();
    letter.parse().unwrap()
}

/// What the printed statements of a row of Table 1.5.1.1 state, read without the crate.
#[derive(Default)]
struct Meaning {
    /// The cells each change joins, the first the one P starts from.
    changes: Vec<Change>,
    /// The ratio of the volumes of the cells, new over old: of their numbers of lattice points
    /// per cell, by their centring types in Table 2.1.1.2.
    volumes: Vec<Q>,
    /// The centring letters the statements give the monoclinic cells.
    centred: Vec<(UniqueAxis, u32, String)>,
}

/// The number of lattice points per cell of a printed centring letter (`P`, `C`, `I`, …).
fn lattice_points(letter: &str) -> i64 {
    let axes = (letter == "R").then_some("hexagonal");
    i64::try_from(centring_type(letter, axes).points).unwrap()
}

/// The ratio of the volumes new over old of two cells by their numbers of lattice points.
fn volume(old: i64, new: i64) -> Q {
    q(new, old)
}

/// A printed name of a cell of the rhombohedral lattice (`Primitive rhombohedral cell`, `Triple
/// hexagonal cell R, obverse setting`, `triple hexagonal cell R₁, obverse setting`, `C-centred
/// monoclinic cell, unique axis b, cell choice 1`) as the cell and its number of lattice points.
fn rhombohedral_cell(name: &str) -> (Hr, i64) {
    if name == "Primitive rhombohedral cell" {
        let points = centring_type("R", Some("rhombohedral")).points;
        return (Hr::Rhombohedral, i64::try_from(points).unwrap());
    }
    if let Some(rest) = name
        .strip_prefix("Triple hexagonal cell R")
        .or_else(|| name.strip_prefix("triple hexagonal cell R"))
    {
        let (r, setting) = rest.split_once(", ").unwrap();
        let setting: RhombohedralSetting =
            setting.strip_suffix(" setting").unwrap().parse().unwrap();
        let r = if r.is_empty() {
            TripleHexagonalCell::R1
        } else {
            printed_cell(&TripleHexagonalCell::ALL, &format!("R{r}"))
        };
        return (Hr::Hexagonal(r, setting), lattice_points("R"));
    }
    let (centred, rest) = name
        .split_once("-centred monoclinic cell, ")
        .unwrap_or_else(|| panic!("no cell of the rhombohedral lattice: {name}"));
    let (_, choice) = rest.split_once(", cell choice ").unwrap();
    let all = [Hr::C1, Hr::C2, Hr::C3, Hr::A1, Hr::A2, Hr::A3];
    (
        variant(&all, &format!("{centred}{choice}")),
        lattice_points(centred),
    )
}

/// The centred cells of the orthorhombic, tetragonal and cubic lattices with the centring
/// `letter` (`I` or `F`) of the printed systems, each with its primitive cell; the tetragonal
/// lattice has no F cell of its own.
fn primitive_cells(letter: &str, systems: &[String]) -> Vec<Change> {
    systems
        .iter()
        .filter_map(|system| match (system.as_str(), letter) {
            ("Orthorhombic", "I") => Some((
                LatticeCell::OI(Centred::default()),
                LatticeCell::OI(Centred::Primitive),
            )),
            ("Orthorhombic", "F") => Some((
                LatticeCell::OF(Centred::default()),
                LatticeCell::OF(Centred::Primitive),
            )),
            ("Tetragonal", "I") => Some((
                LatticeCell::TI(Ti::Conventional),
                LatticeCell::TI(Ti::Primitive),
            )),
            ("Tetragonal", "F") => None,
            ("Cubic", "I") => Some((
                LatticeCell::CI(Cubic::Conventional),
                LatticeCell::CI(Cubic::Primitive),
            )),
            ("Cubic", "F") => Some((
                LatticeCell::CF(Cubic::Conventional),
                LatticeCell::CF(Cubic::Primitive),
            )),
            other => panic!("no centred cell {other:?}"),
        })
        .collect()
}

/// A change of the monoclinic cell choice of rows 1–6, after `Cell choice `: `1 → cell choice 2:
/// P → P, C → A` or `1: P → P, C → A`, the unique axes before and after it given.
fn cell_choices(statement: &str, (from_axis, to_axis): (UniqueAxis, UniqueAxis), m: &mut Meaning) {
    let (choices, centrings) = statement.split_once(": ").unwrap();
    let (from_choice, to_choice) = match choices.split_once(" → cell choice ") {
        Some((a, b)) => (number(a), number(b)),
        None => (number(choices), number(choices)),
    };
    m.changes
        .extend(both(mono(from_axis, from_choice), mono(to_axis, to_choice)));
    for pair in centrings.split(", ") {
        let (old, new) = pair.split_once(" → ").unwrap();
        m.volumes
            .push(volume(lattice_points(old), lattice_points(new)));
        if old != "P" {
            m.centred.push((from_axis, from_choice, old.to_string()));
            m.centred.push((to_axis, to_choice, new.to_string()));
        }
    }
}

/// The conventional cells of the orthorhombic lattices in a setting, each to the standard one.
fn orthorhombic(setting: OrthorhombicSetting) -> [Change; 4] {
    let abc = OrthorhombicSetting::Abc;
    [
        (LatticeCell::OP(setting), LatticeCell::OP(abc)),
        (LatticeCell::OS(setting), LatticeCell::OS(abc)),
        (
            LatticeCell::OI(Centred::Conventional(setting)),
            LatticeCell::OI(Centred::default()),
        ),
        (
            LatticeCell::OF(Centred::Conventional(setting)),
            LatticeCell::OF(Centred::default()),
        ),
    ]
}

/// The statements of a row of Table 1.5.1.1 as the cells they join. A statement is the change of
/// cell `old → new`, a remark on it (`Unique axis b invariant`, `Cell choice invariant`,
/// `(Fig. …)`, `c axis invariant`), or for the monoclinic rows a change of cell choice or unique
/// axis with the centrings of the cells after a colon.
fn meaning(row: &CellChange) -> Meaning {
    let mut m = Meaning::default();
    // The unique axes of the monoclinic rows: `Unique axis b invariant`, or `Unique axis b →
    // unique axis c`.
    let mut axes: Option<(UniqueAxis, UniqueAxis)> = None;
    for s in &row.statements {
        if let Some(axis) = s
            .strip_suffix(" invariant")
            .filter(|a| a.starts_with("Unique axis"))
        {
            let axis = unique_axis(axis);
            axes = Some((axis, axis));
        } else if s.starts_with("Unique axis") {
            let (from, to) = s.split_once(" → ").unwrap();
            axes = Some((unique_axis(from), unique_axis(to)));
        }
    }
    for s in &row.statements {
        let s = match s.split_once(" (Fig.") {
            Some((s, _)) => s,
            None => s.as_str(),
        };
        if s.is_empty()
            || s.starts_with("(Fig.")
            || s.starts_with("Unique axis")
            || s == "Cell choice invariant"
        {
            continue;
        }
        if let Some(rest) = s.strip_prefix("Cell choice ") {
            cell_choices(
                rest,
                axes.expect("a unique axis for the cell choices"),
                &mut m,
            );
            continue;
        }
        let (old, new) = s
            .split_once(" → ")
            .unwrap_or_else(|| panic!("row {}: unread statement {s}", row.number));
        if let Some(rest) = old.strip_prefix('(') {
            // `(b, a, -c) → (a, b, c)`: the conventional cells of a setting of the orthorhombic
            // lattices to the standard one.
            assert_eq!(new, "(a, b, c)", "row {}", row.number);
            let setting: OrthorhombicSetting = rest
                .trim_end_matches(')')
                .replace([',', ' '], "")
                .parse()
                .unwrap();
            m.changes.extend(orthorhombic(setting));
            m.volumes.push((1, 1));
        } else if let Some(cell) = old.strip_prefix("Hexagonal cell ") {
            // `Hexagonal cell P → orthohexagonal centred cell C₁` (triple hexagonal cell H₁,
            // triple rhombohedral cell D₁).
            let (description, symbol) = new.rsplit_once(' ').unwrap();
            let to = printed_cell(&Hp::ALL, symbol);
            // A triple cell has three lattice points; the D cell, a triple cell, is no centring
            // type of Table 2.1.1.2.
            let points = match description {
                "triple rhombohedral cell" => 3,
                _ => lattice_points(&symbol[..1]),
            };
            m.changes
                .push((LatticeCell::HP(Hp::Conventional), LatticeCell::HP(to)));
            m.volumes.push(volume(lattice_points(cell), points));
        } else if old.contains("rhombohedral") || old.contains("hexagonal") {
            let ((from, a), (to, b)) = (rhombohedral_cell(old), rhombohedral_cell(new));
            m.changes.push((LatticeCell::HR(from), LatticeCell::HR(to)));
            m.volumes.push(volume(a, b));
        } else if new == "P" {
            // `I → P`, `F → P`: the primitive cells of the centred lattices.
            m.changes.extend(primitive_cells(old, &row.systems));
            m.volumes.push(volume(lattice_points(old), 1));
        } else {
            // `P → C₁`, `I → F₁`: the cells of the tetragonal lattices.
            let change = match old {
                "P" => (
                    LatticeCell::TP(Tp::Conventional),
                    LatticeCell::TP(printed_cell(&Tp::ALL, new)),
                ),
                "I" => (
                    LatticeCell::TI(Ti::Conventional),
                    LatticeCell::TI(printed_cell(&Ti::ALL, new)),
                ),
                _ => panic!("row {}: unread statement {s}", row.number),
            };
            m.changes.push(change);
            m.volumes
                .push(volume(lattice_points(old), lattice_points(&new[..1])));
        }
    }
    m
}

#[test]
fn every_printed_row_is_the_change_between_its_cells() {
    let rows = cells::cell_changes();
    for row in &rows {
        let n = row.number;
        let (p, q) = (parse(&row.p), parse(&row.q));
        let meaning = meaning(row);
        assert_ne!(meaning.changes.len(), 0, "row {n}: no change read");
        assert_eq!(product(&p, &q), UNIT, "row {n}: Q = P⁻¹");
        assert!(!meaning.volumes.is_empty(), "row {n}: no volume read");
        for &volume in &meaning.volumes {
            assert_eq!(det(&p), volume, "row {n}: det P");
        }
        for (from, to) in meaning.changes {
            let forward = from.change_to(to).unwrap();
            assert_eq!(
                forward.linear_part(),
                &exact(&p),
                "row {n}: {from:?} → {to:?}"
            );
            assert!(forward.origin_shift().is_zero());
            let back = to.change_to(from).unwrap();
            assert_eq!(back.linear_part(), &exact(&q), "row {n}: {to:?} → {from:?}");
        }
    }
}

/// The images of points under the inverse of the change from the cell `from` to the cell `to`:
/// their coordinates in the cell `to`, each reduced to [0, 1).
fn images(from: LatticeCell, to: LatticeCell, points: &[Point]) -> Vec<Point> {
    let back = from.change_to(to).unwrap().inverse().unwrap();
    let m = back.linear_part();
    points
        .iter()
        .map(|v| {
            std::array::from_fn(|i| {
                let x = (0..3).fold((0, 1), |s, k| {
                    let e = m.get(i, k).unwrap();
                    plus(s, times((e.numer(), e.denom()), v[k]))
                });
                reduced(x)
            })
        })
        .collect()
}

#[test]
fn the_monoclinic_cell_choices_are_centred_as_printed() {
    // Rows 1–6 (p. 77) give each cell choice of each unique axis its centring: the letter of the
    // mS cell in its statements.
    let mut printed: BTreeMap<(char, u32), String> = BTreeMap::new();
    for row in cells::cell_changes() {
        for (axis, choice, letter) in meaning(&row).centred {
            let known = printed
                .entry((axis.letter(), choice))
                .or_insert(letter.clone());
            assert_eq!(*known, letter, "row {}: {axis} {choice}", row.number);
        }
    }
    let standard = MonoclinicCell::default();
    let standard_letter = &printed[&(standard.unique_axis.letter(), 1)];
    assert_eq!(standard.cell_choice, CellChoice::try_from(1).unwrap());
    let vector = |letter: &str| centrings(letter, None, None);
    for axis in UniqueAxis::ALL {
        for k in 1..=3 {
            let letter = printed
                .get(&(axis.letter(), k))
                .unwrap_or_else(|| panic!("no centring of {axis} {k}"));
            let cell = LatticeCell::MS(mono(axis, k));
            let mut found = images(LatticeCell::MS(standard), cell, &vector(standard_letter));
            found.sort_unstable();
            assert_eq!(found, vector(letter), "{axis} {k}");
        }
    }
}

/// The lattice points of a cell in its own coordinates, reduced to [0, 1): the images of the unit
/// vectors and the given centring vectors of the conventional cell, closed under addition.
fn points_of(conventional: LatticeCell, centrings: &[Point], cell: LatticeCell) -> Vec<Point> {
    let o = (0, 1);
    let unit = |i: usize| std::array::from_fn(|k| if k == i { (1, 1) } else { o });
    let generators: Vec<Point> = images(
        conventional,
        cell,
        &(0..3)
            .map(unit)
            .chain(centrings.iter().copied())
            .collect::<Vec<_>>(),
    );
    let mut points = vec![[o; 3]];
    loop {
        let mut grown = points.clone();
        for p in &points {
            for g in &generators {
                let sum: Point = std::array::from_fn(|i| reduced(plus(p[i], g[i])));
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

/// The lattice points that a figure prints for a cell, by the words that describe it: a
/// primitive cell has the origin only, an `X-centred` cell those of the centring type X of
/// Table 2.1.1.2, a triple hexagonal cell those of the setting the figure prints.
fn described_points(figure: &Figure, cell: &FigureCell) -> Vec<Point> {
    let words = cell.described_as.to_lowercase();
    if words.contains("primitive") {
        return printed_points("P", None, None);
    }
    for setting in ["obverse", "reverse"] {
        if words.contains(setting) {
            let mut found = points(&cells::lattice_points(
                figure.field(&format!("Lattice points, {setting} setting")),
            ));
            found.sort_unstable();
            return found;
        }
    }
    let letter = match words.split_once("-centred") {
        Some(("body", _)) => "I".to_string(),
        Some(("face", _)) => "F".to_string(),
        Some((letter, _)) => letter.to_uppercase(),
        // A cell that the words do not call centred, its symbol a centring type of Table 2.1.1.2
        // (the triple hexagonal cell H).
        None if !cell.symbol.is_empty() => cell.symbol.clone(),
        None => panic!("no centring in {}", cell.described_as),
    };
    printed_points(&letter, None, None)
}

/// The number of a cell of a figure: the subscript of its symbol, or else of its basis vectors.
fn cell_number(cell: &FigureCell) -> String {
    let k = subscript(&cell.symbol)
        .or_else(|| cell.basis.iter().find_map(|v| subscript(v)))
        .unwrap_or_else(|| panic!("no number of {cell:?}"));
    k.to_string()
}

/// The comparisons of the cells of the figures: for each figure the number of its cells that the
/// test reads, and the cells compared, each by its part and basis.
#[derive(Default)]
struct Figures {
    selected: BTreeMap<String, usize>,
    compared: BTreeMap<String, BTreeSet<String>>,
}

impl Figures {
    /// The cells of the figure `name` that the test reads.
    fn select<'a>(
        &mut self,
        name: &str,
        figure: &'a Figure,
        read: impl Fn(&FigureCell) -> bool,
    ) -> Vec<&'a FigureCell> {
        let cells: Vec<&FigureCell> = figure.cells.iter().filter(|c| read(c)).collect();
        self.selected.insert(name.to_string(), cells.len());
        cells
    }

    /// The lattice points of the cell `to`, reached from the cell `from` with the given
    /// centrings, are those the figure prints for `cell`.
    fn compare(
        &mut self,
        name: &str,
        figure: &Figure,
        cell: &FigureCell,
        (from, centrings): (LatticeCell, &[Point]),
        to: LatticeCell,
    ) {
        assert_eq!(
            points_of(from, centrings, to),
            described_points(figure, cell),
            "{name} {to:?}: {}",
            cell.described_as
        );
        self.compared
            .entry(name.to_string())
            .or_default()
            .insert(format!("{} {}", cell.part, cell.basis.join(", ")));
    }
}

/// Figs. 1.5.1.6 (p. 81) and 1.5.1.9 (p. 82): the cells of the rhombohedral lattice, from the
/// conventional cell hR, whose centrings are the lattice points of the obverse setting, as Table
/// 2.1.1.2 prints them too.
fn rhombohedral_figures(figures: &mut Figures) {
    let hr = LatticeCell::HR(Hr::default());
    let obverse = centrings("R", Some("hexagonal"), Some("obverse"));
    // Fig. 1.5.1.6: the triple hexagonal cells in obverse and reverse setting and the primitive
    // rhombohedral cell.
    let name = "Fig. 1.5.1.6";
    let figure = cells::figure(name);
    let mut printed: Vec<Point> = points(&cells::lattice_points(
        figure.field("Lattice points, obverse setting"),
    ));
    printed.retain(|p| *p != [(0, 1); 3]);
    printed.sort_unstable();
    assert_eq!(printed, obverse);
    for cell in figures.select(name, &figure, |c| ["(c)", "(d)"].contains(&c.part.as_str())) {
        let words = cell.described_as.to_lowercase();
        let to = if words.contains("primitive rhombohedral") {
            Hr::Rhombohedral
        } else {
            let setting = if words.contains("obverse") {
                RhombohedralSetting::Obverse
            } else {
                RhombohedralSetting::Reverse
            };
            let r = printed_cell(
                &TripleHexagonalCell::ALL,
                &format!("R{}", cell_number(cell)),
            );
            Hr::Hexagonal(r, setting)
        };
        figures.compare(name, &figure, cell, (hr, &obverse), LatticeCell::HR(to));
    }
    // Fig. 1.5.1.9: the C- and A-centred monoclinic cells.
    let name = "Fig. 1.5.1.9";
    let figure = cells::figure(name);
    let all = [Hr::C1, Hr::C2, Hr::C3, Hr::A1, Hr::A2, Hr::A3];
    for cell in figures.select(name, &figure, |c| !c.symbol.is_empty()) {
        let to = variant(&all, &cell.symbol);
        figures.compare(name, &figure, cell, (hr, &obverse), LatticeCell::HR(to));
    }
}

/// Figs. 1.5.1.5 (p. 81), 1.5.1.7 and 1.5.1.8 (p. 82): the C-centred cells of tP and the F-centred
/// cells of tI, the C-centred orthohexagonal cells and the triple hexagonal cells H of hP.
fn tetragonal_and_hexagonal_figures(figures: &mut Figures) {
    let name = "Fig. 1.5.1.5";
    let figure = cells::figure(name);
    let body = centrings("I", None, None);
    for cell in figures.select(name, &figure, |c| subscript(&c.symbol).is_some()) {
        if cell.part == "(a)" {
            let to = LatticeCell::TP(printed_cell(&Tp::ALL, &cell.symbol));
            let from = LatticeCell::TP(Tp::Conventional);
            figures.compare(name, &figure, cell, (from, &[]), to);
        } else {
            let to = LatticeCell::TI(printed_cell(&Ti::ALL, &cell.symbol));
            let from = LatticeCell::TI(Ti::Conventional);
            figures.compare(name, &figure, cell, (from, &body), to);
        }
    }
    let hp = LatticeCell::HP(Hp::Conventional);
    let name = "Fig. 1.5.1.7";
    let figure = cells::figure(name);
    for cell in figures.select(name, &figure, |c| c.symbol.is_empty()) {
        let to = printed_cell(&Hp::ALL, &format!("C{}", cell_number(cell)));
        figures.compare(name, &figure, cell, (hp, &[]), LatticeCell::HP(to));
    }
    let name = "Fig. 1.5.1.8";
    let figure = cells::figure(name);
    for cell in figures.select(name, &figure, |c| c.symbol == "H") {
        let to = printed_cell(&Hp::ALL, &format!("H{}", cell_number(cell)));
        figures.compare(name, &figure, cell, (hp, &[]), LatticeCell::HP(to));
    }
}

/// Figs. 1.5.1.3 and 1.5.1.4 (p. 80): the centred cell of each I and F lattice, its lattice points
/// those its words name, and the primitive cell P beside it.
fn centred_figures(figures: &mut Figures) {
    for name in ["Fig. 1.5.1.3", "Fig. 1.5.1.4"] {
        let figure = cells::figure(name);
        let cells = figures.select(name, &figure, |_| true);
        let named = |symbol: &str| -> &FigureCell {
            let mut found = cells.iter().filter(|c| c.symbol == symbol);
            let cell = found
                .next()
                .unwrap_or_else(|| panic!("{name}: no cell {symbol}"));
            assert!(found.next().is_none(), "{name}: two cells {symbol}");
            cell
        };
        let primitive = named("P");
        let letters: Vec<&str> = cells
            .iter()
            .map(|c| c.symbol.as_str())
            .filter(|s| *s != "P")
            .collect();
        let [letter] = letters[..] else {
            panic!("{name}: one centred cell")
        };
        let centred = named(letter);
        let systems = ["Orthorhombic", "Tetragonal", "Cubic"].map(String::from);
        let changes = primitive_cells(letter, &systems);
        assert!(!changes.is_empty(), "{name}");
        let vectors = centrings(letter, None, None);
        for (from, to) in changes {
            figures.compare(name, &figure, centred, (from, &vectors), from);
            figures.compare(name, &figure, primitive, (from, &vectors), to);
        }
    }
}

#[test]
fn the_cells_are_centred_as_the_figures_print() {
    let mut figures = Figures::default();
    rhombohedral_figures(&mut figures);
    tetragonal_and_hexagonal_figures(&mut figures);
    centred_figures(&mut figures);
    // Every figure of the transcription is read, each with cells, and each cell read compared.
    let names: Vec<String> = figures.selected.keys().cloned().collect();
    let mut all_figures = cells::figure_names();
    all_figures.sort();
    assert_eq!(names, all_figures);
    for (name, n) in &figures.selected {
        assert!(*n > 0, "{name}: no cells read");
    }
    let compared: BTreeMap<String, usize> = figures
        .compared
        .iter()
        .map(|(name, cells)| (name.clone(), cells.len()))
        .collect();
    assert_eq!(compared, figures.selected);
}

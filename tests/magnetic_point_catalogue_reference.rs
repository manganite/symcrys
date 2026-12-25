//! The magnetic point groups are as ITC prints them: the standard setting of every white and
//! black-and-white group has the operators of ITC Vol. D Table 1.5.2.3 (pp. 111–112) with their
//! primes, and its key, full, Schoenflies and Shubnikov symbols as the table prints them; every
//! orientation that ITC prints of a black-and-white or grey group (`references/itc/orientations.md`)
//! is exactly one further setting of the group, whose full symbol it is, and every further setting
//! of a black-and-white group is printed; the settings are those of `docs/process/conventions.md`,
//! "Settings" ("Black-and-white groups"); a grey group has the Shubnikov symbol Shubnikov and Belov
//! (1964) give.
//! Every symbol of ITC Vol. D Table 1.5.8.3 (p. 142) is the key or a setting symbol of one group,
//! the 122 groups once each, each group contains the inversions the table prints and allows
//! exactly the terms of the thermodynamic potential it prints, read as the named properties as
//! § 1.5.8.2 (p. 142) describes them; the
//! Schoenflies, Hermann–Mauguin and underlined Shubnikov symbols of 422 and its groups are those of
//! Table 1.5.2.1 (p. 110), but for the centred dot of the grey group.

mod common;

use common::keys::{group, key_name};
use common::markdown::Document;
use symcrys::crystal_classes::{CrystalClass, CrystalSystem};
use symcrys::lattices::AxialSystem;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::{
    CatalogueKey, IntrinsicSymmetry, Magnetic, MagneticTensorProperty, MagneticTensorSpec, Matrix,
    PointOp, Setting, TensorKind, TensorRank, TensorSpec, TimeParity,
};

/// An operation as the symbols of Table 1.5.2.3 describe it: the symbol of its kind, whether it
/// is combined with time reversal, and the direction of its axis (for a reflection its normal) as
/// a lattice vector with the first non-zero component positive.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Element {
    symbol: String,
    reversed: bool,
    axis: Option<[i64; 3]>,
}

fn det(w: &[[i64; 3]; 3]) -> i64 {
    w[0][0] * (w[1][1] * w[2][2] - w[1][2] * w[2][1])
        - w[0][1] * (w[1][0] * w[2][2] - w[1][2] * w[2][0])
        + w[0][2] * (w[1][0] * w[2][1] - w[1][1] * w[2][0])
}

fn product(a: &[[i64; 3]; 3], b: &[[i64; 3]; 3]) -> [[i64; 3]; 3] {
    let mut c = [[0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            c[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    c
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// The direction `v` scaled to coprime components with the first non-zero one positive.
fn normalised(v: [i64; 3]) -> [i64; 3] {
    let g = v.iter().fold(0, |g, &x| gcd(g, x));
    let sign = v.iter().find(|&&x| x != 0).map_or(1, |x| x.signum());
    v.map(|x| sign * x / g)
}

fn element(op: &PointOp<3, Magnetic>) -> Element {
    let w = *op.linear_part().rows();
    let d = det(&w);
    let r = w.map(|row| row.map(|x| d * x));
    let order = match r[0][0] + r[1][1] + r[2][2] {
        3 => 1,
        -1 => 2,
        0 => 3,
        1 => 4,
        2 => 6,
        t => panic!("a crystallographic rotation has no trace {t}"),
    };
    let symbol = match (d, order) {
        (1, n) => n.to_string(),
        (_, 1) => "-1".to_string(),
        (_, 2) => "m".to_string(),
        (_, n) => format!("-{n}"),
    };
    // The sum of the powers of the rotation projects onto its axis.
    let axis = (order > 1).then(|| {
        let mut sum = [[0; 3]; 3];
        let mut power = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
        for _ in 0..order {
            for i in 0..3 {
                for j in 0..3 {
                    sum[i][j] += power[i][j];
                }
            }
            power = product(&power, &r);
        }
        let column = (0..3)
            .map(|j| [sum[0][j], sum[1][j], sum[2][j]])
            .find(|c| c != &[0, 0, 0])
            .expect("a rotation has an axis");
        normalised(column)
    });
    Element {
        symbol,
        reversed: op.has_time_reversal(),
        axis,
    }
}

/// An operator of Table 1.5.2.3 (`2'_x`, `±-4_z`, `3(2_⊥)`, `4(±-3')`): how many operations it
/// names and which.
struct Operator {
    count: usize,
    symbol: String,
    reversed: bool,
    axis: Option<String>,
}

impl Operator {
    fn parse(token: &str) -> Self {
        let (count, inner) = match token.split_once('(') {
            Some((n, rest)) => (
                n.parse().expect("a count before the bracket"),
                rest.strip_suffix(')').expect("a closing bracket"),
            ),
            None => (1, token),
        };
        let (count, inner) = match inner.strip_prefix('±') {
            Some(rest) => (2 * count, rest),
            None => (count, inner),
        };
        let (core, axis) = match inner.split_once('_') {
            Some((core, axis)) => (core, Some(axis.to_string())),
            None => (inner, None),
        };
        let (symbol, reversed) = match core.strip_suffix('\'') {
            Some(symbol) => (symbol, true),
            None => (core, false),
        };
        Self {
            count,
            symbol: symbol.to_string(),
            reversed,
            axis,
        }
    }

    fn names(&self, e: &Element) -> bool {
        let axis = match self.axis.as_deref() {
            None => true,
            Some("⊥") => e.axis.is_some_and(|a| a[2] == 0),
            Some(direction) => e.axis == Some(lattice_direction(direction)),
        };
        e.symbol == self.symbol && e.reversed == self.reversed && axis
    }
}

/// A direction of the subscripts of Table 1.5.2.3 as a lattice vector.
fn lattice_direction(name: &str) -> [i64; 3] {
    match name {
        "x" => [1, 0, 0],
        "y" => [0, 1, 0],
        "z" => [0, 0, 1],
        "xy" => [1, 1, 0],
        "-xy" => [1, -1, 0],
        _ => panic!("no direction {name}"),
    }
}

/// Whether the operators, in their numbers, name the operations of the setting, each once.
fn has_operators(setting: Setting<MagneticPointGroup>, operators: &str) -> Result<(), String> {
    let operators: Vec<Operator> = operators.split(", ").map(Operator::parse).collect();
    let mut counts = vec![0; operators.len()];
    for op in setting.operations() {
        let e = element(op);
        let named: Vec<usize> = (0..operators.len())
            .filter(|&i| operators[i].names(&e))
            .collect();
        match named[..] {
            [i] => counts[i] += 1,
            _ => return Err(format!("{e:?} is named by {} operators", named.len())),
        }
    }
    for (operator, count) in operators.iter().zip(counts) {
        if operator.count != count {
            return Err(format!(
                "{}{} names {count} operations, not {}",
                operator.symbol,
                operator.axis.as_deref().unwrap_or(""),
                operator.count
            ));
        }
    }
    Ok(())
}

#[test]
fn every_standard_setting_has_the_operators_of_the_table_of_magnetic_point_groups() {
    let table = &common::magnetic::table_1_5_2_3();
    let short = table.column("Short").unwrap();
    let schoenflies = table.column("Schoenflies").unwrap();
    let operators = table.column("Symmetry operators").unwrap();
    let mut black_white = Vec::new();
    for row in &table.rows {
        let g = group(&row[short]);
        if let Err(e) = has_operators(g.standard_setting(), &row[operators]) {
            panic!("{}: {e}", row[short]);
        }
        // The table prints a class as G and a black-and-white group as G(H).
        let printed_black_white = common::magnetic::is_black_white(&row[schoenflies]);
        match g {
            MagneticPointGroup::White(_) => assert!(!printed_black_white, "{}", row[short]),
            MagneticPointGroup::BlackWhite(_) => {
                assert!(printed_black_white, "{}", row[short]);
                black_white.push(g);
            }
            MagneticPointGroup::Grey(_) => panic!("{}: a grey group", row[short]),
        }
    }
    assert!(!black_white.is_empty(), "no black-and-white groups");
    // The table lists the black-and-white groups in the order of their keys.
    let keys: Vec<MagneticPointGroup> = BlackWhitePointGroup::ALL
        .iter()
        .map(|&k| MagneticPointGroup::from(k))
        .collect();
    assert_eq!(black_white, keys);
}

#[test]
fn a_group_is_centrosymmetric_where_the_table_lists_the_inversion_without_time_reversal() {
    let table = &common::magnetic::table_1_5_2_3();
    let short = table.column("Short").unwrap();
    let operators = table.column("Symmetry operators").unwrap();
    let mut centrosymmetric = 0;
    for row in &table.rows {
        let g = group(&row[short]);
        let inversion = row[operators].split(", ").any(|t| t == "-1");
        assert_eq!(g.is_centrosymmetric(), inversion, "{}", row[short]);
        // A grey group holds the operations of its class without time reversal.
        if let MagneticPointGroup::White(class) = g {
            assert_eq!(
                MagneticPointGroup::Grey(class).is_centrosymmetric(),
                inversion
            );
        }
        centrosymmetric += usize::from(inversion);
    }
    // As many as Table 1.5.8.3 (p. 142) prints groups that contain −1 and not 1′: the classes
    // and the black-and-white groups that keep −1 (m'm'm', 4/m'm'm' and the like list −1′).
    let printed: usize = magnetoelectric_types()
        .iter()
        .filter(|r| {
            let inversions: Vec<&str> = r[1].split(", ").collect();
            inversions.contains(&"-1") && !inversions.contains(&"1'")
        })
        .map(|r| r[4].parse::<usize>().unwrap())
        .sum();
    assert!(printed > 0);
    assert_eq!(centrosymmetric, printed);
}

/// The directions along which the positions of a full symbol are read in the inventory of
/// orientations: x, y, z for the monoclinic and orthorhombic groups, z, x, xy for the tetragonal
/// ones and z, x, y for the trigonal and hexagonal ones, as lattice vectors.
fn positions(system: CrystalSystem) -> [[i64; 3]; 3] {
    match system {
        CrystalSystem::Monoclinic | CrystalSystem::Orthorhombic => {
            [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
        }
        CrystalSystem::Tetragonal => [[0, 0, 1], [1, 0, 0], [1, 1, 0]],
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal => [[0, 0, 1], [1, 0, 0], [1, 2, 0]],
        _ => panic!("no orientations of {system:?}"),
    }
}

/// Whether a setting holds the operations a full symbol names along the directions of its
/// positions: for each element of a position (`2'/m'` has two), the operations of its kind about
/// that direction exist and are combined with time reversal as the prime says; in a grey group
/// the operation without time reversal exists.
fn reads_as(setting: Setting<MagneticPointGroup>, full: &str) -> bool {
    let group = setting.key();
    let grey = matches!(group, MagneticPointGroup::Grey(_));
    let mut parts: Vec<&str> = full.split(' ').collect();
    if grey {
        assert_eq!(parts.pop(), Some("1'"), "a grey group ends with 1': {full}");
    }
    let directions = positions(group.crystal_system());
    assert_eq!(parts.len(), 3, "{full}");
    let elements: Vec<Element> = setting.operations().iter().map(element).collect();
    parts.iter().zip(directions).all(|(part, direction)| {
        part.split('/').filter(|&s| s != "1").all(|symbol| {
            let (symbol, reversed) = match symbol.strip_suffix('\'') {
                Some(s) => (s, true),
                None => (symbol, false),
            };
            let about: Vec<&Element> = elements
                .iter()
                .filter(|e| e.symbol == symbol && e.axis == Some(normalised(direction)))
                .collect();
            if grey {
                about.iter().any(|e| !e.reversed)
            } else {
                !about.is_empty() && about.iter().all(|e| e.reversed == reversed)
            }
        })
    })
}

#[test]
fn every_printed_orientation_is_one_further_setting_and_every_further_setting_is_printed() {
    let doc = Document::parse(&common::read("references/itc/orientations.md"));
    let table = &doc.tables().unwrap()[0];
    let key = table.column("Group").unwrap();
    let full = table.column("Orientation (full symbol)").unwrap();
    let mut printed: Vec<Setting<MagneticPointGroup>> = Vec::new();
    for row in &table.rows {
        let g = group(&row[key]);
        if matches!(g, MagneticPointGroup::White(_)) {
            continue;
        }
        let matching: Vec<_> = g
            .settings()
            .iter()
            .copied()
            .filter(|s| s.axes() != Some(AxialSystem::Rhombohedral))
            .filter(|&s| reads_as(s, &row[full]))
            .collect();
        assert_eq!(matching.len(), 1, "{} {}", row[key], row[full]);
        assert!(!matching[0].is_standard(), "{} {}", row[key], row[full]);
        // The setting writes the printed orientation as its full symbol.
        assert_eq!(matching[0].full_symbol(), row[full], "{}", row[key]);
        printed.push(matching[0]);
    }
    for &g in BlackWhitePointGroup::ALL {
        for &s in MagneticPointGroup::BlackWhite(g).settings() {
            if !s.is_standard() && s.axes() != Some(AxialSystem::Rhombohedral) {
                assert!(printed.contains(&s), "{g:?} setting {}", s.number());
            }
        }
    }
}

#[test]
fn the_settings_are_those_of_the_conventions() {
    // Monoclinic: unique axis b, c, a. Orthorhombic: the distinct orientations, six for 2'm'm.
    // Tetragonal, trigonal, hexagonal: two orientations where time reversal tells them apart,
    // and a trigonal group the setting with rhombohedral axes.
    let counts: [(&[&str], usize); 5] = [
        (&["2'", "m'", "2'/m'", "2/m'", "2'/m"], 3),
        (&["2'2'2", "m'm'2", "mm'm'", "mmm'"], 3),
        (&["2'm'm"], 6),
        (
            &[
                "4'22'", "4'mm'", "-4'2m'", "-4'm2'", "-42'm'", "4'/mmm'", "4'/m'm'm", "6'22'",
                "6'mm'", "-6'2m'", "-6'm2'", "-6m'2'", "6'/m'mm'", "6'/mmm'", "-3'",
            ],
            2,
        ),
        (&["32'", "3m'", "-3m'", "-3'm'", "-3'm"], 3),
    ];
    for &g in BlackWhitePointGroup::ALL {
        let name = format!("{g:?}");
        let expected = counts
            .iter()
            .find(|(symbols, _)| symbols.iter().any(|s| key_name(s) == name))
            .map_or(1, |&(_, n)| n);
        let group = MagneticPointGroup::BlackWhite(g);
        assert_eq!(group.settings().len(), expected, "{g:?}");
        let rhombohedral = group
            .settings()
            .iter()
            .filter(|s| s.axes() == Some(AxialSystem::Rhombohedral))
            .count();
        let trigonal = group.crystal_system() == CrystalSystem::Trigonal;
        assert_eq!(rhombohedral, usize::from(trigonal), "{g:?}");
        if trigonal {
            assert_eq!(
                group.settings().last().unwrap().axes(),
                Some(AxialSystem::Rhombohedral)
            );
        }
    }
    for &class in CrystalClass::ALL {
        let grey = MagneticPointGroup::Grey(class);
        let white = MagneticPointGroup::White(class);
        assert_eq!(grey.settings().len(), class.settings().len());
        assert_eq!(white.settings().len(), class.settings().len());
        for (s, c) in grey.settings().iter().zip(class.settings()) {
            assert_eq!(s.family_group_map().setting(), *c);
        }
        for (s, c) in white.settings().iter().zip(class.settings()) {
            assert_eq!(s.family_group_map().setting(), *c);
        }
    }
}

#[test]
fn the_six_settings_of_2pmpm_are_those_print_uses() {
    // `docs/process/conventions.md`, "Settings" ("Black-and-white groups"), the six settings of
    // 2'm'm: the operations of each setting in its order.
    let settings = [
        "1, 2'_x, m'_y, m_z",
        "1, m'_x, 2'_y, m_z",
        "1, m_x, 2'_y, m'_z",
        "1, m_x, m'_y, 2'_z",
        "1, m'_x, m_y, 2'_z",
        "1, 2'_x, m_y, m'_z",
    ];
    let group = MagneticPointGroup::BlackWhite(BlackWhitePointGroup::_2PMPM);
    assert_eq!(group.settings().len(), settings.len());
    for (setting, operators) in group.settings().iter().zip(settings) {
        if let Err(e) = has_operators(*setting, operators) {
            panic!("setting {}: {e}", setting.number());
        }
    }
}

/// A Shubnikov symbol in the transcription's characters: `_` before an underlined character, `-`
/// before one with an overbar, `.` for the centred dot.
fn transcribed(shubnikov: &str) -> String {
    let mut out = String::new();
    let mut pending: Option<char> = None;
    let mut marks = (false, false);
    let flush = |out: &mut String, c: Option<char>, marks: (bool, bool)| {
        if let Some(c) = c {
            if marks.0 {
                out.push('_');
            }
            if marks.1 {
                out.push('-');
            }
            out.push(if c == '\u{b7}' { '.' } else { c });
        }
    };
    for c in shubnikov.chars() {
        match c {
            '\u{332}' => marks.0 = true,
            '\u{305}' => marks.1 = true,
            _ => {
                flush(&mut out, pending, marks);
                pending = Some(c);
                marks = (false, false);
            }
        }
    }
    flush(&mut out, pending, marks);
    out
}

#[test]
fn every_group_of_the_table_has_its_printed_symbols() {
    let table = &common::magnetic::table_1_5_2_3();
    let column = |name: &str| table.column(name).unwrap();
    let (schoenflies, shubnikov, short, full) = (
        column("Schoenflies"),
        column("Shubnikov"),
        column("Short"),
        column("Full"),
    );
    for row in &table.rows {
        let g = group(&row[short]);
        let standard = g.standard_setting();
        assert_eq!(g.to_string(), row[short]);
        assert_eq!(standard.full_symbol(), row[full], "{}", row[short]);
        if let MagneticPointGroup::BlackWhite(_) = g {
            assert_eq!(standard.symbol(), row[short]);
        }
        assert_eq!(g.schoenflies_symbol(), row[schoenflies], "{}", row[short]);
        assert_eq!(
            transcribed(g.shubnikov_symbol()),
            row[shubnikov],
            "{}",
            row[short]
        );
        // A white group has the Shubnikov symbol of its class.
        if let MagneticPointGroup::White(c) = g {
            assert_eq!(c.shubnikov_symbol(), g.shubnikov_symbol());
        }
    }
}

#[test]
fn a_grey_group_has_the_shubnikov_symbol_of_its_class_with_an_underlined_1() {
    let doc = Document::parse(&common::read(
        "references/shubnikov-belov/neutral-groups.md",
    ));
    let table = &doc.tables().unwrap()[0];
    let neutral = table.column("Neutral (gray) group").unwrap();
    for row in &table.rows {
        let (symbol, key) = row[neutral]
            .split_once(" [")
            .expect("a symbol and the international one in brackets");
        let g = group(key.trim_end_matches(']'));
        assert!(matches!(g, MagneticPointGroup::Grey(_)), "{key}");
        assert_eq!(transcribed(g.shubnikov_symbol()), symbol, "{key}");
    }
    for &c in CrystalClass::ALL {
        let grey = MagneticPointGroup::Grey(c);
        assert_eq!(
            grey.shubnikov_symbol(),
            format!("{}\u{b7}1\u{332}", c.shubnikov_symbol())
        );
        assert_eq!(grey.standard_setting().symbol(), format!("{c}1'"));
    }
}

/// The magnetic point group a symbol of ITC Vol. D Table 1.5.8.3 names: the one whose key it is,
/// or else the one with a further setting of that short symbol; the table writes the grey group of
/// 1 as `1'`.
fn printed_group(symbol: &str) -> MagneticPointGroup {
    let symbol = if symbol == "1'" { "11'" } else { symbol };
    let named = |test: &dyn Fn(MagneticPointGroup) -> bool| -> Vec<MagneticPointGroup> {
        MagneticPointGroup::ALL
            .iter()
            .copied()
            .filter(|&g| test(g))
            .collect()
    };
    let mut found = named(&|g| g.to_string() == symbol);
    if found.is_empty() {
        found = named(&|g| {
            g.settings()
                .iter()
                .any(|s| !s.is_standard() && s.symbol() == symbol)
        });
    }
    assert_eq!(found.len(), 1, "{symbol}: {found:?}");
    found[0]
}

/// The rows of Table 1.5.8.3.
fn magnetoelectric_types() -> Vec<Vec<String>> {
    common::magnetic::table_1_5_8_3().rows
}

/// The inversions a group contains: −1 without time reversal, 1′ and −1′ with it.
fn inversions(group: MagneticPointGroup) -> Vec<&'static str> {
    let identity = Matrix::<i64, 3>::identity();
    let mut found: Vec<&'static str> = group
        .standard_setting()
        .operations()
        .iter()
        .filter_map(|op| {
            let w = op.linear_part();
            match (*w == identity, op.has_time_reversal()) {
                (true, true) => Some("1'"),
                (false, reversed) if w.map(|x| -x) == identity => {
                    Some(if reversed { "-1'" } else { "-1" })
                }
                _ => None,
            }
        })
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn the_symbols_of_the_magnetoelectric_table_name_the_122_groups() {
    let mut seen = Vec::new();
    for row in magnetoelectric_types() {
        let symbols: Vec<&str> = row[3].split(", ").collect();
        assert_eq!(symbols.len().to_string(), row[4], "type {}", row[0]);
        seen.extend(symbols.into_iter().map(printed_group));
    }
    // All the magnetic point groups, "The overall number of the magnetic point groups of all
    // three types" (p. 113), once each.
    let all = common::printed_number(
        "references/itc/vol-d-table-1.5.2.4.md",
        "Magnetic point groups",
    );
    assert_eq!(seen.len(), all);
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), all);
}

#[test]
fn every_group_of_the_magnetoelectric_table_has_the_printed_inversions() {
    for row in magnetoelectric_types() {
        let mut printed: Vec<&str> = row[1].split(", ").filter(|s| !s.is_empty()).collect();
        printed.sort_unstable();
        for symbol in row[3].split(", ") {
            let g = printed_group(symbol);
            assert_eq!(inversions(g), printed, "{symbol}");
            // A group is centrosymmetric where it contains −1 without time reversal.
            assert_eq!(g.is_centrosymmetric(), printed.contains(&"-1"), "{symbol}");
        }
    }
}

/// The property of a term of the thermodynamic potential of Table 1.5.8.3, a word in the letters
/// E and H: the tensor of its coefficient couples the fields of its letters (eq. (1.5.8.6),
/// p. 142), and "H is an axial vector that changes sign under R and E is a polar vector that is
/// invariant under time inversion" (§ 1.5.8.1, p. 140). The coefficient has the rank of the number
/// of letters, is axial and time-odd where H occurs an odd number of times, and is symmetric in
/// its last two indices where its last two letters are one field ("The tensors `β_ijk` and
/// `γ_ijk` are symmetric in their last two indices", p. 142). The property is the one property of
/// the crate with that tensor; § 1.5.8.2 calibrates the two of rank 3 ("Symmetry imposes on
/// `β_ijk` the same restrictions as on the piezoelectric tensor and on `γ_ijk` the same
/// restrictions as on the piezomagnetic tensor").
fn property_of_term(term: &str) -> MagneticTensorProperty {
    let letters: Vec<char> = term.chars().collect();
    assert!(
        !letters.is_empty() && letters.iter().all(|c| matches!(c, 'E' | 'H')),
        "a term in E and H: {term}"
    );
    let odd = letters.iter().filter(|&&c| c == 'H').count() % 2 == 1;
    let intrinsic = match letters.as_slice() {
        [_, .., a, b] if a == b => IntrinsicSymmetry::SymmetricLastPair,
        _ => IntrinsicSymmetry::General,
    };
    let spec = MagneticTensorSpec::new(
        TensorSpec::new(
            TensorRank::try_from(letters.len()).unwrap(),
            if odd {
                TensorKind::Axial
            } else {
                TensorKind::Polar
            },
            intrinsic,
        )
        .unwrap(),
        if odd {
            TimeParity::Odd
        } else {
            TimeParity::Even
        },
    );
    let found: Vec<MagneticTensorProperty> = MagneticTensorProperty::ALL
        .into_iter()
        .filter(|p| p.spec() == spec)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "{term}: one property of the tensor {spec:?}"
    );
    found[0]
}

#[test]
fn every_group_of_the_magnetoelectric_table_allows_exactly_the_printed_terms() {
    let types = magnetoelectric_types();
    // The terms the table prints, each with its property.
    let mut terms: Vec<(String, MagneticTensorProperty)> = Vec::new();
    for row in &types {
        for t in row[2].split(' ').filter(|t| !t.is_empty()) {
            if !terms.iter().any(|(term, _)| term == t) {
                terms.push((t.to_string(), property_of_term(t)));
            }
        }
    }
    assert!(!terms.is_empty(), "no terms");
    let mut seen = 0;
    for row in &types {
        let printed: Vec<&str> = row[2].split(' ').filter(|t| !t.is_empty()).collect();
        for symbol in row[3].split(", ") {
            let g = printed_group(symbol);
            for (term, property) in &terms {
                assert_eq!(
                    g.allows_property(*property),
                    printed.contains(&term.as_str()),
                    "{symbol} (type {}) {term}",
                    row[0]
                );
            }
            seen += 1;
        }
    }
    let printed: usize = types.iter().map(|r| r[4].parse::<usize>().unwrap()).sum();
    assert_eq!(seen, printed);
}

#[test]
fn the_notations_of_422_are_those_of_the_table_of_symbols() {
    let doc = Document::parse(&common::read("references/itc/vol-d-table-1.5.2.1.md"));
    let table = &doc.tables().unwrap()[0];
    let column = |name: &str| table.column(name).unwrap();
    let (schoenflies, hm, underline) = (
        column("Schoenflies"),
        column("Hermann–Mauguin"),
        column("Shubnikov (underline)"),
    );
    assert_eq!(table.rows.len(), 4);
    for row in &table.rows {
        let g = group(&row[hm]);
        assert_eq!(g.to_string(), row[hm]);
        assert_eq!(g.schoenflies_symbol(), row[schoenflies], "{}", row[hm]);
        // The grey group is printed without the centred dot of Shubnikov and Belov, which the
        // crate writes.
        let written = transcribed(g.shubnikov_symbol());
        if let MagneticPointGroup::Grey(_) = g {
            assert_eq!(written.replace('.', ""), row[underline]);
            assert_ne!(written, row[underline]);
        } else {
            assert_eq!(written, row[underline], "{}", row[hm]);
        }
    }
}

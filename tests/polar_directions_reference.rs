//! The polar and nonpolar directions of the 21 noncentrosymmetric crystal classes are those of ITA
//! 2016 Table 3.2.2.2 (p. 739): a direction is nonpolar where an operation of the class carries it
//! onto its opposite, that is where its orbit holds its opposite. The orbit is that of the crate;
//! the printed sets of nonpolar directions are read as families (`[u0w]` for every u and w), and
//! every lattice direction with indices up to 3 in magnitude, and two general ones of every
//! family, is nonpolar exactly where a family of its row holds it. The polar symmetry axes are the
//! axes of the rotations of the class whose direction is polar. The families of one printed set,
//! and the polar axes of one cell, are images of one another under the class.
mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::{CatalogueKey, OperationKind, Setting, SettingQuery, Uvw};

/// The setting of a row: its class with the system and axes the row names.
fn setting(system: &str, class: &str) -> Setting<CrystalClass> {
    let query = match system {
        "Monoclinic, unique b" => Some(SettingQuery::new().unique_axis(UniqueAxis::B)),
        "Monoclinic, unique c" => Some(SettingQuery::new().unique_axis(UniqueAxis::C)),
        "Trigonal (rhombohedral axes)" => Some(SettingQuery::new().axes(AxialSystem::Rhombohedral)),
        _ => None,
    };
    let s = match query {
        Some(q) => class
            .parse::<CrystalClass>()
            .and_then(|c| c.setting_with(q))
            .unwrap_or_else(|e| panic!("{system} {class}: {e}")),
        None => class
            .parse::<Setting<CrystalClass>>()
            .unwrap_or_else(|e| panic!("{system} {class}: {e}")),
    };
    if system.starts_with("Trigonal (hexagonal axes)") || system == "Hexagonal" {
        assert_eq!(s.axes(), Some(AxialSystem::Hexagonal), "{system} {class}");
    }
    s
}

/// One index of a printed direction: a coefficient (1, −1, 2, −2, 0) times one of u, v, w, or a
/// number.
#[derive(Clone, Copy, Debug)]
enum Index {
    Number(i64),
    Variable(i64, usize),
}

/// A printed direction such as `[u-uw]` or `[-2u-uw]`, or `[1-10]`, which stands for its
/// multiples [u, −u, 0].
fn indices(text: &str) -> [Index; 3] {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("a direction in brackets: {text}"));
    let mut out = Vec::new();
    let mut sign = 1;
    let mut factor = None;
    for c in inner.chars() {
        match c {
            '-' => sign = -1,
            '0'..='9' if factor.is_none() && inner.contains(['u', 'v', 'w']) && c != '0' => {
                factor = Some(i64::from(c.to_digit(10).unwrap()));
            }
            '0'..='9' => {
                out.push(Index::Number(sign * i64::from(c.to_digit(10).unwrap())));
                sign = 1;
            }
            'u' | 'v' | 'w' => {
                let at = "uvw".find(c).unwrap();
                out.push(Index::Variable(sign * factor.unwrap_or(1), at));
                sign = 1;
                factor = None;
            }
            _ => panic!("no index {c} in {text}"),
        }
    }
    if out.iter().all(|i| matches!(i, Index::Number(_))) {
        for i in &mut out {
            if let Index::Number(n) = *i
                && n != 0
            {
                *i = Index::Variable(n, 0);
            }
        }
    }
    out.try_into()
        .unwrap_or_else(|v: Vec<Index>| panic!("three indices in {text}: {v:?}"))
}

/// The direction of a family at the values `uvw` of u, v, w.
fn at(family: &[Index; 3], uvw: [i64; 3]) -> [i64; 3] {
    family.map(|i| match i {
        Index::Number(n) => n,
        Index::Variable(c, k) => c * uvw[k],
    })
}

/// Whether a family holds a direction or its opposite: some values of u, v, w give it.
fn holds(family: &[Index; 3], d: [i64; 3]) -> bool {
    [1, -1].iter().any(|&s| {
        let d = d.map(|x| s * x);
        let mut uvw: [Option<i64>; 3] = [None; 3];
        family.iter().zip(d).all(|(i, x)| match *i {
            Index::Number(n) => n == x,
            Index::Variable(c, k) => {
                if x % c != 0 {
                    return false;
                }
                *uvw[k].get_or_insert(x / c) == x / c
            }
        })
    })
}

/// The printed sets of a cell: separated by `;`, each of directions separated by `,` and spaces;
/// `None` is no set.
fn sets(cell: &str) -> Vec<Vec<[Index; 3]>> {
    let cell = cell.trim_end_matches("(a)").trim_end_matches("(b)").trim();
    if cell.starts_with("None") {
        return Vec::new();
    }
    cell.split(';')
        .map(|set| {
            set.split([',', ' '])
                .filter(|t| !t.is_empty())
                .map(indices)
                .collect()
        })
        .collect()
}

/// The polar axes of a cell; `Four threefold axes along <111>` are the four body diagonals, one
/// set.
fn polar_axes(cell: &str) -> Vec<Vec<[Index; 3]>> {
    if cell == "Four threefold axes along <111>" {
        return sets("[111] [1-1-1] [-11-1] [-1-11]");
    }
    sets(cell)
}

/// The families of one printed set are images of one another under the class: the orbit of a
/// general direction of each family meets every family of its set. Families of different sets may
/// be images of one another too: print groups them by the symmetry directions of ITA Table
/// 2.1.3.1, which in 432 puts the planes normal to [1-10] and to [110] apart.
fn assert_orbits(s: Setting<CrystalClass>, sets: &[Vec<[Index; 3]>], what: &str) {
    for set in sets {
        for a in set {
            let images: Vec<[i64; 3]> = s
                .orbit(Uvw(at(a, [5, 3, 2])))
                .unwrap()
                .iter()
                .map(|e| e.image.0)
                .collect();
            for b in set {
                assert!(
                    images.iter().any(|&d| holds(b, d)),
                    "{what}: {a:?} and {b:?} are in one printed set"
                );
            }
        }
    }
}

fn nonpolar(s: Setting<CrystalClass>, d: [i64; 3]) -> bool {
    let opposite = Uvw(d.map(|x| -x));
    s.orbit(Uvw(d)).unwrap().iter().any(|e| e.image == opposite)
}

/// A direction as a line: the sign that makes its first non-zero index positive.
fn line(d: [i64; 3]) -> [i64; 3] {
    let first = d.iter().find(|&&x| x != 0).copied().unwrap_or(1);
    d.map(|x| x * first.signum())
}

#[test]
fn the_polar_and_nonpolar_directions_of_the_noncentrosymmetric_classes_are_the_printed_ones() {
    let doc = Document::parse(&common::read("references/itc/vol-a-table-3.2.2.2.md"));
    let rows = doc.tables().unwrap().remove(0).rows;
    // The cell that a print anomaly marks `(b)` is read as the section of the anomaly gives it.
    let anomaly = doc
        .section("Print anomaly (b)")
        .expect("the section of the anomaly (b)");
    let read_as = anomaly
        .field("Read as")
        .expect("the reading of the anomaly");
    // Each row is a setting of its own: the 21 classes, some in several settings.
    let mut system = String::new();
    let mut classes = BTreeSet::new();
    let mut settings = BTreeSet::new();
    let small: Vec<[i64; 3]> = (-3..=3)
        .flat_map(|u| (-3..=3).flat_map(move |v| (-3..=3).map(move |w| [u, v, w])))
        .filter(|d| *d != [0, 0, 0])
        .collect();
    for row in &rows {
        if !row[0].is_empty() {
            system.clone_from(&row[0]);
        }
        let class = row[1].as_str();
        let s = setting(&system, class);
        classes.insert(s.key());
        assert!(
            settings.insert(s.to_string()),
            "{system} {class}: a setting twice"
        );
        // Print anomaly (b) of the transcription: the cell of 622 lacks [uv0] and both
        // separators; it is read as the transcription gives it in the order of the symmetry
        // directions.
        let nonpolar_sets = if row[3].ends_with("(b)") {
            sets(read_as)
        } else {
            sets(&row[3])
        };
        assert_orbits(s, &nonpolar_sets, &format!("{system} {class}, nonpolar"));
        let nonpolar_families: Vec<[Index; 3]> = nonpolar_sets.concat();
        let general = [[5, 3, 2], [7, 2, 11]];
        let probes = small.iter().copied().chain(
            nonpolar_families
                .iter()
                .flat_map(|f| general.map(|g| at(f, g))),
        );
        for d in probes.filter(|d| *d != [0, 0, 0]) {
            let printed = nonpolar_families.iter().any(|f| holds(f, d));
            assert_eq!(
                nonpolar(s, d),
                printed,
                "{system} {class}: the direction {d:?} is {} in print",
                if printed { "nonpolar" } else { "polar" }
            );
        }
        let ours: BTreeSet<[i64; 3]> = s
            .describe_operations()
            .iter()
            .filter(|o| o.kind == OperationKind::Rotation)
            .map(|o| o.axis.unwrap().0)
            .filter(|&d| !nonpolar(s, d))
            .map(line)
            .collect();
        let polar_sets = polar_axes(&row[2]);
        assert_orbits(s, &polar_sets, &format!("{system} {class}, polar axes"));
        let printed: BTreeSet<[i64; 3]> = polar_sets
            .concat()
            .iter()
            .map(|f| line(at(f, [1, 1, 1])))
            .collect();
        assert_eq!(ours, printed, "{system} {class}: the polar symmetry axes");
    }
    assert_eq!(classes.len(), 21, "the 21 noncentrosymmetric classes");
    for class in CrystalClass::ALL {
        let centric = class
            .standard_setting()
            .describe_operations()
            .iter()
            .any(|o| o.kind == OperationKind::Inversion);
        assert_eq!(
            !centric,
            classes.contains(class),
            "{class}: a class of the table is one without the inversion"
        );
    }
}

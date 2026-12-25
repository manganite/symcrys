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
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, OperationKind, Setting, SettingQuery, SymbolicDirection, Uvw};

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
            'u'..='w' => {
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

/// The sets of nonpolar directions of a cell as [`SymbolicDirection`]s, read from their printed
/// text, `None` as no set.
fn printed_directions(cell: &str) -> Vec<Vec<SymbolicDirection<3>>> {
    let cell = cell.trim_end_matches("(b)").trim();
    if cell == "None" {
        return Vec::new();
    }
    let read = |text: &str| text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
    cell.split(';')
        .map(|set| set.split_whitespace().map(read).collect())
        .collect()
}

/// A printed set as the crate writes it: a single direction as it is, and in letters with every
/// letter positive in its first index.
fn as_written(printed: &SymbolicDirection<3>) -> String {
    if let Some(single) = printed.single() {
        return single.to_string();
    }
    let rows = *printed.coefficients().rows();
    let sign = |k: usize| {
        rows.iter()
            .map(|row| row[k])
            .find(|&x| x != 0)
            .unwrap_or(1)
            .signum()
    };
    let index = |row: &[i64; 3]| {
        let k = row.iter().position(|&x| x != 0);
        k.map_or("0".to_string(), |k| match row[k] * sign(k) {
            1 => "uvw"[k..=k].to_string(),
            -1 => format!("-{}", &"uvw"[k..=k]),
            n => format!("{n}{}", &"uvw"[k..=k]),
        })
    };
    format!("[{}]", rows.each_ref().map(index).join(","))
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

/// `polar_axes` gives the printed axes in their order and sense, and `nonpolar_directions` the sets
/// of the cell `nonpolar` in their order. The one difference is which sets stand together:
/// equivalent ones do, where print parts the planes normal to [1-10] and to [110] of 432. Each set
/// is written as [`as_written`] tells.
fn assert_listed(s: Setting<CrystalClass>, axes: &[[Index; 3]], nonpolar: &str) {
    let axes: Vec<Uvw<3>> = axes.iter().map(|f| Uvw(at(f, [1, 1, 1]))).collect();
    assert_eq!(s.polar_axes(), axes, "{s}: the polar axes");
    let mut printed = printed_directions(nonpolar);
    if s.key() == CrystalClass::_432 {
        let normal_to_110 = printed.pop().expect("three printed sets").into_iter();
        let tertiary = printed.last_mut().expect("two printed sets");
        let both = std::mem::take(tertiary).into_iter().zip(normal_to_110);
        *tertiary = both.flat_map(|(a, b)| [a, b]).collect();
    }
    let ours: Vec<Vec<String>> = s
        .nonpolar_directions()
        .iter()
        .map(|set| set.iter().map(ToString::to_string).collect())
        .collect();
    let printed: Vec<Vec<String>> = printed
        .iter()
        .map(|set| set.iter().map(as_written).collect())
        .collect();
    assert_eq!(ours, printed, "{s}: the nonpolar directions");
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
        assert_listed(
            s,
            &polar_sets.concat(),
            if row[3].ends_with("(b)") {
                read_as
            } else {
                &row[3]
            },
        );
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

/// The laws of the polar axes and the nonpolar directions, in every setting of the crystal classes,
/// the plane point groups, the point groups of one dimension and the magnetic point groups: a
/// direction with small indices is in a set exactly where its orbit holds its opposite; no set lies
/// in another; the sets that stand together are images of one another, and no others are; the polar
/// axes are the axes of rotations whose orbit lacks the opposite, and images of the first one in
/// their sense; a magnetic point group has those of its class.
macro_rules! check_laws {
    ($setting:expr, $directions:expr) => {{
        let (s, directions) = ($setting, $directions);
        let sets = s.nonpolar_directions();
        let flat = sets.concat();
        for &d in &directions {
            let orbit = s.orbit(d).unwrap();
            let opposite = Uvw(d.0.map(|x| -x));
            let reversed = orbit.iter().any(|e| e.image == opposite);
            let held = flat.iter().any(|set| set.contains(d).unwrap());
            assert_eq!(held, reversed, "{s}: {d}");
        }
        for (i, a) in flat.iter().enumerate() {
            for (j, b) in flat.iter().enumerate() {
                let inside = directions
                    .iter()
                    .filter(|&&d| b.contains(d).unwrap())
                    .all(|&d| a.contains(d).unwrap());
                assert!(i == j || !inside, "{s}: {b} lies in {a}");
            }
        }
        for (i, of_a) in sets.iter().enumerate() {
            let general: Vec<_> = directions
                .iter()
                .filter(|&&d| flat.iter().filter(|set| set.contains(d).unwrap()).count() == 1)
                .filter(|&&d| of_a[0].contains(d).unwrap())
                .collect();
            let d = **general.first().expect("a direction of one set only");
            let orbit = s.orbit(d).unwrap();
            for (j, of_b) in sets.iter().enumerate() {
                for b in of_b {
                    let met = orbit.iter().any(|e| b.contains(e.image).unwrap());
                    assert_eq!(met, i == j, "{s}: {} and {b}", of_a[0]);
                }
            }
        }
        // The polar axes are the axes of rotations whose orbit lacks the opposite, each once.
        let axes = s.polar_axes();
        let mut expected: Vec<_> = Vec::new();
        for o in s.describe_operations().iter() {
            let Some(axis) = o.axis.filter(|_| o.kind == OperationKind::Rotation) else {
                continue;
            };
            let opposite = Uvw(axis.0.map(|x| -x));
            let reversed = s.orbit(axis).unwrap().iter().any(|e| e.image == opposite);
            if !reversed && !expected.contains(&axis) && !expected.contains(&opposite) {
                expected.push(axis);
            }
        }
        assert_eq!(axes.len(), expected.len(), "{s}: the polar axes");
        for axis in &expected {
            let opposite = Uvw(axis.0.map(|x| -x));
            assert!(
                axes.contains(axis) || axes.contains(&opposite),
                "{s}: {axis}"
            );
        }
        if let Some(&first) = axes.first() {
            let mut orbit: Vec<_> = s.orbit(first).unwrap().iter().map(|e| e.image).collect();
            let mut listed = axes.clone();
            orbit.sort_unstable();
            listed.sort_unstable();
            assert_eq!(orbit, listed, "{s}: the polar axes are one orbit");
        }
    }};
}

#[test]
fn every_setting_obeys_the_laws_of_its_polar_and_nonpolar_directions() {
    let range = -3..=3_i64;
    let space: Vec<Uvw<3>> = range
        .clone()
        .flat_map(|u| (-3..=3).flat_map(move |v| (-3..=3).map(move |w| Uvw([u, v, w]))))
        .filter(|d| d.0 != [0; 3])
        .chain([Uvw([5, 10, 7]), Uvw([5, 7, 11])])
        .collect();
    let plane: Vec<Uvw<2>> = range
        .clone()
        .flat_map(|u| (-3..=3).map(move |v| Uvw([u, v])))
        .filter(|d| d.0 != [0; 2])
        .collect();
    let line: Vec<Uvw<1>> = range.filter(|&u| u != 0).map(|u| Uvw([u])).collect();
    let mut settings = 0;
    for class in CrystalClass::ALL {
        for &s in class.settings() {
            check_laws!(s, space.clone());
            // Where the class holds the inversion every direction is nonpolar.
            let all: SymbolicDirection<3> = "[u,v,w]".parse().unwrap();
            let is_all = s.nonpolar_directions() == [[all]];
            assert_eq!(is_all, class.is_centrosymmetric(), "{s}");
            settings += 1;
        }
    }
    for group in PlanePointGroup::ALL {
        for &s in group.settings() {
            check_laws!(s, plane.clone());
            assert!(
                s.polar_axes().is_empty(),
                "{s}: a rotation of the plane has no axis"
            );
            settings += 1;
        }
    }
    for group in LinePointGroup::ALL {
        check_laws!(group.standard_setting(), line.clone());
        settings += 1;
    }
    assert_eq!(settings, 50 + 12 + 2);
    // In the plane too the sets are in the order of the symmetry directions, in their sense (ITA
    // 2016 Table 2.1.3.1, p. 151).
    let plane_group = "3m1".parse::<Setting<PlanePointGroup>>().unwrap();
    let written: Vec<String> = plane_group.nonpolar_directions()[0]
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(written, ["[10]", "[01]", "[-1-1]"]);
    for group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let class = s.family_group_map().setting();
            assert_eq!(s.polar_axes(), class.polar_axes(), "{s}");
            assert_eq!(s.nonpolar_directions(), class.nonpolar_directions(), "{s}");
        }
    }
}

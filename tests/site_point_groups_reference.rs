//! The point group of a site symmetry is the site-symmetry group print gives: the group named by
//! the oriented site-symmetry symbol, its dots left out, for every Wyckoff position of every
//! setting of ITA 2016 Table 3.2.3.2 (pp. 745–769) as a point, a lattice direction and a face, of
//! Table 3.2.3.1 (pp. 742–744) as a point, a lattice direction and an edge, of the plane groups of
//! ITA 2016 Chapter 2.2 (pp. 176–192) and of the frieze groups of ITC Vol. E (2nd ed., 2010)
//! Part 2 (pp. 32–38) as a point; and of faces and points of magnetic point groups, derived from
//! the printed symbols. Its change of basis carries the operations of the standard setting onto
//! those of the site, time reversal included, and every operation of the site-symmetry group fixes
//! the site.

mod common;

use common::frieze::{FRIEZE_GROUPS, pages};
use common::keys::{class, group, plane_group, plane_point_group};
use common::markdown::Document;
use symcrys::crystal_classes::CrystalClass;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{
    AffineOp, CoordinateChange, Hkl, Identified, NonMagnetic, PointGroupKey, PointOp, Rational,
    Setting, SettingQuery, SymOp, TimeReversal, TranslationPart, Uvw, Vector,
};

/// General values of the parameters x, y, z of printed coordinates and h, k, l of printed Miller
/// indices: no point, direction or face lies on a symmetry element but those its coordinates name.
const VALUES: [i64; 3] = [7, 3, 1];

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A printed coordinate or index, such as `x-y`, `-2x`, `y+1/2`, `-2h` or `1/2`, at the values
/// `values` of x, y, z (h, k, l; i = −(h + k)), read independently of the crate.
fn evaluate(text: &str, values: &[Rational; 3]) -> Rational {
    let mut terms: Vec<String> = Vec::new();
    for c in text.chars() {
        if (c == '+' || c == '-') && terms.last().is_some_and(|t| !t.is_empty()) {
            terms.push(String::new());
        }
        if terms.is_empty() {
            terms.push(String::new());
        }
        terms.last_mut().unwrap().push(c);
    }
    terms.iter().fold(Rational::ZERO, |sum, term| {
        let (sign, body) = match term.strip_prefix('-') {
            Some(b) => (-1, b),
            None => (1, term.trim_start_matches('+')),
        };
        let value = if let Some((at, letter)) = body.char_indices().find(|(_, c)| c.is_alphabetic())
        {
            let coefficient = if at == 0 {
                1
            } else {
                body[..at].parse::<i64>().unwrap()
            };
            let v = match letter {
                'x' | 'h' => values[0],
                'y' | 'k' => values[1],
                'z' | 'l' => values[2],
                // The third Bravais–Miller index, i = −(h + k).
                'i' => -values[0].checked_add(values[1]).unwrap(),
                other => panic!("no parameter {other}: {text}"),
            };
            v.checked_mul(Rational::try_from(coefficient).unwrap())
                .unwrap()
        } else {
            let (n, d) = body.split_once('/').unwrap_or((body, "1"));
            r(n.parse().unwrap(), d.parse().unwrap())
        };
        sum.checked_add(value.checked_mul(Rational::from(sign)).unwrap())
            .unwrap()
    })
}

/// Printed coordinates such as `x,2x,z` or `1/2,y` at `values`.
fn point<const N: usize>(text: &str, values: &[Rational; 3]) -> Vector<Rational, N> {
    let components: Vec<Rational> = text.split(',').map(|c| evaluate(c, values)).collect();
    Vector::new(components.try_into().unwrap())
}

/// Printed integer coordinates or indices at the integer values; four Bravais–Miller indices
/// (hkil) read as (hkl), the third checked to be −(h + k).
fn integers<const N: usize>(text: &str) -> [i64; N] {
    let values = VALUES.map(|v| Rational::try_from(v).unwrap());
    let mut v: Vec<i64> = text
        .split(',')
        .map(|c| {
            let x = evaluate(c, &values);
            assert!(x.is_integer(), "{text}");
            x.numer()
        })
        .collect();
    // The third index of (hki) and (hkil) is i.
    if v.len() == N + 1 {
        assert_eq!(v[2], -(v[0] + v[1]), "{text}");
        v.remove(2);
    }
    v.try_into().unwrap()
}

/// The short symbol of the group an oriented site-symmetry symbol names: its dots left out, and the
/// orientations a symbol gives to one group written as its key writes it. Print writes the site
/// symmetry of the origin of 6/mmm `6mmm` (p. 764), without the slash of the group's symbol.
fn group_of(oriented: &str) -> String {
    let symbol: String = oriented.chars().filter(|&c| c != '.').collect();
    match symbol.as_str() {
        "2mm" | "m2m" => "mm2".into(),
        "-4m2" => "-42m".into(),
        "-62m" => "-6m2".into(),
        "6mmm" => "6/mmm".into(),
        _ => symbol,
    }
}

/// In the plane the reflections of `2mm` are written after the rotation.
fn plane_group_of(oriented: &str) -> PlanePointGroup {
    let symbol = match group_of(oriented).as_str() {
        "mm2" => "2mm".to_string(),
        other => other.to_string(),
    };
    plane_point_group(&symbol).unwrap_or_else(|| panic!("no plane point group {oriented}"))
}

/// The point operation of an operation: its linear part with its time reversal.
fn linear<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    op: &SymOp<N, T, W>,
) -> PointOp<N, T> {
    PointOp::new(*op.linear_part(), (), op.time_reversal()).unwrap()
}

/// Checks that the change of `found` carries each operation of the standard setting, `standard`,
/// onto the operation of the site it corresponds to, matrix and time reversal.
fn check_change<K: PointGroupKey, const N: usize, T: TimeReversal>(
    found: &Identified<K, N>,
    standard: &[PointOp<N, T>],
    site: &[PointOp<N, T>],
    what: &str,
) {
    let change: &CoordinateChange<N> = found.change_from_standard();
    assert_eq!(found.correspondence().len(), site.len(), "{what}");
    assert_eq!(standard.len(), site.len(), "{what}");
    for (op, &j) in site.iter().zip(found.correspondence()) {
        assert_eq!(standard[j].transformed(change).unwrap(), *op, "{what}");
    }
}

/// Checks that the change (P, −P·x), P that of `found` and x the exact point, carries each
/// operation (W, 0) of the standard setting, `standard`, onto the affine operation of the
/// site-symmetry group it corresponds to: P⁻¹WP and P⁻¹(W − I)(−P·x) (ITA 2016 § 1.5.2, p. 84).
fn check_affine_change<K: PointGroupKey>(
    found: &Identified<K, 2>,
    standard: &[PointOp<2>],
    x: &Vector<Rational, 2>,
    group: &[AffineOp<2>],
    what: &str,
) {
    let p = found.change_from_standard().linear_part();
    let shift = -p.checked_apply(x).unwrap();
    let change = CoordinateChange::new(*p, shift).unwrap();
    for (op, &j) in group.iter().zip(found.correspondence()) {
        let w = AffineOp::new(*standard[j].linear_part(), Vector::zero(), NonMagnetic).unwrap();
        assert_eq!(w.transformed(&change).unwrap(), *op, "{what}");
    }
}

/// The setting of a printed entry of Table 3.2.3.2: its short symbol and its axes.
fn class_setting(short: &str, axes: &str) -> Setting<CrystalClass> {
    match axes {
        "rhombohedral axes" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with(SettingQuery::new().axes(AxialSystem::Rhombohedral))
            .unwrap(),
        "unique axis c" => short
            .parse::<CrystalClass>()
            .unwrap()
            .setting_with(SettingQuery::new().unique_axis(UniqueAxis::C))
            .unwrap(),
        _ => short.parse().unwrap(),
    }
}

#[test]
fn every_point_direction_and_face_of_a_crystal_class_has_the_printed_site_symmetry_group() {
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let values = VALUES.map(|v| Rational::try_from(v).unwrap());
    let mut sites = 0;
    for row in &rows {
        let (short, axes, letter, oriented) = (&row[0], &row[1], &row[4], &row[5]);
        let s = class_setting(short, axes);
        let expected = class(&group_of(oriented)).unwrap_or_else(|| panic!("{oriented}"));
        let what = format!("{short} {axes} {letter} {oriented}");
        let first = row[6].split(' ').next().unwrap();
        // The point of the first coordinates.
        let x = point::<3>(first, &values);
        let site = s.site_symmetry(x).unwrap();
        for op in &site.group {
            assert_eq!(op.point(x).unwrap(), x, "{what}");
        }
        let found = site.point_group().unwrap();
        assert_eq!(found.key(), expected, "{what}: point");
        let standard = found.key().standard_setting();
        check_change(&found, standard.operations(), &site.group, &what);
        sites += 1;
        if letter == "o" {
            continue;
        }
        // The lattice direction from the origin to it, and the face of the row.
        let uvw = Uvw(integers::<3>(first));
        let site = s.site_symmetry(uvw).unwrap();
        let found = site.point_group().unwrap();
        assert_eq!(found.key(), expected, "{what}: direction");
        check_change(&found, standard.operations(), &site.group, &what);
        let hkl = Hkl(integers::<3>(&row[7]));
        let site = s.site_symmetry(hkl).unwrap();
        for op in &site.group {
            assert_eq!(op.face(hkl).unwrap(), hkl, "{what}");
        }
        let found = site.point_group().unwrap();
        assert_eq!(found.key(), expected, "{what}: face {hkl:?}");
        check_change(&found, standard.operations(), &site.group, &what);
        sites += 2;
    }
    // 183 positions, 30 of them the origin o, which has no direction and no face: counts of the
    // rows of the transcription, not printed numbers.
    assert_eq!(rows.len(), 183);
    assert_eq!(sites, 183 + 2 * (183 - 30));
}

/// The setting of a printed headline of Table 3.2.3.1: `3m1` and `31m` are the settings 1 and 2
/// of `3m`.
fn plane_point_setting(headline: &str) -> Setting<PlanePointGroup> {
    let (key, number) = match headline {
        "3m1" => ("3m", 1),
        "31m" => ("3m", 2),
        other => (other, 1),
    };
    plane_point_group(key).unwrap().setting(number).unwrap()
}

#[test]
fn every_point_direction_and_edge_of_a_plane_point_group_has_the_printed_site_symmetry_group() {
    let doc = Document::parse(&common::read("references/itc/vol-a-table-3.2.3.1.md"));
    let tables = doc.tables().unwrap();
    let (positions, forms) = (&tables[0].rows, &tables[1].rows);
    let values = VALUES.map(|v| Rational::try_from(v).unwrap());
    let mut sites = 0;
    for row in positions {
        let (headline, letter, oriented) = (&row[0], &row[3], &row[4]);
        let s = plane_point_setting(headline);
        let expected = plane_group_of(oriented);
        let what = format!("{headline} {letter} {oriented}");
        let first = row[5].split("; ").next().unwrap();
        let x = point::<2>(first, &values);
        let site = s.site_symmetry(x).unwrap();
        let found = site.point_group().unwrap();
        assert_eq!(found.key(), expected, "{what}: point");
        let standard = found.key().standard_setting();
        check_change(&found, standard.operations(), &site.group, &what);
        sites += 1;
        if letter == "o" {
            continue;
        }
        let site = s.site_symmetry(Uvw(integers::<2>(first))).unwrap();
        let found = site.point_group().unwrap();
        assert_eq!(found.key(), expected, "{what}: direction");
        check_change(&found, standard.operations(), &site.group, &what);
        // The first edge of each edge form of the position.
        for form in forms
            .iter()
            .filter(|f| f[0] == *headline && f[1] == *letter)
        {
            let edge = Hkl(integers::<2>(form[5].split("; ").next().unwrap()));
            let site = s.site_symmetry(edge).unwrap();
            let found = site.point_group().unwrap();
            assert_eq!(found.key(), expected, "{what}: edge {edge:?}");
            check_change(&found, standard.operations(), &site.group, &what);
            sites += 1;
        }
        sites += 1;
    }
    // 29 positions, 9 of them the origin o; 23 edge forms of the others.
    assert_eq!(positions.len(), 29);
    assert_eq!(sites, 29 + (29 - 9) + 23);
}

/// The parameters x = 1/7, y = 3/11 of printed coordinates of a group with translations: on no
/// symmetry element of a plane or frieze group but those the coordinates name.
fn parameters() -> [Rational; 3] {
    [r(1, 7), r(3, 11), Rational::ZERO]
}

#[test]
fn every_position_of_a_plane_group_has_the_printed_site_symmetry_group() {
    let document = Document::parse(&common::read(common::plane_groups::PLANE_GROUPS));
    let mut rows = 0;
    for page in common::plane_groups::pages(&document) {
        let symbol = page.symbol;
        let s = plane_group(symbol).unwrap().standard_setting();
        let table = &page.positions();
        for row in &table.rows {
            let what = format!("{symbol} {} {}", row[1], row[2]);
            let x = point::<2>(row[3].split("; ").next().unwrap(), &parameters());
            let site = s.site_symmetry(x).unwrap();
            // The operations (W, w + t) fix the point itself, not only modulo the lattice.
            for op in &site.group {
                assert_eq!(op.point(site.site).unwrap(), site.site, "{what}");
            }
            let found = site.point_group().unwrap();
            assert_eq!(found.key(), plane_group_of(&row[2]), "{what}");
            let linear: Vec<PointOp<2>> = site.group.iter().map(linear).collect();
            let standard = found.key().standard_setting();
            check_change(&found, standard.operations(), &linear, &what);
            check_affine_change(
                &found,
                standard.operations(),
                &site.site,
                &site.group,
                &what,
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 72);
}

#[test]
fn every_position_of_a_frieze_group_has_the_printed_site_symmetry_group() {
    let text = common::read(FRIEZE_GROUPS);
    let document = Document::parse(&text);
    let mut rows = 0;
    for (frieze, section) in pages(&document) {
        let s = frieze.standard_setting();
        let table = section.tables().unwrap().remove(0);
        for row in &table.rows {
            let what = format!("{frieze} {} {}", row[1], row[2]);
            let x = point::<2>(row[3].split("; ").next().unwrap(), &parameters());
            let site = s.site_symmetry(x).unwrap();
            for op in &site.group {
                assert_eq!(op.point(site.site).unwrap(), site.site, "{what}");
            }
            // The site symmetry of a frieze group is a point group of the plane.
            let found = site.point_group().unwrap();
            assert_eq!(found.key(), plane_group_of(&row[2]), "{what}");
            let linear: Vec<PointOp<2>> = site.group.iter().map(linear).collect();
            let standard = found.key().standard_setting();
            check_change(&found, standard.operations(), &linear, &what);
            check_affine_change(
                &found,
                standard.operations(),
                &site.site,
                &site.group,
                &what,
            );
            rows += 1;
        }
    }
    // The rows of the transcription, a count of the file, not a printed number.
    assert_eq!(rows, 1 + 3 + 3 + 2 + 1 + 6 + 3);
}

/// Sites of magnetic point groups whose magnetic site-symmetry group follows from print: the site,
/// a point or a face, and its site-symmetry group in the family group F are those of a printed
/// position of ITA 2016 Table 3.2.3.2 (`references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md`,
/// the point of its first coordinates or its face, at the values of the test); each operation of
/// the site-symmetry group carries a prime where the magnetic symbol of ITC Vol. D Table 1.5.2.3
/// (pp. 111–112), read along the same symmetry directions (ITA 2016 Table 2.1.3.1), primes the
/// element it names, a product of two elements the sum of their primes; a grey group 1′ besides.
/// Each entry: the setting, its family group and the letter of the printed position, and the
/// magnetic site-symmetry group so derived.
#[test]
fn faces_and_points_of_magnetic_point_groups_have_the_derived_magnetic_site_symmetry_group() {
    enum Site {
        Face,
        Point,
    }
    let cases = [
        // mmm (p. 748): the face (001) of c is fixed by 2 along c and the mirrors normal to a and
        // b, `mm2`; in m'm'm both mirrors are primed and 2 = m·m is not.
        ("m'm'm", "mmm", "c", Site::Face, "m'm'2"),
        // The face (100) of a: `2mm`, 2 along a, mirrors normal to b (primed) and c (not);
        // 2 = m'·m is primed: 2'm'm, the group of the type m'm2'.
        ("m'm'm", "mmm", "a", Site::Face, "2'm'm"),
        // In the standard setting mm'm' the face (001) keeps 2 along c, primed as m'·m', and the
        // mirrors normal to a (unprimed) and b (primed).
        ("mm'm'", "mmm", "c", Site::Face, "2'm'm"),
        // 4/mmm (p. 752): the face (001) of a is fixed by `4mm`; in 4/mm'm' the 4 and the mirror
        // normal to c are unprimed, those along the secondary and tertiary directions primed.
        ("4/mm'm'", "4/mmm", "a", Site::Face, "4m'm'"),
        // m-3m (p. 769): the face (111) of b is fixed by `.3m`; the grey group adds 1'.
        ("m-3m1'", "m-3m", "b", Site::Face, "3m1'"),
        // 4/m (p. 749): a point 0,0,z of a on the fourfold axis, `4..`; in 4'/m the fourfold
        // rotation is primed.
        ("4'/m", "4/m", "a", Site::Point, "4'"),
        // -1 (p. 745): the origin o is fixed by -1, primed in -1'; a general face of a by 1 only.
        ("-1'", "-1", "o", Site::Point, "-1'"),
        ("-1'", "-1", "a", Site::Face, "1"),
    ];
    let doc = Document::parse(&common::read(
        "references/itc/vol-a-table-3.2.3.2-wyckoff-positions.md",
    ));
    let rows = doc.tables().unwrap().remove(0).rows;
    let values = VALUES.map(|v| Rational::try_from(v).unwrap());
    for (symbol, family_symbol, letter, site, magnetic) in cases {
        let row = rows
            .iter()
            .find(|r| r[0] == family_symbol && r[1].is_empty() && r[4] == letter)
            .unwrap_or_else(|| panic!("no position {family_symbol} {letter}"));
        let printed = &row[5];
        let s: Setting<MagneticPointGroup> = symbol.parse().unwrap();
        assert_eq!(
            s.key().crystal_class().to_string(),
            family_symbol,
            "{symbol}"
        );
        let what = format!("{symbol} {letter} {printed} {magnetic}");
        let (found, ops, family) = match site {
            Site::Face => {
                let hkl = Hkl(integers::<3>(&row[7]));
                let site = s.site_symmetry(hkl).unwrap();
                let family = s.family_group_map().setting().site_symmetry(hkl).unwrap();
                (
                    site.point_group().unwrap(),
                    site.group,
                    family.point_group().unwrap().key(),
                )
            }
            Site::Point => {
                let x = point::<3>(row[6].split(' ').next().unwrap(), &values);
                let site = s.site_symmetry(x).unwrap();
                let family = s.family_group_map().setting().site_symmetry(x).unwrap();
                (
                    site.point_group().unwrap(),
                    site.group,
                    family.point_group().unwrap().key(),
                )
            }
        };
        // The site symmetry in the family group F is the printed one.
        assert_eq!(family, class(&group_of(printed)).unwrap(), "{what}");
        assert_eq!(found.key(), group(magnetic), "{what}");
        let standard = found.key().standard_setting();
        check_change(&found, standard.operations(), &ops, &what);
    }
}

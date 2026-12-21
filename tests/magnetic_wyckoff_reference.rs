//! The magnetic moments of the Wyckoff positions of the magnetic point groups are those Litvin,
//! _Magnetic Space Groups_ (2007), prints, read from
//! `references/litvin/magnetic-space-groups-2007-positions.md`, the general position of P6′ from
//! `references/litvin/magnetic-space-groups-2007-general-positions.md`: in the symmorphic groups
//! P6′ (No. 168.3.1341), P3m′1 (No. 156.3.1281) and P6′m′m (No. 183.3.1417), with the origin on the
//! point group, a position whose coordinates have no constant term is fixed by operations through
//! the origin only, so that it is the position of the magnetic point group 6′, 3m′1 or 6′m′m with
//! the same coordinates, multiplicity, oriented site symmetry and moments. The moments are given
//! as print gives them, along the basis vectors of hexagonal axes (ITA 2016 § 3.6.3.9, p. 862):
//! `[u,2u,0]` at x,0,z in 6′m′m, which in an orthonormal frame is a moment along y.

mod common;

use std::collections::BTreeMap;

use common::markdown::Document;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::{Coordinates, Matrix, Setting};

const POSITIONS: &str = "references/litvin/magnetic-space-groups-2007-positions.md";
const GENERAL_POSITIONS: &str = "references/litvin/magnetic-space-groups-2007-general-positions.md";

/// The rows of a group's general position in the transcription of general positions, where it is
/// there, as the rows of the transcription of positions: the position (`6 d`), its site symmetry,
/// the coordinates and the moment.
fn general_position(heading: &str) -> Vec<Vec<String>> {
    let doc = Document::parse(&common::read(GENERAL_POSITIONS));
    let Some(section) = doc.section(heading) else {
        return Vec::new();
    };
    let field = section
        .field("Position")
        .expect("the general position is named");
    let (label, site) = field.rsplit_once(' ').unwrap();
    let table = section.tables().unwrap().remove(1);
    let (c, m) = (
        table.column("Coordinates").unwrap(),
        table.column("Moment").unwrap(),
    );
    table
        .rows
        .iter()
        .map(|r| vec![label.into(), site.into(), r[c].clone(), r[m].clone()])
        .collect()
}

/// A printed moment `[u,2u,0]` as the matrix of the coefficients of u, v, w, one row per component,
/// read as coordinates in x, y, z are.
fn moment(text: &str) -> Matrix<i64, 3> {
    let inner = text
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("a moment in brackets: {text}"));
    let as_coordinates: String = inner
        .chars()
        .map(|c| match c {
            'u' => 'x',
            'v' => 'y',
            'w' => 'z',
            c => c,
        })
        .collect();
    let read: Coordinates<3> = as_coordinates
        .parse()
        .unwrap_or_else(|e| panic!("{text}: {e}"));
    assert!(read.constant.components().iter().all(|c| c.is_zero()));
    read.linear
}

/// A printed position: its multiplicity and letter, its site symmetry, and per coordinate the
/// coordinates and the moment, in print's order.
struct Printed {
    label: String,
    site_symmetry: String,
    rows: Vec<(Coordinates<3>, Matrix<i64, 3>)>,
}

/// The printed positions of a group whose coordinates have no constant term, by their label.
fn through_origin(rows: &[Vec<String>]) -> Vec<Printed> {
    let mut by_label: BTreeMap<String, Printed> = BTreeMap::new();
    let mut order = Vec::new();
    for row in rows {
        let coordinates: Coordinates<3> = row[2].parse().unwrap();
        if coordinates
            .constant
            .components()
            .iter()
            .any(|c| !c.is_zero())
        {
            continue;
        }
        let entry = by_label.entry(row[0].clone()).or_insert_with(|| {
            order.push(row[0].clone());
            Printed {
                label: row[0].clone(),
                site_symmetry: row[1].clone(),
                rows: Vec::new(),
            }
        });
        assert_eq!(entry.site_symmetry, row[1], "{}", row[0]);
        entry.rows.push((coordinates, moment(&row[3])));
    }
    order
        .iter()
        .map(|label| by_label.remove(label).unwrap())
        .collect()
}

#[test]
fn the_moments_of_the_positions_are_the_printed_ones_along_the_basis_vectors() {
    let doc = Document::parse(&common::read(POSITIONS));
    let mut groups = 0;
    for section in doc.sections().into_iter().filter(|s| s.level == 2) {
        let heading = section.heading;
        let table = section.tables().unwrap().remove(0);
        // The groups of three dimensions: their coordinates have three components.
        let coordinates = table.column_cells("Coordinates").unwrap();
        if coordinates[0].split(',').count() != 3 {
            continue;
        }
        // The headline names the point group of the origin, the setting compared.
        let headline = section.field("Headline").expect("a headline");
        let point_group = headline
            .split(" | ")
            .find_map(|part| part.strip_prefix("point group "))
            .unwrap_or_else(|| panic!("{heading}: no point group in {headline}"));
        let setting: Setting<MagneticPointGroup> = point_group.parse().unwrap();
        let mut rows = general_position(heading);
        rows.extend(table.rows);
        let printed = through_origin(&rows);
        assert!(!printed.is_empty(), "{heading}");
        groups += 1;
        // Every position of the point group is printed, and every printed position through the
        // origin is one of the point group.
        let positions = setting.wyckoff_positions();
        assert_eq!(positions.len(), printed.len(), "{heading}");
        for p in &printed {
            let what = format!("{heading} {}", p.label);
            let position = positions
                .iter()
                .find(|q| q.coordinates().contains(&p.rows[0].0))
                .unwrap_or_else(|| panic!("{what}: no position at {}", p.rows[0].0));
            let multiplicity: usize = p.label.split(' ').next().unwrap().parse().unwrap();
            assert_eq!(position.multiplicity(), multiplicity, "{what}");
            assert_eq!(position.coordinates().len(), p.rows.len(), "{what}");
            assert_eq!(position.site_symmetry_symbol(), p.site_symmetry, "{what}");
            for (coordinates, printed_moment) in &p.rows {
                let k = position
                    .coordinates()
                    .iter()
                    .position(|c| c == coordinates)
                    .unwrap_or_else(|| panic!("{what}: no coordinates {coordinates}"));
                assert_eq!(
                    position.moments()[k],
                    *printed_moment,
                    "{what} at {coordinates}"
                );
            }
        }
    }
    assert!(groups > 0);
}

/// The moment at the second coordinates of the general position of P6′ as Litvin prints it,
/// -y,x-y,z with [v̄,u−v,w], is the image of [u,v,w] under 3⁺ with hexagonal axes: in the basis
/// a, b, c its components are no Cartesian ones, which would be rotated by 120° about z with
/// entries ±√3/2.
#[test]
fn a_moment_in_hexagonal_axes_is_carried_by_the_integer_matrix_of_its_operation() {
    let setting: Setting<MagneticPointGroup> = "6'".parse().unwrap();
    let general = &setting.wyckoff_positions()[0];
    let printed = general_position("168.3.1341 P6'");
    let row = printed
        .get(1)
        .expect("the second coordinates of the general position");
    let coordinates: Coordinates<3> = row[2].parse().unwrap();
    assert_eq!(general.coordinates()[1], coordinates);
    assert_eq!(general.moments()[1], moment(&row[3]));
    // An integer matrix that is not orthogonal: the basis is not Cartesian.
    let m = moment(&row[3]);
    let rows = m.rows();
    assert!((0..3).any(|i| rows[i].iter().map(|x| x * x).sum::<i64>() != 1));
}

//! The Wyckoff positions and edge forms of the plane point groups are as ITA 2016 Table 3.2.3.1
//! (pp. 742–744) prints them, for each group in each orientation it prints (`3m1` and `31m`, the
//! settings 1 and 2 of `3m`):
//!
//! - **Positions:** multiplicity, letter, oriented site-symmetry symbol and coordinate doublets,
//!   general position first, the origin `o` last where it is a position of its own.
//! - **Forms:** per position the basic form and the limiting form, with the name of the edge form
//!   and the first of the printed edges.
//! - **Edges:** the printed edges of each form are the orbit of its first edge under the group,
//!   and its face symmetry the operations that fix its first printed edge, as many as the order
//!   of the group over the number of printed edges.

mod common;

use std::collections::BTreeSet;

use common::markdown::Document;
use symcrys::plane_point_groups::{PlaneCrystalFormType, PlanePointGroup};
use symcrys::{CatalogueKey, Hkl, Matrix, Setting};

/// The setting of a printed headline: the one setting of a plane point group with that symbol
/// (`3m1` and `31m` are the two orientations of 3m).
fn setting(headline: &str) -> Setting<PlanePointGroup> {
    let found: Vec<Setting<PlanePointGroup>> = PlanePointGroup::ALL
        .iter()
        .flat_map(|g| g.settings().iter().copied())
        .filter(|s| s.symbol() == headline)
        .collect();
    assert_eq!(found.len(), 1, "the setting of the headline {headline}");
    found[0]
}

/// A printed doublet such as `-x+y,-x`, read independently of the crate: the coefficients of x
/// and y of each coordinate.
fn doublet(s: &str) -> Matrix<i64, 2> {
    let mut w = [[0; 2]; 2];
    for (i, component) in s.split(',').enumerate() {
        for (at, letter) in component.char_indices().filter(|(_, c)| c.is_alphabetic()) {
            let before = &component[..at];
            let start = before.rfind(['+', '-']).unwrap_or(0);
            let factor = &before[start..];
            let sign = if factor.starts_with('-') { -1 } else { 1 };
            let digits = factor.trim_start_matches(['+', '-']);
            let coefficient = if digits.is_empty() {
                1
            } else {
                digits.parse().unwrap()
            };
            let column = match letter {
                'x' => 0,
                'y' => 1,
                c => panic!("no coordinate {c} in the plane: {s}"),
            };
            w[i][column] += sign * coefficient;
        }
    }
    Matrix::new(w)
}

/// The values of h, k and i = −(h + k) at which the printed edges with letters are evaluated:
/// general enough that only the identity fixes the edge (h k).
const H: i64 = 5;
const K: i64 = 2;

/// A printed edge such as `i,h,k` or `1,-2,1`, read independently of the crate: (h k) at the
/// values above; of three indices the third is i and is checked.
fn edge(s: &str) -> [i64; 2] {
    let value = |t: &str| -> i64 {
        let (sign, body) = t.strip_prefix('-').map_or((1, t), |b| (-1, b));
        sign * match body {
            "h" => H,
            "k" => K,
            "i" => -(H + K),
            n => n.parse::<i64>().unwrap(),
        }
    };
    let v: Vec<i64> = s.split(',').map(value).collect();
    if v.len() == 3 {
        assert_eq!(v[2], -(v[0] + v[1]), "{s}: i = −(h + k)");
    }
    [v[0], v[1]]
}

fn tables() -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let text = common::read("references/itc/vol-a-table-3.2.3.1.md");
    let document = Document::parse(&text);
    let mut positions = None;
    let mut forms = None;
    for section in document.sections() {
        for table in section.tables().unwrap() {
            match table.header.get(2).map(String::as_str) {
                Some("Multiplicity") => positions = Some(table.rows.clone()),
                Some("Form") => forms = Some(table.rows.clone()),
                _ => {}
            }
        }
    }
    (positions.unwrap(), forms.unwrap())
}

/// The printed headlines, each group in each orientation it prints, in printed order.
fn headlines(rows: &[Vec<String>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in rows {
        if !out.contains(&r[0]) {
            out.push(r[0].clone());
        }
    }
    assert!(!out.is_empty(), "no headlines");
    out
}

#[test]
fn every_plane_point_group_has_the_positions_ita_prints() {
    let (rows, _) = tables();
    let mut compared = 0;
    for headline in headlines(&rows) {
        let headline = headline.as_str();
        let printed: Vec<&Vec<String>> = rows.iter().filter(|r| r[0] == headline).collect();
        let got = setting(headline).wyckoff_positions();
        assert_eq!(got.len(), printed.len(), "{headline}");
        for (position, row) in got.iter().zip(printed) {
            assert_eq!(position.multiplicity().to_string(), row[2], "{headline}");
            assert_eq!(position.letter().to_string(), row[3], "{headline}");
            assert_eq!(
                position.site_symmetry_symbol(),
                row[4],
                "{headline} {}",
                row[3]
            );
            let doublets: Vec<Matrix<i64, 2>> = row[5].split("; ").map(doublet).collect();
            let computed: Vec<Matrix<i64, 2>> =
                position.coordinates().iter().map(|c| c.linear).collect();
            assert_eq!(computed, doublets, "{headline} {}", row[3]);
            assert!(position.coordinates().iter().all(|c| c.constant.is_zero()));
            compared += 1;
        }
    }
    assert_eq!(compared, rows.len());
}

#[test]
fn the_kinds_of_edge_forms_are_in_the_order_of_their_first_printing() {
    let (_, rows) = tables();
    let mut printed: Vec<String> = Vec::new();
    for row in rows.iter().filter(|r| !r[3].is_empty()) {
        let name = row[3].to_lowercase();
        if !printed.contains(&name) {
            printed.push(name);
        }
    }
    let ours: Vec<String> = PlaneCrystalFormType::ALL
        .iter()
        .map(|t| t.names()[0].to_string())
        .collect();
    assert_eq!(ours, printed);
}

#[test]
fn every_plane_point_group_has_the_edge_forms_ita_prints() {
    let (_, rows) = tables();
    let mut compared = 0;
    for headline in headlines(&rows) {
        let headline = headline.as_str();
        let s = setting(headline);
        let printed: Vec<&Vec<String>> = rows
            .iter()
            .filter(|r| r[0] == headline && r[1] != "o")
            .collect();
        let got = s.crystal_forms();
        assert_eq!(got.len(), printed.len(), "{headline}");
        for (form, row) in got.iter().zip(printed) {
            let label = format!("{headline} {} {}", row[1], row[2]);
            assert_eq!(form.letter().to_string(), row[1], "{label}");
            assert_eq!(form.is_basic(), row[2] == "basic", "{label}");
            assert_eq!(form.form_type().names(), [row[3].to_lowercase()], "{label}");
            let edges: Vec<[i64; 2]> = row[5].split("; ").map(edge).collect();
            assert_eq!(form.multiplicity(), edges.len(), "{label}");
            // The first printed edge, with letters or numbers as ITA writes it.
            let first = row[5].split("; ").next().unwrap();
            let indices = form.miller_indices();
            assert_eq!(indices.to_string(), first, "{label}");
            // Its forms in h and k give the printed edge at the values above, and i, where ITA
            // prints three indices, the printed third.
            assert_eq!(indices.has_i(), first.split(',').count() == 3, "{label}");
            let [h, k] = edge(first);
            assert_eq!(indices.substitute(Hkl([H, K])), Ok(Hkl([h, k])), "{label}");
            if let Some(i) = indices.i() {
                assert_eq!(i.value(Hkl([H, K])), Ok(-(h + k)), "{label}");
            }
            // Its face symmetry: the operations W with (h k)·W = (h k), as many as the order of
            // the group over the number of printed edges.
            let fixing: Vec<usize> = s
                .operations()
                .iter()
                .enumerate()
                .filter(|(_, op)| {
                    let w = op.linear_part().rows();
                    [h * w[0][0] + k * w[1][0], h * w[0][1] + k * w[1][1]] == [h, k]
                })
                .map(|(i, _)| i)
                .collect();
            assert_eq!(fixing.len() * edges.len(), s.operations().len(), "{label}");
            assert_eq!(form.face_symmetry_operations(), fixing, "{label}");
            // The printed edges are the orbit of the first under the group.
            let orbit: BTreeSet<[i64; 2]> = s
                .orbit(Hkl(edges[0]))
                .unwrap()
                .into_iter()
                .map(|e| e.image.0)
                .collect();
            assert_eq!(orbit, edges.iter().copied().collect(), "{label}");
            compared += 1;
        }
    }
    assert_eq!(compared, rows.iter().filter(|r| r[1] != "o").count());
}

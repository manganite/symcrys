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

use common::coordinates::coordinates;
use common::plane_point_groups::{PlaneForm, PlanePosition, forms, positions};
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

/// The printed headlines, each group in each orientation it prints, in printed order.
fn headlines(groups: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for g in groups {
        if !out.contains(&g) {
            out.push(g);
        }
    }
    assert!(!out.is_empty(), "no headlines");
    out
}

#[test]
fn every_plane_point_group_has_the_positions_ita_prints() {
    let rows = positions();
    let mut compared = 0;
    for headline in headlines(rows.iter().map(|r| r.group.clone())) {
        let headline = headline.as_str();
        let printed: Vec<&PlanePosition> = rows.iter().filter(|r| r.group == headline).collect();
        let got = setting(headline).wyckoff_positions();
        assert_eq!(got.len(), printed.len(), "{headline}");
        for (position, row) in got.iter().zip(printed) {
            assert_eq!(
                position.multiplicity().to_string(),
                row.multiplicity,
                "{headline}"
            );
            assert_eq!(position.letter().to_string(), row.letter, "{headline}");
            assert_eq!(
                position.site_symmetry_symbol(),
                row.site,
                "{headline} {}",
                row.letter
            );
            let doublets: Vec<Matrix<i64, 2>> = row
                .coordinates
                .split("; ")
                .map(|c| {
                    let (w, t) = coordinates(c);
                    assert!(t.is_zero(), "{c}: no constant term");
                    w
                })
                .collect();
            let computed: Vec<Matrix<i64, 2>> =
                position.coordinates().iter().map(|c| c.linear).collect();
            assert_eq!(computed, doublets, "{headline} {}", row.letter);
            assert!(position.coordinates().iter().all(|c| c.constant.is_zero()));
            compared += 1;
        }
    }
    assert_eq!(compared, rows.len());
}

#[test]
fn the_kinds_of_edge_forms_are_in_the_order_of_their_first_printing() {
    let rows = forms();
    let mut printed: Vec<String> = Vec::new();
    for row in rows.iter().filter(|r| !r.edge_form.is_empty()) {
        let name = row.edge_form.to_lowercase();
        if !printed.contains(&name) {
            printed.push(name);
        }
    }
    let ours: Vec<String> = PlaneCrystalFormType::ALL
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(ours, printed);
}

#[test]
fn every_plane_point_group_has_the_edge_forms_ita_prints() {
    let rows = forms();
    let mut compared = 0;
    for headline in headlines(rows.iter().map(|r| r.group.clone())) {
        let headline = headline.as_str();
        let s = setting(headline);
        let printed: Vec<&PlaneForm> = rows
            .iter()
            .filter(|r| r.group == headline && r.letter != "o")
            .collect();
        let got = s.crystal_forms();
        assert_eq!(got.len(), printed.len(), "{headline}");
        for (form, row) in got.iter().zip(printed) {
            let label = format!("{headline} {} {}", row.letter, row.form);
            assert_eq!(form.letter().to_string(), row.letter, "{label}");
            assert_eq!(form.is_basic(), row.form == "basic", "{label}");
            assert_eq!(
                form.form_type().names(),
                [row.edge_form.to_lowercase()],
                "{label}"
            );
            assert_eq!(row.edge_form.parse(), Ok(form.form_type()), "{label}");
            let edges: Vec<[i64; 2]> = row.edges.split("; ").map(edge).collect();
            assert_eq!(form.multiplicity(), edges.len(), "{label}");
            // The first printed edge, with letters or numbers as ITA writes it.
            let first = row.edges.split("; ").next().unwrap();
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
            // Every printed edge makes this form.
            for &printed in &edges {
                assert_eq!(s.crystal_form(Hkl(printed)), Ok(form), "{label}");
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
    assert_eq!(compared, rows.iter().filter(|r| r.letter != "o").count());
}

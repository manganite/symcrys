//! The restrictions on the cell of a crystal system of the plane are those its holohedry imposes: a
//! cell that meets them, with any values of the parameters to be determined, has a metric that
//! every operation of the holohedry keeps, and a cell that breaks one of them has a metric that an
//! operation of the holohedry changes. The holohedry is the plane point group of the system of the
//! highest order.

use proptest::prelude::*;
use symcrys_next::plane_point_groups::{PlaneCellParameters, PlaneCrystalSystem, PlanePointGroup};
use symcrys_next::{CatalogueKey, CellAngle, CellParameter, CellRestrictions};

const SYSTEMS: [PlaneCrystalSystem; 4] = [
    PlaneCrystalSystem::Oblique,
    PlaneCrystalSystem::Rectangular,
    PlaneCrystalSystem::Square,
    PlaneCrystalSystem::Hexagonal,
];

fn holohedry(system: PlaneCrystalSystem) -> PlanePointGroup {
    PlanePointGroup::ALL
        .iter()
        .copied()
        .filter(|g| g.crystal_system() == system)
        .max_by_key(|g| g.order())
        .unwrap()
}

/// Whether every operation W of the holohedry keeps the metric G of the cell, `WᵀGW = G`, to a few
/// units of rounding.
fn kept(system: PlaneCrystalSystem, cell: &PlaneCellParameters) -> bool {
    let g = cell.lattice().unwrap().metric().unwrap();
    let g = g.rows();
    let scale = g.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs()));
    holohedry(system)
        .default_setting()
        .operations()
        .iter()
        .all(|op| {
            let w = op
                .linear_part()
                .rows()
                .map(|row| row.map(|x| f64::from(i32::try_from(x).unwrap())));
            (0..2).all(|i| {
                (0..2).all(|j| {
                    let image: f64 = (0..2)
                        .flat_map(|k| (0..2).map(move |l| (k, l)))
                        .map(|(k, l)| w[k][i] * g[k][l] * w[l][j])
                        .sum();
                    (image - g[i][j]).abs() <= 1e-12 * scale
                })
            })
        })
}

/// The cell with the free values a, b, γ where the restrictions leave them free.
fn cell(r: &CellRestrictions, a: f64, b: f64, gamma: f64) -> PlaneCellParameters {
    let equal_ab = r
        .equal
        .iter()
        .any(|s| s == &[CellParameter::A, CellParameter::B]);
    let fixed = r
        .fixed_angles
        .iter()
        .find(|(p, _)| *p == CellAngle::Gamma)
        .map(|&(_, v)| v);
    PlaneCellParameters {
        a,
        b: if equal_ab { a } else { b },
        gamma: fixed.unwrap_or(gamma),
    }
}

#[test]
fn the_parameters_to_be_determined_are_those_no_restriction_gives() {
    use CellParameter::{A, B, Gamma};
    for s in SYSTEMS {
        let r = holohedry(s).default_setting().cell_restrictions();
        let mut given: Vec<CellParameter> =
            r.equal.iter().flat_map(|set| set[1..].to_vec()).collect();
        given.extend(r.fixed_angles.iter().map(|&(p, _)| CellParameter::from(p)));
        let mut all = r.parameters.clone();
        all.extend(&given);
        all.sort();
        assert_eq!(all, [A, B, Gamma], "{s:?}");
        assert!(
            r.non_acute
                .iter()
                .all(|&p| r.parameters.contains(&p.into())),
            "{s:?}"
        );
    }
}

proptest! {
    #[test]
    fn a_cell_that_meets_the_restrictions_is_kept_by_the_holohedry(
        a in 0.5_f64..20.0,
        b in 0.5_f64..20.0,
        gamma in 90.0_f64..150.0,
    ) {
        for s in SYSTEMS {
            let r = holohedry(s).default_setting().cell_restrictions();
            prop_assert!(kept(s, &cell(&r, a, b, gamma)), "{s:?}");
        }
    }

    #[test]
    fn a_cell_that_breaks_a_restriction_is_not_kept_by_the_holohedry(
        a in 0.5_f64..20.0,
        ratio in 1.05_f64..2.0,
        shift in 2.0_f64..20.0,
    ) {
        for s in SYSTEMS {
            let r = holohedry(s).default_setting().cell_restrictions();
            let base = cell(&r, a, a * ratio, 100.0);
            if !r.equal.is_empty() {
                let broken = PlaneCellParameters { b: a * ratio, ..base };
                prop_assert!(!kept(s, &broken), "{s:?}: a ≠ b");
            }
            for &(_, angle) in &r.fixed_angles {
                let broken = PlaneCellParameters { gamma: angle + shift, ..base };
                prop_assert!(!kept(s, &broken), "{s:?}: γ = {}", angle + shift);
            }
        }
    }
}

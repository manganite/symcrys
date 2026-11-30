//! Site symmetry and orbits of lattice directions and faces give what symcrys gives: every pin of
//! `siteSymmetry` and `orbit` with `{ uvw }` or `{ hkl }` of both point-group entry points, for the
//! setting chosen by index. The Cartesian direction of a site symmetry and the pins with
//! `{ cartesian }` need a lattice basis and are compared with the Cartesian operations.

mod common;

use common::keys::{class, find_group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::analysis::{Direction, OrbitEntry, SiteSymmetry};
use symcrys_next::lattice::{Hkl, Uvw};

fn indices(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|i| usize::try_from(i.as_u64().unwrap()).unwrap())
        .collect()
}

fn triple(v: &Value) -> [i64; 3] {
    let a: Vec<i64> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_i64().unwrap())
        .collect();
    [a[0], a[1], a[2]]
}

fn check_site(site: &SiteSymmetry, pinned: &Value, what: &str) {
    assert_eq!(site.operations, indices(&pinned["operations"]), "{what}");
    assert_eq!(
        site.multiplicity,
        usize::try_from(pinned["multiplicity"].as_u64().unwrap()).unwrap(),
        "{what}"
    );
    assert_eq!(site.general, pinned["general"] == true, "{what}");
}

fn check_orbit<D: Direction>(orbit: &[OrbitEntry<D>], pinned: &Value, field: &str, what: &str) {
    let pinned = pinned.as_array().unwrap();
    assert_eq!(orbit.len(), pinned.len(), "{what}");
    for (entry, p) in orbit.iter().zip(pinned) {
        assert_eq!(entry.image.components(), triple(&p[field]), "{what}");
        assert_eq!(entry.operations, indices(&p["operations"]), "{what}");
    }
}

#[test]
fn every_pinned_site_symmetry_and_orbit_of_a_direction_or_face_is_that_of_symcrys() {
    let mut counts = std::collections::BTreeMap::<(String, String, String), usize>::new();
    for pin in api_pins() {
        if !matches!(pin.name.as_str(), "siteSymmetry" | "orbit") {
            continue;
        }
        let magnetic = match pin.entry.as_str() {
            "symcrys" => false,
            "symcrys/magnetic" => true,
            _ => continue,
        };
        let args = pin.args.as_ref().unwrap();
        let input = args[1].as_object().unwrap();
        let Some((field, value)) = input.iter().next() else {
            continue;
        };
        if field == "cartesian" {
            continue;
        }
        let index = usize::try_from(args[2]["setting"].as_u64().unwrap()).unwrap();
        let key = args[0].as_str().unwrap();
        let what = format!("{} {} {key} {field} {value} {index}", pin.entry, pin.name);
        let Outcome::Value(pinned) = &pin.outcome else {
            panic!("{what}: an error")
        };
        let d = triple(value);
        macro_rules! compare {
            ($setting:expr) => {
                match (pin.name.as_str(), field.as_str()) {
                    ("siteSymmetry", "uvw") => {
                        check_site(&$setting.site_symmetry(Uvw(d)).unwrap(), pinned, &what)
                    }
                    ("siteSymmetry", "hkl") => {
                        check_site(&$setting.site_symmetry(Hkl(d)).unwrap(), pinned, &what)
                    }
                    ("orbit", "uvw") => {
                        check_orbit(&$setting.orbit(Uvw(d)).unwrap(), pinned, "uvw", &what)
                    }
                    ("orbit", "hkl") => {
                        check_orbit(&$setting.orbit(Hkl(d)).unwrap(), pinned, "hkl", &what)
                    }
                    _ => panic!("{what}"),
                }
            };
        }
        if magnetic {
            compare!(find_group(key).unwrap().setting(index).unwrap());
        } else {
            compare!(class(key).unwrap().setting(index).unwrap());
        }
        *counts
            .entry((pin.entry.clone(), pin.name.clone(), field.clone()))
            .or_default() += 1;
    }
    let n =
        |e: &str, name: &str, f: &str| counts[&(e.to_string(), name.to_string(), f.to_string())];
    assert_eq!(
        [
            n("symcrys", "siteSymmetry", "uvw"),
            n("symcrys", "siteSymmetry", "hkl")
        ],
        [50, 50]
    );
    assert_eq!(
        [n("symcrys", "orbit", "uvw"), n("symcrys", "orbit", "hkl")],
        [50, 50]
    );
    assert_eq!(
        [
            n("symcrys/magnetic", "siteSymmetry", "uvw"),
            n("symcrys/magnetic", "siteSymmetry", "hkl")
        ],
        [206, 206]
    );
    assert_eq!(
        [
            n("symcrys/magnetic", "orbit", "uvw"),
            n("symcrys/magnetic", "orbit", "hkl")
        ],
        [206, 206]
    );
}

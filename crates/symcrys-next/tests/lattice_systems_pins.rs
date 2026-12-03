//! The crystal families, holohedries, lattice systems and lattice bases give what symcrys gives:
//! the pins of `crystalFamily`, `holohedry`, `latticeSystems` and `latticeBasis` of the entry
//! points `symcrys` and `symcrys/magnetic` of `api.pins.json`.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::Matrix;
use symcrys_next::magnetic::MagneticPointGroup;
use symcrys_next::{CrystalFamily, CrystalSystem, LatticeAxes, LatticeSystem, Setting};

fn system(name: &str) -> CrystalSystem {
    match name {
        "triclinic" => CrystalSystem::Triclinic,
        "monoclinic" => CrystalSystem::Monoclinic,
        "orthorhombic" => CrystalSystem::Orthorhombic,
        "tetragonal" => CrystalSystem::Tetragonal,
        "trigonal" => CrystalSystem::Trigonal,
        "hexagonal" => CrystalSystem::Hexagonal,
        "cubic" => CrystalSystem::Cubic,
        _ => panic!("no crystal system {name}"),
    }
}

fn family_name(f: CrystalFamily) -> &'static str {
    match f {
        CrystalFamily::Triclinic => "triclinic",
        CrystalFamily::Monoclinic => "monoclinic",
        CrystalFamily::Orthorhombic => "orthorhombic",
        CrystalFamily::Tetragonal => "tetragonal",
        CrystalFamily::Hexagonal => "hexagonal",
        CrystalFamily::Cubic => "cubic",
    }
}

fn lattice_system_name(l: LatticeSystem) -> &'static str {
    match l {
        LatticeSystem::Triclinic => "triclinic",
        LatticeSystem::Monoclinic => "monoclinic",
        LatticeSystem::Orthorhombic => "orthorhombic",
        LatticeSystem::Tetragonal => "tetragonal",
        LatticeSystem::Hexagonal => "hexagonal",
        LatticeSystem::Rhombohedral => "rhombohedral",
        LatticeSystem::Cubic => "cubic",
    }
}

fn lattice_system(name: &str) -> LatticeSystem {
    LatticeSystem::ALL
        .into_iter()
        .find(|&l| lattice_system_name(l) == name)
        .unwrap_or_else(|| panic!("no lattice system {name}"))
}

/// The setting of a magnetic point group an option object selects: `{setting: n}` or
/// `{axes: …}`.
fn setting(g: MagneticPointGroup, options: &Value) -> Setting<MagneticPointGroup> {
    if let Some(n) = options.get("setting").and_then(Value::as_u64) {
        return g.setting(usize::try_from(n).unwrap()).unwrap();
    }
    let axes = match options["axes"].as_str() {
        Some("hexagonal") => LatticeAxes::Hexagonal,
        Some("rhombohedral") => LatticeAxes::Rhombohedral,
        other => panic!("no setting {other:?}"),
    };
    g.setting_with_axes(axes).unwrap()
}

/// Whether a matrix agrees with a pinned one, rounded to 12 decimals.
fn close(m: &Matrix<f64, 3>, pinned: &Value) -> bool {
    let rows = pinned.as_array().unwrap();
    assert!(
        rows.len() == 3 && rows.iter().all(|r| r.as_array().unwrap().len() == 3),
        "a pinned basis is 3 rows of 3: {pinned}"
    );
    m.rows().iter().zip(rows).all(|(row, p)| {
        row.iter()
            .zip(p.as_array().unwrap())
            .all(|(x, y)| (x - y.as_f64().unwrap()).abs() <= 5e-13)
    })
}

#[test]
fn every_pinned_family_holohedry_lattice_system_and_basis_is_given() {
    let mut compared = [0; 4];
    for pin in api_pins() {
        if pin.entry == "symcrys/plane" {
            continue;
        }
        let Outcome::Value(value) = &pin.outcome else {
            continue;
        };
        let args = pin.args.clone().unwrap_or_default();
        let key = || args[0].as_str().unwrap();
        // A key of the entry point `symcrys` is a crystal class, white in the magnetic surface.
        let magnetic = || {
            if pin.entry == "symcrys" {
                MagneticPointGroup::White(class(key()).unwrap())
            } else {
                group(key())
            }
        };
        match pin.name.as_str() {
            "crystalFamily" => {
                assert_eq!(family_name(system(key()).family()), value, "{pin:?}");
                compared[0] += 1;
            }
            "holohedry" => {
                let h = lattice_system(key()).holohedry();
                assert_eq!(common::keys::class_symbol(h), value, "{pin:?}");
                compared[1] += 1;
            }
            "latticeSystems" => {
                let names: Vec<&str> = magnetic()
                    .lattice_systems()
                    .iter()
                    .map(|&l| lattice_system_name(l))
                    .collect();
                assert_eq!(serde_json::json!(names), *value, "{pin:?}");
                if pin.entry == "symcrys" {
                    let c = class(key()).unwrap();
                    assert_eq!(c.lattice_systems(), magnetic().lattice_systems());
                }
                compared[2] += 1;
            }
            "latticeBasis" => {
                let s = setting(magnetic(), &args[1]);
                assert!(close(&s.lattice_basis(), value), "{pin:?}");
                if pin.entry == "symcrys" {
                    let c = class(key()).unwrap();
                    let cs = c.setting(s.index()).unwrap();
                    assert_eq!(cs.lattice_basis(), s.lattice_basis());
                }
                compared[3] += 1;
            }
            _ => {}
        }
    }
    assert_eq!(compared, [2, 2, 32 + 122, 63 + 249]);
}

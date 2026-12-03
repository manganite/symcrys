//! The crystal families, holohedries, lattice systems and lattice bases give what symcrys gives:
//! the pins of `crystalFamily`, `holohedry`, `latticeSystems` and `latticeBasis` of the entry
//! points `symcrys` and `symcrys/magnetic` of `api.pins.json`.

mod common;

use common::keys::{class, group};
use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::catalogue::{
    CrystalFamily, CrystalSystem, LatticeAxes, LatticeSystem, MagneticPointGroup, Setting,
};
use symcrys_next::math::Matrix;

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
    m.rows()
        .iter()
        .zip(pinned.as_array().unwrap())
        .all(|(row, p)| {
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

#[test]
#[allow(clippy::needless_range_loop)] // rows and columns of matrices
fn the_rhombohedral_basis_is_the_obverse_one_in_the_hexagonal_cell_and_carries_the_operations() {
    use symcrys_next::catalogue::{CatalogueKey, CrystalClass};
    for &c in CrystalClass::ALL {
        for s in c.settings() {
            let b = s.lattice_basis();
            // R = B·W·B⁻¹ for every operation: B·W = R·B.
            for (op, cart) in s.operations().iter().zip(s.cartesian_operations()) {
                let w = op.linear_part().rows();
                let r = cart.matrix().rows();
                for i in 0..3 {
                    for j in 0..3 {
                        let bw: f64 = (0..3)
                            .map(|k| b.rows()[i][k] * f64::from(i32::try_from(w[k][j]).unwrap()))
                            .sum();
                        let rb: f64 = (0..3).map(|k| r[i][k] * b.rows()[k][j]).sum();
                        assert!((bw - rb).abs() < 1e-14, "{c:?} {}", s.index());
                    }
                }
            }
        }
        if let Ok(rhombohedral) = c.setting_with_axes(LatticeAxes::Rhombohedral) {
            // a_R = (2a + b + c)/3, b_R = (−a + b + c)/3, c_R = (−a − 2b + c)/3 with the hexagonal
            // a = (1, 0, 0), b = (−1/2, √3/2, 0), c = (0, 0, 1).
            let h = 3.0_f64.sqrt() / 2.0;
            let (a, b, cc) = ([1.0, 0.0, 0.0], [-0.5, h, 0.0], [0.0, 0.0, 1.0]);
            let combine = |p: f64, q: f64, r: f64| -> [f64; 3] {
                std::array::from_fn(|i| (p * a[i] + q * b[i] + r * cc[i]) / 3.0)
            };
            let expected = [
                combine(2.0, 1.0, 1.0),
                combine(-1.0, 1.0, 1.0),
                combine(-1.0, -2.0, 1.0),
            ];
            let basis = rhombohedral.lattice_basis();
            for (j, column) in expected.iter().enumerate() {
                for i in 0..3 {
                    assert!((basis.rows()[i][j] - column[i]).abs() < 1e-15, "{c:?}");
                }
            }
        }
    }
}

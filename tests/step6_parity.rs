//! Step 6 integration tests: full `api.pins.json` magnetic re-export parity,
//! `space_groups_itc_baseline.pins.json` baseline checks, and 3D `#311`/`#313`/`#315` upstream fixes.

#![allow(clippy::cast_possible_truncation, clippy::too_many_lines)]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use serde_json::{Value, json};
use symcrys::linalg::{norm, normalize};
use symcrys::magnetic::{
    self, EPSILON, angle_between_directions, angle_between_planes, cell_transformation,
    crystal_family, direction_from_four_indices, direction_to_four_indices, face_normal,
    is_valid_cell, is_valid_cell_with, lattice_from_parameters, lattice_parameters, metric_tensor,
    plane_from_four_indices, plane_to_four_indices, reciprocal_basis, reduce_indices,
    residual_operations_of_with, zone_axis,
};
use symcrys::plane::{
    PlaneGroupKey, PlaneKey, SettingOptions, SiteInput, SiteOptions, SymbolForm, SymbolOptions,
    asymmetric_unit, crystal_forms, describe_operations_of, describe_operations_with,
    generators_with, operations, operations_with, orbit_with, plane_group, point_group, settings,
    site_symmetry_with, symbol_with, symmetry_elements_with, wyckoff_position_with,
    wyckoff_positions,
};
use symcrys::{
    BravaisLattice, CartesianOperation, Cell, CellSetting, CrystalFamily, ErrorKind,
    LatticeParameters, Mat3, ToleranceOptions, Vec3,
};

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn load_pins(rel: &str) -> Vec<Value> {
    let raw = fs::read_to_string(repo_path(rel)).unwrap();
    let v: Value = serde_json::from_str(&raw).unwrap();
    v["pins"].as_array().unwrap().clone()
}

fn json_vec3(v: &Value) -> Vec3 {
    let a = v.as_array().unwrap();
    [
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    ]
}

fn json_int_vec3(v: &Value) -> [i64; 3] {
    let a = v.as_array().unwrap();
    [
        a[0].as_i64().unwrap(),
        a[1].as_i64().unwrap(),
        a[2].as_i64().unwrap(),
    ]
}

fn json_mat3(v: &Value) -> Mat3 {
    let rows = v.as_array().unwrap();
    [
        json_vec3(&rows[0]),
        json_vec3(&rows[1]),
        json_vec3(&rows[2]),
    ]
}

fn parse_cell(v: &Value) -> Cell {
    let obj = v.as_object().unwrap();
    let mut c = Cell::new();
    if let Some(ax) = obj.get("axes").and_then(Value::as_str) {
        c = c.with_axes(ax.parse().unwrap());
    }
    if let Some(ua) = obj.get("uniqueAxis").and_then(Value::as_str) {
        c = c.with_unique_axis(ua.parse().unwrap());
    }
    if let Some(cc) = obj.get("cellChoice").and_then(Value::as_u64) {
        c = c.with_cell_choice(u8::try_from(cc).unwrap());
    }
    if let Some(st) = obj.get("setting").and_then(Value::as_str) {
        c = c.with_setting(st.parse::<CellSetting>().unwrap());
    }
    if let Some(cen) = obj.get("centring").and_then(Value::as_str) {
        c = c.with_centring(cen.parse().unwrap());
    }
    if let Some(idx) = obj.get("cell").and_then(Value::as_u64) {
        c = c.with_cell(u8::try_from(idx).unwrap());
    }
    c
}

fn json_lattice_parameters(p: &Value) -> LatticeParameters {
    LatticeParameters {
        a: p["a"].as_f64().unwrap(),
        b: p["b"].as_f64().unwrap(),
        c: p["c"].as_f64().unwrap(),
        alpha: p["alpha"].as_f64().unwrap(),
        beta: p["beta"].as_f64().unwrap(),
        gamma: p["gamma"].as_f64().unwrap(),
    }
}

fn json_approx_eq(a: &Value, b: &Value, tol: f64) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => {
            (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() <= tol
        }
        (Value::Array(xs), Value::Array(ys)) => {
            xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| json_approx_eq(x, y, tol))
        }
        (Value::Object(ox), Value::Object(oy)) => {
            ox.len() == oy.len()
                && ox
                    .iter()
                    .all(|(k, vx)| oy.get(k).is_some_and(|vy| json_approx_eq(vx, vy, tol)))
        }
        _ => false,
    }
}

fn assert_json_eq(actual: &Value, expected: &Value, ctx: &str) {
    assert!(
        json_approx_eq(actual, expected, 1e-10),
        "mismatch in {ctx}:\n  actual:   {actual}\n  expected: {expected}"
    );
}

/// Removes `null` object members: upstream omits absent optional fields.
#[cfg(feature = "serde")]
fn strip_nulls(v: Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.into_iter()
                .filter(|(_, x)| !x.is_null())
                .map(|(k, x)| (k, strip_nulls(x)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(strip_nulls).collect()),
        other => other,
    }
}

/// Converts the `camelCase` object keys of upstream JSON into the `snake_case` keys serde emits.
#[cfg(feature = "serde")]
fn snake_keys(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| {
                    let mut key = String::new();
                    for ch in k.chars() {
                        if ch.is_ascii_uppercase() {
                            key.push('_');
                            key.push(ch.to_ascii_lowercase());
                        } else {
                            key.push(ch);
                        }
                    }
                    (key, snake_keys(x))
                })
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(snake_keys).collect()),
        other => other.clone(),
    }
}

/// Compares the full serialized content of `$actual` with the pinned `$expected` (needs the
/// `serde` feature; without it only the list length is checked).
macro_rules! assert_content {
    ($actual:expr, $expected:expr, $ctx:expr) => {{
        #[cfg(feature = "serde")]
        assert_json_eq(
            &strip_nulls(serde_json::to_value(&$actual).unwrap()),
            &snake_keys($expected),
            $ctx,
        );
        #[cfg(not(feature = "serde"))]
        assert_eq!(
            $actual.len(),
            $expected.as_array().unwrap().len(),
            "{}",
            $ctx
        );
    }};
}

#[test]
fn api_pins_for_step6_remaining_top_and_magnetic_reexports() {
    let pins = load_pins("tests/pins/api.pins.json");
    let unique: BTreeSet<(String, String)> = pins
        .iter()
        .map(|p| {
            (
                p["entry"].as_str().unwrap().to_string(),
                p["name"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(pins.len(), 9006);
    assert_eq!(unique.len(), 152);

    let mut checked_extra = 0_usize;
    for pin in &pins {
        let entry = pin["entry"].as_str().unwrap();
        let name = pin["name"].as_str().unwrap();
        let args = pin.get("args").and_then(Value::as_array);
        let val = &pin["value"];

        if (entry == "symcrys" || entry == "symcrys/magnetic") && name == "EPSILON" {
            assert_json_eq(&json!(EPSILON), val, "EPSILON");
            assert_json_eq(&json!(symcrys::EPSILON), val, "symcrys::EPSILON");
            assert_json_eq(&json!(magnetic::EPSILON), val, "magnetic::EPSILON");
            checked_extra += 1;
            continue;
        }
        if entry != "symcrys/magnetic" {
            continue;
        }
        match name {
            "crystalFamily" => {
                let s = match args.unwrap()[0].as_str().unwrap() {
                    "triclinic" => symcrys::CrystalSystem::Triclinic,
                    "monoclinic" => symcrys::CrystalSystem::Monoclinic,
                    "orthorhombic" => symcrys::CrystalSystem::Orthorhombic,
                    "tetragonal" => symcrys::CrystalSystem::Tetragonal,
                    "trigonal" => symcrys::CrystalSystem::Trigonal,
                    "hexagonal" => symcrys::CrystalSystem::Hexagonal,
                    "cubic" => symcrys::CrystalSystem::Cubic,
                    other => panic!("unexpected crystal system {other}"),
                };
                assert_eq!(crystal_family(s).as_str(), val.as_str().unwrap());
                checked_extra += 1;
            }
            "cellTransformation" => {
                let a = args.unwrap();
                let lat: BravaisLattice = a[0].as_str().unwrap().parse().unwrap();
                let res = cell_transformation(lat, parse_cell(&a[1]), parse_cell(&a[2])).unwrap();
                assert_json_eq(&json!(res.linear_part), &val["linearPart"], name);
                checked_extra += 1;
            }
            "latticeFromParameters" => {
                let p = &args.unwrap()[0];
                let lp = json_lattice_parameters(p);
                assert_json_eq(&json!(lattice_from_parameters(lp).unwrap()), val, name);
                checked_extra += 1;
            }
            "latticeParameters" => {
                let lp = lattice_parameters(json_mat3(&args.unwrap()[0])).unwrap();
                assert_json_eq(
                    &json!({
                        "a": lp.a, "b": lp.b, "c": lp.c,
                        "alpha": lp.alpha, "beta": lp.beta, "gamma": lp.gamma
                    }),
                    val,
                    name,
                );
                checked_extra += 1;
            }
            "metricTensor" => {
                let res = metric_tensor(json_mat3(&args.unwrap()[0]));
                if pin.get("error").is_some() {
                    assert!(res.is_err());
                } else {
                    assert_json_eq(&json!(res.unwrap()), val, name);
                }
                checked_extra += 1;
            }
            "reciprocalBasis" => {
                assert_json_eq(
                    &json!(reciprocal_basis(json_mat3(&args.unwrap()[0])).unwrap()),
                    val,
                    name,
                );
                checked_extra += 1;
            }
            "isValidCell" => {
                let a = args.unwrap();
                let p = &a[0];
                let lp = symcrys::CellAngles::new(
                    p["alpha"].as_f64().unwrap(),
                    p["beta"].as_f64().unwrap(),
                    p["gamma"].as_f64().unwrap(),
                );
                let ok = if let Some(opts) = a.get(1) {
                    is_valid_cell_with(
                        lp,
                        symcrys::IsValidCellOptions::new()
                            .with_min_volume_ratio(opts["minVolumeRatio"].as_f64().unwrap()),
                    )
                    .unwrap()
                } else {
                    is_valid_cell(lp).unwrap()
                };
                assert_eq!(ok, val.as_bool().unwrap());
                checked_extra += 1;
            }
            "angleBetweenDirections" => {
                let a = args.unwrap();
                let ang =
                    angle_between_directions(json_mat3(&a[0]), json_vec3(&a[1]), json_vec3(&a[2]))
                        .unwrap();
                assert_json_eq(&json!(ang), val, name);
                checked_extra += 1;
            }
            "angleBetweenPlanes" => {
                let a = args.unwrap();
                let ang =
                    angle_between_planes(json_mat3(&a[0]), json_vec3(&a[1]), json_vec3(&a[2]))
                        .unwrap();
                assert_json_eq(&json!(ang), val, name);
                checked_extra += 1;
            }
            "faceNormal" => {
                let a = args.unwrap();
                assert_json_eq(
                    &json!(face_normal(json_mat3(&a[0]), json_vec3(&a[1])).unwrap()),
                    val,
                    name,
                );
                checked_extra += 1;
            }
            "reduceIndices" => {
                assert_json_eq(
                    &json!(reduce_indices(&json_int_vec3(&args.unwrap()[0])).unwrap()),
                    val,
                    name,
                );
                checked_extra += 1;
            }
            "zoneAxis" => {
                let a = args.unwrap();
                assert_json_eq(
                    &json!(zone_axis(json_int_vec3(&a[0]), json_int_vec3(&a[1])).unwrap()),
                    val,
                    name,
                );
                checked_extra += 1;
            }
            "planeToFourIndices" => {
                let f = plane_to_four_indices(json_int_vec3(&args.unwrap()[0])).unwrap();
                assert_json_eq(&json!(f), val, name);
                checked_extra += 1;
            }
            "planeFromFourIndices" => {
                let a = args.unwrap()[0].as_array().unwrap();
                let f = [
                    a[0].as_i64().unwrap(),
                    a[1].as_i64().unwrap(),
                    a[2].as_i64().unwrap(),
                    a[3].as_i64().unwrap(),
                ];
                assert_json_eq(&json!(plane_from_four_indices(f).unwrap()), val, name);
                checked_extra += 1;
            }
            "directionToFourIndices" => {
                let f = direction_to_four_indices(json_int_vec3(&args.unwrap()[0])).unwrap();
                assert_json_eq(&json!(f), val, name);
                checked_extra += 1;
            }
            "directionFromFourIndices" => {
                let a = args.unwrap()[0].as_array().unwrap();
                let f = [
                    a[0].as_i64().unwrap(),
                    a[1].as_i64().unwrap(),
                    a[2].as_i64().unwrap(),
                    a[3].as_i64().unwrap(),
                ];
                assert_json_eq(&json!(direction_from_four_indices(f).unwrap()), val, name);
                checked_extra += 1;
            }
            _ => {}
        }
    }

    assert_eq!(checked_extra, 21);
}

#[allow(clippy::too_many_lines)]
#[test]
fn space_groups_itc_baseline_all_1169_pins() {
    let pins = load_pins("tests/pins/space_groups_itc_baseline.pins.json");
    assert_eq!(pins.len(), 1169);

    for pin in &pins {
        let id = pin["id"].as_str().unwrap();
        let val = &pin["value"];
        let (lhs, rhs) = id.split_once(": ").unwrap();

        if let Some((pg_str, set_str)) = lhs.split_once(" | ") {
            let pg = symcrys::plane::PlanePointGroupKey::from_str(pg_str).unwrap();
            let found = symcrys::plane::find_point_group(set_str).unwrap();
            let s = found.setting.unwrap();
            let s_opts = SettingOptions::default().with_index(s);
            match rhs {
                "symbol" => assert_eq!(
                    symbol_with(pg, &SymbolOptions::default().with_setting(s),).unwrap(),
                    val.as_str().unwrap()
                ),
                "operations" => {
                    let actual: Vec<Value> = operations_with(pg, &s_opts)
                        .unwrap()
                        .into_iter()
                        .map(|o| json!({ "matrix": o.matrix, "translation": o.translation }))
                        .collect();
                    assert_json_eq(&Value::Array(actual), val, id);
                }
                "generators" => {
                    let actual: Vec<Value> = generators_with(pg, &s_opts)
                        .unwrap()
                        .into_iter()
                        .map(|o| json!({ "matrix": o.matrix, "translation": o.translation }))
                        .collect();
                    assert_json_eq(&Value::Array(actual), val, id);
                }
                "describeOperations" => {
                    let descs = describe_operations_with(pg, &s_opts).unwrap();
                    assert_content!(descs, val, id);
                }
                other => panic!("unexpected point setting action {other}"),
            }
            continue;
        }

        if let Ok(pg) = symcrys::plane::PlanePointGroupKey::from_str(lhs) {
            match rhs {
                "pointGroup" => {
                    let info = point_group(pg);
                    assert_eq!(info.key.as_str(), val["key"].as_str().unwrap());
                    assert_eq!(info.order, val["order"].as_u64().unwrap() as usize);
                    assert_eq!(info.laue_class.as_str(), val["laueClass"].as_str().unwrap());
                }
                "settings" => {
                    let actual: Vec<Value> = settings(pg)
                        .into_iter()
                        .map(|s| json!({ "index": s.index, "symbol": s.symbol, "isDefault": s.is_default }))
                        .collect();
                    assert_json_eq(&Value::Array(actual), val, id);
                }
                other => panic!("unexpected point action {other}"),
            }
            continue;
        }

        let key = PlaneGroupKey::from_str(lhs).unwrap();
        if rhs == "planeGroup" {
            let g = plane_group(key);
            assert_eq!(g.key.as_str(), val["key"].as_str().unwrap());
            assert_eq!(g.number, val["number"].as_u64().unwrap() as usize);
            assert_eq!(
                g.patterson_symmetry.as_str(),
                val["pattersonSymmetry"].as_str().unwrap()
            );
            assert_eq!(
                g.origin_site_symmetry,
                val["originSiteSymmetry"].as_str().unwrap()
            );
        } else if rhs == "symbol full" {
            let s =
                symbol_with(key, &SymbolOptions::default().with_form(SymbolForm::Full)).unwrap();
            assert_eq!(s, val.as_str().unwrap());
        } else if rhs == "operations" {
            let actual: Vec<Value> = operations(key)
                .into_iter()
                .map(|o| json!({ "matrix": o.matrix, "translation": o.translation }))
                .collect();
            assert_json_eq(&Value::Array(actual), val, id);
        } else if rhs == "generators" {
            let actual: Vec<Value> = generators_with(key, &SettingOptions::default())
                .unwrap()
                .into_iter()
                .map(|o| json!({ "matrix": o.matrix, "translation": o.translation }))
                .collect();
            assert_json_eq(&Value::Array(actual), val, id);
        } else if rhs == "describeOperations" {
            let descs = symcrys::plane::describe_operations(key);
            assert_content!(descs, val, id);
        } else if rhs == "describeOperationsOf(operations)" {
            let ops = operations(key);
            let descs = describe_operations_of(&ops).unwrap();
            assert_content!(descs, val, id);
        } else if rhs == "wyckoffPositions" {
            let w = wyckoff_positions(key);
            assert_content!(w, val, id);
        } else if rhs == "asymmetricUnit" {
            let au = asymmetric_unit(key);
            assert_json_eq(
                &json!({
                    "inequalities": au.inequalities,
                    "vertices": au.vertices,
                    "edges": au.edges,
                }),
                val,
                id,
            );
        } else if rhs == "symmetryElements" {
            let se = symmetry_elements_with(
                key,
                symcrys::plane::SymmetryElementsOptions::new().with_box([[0.0, 0.0], [1.0, 1.0]]),
            )
            .unwrap();
            assert_content!(se.rotation_points, &val["rotationPoints"], id);
            assert_content!(se.lines, &val["lines"], id);
        } else if let Some(rest) = rhs.strip_prefix("siteSymmetry ") {
            let (pt_str, tol) = parse_point_and_tol(rest);
            let opts = tol.map_or_else(SiteOptions::new, |t| SiteOptions::new().with_tolerance(t));
            let s = site_symmetry_with(key, SiteInput::Point { point: pt_str }, &opts).unwrap();
            let sp = s.as_point().unwrap();
            assert_json_eq(&json!(sp.operations), &val["operations"], id);
            assert_json_eq(&json!(sp.point), &val["point"], id);
            assert_eq!(
                sp.multiplicity,
                val["multiplicity"].as_u64().unwrap() as usize
            );
        } else if let Some(rest) = rhs.strip_prefix("wyckoffPosition ") {
            let (pt_str, tol) = parse_point_and_tol(rest);
            let opts = tol.map_or_else(SiteOptions::new, |t| SiteOptions::new().with_tolerance(t));
            let w = wyckoff_position_with(key, SiteInput::Point { point: pt_str }, &opts).unwrap();
            assert_eq!(w.letter, val["letter"].as_str().unwrap(), "{id}");
            #[cfg(feature = "serde")]
            assert_json_eq(
                &strip_nulls(serde_json::to_value(&w).unwrap()),
                &snake_keys(val),
                id,
            );
        } else if let Some(rest) = rhs.strip_prefix("orbit ") {
            let (pt_str, tol) = parse_point_and_tol(rest);
            let opts = tol.map_or_else(SiteOptions::new, |t| SiteOptions::new().with_tolerance(t));
            let o = orbit_with(key, SiteInput::Point { point: pt_str }, &opts).unwrap();
            assert_content!(o, val, id);
        } else {
            panic!("unhandled baseline id: {id}");
        }
    }

    // Smoke check crystal_forms + PlaneKey + CrystalFamily re-exports cleanly.
    assert_ne!(crystal_forms(symcrys::plane::PointGroupKey::Pg1).len(), 0);
    assert_eq!(
        crystal_family(symcrys::CrystalSystem::Cubic),
        CrystalFamily::Cubic
    );
    let _ = PlaneKey::PlaneGroup(PlaneGroupKey::P1);
}

fn parse_point_and_tol(rest: &str) -> ([f64; 2], Option<f64>) {
    let (coords, tol) = match rest.split_once(" tolerance ") {
        Some((c, t)) => (c, Some(t.trim().parse::<f64>().unwrap())),
        None => (rest, None),
    };
    let inner = coords.trim().trim_start_matches('(').trim_end_matches(')');
    let (x, y) = inner.split_once(',').unwrap();
    ([x.parse().unwrap(), y.parse().unwrap()], tol)
}

#[test]
fn upstream_3d_fixes_311_313_315_parity() {
    // #315: non-crystallographic cyclic & dihedral groups up to 200 elements in site_symmetry_of & orbit_of
    let make_cn = |n: usize| -> Vec<CartesianOperation> {
        (0..n)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let angle = 2.0 * std::f64::consts::PI * (k as f64) / (n as f64);
                let (s, c) = angle.sin_cos();
                CartesianOperation::new([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])
            })
            .collect()
    };

    for n in [7_usize, 8, 12] {
        let cn = make_cn(n);
        let z_site = symcrys::site_symmetry_of(&cn, [0.0, 0.0, 1.0]).unwrap();
        assert_eq!(z_site.multiplicity, 1);
        assert_eq!(z_site.operations.len(), n);
        let eq_orb = symcrys::orbit_of(&cn, [1.0, 0.0, 0.0]).unwrap();
        assert_eq!(eq_orb.len(), n);
    }

    // D8 (16 ops): add C2 along x to C8
    let mut d8 = make_cn(8);
    for op in make_cn(8) {
        let m = op.cartesian;
        d8.push(CartesianOperation::new([
            [m[0][0], -m[0][1], -m[0][2]],
            [m[1][0], -m[1][1], -m[1][2]],
            [m[2][0], -m[2][1], -m[2][2]],
        ]));
    }
    let d8_z = symcrys::site_symmetry_of(&d8, [0.0, 0.0, 1.0]).unwrap();
    assert_eq!(d8_z.multiplicity, 2);
    assert_eq!(d8_z.operations.len(), 8);

    // > 200 operations refused cleanly (#315)
    let c201 = make_cn(201);
    assert_eq!(
        symcrys::site_symmetry_of(&c201, [0.0, 0.0, 1.0])
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );

    // #313: representable / extreme scaling in linalg, cell, and coordinates
    assert_eq!(norm([1e-320, 0.0, 0.0]), 1e-320);
    let big_dir = normalize([1.7e308, 1.7e308, 1.7e308]);
    let inv_s3 = 1.0 / 3.0_f64.sqrt();
    assert!((big_dir[0] - inv_s3).abs() < 1e-12);

    let sub_basis: Mat3 = [[1e-320, 0.0, 0.0], [0.0, 1e-320, 0.0], [0.0, 0.0, 1e-320]];
    let n_101 = face_normal(sub_basis, [1.0, 0.0, 1.0]).unwrap();
    let inv_s2 = std::f64::consts::FRAC_1_SQRT_2;
    assert!((n_101[0] - inv_s2).abs() < 1e-12 && (n_101[2] - inv_s2).abs() < 1e-12);

    for s in [1e200_f64, 1e-200, 1e-320] {
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let a = angle_between_directions(id, [s, 0.0, 0.0], [s, 2.0 * s, 0.0]).unwrap();
        assert!((a - 2.0_f64.atan().to_degrees()).abs() < 1e-10, "s={s}");
    }

    let tiny: Mat3 = [[1e-200, 0.0, 0.0], [0.0, 1e-200, 0.0], [0.0, 0.0, 1e-200]];
    let rec_tiny = reciprocal_basis(tiny).unwrap();
    assert!((rec_tiny[0][0] - 1e200).abs() / 1e200 < 1e-12);
    assert_eq!(
        metric_tensor([[1e200, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1e-200]])
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );
    assert_eq!(
        reciprocal_basis([[1e-310, 0.0, 0.0], [0.0, 1e-310, 0.0], [0.0, 0.0, 1e-310]])
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );

    // #311: scale-independent and exact 3D metric preservation
    let huge_cubic: Mat3 = [[1e200, 0.0, 0.0], [0.0, 1e200, 0.0], [0.0, 0.0, 1e200]];
    let mmm = symcrys::operations(symcrys::PointGroupKey::PgMmm);
    assert_eq!(
        residual_operations_of_with(&mmm, huge_cubic, ToleranceOptions::new())
            .unwrap()
            .operations
            .len(),
        8
    );
}

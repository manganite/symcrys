//! Integration tests verifying Step 3 modules against ITC Vol. A reference tables
//! (Table 3.2.1.3 crystal forms, Table 3.2.3.2 Wyckoff positions, face forms, general faces)
//! and all Step-3 regression pins in `tests/pins/api.pins.json`.

#![allow(clippy::too_many_lines)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use serde_json::Value;
use symcrys::magnetic::{self, MagneticPointGroupKey};
use symcrys::{
    AxesOptions, CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CartesianOperation,
    CrystalFormTypeKey, DirectionInput, DirectionSettingOptions, IntVec3, LatticeAxes, Mat3,
    OperationKind, OrbitEntry, OrbitInput, PointGroupKey, SettingOptions, ToleranceOptions,
    UniqueAxis, Vec3, crystal_form_type, crystal_forms_with, describe_operations_of,
    describe_operations_of_with, find_point_group_with, miller_indices, orbit_of, orbit_with,
    plane_from_four_indices, point_group_of, site_symmetry_of, site_symmetry_with,
    wyckoff_position_with, wyckoff_positions_with,
};

fn read_ref(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("references")
        .join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

fn load_pins() -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("pins")
        .join("api.pins.json");
    let raw = fs::read_to_string(&path).expect("api.pins.json exists");
    let v: Value = serde_json::from_str(&raw).expect("valid JSON");
    v["pins"].as_array().expect("pins array").clone()
}

fn assert_near(actual: f64, expected: f64, tol: f64, ctx: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{ctx}: expected {expected}, got {actual} (diff {})",
        (actual - expected).abs()
    );
}

fn assert_vec3_near(actual: Vec3, expected: Vec3, tol: f64, ctx: &str) {
    for i in 0..3 {
        assert_near(actual[i], expected[i], tol, &format!("{ctx}[{i}]"));
    }
}

fn json_vec3(v: &Value) -> Vec3 {
    let a = v.as_array().expect("vec3 array");
    [
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    ]
}

fn json_int_vec3(v: &Value) -> IntVec3 {
    let a = v.as_array().expect("int vec3 array");
    [
        a[0].as_i64().unwrap(),
        a[1].as_i64().unwrap(),
        a[2].as_i64().unwrap(),
    ]
}

fn json_mat3(v: &Value) -> Mat3 {
    let a = v.as_array().expect("mat3 array");
    [json_vec3(&a[0]), json_vec3(&a[1]), json_vec3(&a[2])]
}

fn json_usize_vec(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| usize::try_from(x.as_u64().unwrap()).unwrap())
        .collect()
}

fn parse_operation_kind_str(s: &str) -> OperationKind {
    match s {
        "identity" => OperationKind::Identity,
        "inversion" => OperationKind::Inversion,
        "rotation" => OperationKind::Rotation,
        "rotoinversion" => OperationKind::Rotoinversion,
        "reflection" => OperationKind::Reflection,
        other => panic!("unknown operation kind: {other}"),
    }
}

fn parse_unique_axis_str(s: &str) -> UniqueAxis {
    match s {
        "a" => UniqueAxis::A,
        "b" => UniqueAxis::B,
        "c" => UniqueAxis::C,
        other => panic!("unknown unique axis: {other}"),
    }
}

fn parse_axes_str(s: &str) -> LatticeAxes {
    match s {
        "hexagonal" => LatticeAxes::Hexagonal,
        "rhombohedral" => LatticeAxes::Rhombohedral,
        other => panic!("unknown axes: {other}"),
    }
}

fn parse_setting_options(v: Option<&Value>) -> SettingOptions {
    let mut opts = SettingOptions::default();
    let Some(obj) = v.and_then(Value::as_object) else {
        return opts;
    };
    if let Some(s) = obj.get("setting") {
        if let Some(i) = s.as_u64() {
            opts = opts.with_index(usize::try_from(i).unwrap());
        } else if let Some(sym) = s.as_str() {
            opts = opts.with_symbol(sym);
        }
    }
    if let Some(ax) = obj.get("axes").and_then(Value::as_str) {
        opts = opts.with_axes(parse_axes_str(ax));
    }
    if let Some(ua) = obj.get("uniqueAxis").and_then(Value::as_str) {
        opts = opts.with_unique_axis(parse_unique_axis_str(ua));
    }
    opts
}

fn parse_dir_setting_options(v: Option<&Value>) -> DirectionSettingOptions {
    let mut opts = DirectionSettingOptions::default();
    let Some(obj) = v.and_then(Value::as_object) else {
        return opts;
    };
    if let Some(s) = obj.get("setting") {
        if let Some(i) = s.as_u64() {
            opts = opts.with_index(usize::try_from(i).unwrap());
        } else if let Some(sym) = s.as_str() {
            opts = opts.with_symbol(sym);
        }
    }
    if let Some(ax) = obj.get("axes").and_then(Value::as_str) {
        opts = opts.with_axes(parse_axes_str(ax));
    }
    if let Some(ua) = obj.get("uniqueAxis").and_then(Value::as_str) {
        opts = opts.with_unique_axis(parse_unique_axis_str(ua));
    }
    if let Some(tol) = obj.get("tolerance").and_then(Value::as_f64) {
        opts = opts.with_tolerance(tol);
    }
    opts
}

fn parse_direction_input(v: &Value) -> DirectionInput {
    let obj = v.as_object().unwrap();
    if let Some(hkl) = obj.get("hkl") {
        DirectionInput::Hkl(json_int_vec3(hkl))
    } else if let Some(uvw) = obj.get("uvw") {
        DirectionInput::Uvw(json_int_vec3(uvw))
    } else if let Some(cart) = obj.get("cartesian") {
        DirectionInput::Cartesian(json_vec3(cart))
    } else {
        panic!("invalid direction input: {v}")
    }
}

fn parse_orbit_input(v: &Value) -> OrbitInput {
    let obj = v.as_object().unwrap();
    if let Some(hkl) = obj.get("hkl") {
        OrbitInput::Hkl(json_int_vec3(hkl))
    } else if let Some(uvw) = obj.get("uvw") {
        OrbitInput::Uvw(json_int_vec3(uvw))
    } else {
        panic!("invalid orbit input: {v}")
    }
}

fn parse_axes_note(axes: &str) -> AxesOptions {
    let mut opts = AxesOptions::default();
    match axes.trim() {
        "" => {}
        "unique axis b" => opts = opts.with_unique_axis(UniqueAxis::B),
        "unique axis c" => opts = opts.with_unique_axis(UniqueAxis::C),
        "hexagonal axes" => opts = opts.with_axes(LatticeAxes::Hexagonal),
        "rhombohedral axes" => opts = opts.with_axes(LatticeAxes::Rhombohedral),
        other => panic!("unexpected axes note: {other:?}"),
    }
    opts
}

#[test]
fn ita_table_3_2_1_3_all_47_crystal_form_types() {
    let md = read_ref("itc/vol-a-table-3.2.1.3-crystal-forms.md");
    let mut count = 0_usize;
    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let Ok(no) = cols[1].parse::<usize>() else {
            continue;
        };
        if cols.len() < 6 {
            continue;
        }
        let name = cols[2];
        let faces: usize = cols[3].parse().unwrap();
        let eigen = cols[4];

        let key = CRYSTAL_FORM_TYPE_KEYS[no - 1];
        let ft = crystal_form_type(key);
        assert_eq!(ft, CRYSTAL_FORM_TYPES[key.ordinal()]);
        assert_eq!(ft.name, name, "form type #{no}");
        assert_eq!(ft.faces, faces, "form type #{no}");
        assert_eq!(ft.eigensymmetry, eigen, "form type #{no}");
        count += 1;
        if count == 47 {
            break;
        }
    }
    assert_eq!(count, 47);
}

type WyckoffRefRow = (usize, String, String, Vec<String>, String);
type FormRefRow = (String, bool, String, String, Option<String>);

#[test]
fn ita_table_3_2_3_2_wyckoff_positions_all_rows() {
    let md = read_ref("itc/vol-a-table-3.2.3.2-wyckoff-positions.md");
    let mut grouped: BTreeMap<(String, String), Vec<WyckoffRefRow>> = BTreeMap::new();

    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let short = cols[1].to_string();
        let axes = cols[2].to_string();
        let mult: usize = cols[4].parse().unwrap();
        let letter = cols[5].to_string();
        if letter == "o" {
            continue;
        }
        let site = cols[6].to_string();
        let coords: Vec<String> = cols[7].split_whitespace().map(str::to_string).collect();
        let miller = cols[8].to_string();
        grouped
            .entry((short, axes))
            .or_default()
            .push((mult, letter, site, coords, miller));
    }

    assert_eq!(grouped.len(), 45);
    for ((short, axes), expected_rows) in grouped {
        let found = find_point_group_with(&short, parse_axes_note(&axes))
            .unwrap()
            .unwrap();
        let opts = SettingOptions::default().with_index(found.setting);
        let actual = wyckoff_positions_with(found.key, &opts).unwrap();
        assert_eq!(actual.len(), expected_rows.len(), "{short} ({axes})");

        let dir_opts = DirectionSettingOptions::default().with_index(found.setting);
        for (a, (mult, letter, site, coords, miller)) in actual.iter().zip(expected_rows) {
            assert_eq!(a.multiplicity, mult, "{short} {letter}");
            assert_eq!(a.letter, letter, "{short} {letter}");
            assert_eq!(a.site_symmetry, site, "{short} {letter}");
            assert_eq!(a.coordinates, coords, "{short} {letter}");
            assert_eq!(a.miller_indices, miller, "{short} {letter}");

            // Representative face (using smaller |h| < |l| for 3,2,1 is ok too; default values
            // resolve every Wyckoff position).
            let vals = symcrys::MillerValues::new()
                .with_h(if axes == "rhombohedral axes" { 5 } else { 3 })
                .with_k(2)
                .with_l(1);
            let hkl = miller_indices(&a.miller_indices, vals).unwrap();
            let pos =
                wyckoff_position_with(found.key, DirectionInput::Hkl(hkl), &dir_opts).unwrap();
            assert_eq!(pos.letter, letter, "wyckoff_position({short} {letter})");
        }
    }
}

#[test]
fn ita_table_3_2_3_2_crystal_forms_all_rows() {
    let md = read_ref("itc/vol-a-table-3.2.3.2-face-forms.md");
    let mut grouped: BTreeMap<(String, String), Vec<FormRefRow>> = BTreeMap::new();

    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let short = cols[1].to_string();
        let axes = cols[2].to_string();
        let letter = cols[4].to_string();
        let basic = cols[5] == "basic";
        let name = cols[6].to_string();
        let miller = cols[7].to_string();
        let cond = match cols[8] {
            "" => None,
            "abs(h)<abs(l)" => Some("|h|<|l|".to_string()),
            "abs(h)>abs(l)" => Some("|h|>|l|".to_string()),
            other => panic!("unexpected condition: {other:?}"),
        };
        grouped
            .entry((short, axes))
            .or_default()
            .push((letter, basic, name, miller, cond));
    }

    assert_eq!(grouped.len(), 45);
    for ((short, axes), expected_rows) in grouped {
        let found = find_point_group_with(&short, parse_axes_note(&axes))
            .unwrap()
            .unwrap();
        let actual = crystal_forms_with(
            found.key,
            &SettingOptions::default().with_index(found.setting),
        )
        .unwrap();
        assert_eq!(actual.len(), expected_rows.len(), "crystal forms {short}");

        for (a, (letter, basic, name, miller, cond)) in actual.iter().zip(expected_rows) {
            assert_eq!(a.letter, letter, "form {short} {letter}");
            assert_eq!(a.basic, basic, "form {short} {letter}");
            assert_eq!(a.miller_indices, miller, "form {short} {letter}");
            assert_eq!(a.condition, cond, "form {short} {letter}");
            let full_name_lower = crystal_form_type(a.form_type).name.to_lowercase();
            let matches_name = name
                .split(" or ")
                .any(|part| full_name_lower.contains(&part.trim().to_lowercase()));
            assert!(
                matches_name,
                "{short} {letter}: expected {name:?} to match {:?}",
                crystal_form_type(a.form_type).name
            );
        }
    }
}

#[test]
fn ita_table_3_2_3_2_general_faces_orbit() {
    let md = read_ref("itc/vol-a-table-3.2.3.2-general-faces.md");
    let mut count = 0_usize;
    let vals = symcrys::MillerValues::new().with_h(5).with_k(2).with_l(1);

    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let short = cols[1];
        let axes = cols[2];
        let eval_face_component = |s: &str| -> i64 {
            match s {
                "h" => 5,
                "-h" => -5,
                "k" => 2,
                "-k" => -2,
                "i" => -7,
                "-i" => 7,
                "l" => 1,
                "-l" => -1,
                other => panic!("unexpected face component: {other:?}"),
            }
        };
        let expected_faces: Vec<IntVec3> = cols[4]
            .split_whitespace()
            .map(|token| {
                let parts: Vec<&str> = token.split(',').collect();
                if parts.len() == 4 {
                    plane_from_four_indices([
                        eval_face_component(parts[0]),
                        eval_face_component(parts[1]),
                        eval_face_component(parts[2]),
                        eval_face_component(parts[3]),
                    ])
                    .unwrap()
                } else {
                    miller_indices(token, vals).unwrap()
                }
            })
            .collect();

        let found = find_point_group_with(short, parse_axes_note(axes))
            .unwrap()
            .unwrap();
        let orb = orbit_with(
            found.key,
            OrbitInput::Hkl([5, 2, 1]),
            &SettingOptions::default().with_index(found.setting),
        )
        .unwrap();
        let mut actual_set: Vec<IntVec3> = orb.into_iter().map(|e| e.indices()).collect();
        let mut exp_set = expected_faces;
        actual_set.sort_unstable();
        exp_set.sort_unstable();
        assert_eq!(actual_set, exp_set, "general faces for {short} ({axes})");
        count += 1;
    }
    assert_eq!(count, 21);
}

#[test]
fn identification_edge_cases_for_noisy_and_non_crystallographic_groups() {
    // Empty operation slice -> group 1 in site_symmetry_of / orbit_of.
    let s = site_symmetry_of(&[], [1.0, 2.0, 3.0]).unwrap();
    assert_eq!(s.operations.len(), 0);
    assert_eq!(s.multiplicity, 1);
    assert!(s.general);
    assert_eq!(orbit_of(&[], [1.0, 2.0, 3.0]).unwrap().len(), 1);

    // 5-fold rotation -> finite non-crystallographic group (order 5): point_group_of returns None,
    // describe_operations_of returns InvalidGeometry.
    let angle = 2.0 * std::f64::consts::PI / 5.0;
    let rot5 = CartesianOperation::new([
        [angle.cos(), -angle.sin(), 0.0],
        [angle.sin(), angle.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ]);
    assert_eq!(point_group_of(&[rot5]).unwrap(), None);
    assert!(describe_operations_of(&[rot5]).is_err());

    // Slightly perturbed 4-fold rotation (within tolerance 1e-4) closes and identifies as `4`.
    let s = 1e-6_f64;
    let c = (1.0 - s * s).sqrt();
    let noisy_rot4 = CartesianOperation::new([[0.0, -1.0, s], [1.0, 0.0, 0.0], [0.0, 0.0, c]]);
    let descs =
        describe_operations_of_with(&[noisy_rot4], ToleranceOptions::new().with_tolerance(1e-4))
            .unwrap();
    assert_eq!(descs.len(), 1);
    assert_eq!(descs[0].kind, OperationKind::Rotation);
    assert_eq!(descs[0].n, 4);
}

#[test]
fn api_pins_for_step3_crystallographic_and_magnetic_functions() {
    let pins = load_pins();
    let mut checked = 0_usize;

    for pin in &pins {
        let entry = pin["entry"].as_str().unwrap();
        let name = pin["name"].as_str().unwrap();
        let val = &pin["value"];
        let args = pin.get("args").and_then(Value::as_array);

        match (entry, name) {
            ("symcrys", "CRYSTAL_FORM_TYPES") => {
                let obj = val.as_object().unwrap();
                assert_eq!(obj.len(), CRYSTAL_FORM_TYPE_KEYS.len());
                for &key in &CRYSTAL_FORM_TYPE_KEYS {
                    let e = &obj[key.as_str()];
                    let ft = crystal_form_type(key);
                    assert_eq!(ft.name, e["name"].as_str().unwrap());
                    assert_eq!(
                        ft.faces,
                        usize::try_from(e["faces"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(ft.eigensymmetry, e["eigensymmetry"].as_str().unwrap());
                }
                checked += 1;
            }
            ("symcrys", "pointGroupOf") => {
                let ops: Vec<CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let res = point_group_of(&ops).unwrap();
                if val.is_null() {
                    assert_eq!(res, None);
                } else {
                    let res = res.unwrap();
                    assert_eq!(res.key.as_str(), val["key"].as_str().unwrap());
                    assert_eq!(
                        res.setting,
                        val.get("setting")
                            .and_then(Value::as_u64)
                            .map(|u| usize::try_from(u).unwrap())
                    );
                }
                checked += 1;
            }
            ("symcrys", "describeOperationsOf") => {
                let ops: Vec<CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let actual = describe_operations_of(&ops).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.kind,
                        parse_operation_kind_str(e["kind"].as_str().unwrap())
                    );
                    assert_eq!(a.n, u8::try_from(e["n"].as_u64().unwrap()).unwrap());
                    assert_eq!(
                        a.sense,
                        e.get("sense")
                            .and_then(Value::as_str)
                            .map(|s| s.chars().next().unwrap())
                    );
                    if let Some(ax_e) = e.get("axis") {
                        let ax_a = a.axis.expect("axis present");
                        assert_vec3_near(
                            ax_a.cartesian,
                            json_vec3(&ax_e["cartesian"]),
                            1e-12,
                            "desc axis",
                        );
                    } else {
                        assert!(a.axis.is_none());
                    }
                }
                checked += 1;
            }
            ("symcrys", "orbit") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = parse_orbit_input(&args[1]);
                let opts = parse_setting_options(args.get(2));
                let actual = orbit_with(key, input, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    match a {
                        OrbitEntry::Face(f) => assert_eq!(f.hkl, json_int_vec3(&e["hkl"])),
                        OrbitEntry::Direction(d) => assert_eq!(d.uvw, json_int_vec3(&e["uvw"])),
                    }
                    assert_eq!(a.operations(), json_usize_vec(&e["operations"]).as_slice());
                }
                checked += 1;
            }
            ("symcrys", "orbitOf") => {
                let args = args.unwrap();
                let ops: Vec<CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let dir = json_vec3(&args[1]);
                let actual = orbit_of(&ops, dir).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_vec3_near(
                        a.direction,
                        json_vec3(&e["direction"]),
                        1e-11,
                        "orbitOf dir",
                    );
                    assert_eq!(a.operations, json_usize_vec(&e["operations"]));
                }
                checked += 1;
            }
            ("symcrys", "siteSymmetry") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let dir = parse_direction_input(&args[1]);
                let opts = parse_dir_setting_options(args.get(2));
                let actual = site_symmetry_with(key, dir, &opts).unwrap();
                assert_eq!(actual.operations, json_usize_vec(&val["operations"]));
                assert_vec3_near(
                    actual.direction,
                    json_vec3(&val["direction"]),
                    1e-11,
                    "siteSym dir",
                );
                assert_eq!(
                    actual.multiplicity,
                    usize::try_from(val["multiplicity"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(actual.general, val["general"].as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "siteSymmetryOf") => {
                let args = args.unwrap();
                let ops: Vec<CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let dir = json_vec3(&args[1]);
                let actual = site_symmetry_of(&ops, dir).unwrap();
                assert_eq!(actual.operations, json_usize_vec(&val["operations"]));
                assert_vec3_near(
                    actual.direction,
                    json_vec3(&val["direction"]),
                    1e-11,
                    "siteSymOf dir",
                );
                assert_eq!(
                    actual.multiplicity,
                    usize::try_from(val["multiplicity"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(actual.general, val["general"].as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "wyckoffPositions") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = wyckoff_positions_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.letter, e["letter"].as_str().unwrap());
                    assert_eq!(
                        a.multiplicity,
                        usize::try_from(e["multiplicity"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.site_symmetry, e["siteSymmetry"].as_str().unwrap());
                    assert_eq!(a.miller_indices, e["millerIndices"].as_str().unwrap());
                    assert_eq!(
                        a.site_symmetry_operations,
                        json_usize_vec(&e["siteSymmetryOperations"])
                    );
                    let exp_coords: Vec<&str> = e["coordinates"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| x.as_str().unwrap())
                        .collect();
                    assert_eq!(a.coordinates, exp_coords);
                }
                checked += 1;
            }
            ("symcrys", "wyckoffPosition") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let dir = parse_direction_input(&args[1]);
                let opts = parse_dir_setting_options(args.get(2));
                let actual = wyckoff_position_with(key, dir, &opts).unwrap();
                assert_eq!(actual.letter, val["letter"].as_str().unwrap());
                assert_eq!(
                    actual.multiplicity,
                    usize::try_from(val["multiplicity"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(actual.site_symmetry, val["siteSymmetry"].as_str().unwrap());
                assert_eq!(
                    actual.miller_indices,
                    val["millerIndices"].as_str().unwrap()
                );
                checked += 1;
            }
            ("symcrys", "crystalForms") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = crystal_forms_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.letter, e["letter"].as_str().unwrap());
                    assert_eq!(
                        a.multiplicity,
                        usize::try_from(e["multiplicity"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.site_symmetry, e["siteSymmetry"].as_str().unwrap());
                    assert_eq!(a.basic, e["basic"].as_bool().unwrap());
                    assert_eq!(
                        a.form_type,
                        CrystalFormTypeKey::from_str(e["formType"].as_str().unwrap()).unwrap(),
                        "crystalForms pin {key} {opts:?} letter {}",
                        a.letter
                    );
                    assert_eq!(a.miller_indices, e["millerIndices"].as_str().unwrap());
                    assert_eq!(
                        a.condition.as_deref(),
                        e.get("condition").and_then(Value::as_str)
                    );
                }
                checked += 1;
            }

            // --- Magnetic pins ---
            ("symcrys/magnetic", "pointGroupOf") => {
                let ops: Vec<magnetic::CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| {
                        magnetic::CartesianOperation::new(
                            json_mat3(&o["cartesian"]),
                            o["timeReversal"].as_bool().unwrap(),
                        )
                    })
                    .collect();
                let res = magnetic::point_group_of(&ops).unwrap();
                if val.is_null() {
                    assert_eq!(res, None);
                } else {
                    let res = res.unwrap();
                    assert_eq!(res.key.as_str(), val["key"].as_str().unwrap());
                    assert_eq!(
                        res.setting,
                        val.get("setting")
                            .and_then(Value::as_u64)
                            .map(|u| usize::try_from(u).unwrap())
                    );
                }
                checked += 1;
            }
            ("symcrys/magnetic", "describeOperationsOf") => {
                let ops: Vec<magnetic::CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| {
                        magnetic::CartesianOperation::new(
                            json_mat3(&o["cartesian"]),
                            o["timeReversal"].as_bool().unwrap(),
                        )
                    })
                    .collect();
                let actual = magnetic::describe_operations_of(&ops).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.kind,
                        parse_operation_kind_str(e["kind"].as_str().unwrap())
                    );
                    assert_eq!(a.n, u8::try_from(e["n"].as_u64().unwrap()).unwrap());
                    assert_eq!(a.time_reversal, e["timeReversal"].as_bool().unwrap());
                }
                checked += 1;
            }
            ("symcrys/magnetic", "orbit") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = parse_orbit_input(&args[1]);
                let opts = parse_setting_options(args.get(2));
                let actual = magnetic::orbit_with(key, input, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.operations(), json_usize_vec(&e["operations"]).as_slice());
                }
                checked += 1;
            }
            ("symcrys/magnetic", "orbitOf") => {
                let args = args.unwrap();
                let ops: Vec<magnetic::CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| {
                        magnetic::CartesianOperation::new(
                            json_mat3(&o["cartesian"]),
                            o["timeReversal"].as_bool().unwrap(),
                        )
                    })
                    .collect();
                let dir = json_vec3(&args[1]);
                let actual = magnetic::orbit_of(&ops, dir).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_vec3_near(
                        a.direction,
                        json_vec3(&e["direction"]),
                        1e-11,
                        "mag orbitOf dir",
                    );
                    assert_eq!(a.operations, json_usize_vec(&e["operations"]));
                }
                checked += 1;
            }
            ("symcrys/magnetic", "siteSymmetry") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let dir = parse_direction_input(&args[1]);
                let opts = parse_dir_setting_options(args.get(2));
                let actual = magnetic::site_symmetry_with(key, dir, &opts).unwrap();
                assert_eq!(actual.operations, json_usize_vec(&val["operations"]));
                assert_vec3_near(
                    actual.direction,
                    json_vec3(&val["direction"]),
                    1e-11,
                    "mag siteSym",
                );
                assert_eq!(
                    actual.multiplicity,
                    usize::try_from(val["multiplicity"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(actual.general, val["general"].as_bool().unwrap());
                checked += 1;
            }
            ("symcrys/magnetic", "siteSymmetryOf") => {
                let args = args.unwrap();
                let ops: Vec<magnetic::CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| {
                        magnetic::CartesianOperation::new(
                            json_mat3(&o["cartesian"]),
                            o["timeReversal"].as_bool().unwrap(),
                        )
                    })
                    .collect();
                let dir = json_vec3(&args[1]);
                let actual = magnetic::site_symmetry_of(&ops, dir).unwrap();
                assert_eq!(actual.operations, json_usize_vec(&val["operations"]));
                assert_vec3_near(
                    actual.direction,
                    json_vec3(&val["direction"]),
                    1e-11,
                    "mag siteSymOf",
                );
                checked += 1;
            }
            _ => {}
        }
    }

    // Expected ~2,100+ Step-3 pins across symcrys and symcrys/magnetic.
    assert!(checked > 2000, "only checked {checked} Step-3 pins");
}

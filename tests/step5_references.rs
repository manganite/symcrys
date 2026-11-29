//! Step 5 reference-table and API regression-pin integration tests for `symcrys::plane`.

use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use serde_json::{Value, json};
use symcrys::ErrorKind;
use symcrys::ToleranceOptions;
use symcrys::plane::{
    self, CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CoordinateQuantities,
    CoordinateTransformation, EPSILON, IntMat2, IntVec2, LatticeParameters, Mat2, PLANE_GROUP_KEYS,
    PLANE_POINT_GROUP_KEYS, PLANE_SYSTEMS, PlaneGroupKey, PlaneKey, PlaneOperation,
    PlanePointGroupKey, PlaneSystem, SettingOptions, SiteInput, SiteOptions, SymbolForm,
    SymbolOptions, SymmetryElementsOptions, Vec2, WyckoffDistanceOptions, asymmetric_unit,
    cell_restrictions, change_of_coordinates, crystal_forms, crystal_forms_with,
    describe_operations, describe_operations_of, find_plane_group, find_point_group, generators,
    generators_with, is_plane_group_key, is_point_group_key, lattice_from_parameters,
    lattice_parameters, metric_tensor, operations, operations_with, orbit, orbit_of, orbit_with,
    plane_group, plane_group_of, plane_groups, point_group, point_group_of, point_groups,
    reciprocal_basis, residual_operations_of, residual_operations_of_with, settings, site_symmetry,
    site_symmetry_of, site_symmetry_with, symbol, symbol_with, symmetry_elements,
    symmetry_elements_with, wyckoff_distances, wyckoff_distances_with, wyckoff_position,
    wyckoff_position_with, wyckoff_positions, wyckoff_positions_with,
};

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn load_plane_pins() -> Vec<Value> {
    let raw = fs::read_to_string(repo_path("tests/pins/api.pins.json")).unwrap();
    let v: Value = serde_json::from_str(&raw).unwrap();
    v["pins"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["entry"].as_str() == Some("symcrys/plane"))
        .cloned()
        .collect()
}

fn json_approx_eq(a: &Value, b: &Value, tol: f64) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => {
            let fx = x.as_f64().unwrap();
            let fy = y.as_f64().unwrap();
            (fx - fy).abs() <= tol
        }
        (Value::Array(xs), Value::Array(ys)) => {
            xs.len() == ys.len()
                && xs
                    .iter()
                    .zip(ys.iter())
                    .all(|(x, y)| json_approx_eq(x, y, tol))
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

fn assert_json_eq(actual: &Value, expected: &Value, context: &str) {
    assert!(
        json_approx_eq(actual, expected, 1e-10),
        "mismatch in {context}:\n  actual:   {actual}\n  expected: {expected}"
    );
}

fn json_vec2(v: &Value) -> Vec2 {
    let arr = v.as_array().unwrap();
    [arr[0].as_f64().unwrap(), arr[1].as_f64().unwrap()]
}

fn json_int_vec2(v: &Value) -> IntVec2 {
    let arr = v.as_array().unwrap();
    [arr[0].as_i64().unwrap(), arr[1].as_i64().unwrap()]
}

fn json_mat2(v: &Value) -> Mat2 {
    let rows = v.as_array().unwrap();
    [json_vec2(&rows[0]), json_vec2(&rows[1])]
}

fn json_int_mat2(v: &Value) -> IntMat2 {
    let rows = v.as_array().unwrap();
    [json_int_vec2(&rows[0]), json_int_vec2(&rows[1])]
}

fn json_ops(v: &Value) -> Vec<PlaneOperation> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|o| PlaneOperation {
            matrix: json_int_mat2(&o["matrix"]),
            translation: json_vec2(&o["translation"]),
        })
        .collect()
}

fn json_site_input(v: &Value) -> SiteInput {
    let obj = v.as_object().unwrap();
    if let Some(p) = obj.get("point") {
        SiteInput::Point {
            point: json_vec2(p),
        }
    } else if let Some(uv) = obj.get("uv") {
        SiteInput::Uv {
            uv: json_int_vec2(uv),
        }
    } else {
        SiteInput::Hk {
            hk: json_int_vec2(&obj["hk"]),
        }
    }
}

fn json_setting_opts(v: Option<&Value>) -> SettingOptions {
    let mut opts = SettingOptions::default();
    if let Some(s) = v.and_then(|o| o.get("setting")) {
        if let Some(idx) = s.as_u64() {
            opts = opts.with_index(usize::try_from(idx).unwrap());
        } else if let Some(sym) = s.as_str() {
            opts = opts.with_symbol(sym);
        }
    }
    opts
}

fn json_site_opts(v: Option<&Value>) -> SiteOptions {
    let mut opts = SiteOptions::default();
    if let Some(o) = v {
        if let Some(s) = o.get("setting") {
            if let Some(idx) = s.as_u64() {
                opts = opts.with_setting(usize::try_from(idx).unwrap());
            } else if let Some(sym) = s.as_str() {
                opts = opts.with_setting(sym);
            }
        }
        if let Some(t) = o.get("tolerance").and_then(Value::as_f64) {
            opts = opts.with_tolerance(t);
        }
    }
    opts
}

fn op_to_json(op: &PlaneOperation) -> Value {
    json!({
        "matrix": op.matrix,
        "translation": op.translation,
    })
}

fn plane_group_to_json(g: &symcrys::plane::PlaneGroup) -> Value {
    json!({
        "key": g.key.as_str(),
        "number": g.number,
        "pointGroup": g.point_group.as_str(),
        "pointGroupSetting": g.point_group_setting,
        "crystalSystem": g.crystal_system.as_str(),
        "bravaisLattice": g.bravais_lattice.as_str(),
        "pattersonSymmetry": g.patterson_symmetry.as_str(),
        "centringTranslations": g.centring_translations,
        "originSiteSymmetry": g.origin_site_symmetry,
    })
}

fn point_group_to_json(pg: &symcrys::plane::PointGroup) -> Value {
    json!({
        "key": pg.key.as_str(),
        "crystalSystem": pg.crystal_system.as_str(),
        "order": pg.order,
        "laueClass": pg.laue_class.as_str(),
    })
}

fn describe_to_json(d: &symcrys::plane::OperationDescription) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("kind".into(), json!(d.kind.as_str()));
    obj.insert("n".into(), json!(d.n));
    if let Some(sense) = d.sense {
        obj.insert("sense".into(), json!(sense.to_string()));
    }
    if let Some(tr) = d.translation {
        obj.insert("translation".into(), json!(tr));
    }
    if let Some(pt) = d.point {
        obj.insert("point".into(), json!(pt));
    }
    if let Some(dir) = d.direction {
        obj.insert("direction".into(), json!(dir));
    }
    if let Some(ax) = d.axis {
        obj.insert("axis".into(), json!({ "lattice": ax.lattice }));
    }
    if let Some(gl) = d.glide {
        obj.insert("glide".into(), json!(gl));
    }
    Value::Object(obj)
}

fn wyckoff_pos_to_json(w: &symcrys::plane::WyckoffPosition) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("letter".into(), json!(w.letter));
    obj.insert("multiplicity".into(), json!(w.multiplicity));
    obj.insert("siteSymmetry".into(), json!(w.site_symmetry));
    obj.insert("coordinates".into(), json!(w.coordinates));
    if let Some(ref mi) = w.miller_indices {
        obj.insert("millerIndices".into(), json!(mi));
    }
    obj.insert(
        "siteSymmetryOperations".into(),
        json!(w.site_symmetry_operations),
    );
    Value::Object(obj)
}

fn site_result_to_json(res: &symcrys::plane::SiteSymmetryResult) -> Value {
    match res {
        symcrys::plane::SiteSymmetryResult::Point(p) => json!({
            "operations": p.operations,
            "point": p.point,
            "multiplicity": p.multiplicity,
            "general": p.general,
        }),
        symcrys::plane::SiteSymmetryResult::Direction(d) => json!({
            "operations": d.operations,
            "multiplicity": d.multiplicity,
            "general": d.general,
        }),
    }
}

fn orbit_to_json(entries: &[symcrys::plane::OrbitEntry]) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|e| match e {
                symcrys::plane::OrbitEntry::Point(p) => json!({
                    "point": p.point,
                    "operations": p.operations,
                }),
                symcrys::plane::OrbitEntry::Direction(d) => json!({
                    "uv": d.uv,
                    "operations": d.operations,
                }),
                symcrys::plane::OrbitEntry::Edge(ed) => json!({
                    "hk": ed.hk,
                    "operations": ed.operations,
                }),
            })
            .collect(),
    )
}

#[test]
fn ita_chapter_2_2_all_17_plane_groups() {
    let text = fs::read_to_string(repo_path("references/itc/vol-a-2016-plane-groups.md")).unwrap();
    let sections: Vec<&str> = text.split("\n## ").skip(1).collect();
    assert_eq!(sections.len(), 17);

    for (idx, sec) in sections.iter().enumerate() {
        let mut lines = sec.lines();
        let header = lines.next().unwrap();
        let (num_str, sym_part) = header.split_once(" — ").unwrap();
        let number: usize = num_str.trim().parse().unwrap();
        let key_str = sym_part.split(',').next().unwrap().trim();
        let key = PlaneGroupKey::from_str(key_str).unwrap();
        assert_eq!(number, idx + 1);
        assert_eq!(PLANE_GROUP_KEYS[idx], key);

        let info = plane_group(key);
        assert_eq!(info.number, number);

        let mut wyckoff_rows: Vec<(usize, String, String, Vec<String>)> = Vec::new();
        for line in lines {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("Full symbol:") {
                let expected_full = rest.trim();
                let actual_full =
                    symbol_with(key, &SymbolOptions::default().with_form(SymbolForm::Full))
                        .unwrap()
                        .replace(' ', "");
                assert_eq!(actual_full, expected_full);
            } else if let Some(rest) = line.strip_prefix("Point group:") {
                assert_eq!(info.point_group.as_str(), rest.trim());
            } else if let Some(rest) = line.strip_prefix("System:") {
                assert_eq!(info.crystal_system.as_str(), rest.trim().to_lowercase());
            } else if let Some(rest) = line.strip_prefix("Patterson symmetry:") {
                assert_eq!(info.patterson_symmetry.as_str(), rest.trim());
            } else if line.starts_with('|')
                && !line.starts_with("| Multiplicity")
                && !line.starts_with("|---")
            {
                let cols: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
                assert_eq!(cols.len(), 4);
                let mult: usize = cols[0].parse().unwrap();
                let letter = cols[1].to_string();
                let site_sym = cols[2].to_string();
                let coords: Vec<String> =
                    cols[3].split(';').map(|s| s.trim().to_string()).collect();
                wyckoff_rows.push((mult, letter, site_sym, coords));
            }
        }

        let actual_wyckoff = wyckoff_positions(key);
        assert_eq!(
            actual_wyckoff.len(),
            wyckoff_rows.len(),
            "row count for {key}"
        );
        for (actual, (mult, letter, site_sym, coords)) in actual_wyckoff.iter().zip(wyckoff_rows) {
            assert_eq!(actual.multiplicity, mult, "multiplicity in {key}");
            assert_eq!(actual.letter, letter, "letter in {key}");
            assert_eq!(actual.site_symmetry, site_sym, "site symmetry in {key}");
            assert_eq!(actual.coordinates, coords, "coordinates in {key}");
        }
    }
}

#[test]
fn ita_table_3_2_3_1_all_10_plane_point_groups_and_forms() {
    type PointPosRow = (usize, String, String, Vec<String>);
    type PointFormRow = (String, bool, String, String);

    let text = fs::read_to_string(repo_path("references/itc/vol-a-table-3.2.3.1.md")).unwrap();
    let (_, rest) = text.split_once("## Positions").unwrap();
    let (pos_sec, forms_sec) = rest.split_once("## Forms").unwrap();

    let mut by_group_pos: std::collections::BTreeMap<String, Vec<PointPosRow>> =
        std::collections::BTreeMap::new();
    for line in pos_sec.lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.starts_with("| Group") || line.starts_with("|---") {
            continue;
        }
        let cols: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let group = cols[0].to_string();
        let mult: usize = cols[2].parse().unwrap();
        let letter = cols[3].to_string();
        if letter == "o" {
            continue;
        }
        let site = cols[4].to_string();
        let coords: Vec<String> = cols[5].split(';').map(|s| s.trim().to_string()).collect();
        by_group_pos
            .entry(group)
            .or_default()
            .push((mult, letter, site, coords));
    }

    let mut by_group_forms: std::collections::BTreeMap<String, Vec<PointFormRow>> =
        std::collections::BTreeMap::new();
    for line in forms_sec.lines() {
        let line = line.trim();
        if !line.starts_with('|') || line.starts_with("| Group") || line.starts_with("|---") {
            continue;
        }
        let cols: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let group = cols[0].to_string();
        let letter = cols[1].to_string();
        if letter == "o" {
            continue;
        }
        let basic = cols[2] == "basic";
        let edge_form = cols[3].to_string();
        let first_edge = cols[5].split(';').next().unwrap().trim().to_string();
        by_group_forms
            .entry(group)
            .or_default()
            .push((letter, basic, edge_form, first_edge));
    }

    for (group_sym, expected_pos) in &by_group_pos {
        let id = find_point_group(group_sym).unwrap();
        let opts = SettingOptions::default().with_index(id.setting.unwrap());
        let actual_pos = wyckoff_positions_with(id.key, &opts).unwrap();
        assert_eq!(
            actual_pos.len(),
            expected_pos.len(),
            "wyckoff len for {group_sym}"
        );
        for (a, (m, l, s, c)) in actual_pos.iter().zip(expected_pos) {
            assert_eq!(a.multiplicity, *m);
            assert_eq!(&a.letter, l);
            assert_eq!(&a.site_symmetry, s);
            assert_eq!(&a.coordinates, c);
        }

        let expected_forms = &by_group_forms[group_sym];
        let actual_forms = crystal_forms_with(id.key, &opts).unwrap();
        assert_eq!(
            actual_forms.len(),
            expected_forms.len(),
            "forms len for {group_sym}"
        );
        for (af, (letter, basic, form_name, first_edge)) in actual_forms.iter().zip(expected_forms)
        {
            assert_eq!(&af.letter, letter);
            assert_eq!(af.basic, *basic);
            let meta = CRYSTAL_FORM_TYPES
                .iter()
                .zip(CRYSTAL_FORM_TYPE_KEYS.iter())
                .find(|(_, k)| **k == af.form_type)
                .unwrap()
                .0;
            assert_eq!(meta.name, form_name);
            assert_eq!(&af.miller_indices, first_edge);
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn ita_table_2_1_1_1_plane_cell_restrictions_and_upstream_fixes() {
    assert_eq!(PLANE_SYSTEMS.len(), 4);
    assert_eq!(cell_restrictions(PlaneSystem::Oblique).angles.gamma, None);
    assert_eq!(
        cell_restrictions(PlaneSystem::Rectangular).angles.gamma,
        Some(90.0)
    );
    assert_eq!(
        cell_restrictions(PlaneSystem::Square).angles.gamma,
        Some(90.0)
    );
    assert_eq!(
        cell_restrictions(PlaneSystem::Hexagonal).angles.gamma,
        Some(120.0)
    );

    // #313: representability / underflow / overflow / flat cell
    let huge_basis: Mat2 = [[1e200, 0.0], [0.0, 1e200]];
    assert!(metric_tensor(huge_basis).is_err());
    assert_eq!(
        metric_tensor(huge_basis).unwrap_err().kind(),
        ErrorKind::ArithmeticOverflow
    );
    assert_eq!(
        metric_tensor([[1e-200, 0.0], [0.0, 1e-200]])
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );
    let rec = reciprocal_basis([[1e-200, 0.0], [0.0, 1e-200]]).unwrap();
    assert!((rec[0][0] - 1e200).abs() / 1e200 < 1e-12);
    assert_eq!(
        reciprocal_basis([[1e-310, 0.0], [0.0, 1e-310]])
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );
    assert_eq!(
        lattice_from_parameters(LatticeParameters::new(1.0, 1.0, 1e-9))
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidGeometry
    );

    // #311: scale-independent and exact metric check
    let ops = operations(PlaneGroupKey::P4);
    assert_eq!(
        residual_operations_of(&ops, huge_basis)
            .unwrap()
            .operations
            .len(),
        4
    );
    let slightly_rect: Mat2 = [[1.0, 0.0], [0.0, 1.0 + 1e-7]];
    assert_eq!(
        residual_operations_of_with(
            &ops,
            slightly_rect,
            ToleranceOptions::new().with_tolerance(1e-8)
        )
        .unwrap()
        .operations
        .len(),
        2
    );
    assert_eq!(
        residual_operations_of_with(
            &ops,
            slightly_rect,
            ToleranceOptions::new().with_tolerance(1e-6)
        )
        .unwrap()
        .operations
        .len(),
        4
    );

    // #310: distance-gated site_symmetry_of for point vs line
    let p2mm_ops = operations(PlaneGroupKey::P2mm);
    let near_mirror = site_symmetry_of(
        &p2mm_ops,
        SiteInput::Point {
            point: [1e-6, 0.25],
        },
    )
    .unwrap();
    assert_eq!(near_mirror.as_point().unwrap().operations, vec![0, 2]);

    // Default-option wrappers smoke checks
    assert_eq!(symbol(PlaneGroupKey::P2mg), "p2mg");
    assert_eq!(generators(PlaneGroupKey::P2).len(), 1);
    assert_eq!(describe_operations(PlaneGroupKey::P1).len(), 1);
    assert_ne!(crystal_forms(PlanePointGroupKey::Pg4Mm).len(), 0);
    assert_eq!(
        wyckoff_position(PlaneGroupKey::P2, SiteInput::Point { point: [0.0, 0.0] })
            .unwrap()
            .letter,
        "a"
    );
    assert_eq!(
        site_symmetry(PlaneGroupKey::P2, SiteInput::Point { point: [0.0, 0.0] })
            .unwrap()
            .multiplicity(),
        1
    );
    assert_eq!(
        orbit(PlaneGroupKey::P2, SiteInput::Point { point: [0.1, 0.2] })
            .unwrap()
            .len(),
        2
    );
    assert_ne!(
        wyckoff_distances(PlaneGroupKey::P2, [0.1, 0.2])
            .unwrap()
            .len(),
        0
    );
}

#[allow(clippy::too_many_lines)]
#[test]
fn api_pins_for_step5_all_plane_pins() {
    let pins = load_plane_pins();
    let expected_total = pins.len();
    assert!(expected_total > 1000);
    let mut checked = 0_usize;

    for pin in &pins {
        let name = pin["name"].as_str().unwrap();
        let args = pin.get("args").and_then(Value::as_array);
        let val = &pin["value"];

        match name {
            "EPSILON" => {
                assert_json_eq(&json!(EPSILON), val, name);
                checked += 1;
            }
            "PLANE_GROUP_KEYS" => {
                let actual: Vec<&str> = PLANE_GROUP_KEYS.iter().map(|k| k.as_str()).collect();
                assert_json_eq(&json!(actual), val, name);
                checked += 1;
            }
            "POINT_GROUP_KEYS" => {
                let actual: Vec<&str> = PLANE_POINT_GROUP_KEYS.iter().map(|k| k.as_str()).collect();
                assert_json_eq(&json!(actual), val, name);
                checked += 1;
            }
            "CRYSTAL_FORM_TYPES" => {
                let mut map = serde_json::Map::new();
                for (&k, t) in CRYSTAL_FORM_TYPE_KEYS.iter().zip(CRYSTAL_FORM_TYPES.iter()) {
                    map.insert(
                        k.as_str().to_string(),
                        json!({ "name": t.name, "edges": t.edges }),
                    );
                }
                assert_json_eq(&Value::Object(map), val, name);
                checked += 1;
            }
            "isPlaneGroupKey" => {
                assert_eq!(
                    is_plane_group_key(args.unwrap()[0].as_str().unwrap()),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            "isPointGroupKey" => {
                assert_eq!(
                    is_point_group_key(args.unwrap()[0].as_str().unwrap()),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            "planeGroup" => {
                let key = PlaneGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                assert_json_eq(&plane_group_to_json(&plane_group(key)), val, name);
                checked += 1;
            }
            "planeGroups" => {
                let actual: Vec<Value> = plane_groups().iter().map(plane_group_to_json).collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "pointGroup" => {
                let key = PlanePointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                assert_json_eq(&point_group_to_json(&point_group(key)), val, name);
                checked += 1;
            }
            "pointGroups" => {
                let actual: Vec<Value> = point_groups().iter().map(point_group_to_json).collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "findPlaneGroup" => {
                let found = find_plane_group(args.unwrap()[0].as_str().unwrap());
                let actual = found.map_or(
                    Value::Null,
                    |f| json!({ "key": f.key.as_str(), "setting": f.setting }),
                );
                assert_json_eq(&actual, val, name);
                checked += 1;
            }
            "findPointGroup" => {
                let found = find_point_group(args.unwrap()[0].as_str().unwrap());
                let actual = found.map_or(
                    Value::Null,
                    |f| json!({ "key": f.key.as_str(), "setting": f.setting }),
                );
                assert_json_eq(&actual, val, name);
                checked += 1;
            }
            "settings" => {
                let key = PlaneKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual: Vec<Value> = settings(key)
                    .into_iter()
                    .map(|s| json!({ "index": s.index, "symbol": s.symbol, "isDefault": s.is_default }))
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "symbol" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let mut opts = SymbolOptions::default();
                if let Some(o) = args.get(1) {
                    if let Some(s) = o.get("setting") {
                        if let Some(idx) = s.as_u64() {
                            opts = opts.with_setting(usize::try_from(idx).unwrap());
                        } else if let Some(sym) = s.as_str() {
                            opts = opts.with_setting(sym);
                        }
                    }
                    if let Some(f) = o.get("form").and_then(Value::as_str) {
                        opts = opts.with_form(if f == "full" {
                            SymbolForm::Full
                        } else {
                            SymbolForm::Short
                        });
                    }
                }
                assert_json_eq(&json!(symbol_with(key, &opts).unwrap()), val, name);
                checked += 1;
            }
            "operations" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = json_setting_opts(args.get(1));
                let actual: Vec<Value> = operations_with(key, &opts)
                    .unwrap()
                    .iter()
                    .map(op_to_json)
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "generators" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = json_setting_opts(args.get(1));
                let actual: Vec<Value> = generators_with(key, &opts)
                    .unwrap()
                    .iter()
                    .map(op_to_json)
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "describeOperations" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = json_setting_opts(args.get(1));
                let actual: Vec<Value> = plane::describe_operations_with(key, &opts)
                    .unwrap()
                    .iter()
                    .map(describe_to_json)
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "describeOperationsOf" => {
                let ops = json_ops(&args.unwrap()[0]);
                let actual: Vec<Value> = describe_operations_of(&ops)
                    .unwrap()
                    .iter()
                    .map(describe_to_json)
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "wyckoffPositions" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = json_setting_opts(args.get(1));
                let actual: Vec<Value> = wyckoff_positions_with(key, &opts)
                    .unwrap()
                    .iter()
                    .map(wyckoff_pos_to_json)
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "crystalForms" => {
                let args = args.unwrap();
                let key = PlanePointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = json_setting_opts(args.get(1));
                let actual: Vec<Value> = crystal_forms_with(key, &opts)
                    .unwrap()
                    .iter()
                    .map(|c| {
                        json!({
                            "letter": c.letter,
                            "multiplicity": c.multiplicity,
                            "siteSymmetry": c.site_symmetry,
                            "basic": c.basic,
                            "formType": c.form_type.as_str(),
                            "millerIndices": c.miller_indices,
                        })
                    })
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "asymmetricUnit" => {
                let key = PlaneGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let au = asymmetric_unit(key);
                let actual = json!({
                    "inequalities": au.inequalities,
                    "vertices": au.vertices,
                    "edges": au.edges,
                });
                assert_json_eq(&actual, val, name);
                checked += 1;
            }
            "symmetryElements" => {
                let args = args.unwrap();
                let key = PlaneGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let se = if let Some(b) = args.get(1).and_then(|o| o.get("box")) {
                    let arr = b.as_array().unwrap();
                    symmetry_elements_with(
                        key,
                        SymmetryElementsOptions::default()
                            .with_box([json_vec2(&arr[0]), json_vec2(&arr[1])]),
                    )
                    .unwrap()
                } else {
                    symmetry_elements(key)
                };
                let actual = json!({
                    "rotationPoints": se.rotation_points.iter().map(|r| json!({
                        "n": r.n,
                        "point": r.point,
                    })).collect::<Vec<_>>(),
                    "lines": se.lines.iter().map(|l| json!({
                        "kind": l.kind.as_str(),
                        "direction": l.direction,
                        "axis": { "lattice": l.axis.lattice },
                        "glide": l.glide,
                        "point": l.point,
                    })).collect::<Vec<_>>(),
                });
                assert_json_eq(&actual, val, name);
                checked += 1;
            }
            "siteSymmetry" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = json_site_input(&args[1]);
                let opts = json_site_opts(args.get(2));
                let res = site_symmetry_with(key, input, &opts).unwrap();
                assert_json_eq(&site_result_to_json(&res), val, name);
                checked += 1;
            }
            "wyckoffPosition" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = json_site_input(&args[1]);
                let opts = json_site_opts(args.get(2));
                let res = wyckoff_position_with(key, input, &opts).unwrap();
                assert_json_eq(&wyckoff_pos_to_json(&res), val, name);
                checked += 1;
            }
            "wyckoffDistances" => {
                let args = args.unwrap();
                let key = PlaneGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let pt = json_vec2(&args[1]["point"]);
                let mut opts = WyckoffDistanceOptions::default();
                if let Some(o) = args.get(2) {
                    if let Some(b) = o.get("basis") {
                        opts = opts.with_basis(json_mat2(b));
                    }
                    if let Some(t) = o.get("tolerance").and_then(Value::as_f64) {
                        opts = opts.with_tolerance(t);
                    }
                }
                let res = wyckoff_distances_with(key, pt, &opts);
                if pin.get("error").is_some() {
                    assert!(res.is_err());
                    checked += 1;
                    continue;
                }
                let res = res.unwrap();
                let actual: Vec<Value> = res
                    .into_iter()
                    .map(|d| {
                        json!({
                            "letter": d.letter,
                            "multiplicity": d.multiplicity,
                            "siteSymmetry": d.site_symmetry,
                            "coordinates": d.coordinates,
                            "siteSymmetryOperations": d.site_symmetry_operations,
                            "point": d.point,
                            "distance": d.distance,
                        })
                    })
                    .collect();
                assert_json_eq(&Value::Array(actual), val, name);
                checked += 1;
            }
            "orbit" => {
                let args = args.unwrap();
                let key = PlaneKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = json_site_input(&args[1]);
                let opts = json_site_opts(args.get(2));
                let res = orbit_with(key, input, &opts).unwrap();
                assert_json_eq(&orbit_to_json(&res), val, name);
                checked += 1;
            }
            "siteSymmetryOf" => {
                let args = args.unwrap();
                let ops = json_ops(&args[0]);
                let input = json_site_input(&args[1]);
                let res = site_symmetry_of(&ops, input).unwrap();
                assert_json_eq(&site_result_to_json(&res), val, name);
                checked += 1;
            }
            "orbitOf" => {
                let args = args.unwrap();
                let ops = json_ops(&args[0]);
                let input = json_site_input(&args[1]);
                let res = orbit_of(&ops, input).unwrap();
                assert_json_eq(&orbit_to_json(&res), val, name);
                checked += 1;
            }
            "pointGroupOf" => {
                let ops = json_ops(&args.unwrap()[0]);
                let res = point_group_of(&ops).unwrap().unwrap();
                let mut obj = serde_json::Map::new();
                obj.insert("key".into(), json!(res.key.as_str()));
                if let Some(s) = res.setting {
                    obj.insert("setting".into(), json!(s));
                }
                assert_json_eq(&Value::Object(obj), val, name);
                checked += 1;
            }
            "planeGroupOf" => {
                let ops = json_ops(&args.unwrap()[0]);
                let res = plane_group_of(&ops).unwrap().unwrap();
                let mut obj = serde_json::Map::new();
                obj.insert("key".into(), json!(res.key.as_str()));
                if let Some(s) = res.setting {
                    obj.insert("setting".into(), json!(s));
                }
                assert_json_eq(&Value::Object(obj), val, name);
                checked += 1;
            }
            "cellRestrictions" => {
                let sys = match args.unwrap()[0].as_str().unwrap() {
                    "oblique" => PlaneSystem::Oblique,
                    "rectangular" => PlaneSystem::Rectangular,
                    "square" => PlaneSystem::Square,
                    "hexagonal" => PlaneSystem::Hexagonal,
                    other => panic!("unexpected system {other}"),
                };
                let param_str = |p: symcrys::plane::PlaneCellParameter| match p {
                    symcrys::plane::PlaneCellParameter::A => "a",
                    symcrys::plane::PlaneCellParameter::B => "b",
                    symcrys::plane::PlaneCellParameter::Gamma => "gamma",
                };
                let r = cell_restrictions(sys);
                let mut angles = serde_json::Map::new();
                if let Some(g) = r.angles.gamma {
                    angles.insert("gamma".into(), json!(g));
                }
                let actual = json!({
                    "parameters": r.parameters.into_iter().map(param_str).collect::<Vec<_>>(),
                    "equal": r.equal.into_iter().map(|[u, v]| vec![param_str(u), param_str(v)]).collect::<Vec<_>>(),
                    "angles": Value::Object(angles),
                    "nonAcute": r.non_acute.into_iter().map(param_str).collect::<Vec<_>>(),
                });
                assert_json_eq(&actual, val, name);
                checked += 1;
            }
            "latticeFromParameters" => {
                let p = &args.unwrap()[0];
                let lp = LatticeParameters::new(
                    p["a"].as_f64().unwrap(),
                    p["b"].as_f64().unwrap(),
                    p["gamma"].as_f64().unwrap(),
                );
                assert_json_eq(&json!(lattice_from_parameters(lp).unwrap()), val, name);
                checked += 1;
            }
            "latticeParameters" => {
                let b = json_mat2(&args.unwrap()[0]);
                let lp = lattice_parameters(b).unwrap();
                assert_json_eq(
                    &json!({ "a": lp.a, "b": lp.b, "gamma": lp.gamma }),
                    val,
                    name,
                );
                checked += 1;
            }
            "metricTensor" => {
                let b = json_mat2(&args.unwrap()[0]);
                if pin.get("error").is_some() {
                    assert!(metric_tensor(b).is_err());
                } else {
                    assert_json_eq(&json!(metric_tensor(b).unwrap()), val, name);
                }
                checked += 1;
            }
            "reciprocalBasis" => {
                let b = json_mat2(&args.unwrap()[0]);
                assert_json_eq(&json!(reciprocal_basis(b).unwrap()), val, name);
                checked += 1;
            }
            "residualOperationsOf" => {
                let args = args.unwrap();
                let ops = json_ops(&args[0]);
                let b = json_mat2(&args[1]);
                let res = residual_operations_of(&ops, b);
                if pin.get("error").is_some() {
                    assert!(res.is_err());
                } else {
                    let res = res.unwrap();
                    let ops_json: Vec<Value> = res.operations.iter().map(op_to_json).collect();
                    assert_json_eq(
                        &json!({ "operations": ops_json, "indices": res.indices }),
                        val,
                        name,
                    );
                }
                checked += 1;
            }
            "changeOfCoordinates" => {
                let args = args.unwrap();
                let t = &args[0];
                let mut tr = CoordinateTransformation::new(json_mat2(&t["linearPart"]));
                if let Some(sh) = t.get("originShift") {
                    tr = tr.with_origin_shift(json_vec2(sh));
                }
                let qv = &args[1];
                let mut q = CoordinateQuantities::new();
                if let Some(pts) = qv.get("points") {
                    q = q.with_points(pts.as_array().unwrap().iter().map(json_vec2).collect());
                }
                if let Some(dirs) = qv.get("directions") {
                    q = q.with_directions(dirs.as_array().unwrap().iter().map(json_vec2).collect());
                }
                if let Some(pls) = qv.get("planes") {
                    q = q.with_planes(pls.as_array().unwrap().iter().map(json_vec2).collect());
                }
                if let Some(m) = qv.get("metric") {
                    q = q.with_metric(json_mat2(m));
                }
                if let Some(ops) = qv.get("operations") {
                    q = q.with_operations(
                        ops.as_array()
                            .unwrap()
                            .iter()
                            .map(|o| {
                                let mut ao = symcrys::plane::AffineOperation::new(json_int_mat2(
                                    &o["matrix"],
                                ));
                                if let Some(t) = o.get("translation") {
                                    ao = ao.with_translation(json_vec2(t));
                                }
                                ao
                            })
                            .collect(),
                    );
                }
                let res = if let Some(tol) = args
                    .get(2)
                    .and_then(|o| o.get("tolerance"))
                    .and_then(Value::as_f64)
                {
                    symcrys::plane::change_of_coordinates_with(
                        &tr,
                        &q,
                        ToleranceOptions::new().with_tolerance(tol),
                    )
                } else {
                    change_of_coordinates(&tr, &q)
                };
                if pin.get("error").is_some() {
                    assert!(res.is_err());
                    checked += 1;
                    continue;
                }
                let res = res.unwrap();
                let mut out = serde_json::Map::new();
                out.insert(
                    "inverse".into(),
                    json!({
                        "linearPart": res.inverse.linear_part,
                        "originShift": res.inverse.origin_shift,
                    }),
                );
                if let Some(pts) = res.points {
                    out.insert("points".into(), json!(pts));
                }
                if let Some(dirs) = res.directions {
                    out.insert("directions".into(), json!(dirs));
                }
                if let Some(pls) = res.planes {
                    out.insert("planes".into(), json!(pls));
                }
                if let Some(m) = res.metric {
                    out.insert("metric".into(), json!(m));
                }
                if let Some(ops) = res.operations {
                    out.insert(
                        "operations".into(),
                        Value::Array(
                            ops.into_iter()
                                .map(
                                    |o| json!({ "matrix": o.matrix, "translation": o.translation }),
                                )
                                .collect(),
                        ),
                    );
                }
                assert_json_eq(&Value::Object(out), val, name);
                checked += 1;
            }
            other => panic!("unexpected symcrys/plane pin: {other}"),
        }
    }

    assert_eq!(checked, expected_total);
}

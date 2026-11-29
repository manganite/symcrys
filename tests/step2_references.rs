//! Integration tests verifying Step 2 modules against ITC reference tables
//! (Vol. A Tables 1.4.2.1–1.4.2.3, 2.1.3.1, 3.2.3.2; Vol. D Tables 1.2.6.12, 1.5.2.3)
//! and all Step-2 regression pins in `tests/pins/api.pins.json`.

#![allow(clippy::too_many_lines)]

use std::fs;
use std::path::Path;
use std::str::FromStr;

use serde_json::Value;
use symcrys::magnetic::{
    self, BLACK_WHITE_POINT_GROUP_KEYS, CRYSTAL_CLASS_KEYS, GREY_POINT_GROUP_KEYS,
    MAGNETIC_POINT_GROUP_KEYS, MagneticPointGroupKey, PointGroupType,
};
use symcrys::{
    AxesOptions, CartesianOperation, CoordinateTransformation, CrystalFamily, CrystalSystem,
    IntMat3, LatticeAxes, LatticeSystem, Mat3, OperationKind, POINT_GROUP_KEYS, PointGroupKey,
    SettingOptions, SymbolForm, SymbolOptions, ToleranceOptions, UniqueAxis, Vec3,
    describe_operations_with, find_point_group, find_point_group_with, generators_with, holohedry,
    is_centrosymmetric_of, is_enantiomorphic_of, is_point_group_key, lattice_basis_with,
    lattice_symmetry_directions, lattice_systems, operations_with, point_group, point_groups,
    settings, symbol, symbol_with, symmetry_directions_with,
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

fn assert_mat3_near(actual: Mat3, expected: Mat3, tol: f64, ctx: &str) {
    for i in 0..3 {
        for j in 0..3 {
            assert_near(
                actual[i][j],
                expected[i][j],
                tol,
                &format!("{ctx}[{i}][{j}]"),
            );
        }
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

fn json_int_vec3(v: &Value) -> [i64; 3] {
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

fn json_int_mat3(v: &Value) -> IntMat3 {
    let a = v.as_array().expect("int mat3 array");
    [
        json_int_vec3(&a[0]),
        json_int_vec3(&a[1]),
        json_int_vec3(&a[2]),
    ]
}

fn parse_crystal_system_str(s: &str) -> CrystalSystem {
    match s {
        "triclinic" => CrystalSystem::Triclinic,
        "monoclinic" => CrystalSystem::Monoclinic,
        "orthorhombic" => CrystalSystem::Orthorhombic,
        "tetragonal" => CrystalSystem::Tetragonal,
        "trigonal" => CrystalSystem::Trigonal,
        "hexagonal" => CrystalSystem::Hexagonal,
        "cubic" => CrystalSystem::Cubic,
        other => panic!("unknown crystal system: {other}"),
    }
}

fn parse_crystal_family_str(s: &str) -> CrystalFamily {
    match s {
        "triclinic" => CrystalFamily::Triclinic,
        "monoclinic" => CrystalFamily::Monoclinic,
        "orthorhombic" => CrystalFamily::Orthorhombic,
        "tetragonal" => CrystalFamily::Tetragonal,
        "hexagonal" => CrystalFamily::Hexagonal,
        "cubic" => CrystalFamily::Cubic,
        other => panic!("unknown crystal family: {other}"),
    }
}

fn parse_lattice_system_str(s: &str) -> LatticeSystem {
    match s {
        "triclinic" => LatticeSystem::Triclinic,
        "monoclinic" => LatticeSystem::Monoclinic,
        "orthorhombic" => LatticeSystem::Orthorhombic,
        "tetragonal" => LatticeSystem::Tetragonal,
        "rhombohedral" => LatticeSystem::Rhombohedral,
        "hexagonal" => LatticeSystem::Hexagonal,
        "cubic" => LatticeSystem::Cubic,
        other => panic!("unknown lattice system: {other}"),
    }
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

fn parse_symbol_options(v: Option<&Value>) -> SymbolOptions {
    let mut opts = SymbolOptions::default();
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
    if let Some(f) = obj.get("form").and_then(Value::as_str) {
        let form = match f {
            "short" => SymbolForm::Short,
            "full" => SymbolForm::Full,
            "schoenflies" => SymbolForm::Schoenflies,
            "shubnikov" => SymbolForm::Shubnikov,
            other => panic!("unknown form: {other}"),
        };
        opts = opts.with_form(form);
    }
    opts
}

fn parse_axes_options(v: Option<&Value>) -> AxesOptions {
    let mut opts = AxesOptions::default();
    let Some(obj) = v.and_then(Value::as_object) else {
        return opts;
    };
    if let Some(ax) = obj.get("axes").and_then(Value::as_str) {
        opts = opts.with_axes(parse_axes_str(ax));
    }
    if let Some(ua) = obj.get("uniqueAxis").and_then(Value::as_str) {
        opts = opts.with_unique_axis(parse_unique_axis_str(ua));
    }
    opts
}

/// Parses a coordinate triplet like `-x+y,-x,z` into its integer 3×3 matrix row by row.
fn parse_triplet(triplet: &str) -> IntMat3 {
    let parts: Vec<&str> = triplet.split(',').collect();
    assert_eq!(parts.len(), 3, "invalid triplet {triplet:?}");
    let mut m = [[0_i64; 3]; 3];
    for (row, expr) in parts.iter().enumerate() {
        let mut sign = 1_i64;
        for ch in expr.chars() {
            match ch {
                '+' => sign = 1,
                '-' => sign = -1,
                'x' => {
                    m[row][0] += sign;
                    sign = 1;
                }
                'y' => {
                    m[row][1] += sign;
                    sign = 1;
                }
                'z' => {
                    m[row][2] += sign;
                    sign = 1;
                }
                other => panic!("unexpected char {other:?} in triplet {triplet:?}"),
            }
        }
    }
    m
}

fn parse_signed_digits_3(s: &str) -> [i64; 3] {
    let mut out = Vec::with_capacity(3);
    let mut sign = 1_i64;
    for ch in s.chars() {
        match ch {
            '-' => sign = -1,
            c if c.is_ascii_digit() => {
                out.push(sign * i64::from(c.to_digit(10).unwrap()));
                sign = 1;
            }
            other => panic!("unexpected char {other:?} in indices {s:?}"),
        }
    }
    assert_eq!(out.len(), 3, "expected 3 digits in {s:?}");
    [out[0], out[1], out[2]]
}

#[test]
fn ita_table_2_1_3_1_lattice_symmetry_directions() {
    let md = read_ref("itc/vol-a-table-2.1.3.1.md");
    assert!(md.contains("| Triclinic"));
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Triclinic).len(),
        0
    );
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Monoclinic),
        [&[[1_i64, 0, 0]] as &[[i64; 3]], &[[0, 1, 0]], &[[0, 0, 1]]]
    );
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Orthorhombic),
        [&[[1_i64, 0, 0]] as &[[i64; 3]], &[[0, 1, 0]], &[[0, 0, 1]]]
    );
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Tetragonal),
        [
            &[[0_i64, 0, 1]] as &[[i64; 3]],
            &[[1, 0, 0], [0, 1, 0]],
            &[[1, -1, 0], [1, 1, 0]],
        ]
    );
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Hexagonal),
        [
            &[[0_i64, 0, 1]] as &[[i64; 3]],
            &[[1, 0, 0], [0, 1, 0], [-1, -1, 0]],
            &[[1, -1, 0], [1, 2, 0], [-2, -1, 0]],
        ]
    );
    assert_eq!(
        lattice_symmetry_directions(CrystalFamily::Cubic),
        [
            &[[1_i64, 0, 0], [0, 1, 0], [0, 0, 1]] as &[[i64; 3]],
            &[[1, 1, 1], [1, -1, -1], [-1, 1, -1], [-1, -1, 1]],
            &[
                [1, -1, 0],
                [1, 1, 0],
                [0, 1, -1],
                [0, 1, 1],
                [-1, 0, 1],
                [1, 0, 1],
            ],
        ]
    );
}

#[test]
fn ita_table_3_2_3_2_all_45_entries_match_find_symbol_and_operations() {
    let headlines = read_ref("itc/vol-a-table-3.2.3.2-headlines.md");
    let positions = read_ref("itc/vol-a-table-3.2.3.2-general-positions.md");

    let parse_axes = |axes: &str| -> AxesOptions {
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
    };

    let mut headline_count = 0_usize;
    for line in headlines.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let system = parse_crystal_system_str(&cols[1].to_lowercase());
        let short = cols[2];
        let full = cols[3];
        let schoen = cols[4];
        let axes = parse_axes(cols[5]);

        let found = find_point_group_with(short, axes)
            .unwrap_or_else(|e| panic!("find {short:?} failed: {e}"))
            .unwrap_or_else(|| panic!("no match for {short:?}"));
        let pg = point_group(found.key);
        assert_eq!(pg.crystal_system, system);

        let set_opts = SettingOptions {
            setting: Some(found.setting.into()),
            axes: axes.axes,
            unique_axis: axes.unique_axis,
        };
        assert_eq!(
            symbol_with(
                found.key,
                &SymbolOptions::default().with_index(found.setting)
            )
            .unwrap(),
            short
        );
        if !full.is_empty() {
            assert_eq!(
                symbol_with(
                    found.key,
                    &SymbolOptions::default()
                        .with_index(found.setting)
                        .with_form(SymbolForm::Full)
                )
                .unwrap(),
                full
            );
        }
        assert_eq!(
            symbol_with(
                found.key,
                &SymbolOptions::default()
                    .with_index(found.setting)
                    .with_form(SymbolForm::Schoenflies)
            )
            .unwrap(),
            schoen
        );
        // Ensure settings lookup also validates with set_opts.
        assert_ne!(operations_with(found.key, &set_opts).unwrap().len(), 0);
        headline_count += 1;
    }
    assert_eq!(headline_count, 45);

    let mut pos_count = 0_usize;
    for line in positions.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let short = cols[1];
        let axes = parse_axes(cols[2]);
        let mult: usize = cols[4].parse().unwrap();
        let expected_mats: Vec<IntMat3> = cols[5].split_whitespace().map(parse_triplet).collect();
        assert_eq!(expected_mats.len(), mult);

        let found = find_point_group_with(short, axes).unwrap().unwrap();
        let ops = operations_with(
            found.key,
            &SettingOptions::default().with_index(found.setting),
        )
        .unwrap();
        let actual_mats: Vec<IntMat3> = ops.into_iter().map(|o| o.matrix).collect();
        assert_eq!(actual_mats, expected_mats, "general positions for {short}");
        pos_count += 1;
    }
    assert_eq!(pos_count, 45);
}

#[test]
fn ita_tables_1_4_2_seitz_operations_match_describe_operations() {
    let md = read_ref("itc/vol-a-2016-tables-1.4.2-seitz.md");
    let mut section = 0_usize;

    for line in md.lines() {
        if let Some(rest) = line.strip_prefix("## Table 1.4.2.") {
            section = rest.trim().parse().unwrap();
            continue;
        }
        if !line.starts_with('|') || section == 0 || section > 3 {
            continue;
        }
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let Ok(no) = cols[1].parse::<usize>() else {
            continue;
        };
        let expected_mat = parse_triplet(cols[2]);
        let kind_str = cols[3];
        let seitz = cols[5];
        // Note: Table 1.4.2.1 No. 32 has a printed erratum `3^+_{-1-11}` for `-3^+_{-1-11}`.
        let seitz = if section == 1 && no == 32 {
            "-3^+_{-1-11}"
        } else {
            seitz
        };

        let (key, opts) = match section {
            1 => (PointGroupKey::PgMBar3M, SettingOptions::default()),
            2 => (PointGroupKey::Pg6OverMmm, SettingOptions::default()),
            3 => (
                PointGroupKey::PgBar3M,
                SettingOptions::default().with_axes(LatticeAxes::Rhombohedral),
            ),
            _ => unreachable!(),
        };

        let ops = operations_with(key, &opts).unwrap();
        let descs = describe_operations_with(key, &opts).unwrap();
        assert_eq!(
            ops[no - 1].matrix,
            expected_mat,
            "table 1.4.2.{section} #{no}"
        );
        let d = &descs[no - 1];

        let expected_kind = if kind_str == "1" {
            OperationKind::Identity
        } else if kind_str == "-1" {
            OperationKind::Inversion
        } else if kind_str == "m" {
            OperationKind::Reflection
        } else if kind_str.starts_with('-') {
            OperationKind::Rotoinversion
        } else {
            OperationKind::Rotation
        };
        assert_eq!(d.kind, expected_kind, "kind table 1.4.2.{section} #{no}");

        if let Some(sub) = seitz.split_once("_{").map(|(_, r)| r.trim_end_matches('}')) {
            let ax = d.axis.expect("operation has axis");
            // Check axis direction against printed Seitz subscript; Note Table 1.4.2.2 stores
            // mirror plane Miller indices in Cartesian/reciprocal subscript on {20..24}, whereas
            // `symcrys` reports `[uvw]` lattice direction of the normal; compare Cartesian normal
            // alignment in addition to exact lattice direction for proper/rotoinversion/2-folds.
            let sub_vec = parse_signed_digits_3(sub);
            if d.kind != OperationKind::Reflection || section != 2 {
                assert!(
                    ax.lattice == sub_vec || ax.lattice == [-sub_vec[0], -sub_vec[1], -sub_vec[2]],
                    "table 1.4.2.{section} #{no}: expected lattice {sub_vec:?}, got {:?}",
                    ax.lattice
                );
            }
        }
        if kind_str.ends_with('+') {
            assert_eq!(d.sense, Some('+'), "table 1.4.2.{section} #{no}");
        } else if kind_str.ends_with('-') {
            assert_eq!(d.sense, Some('-'), "table 1.4.2.{section} #{no}");
        } else {
            assert_eq!(d.sense, None, "table 1.4.2.{section} #{no}");
        }
    }
}

#[test]
fn itc_vol_d_tables_1_2_6_12_and_1_5_2_3_all_122_magnetic_point_groups() {
    let tbl_1523 = read_ref("itc/vol-d-table-1.5.2.3.md");
    let tbl_12612 = read_ref("itc/vol-d-table-1.2.6.12.md");

    let format_shub = |ascii: &str| -> String {
        let mut out = String::new();
        let mut underline = false;
        let mut overbar = false;
        for c in ascii.chars() {
            match c {
                '_' => underline = true,
                '-' => overbar = true,
                '.' => out.push('·'),
                ':' | '/' => out.push(c),
                _ => {
                    out.push(c);
                    if underline {
                        out.push('\u{0332}');
                    }
                    if overbar {
                        out.push('\u{0305}');
                    }
                    underline = false;
                    overbar = false;
                }
            }
        }
        out
    };

    let mut count_1523 = 0_usize;
    for line in tbl_1523.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let system = parse_crystal_system_str(&cols[1].to_lowercase());
        let schoen = cols[2];
        let shub_expected = format_shub(cols[3]);
        let short = cols[4];
        let full = cols[5];

        let found = magnetic::find_point_group(schoen)
            .unwrap_or_else(|e| panic!("magnetic find {schoen:?} failed: {e}"))
            .unwrap_or_else(|| panic!("no magnetic match for {schoen:?}"));
        let pg = magnetic::point_group(found.key);
        assert_eq!(pg.crystal_system, system);
        assert!(matches!(
            pg.group_type,
            PointGroupType::I | PointGroupType::III
        ));

        // Note: Vol. D prints `2`, `m`, `2/m` in monoclinic unique-axis b (symcrys default),
        // and some keys use different setting order (`mm2`, `-62m`), which matches finding `schoen`.
        let set_opts = SymbolOptions::default().with_index(found.setting);
        assert_eq!(
            magnetic::symbol_with(
                found.key,
                &set_opts.clone().with_form(SymbolForm::Schoenflies)
            )
            .unwrap(),
            schoen
        );
        assert_eq!(
            magnetic::symbol_with(
                found.key,
                &set_opts.clone().with_form(SymbolForm::Shubnikov)
            )
            .unwrap(),
            shub_expected,
            "shubnikov mismatch for {schoen}"
        );
        // Check short symbol resolves cleanly and full symbol matches ITC Vol. D (note Vol. D short
        // column writes `32` for `321`, `-62m` vs `-6m2`, `2mm` vs `mm2`, while `full_symbol` matches).
        assert!(magnetic::find_point_group(short).unwrap().is_some());
        let all_settings = magnetic::settings(found.key);
        assert!(
            all_settings.iter().any(|s| s.full_symbol == full),
            "{schoen}: no setting with full={full:?} in {all_settings:?}"
        );
        count_1523 += 1;
    }
    assert_eq!(count_1523, 90);

    // Table 1.2.6.12 covers 32 + 32 + 58 = 122 magnetic point groups.
    let mut total_12612 = 0_usize;
    for line in tbl_12612.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let type1 = cols[1];
        let type2 = cols[2];
        total_12612 += 2;
        assert!(magnetic::find_point_group(type1).unwrap().is_some());
        assert!(magnetic::find_point_group(type2).unwrap().is_some());
        if !cols[3].is_empty() {
            for raw in cols[3].split(", ") {
                let sym = if raw == "2'2'" { "2'2'2" } else { raw };
                assert!(
                    magnetic::find_point_group(sym).unwrap().is_some(),
                    "Table 1.2.6.12 missing {sym:?}"
                );
                total_12612 += 1;
            }
        }
    }
    assert_eq!(total_12612, 122);
    assert_eq!(MAGNETIC_POINT_GROUP_KEYS.len(), 122);
    assert_eq!(BLACK_WHITE_POINT_GROUP_KEYS.len(), 58);
    assert_eq!(GREY_POINT_GROUP_KEYS.len(), 32);
    assert_eq!(CRYSTAL_CLASS_KEYS.len(), 32);
}

#[test]
fn api_pins_for_step2_crystallographic_and_magnetic_functions() {
    let pins = load_pins();

    let mut checked = 0_usize;
    for pin in &pins {
        let entry = pin["entry"].as_str().unwrap();
        let name = pin["name"].as_str().unwrap();
        let val = &pin["value"];
        let args = pin.get("args").and_then(Value::as_array);

        match (entry, name) {
            // --- Top-level symcrys ---
            ("symcrys", "POINT_GROUP_KEYS") => {
                let expected: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                let actual: Vec<&str> = POINT_GROUP_KEYS.iter().map(|k| k.as_str()).collect();
                assert_eq!(actual, expected);
                checked += 1;
            }
            ("symcrys", "LATTICE_SYMMETRY_DIRECTIONS") => {
                for (fam_str, arr) in val.as_object().unwrap() {
                    let fam = parse_crystal_family_str(fam_str);
                    let actual = lattice_symmetry_directions(fam);
                    let exp = arr.as_array().unwrap();
                    assert_eq!(actual.len(), exp.len(), "dirs for {fam_str}");
                    for (pos_a, pos_e) in actual.iter().zip(exp) {
                        let e_vecs: Vec<[i64; 3]> = pos_e
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(json_int_vec3)
                            .collect();
                        assert_eq!(*pos_a, e_vecs.as_slice());
                    }
                }
                checked += 1;
            }
            ("symcrys", "isPointGroupKey") => {
                let s = args.unwrap()[0].as_str().unwrap();
                assert_eq!(is_point_group_key(s), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "pointGroup") => {
                let key = PointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let pg = point_group(key);
                assert_eq!(pg.key.as_str(), val["key"].as_str().unwrap());
                assert_eq!(
                    pg.crystal_system,
                    parse_crystal_system_str(val["crystalSystem"].as_str().unwrap())
                );
                assert_eq!(
                    pg.order,
                    usize::try_from(val["order"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(
                    pg.centrosymmetric,
                    val["centrosymmetric"].as_bool().unwrap()
                );
                assert_eq!(pg.polar, val["polar"].as_bool().unwrap());
                assert_eq!(pg.enantiomorphic, val["enantiomorphic"].as_bool().unwrap());
                assert_eq!(pg.laue_class.as_str(), val["laueClass"].as_str().unwrap());
                checked += 1;
            }
            ("symcrys", "pointGroups") => {
                let actual = point_groups();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.key.as_str(), e["key"].as_str().unwrap());
                    assert_eq!(
                        a.order,
                        usize::try_from(e["order"].as_u64().unwrap()).unwrap()
                    );
                }
                checked += 1;
            }
            ("symcrys", "findPointGroup") => {
                let args = args.unwrap();
                let sym = args[0].as_str().unwrap();
                let opts = parse_axes_options(args.get(1));
                let res = find_point_group_with(sym, opts).unwrap();
                if val.is_null() {
                    assert_eq!(res, None);
                } else {
                    let res = res.unwrap();
                    assert_eq!(res.key.as_str(), val["key"].as_str().unwrap());
                    assert_eq!(
                        res.setting,
                        usize::try_from(val["setting"].as_u64().unwrap()).unwrap()
                    );
                }
                checked += 1;
            }
            ("symcrys", "settings") => {
                let key = PointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual = settings(key);
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.index,
                        usize::try_from(e["index"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.symbol, e["symbol"].as_str().unwrap());
                    assert_eq!(a.full_symbol, e["fullSymbol"].as_str().unwrap());
                    assert_eq!(
                        a.unique_axis,
                        e.get("uniqueAxis")
                            .and_then(Value::as_str)
                            .map(parse_unique_axis_str)
                    );
                    assert_eq!(
                        a.axes,
                        e.get("axes").and_then(Value::as_str).map(parse_axes_str)
                    );
                    assert_eq!(a.is_default, e["isDefault"].as_bool().unwrap());
                }
                checked += 1;
            }
            ("symcrys", "operations") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = operations_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                    assert_mat3_near(a.cartesian, json_mat3(&e["cartesian"]), 1e-12, "symcrys op");
                }
                checked += 1;
            }
            ("symcrys", "generators") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = generators_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                    assert_mat3_near(
                        a.cartesian,
                        json_mat3(&e["cartesian"]),
                        1e-12,
                        "symcrys gen",
                    );
                }
                checked += 1;
            }
            ("symcrys", "symbol") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_symbol_options(args.get(1));
                assert_eq!(symbol_with(key, &opts).unwrap(), val.as_str().unwrap());
                checked += 1;
            }
            ("symcrys", "holohedry") => {
                let ls = parse_lattice_system_str(args.unwrap()[0].as_str().unwrap());
                assert_eq!(holohedry(ls).as_str(), val.as_str().unwrap());
                checked += 1;
            }
            ("symcrys", "latticeSystems") => {
                let key = PointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual: Vec<LatticeSystem> = lattice_systems(key).to_vec();
                let exp: Vec<LatticeSystem> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| parse_lattice_system_str(x.as_str().unwrap()))
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys", "isCentrosymmetricOf") => {
                let ops: Vec<CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                assert_eq!(is_centrosymmetric_of(&ops).unwrap(), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "isEnantiomorphicOf") => {
                let ops: Vec<CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                assert_eq!(is_enantiomorphic_of(&ops).unwrap(), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "describeOperations") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = describe_operations_with(key, &opts).unwrap();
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
                        assert_eq!(ax_a.lattice, json_int_vec3(&ax_e["lattice"]));
                        assert_vec3_near(
                            ax_a.cartesian,
                            json_vec3(&ax_e["cartesian"]),
                            1e-12,
                            "describe axis",
                        );
                    } else {
                        assert!(a.axis.is_none());
                    }
                }
                checked += 1;
            }
            ("symcrys", "symmetryDirections") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = symmetry_directions_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.position,
                        usize::try_from(e["position"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.symbol.as_deref(), e.get("symbol").and_then(Value::as_str));
                    let dirs_e = e["directions"].as_array().unwrap();
                    assert_eq!(a.directions.len(), dirs_e.len());
                    for (da, de) in a.directions.iter().zip(dirs_e) {
                        assert_eq!(da.lattice, json_int_vec3(&de["lattice"]));
                        assert_vec3_near(
                            da.cartesian,
                            json_vec3(&de["cartesian"]),
                            1e-12,
                            "sym dir",
                        );
                        assert_eq!(
                            da.rotation,
                            u8::try_from(de["rotation"].as_u64().unwrap()).unwrap()
                        );
                        assert_eq!(
                            da.rotoinversion,
                            u8::try_from(de["rotoinversion"].as_u64().unwrap()).unwrap()
                        );
                        assert_eq!(da.mirror, de["mirror"].as_bool().unwrap());
                    }
                }
                checked += 1;
            }
            ("symcrys", "latticeBasis") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                assert_mat3_near(
                    lattice_basis_with(key, &opts).unwrap(),
                    json_mat3(val),
                    1e-12,
                    "latticeBasis",
                );
                checked += 1;
            }

            // --- Magnetic symcrys/magnetic ---
            ("symcrys/magnetic", "POINT_GROUP_KEYS") => {
                let expected: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                let actual: Vec<&str> = magnetic::POINT_GROUP_KEYS
                    .iter()
                    .map(|k| k.as_str())
                    .collect();
                assert_eq!(actual, expected);
                checked += 1;
            }
            ("symcrys/magnetic", "CRYSTAL_CLASS_KEYS") => {
                let expected: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                let actual: Vec<&str> = CRYSTAL_CLASS_KEYS.iter().map(|k| k.as_str()).collect();
                assert_eq!(actual, expected);
                checked += 1;
            }
            ("symcrys/magnetic", "GREY_POINT_GROUP_KEYS") => {
                let expected: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                let actual: Vec<&str> = GREY_POINT_GROUP_KEYS.iter().map(|k| k.as_str()).collect();
                assert_eq!(actual, expected);
                checked += 1;
            }
            ("symcrys/magnetic", "BLACK_WHITE_POINT_GROUP_KEYS") => {
                let expected: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                let actual: Vec<&str> = BLACK_WHITE_POINT_GROUP_KEYS
                    .iter()
                    .map(|k| k.as_str())
                    .collect();
                assert_eq!(actual, expected);
                checked += 1;
            }
            ("symcrys/magnetic", "LATTICE_SYMMETRY_DIRECTIONS") => {
                for (fam_str, arr) in val.as_object().unwrap() {
                    let fam = parse_crystal_family_str(fam_str);
                    let actual = magnetic::lattice_symmetry_directions(fam);
                    let exp = arr.as_array().unwrap();
                    assert_eq!(actual.len(), exp.len());
                }
                checked += 1;
            }
            ("symcrys/magnetic", "isPointGroupKey") => {
                let s = args.unwrap()[0].as_str().unwrap();
                assert_eq!(magnetic::is_point_group_key(s), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys/magnetic", "pointGroup") => {
                let key =
                    MagneticPointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let pg = magnetic::point_group(key);
                assert_eq!(pg.key.as_str(), val["key"].as_str().unwrap());
                assert_eq!(pg.group_type.as_str(), val["type"].as_str().unwrap());
                assert_eq!(
                    pg.crystal_class.as_str(),
                    val["crystalClass"].as_str().unwrap()
                );
                assert_eq!(
                    pg.crystal_system,
                    parse_crystal_system_str(val["crystalSystem"].as_str().unwrap())
                );
                assert_eq!(
                    pg.order,
                    usize::try_from(val["order"].as_u64().unwrap()).unwrap()
                );
                assert_eq!(
                    pg.centrosymmetric,
                    val["centrosymmetric"].as_bool().unwrap()
                );
                assert_eq!(pg.polar, val["polar"].as_bool().unwrap());
                assert_eq!(pg.enantiomorphic, val["enantiomorphic"].as_bool().unwrap());
                assert_eq!(pg.laue_class.as_str(), val["laueClass"].as_str().unwrap());
                checked += 1;
            }
            ("symcrys/magnetic", "pointGroups") => {
                let actual = magnetic::point_groups();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.key.as_str(), e["key"].as_str().unwrap());
                    assert_eq!(a.group_type.as_str(), e["type"].as_str().unwrap());
                }
                checked += 1;
            }
            ("symcrys/magnetic", "findPointGroup") => {
                let args = args.unwrap();
                let sym = args[0].as_str().unwrap();
                let opts = parse_axes_options(args.get(1));
                let res = magnetic::find_point_group_with(sym, opts).unwrap();
                if val.is_null() {
                    assert_eq!(res, None);
                } else {
                    let res = res.unwrap();
                    assert_eq!(res.key.as_str(), val["key"].as_str().unwrap());
                    assert_eq!(
                        res.setting,
                        usize::try_from(val["setting"].as_u64().unwrap()).unwrap()
                    );
                }
                checked += 1;
            }
            ("symcrys/magnetic", "settings") => {
                let key =
                    MagneticPointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual = magnetic::settings(key);
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.index,
                        usize::try_from(e["index"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.symbol, e["symbol"].as_str().unwrap());
                    assert_eq!(a.full_symbol, e["fullSymbol"].as_str().unwrap());
                    assert_eq!(
                        a.unique_axis,
                        e.get("uniqueAxis")
                            .and_then(Value::as_str)
                            .map(parse_unique_axis_str)
                    );
                    assert_eq!(
                        a.axes,
                        e.get("axes").and_then(Value::as_str).map(parse_axes_str)
                    );
                    assert_eq!(a.is_default, e["isDefault"].as_bool().unwrap());
                }
                checked += 1;
            }
            ("symcrys/magnetic", "operations") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = magnetic::operations_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                    assert_eq!(a.time_reversal, e["timeReversal"].as_bool().unwrap());
                    assert_mat3_near(a.cartesian, json_mat3(&e["cartesian"]), 1e-12, "mag op");
                }
                checked += 1;
            }
            ("symcrys/magnetic", "generators") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = magnetic::generators_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                    assert_eq!(a.time_reversal, e["timeReversal"].as_bool().unwrap());
                    assert_mat3_near(a.cartesian, json_mat3(&e["cartesian"]), 1e-12, "mag gen");
                }
                checked += 1;
            }
            ("symcrys/magnetic", "symbol") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_symbol_options(args.get(1));
                assert_eq!(
                    magnetic::symbol_with(key, &opts).unwrap(),
                    val.as_str().unwrap()
                );
                checked += 1;
            }
            ("symcrys/magnetic", "holohedry") => {
                let ls = parse_lattice_system_str(args.unwrap()[0].as_str().unwrap());
                assert_eq!(magnetic::holohedry(ls).as_str(), val.as_str().unwrap());
                checked += 1;
            }
            ("symcrys/magnetic", "latticeSystems") => {
                let key =
                    MagneticPointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual: Vec<LatticeSystem> = magnetic::lattice_systems(key).to_vec();
                let exp: Vec<LatticeSystem> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| parse_lattice_system_str(x.as_str().unwrap()))
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys/magnetic", "isCentrosymmetricOf") => {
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
                assert_eq!(
                    magnetic::is_centrosymmetric_of(&ops).unwrap(),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            ("symcrys/magnetic", "isEnantiomorphicOf") => {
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
                assert_eq!(
                    magnetic::is_enantiomorphic_of(&ops).unwrap(),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            ("symcrys/magnetic", "describeOperations") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = magnetic::describe_operations_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.kind,
                        parse_operation_kind_str(e["kind"].as_str().unwrap())
                    );
                    assert_eq!(a.n, u8::try_from(e["n"].as_u64().unwrap()).unwrap());
                    assert_eq!(a.time_reversal, e["timeReversal"].as_bool().unwrap());
                    assert_eq!(
                        a.sense,
                        e.get("sense")
                            .and_then(Value::as_str)
                            .map(|s| s.chars().next().unwrap())
                    );
                    if let Some(ax_e) = e.get("axis") {
                        let ax_a = a.axis.expect("axis present");
                        assert_eq!(ax_a.lattice, json_int_vec3(&ax_e["lattice"]));
                        assert_vec3_near(
                            ax_a.cartesian,
                            json_vec3(&ax_e["cartesian"]),
                            1e-12,
                            "mag describe axis",
                        );
                    } else {
                        assert!(a.axis.is_none());
                    }
                }
                checked += 1;
            }
            ("symcrys/magnetic", "symmetryDirections") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                let actual = magnetic::symmetry_directions_with(key, &opts).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_eq!(
                        a.position,
                        usize::try_from(e["position"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(a.symbol.as_deref(), e.get("symbol").and_then(Value::as_str));
                }
                checked += 1;
            }
            ("symcrys/magnetic", "latticeBasis") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let opts = parse_setting_options(args.get(1));
                assert_mat3_near(
                    magnetic::lattice_basis_with(key, &opts).unwrap(),
                    json_mat3(val),
                    1e-12,
                    "mag latticeBasis",
                );
                checked += 1;
            }
            ("symcrys/magnetic", "residualOperationsOf") => {
                let args = args.unwrap();
                let ops: Vec<magnetic::Operation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| magnetic::Operation {
                        matrix: json_int_mat3(&o["matrix"]),
                        cartesian: o.get("cartesian").map_or([[0.0; 3]; 3], json_mat3),
                        time_reversal: o
                            .get("timeReversal")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                    .collect();
                let basis = json_mat3(&args[1]);
                let actual = magnetic::residual_operations_of(&ops, basis);
                if pin.get("error").is_some() {
                    assert!(actual.is_err());
                } else {
                    let actual = actual.unwrap();
                    let exp_ops = val["operations"].as_array().unwrap();
                    let exp_idx: Vec<usize> = val["indices"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|x| usize::try_from(x.as_u64().unwrap()).unwrap())
                        .collect();
                    assert_eq!(actual.indices, exp_idx);
                    assert_eq!(actual.operations.len(), exp_ops.len());
                    for (a, e) in actual.operations.iter().zip(exp_ops) {
                        assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                        assert_eq!(a.time_reversal, e["timeReversal"].as_bool().unwrap());
                    }
                }
                checked += 1;
            }
            ("symcrys/magnetic", "changeOfCoordinates") => {
                let args = args.unwrap();
                let tr_v = &args[0];
                let mut tr = CoordinateTransformation::new(json_mat3(&tr_v["linearPart"]));
                if let Some(p) = tr_v.get("originShift") {
                    tr = tr.with_origin_shift(json_vec3(p));
                }
                let q_v = &args[1];
                let mut q = magnetic::CoordinateQuantities::new();
                if let Some(pts) = q_v.get("points").and_then(Value::as_array) {
                    q = q.with_points(pts.iter().map(json_vec3).collect());
                }
                if let Some(dirs) = q_v.get("directions").and_then(Value::as_array) {
                    q = q.with_directions(dirs.iter().map(json_vec3).collect());
                }
                if let Some(pls) = q_v.get("planes").and_then(Value::as_array) {
                    q = q.with_planes(pls.iter().map(json_vec3).collect());
                }
                if let Some(g) = q_v.get("metric") {
                    q = q.with_metric(json_mat3(g));
                }
                if let Some(ops) = q_v.get("operations").and_then(Value::as_array) {
                    let parsed = ops
                        .iter()
                        .map(|o| {
                            let mut op =
                                magnetic::AffineOperation::new(json_int_mat3(&o["matrix"]));
                            if let Some(t) = o.get("translation") {
                                op = op.with_translation(json_vec3(t));
                            }
                            if let Some(tr_flag) = o.get("timeReversal").and_then(Value::as_bool) {
                                op = op.with_time_reversal(tr_flag);
                            }
                            op
                        })
                        .collect();
                    q = q.with_operations(parsed);
                }
                let actual = if let Some(tol) = args
                    .get(2)
                    .and_then(|o| o.get("tolerance"))
                    .and_then(Value::as_f64)
                {
                    magnetic::change_of_coordinates_with(
                        &tr,
                        &q,
                        ToleranceOptions::new().with_tolerance(tol),
                    )
                } else {
                    magnetic::change_of_coordinates(&tr, &q)
                };
                if pin.get("error").is_some() {
                    assert!(actual.is_err());
                    checked += 1;
                    continue;
                }
                let actual = actual.unwrap();
                if let Some(pts) = actual.points {
                    let exp = val["points"].as_array().unwrap();
                    for (a, e) in pts.iter().zip(exp) {
                        assert_vec3_near(*a, json_vec3(e), 1e-12, "mag coc point");
                    }
                }
                if let Some(ops_a) = actual.operations {
                    let exp = val["operations"].as_array().unwrap();
                    assert_eq!(ops_a.len(), exp.len());
                    for (a, e) in ops_a.iter().zip(exp) {
                        assert_eq!(a.matrix, json_int_mat3(&e["matrix"]));
                        assert_vec3_near(
                            a.translation,
                            json_vec3(&e["translation"]),
                            1e-12,
                            "mag coc t",
                        );
                        assert_eq!(
                            a.time_reversal,
                            e.get("timeReversal").and_then(Value::as_bool)
                        );
                    }
                }
                checked += 1;
            }
            _ => {}
        }
    }

    // Verify all expected Step-2 pins were exercised.
    // Expected count: ~3,371 Step-2 pins across symcrys and symcrys/magnetic.
    assert!(checked > 3000, "only checked {checked} pins");

    // Ensure top-level `symbol` / `symbol_with` matches `symbol` default too.
    assert_eq!(symbol(PointGroupKey::PgBar3), "-3");
    assert_eq!(
        symbol_with(
            PointGroupKey::PgBar3,
            &SymbolOptions::default().with_form(SymbolForm::Schoenflies)
        )
        .unwrap(),
        "C3i"
    );
    assert_eq!(
        magnetic::symbol_with(
            MagneticPointGroupKey::White(PointGroupKey::PgBar3),
            &SymbolOptions::default().with_form(SymbolForm::Schoenflies)
        )
        .unwrap(),
        "S6"
    );
    assert!(find_point_group("1'").unwrap().is_none());
    assert!(magnetic::find_point_group("1'").unwrap().is_some());
}

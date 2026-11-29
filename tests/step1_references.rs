//! Integration tests verifying Step 1 modules against ITA 2016 reference tables,
//! worked examples, and upstream `api.pins.json` regression pins.

#![allow(clippy::too_many_lines)]

use std::fs;
use std::path::Path;

use serde_json::Value;
use symcrys::{
    AffineOperation, BravaisLattice, Cell, CellAngles, CellCentring, CellSetting,
    CoordinateQuantities, CoordinateTransformation, CrystalSystem, IsValidCellOptions, LatticeAxes,
    LatticeParameters, Mat3, MillerValues, ORTHORHOMBIC_SETTINGS, OrthorhombicSetting,
    ToleranceOptions, UniqueAxis, Vec3, angle_between_directions, angle_between_planes,
    cell_transformation, change_of_coordinates, change_of_coordinates_with, crystal_family,
    direction_from_four_indices, direction_to_four_indices, face_normal, is_valid_cell,
    is_valid_cell_with, lattice_from_parameters, lattice_parameters, metric_tensor, miller_indices,
    plane_from_four_indices, plane_to_four_indices, reciprocal_basis, reduce_indices, zone_axis,
};

fn read_ref(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("references")
        .join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

fn parse_num(s: &str) -> f64 {
    let s = s.trim();
    if let Some((n, d)) = s.split_once('/') {
        let n: f64 = n.parse().unwrap();
        let d: f64 = d.parse().unwrap();
        n / d
    } else {
        s.parse().unwrap()
    }
}

fn parse_vec3(s: &str) -> Vec3 {
    let parts: Vec<f64> = s.split_whitespace().map(parse_num).collect();
    assert_eq!(parts.len(), 3, "expected 3 numbers in {s:?}");
    [parts[0], parts[1], parts[2]]
}

fn parse_mat3(s: &str) -> Mat3 {
    let rows: Vec<Vec3> = s.split(';').map(parse_vec3).collect();
    assert_eq!(rows.len(), 3, "expected 3 rows in {s:?}");
    [rows[0], rows[1], rows[2]]
}

fn parse_int_mat3(s: &str) -> [[i64; 3]; 3] {
    let rows: Vec<[i64; 3]> = s
        .split(';')
        .map(|row| {
            let cols: Vec<i64> = row
                .split_whitespace()
                .map(|x| x.trim().parse::<i64>().unwrap())
                .collect();
            [cols[0], cols[1], cols[2]]
        })
        .collect();
    [rows[0], rows[1], rows[2]]
}

fn assert_mat_close(actual: Mat3, expected: Mat3, tol: f64) {
    for (i, (r_act, r_exp)) in actual.iter().zip(expected.iter()).enumerate() {
        for (j, (&a, &b)) in r_act.iter().zip(r_exp.iter()).enumerate() {
            assert!(
                (a - b).abs() < tol,
                "mismatch at ({i}, {j}): got {a}, expected {b} (actual={actual:?}, expected={expected:?})"
            );
        }
    }
}

fn assert_vec_close(actual: Vec3, expected: Vec3, tol: f64) {
    for (i, (&a, &b)) in actual.iter().zip(expected.iter()).enumerate() {
        assert!(
            (a - b).abs() < tol,
            "mismatch at {i}: got {a}, expected {b} (actual={actual:?}, expected={expected:?})"
        );
    }
}

fn table_rows(markdown: &str) -> Vec<Vec<String>> {
    markdown
        .lines()
        .filter(|line| line.starts_with('|'))
        .filter(|line| {
            !line
                .trim_matches('|')
                .chars()
                .all(|c| c == '-' || c == '|' || c == ' ')
        })
        .map(|line| {
            let inner = &line[1..line.len() - 1];
            let mut cells = Vec::new();
            let mut cur = String::new();
            let mut chars = inner.chars().peekable();
            while let Some(c) = chars.next() {
                if c == '\\' && chars.peek() == Some(&'|') {
                    cur.push('|');
                    chars.next();
                } else if c == '|' {
                    cells.push(cur.trim().to_string());
                    cur.clear();
                } else {
                    cur.push(c);
                }
            }
            cells.push(cur.trim().to_string());
            cells
        })
        .collect()
}

fn section(markdown: &str, heading_prefix: &str) -> String {
    let mut lines = markdown.lines();
    let mut out = Vec::new();
    let mut in_section = false;
    for line in &mut lines {
        if line.starts_with("## ") {
            if in_section {
                break;
            }
            if line.starts_with(heading_prefix) {
                in_section = true;
            }
        }
        if in_section {
            out.push(line);
        }
    }
    assert!(!out.is_empty(), "missing section {heading_prefix:?}");
    out.join("\n")
}

fn field(sec: &str, name: &str) -> String {
    let prefix = format!("{name}: ");
    for line in sec.lines() {
        if let Some(rest) = line.strip_prefix(&prefix) {
            return rest.trim().to_string();
        }
    }
    panic!("missing field {name:?} in section");
}

#[test]
fn ita_table_1_5_1_1_all_41_rows_match_cell_transformation() {
    let raw = read_ref("itc/vol-a-2016-table-1.5.1.1.md");
    let rows = table_rows(&raw);
    let data_rows = &rows[1..];
    assert_eq!(data_rows.len(), 41);

    let mono =
        |axis: UniqueAxis, choice: u8| Cell::new().with_unique_axis(axis).with_cell_choice(choice);
    let hex = |cell: u8, reverse: bool| {
        Cell::new()
            .with_axes(LatticeAxes::Hexagonal)
            .with_cell(cell)
            .with_setting(if reverse {
                CellSetting::Reverse
            } else {
                CellSetting::Obverse
            })
    };
    let rh = Cell::new().with_axes(LatticeAxes::Rhombohedral);
    let both_mono = |from: Cell, to: Cell| -> Vec<(BravaisLattice, Cell, Cell)> {
        vec![
            (BravaisLattice::MP, from, to),
            (BravaisLattice::MS, from, to),
        ]
    };
    let cycle = |axis: UniqueAxis| -> Vec<(BravaisLattice, Cell, Cell)> {
        (1..=3)
            .flat_map(|k| both_mono(mono(axis, k), mono(axis, (k % 3) + 1)))
            .collect()
    };
    let invariant = |from: UniqueAxis, to: UniqueAxis| -> Vec<(BravaisLattice, Cell, Cell)> {
        (1..=3)
            .flat_map(|k| both_mono(mono(from, k), mono(to, k)))
            .collect()
    };
    let ortho = |s: OrthorhombicSetting| -> Vec<(BravaisLattice, Cell, Cell)> {
        [
            BravaisLattice::OP,
            BravaisLattice::OS,
            BravaisLattice::OI,
            BravaisLattice::OF,
        ]
        .into_iter()
        .map(|l| (l, Cell::new().with_setting(s), Cell::new()))
        .collect()
    };

    let meanings: Vec<Vec<(BravaisLattice, Cell, Cell)>> = vec![
        cycle(UniqueAxis::B),
        cycle(UniqueAxis::C),
        cycle(UniqueAxis::A),
        invariant(UniqueAxis::B, UniqueAxis::C),
        invariant(UniqueAxis::B, UniqueAxis::A),
        invariant(UniqueAxis::C, UniqueAxis::A),
        vec![
            (
                BravaisLattice::OI,
                Cell::new(),
                Cell::new().with_centring(CellCentring::P),
            ),
            (
                BravaisLattice::TI,
                Cell::new(),
                Cell::new().with_centring(CellCentring::P),
            ),
            (
                BravaisLattice::CI,
                Cell::new().with_centring(CellCentring::I),
                Cell::new().with_centring(CellCentring::P),
            ),
        ],
        vec![
            (
                BravaisLattice::OF,
                Cell::new(),
                Cell::new().with_centring(CellCentring::P),
            ),
            (
                BravaisLattice::CF,
                Cell::new(),
                Cell::new().with_centring(CellCentring::P),
            ),
        ],
        ortho(OrthorhombicSetting::BaMinusC),
        ortho(OrthorhombicSetting::Cab),
        ortho(OrthorhombicSetting::MinusCba),
        ortho(OrthorhombicSetting::Bca),
        ortho(OrthorhombicSetting::AMinusCb),
        vec![
            (
                BravaisLattice::TP,
                Cell::new(),
                Cell::new().with_centring(CellCentring::C).with_cell(1),
            ),
            (
                BravaisLattice::TI,
                Cell::new(),
                Cell::new().with_centring(CellCentring::F).with_cell(1),
            ),
        ],
        vec![
            (
                BravaisLattice::TP,
                Cell::new().with_centring(CellCentring::P),
                Cell::new().with_centring(CellCentring::C).with_cell(2),
            ),
            (
                BravaisLattice::TI,
                Cell::new(),
                Cell::new().with_centring(CellCentring::F).with_cell(2),
            ),
        ],
        vec![(BravaisLattice::HR, rh, Cell::new())],
        vec![(BravaisLattice::HR, rh, hex(2, false))],
        vec![(BravaisLattice::HR, rh, hex(3, false))],
        vec![(BravaisLattice::HR, rh, hex(1, true))],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_cell(2).with_setting(CellSetting::Reverse),
        )],
        vec![(BravaisLattice::HR, rh, hex(3, true))],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::C).with_cell(1),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::C).with_cell(2),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::C).with_cell(3),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::H).with_cell(1),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::H).with_cell(2),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::H).with_cell(3),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new(),
            Cell::new().with_centring(CellCentring::D).with_cell(1),
        )],
        vec![(
            BravaisLattice::HP,
            Cell::new().with_centring(CellCentring::P),
            Cell::new().with_centring(CellCentring::D).with_cell(2),
        )],
        vec![(
            BravaisLattice::HR,
            hex(1, false),
            Cell::new().with_centring(CellCentring::C).with_cell(1),
        )],
        vec![(
            BravaisLattice::HR,
            Cell::new().with_axes(LatticeAxes::Hexagonal),
            Cell::new().with_centring(CellCentring::C).with_cell(2),
        )],
        vec![(
            BravaisLattice::HR,
            Cell::new(),
            Cell::new().with_centring(CellCentring::C).with_cell(3),
        )],
        vec![(
            BravaisLattice::HR,
            Cell::new(),
            Cell::new().with_centring(CellCentring::A).with_cell(1),
        )],
        vec![(
            BravaisLattice::HR,
            Cell::new(),
            Cell::new().with_centring(CellCentring::A).with_cell(2),
        )],
        vec![(
            BravaisLattice::HR,
            Cell::new(),
            Cell::new().with_centring(CellCentring::A).with_cell(3),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::C).with_cell(1),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::C).with_cell(2),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::C).with_cell(3),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::A).with_cell(1),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::A).with_cell(2),
        )],
        vec![(
            BravaisLattice::HR,
            rh,
            Cell::new().with_centring(CellCentring::A).with_cell(3),
        )],
    ];
    assert_eq!(meanings.len(), 41);

    for (row, changes) in data_rows.iter().zip(meanings.iter()) {
        let p = parse_mat3(&row[3]);
        let q = parse_mat3(&row[4]);
        for &(lattice, from, to) in changes {
            assert_mat_close(
                cell_transformation(lattice, from, to).unwrap().linear_part,
                p,
                1e-12,
            );
            assert_mat_close(
                cell_transformation(lattice, to, from).unwrap().linear_part,
                q,
                1e-12,
            );
        }
    }

    assert_eq!(ORTHORHOMBIC_SETTINGS.len(), 6);
}

#[test]
fn ita_chapter_1_5_worked_examples_match_change_of_coordinates() {
    let raw = read_ref("itc/vol-a-2016-1.5-transformations.md");

    // 1 — F -> P
    let s1 = section(&raw, "## 1 ");
    let r1: Vec<_> = table_rows(&s1).into_iter().skip(1).collect();
    let res1 = change_of_coordinates(
        &CoordinateTransformation::new(parse_mat3(&field(&s1, "P")))
            .with_origin_shift(parse_vec3(&field(&s1, "p"))),
        &CoordinateQuantities::new().with_points(r1.iter().map(|x| parse_vec3(&x[0])).collect()),
    )
    .unwrap();
    assert_mat_close(
        res1.inverse.linear_part,
        parse_mat3(&field(&s1, "Q")),
        1e-12,
    );
    for (got, row) in res1.points.unwrap().into_iter().zip(r1.iter()) {
        assert_vec_close(got, parse_vec3(&row[1]), 1e-12);
    }

    // 2 — Zircon origin shift
    let s2 = section(&raw, "## 2 ");
    let rows2 = table_rows(&s2);
    let old_rows: Vec<_> = rows2.iter().filter(|r| r[0] != "Atom").take(3).collect();
    let new_rows: Vec<_> = rows2.iter().filter(|r| r[0] != "Atom").skip(3).collect();
    let centring = [0.5, 0.5, 0.5];
    let norm_coord = |v: Vec3| -> Vec3 {
        [
            (v[0] - (v[0] + 1e-12).floor()).rem_euclid(1.0),
            (v[1] - (v[1] + 1e-12).floor()).rem_euclid(1.0),
            (v[2] - (v[2] + 1e-12).floor()).rem_euclid(1.0),
        ]
    };
    for i in 0..3 {
        let mut pts: Vec<Vec3> = old_rows[i][1].split(';').map(parse_vec3).collect();
        let shifted: Vec<Vec3> = pts
            .iter()
            .map(|p| [p[0] + centring[0], p[1] + centring[1], p[2] + centring[2]])
            .collect();
        pts.extend(shifted);
        let res = change_of_coordinates(
            &CoordinateTransformation::new(parse_mat3(&field(&s2, "P")))
                .with_origin_shift(parse_vec3(&field(&s2, "p"))),
            &CoordinateQuantities::new().with_points(pts),
        )
        .unwrap();
        let got: Vec<Vec3> = res.points.unwrap().into_iter().map(norm_coord).collect();
        let printed: Vec<Vec3> = new_rows[i][1].split(';').map(parse_vec3).collect();
        for x in &printed {
            assert!(
                got.iter().any(|y| (y[0] - x[0]).abs() < 1e-9
                    && (y[1] - x[1]).abs() < 1e-9
                    && (y[2] - x[2]).abs() < 1e-9),
                "missing zircon coordinate {x:?}"
            );
        }
    }

    // 3 — GeTe
    let s3 = section(&raw, "## 3 ");
    let r3: Vec<_> = table_rows(&s3).into_iter().skip(1).collect();
    let res3 = change_of_coordinates(
        &CoordinateTransformation::new(parse_mat3(&field(&s3, "P")))
            .with_origin_shift(parse_vec3(&field(&s3, "p"))),
        &CoordinateQuantities::new()
            .with_metric([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
            .with_points(r3.iter().map(|x| parse_vec3(&x[1])).collect()),
    )
    .unwrap();
    assert_mat_close(
        res3.inverse.linear_part,
        parse_mat3(&field(&s3, "Q")),
        1e-12,
    );
    assert_vec_close(
        res3.inverse.origin_shift,
        parse_vec3(&field(&s3, "q")),
        1e-12,
    );
    assert_mat_close(
        res3.metric.unwrap(),
        parse_mat3("1/2 -1/4 0; -1/4 1/2 0; 0 0 3"),
        1e-12,
    );
    for (got, row) in res3.points.unwrap().into_iter().zip(r3.iter()) {
        assert_vec_close(got, parse_vec3(&row[2]), 1e-12);
    }

    // 4 — P2_1/c unique axis b -> c
    let s4 = section(&raw, "## 4 ");
    let r4 = table_rows(&s4);
    let pts4: Vec<_> = r4
        .iter()
        .filter(|r| r.len() == 2 && r[0] != "Old")
        .collect();
    let ops4: Vec<_> = r4
        .iter()
        .filter(|r| r.len() == 3 && r[0] != "No.")
        .collect();
    let parse_op = |cell: &str| -> ([[i64; 3]; 3], Vec3) {
        let (w_str, t_str) = cell.split_once('|').unwrap();
        (parse_int_mat3(w_str), parse_vec3(t_str))
    };
    let res4 = change_of_coordinates(
        &CoordinateTransformation::new(parse_mat3(&field(&s4, "P")))
            .with_origin_shift(parse_vec3(&field(&s4, "p"))),
        &CoordinateQuantities::new()
            .with_points(pts4.iter().map(|r| parse_vec3(&r[0])).collect())
            .with_planes(vec![[1.0, 2.0, 3.0], [-1.0, 0.0, 4.0]])
            .with_operations(
                ops4.iter()
                    .map(|r| {
                        let (m, t) = parse_op(&r[1]);
                        AffineOperation::new(m).with_translation(t)
                    })
                    .collect(),
            ),
    )
    .unwrap();
    assert_mat_close(
        res4.inverse.linear_part,
        parse_mat3(&field(&s4, "Q")),
        1e-12,
    );
    for (got, row) in res4.points.unwrap().into_iter().zip(pts4.iter()) {
        assert_vec_close(got, parse_vec3(&row[1]), 1e-12);
    }
    let planes4 = res4.planes.unwrap();
    assert_vec_close(planes4[0], [3.0, 1.0, 2.0], 1e-12);
    assert_vec_close(planes4[1], [4.0, -1.0, 0.0], 1e-12);
    for (got, row) in res4.operations.unwrap().into_iter().zip(ops4.iter()) {
        let (exp_m, exp_t) = parse_op(&row[2]);
        assert_eq!(got.matrix, exp_m);
        assert_vec_close(got.translation, exp_t, 1e-12);
    }

    // 5 — P2_1/c c3 -> b1
    let s5 = section(&raw, "## 5 ");
    let res5 = change_of_coordinates(
        &CoordinateTransformation::new(parse_mat3(&field(&s5, "P"))),
        &CoordinateQuantities::new(),
    )
    .unwrap();
    assert_mat_close(
        res5.inverse.linear_part,
        parse_mat3(&field(&s5, "Q")),
        1e-12,
    );

    // 6 — I4_1/amd origin choice 1 -> 2
    let s6 = section(&raw, "## 6 ");
    let ops6: Vec<_> = table_rows(&s6).into_iter().skip(1).collect();
    let res6 = change_of_coordinates(
        &CoordinateTransformation::new(parse_mat3(&field(&s6, "P")))
            .with_origin_shift(parse_vec3(&field(&s6, "p"))),
        &CoordinateQuantities::new()
            .with_operations(
                ops6.iter()
                    .map(|r| {
                        let (m, t) = parse_op(&r[1]);
                        AffineOperation::new(m).with_translation(t)
                    })
                    .collect(),
            )
            .with_points(vec![[0.1, 0.2, 0.3]]),
    )
    .unwrap();
    for (got, row) in res6.operations.unwrap().into_iter().zip(ops6.iter()) {
        let (exp_m, exp_t) = parse_op(&row[2]);
        assert_eq!(got.matrix, exp_m);
        assert_vec_close(got.translation, exp_t, 1e-12);
    }
    assert_vec_close(res6.points.unwrap()[0], [0.1, 0.45, 0.175], 1e-12);
}

#[test]
fn api_pins_for_step1_functions_match_rust_implementations() {
    let pins_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pins/api.pins.json");
    let raw = fs::read_to_string(pins_path).unwrap();
    let doc: Value = serde_json::from_str(&raw).unwrap();
    let pins = doc["pins"].as_array().unwrap();

    let as_vec3 = |v: &Value| -> Vec3 {
        let arr = v.as_array().unwrap();
        [
            arr[0].as_f64().unwrap(),
            arr[1].as_f64().unwrap(),
            arr[2].as_f64().unwrap(),
        ]
    };
    let as_int_vec3 = |v: &Value| -> [i64; 3] {
        let arr = v.as_array().unwrap();
        [
            arr[0].as_i64().unwrap(),
            arr[1].as_i64().unwrap(),
            arr[2].as_i64().unwrap(),
        ]
    };
    let as_mat3 = |v: &Value| -> Mat3 {
        let arr = v.as_array().unwrap();
        [as_vec3(&arr[0]), as_vec3(&arr[1]), as_vec3(&arr[2])]
    };

    let mut checked = 0usize;
    for pin in pins {
        if pin["entry"] != "symcrys" {
            continue;
        }
        let name = pin["name"].as_str().unwrap();
        let args = pin["args"].as_array();
        let val = &pin["value"];
        match name {
            "crystalFamily" => {
                let sys: CrystalSystem = args.unwrap()[0].as_str().unwrap().parse().unwrap();
                assert_eq!(crystal_family(sys).as_str(), val.as_str().unwrap());
                checked += 1;
            }
            "isValidCell" => {
                let a = args.unwrap();
                let obj = &a[0];
                let angles = CellAngles::new(
                    obj["alpha"].as_f64().unwrap(),
                    obj["beta"].as_f64().unwrap(),
                    obj["gamma"].as_f64().unwrap(),
                );
                let got = if let Some(ratio) = a
                    .get(1)
                    .and_then(|o| o.get("minVolumeRatio"))
                    .and_then(Value::as_f64)
                {
                    is_valid_cell_with(
                        angles,
                        IsValidCellOptions::new().with_min_volume_ratio(ratio),
                    )
                    .unwrap()
                } else {
                    is_valid_cell(angles).unwrap()
                };
                assert_eq!(got, val.as_bool().unwrap());
                checked += 1;
            }
            "latticeFromParameters" => {
                let obj = &args.unwrap()[0];
                let params = LatticeParameters {
                    a: obj["a"].as_f64().unwrap(),
                    b: obj["b"].as_f64().unwrap(),
                    c: obj["c"].as_f64().unwrap(),
                    alpha: obj["alpha"].as_f64().unwrap(),
                    beta: obj["beta"].as_f64().unwrap(),
                    gamma: obj["gamma"].as_f64().unwrap(),
                };
                assert_mat_close(
                    lattice_from_parameters(params).unwrap(),
                    as_mat3(val),
                    1e-12,
                );
                checked += 1;
            }
            "latticeParameters" => {
                let basis = as_mat3(&args.unwrap()[0]);
                let got = lattice_parameters(basis).unwrap();
                assert!((got.a - val["a"].as_f64().unwrap()).abs() < 1e-12);
                assert!((got.b - val["b"].as_f64().unwrap()).abs() < 1e-12);
                assert!((got.c - val["c"].as_f64().unwrap()).abs() < 1e-12);
                assert!((got.alpha - val["alpha"].as_f64().unwrap()).abs() < 1e-12);
                assert!((got.beta - val["beta"].as_f64().unwrap()).abs() < 1e-12);
                assert!((got.gamma - val["gamma"].as_f64().unwrap()).abs() < 1e-12);
                checked += 1;
            }
            "metricTensor" => {
                let basis = as_mat3(&args.unwrap()[0]);
                if pin.get("error").is_some() {
                    assert!(metric_tensor(basis).is_err());
                } else {
                    assert_mat_close(metric_tensor(basis).unwrap(), as_mat3(val), 1e-12);
                }
                checked += 1;
            }
            "reciprocalBasis" => {
                let basis = as_mat3(&args.unwrap()[0]);
                assert_mat_close(reciprocal_basis(basis).unwrap(), as_mat3(val), 1e-12);
                checked += 1;
            }
            "angleBetweenDirections" => {
                let a = args.unwrap();
                let got = angle_between_directions(as_mat3(&a[0]), as_vec3(&a[1]), as_vec3(&a[2]))
                    .unwrap();
                assert!((got - val.as_f64().unwrap()).abs() < 1e-12);
                checked += 1;
            }
            "angleBetweenPlanes" => {
                let a = args.unwrap();
                let got =
                    angle_between_planes(as_mat3(&a[0]), as_vec3(&a[1]), as_vec3(&a[2])).unwrap();
                assert!((got - val.as_f64().unwrap()).abs() < 1e-12);
                checked += 1;
            }
            "faceNormal" => {
                let a = args.unwrap();
                assert_vec_close(
                    face_normal(as_mat3(&a[0]), as_vec3(&a[1])).unwrap(),
                    as_vec3(val),
                    1e-12,
                );
                checked += 1;
            }
            "reduceIndices" => {
                let list: Vec<i64> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_i64().unwrap())
                    .collect();
                let exp: Vec<i64> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_i64().unwrap())
                    .collect();
                assert_eq!(reduce_indices(&list).unwrap(), exp);
                checked += 1;
            }
            "planeToFourIndices" => {
                let got = plane_to_four_indices(as_int_vec3(&args.unwrap()[0])).unwrap();
                let exp: Vec<i64> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_i64().unwrap())
                    .collect();
                assert_eq!(got.to_vec(), exp);
                checked += 1;
            }
            "planeFromFourIndices" => {
                let arr = args.unwrap()[0].as_array().unwrap();
                let got = plane_from_four_indices([
                    arr[0].as_i64().unwrap(),
                    arr[1].as_i64().unwrap(),
                    arr[2].as_i64().unwrap(),
                    arr[3].as_i64().unwrap(),
                ])
                .unwrap();
                assert_eq!(got, as_int_vec3(val));
                checked += 1;
            }
            "directionToFourIndices" => {
                let got = direction_to_four_indices(as_int_vec3(&args.unwrap()[0])).unwrap();
                let exp: Vec<i64> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_i64().unwrap())
                    .collect();
                assert_eq!(got.to_vec(), exp);
                checked += 1;
            }
            "directionFromFourIndices" => {
                let arr = args.unwrap()[0].as_array().unwrap();
                let got = direction_from_four_indices([
                    arr[0].as_i64().unwrap(),
                    arr[1].as_i64().unwrap(),
                    arr[2].as_i64().unwrap(),
                    arr[3].as_i64().unwrap(),
                ])
                .unwrap();
                assert_eq!(got, as_int_vec3(val));
                checked += 1;
            }
            "zoneAxis" => {
                let a = args.unwrap();
                let got = zone_axis(as_int_vec3(&a[0]), as_int_vec3(&a[1])).unwrap();
                if val.is_null() {
                    assert_eq!(got, None);
                } else {
                    assert_eq!(got, Some(as_int_vec3(val)));
                }
                checked += 1;
            }
            "millerIndices" => {
                let a = args.unwrap();
                let obj = a[1].as_object().unwrap();
                let mut mv = MillerValues::new();
                if let Some(h) = obj.get("h").and_then(Value::as_i64) {
                    mv = mv.with_h(h);
                }
                if let Some(k) = obj.get("k").and_then(Value::as_i64) {
                    mv = mv.with_k(k);
                }
                if let Some(l) = obj.get("l").and_then(Value::as_i64) {
                    mv = mv.with_l(l);
                }
                assert_eq!(
                    miller_indices(a[0].as_str().unwrap(), mv).unwrap(),
                    as_int_vec3(val)
                );
                checked += 1;
            }
            "cellTransformation" => {
                let a = args.unwrap();
                let lat: BravaisLattice = a[0].as_str().unwrap().parse().unwrap();
                let parse_cell = |v: &Value| -> Cell {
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
                    if let Some(s) = obj.get("setting").and_then(Value::as_str) {
                        c = c.with_setting(s.parse::<CellSetting>().unwrap());
                    }
                    if let Some(cen) = obj.get("centring").and_then(Value::as_str) {
                        c = c.with_centring(cen.parse().unwrap());
                    }
                    if let Some(idx) = obj.get("cell").and_then(Value::as_u64) {
                        c = c.with_cell(u8::try_from(idx).unwrap());
                    }
                    c
                };
                let got = cell_transformation(lat, parse_cell(&a[1]), parse_cell(&a[2])).unwrap();
                assert_mat_close(got.linear_part, as_mat3(&val["linearPart"]), 1e-12);
                checked += 1;
            }
            "changeOfCoordinates" => {
                let a = args.unwrap();
                let mut tr = CoordinateTransformation::new(as_mat3(&a[0]["linearPart"]));
                if let Some(shift) = a[0].get("originShift") {
                    tr = tr.with_origin_shift(as_vec3(shift));
                }
                let q_obj = a[1].as_object().unwrap();
                let mut q = CoordinateQuantities::new();
                if let Some(pts) = q_obj.get("points").and_then(Value::as_array) {
                    q = q.with_points(pts.iter().map(as_vec3).collect());
                }
                if let Some(dirs) = q_obj.get("directions").and_then(Value::as_array) {
                    q = q.with_directions(dirs.iter().map(as_vec3).collect());
                }
                if let Some(pls) = q_obj.get("planes").and_then(Value::as_array) {
                    q = q.with_planes(pls.iter().map(as_vec3).collect());
                }
                if let Some(met) = q_obj.get("metric") {
                    q = q.with_metric(as_mat3(met));
                }
                if let Some(ops) = q_obj.get("operations").and_then(Value::as_array) {
                    let parsed_ops = ops
                        .iter()
                        .map(|op| {
                            let rows = op["matrix"].as_array().unwrap();
                            let im = [
                                as_int_vec3(&rows[0]),
                                as_int_vec3(&rows[1]),
                                as_int_vec3(&rows[2]),
                            ];
                            let mut aop = AffineOperation::new(im);
                            if let Some(t) = op.get("translation") {
                                aop = aop.with_translation(as_vec3(t));
                            }
                            aop
                        })
                        .collect();
                    q = q.with_operations(parsed_ops);
                }
                let got = if let Some(tol) = a
                    .get(2)
                    .and_then(|o| o.get("tolerance"))
                    .and_then(Value::as_f64)
                {
                    change_of_coordinates_with(&tr, &q, ToleranceOptions::new().with_tolerance(tol))
                } else {
                    change_of_coordinates(&tr, &q)
                };
                if pin.get("error").is_some() {
                    assert!(got.is_err());
                    checked += 1;
                    continue;
                }
                let got = got.unwrap();
                assert_mat_close(
                    got.inverse.linear_part,
                    as_mat3(&val["inverse"]["linearPart"]),
                    1e-11,
                );
                assert_vec_close(
                    got.inverse.origin_shift,
                    as_vec3(&val["inverse"]["originShift"]),
                    1e-11,
                );
                if let Some(exp_pts) = val.get("points").and_then(Value::as_array) {
                    let pts = got.points.unwrap();
                    assert_eq!(pts.len(), exp_pts.len());
                    for (p, e) in pts.iter().zip(exp_pts.iter()) {
                        assert_vec_close(*p, as_vec3(e), 1e-11);
                    }
                }
                if let Some(exp_dirs) = val.get("directions").and_then(Value::as_array) {
                    let dirs = got.directions.unwrap();
                    assert_eq!(dirs.len(), exp_dirs.len());
                    for (d, e) in dirs.iter().zip(exp_dirs.iter()) {
                        assert_vec_close(*d, as_vec3(e), 1e-11);
                    }
                }
                if let Some(exp_pls) = val.get("planes").and_then(Value::as_array) {
                    let pls = got.planes.unwrap();
                    assert_eq!(pls.len(), exp_pls.len());
                    for (p, e) in pls.iter().zip(exp_pls.iter()) {
                        assert_vec_close(*p, as_vec3(e), 1e-11);
                    }
                }
                if let Some(exp_met) = val.get("metric") {
                    assert_mat_close(got.metric.unwrap(), as_mat3(exp_met), 1e-11);
                }
                if let Some(exp_ops) = val.get("operations").and_then(Value::as_array) {
                    let ops = got.operations.unwrap();
                    assert_eq!(ops.len(), exp_ops.len());
                    for (o, e) in ops.iter().zip(exp_ops.iter()) {
                        let rows = e["matrix"].as_array().unwrap();
                        let exp_m = [
                            as_int_vec3(&rows[0]),
                            as_int_vec3(&rows[1]),
                            as_int_vec3(&rows[2]),
                        ];
                        assert_eq!(o.matrix, exp_m);
                        assert_vec_close(o.translation, as_vec3(&e["translation"]), 1e-11);
                    }
                }
                checked += 1;
            }
            _ => {}
        }
    }
    assert!(
        checked >= 15,
        "expected at least 15 Step-1 API pins, checked {checked}"
    );
}

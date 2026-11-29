//! Integration tests verifying Step 4 tensor modules against ITC Vol. A/D reference tables,
//! `#313` overflow edge cases, Voigt round-trips, and all Step-4 pins in `tests/pins/api.pins.json`.

#![allow(clippy::too_many_lines)]

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use serde_json::Value;
use symcrys::magnetic::{
    self, MAGNETIC_POINT_GROUP_KEYS, MagneticPointGroupKey, TensorPropertyName as MagProp,
    TensorSpec as MagSpec, TimeParity,
};
use symcrys::{
    AxesOptions, CartesianOperation, ErrorKind, IntrinsicSymmetry, LatticeAxes, Mat3,
    PointGroupKey, RotationInput, SettingOptions, TENSOR_PROPERTIES, TENSOR_PROPERTY_NAMES,
    TensorForm, TensorInput, TensorKind, TensorPropertyName, TensorSpec, ToleranceOptions,
    UniqueAxis, VoigtArray, VoigtFactor, VoigtOptions, allowed_properties, allowed_properties_of,
    allows_property, allows_property_of_with, crystal_forms_with, find_point_group_with,
    from_voigt_with, point_group, rotate_tensor, rotate_tensors, tensor_form, tensor_form_of,
    tensor_form_with, tensor_property, to_voigt_with,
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

fn assert_slice_near(actual: &[f64], expected: &[f64], tol: f64, ctx: &str) {
    assert_eq!(actual.len(), expected.len(), "{ctx} len mismatch");
    for (i, (&a, &e)) in actual.iter().zip(expected).enumerate() {
        assert_near(a, e, tol, &format!("{ctx}[{i}]"));
    }
}

fn json_vec(v: &Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect()
}

fn json_usize_vec(v: &Value) -> Vec<usize> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| usize::try_from(x.as_u64().unwrap()).unwrap())
        .collect()
}

fn json_mat3(v: &Value) -> Mat3 {
    let r = v.as_array().unwrap();
    let v3 = |row: &Value| -> [f64; 3] {
        let a = row.as_array().unwrap();
        [
            a[0].as_f64().unwrap(),
            a[1].as_f64().unwrap(),
            a[2].as_f64().unwrap(),
        ]
    };
    [v3(&r[0]), v3(&r[1]), v3(&r[2])]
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

fn parse_kind_str(s: &str) -> TensorKind {
    match s {
        "polar" => TensorKind::Polar,
        "axial" => TensorKind::Axial,
        other => panic!("unknown kind: {other}"),
    }
}

fn parse_time_parity_str(s: &str) -> TimeParity {
    match s {
        "even" => TimeParity::Even,
        "odd" => TimeParity::Odd,
        other => panic!("unknown time parity: {other}"),
    }
}

fn parse_intrinsic_str(s: &str) -> IntrinsicSymmetry {
    match s {
        "none" => IntrinsicSymmetry::None,
        "symmetric-first-pair" => IntrinsicSymmetry::SymmetricFirstPair,
        "symmetric-last-pair" => IntrinsicSymmetry::SymmetricLastPair,
        "symmetric-pairs" => IntrinsicSymmetry::SymmetricPairs,
        "symmetric-pairs-exchangeable" => IntrinsicSymmetry::SymmetricPairsExchangeable,
        "antisymmetric" => IntrinsicSymmetry::Antisymmetric,
        "totally-symmetric" => IntrinsicSymmetry::TotallySymmetric,
        other => panic!("unknown intrinsic: {other}"),
    }
}

fn parse_class_tensor_input(v: &Value) -> TensorInput {
    if let Some(s) = v.as_str() {
        TensorInput::Property(TensorPropertyName::from_str(s).unwrap())
    } else {
        let rank = u8::try_from(v["rank"].as_u64().unwrap()).unwrap();
        let kind = parse_kind_str(v["kind"].as_str().unwrap());
        let intrinsic = parse_intrinsic_str(v["intrinsic"].as_str().unwrap());
        TensorInput::Spec(TensorSpec::new(rank, kind).with_intrinsic(intrinsic))
    }
}

fn parse_magnetic_tensor_input(v: &Value) -> magnetic::TensorInput {
    if let Some(s) = v.as_str() {
        magnetic::TensorInput::Property(MagProp::from_str(s).unwrap())
    } else {
        let rank = u8::try_from(v["rank"].as_u64().unwrap()).unwrap();
        let kind = parse_kind_str(v["kind"].as_str().unwrap());
        let tp = parse_time_parity_str(v["timeParity"].as_str().unwrap());
        let intrinsic = parse_intrinsic_str(v["intrinsic"].as_str().unwrap());
        magnetic::TensorInput::Spec(MagSpec::new(rank, kind, tp).with_intrinsic(intrinsic))
    }
}

fn parse_voigt_options(v: Option<&Value>) -> VoigtOptions {
    let mut opts = VoigtOptions::new();
    let Some(obj) = v.and_then(Value::as_object) else {
        return opts;
    };
    if let Some(facs) = obj.get("factors").and_then(Value::as_array) {
        let list = facs
            .iter()
            .map(|x| match x.as_u64().unwrap() {
                1 => VoigtFactor::One,
                2 => VoigtFactor::Two,
                other => panic!("bad factor {other}"),
            })
            .collect();
        opts = opts.with_factors(list);
    }
    if let Some(tol) = obj.get("tolerance").and_then(Value::as_f64) {
        opts = opts.with_tolerance(tol);
    }
    opts
}

fn parse_voigt_value(v: &Value) -> VoigtArray {
    let arr = v.as_array().unwrap();
    if arr.len() == 6 && arr[0].is_number() {
        let mut out = [0.0; 6];
        for (i, x) in arr.iter().enumerate() {
            out[i] = x.as_f64().unwrap();
        }
        VoigtArray::Rank2(out)
    } else if arr.len() == 3 {
        let mut out = [[0.0; 6]; 3];
        for (i, r) in arr.iter().enumerate() {
            for (j, x) in r.as_array().unwrap().iter().enumerate() {
                out[i][j] = x.as_f64().unwrap();
            }
        }
        VoigtArray::Rank3Last(out)
    } else if arr.len() == 6 && arr[0].as_array().unwrap().len() == 3 {
        let mut out = [[0.0; 3]; 6];
        for (i, r) in arr.iter().enumerate() {
            for (j, x) in r.as_array().unwrap().iter().enumerate() {
                out[i][j] = x.as_f64().unwrap();
            }
        }
        VoigtArray::Rank3First(out)
    } else {
        let mut out = [[0.0; 6]; 6];
        for (i, r) in arr.iter().enumerate() {
            for (j, x) in r.as_array().unwrap().iter().enumerate() {
                out[i][j] = x.as_f64().unwrap();
            }
        }
        VoigtArray::Rank4(out)
    }
}

fn assert_voigt_near(actual: &VoigtArray, expected: &VoigtArray, tol: f64, ctx: &str) {
    match (actual, expected) {
        (VoigtArray::Rank2(a), VoigtArray::Rank2(e)) => assert_slice_near(a, e, tol, ctx),
        (VoigtArray::Rank3Last(a), VoigtArray::Rank3Last(e)) => {
            for i in 0..3 {
                assert_slice_near(&a[i], &e[i], tol, &format!("{ctx}[{i}]"));
            }
        }
        (VoigtArray::Rank3First(a), VoigtArray::Rank3First(e)) => {
            for i in 0..6 {
                assert_slice_near(&a[i], &e[i], tol, &format!("{ctx}[{i}]"));
            }
        }
        (VoigtArray::Rank4(a), VoigtArray::Rank4(e)) => {
            for i in 0..6 {
                assert_slice_near(&a[i], &e[i], tol, &format!("{ctx}[{i}]"));
            }
        }
        _ => panic!("{ctx}: Voigt shape mismatch"),
    }
}

fn assert_tensor_form_matches_pin(actual: &TensorForm, val: &Value, ctx: &str) {
    assert_eq!(
        actual.rank,
        u8::try_from(val["rank"].as_u64().unwrap()).unwrap(),
        "{ctx} rank"
    );
    let exp_basis = val["basis"].as_array().unwrap();
    assert_eq!(actual.basis.len(), exp_basis.len(), "{ctx} basis len");
    for (i, (a, e)) in actual.basis.iter().zip(exp_basis).enumerate() {
        assert_slice_near(a, &json_vec(e), 1e-11, &format!("{ctx}.basis[{i}]"));
    }
    let exp_params = val["parameters"].as_array().unwrap();
    assert_eq!(
        actual.parameters.len(),
        exp_params.len(),
        "{ctx} params len"
    );
    for (a, e) in actual.parameters.iter().zip(exp_params) {
        assert_eq!(*a, json_usize_vec(e), "{ctx} param");
    }
    let exp_rels = val["relations"].as_array().unwrap();
    assert_eq!(
        actual.relations.len(),
        exp_rels.len(),
        "{ctx} relations len"
    );
    for (i, (a, e)) in actual.relations.iter().zip(exp_rels).enumerate() {
        assert_slice_near(a, &json_vec(e), 1e-11, &format!("{ctx}.rel[{i}]"));
    }
    assert_near(
        actual.largest_coefficient,
        val["largestCoefficient"].as_f64().unwrap(),
        1e-11,
        &format!("{ctx}.largestCoefficient"),
    );
}

#[test]
fn ita_table_3_2_2_1_crystal_classes_properties_and_counts() {
    let md = read_ref("itc/vol-a-table-3.2.2.1.md");

    let parse_cell = |cell: &str| -> (bool, Option<usize>) {
        if cell == "-" {
            (false, None)
        } else {
            let open = cell.find('(').unwrap();
            let close = cell.find(')').unwrap();
            let n: usize = cell[open + 1..close].parse().unwrap();
            (true, Some(n))
        }
    };

    let mut checked_groups = 0_usize;
    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let sym = cols[3];
        if sym.contains("235") || sym.contains("2inf") {
            continue;
        }
        let matched = find_point_group_with(sym, AxesOptions::default())
            .unwrap()
            .unwrap();
        let key = matched.key;

        let (pyro, pyro_n) = parse_cell(cols[4]);
        let (piezo, piezo_n) = parse_cell(cols[5]);
        let enant = cols[6] == "+";
        let (opt, opt_n) = parse_cell(cols[7]);

        assert_eq!(
            allows_property(key, TensorPropertyName::Pyroelectric),
            pyro,
            "{key} pyro"
        );
        assert_eq!(
            allows_property(key, TensorPropertyName::Piezoelectric),
            piezo,
            "{key} piezo"
        );
        assert_eq!(point_group(key).enantiomorphic, enant, "{key} enant");
        assert_eq!(
            allows_property(key, TensorPropertyName::Gyrotropic),
            opt,
            "{key} gyrotropic"
        );

        let opts = SettingOptions::default().with_index(matched.setting);
        assert_eq!(
            tensor_form_with(key, TensorPropertyName::Pyroelectric, &opts)
                .unwrap()
                .basis
                .len(),
            pyro_n.unwrap_or(0)
        );
        assert_eq!(
            tensor_form_with(key, TensorPropertyName::Piezoelectric, &opts)
                .unwrap()
                .basis
                .len(),
            piezo_n.unwrap_or(0)
        );
        assert_eq!(
            tensor_form_with(key, TensorPropertyName::Gyrotropic, &opts)
                .unwrap()
                .basis
                .len(),
            opt_n.unwrap_or(0)
        );
        checked_groups += 1;
    }
    assert_eq!(checked_groups, 21);

    // Printed totals across the 32 classes: 10 pyroelectric, 20 piezoelectric, 11 enantiomorphic,
    // 15 optically active.
    assert_eq!(
        symcrys::POINT_GROUP_KEYS
            .iter()
            .filter(|&&k| allows_property(k, TensorPropertyName::Pyroelectric))
            .count(),
        10
    );
    assert_eq!(
        symcrys::POINT_GROUP_KEYS
            .iter()
            .filter(|&&k| allows_property(k, TensorPropertyName::Piezoelectric))
            .count(),
        20
    );
    assert_eq!(
        symcrys::POINT_GROUP_KEYS
            .iter()
            .filter(|&&k| point_group(k).enantiomorphic)
            .count(),
        11
    );
    assert_eq!(
        symcrys::POINT_GROUP_KEYS
            .iter()
            .filter(|&&k| allows_property(k, TensorPropertyName::Gyrotropic))
            .count(),
        15
    );
}

#[test]
fn itc_vol_d_table_1_1_4_10_6_rank4_independent_component_counts() {
    let md = read_ref("itc/vol-d-table-1.1.4.10.6-rank-4-counts.md");
    let spec_p =
        TensorSpec::new(4, TensorKind::Polar).with_intrinsic(IntrinsicSymmetry::SymmetricPairs);
    let spec_c = TensorSpec::new(4, TensorKind::Polar)
        .with_intrinsic(IntrinsicSymmetry::SymmetricPairsExchangeable);

    for line in md.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols[1].contains("1.1.4.10.6.8") {
            continue;
        }
        let count_p: usize = cols[3].parse().unwrap();
        let count_c: usize = cols[4].parse().unwrap();
        let groups_str = cols[2];
        for raw_sym in groups_str.split(", ") {
            let sym = match raw_sym {
                "4/mm" => "4/mmm",
                "6/mm" => "6/mmm",
                "3m" if cols[1].contains("1.1.4.10.6.7") => "m-3",
                other => other,
            };
            let key = find_point_group_with(sym, AxesOptions::default())
                .unwrap()
                .unwrap()
                .key;
            assert_eq!(
                tensor_form(key, spec_p).unwrap().basis.len(),
                count_p,
                "{key} count_p"
            );
            assert_eq!(
                tensor_form(key, spec_c).unwrap().basis.len(),
                count_c,
                "{key} count_c"
            );
        }
    }
}

#[test]
fn itc_vol_d_magnetic_property_tables_1_5_2_4_and_1_5_7_1_and_1_5_8_1() {
    let md_ferro = read_ref("itc/vol-d-table-1.5.2.4.md");
    let md_piezomag = read_ref("itc/vol-d-table-1.5.7.1.md");
    let md_magel = read_ref("itc/vol-d-table-1.5.8.1.md");

    let mut expected_ferro = HashSet::new();
    for line in md_ferro.lines().filter(|l| l.starts_with('|')).skip(2) {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        let schoen = cols[2].split(" = ").next().unwrap();
        let key = magnetic::find_point_group(schoen).unwrap().unwrap().key;
        expected_ferro.insert(key);
    }
    assert_eq!(expected_ferro.len(), 31);

    let actual_ferro: HashSet<MagneticPointGroupKey> = MAGNETIC_POINT_GROUP_KEYS
        .iter()
        .copied()
        .filter(|&k| magnetic::allows_property(k, MagProp::Ferromagnetic))
        .collect();
    assert_eq!(actual_ferro, expected_ferro);

    let mut expected_piezomag = HashSet::new();
    for line in md_piezomag
        .lines()
        .take_while(|l| !l.starts_with("## Matrices"))
        .filter(|l| l.starts_with('|'))
        .skip(2)
    {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() < 4 || cols[1].parse::<usize>().is_err() {
            continue;
        }
        let schoen = cols[2];
        expected_piezomag.insert(magnetic::find_point_group(schoen).unwrap().unwrap().key);
    }
    assert_eq!(expected_piezomag.len(), 66);
    let actual_piezomag: HashSet<MagneticPointGroupKey> = MAGNETIC_POINT_GROUP_KEYS
        .iter()
        .copied()
        .filter(|&k| magnetic::allows_property(k, MagProp::Piezomagnetic))
        .collect();
    assert_eq!(actual_piezomag, expected_piezomag);

    let mut expected_magel = HashSet::new();
    for line in md_magel
        .lines()
        .take_while(|l| !l.starts_with("## Matrices"))
        .filter(|l| l.starts_with('|'))
        .skip(2)
    {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() < 4 || cols[1].parse::<usize>().is_err() {
            continue;
        }
        let schoen = cols[2];
        expected_magel.insert(magnetic::find_point_group(schoen).unwrap().unwrap().key);
    }
    assert_eq!(expected_magel.len(), 58);
    let actual_magel: HashSet<MagneticPointGroupKey> = MAGNETIC_POINT_GROUP_KEYS
        .iter()
        .copied()
        .filter(|&k| magnetic::allows_property(k, MagProp::Magnetoelectric))
        .collect();
    assert_eq!(actual_magel, expected_magel);

    // Footnote 3: the 31 groups with non-symmetric magnetoelectric tensor coincide with those
    // admitting ferrotoroidic order.
    let ferrotoroidic: Vec<MagneticPointGroupKey> = MAGNETIC_POINT_GROUP_KEYS
        .iter()
        .copied()
        .filter(|&k| magnetic::allows_property(k, MagProp::Ferrotoroidic))
        .collect();
    assert_eq!(ferrotoroidic.len(), 31);
}

#[test]
fn representable_overflow_and_voigt_round_trip_checks() {
    // #313: overflow in rotate_tensor, rotate_tensors, and to_voigt returns ArithmeticOverflow.
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let r45 = [[c, -c, 0.0], [c, c, 0.0], [0.0, 0.0, 1.0]];
    let big_v = [1.7e308, 1.7e308, 0.0];
    assert_eq!(
        rotate_tensor(&big_v, r45, TensorPropertyName::Pyroelectric)
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );
    assert_eq!(
        rotate_tensors(&[big_v.to_vec()], r45, TensorPropertyName::Pyroelectric)
            .unwrap_err()
            .kind(),
        ErrorKind::ArithmeticOverflow
    );

    let big_sym = [0.0, 1e308, 0.0, 1e308, 0.0, 0.0, 0.0, 0.0, 0.0];
    let spec2 =
        TensorSpec::new(2, TensorKind::Polar).with_intrinsic(IntrinsicSymmetry::SymmetricLastPair);
    assert_eq!(
        to_voigt_with(
            &big_sym,
            spec2,
            &VoigtOptions::new().with_factors(vec![VoigtFactor::Two])
        )
        .unwrap_err()
        .kind(),
        ErrorKind::ArithmeticOverflow
    );

    // Piezomagnetic defaults to factor [2] in magnetic API; piezoelectric requires explicit factors.
    let pm = [0.0; 27];
    assert!(magnetic::to_voigt(&pm, MagProp::Piezomagnetic).is_ok());
    assert_eq!(
        symcrys::to_voigt(&pm, TensorPropertyName::Piezoelectric)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );

    // Confirm crystal_forms consistency with Step 3 remains intact.
    assert_eq!(
        crystal_forms_with(PointGroupKey::Pg1, &SettingOptions::default())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn tensor_rank_is_checked_before_component_arithmetic() {
    use symcrys::IDENTITY;

    let invalid = TensorSpec::new(u8::MAX, TensorKind::Polar);
    for error in [
        tensor_form(PointGroupKey::Pg1, invalid).unwrap_err(),
        rotate_tensor(&[], IDENTITY, invalid).unwrap_err(),
        symcrys::to_voigt(&[], invalid).unwrap_err(),
        symcrys::from_voigt(&VoigtArray::Rank2([0.0; 6]), invalid).unwrap_err(),
    ] {
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert_eq!(error.message(), "Tensor rank must be 0 to 4, not 255");
    }

    let scalar = TensorSpec::new(0, TensorKind::Polar);
    assert_eq!(rotate_tensor(&[2.0], IDENTITY, scalar).unwrap(), vec![2.0]);
    assert_eq!(tensor_form(PointGroupKey::Pg1, scalar).unwrap().rank, 0);

    let asymmetric_scalar = scalar.with_intrinsic(IntrinsicSymmetry::SymmetricPairs);
    assert_eq!(
        tensor_form(PointGroupKey::Pg1, asymmetric_scalar)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );
}

#[test]
fn api_pins_for_step4_crystallographic_and_magnetic_tensors() {
    let pins = load_pins();
    let mut checked = 0_usize;

    for pin in &pins {
        let entry = pin["entry"].as_str().unwrap();
        let name = pin["name"].as_str().unwrap();
        let val = &pin["value"];
        let args = pin.get("args").and_then(Value::as_array);

        match (entry, name) {
            ("symcrys", "TENSOR_PROPERTIES") => {
                let obj = val.as_object().unwrap();
                assert_eq!(obj.len(), TENSOR_PROPERTIES.len());
                for &k in &TENSOR_PROPERTY_NAMES {
                    let p = tensor_property(k);
                    let e = &obj[k.as_str()];
                    assert_eq!(p.description, e["description"].as_str().unwrap());
                    assert_eq!(
                        p.spec.rank,
                        u8::try_from(e["spec"]["rank"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(
                        p.spec.kind,
                        parse_kind_str(e["spec"]["kind"].as_str().unwrap())
                    );
                    assert_eq!(
                        p.spec.intrinsic,
                        parse_intrinsic_str(e["spec"]["intrinsic"].as_str().unwrap())
                    );
                }
                checked += 1;
            }
            ("symcrys", "allowsProperty") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let prop = TensorPropertyName::from_str(args[1].as_str().unwrap()).unwrap();
                assert_eq!(allows_property(key, prop), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys", "allowedProperties") => {
                let key = PointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual: Vec<&str> = allowed_properties(key)
                    .into_iter()
                    .map(TensorPropertyName::as_str)
                    .collect();
                let exp: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys", "allowsPropertyOf") => {
                let args = args.unwrap();
                let ops: Vec<CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let prop = TensorPropertyName::from_str(args[1].as_str().unwrap()).unwrap();
                let opts = args
                    .get(2)
                    .and_then(|o| o.get("tolerance"))
                    .and_then(Value::as_f64)
                    .map_or_else(ToleranceOptions::new, |t| {
                        ToleranceOptions::new().with_tolerance(t)
                    });
                assert_eq!(
                    allows_property_of_with(&ops, prop, opts).unwrap(),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            ("symcrys", "allowedPropertiesOf") => {
                let ops: Vec<CartesianOperation> = args.unwrap()[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let actual: Vec<&str> = allowed_properties_of(&ops)
                    .unwrap()
                    .into_iter()
                    .map(TensorPropertyName::as_str)
                    .collect();
                let exp: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys", "tensorForm") => {
                let args = args.unwrap();
                let key = PointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = parse_class_tensor_input(&args[1]);
                let opts = parse_setting_options(args.get(2));
                let actual = tensor_form_with(key, input, &opts).unwrap();
                assert_tensor_form_matches_pin(&actual, val, &format!("symcrys tensorForm {key}"));
                checked += 1;
            }
            ("symcrys", "tensorFormOf") => {
                let args = args.unwrap();
                let ops: Vec<CartesianOperation> = args[0]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|o| CartesianOperation::new(json_mat3(&o["cartesian"])))
                    .collect();
                let input = parse_class_tensor_input(&args[1]);
                let actual = tensor_form_of(&ops, input).unwrap();
                assert_tensor_form_matches_pin(&actual, val, "symcrys tensorFormOf");
                checked += 1;
            }
            ("symcrys", "rotateTensor") => {
                let args = args.unwrap();
                let t = json_vec(&args[0]);
                let rot = json_mat3(&args[1]);
                let spec = parse_class_tensor_input(&args[2]);
                let actual = rotate_tensor(&t, rot, spec).unwrap();
                assert_slice_near(&actual, &json_vec(val), 1e-12, "symcrys rotateTensor");
                checked += 1;
            }
            ("symcrys", "rotateTensors") => {
                let args = args.unwrap();
                let ts: Vec<Vec<f64>> = args[0].as_array().unwrap().iter().map(json_vec).collect();
                let rot_arr = args[1].as_array().unwrap();
                let rot_in = if rot_arr[0].as_array().unwrap()[0].is_array() {
                    RotationInput::List(rot_arr.iter().map(json_mat3).collect())
                } else {
                    RotationInput::Single(json_mat3(&args[1]))
                };
                let spec = parse_class_tensor_input(&args[2]);
                let actual = rotate_tensors(&ts, rot_in, spec).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_slice_near(a, &json_vec(e), 1e-12, "symcrys rotateTensors");
                }
                checked += 1;
            }
            ("symcrys", "toVoigt") => {
                let args = args.unwrap();
                let t = json_vec(&args[0]);
                let spec = parse_class_tensor_input(&args[1]);
                let opts = parse_voigt_options(args.get(2));
                let actual = to_voigt_with(&t, spec, &opts).unwrap();
                assert_voigt_near(&actual, &parse_voigt_value(val), 1e-12, "symcrys toVoigt");
                checked += 1;
            }
            ("symcrys", "fromVoigt") => {
                let args = args.unwrap();
                let v = parse_voigt_value(&args[0]);
                let spec = parse_class_tensor_input(&args[1]);
                let opts = parse_voigt_options(args.get(2));
                let actual = from_voigt_with(&v, spec, &opts).unwrap();
                assert_slice_near(&actual, &json_vec(val), 1e-12, "symcrys fromVoigt");
                checked += 1;
            }

            // --- Magnetic pins ---
            ("symcrys/magnetic", "TENSOR_PROPERTIES") => {
                let obj = val.as_object().unwrap();
                assert_eq!(obj.len(), magnetic::TENSOR_PROPERTIES.len());
                for k in magnetic::TENSOR_PROPERTY_NAMES {
                    let p = magnetic::tensor_property(k);
                    let e = &obj[k.as_str()];
                    assert_eq!(p.description, e["description"].as_str().unwrap());
                    assert_eq!(
                        p.spec.rank,
                        u8::try_from(e["spec"]["rank"].as_u64().unwrap()).unwrap()
                    );
                    assert_eq!(
                        p.spec.kind,
                        parse_kind_str(e["spec"]["kind"].as_str().unwrap())
                    );
                    assert_eq!(
                        p.spec.time_parity,
                        parse_time_parity_str(e["spec"]["timeParity"].as_str().unwrap())
                    );
                }
                checked += 1;
            }
            ("symcrys/magnetic", "allowsProperty") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let prop = MagProp::from_str(args[1].as_str().unwrap()).unwrap();
                assert_eq!(magnetic::allows_property(key, prop), val.as_bool().unwrap());
                checked += 1;
            }
            ("symcrys/magnetic", "allowedProperties") => {
                let key =
                    MagneticPointGroupKey::from_str(args.unwrap()[0].as_str().unwrap()).unwrap();
                let actual: Vec<&str> = magnetic::allowed_properties(key)
                    .into_iter()
                    .map(MagProp::as_str)
                    .collect();
                let exp: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys/magnetic", "allowsPropertyOf") => {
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
                let prop = MagProp::from_str(args[1].as_str().unwrap()).unwrap();
                let opts = args
                    .get(2)
                    .and_then(|o| o.get("tolerance"))
                    .and_then(Value::as_f64)
                    .map_or_else(ToleranceOptions::new, |t| {
                        ToleranceOptions::new().with_tolerance(t)
                    });
                assert_eq!(
                    magnetic::allows_property_of_with(&ops, prop, opts).unwrap(),
                    val.as_bool().unwrap()
                );
                checked += 1;
            }
            ("symcrys/magnetic", "allowedPropertiesOf") => {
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
                let actual: Vec<&str> = magnetic::allowed_properties_of(&ops)
                    .unwrap()
                    .into_iter()
                    .map(MagProp::as_str)
                    .collect();
                let exp: Vec<&str> = val
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect();
                assert_eq!(actual, exp);
                checked += 1;
            }
            ("symcrys/magnetic", "tensorForm") => {
                let args = args.unwrap();
                let key = MagneticPointGroupKey::from_str(args[0].as_str().unwrap()).unwrap();
                let input = parse_magnetic_tensor_input(&args[1]);
                let opts = parse_setting_options(args.get(2));
                let actual = magnetic::tensor_form_with(key, input, &opts).unwrap();
                assert_tensor_form_matches_pin(&actual, val, &format!("mag tensorForm {key}"));
                checked += 1;
            }
            ("symcrys/magnetic", "tensorFormOf") => {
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
                let input = parse_magnetic_tensor_input(&args[1]);
                let actual = magnetic::tensor_form_of(&ops, input).unwrap();
                assert_tensor_form_matches_pin(&actual, val, "mag tensorFormOf");
                checked += 1;
            }
            ("symcrys/magnetic", "rotateTensor") => {
                let args = args.unwrap();
                let t = json_vec(&args[0]);
                let rot = json_mat3(&args[1]);
                let spec = parse_magnetic_tensor_input(&args[2]);
                let actual = magnetic::rotate_tensor(&t, rot, spec).unwrap();
                assert_slice_near(&actual, &json_vec(val), 1e-12, "mag rotateTensor");
                checked += 1;
            }
            ("symcrys/magnetic", "rotateTensors") => {
                let args = args.unwrap();
                let ts: Vec<Vec<f64>> = args[0].as_array().unwrap().iter().map(json_vec).collect();
                let rot_arr = args[1].as_array().unwrap();
                let rot_in = if rot_arr[0].as_array().unwrap()[0].is_array() {
                    RotationInput::List(rot_arr.iter().map(json_mat3).collect())
                } else {
                    RotationInput::Single(json_mat3(&args[1]))
                };
                let spec = parse_magnetic_tensor_input(&args[2]);
                let actual = magnetic::rotate_tensors(&ts, rot_in, spec).unwrap();
                let exp = val.as_array().unwrap();
                assert_eq!(actual.len(), exp.len());
                for (a, e) in actual.iter().zip(exp) {
                    assert_slice_near(a, &json_vec(e), 1e-12, "mag rotateTensors");
                }
                checked += 1;
            }
            ("symcrys/magnetic", "toVoigt") => {
                let args = args.unwrap();
                let t = json_vec(&args[0]);
                let spec = parse_magnetic_tensor_input(&args[1]);
                let opts = parse_voigt_options(args.get(2));
                let actual = magnetic::to_voigt_with(&t, spec, &opts).unwrap();
                assert_voigt_near(&actual, &parse_voigt_value(val), 1e-12, "mag toVoigt");
                checked += 1;
            }
            ("symcrys/magnetic", "fromVoigt") => {
                let args = args.unwrap();
                let v = parse_voigt_value(&args[0]);
                let spec = parse_magnetic_tensor_input(&args[1]);
                let opts = parse_voigt_options(args.get(2));
                let actual = magnetic::from_voigt_with(&v, spec, &opts).unwrap();
                assert_slice_near(&actual, &json_vec(val), 1e-12, "mag fromVoigt");
                checked += 1;
            }
            _ => {}
        }
    }

    // Expected > 2,200 Step-4 pins across symcrys and symcrys/magnetic.
    assert!(checked > 2200, "only checked {checked} Step-4 pins");
}

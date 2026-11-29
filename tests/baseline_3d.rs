//! Content-level characterization of `point_groups_itc_baseline.pins.json`: every per-group pin of
//! the 32 crystal classes (`classes.*`) and the 122 magnetic point groups (`magnetic.*`) is compared
//! with the full serialized result, not only with its length.
//!
//! Needs the `serde` feature (the comparison goes through the serialized representation).
#![cfg(feature = "serde")]
#![allow(clippy::too_many_lines)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use serde::Serialize;
use serde_json::{Value, json};
use symcrys::SymbolForm;

fn load_pins(rel: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    let v: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    v["pins"].as_array().unwrap().clone()
}

fn snake(k: &str) -> String {
    let mut key = String::new();
    for ch in k.chars() {
        if ch.is_ascii_uppercase() {
            key.push('_');
            key.push(ch.to_ascii_lowercase());
        } else {
            key.push(ch);
        }
    }
    key
}

/// Upstream JSON → serde shape: `camelCase` keys become `snake_case`.
fn normalize_expected(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, x)| (snake(k), normalize_expected(x)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(normalize_expected).collect()),
        other => other.clone(),
    }
}

/// serde result → comparable shape: drop `null` members (upstream omits absent fields).
fn normalize_actual(v: Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.into_iter()
                .filter(|(_, x)| !x.is_null())
                .map(|(k, x)| (k, normalize_actual(x)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(normalize_actual).collect()),
        other => other,
    }
}

fn approx_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            (x - y).abs() <= 1e-9_f64.max(1e-9 * y.abs())
        }
        (Value::Array(xs), Value::Array(ys)) => {
            xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| approx_eq(x, y))
        }
        (Value::Object(ox), Value::Object(oy)) => {
            ox.len() == oy.len()
                && ox
                    .iter()
                    .all(|(k, vx)| oy.get(k).is_some_and(|vy| approx_eq(vx, vy)))
        }
        _ => a == b,
    }
}

/// Collected mismatches per pin template so that one run reports every deviation.
#[derive(Default)]
struct Report {
    checked: usize,
    failures: BTreeMap<String, Vec<String>>,
}

impl Report {
    fn compare(&mut self, template: &str, id: &str, actual: &impl Serialize, expected: &Value) {
        self.checked += 1;
        let a = normalize_actual(serde_json::to_value(actual).unwrap());
        let e = normalize_expected(expected);
        if !approx_eq(&a, &e) {
            self.failures
                .entry(template.to_string())
                .or_default()
                .push(format!("{id}\n    actual:   {a}\n    expected: {e}"));
        }
    }

    fn finish(self) {
        if self.failures.is_empty() {
            return;
        }
        let mut msg = String::new();
        for (t, list) in &self.failures {
            writeln!(msg, "[{t}] {} mismatch(es); first:\n  {}", list.len(), {
                let s = &list[0];
                s.chars().take(900).collect::<String>()
            })
            .expect("writing to a String cannot fail");
        }
        panic!(
            "{} of {} pins differ:\n{msg}",
            self.failures.values().map(Vec::len).sum::<usize>(),
            self.checked
        );
    }
}

/// Splits `"<key>: rest"` / `"<key> | <full symbol>: rest"` into `(key, Some(full), rest)`.
fn split_group_prefix(id: &str) -> Option<(&str, Option<&str>, &str)> {
    let (head, rest) = id.split_once(": ")?;
    if !(rest.starts_with("classes.") || rest.starts_with("magnetic.") || rest == "setting index") {
        return None;
    }
    match head.split_once(" | ") {
        Some((k, full)) => Some((k, Some(full), rest)),
        None => Some((head, None, rest)),
    }
}

/// Resolves a pin label (`full symbol`, optionally `" (rhombohedral axes)"`) to a 1-based setting index.
fn resolve_setting(settings: &[symcrys::Setting], label: &str) -> usize {
    let (full_symbol, rhombohedral) = label
        .strip_suffix(" (rhombohedral axes)")
        .map_or((label, false), |f| (f, true));
    settings
        .iter()
        .find(|s| {
            s.full_symbol == full_symbol
                && (!rhombohedral || s.axes == Some(symcrys::LatticeAxes::Rhombohedral))
        })
        .unwrap_or_else(|| panic!("no setting {label:?}"))
        .index
}

/// Parses `"[x,y,z]"` / `"(h,k,l)"` optionally followed by `" tolerance <t>"`.
fn parse_vector_and_tolerance(rest: &str) -> (char, Vec<f64>, Option<f64>) {
    let (coords, tol) = match rest.split_once(" tolerance ") {
        Some((c, t)) => (c.trim(), Some(t.trim().parse::<f64>().unwrap())),
        None => (rest.trim(), None),
    };
    let open = coords.chars().next().unwrap();
    let inner = &coords[1..coords.len() - 1];
    let v = inner
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect();
    (open, v, tol)
}

macro_rules! per_group_pins {
    ($fn_name:ident, $m:path, $Key:ty, $prefix:literal) => {
        fn $fn_name(report: &mut Report, pins: &[Value]) {
            use $m as api;
            for pin in pins {
                let id = pin["id"].as_str().unwrap();
                let val = &pin["value"];
                let Some((key_str, full, rest)) = split_group_prefix(id) else {
                    continue;
                };
                let Some(rest) = rest.strip_prefix($prefix) else {
                    continue;
                };
                if val.get("error").is_some() {
                    continue; // error pins are covered separately
                }
                let key = <$Key>::from_str(key_str).unwrap();
                let setting_index = full.map(|label| resolve_setting(&api::settings(key), label));
                if rest == "setting index" {
                    report.compare(rest, id, &setting_index.unwrap(), val);
                    continue;
                }
                let settings_opts = setting_index.map_or_else(symcrys::SettingOptions::new, |i| {
                    symcrys::SettingOptions::new().with_index(i)
                });
                let symbol_opts = |form: SymbolForm| {
                    let mut o = symcrys::SymbolOptions::new().with_form(form);
                    if let Some(i) = setting_index {
                        o = o.with_setting(i);
                    }
                    o
                };
                let ops = || -> Vec<api::CartesianOperation> {
                    api::operations_with(key, &settings_opts)
                        .unwrap()
                        .iter()
                        .map(Into::into)
                        .collect()
                };
                match rest {
                    "pointGroup" => report.compare(rest, id, &api::point_group(key), val),
                    "allowedProperties" => {
                        report.compare(rest, id, &api::allowed_properties(key), val);
                    }
                    "settings" => report.compare(rest, id, &api::settings(key), val),
                    "symbol short" => report.compare(
                        rest,
                        id,
                        &api::symbol_with(key, &symbol_opts(SymbolForm::Short)).unwrap(),
                        val,
                    ),
                    "symbol full" => report.compare(
                        rest,
                        id,
                        &api::symbol_with(key, &symbol_opts(SymbolForm::Full)).unwrap(),
                        val,
                    ),
                    "symbol schoenflies" => report.compare(
                        rest,
                        id,
                        &api::symbol_with(key, &symbol_opts(SymbolForm::Schoenflies)).unwrap(),
                        val,
                    ),
                    "findPointGroup(short)"
                    | "findPointGroup(full)"
                    | "findPointGroup(schoenflies)" => {
                        let form = match rest {
                            "findPointGroup(short)" => SymbolForm::Short,
                            "findPointGroup(full)" => SymbolForm::Full,
                            _ => SymbolForm::Schoenflies,
                        };
                        let s = api::symbol_with(key, &symbol_opts(form)).unwrap();
                        let axes = symcrys::AxesOptions::default();
                        report.compare(
                            rest,
                            id,
                            &api::find_point_group_with(&s, axes).unwrap(),
                            val,
                        );
                    }
                    "operations" => report.compare(
                        rest,
                        id,
                        &api::operations_with(key, &settings_opts).unwrap(),
                        val,
                    ),
                    "generators" => report.compare(
                        rest,
                        id,
                        &api::generators_with(key, &settings_opts).unwrap(),
                        val,
                    ),
                    "describeOperations" => report.compare(
                        rest,
                        id,
                        &api::describe_operations_with(key, &settings_opts).unwrap(),
                        val,
                    ),
                    "symmetryDirections" => report.compare(
                        rest,
                        id,
                        &api::symmetry_directions_with(key, &settings_opts).unwrap(),
                        val,
                    ),
                    "pointGroupOf(operations)" => {
                        report.compare(rest, id, &api::point_group_of(&ops()).unwrap(), val)
                    }
                    "describeOperationsOf(operations)" => {
                        report.compare(rest, id, &api::describe_operations_of(&ops()).unwrap(), val)
                    }
                    "isCentrosymmetricOf, isEnantiomorphicOf" => report.compare(
                        rest,
                        id,
                        &[
                            api::is_centrosymmetric_of(&ops()).unwrap(),
                            api::is_enantiomorphic_of(&ops()).unwrap(),
                        ],
                        val,
                    ),
                    "allowedPropertiesOf(operations)" => {
                        report.compare(rest, id, &api::allowed_properties_of(&ops()).unwrap(), val)
                    }
                    r if r.starts_with("siteSymmetryOf ") => {
                        let (_, v, tol) = parse_vector_and_tolerance(&r["siteSymmetryOf ".len()..]);
                        let mut o = symcrys::ToleranceOptions::new();
                        if let Some(t) = tol {
                            o = o.with_tolerance(t);
                        }
                        report.compare(
                            rest,
                            id,
                            &api::site_symmetry_of_with(&ops(), [v[0], v[1], v[2]], o).unwrap(),
                            val,
                        );
                    }
                    r if r.starts_with("orbitOf ") => {
                        let (_, v, tol) = parse_vector_and_tolerance(&r["orbitOf ".len()..]);
                        let mut o = symcrys::ToleranceOptions::new();
                        if let Some(t) = tol {
                            o = o.with_tolerance(t);
                        }
                        report.compare(
                            rest,
                            id,
                            &api::orbit_of_with(&ops(), [v[0], v[1], v[2]], o).unwrap(),
                            val,
                        );
                    }
                    r if r.starts_with("orbit ") => {
                        let (open, v, _) = parse_vector_and_tolerance(&r["orbit ".len()..]);
                        #[allow(clippy::cast_possible_truncation)]
                        let idx = [v[0] as i64, v[1] as i64, v[2] as i64];
                        let input = if open == '(' {
                            symcrys::OrbitInput::Hkl(idx)
                        } else {
                            symcrys::OrbitInput::Uvw(idx)
                        };
                        report.compare(
                            rest,
                            id,
                            &api::orbit_with(key, input, &settings_opts).unwrap(),
                            val,
                        );
                    }
                    _ => {}
                }
            }
        }
    };
}

/// Wyckoff positions and crystal forms exist for the 32 crystal classes only.
fn crystal_class_form_pins(report: &mut Report, pins: &[Value]) {
    for pin in pins {
        let id = pin["id"].as_str().unwrap();
        let val = &pin["value"];
        let Some((key_str, full, rest)) = split_group_prefix(id) else {
            continue;
        };
        let Some(rest) = rest.strip_prefix("classes.") else {
            continue;
        };
        if val.get("error").is_some() {
            continue;
        }
        let key = symcrys::PointGroupKey::from_str(key_str).unwrap();
        let setting_index = full.map(|label| resolve_setting(&symcrys::settings(key), label));
        let setting_opts = setting_index.map_or_else(symcrys::SettingOptions::new, |i| {
            symcrys::SettingOptions::new().with_index(i)
        });
        match rest {
            "wyckoffPositions" => report.compare(
                rest,
                id,
                &symcrys::wyckoff_positions_with(key, &setting_opts).unwrap(),
                val,
            ),
            "crystalForms" => report.compare(
                rest,
                id,
                &symcrys::crystal_forms_with(key, &setting_opts).unwrap(),
                val,
            ),
            r if r.starts_with("wyckoffPosition ") => {
                let (_, v, tol) = parse_vector_and_tolerance(&r["wyckoffPosition ".len()..]);
                let mut o = symcrys::DirectionSettingOptions::new();
                if let Some(i) = setting_index {
                    o = o.with_index(i);
                }
                if let Some(t) = tol {
                    o = o.with_tolerance(t);
                }
                report.compare(
                    rest,
                    id,
                    &symcrys::wyckoff_position_with(
                        key,
                        symcrys::DirectionInput::Cartesian([v[0], v[1], v[2]]),
                        &o,
                    )
                    .unwrap(),
                    val,
                );
            }
            _ => {}
        }
    }
}

per_group_pins!(
    crystal_class_pins,
    symcrys,
    symcrys::PointGroupKey,
    "classes."
);
per_group_pins!(
    magnetic_pins,
    symcrys::magnetic,
    symcrys::magnetic::MagneticPointGroupKey,
    "magnetic."
);

#[test]
fn point_group_baseline_per_group_pins_match_by_content() {
    let pins = load_pins("tests/pins/point_groups_itc_baseline.pins.json");
    let mut report = Report::default();
    crystal_class_pins(&mut report, &pins);
    magnetic_pins(&mut report, &pins);
    crystal_class_form_pins(&mut report, &pins);
    let checked = report.checked;
    report.finish();
    // Every non-error per-group pin of the baseline.
    assert_eq!(checked, 10_470);
}

fn sparse_rows(rows: &[Vec<f64>]) -> Vec<Vec<(usize, f64)>> {
    rows.iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter(|(_, x)| x.abs() > 1e-12)
                .map(|(i, &x)| (i, x))
                .collect()
        })
        .collect()
}

fn sparse_tensor_form(form: &symcrys::TensorForm) -> Value {
    json!({
        "rank": form.rank,
        "parameters": form.parameters,
        "basis": sparse_rows(&form.basis),
        "relations": sparse_rows(&form.relations),
    })
}

fn parse_magnetic_tensor_spec(rhs: &str) -> symcrys::magnetic::TensorSpec {
    let parts: Vec<&str> = rhs.split_whitespace().collect();
    assert_eq!(parts.len(), 4, "unexpected tensor spec {rhs:?}");
    let rank: u8 = parts[0].parse().unwrap();
    let kind = match parts[1] {
        "polar" => symcrys::TensorKind::Polar,
        "axial" => symcrys::TensorKind::Axial,
        other => panic!("unexpected tensor kind {other:?}"),
    };
    let time_parity = match parts[2] {
        "even" => symcrys::magnetic::TimeParity::Even,
        "odd" => symcrys::magnetic::TimeParity::Odd,
        other => panic!("unexpected time parity {other:?}"),
    };
    let intrinsic = match parts[3] {
        "none" => symcrys::IntrinsicSymmetry::None,
        "symmetric-first-pair" => symcrys::IntrinsicSymmetry::SymmetricFirstPair,
        "symmetric-last-pair" => symcrys::IntrinsicSymmetry::SymmetricLastPair,
        "symmetric-pairs" => symcrys::IntrinsicSymmetry::SymmetricPairs,
        "symmetric-pairs-exchangeable" => symcrys::IntrinsicSymmetry::SymmetricPairsExchangeable,
        "antisymmetric" => symcrys::IntrinsicSymmetry::Antisymmetric,
        "totally-symmetric" => symcrys::IntrinsicSymmetry::TotallySymmetric,
        other => panic!("unexpected intrinsic symmetry {other:?}"),
    };
    symcrys::magnetic::TensorSpec::new(rank, kind, time_parity).with_intrinsic(intrinsic)
}

#[test]
fn tensors_itc_baseline_all_4067_pins_match_by_content() {
    use symcrys::magnetic::{
        self, MagneticPointGroupKey, SettingOptions as MagSettingOptions,
        TensorInput as MagTensorInput,
    };
    use symcrys::{CartesianOperation, PointGroupKey, TensorKind, TensorPropertyName, TensorSpec};

    let pins = load_pins("tests/pins/tensors_itc_baseline.pins.json");
    assert_eq!(pins.len(), 4067);
    let mut report = Report::default();

    for pin in &pins {
        let id = pin["id"].as_str().unwrap();
        let val = &pin["value"];

        if let Some((head, rhs)) = id.split_once(": ")
            && let Some((key_str, label)) = head.split_once(" | ")
        {
            let key = MagneticPointGroupKey::from_str(key_str).unwrap();
            let setting_index = resolve_setting(&magnetic::settings(key), label);
            let spec = parse_magnetic_tensor_spec(rhs);
            let form = magnetic::tensor_form_with(
                key,
                MagTensorInput::Spec(spec),
                &MagSettingOptions::new().with_index(setting_index),
            )
            .unwrap();
            report.compare("tensor_form", id, &sparse_tensor_form(&form), val);
            continue;
        }

        match id {
            "rotateTensor piezoelectric of 6mm, first basis row, by the second operation of 6/mmm" =>
            {
                let base =
                    symcrys::tensor_form(PointGroupKey::Pg6Mm, TensorPropertyName::Piezoelectric)
                        .unwrap();
                let rot = symcrys::operations(PointGroupKey::Pg6OverMmm)[1].cartesian;
                let got =
                    symcrys::rotate_tensor(&base.basis[0], rot, TensorPropertyName::Piezoelectric)
                        .unwrap();
                report.compare("rotateTensor", id, &got, val);
            }
            "rotateTensor axial rank 2 by a mirror" => {
                let mirror = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]];
                let t = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
                let got = symcrys::rotate_tensor(&t, mirror, TensorSpec::new(2, TensorKind::Axial))
                    .unwrap();
                report.compare("rotateTensor", id, &got, val);
            }
            _ if id.starts_with("classes.tensorFormOf(generators of ") => {
                let rest = &id["classes.tensorFormOf(generators of ".len()..];
                let (key_str, prop) = rest.split_once(") ").unwrap();
                assert_eq!(prop, "piezoelectric");
                let key = PointGroupKey::from_str(key_str).unwrap();
                let gens: Vec<CartesianOperation> =
                    symcrys::generators(key).iter().map(Into::into).collect();
                let form =
                    symcrys::tensor_form_of(&gens, TensorPropertyName::Piezoelectric).unwrap();
                report.compare("tensorFormOf", id, &sparse_tensor_form(&form), val);
            }
            _ if id.starts_with("classes.allowsPropertyOf(generators of ") => {
                let rest = &id["classes.allowsPropertyOf(generators of ".len()..];
                let (key_str, prop) = rest.split_once(") ").unwrap();
                assert_eq!(prop, "pyroelectric");
                let key = PointGroupKey::from_str(key_str).unwrap();
                let gens: Vec<CartesianOperation> =
                    symcrys::generators(key).iter().map(Into::into).collect();
                let got =
                    symcrys::allows_property_of(&gens, TensorPropertyName::Pyroelectric).unwrap();
                report.compare("allowsPropertyOf", id, &got, val);
            }
            _ if id.starts_with("classes.allowedPropertiesOf(generators of ") => {
                let key_str = id
                    .strip_prefix("classes.allowedPropertiesOf(generators of ")
                    .unwrap()
                    .strip_suffix(')')
                    .unwrap();
                let key = PointGroupKey::from_str(key_str).unwrap();
                let gens: Vec<CartesianOperation> =
                    symcrys::generators(key).iter().map(Into::into).collect();
                let got = symcrys::allowed_properties_of(&gens).unwrap();
                report.compare("allowedPropertiesOf", id, &got, val);
            }
            other => panic!("unhandled tensor baseline pin: {other}"),
        }
    }

    let checked = report.checked;
    report.finish();
    assert_eq!(checked, 4067);
}

//! Every pin of `tensors_itc_baseline.pins.json` replayed through the compatibility layer as a
//! regression test of results (`common::baseline`): the tensor forms of every specification in
//! every setting, time-even for the 32 crystal classes and time-odd for the 58 black-and-white
//! groups, and the tensor functions on lists of operations, in the order and under the ids of the
//! capture of symcrys.

mod common;

use std::collections::BTreeMap;

use common::baseline::{CLASSES, MAGNETIC, Replay, call, magnetic_keys, setting_name, value};
use common::compat::Answer;
use serde_json::{Value, json};

const FILE: &str = "tensors_itc_baseline.pins.json";

/// The intrinsic symmetries that apply at each rank.
fn intrinsic(rank: u32) -> &'static [&'static str] {
    match rank {
        0 | 1 => &["none"],
        2 | 3 => &["none", "symmetric-first-pair", "symmetric-last-pair"],
        _ => &[
            "none",
            "symmetric-first-pair",
            "symmetric-last-pair",
            "symmetric-pairs",
            "symmetric-pairs-exchangeable",
        ],
    }
}

/// Every specification at a time parity, with its label.
fn specs(parity: &str) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for rank in 0..=4 {
        for kind in ["polar", "axial"] {
            for i in intrinsic(rank) {
                out.push((
                    format!("{rank} {kind} {parity} {i}"),
                    json!({ "rank": rank, "kind": kind, "timeParity": parity, "intrinsic": i }),
                ));
            }
        }
    }
    out
}

/// A row of a form as symcrys pins it: the pairs [index, value] of its entries that are not zero.
fn sparse(row: &Value) -> Value {
    row.as_array()
        .expect("a row")
        .iter()
        .enumerate()
        .filter(|(_, x)| x.as_f64() != Some(0.0))
        .map(|(i, x)| json!([i, x]))
        .collect()
}

/// A tensor form as symcrys pins it: rank, parameters, and basis and relations as sparse rows.
fn form_pin(answer: Answer) -> Answer {
    match value(answer) {
        Ok(form) => {
            let rows = |name: &str| -> Value {
                form[name]
                    .as_array()
                    .expect("rows")
                    .iter()
                    .map(sparse)
                    .collect()
            };
            Answer::Value(json!({
                "rank": form["rank"],
                "parameters": form["parameters"],
                "basis": rows("basis"),
                "relations": rows("relations"),
            }))
        }
        Err(other) => other,
    }
}

/// The tensor functions on lists of operations and the rotation of a tensor.
fn functions(r: &mut Replay) {
    let rotation = value(call(MAGNETIC, "operations", Some(&[json!("6/mmm")])))
        .map(|ops| ops[1]["cartesian"].clone());
    let piezo = value(call(
        MAGNETIC,
        "tensorForm",
        Some(&[json!("6mm"), json!("piezoelectric")]),
    ))
    .map(|form| form["basis"][0].clone());
    let rotated = match (piezo, rotation) {
        (Ok(t), Ok(m)) => call(
            MAGNETIC,
            "rotateTensor",
            Some(&[t, m, json!("piezoelectric")]),
        ),
        (Err(e), _) | (_, Err(e)) => e,
    };
    r.add(
        "rotateTensor piezoelectric of 6mm, first basis row, by the second operation of 6/mmm",
        rotated,
    );
    let mirror = value(call(CLASSES, "operations", Some(&[json!("m")])))
        .map(|ops| ops[1]["cartesian"].clone());
    let rotated = match mirror {
        Ok(m) => call(
            CLASSES,
            "rotateTensor",
            Some(&[
                json!([1, 2, 3, 4, 5, 6, 7, 8, 9]),
                m,
                json!({ "rank": 2, "kind": "axial", "intrinsic": "none" }),
            ]),
        ),
        Err(e) => e,
    };
    r.add("rotateTensor axial rank 2 by a mirror", rotated);
    for key in ["4mm", "-6m2", "m-3m"] {
        let ops = value(call(CLASSES, "generators", Some(&[json!(key)])));
        let of = |name: &str, rest: &[Value]| match &ops {
            Ok(ops) => {
                let mut args = vec![ops.clone()];
                args.extend_from_slice(rest);
                call(CLASSES, name, Some(&args))
            }
            Err(e) => e.clone(),
        };
        r.add(
            format!("classes.tensorFormOf(generators of {key}) piezoelectric"),
            form_pin(of("tensorFormOf", &[json!("piezoelectric")])),
        );
        r.add(
            format!("classes.allowsPropertyOf(generators of {key}) pyroelectric"),
            of("allowsPropertyOf", &[json!("pyroelectric")]),
        );
        r.add(
            format!("classes.allowedPropertiesOf(generators of {key})"),
            of("allowedPropertiesOf", &[]),
        );
    }
}

/// The tensor forms of one key in every setting at a time parity.
fn forms(r: &mut Replay, key: &str, parity: &str) {
    let k = json!(key);
    let settings = value(call(MAGNETIC, "settings", Some(std::slice::from_ref(&k))))
        .expect("the settings of a magnetic point group");
    for s in settings.as_array().expect("a list of settings") {
        for (label, spec) in specs(parity) {
            r.add(
                format!("{key} | {}: {label}", setting_name(s)),
                form_pin(call(
                    MAGNETIC,
                    "tensorForm",
                    Some(&[k.clone(), spec, json!({ "setting": s["index"] })]),
                )),
            );
        }
    }
}

#[test]
fn every_tensor_pin_of_the_itc_baseline_agrees_or_is_listed() {
    let mut r = Replay::default();
    functions(&mut r);
    for key in magnetic_keys() {
        let group = value(call(MAGNETIC, "pointGroup", Some(&[json!(key)])))
            .expect("the record of a magnetic point group");
        match group["type"].as_str() {
            Some("I") => forms(&mut r, &key, "even"),
            Some("III") => forms(&mut r, &key, "odd"),
            _ => {}
        }
    }
    let counts = r.check(FILE);
    assert_eq!(counts.error, 0);
    assert_eq!(counts.not_compared, BTreeMap::new());
    assert_eq!(counts.deviations, BTreeMap::new());
}

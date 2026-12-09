//! Every pin of a value of `point_groups_itc_baseline.pins.json`, the regression net of symcrys
//! over its crystallographic and magnetic entry points, replayed through the compatibility layer
//! as a regression test of results (`common::baseline`): the calls of the capture, in its order
//! and under its ids, give the pinned results, or a difference that `tests/pins/DEVIATIONS.md`
//! records.

mod common;

use std::collections::BTreeMap;

use common::baseline::{
    CLASSES, MAGNETIC, Replay, call, id_list, magnetic_keys, setting_name, value,
};
use common::compat::{Answer, NO_POSITION_OF_A_DIRECTION};
use common::results::{CLASS_KEY, FIRST_POINT, ORIGIN, PROPERTY_ORDER};
use serde_json::{Value, json};
use symcrys_next::CatalogueKey;
use symcrys_next::crystal_classes::CrystalClass;

const FILE: &str = "point_groups_itc_baseline.pins.json";

/// Directions on and off the symmetry elements.
const DIRECTIONS: [[f64; 3]; 8] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [1.0, -1.0, 0.0],
    [1.0, 1.0, 1.0],
    [2.0, 1.0, 0.0],
    [1.0, 2.0, 3.0],
];

/// Directions just off an element: within the tolerance 10⁻⁴, outside the default.
const NEAR_DIRECTIONS: [[f64; 3]; 4] = [
    [1.0, 0.000_03, 0.000_02],
    [0.000_04, 0.000_01, 1.0],
    [1.0, 1.000_05, 0.000_02],
    [1.0, 1.000_02, 0.999_96],
];

const FACES: [[i64; 3]; 3] = [[3, 2, 1], [1, 1, 0], [0, 0, 1]];
const LATTICE_DIRECTIONS: [[i64; 3]; 2] = [[1, 0, 0], [1, 1, 1]];

/// The spellings the capture searches on both surfaces: what they find is how input is read, which
/// is not compared ([`READING`]). The symbols the crate writes are read back in [`point_group`].
const SEARCHED_SYMBOLS: [&str; 13] = [
    "m3m",
    "m-3m",
    "m 3 m",
    "4/m 2/m 2/m",
    "-6 m 2",
    "-62m",
    "-6bar m2",
    "4'/mmm'",
    "m'-3'm",
    "Oh",
    "6/mmm1",
    "",
    "xyz",
];

/// Why the pins of [`SEARCHED_SYMBOLS`] are not compared.
const READING: &str = "the reading of a spelling is input, not a result (GUIDE.md §1)";

/// The cells of the cell functions: a, b, c, α, β, γ.
const CELLS: [[f64; 6]; 6] = [
    [5.1, 6.2, 7.3, 81.0, 97.0, 103.0],
    [5.1, 6.2, 7.3, 90.0, 104.0, 90.0],
    [5.1, 6.2, 7.3, 90.0, 90.0, 90.0],
    [4.0, 4.0, 6.0, 90.0, 90.0, 90.0],
    [3.0, 3.0, 5.0, 90.0, 90.0, 120.0],
    [4.0, 4.0, 4.0, 90.0, 90.0, 90.0],
];

/// The cell, index, lattice and list functions on fixed inputs.
#[allow(clippy::too_many_lines)] // the calls of the capture, in its order
fn general(r: &mut Replay) {
    r.constant("classes.POINT_GROUP_KEYS", CLASSES, "POINT_GROUP_KEYS");
    r.constant("magnetic.POINT_GROUP_KEYS", MAGNETIC, "POINT_GROUP_KEYS");
    r.call("classes.pointGroups", CLASSES, "pointGroups", &[]);
    r.call("magnetic.pointGroups", MAGNETIC, "pointGroups", &[]);
    for (id, entry) in [
        ("classes.isPointGroupKey", CLASSES),
        ("magnetic.isPointGroupKey", MAGNETIC),
    ] {
        let answers =
            ["32", "321'", "-62m", "x"].map(|k| call(entry, "isPointGroupKey", Some(&[json!(k)])));
        r.add_parts(id, answers);
    }
    r.constant("CRYSTAL_FORM_TYPES", CLASSES, "CRYSTAL_FORM_TYPES");
    r.constant("magnetic.TENSOR_PROPERTIES", MAGNETIC, "TENSOR_PROPERTIES");
    r.constant("classes.TENSOR_PROPERTIES", CLASSES, "TENSOR_PROPERTIES");
    r.constant(
        "LATTICE_SYMMETRY_DIRECTIONS",
        CLASSES,
        "LATTICE_SYMMETRY_DIRECTIONS",
    );
    for symbol in SEARCHED_SYMBOLS {
        let quoted = serde_json::to_string(symbol).unwrap();
        for surface in ["classes", "magnetic"] {
            r.add(
                format!("{surface}.findPointGroup {quoted}"),
                Answer::NotCompared(READING.into()),
            );
        }
    }
    for (family, key) in [
        ("orthorhombic", "mmm"),
        ("tetragonal", "4/mmm"),
        ("hexagonal", "6/mmm"),
        ("cubic", "m-3m"),
    ] {
        r.call(
            format!("latticeBasis {family}"),
            CLASSES,
            "latticeBasis",
            &[json!(key)],
        );
    }
    for system in [
        "triclinic",
        "monoclinic",
        "orthorhombic",
        "tetragonal",
        "trigonal",
        "hexagonal",
        "cubic",
    ] {
        r.call(
            format!("crystalFamily {system}"),
            CLASSES,
            "crystalFamily",
            &[json!(system)],
        );
    }
    for system in [
        "triclinic",
        "monoclinic",
        "orthorhombic",
        "tetragonal",
        "rhombohedral",
        "hexagonal",
        "cubic",
    ] {
        r.call(
            format!("holohedry {system}"),
            CLASSES,
            "holohedry",
            &[json!(system)],
        );
    }
    let m3m = value(call(CLASSES, "operations", Some(&[json!("m-3m")])));
    for [a, b, c, alpha, beta, gamma] in CELLS {
        let p = json!({ "a": a, "b": b, "c": c, "alpha": alpha, "beta": beta, "gamma": gamma });
        let id = format!(
            "cell {} {} {} {} {} {}",
            id_list(&[a]),
            id_list(&[b]),
            id_list(&[c]),
            id_list(&[alpha]),
            id_list(&[beta]),
            id_list(&[gamma])
        );
        let basis = call(
            CLASSES,
            "latticeFromParameters",
            Some(std::slice::from_ref(&p)),
        );
        r.add(format!("{id}: latticeFromParameters"), basis.clone());
        let basis = value(basis);
        let with_basis = |r: &mut Replay, what: &str, name: &str, rest: &[Value]| {
            let answer = match &basis {
                Ok(b) => {
                    let mut args = vec![b.clone()];
                    args.extend_from_slice(rest);
                    call(CLASSES, name, Some(&args))
                }
                Err(e) => e.clone(),
            };
            r.add(format!("{id}: {what}"), answer);
        };
        with_basis(r, "latticeParameters", "latticeParameters", &[]);
        with_basis(r, "metricTensor", "metricTensor", &[]);
        with_basis(r, "reciprocalBasis", "reciprocalBasis", &[]);
        r.call(format!("{id}: isValidCell"), CLASSES, "isValidCell", &[p]);
        let angles = format!("{id}: angles");
        match &basis {
            Ok(b) => r.add_parts(
                angles,
                ["angleBetweenDirections", "angleBetweenPlanes"].map(|name| {
                    call(
                        CLASSES,
                        name,
                        Some(&[b.clone(), json!([1, 0, 0]), json!([1, 1, 1])]),
                    )
                }),
            ),
            Err(e) => r.add(angles, e.clone()),
        }
        let residual = match (&m3m, &basis) {
            (Ok(ops), Ok(b)) => call(
                CLASSES,
                "residualOperationsOf",
                Some(&[ops.clone(), b.clone()]),
            ),
            (Err(e), _) | (_, Err(e)) => e.clone(),
        };
        r.add(
            format!("{id}: residualOperationsOf operations of m-3m"),
            residual,
        );
    }
    let unit = json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
    for (i, p) in [
        json!([[1, 0, 0], [0, 1, 0], [0, 0, 1]]),
        json!([[1, -1, 0], [1, 1, 0], [0, 0, 1]]),
        json!([[0, 1, 0], [1, 0, 0], [0, 0, 1]]),
    ]
    .into_iter()
    .enumerate()
    {
        r.call(
            format!("changeOfCoordinates {i}: unit directions and planes"),
            CLASSES,
            "changeOfCoordinates",
            &[
                json!({ "linearPart": p }),
                json!({ "directions": unit, "planes": unit }),
            ],
        );
    }
    r.call(
        "reduceIndices",
        CLASSES,
        "reduceIndices",
        &[json!([4, -2, 6])],
    );
    r.call(
        "planeToFourIndices",
        CLASSES,
        "planeToFourIndices",
        &[json!([1, 2, 3])],
    );
    r.call(
        "planeFromFourIndices",
        CLASSES,
        "planeFromFourIndices",
        &[json!([1, 2, -3, 4])],
    );
    r.call(
        "directionToFourIndices",
        CLASSES,
        "directionToFourIndices",
        &[json!([1, 0, 0])],
    );
    r.call(
        "directionFromFourIndices",
        CLASSES,
        "directionFromFourIndices",
        &[json!([2, -1, -1, 0])],
    );
    r.add_parts_or_not_found(
        "zoneAxis",
        [json!([0, 1, 0]), json!([2, 0, 0])]
            .map(|v| call(CLASSES, "zoneAxis", Some(&[json!([1, 0, 0]), v]))),
    );
}

/// Options with a setting and more.
fn with(options: &Value, more: &Value) -> Value {
    let mut o = options.clone();
    for (k, v) in more.as_object().expect("options") {
        o[k] = v.clone();
    }
    o
}

/// A call on a list of operations, or the answer that refused the list.
fn of(ops: &Result<Value, Answer>, entry: &str, name: &str, rest: &[Value]) -> Answer {
    match ops {
        Ok(ops) => {
            let mut args = vec![ops.clone()];
            args.extend_from_slice(rest);
            call(entry, name, Some(&args))
        }
        Err(e) => e.clone(),
    }
}

/// The pins of one key of the magnetic API, and of the crystallographic API where it is a class.
#[allow(clippy::too_many_lines)] // the calls of the capture, in its order
fn point_group(r: &mut Replay, key: &str) {
    let k = json!(key);
    let is_class = value(call(
        CLASSES,
        "isPointGroupKey",
        Some(std::slice::from_ref(&k)),
    )) == Ok(json!(true));
    r.call(
        format!("{key}: magnetic.pointGroup"),
        MAGNETIC,
        "pointGroup",
        std::slice::from_ref(&k),
    );
    r.call(
        format!("{key}: magnetic.allowedProperties"),
        MAGNETIC,
        "allowedProperties",
        std::slice::from_ref(&k),
    );
    let settings = call(MAGNETIC, "settings", Some(std::slice::from_ref(&k)));
    r.add(format!("{key}: magnetic.settings"), settings.clone());
    if is_class {
        r.call(
            format!("{key}: classes.pointGroup"),
            CLASSES,
            "pointGroup",
            std::slice::from_ref(&k),
        );
        r.call(
            format!("{key}: classes.allowedProperties"),
            CLASSES,
            "allowedProperties",
            std::slice::from_ref(&k),
        );
        r.call(
            format!("{key}: classes.settings"),
            CLASSES,
            "settings",
            std::slice::from_ref(&k),
        );
    }
    let settings = value(settings).expect("the settings of a magnetic point group");
    for s in settings.as_array().expect("a list of settings") {
        let options = json!({ "setting": s["index"] });
        let id = |what: &str| format!("{key} | {}: {what}", setting_name(s));
        let ops = value(call(
            MAGNETIC,
            "operations",
            Some(&[k.clone(), options.clone()]),
        ));
        r.add(id("setting index"), Answer::Value(s["index"].clone()));
        for form in ["short", "full", "schoenflies"] {
            let o = with(&options, &json!({ "form": form }));
            let symbol = call(MAGNETIC, "symbol", Some(&[k.clone(), o.clone()]));
            r.add(id(&format!("magnetic.symbol {form}")), symbol.clone());
            let found = match value(symbol) {
                Ok(sym) => call(MAGNETIC, "findPointGroup", Some(&[sym])),
                Err(e) => e,
            };
            r.add(id(&format!("magnetic.findPointGroup({form})")), found);
            if is_class {
                let symbol = call(CLASSES, "symbol", Some(&[k.clone(), o]));
                r.add(id(&format!("classes.symbol {form}")), symbol.clone());
                let found = match value(symbol) {
                    Ok(sym) => call(CLASSES, "findPointGroup", Some(&[sym])),
                    Err(e) => e,
                };
                r.add(id(&format!("classes.findPointGroup({form})")), found);
            }
        }
        r.add(
            id("magnetic.operations"),
            ops.clone().map_or_else(|e| e, Answer::Value),
        );
        for name in ["generators", "describeOperations", "symmetryDirections"] {
            r.call(
                id(&format!("magnetic.{name}")),
                MAGNETIC,
                name,
                &[k.clone(), options.clone()],
            );
        }
        r.add(
            id("magnetic.pointGroupOf(operations)"),
            of(&ops, MAGNETIC, "pointGroupOf", &[]),
        );
        r.add(
            id("magnetic.describeOperationsOf(operations)"),
            of(&ops, MAGNETIC, "describeOperationsOf", &[]),
        );
        r.add_parts(
            id("magnetic.isCentrosymmetricOf, isEnantiomorphicOf"),
            ["isCentrosymmetricOf", "isEnantiomorphicOf"].map(|name| of(&ops, MAGNETIC, name, &[])),
        );
        r.add(
            id("magnetic.allowedPropertiesOf(operations)"),
            of(&ops, MAGNETIC, "allowedPropertiesOf", &[]),
        );
        for d in DIRECTIONS {
            let v = id_list(&d);
            r.add(
                id(&format!("magnetic.siteSymmetryOf [{v}]")),
                of(&ops, MAGNETIC, "siteSymmetryOf", &[json!(d)]),
            );
            r.add(
                id(&format!("magnetic.orbitOf [{v}]")),
                of(&ops, MAGNETIC, "orbitOf", &[json!(d)]),
            );
        }
        let tolerance = json!({ "tolerance": 1e-4 });
        for d in NEAR_DIRECTIONS {
            let v = id_list(&d);
            r.add(
                id(&format!("magnetic.siteSymmetryOf [{v}] tolerance 1e-4")),
                of(
                    &ops,
                    MAGNETIC,
                    "siteSymmetryOf",
                    &[json!(d), tolerance.clone()],
                ),
            );
            r.add(
                id(&format!("magnetic.orbitOf [{v}] tolerance 1e-4")),
                of(&ops, MAGNETIC, "orbitOf", &[json!(d), tolerance.clone()]),
            );
        }
        for hkl in FACES {
            let v = hkl.map(|x| x.to_string()).join(",");
            r.call(
                id(&format!("magnetic.orbit ({v})")),
                MAGNETIC,
                "orbit",
                &[k.clone(), json!({ "hkl": hkl }), options.clone()],
            );
        }
        for uvw in LATTICE_DIRECTIONS {
            let v = uvw.map(|x| x.to_string()).join(",");
            r.call(
                id(&format!("magnetic.orbit [{v}]")),
                MAGNETIC,
                "orbit",
                &[k.clone(), json!({ "uvw": uvw }), options.clone()],
            );
        }
        if is_class {
            for name in [
                "operations",
                "generators",
                "describeOperations",
                "wyckoffPositions",
                "crystalForms",
            ] {
                r.call(
                    id(&format!("classes.{name}")),
                    CLASSES,
                    name,
                    &[k.clone(), options.clone()],
                );
            }
            for d in DIRECTIONS {
                r.call(
                    id(&format!("classes.wyckoffPosition [{}]", id_list(&d))),
                    CLASSES,
                    "wyckoffPosition",
                    &[k.clone(), json!({ "cartesian": d }), options.clone()],
                );
            }
            for d in NEAR_DIRECTIONS {
                r.call(
                    id(&format!(
                        "classes.wyckoffPosition [{}] tolerance 1e-4",
                        id_list(&d)
                    )),
                    CLASSES,
                    "wyckoffPosition",
                    &[
                        k.clone(),
                        json!({ "cartesian": d }),
                        with(&options, &json!({ "tolerance": 1e-4 })),
                    ],
                );
            }
        }
    }
}

#[test]
fn every_point_group_pin_of_a_value_of_the_itc_baseline_agrees_or_is_listed() {
    let mut r = Replay::default();
    general(&mut r);
    for key in magnetic_keys() {
        point_group(&mut r, &key);
    }
    let counts = r.check(FILE);
    assert_eq!(counts.error, 16);
    // The Wyckoff position of a Cartesian direction, of each setting of each class.
    let settings: usize = CrystalClass::ALL.iter().map(|c| c.settings().len()).sum();
    let directions = settings * (DIRECTIONS.len() + NEAR_DIRECTIONS.len());
    assert_eq!(
        counts.not_compared,
        BTreeMap::from([
            (READING.to_string(), 2 * SEARCHED_SYMBOLS.len()),
            (NO_POSITION_OF_A_DIRECTION.to_string(), directions),
        ])
    );
    assert_eq!(
        counts.deviations,
        BTreeMap::from([
            (CLASS_KEY, 1),
            (PROPERTY_ORDER, 142),
            (ORIGIN, 31),
            (FIRST_POINT, 4)
        ])
    );
}

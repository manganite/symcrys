//! The lattice functions give the answers that symcrys pins (`api.pins.json`, numbers rounded to
//! 12 decimals): cells from and to parameters, metric tensors, reciprocal bases, angles between
//! directions and planes, face normals and the validity of cell angles, in space and in the plane.

mod common;

use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::lattice::indices::{
    MillerValues, SymbolicIndices, direction_from_four_indices, direction_to_four_indices,
    plane_from_four_indices, plane_to_four_indices, reduce, zone_axis,
};
use symcrys_next::lattice::{CellAngles, CellParameters, Lattice, PlaneCellParameters};
use symcrys_next::math::{Matrix, Vector};

const NAMES: [&str; 15] = [
    "reduceIndices",
    "planeToFourIndices",
    "planeFromFourIndices",
    "directionToFourIndices",
    "directionFromFourIndices",
    "zoneAxis",
    "millerIndices",
    "latticeFromParameters",
    "latticeParameters",
    "metricTensor",
    "reciprocalBasis",
    "angleBetweenDirections",
    "angleBetweenPlanes",
    "faceNormal",
    "isValidCell",
];

fn number(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn array<const N: usize>(v: &Value) -> [f64; N] {
    let a = v.as_array().expect("an array");
    std::array::from_fn(|i| number(&a[i]))
}

fn matrix<const N: usize>(v: &Value) -> Matrix<f64, N> {
    let rows = v.as_array().expect("rows");
    Matrix::new(std::array::from_fn(|i| array(&rows[i])))
}

/// Equal to the pinned value, which is rounded to 12 decimals.
fn close(actual: f64, pinned: f64) -> bool {
    (actual - pinned).abs() <= 1e-12 * pinned.abs().max(1.0)
}

fn close_matrix<const N: usize>(actual: &Matrix<f64, N>, pinned: &Matrix<f64, N>) -> bool {
    actual
        .rows()
        .iter()
        .flatten()
        .zip(pinned.rows().iter().flatten())
        .all(|(&a, &p)| close(a, p))
}

fn close_vector<const N: usize>(actual: &Vector<f64, N>, pinned: &[f64; N]) -> bool {
    actual
        .components()
        .iter()
        .zip(pinned)
        .all(|(&a, &p)| close(a, p))
}

/// The pin's answer: `Some(value)`, or `None` for a pinned error.
fn value(pin: &ApiPin) -> Option<&Value> {
    match &pin.outcome {
        Outcome::Value(v) => Some(v),
        Outcome::Error { .. } => None,
    }
}

fn integers<const N: usize>(v: &Value) -> [i64; N] {
    let a = v.as_array().expect("an array");
    assert_eq!(a.len(), N, "{v}");
    std::array::from_fn(|i| a[i].as_i64().expect("an integer"))
}

fn same<T: PartialEq, const N: usize>(
    got: symcrys_next::Result<[T; N]>,
    expected: Option<&Value>,
    read: impl Fn(&Value) -> [T; N],
) -> bool {
    match (got, expected) {
        (Ok(x), Some(e)) => x == read(e),
        (Err(_), None) => true,
        _ => false,
    }
}

/// The index functions, or `None` for another name.
fn check_indices(pin: &ApiPin) -> Option<bool> {
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    Some(match pin.name.as_str() {
        "reduceIndices" => same(reduce::<3>(integers(&args[0])), expected, integers),
        "planeToFourIndices" => same(
            plane_to_four_indices(integers(&args[0])),
            expected,
            integers,
        ),
        "planeFromFourIndices" => same(
            plane_from_four_indices(integers(&args[0])),
            expected,
            integers,
        ),
        "directionToFourIndices" => same(
            direction_to_four_indices(integers(&args[0])),
            expected,
            integers,
        ),
        "directionFromFourIndices" => same(
            direction_from_four_indices(integers(&args[0])),
            expected,
            integers,
        ),
        "zoneAxis" => match (zone_axis(integers(&args[0]), integers(&args[1])), expected) {
            (Ok(z), Some(e)) => z == (!e.is_null()).then(|| integers(e)),
            (Err(_), None) => true,
            _ => false,
        },
        "millerIndices" => {
            let letter = |l: &str| args[1].get(l).and_then(Value::as_i64);
            let values = MillerValues {
                h: letter("h"),
                k: letter("k"),
                l: letter("l"),
            };
            let face = args[0]
                .as_str()
                .expect("a string")
                .parse::<SymbolicIndices>()
                .and_then(|s| s.substitute(values));
            same(face, expected, integers)
        }
        _ => return None,
    })
}

fn check_space(pin: &ApiPin) -> bool {
    if let Some(result) = check_indices(pin) {
        return result;
    }
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    let parameters = |p: &Value| CellParameters {
        a: number(&p["a"]),
        b: number(&p["b"]),
        c: number(&p["c"]),
        alpha: number(&p["alpha"]),
        beta: number(&p["beta"]),
        gamma: number(&p["gamma"]),
    };
    match pin.name.as_str() {
        "latticeFromParameters" => match (parameters(&args[0]).lattice(), expected) {
            (Ok(l), Some(e)) => close_matrix(l.basis(), &matrix::<3>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        "isValidCell" => {
            let angles = CellAngles {
                alpha: number(&args[0]["alpha"]),
                beta: number(&args[0]["beta"]),
                gamma: number(&args[0]["gamma"]),
            };
            let min = args
                .get(1)
                .and_then(|o| o.get("minVolumeRatio"))
                .map_or(0.0, number);
            match (angles.is_cell_with_volume_ratio(min), expected) {
                (Ok(b), Some(e)) => Some(b) == e.as_bool(),
                (Err(_), None) => true,
                _ => false,
            }
        }
        _ => {
            let lattice = Lattice::<3>::new(matrix::<3>(&args[0]));
            let Ok(lattice) = lattice else {
                return expected.is_none();
            };
            match (pin.name.as_str(), expected) {
                ("latticeParameters", Some(e)) => {
                    let p = lattice.parameters();
                    let pinned = parameters(e);
                    [
                        (p.a, pinned.a),
                        (p.b, pinned.b),
                        (p.c, pinned.c),
                        (p.alpha, pinned.alpha),
                        (p.beta, pinned.beta),
                        (p.gamma, pinned.gamma),
                    ]
                    .iter()
                    .all(|&(a, b)| close(a, b))
                }
                ("metricTensor", e) => match (lattice.metric(), e) {
                    (Ok(g), Some(e)) => close_matrix(&g, &matrix::<3>(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("reciprocalBasis", e) => match (lattice.reciprocal(), e) {
                    (Ok(r), Some(e)) => close_matrix(&r, &matrix::<3>(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("angleBetweenDirections", e) => match (
                    lattice.angle_between_directions(array(&args[1]), array(&args[2])),
                    e,
                ) {
                    (Ok(a), Some(e)) => close(a, number(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("angleBetweenPlanes", e) => match (
                    lattice.angle_between_planes(array(&args[1]), array(&args[2])),
                    e,
                ) {
                    (Ok(a), Some(e)) => close(a, number(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                ("faceNormal", e) => match (lattice.face_normal(array(&args[1])), e) {
                    (Ok(n), Some(e)) => close_vector(&n, &array(e)),
                    (Err(_), None) => true,
                    _ => false,
                },
                (_, None) => false,
                (name, Some(_)) => panic!("no check for {name}"),
            }
        }
    }
}

fn check_plane(pin: &ApiPin) -> bool {
    let args = pin.args.as_ref().expect("a call");
    let expected = value(pin);
    let parameters = |p: &Value| PlaneCellParameters {
        a: number(&p["a"]),
        b: number(&p["b"]),
        gamma: number(&p["gamma"]),
    };
    if pin.name == "latticeFromParameters" {
        return match (parameters(&args[0]).lattice(), expected) {
            (Ok(l), Some(e)) => close_matrix(l.basis(), &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        };
    }
    let Ok(lattice) = Lattice::<2>::new(matrix::<2>(&args[0])) else {
        return expected.is_none();
    };
    match (pin.name.as_str(), expected) {
        ("latticeParameters", Some(e)) => {
            let (p, pinned) = (lattice.parameters(), parameters(e));
            close(p.a, pinned.a) && close(p.b, pinned.b) && close(p.gamma, pinned.gamma)
        }
        ("metricTensor", e) => match (lattice.metric(), e) {
            (Ok(g), Some(e)) => close_matrix(&g, &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        ("reciprocalBasis", e) => match (lattice.reciprocal(), e) {
            (Ok(r), Some(e)) => close_matrix(&r, &matrix::<2>(e)),
            (Err(_), None) => true,
            _ => false,
        },
        (name, _) => panic!("no check for {name} of the plane"),
    }
}

#[test]
fn the_lattice_functions_answer_as_symcrys_pins_them() {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| NAMES.contains(&p.name.as_str()) && p.entry != "symcrys/magnetic")
        .collect();
    assert!(pins.len() >= 22, "{} pins", pins.len());
    for pin in &pins {
        let ok = if pin.entry == "symcrys/plane" {
            check_plane(pin)
        } else {
            check_space(pin)
        };
        assert!(
            ok,
            "{} {} {:?}: {:?}",
            pin.entry, pin.name, pin.args, pin.outcome
        );
    }
}

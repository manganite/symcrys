//! The lattice functions give the answers that symcrys pins (`api.pins.json`, numbers rounded to
//! 12 decimals): cells from and to parameters, metric tensors and reciprocal bases in the plane;
//! the changes between the cells of a lattice of `symcrys/magnetic`, and the changes of coordinates
//! of `symcrys/magnetic` and `symcrys/plane`. The entry point `symcrys` is replayed by
//! `api_pins.rs`, whose layer reads the cells for the changes between cells here too.

mod common;

use common::compat::symcrys::cell;
use common::pins::{ApiPin, Outcome, api_pins};
use serde_json::Value;
use symcrys_next::{
    BravaisLattice, CoordinateChange, Error, Lattice, Matrix, Rational, Tolerance, Vector,
    cell_transformation, plane::PlaneCellParameters,
};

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

/// The text between `before` and `after` in a message.
fn between<'a>(message: &'a str, before: &str, after: &str) -> &'a str {
    let start = message.find(before).expect("the text before") + before.len();
    let end = message[start..].find(after).expect("the text after") + start;
    &message[start..end]
}

/// Whether a change of coordinates is refused with the data of symcrys's message: "the linear
/// part P is not rational within the tolerance t: its entry x is no fraction with a denominator of
/// at most d".
fn refused_as_pinned<const N: usize>(
    pin: &ApiPin,
    change: &symcrys_next::Result<CoordinateChange<N>>,
) -> bool {
    let Outcome::Error { message, .. } = &pin.outcome else {
        return false;
    };
    let Err(Error::NotRational {
        entry,
        tolerance,
        largest_denominator,
    }) = change
    else {
        return false;
    };
    let pinned_tolerance: f64 = between(message, "within the tolerance ", ":")
        .parse()
        .unwrap();
    let pinned_entry: f64 = between(message, "its entry ", " is no").parse().unwrap();
    let pinned_bound: i64 = between(message, "at most ", ".").parse().unwrap();
    entry.to_bits() == pinned_entry.to_bits()
        && tolerance.to_bits() == pinned_tolerance.to_bits()
        && *largest_denominator == pinned_bound
}

/// The pin's answer: `Some(value)`, or `None` for a pinned error.
fn value(pin: &ApiPin) -> Option<&Value> {
    match &pin.outcome {
        Outcome::Value(v) => Some(v),
        Outcome::Error { .. } => None,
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
fn the_lattice_functions_of_the_plane_answer_as_symcrys_pins_them() {
    let names = [
        "latticeFromParameters",
        "latticeParameters",
        "metricTensor",
        "reciprocalBasis",
    ];
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| names.contains(&p.name.as_str()) && p.entry == "symcrys/plane")
        .collect();
    assert!(pins.len() >= 4, "{} pins", pins.len());
    for pin in &pins {
        assert!(
            check_plane(pin),
            "{} {} {:?}: {:?}",
            pin.entry,
            pin.name,
            pin.args,
            pin.outcome
        );
    }
}

#[test]
fn the_cell_transformations_of_the_magnetic_entry_point_answer_as_symcrys_pins_them() {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| p.name == "cellTransformation" && p.entry == "symcrys/magnetic")
        .collect();
    assert_eq!(pins.len(), 2);
    for pin in &pins {
        let args = pin.args.as_ref().expect("a call");
        let lattice: BravaisLattice = args[0].as_str().unwrap().parse().unwrap();
        let change = cell_transformation(
            cell(lattice, &args[1]).unwrap(),
            cell(lattice, &args[2]).unwrap(),
        )
        .unwrap();
        let pinned = matrix::<3>(&value(pin).expect("a value")["linearPart"]);
        let got = change.linear_part().map(Rational::to_f64);
        assert!(close_matrix(&got, &pinned), "{:?}: {got:?}", pin.args);
    }
}

/// A quantity changed in floating point.
type Map<const N: usize> =
    fn(&CoordinateChange<N>, &Vector<f64, N>) -> symcrys_next::Result<Vector<f64, N>>;

/// One change of coordinates of a pin in `N` dimensions: the inverse pair and the points,
/// directions, planes and the metric; the operations are compared with their pins in
/// `op_pins.rs`.
fn check_change<const N: usize>(pin: &ApiPin) -> bool {
    let args = pin.args.as_ref().expect("a call");
    let t = &args[0];
    let linear = matrix::<N>(&t["linearPart"]);
    let shift = t.get("originShift").map_or([0.0; N], array::<N>);
    let tolerance = args
        .get(2)
        .and_then(|o| o.get("tolerance"))
        .map_or(Tolerance::default(), |v| Tolerance::new(number(v)).unwrap());
    let change = CoordinateChange::from_f64(&linear, &Vector::new(shift), tolerance);
    let Some(expected) = value(pin) else {
        return refused_as_pinned(pin, &change);
    };
    let change = change.unwrap();
    let back = change.inverse().unwrap();
    let inverse = &expected["inverse"];
    let mut ok = close_matrix(
        &back.linear_part().map(Rational::to_f64),
        &matrix::<N>(&inverse["linearPart"]),
    ) && close_vector(
        &back.origin_shift().to_f64(),
        &array::<N>(&inverse["originShift"]),
    );
    let quantities = &args[1];
    let list = |name: &str| -> Vec<[f64; N]> {
        quantities.get(name).map_or(Vec::new(), |v| {
            v.as_array().unwrap().iter().map(array::<N>).collect()
        })
    };
    let maps: [(&str, Map<N>); 3] = [
        ("points", CoordinateChange::point_f64),
        ("directions", CoordinateChange::direction_f64),
        ("planes", CoordinateChange::plane_f64),
    ];
    for (name, map) in maps {
        let (given, pinned) = (list(name), list_of::<N>(&expected[name]));
        assert_eq!(given.len(), pinned.len(), "{name}");
        for (x, pinned) in given.iter().zip(pinned) {
            ok &= close_vector(&map(&change, &Vector::new(*x)).unwrap(), &pinned);
        }
    }
    if let Some(g) = quantities.get("metric") {
        ok &= close_matrix(
            &change.metric(&matrix::<N>(g)).unwrap(),
            &matrix::<N>(&expected["metric"]),
        );
    }
    ok
}

fn list_of<const N: usize>(v: &Value) -> Vec<[f64; N]> {
    v.as_array()
        .map_or(Vec::new(), |a| a.iter().map(array::<N>).collect())
}

#[test]
fn the_changes_of_coordinates_of_the_magnetic_and_the_plane_entry_points_answer_as_symcrys_pins_them()
 {
    let pins: Vec<ApiPin> = api_pins()
        .into_iter()
        .filter(|p| p.name == "changeOfCoordinates" && p.entry != "symcrys")
        .collect();
    assert_eq!(pins.len(), 8);
    for pin in &pins {
        let ok = if pin.entry == "symcrys/plane" {
            check_change::<2>(pin)
        } else {
            check_change::<3>(pin)
        };
        assert!(ok, "{} {:?}: {:?}", pin.entry, pin.args, pin.outcome);
    }
}

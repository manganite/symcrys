//! Operations change with the coordinate system as symcrys pins (`api.pins.json`, numbers rounded
//! to 12 decimals): the operations of the pins of `changeOfCoordinates` of the three entry points,
//! W′ exact, w′ unreduced, the time reversal kept.

mod common;

use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::lattice::CoordinateChange;
use symcrys_next::math::{Matrix, Rational, Vector};
use symcrys_next::op::{AffineOp, Magnetic, TimeReversal};
use symcrys_next::tolerances::Tolerance;

fn number(v: &Value) -> f64 {
    v.as_f64().expect("a number")
}

fn array<const N: usize>(v: &Value) -> [f64; N] {
    let a = v.as_array().expect("an array");
    assert_eq!(a.len(), N, "{v}");
    std::array::from_fn(|i| number(&a[i]))
}

fn integers<const N: usize>(v: &Value) -> Matrix<i64, N> {
    let rows = v.as_array().expect("rows");
    assert_eq!(rows.len(), N, "{v}");
    Matrix::new(std::array::from_fn(|i| {
        let row = rows[i].as_array().expect("a row");
        std::array::from_fn(|j| row[j].as_i64().expect("an integer"))
    }))
}

/// Equal to the pinned value, which is rounded to 12 decimals.
fn close(actual: f64, pinned: f64) -> bool {
    (actual - pinned).abs() <= 1e-12 * pinned.abs().max(1.0)
}

/// An operation of a pin: `matrix`, `translation` (0 where absent; the pinned inputs are exact
/// binary fractions) and, for the magnetic entry point, `timeReversal`.
fn operation<const N: usize, T: TimeReversal>(
    v: &Value,
    reversal: impl Fn(&Value) -> T,
) -> AffineOp<N, T> {
    let translation = v.get("translation").map_or([0.0; N], array::<N>);
    AffineOp::new(
        integers(&v["matrix"]),
        Vector::new(translation.map(|x| Rational::from_f64(x).unwrap())),
        reversal(v),
    )
    .unwrap()
}

/// Checks the operations of one pin in `N` dimensions; the number of operations checked.
fn check<const N: usize, T: TimeReversal>(
    args: &[Value],
    expected: &Value,
    reversal: impl Fn(&Value) -> T + Copy,
) -> usize {
    let t = &args[0];
    let rows = t["linearPart"].as_array().expect("rows");
    let linear = Matrix::new(std::array::from_fn(|i| array::<N>(&rows[i])));
    let shift = t.get("originShift").map_or([0.0; N], array::<N>);
    let change =
        CoordinateChange::from_f64(&linear, &Vector::new(shift), Tolerance::default()).unwrap();
    let given = args[1]["operations"].as_array().expect("operations");
    let pinned = expected["operations"].as_array().expect("operations");
    assert_eq!(given.len(), pinned.len());
    for (g, p) in given.iter().zip(pinned) {
        let changed = operation::<N, T>(g, reversal).transformed(&change).unwrap();
        assert_eq!(changed.linear_part(), &integers::<N>(&p["matrix"]), "{g}");
        let w = changed.translation_part().map(Rational::to_f64);
        let pinned_w = array::<N>(&p["translation"]);
        assert!(
            w.components()
                .iter()
                .zip(pinned_w)
                .all(|(&a, b)| close(a, b)),
            "{g}: {w:?} against {pinned_w:?}"
        );
        assert_eq!(changed.time_reversal(), reversal(p), "{g}");
    }
    given.len()
}

#[test]
fn operations_change_as_pinned() {
    let mut pins = 0;
    let mut operations = 0;
    for pin in api_pins() {
        if pin.name != "changeOfCoordinates" {
            continue;
        }
        let args = pin.args.as_ref().expect("a call");
        if args[1].get("operations").is_none() {
            continue;
        }
        let Outcome::Value(expected) = &pin.outcome else {
            panic!("a pinned change of operations without an answer: {args:?}");
        };
        operations += match pin.entry.as_str() {
            "symcrys" => check::<3, _>(args, expected, |_| symcrys_next::op::NonMagnetic),
            "symcrys/magnetic" => check::<3, _>(args, expected, |v| {
                Magnetic(v.get("timeReversal").is_some_and(|t| t.as_bool().unwrap()))
            }),
            "symcrys/plane" => check::<2, _>(args, expected, |_| symcrys_next::op::NonMagnetic),
            other => panic!("an entry point {other}"),
        };
        pins += 1;
    }
    assert_eq!((pins, operations), (4, 48 + 48 + 12 + 8));
}

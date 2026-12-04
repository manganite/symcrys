//! The residual operations give what symcrys gives: every `residualOperationsOf` pin of the plane,
//! by the indices of the kept operations, a pinned error being a kept set that is not closed
//! (`Error::NotClosed`). The entry points `symcrys` and `symcrys/magnetic` are replayed by
//! `api_pins.rs`; a set of a crystal class that is not closed is refused here with the typed
//! error and the operations symcrys names.

mod common;

use common::pins::{Outcome, api_pins};
use serde_json::Value;
use symcrys_next::{
    Error, Lattice, Matrix, NonMagnetic, PointOp, Tolerance, residual_operations_of,
};

fn integers(v: &Value) -> [[i64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| v[i][j].as_i64().unwrap()))
}

fn numbers(v: &Value) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| v[i][j].as_f64().unwrap()))
}

/// The operations a message of symcrys names: "operation a and operation b keep …, their product,
/// operation c, does not".
fn named_operations(message: &str) -> Vec<usize> {
    message
        .split("operation ")
        .skip(1)
        .map(|t| t.split(|c: char| !c.is_ascii_digit()).next().unwrap())
        .map(|t| t.parse().unwrap())
        .collect()
}

#[test]
fn a_kept_set_of_a_crystal_class_that_is_not_closed_is_refused_naming_the_operations_of_symcrys() {
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.name == "residualOperationsOf" && p.entry == "symcrys")
    {
        let args = pin.args.as_ref().unwrap();
        let list = args[0].as_array().unwrap();
        let Outcome::Error { message, .. } = &pin.outcome else {
            continue;
        };
        if list.len() == 1 {
            continue;
        }
        let lattice = Lattice::new(Matrix::new(numbers(&args[1]))).unwrap();
        let ops: Vec<PointOp<3>> = list
            .iter()
            .map(|o| PointOp::new(Matrix::new(integers(&o["matrix"])), (), NonMagnetic).unwrap())
            .collect();
        let Err(Error::NotClosed {
            left,
            right,
            product,
        }) = residual_operations_of(&ops, &lattice, Tolerance::default())
        else {
            panic!("{args:?}")
        };
        assert_eq!(
            vec![left, right, product],
            named_operations(message),
            "{args:?}"
        );
        n += 1;
    }
    assert_eq!(n, 1);
}

fn plane_matrix(v: &Value) -> [[i64; 2]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| v[i][j].as_i64().unwrap()))
}

#[test]
fn every_pinned_residual_operation_of_the_plane_is_that_of_symcrys() {
    // symcrys takes operations with their translations and keeps the records; the crate decides by
    // the linear parts, as symcrys does, and gives the indices.
    let mut n = 0;
    for pin in api_pins()
        .iter()
        .filter(|p| p.name == "residualOperationsOf" && p.entry == "symcrys/plane")
    {
        let args = pin.args.as_ref().unwrap();
        let basis: [[f64; 2]; 2] =
            std::array::from_fn(|i| std::array::from_fn(|j| args[1][i][j].as_f64().unwrap()));
        let lattice = Lattice::new(Matrix::new(basis)).unwrap();
        let ops: Vec<PointOp<2>> = args[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| {
                PointOp::new(Matrix::new(plane_matrix(&o["matrix"])), (), NonMagnetic).unwrap()
            })
            .collect();
        let got = residual_operations_of(&ops, &lattice, Tolerance::default());
        match &pin.outcome {
            Outcome::Value(v) => {
                let pinned: Vec<usize> = v["indices"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| usize::try_from(i.as_u64().unwrap()).unwrap())
                    .collect();
                assert_eq!(got, Ok(pinned), "{args:?}");
            }
            Outcome::Error { message, .. } => {
                let named = named_operations(message);
                let Err(Error::NotClosed {
                    left,
                    right,
                    product,
                }) = got
                else {
                    panic!("{got:?}")
                };
                assert_eq!(vec![left, right, product], named, "{args:?}");
            }
        }
        n += 1;
    }
    assert_eq!(n, 18);
}

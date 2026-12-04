//! A kept set of operations of a crystal class that is not closed is refused with the typed error
//! (`Error::NotClosed`) and the operations symcrys names in its pinned message. Every pin of
//! `residualOperationsOf` is replayed by `api_pins.rs`.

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

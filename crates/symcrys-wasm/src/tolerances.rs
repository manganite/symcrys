//! The constants of the module `tolerances` of the crate and `EPSILON` (`crates/MAPPING.md`,
//! "Tolerances", decision 13), which the layer in TypeScript reads once, when the module is
//! initialised, into the namespace `tolerances` and the constant `EPSILON`.

use serde::Serialize;
use symcrys::tolerances::{
    CALLER_GROUP_ORDER, CRYSTAL_CLASS_ORDER, EXACT_DENOMINATOR, EXACT_FRACTION_EPSILON,
    EXACT_GROUP_MATCH, FLAT_CELL_RATIO, HALF_LEAST_DISTANCE, IDEAL_PASSES, IDEAL_RESIDUAL,
    LARGEST_EXACT_COUNT, LINE_POINT_GROUP_ORDER, MAGNETIC_POINT_GROUP_ORDER, NEAR_COPIES_FACTOR,
    PLANE_POINT_GROUP_ORDER, SYMMETRY_ELEMENTS,
};
use symcrys::{Directions, EPSILON, IntrinsicSymmetry, Metric, Operations, Points, ToleranceKind};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, count_result, integer_result, to_js};

/// The constants, each a `number`, by the names of the crate (`ToleranceConstants` in TypeScript).
#[derive(Serialize)]
#[allow(non_snake_case)]
struct Constants {
    EPSILON: f64,
    CALLER_GROUP_ORDER: f64,
    CRYSTAL_CLASS_ORDER: f64,
    EXACT_DENOMINATOR: f64,
    EXACT_FRACTION_EPSILON: f64,
    EXACT_GROUP_MATCH: f64,
    FLAT_CELL_RATIO: f64,
    HALF_LEAST_DISTANCE: f64,
    IDEAL_PASSES: f64,
    IDEAL_RESIDUAL: f64,
    LARGEST_EXACT_COUNT: f64,
    LINE_POINT_GROUP_ORDER: f64,
    MAGNETIC_POINT_GROUP_ORDER: f64,
    NEAR_COPIES_FACTOR: f64,
    PLANE_POINT_GROUP_ORDER: f64,
    SYMMETRY_ELEMENTS: f64,
    OPERATIONS_TOLERANCE_BOUND: f64,
    DIRECTIONS_TOLERANCE_BOUND: f64,
    POINTS_TOLERANCE_BOUND: f64,
    METRIC_TOLERANCE_BOUND: f64,
    INTRINSIC_SYMMETRY_TOLERANCE_BOUND: f64,
}

#[wasm_bindgen(typescript_custom_section)]
const CONSTANTS: &str = r"
/** The constants of the module `tolerances` of the crate and `EPSILON`, by their names. */
export type ToleranceConstants = Record<
  | 'EPSILON' | 'CALLER_GROUP_ORDER' | 'CRYSTAL_CLASS_ORDER' | 'EXACT_DENOMINATOR'
  | 'EXACT_FRACTION_EPSILON' | 'EXACT_GROUP_MATCH' | 'FLAT_CELL_RATIO' | 'HALF_LEAST_DISTANCE'
  | 'IDEAL_PASSES' | 'IDEAL_RESIDUAL' | 'LARGEST_EXACT_COUNT' | 'LINE_POINT_GROUP_ORDER'
  | 'MAGNETIC_POINT_GROUP_ORDER' | 'NEAR_COPIES_FACTOR' | 'PLANE_POINT_GROUP_ORDER'
  | 'SYMMETRY_ELEMENTS' | 'OPERATIONS_TOLERANCE_BOUND' | 'DIRECTIONS_TOLERANCE_BOUND'
  | 'POINTS_TOLERANCE_BOUND' | 'METRIC_TOLERANCE_BOUND' | 'INTRINSIC_SYMMETRY_TOLERANCE_BOUND',
  number
>;
";

/// The constants of the crate, read by the initialisation of the layer in TypeScript.
///
/// # Errors
///
/// None: every constant is a number that a `number` holds exactly.
#[wasm_bindgen(unchecked_return_type = "ToleranceConstants")]
pub fn tolerance_constants() -> Result<JsValue, JsValue> {
    const OPERATION: &str = "tolerances";
    Ok(to_js(&Constants {
        EPSILON,
        CALLER_GROUP_ORDER: count_result(CALLER_GROUP_ORDER, OPERATION)?,
        CRYSTAL_CLASS_ORDER: count_result(CRYSTAL_CLASS_ORDER, OPERATION)?,
        EXACT_DENOMINATOR: integer_result(EXACT_DENOMINATOR, OPERATION)?,
        EXACT_FRACTION_EPSILON,
        EXACT_GROUP_MATCH,
        FLAT_CELL_RATIO,
        HALF_LEAST_DISTANCE,
        IDEAL_PASSES: count_result(IDEAL_PASSES, OPERATION)?,
        IDEAL_RESIDUAL,
        // 2⁵³ − 1, which an `i64` holds, beyond the counts of 32 bits (`usize` in WebAssembly).
        LARGEST_EXACT_COUNT: integer_result(
            i64::try_from(LARGEST_EXACT_COUNT).map_err(|_| Refusal::result_overflow(OPERATION))?,
            OPERATION,
        )?,
        LINE_POINT_GROUP_ORDER: count_result(LINE_POINT_GROUP_ORDER, OPERATION)?,
        MAGNETIC_POINT_GROUP_ORDER: count_result(MAGNETIC_POINT_GROUP_ORDER, OPERATION)?,
        NEAR_COPIES_FACTOR,
        PLANE_POINT_GROUP_ORDER: count_result(PLANE_POINT_GROUP_ORDER, OPERATION)?,
        SYMMETRY_ELEMENTS: count_result(SYMMETRY_ELEMENTS, OPERATION)?,
        OPERATIONS_TOLERANCE_BOUND: Operations::BOUND,
        DIRECTIONS_TOLERANCE_BOUND: Directions::BOUND,
        POINTS_TOLERANCE_BOUND: Points::BOUND,
        METRIC_TOLERANCE_BOUND: Metric::BOUND,
        INTRINSIC_SYMMETRY_TOLERANCE_BOUND: IntrinsicSymmetry::BOUND,
    }))
}

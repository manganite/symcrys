//! Values written through `serde` are read back as the same value, bit for bit, over the whole
//! range of their numbers: rationals up to 2⁶³ − 1, floating-point numbers from the subnormal
//! range to `f64::MAX`.
#![cfg(feature = "serde")]

use std::fmt::Debug;

use proptest::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use symcrys_next::{
    AffineOp, CartesianOp, CatalogueKey, CoordinateChange, CrystalClass, Lattice, Matrix, Rational,
    Vector,
};

fn read_back<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) -> T {
    let text = serde_json::to_string(value).expect("every value type is written");
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{value:?} written as {text}: {e}"))
}

/// Integers over the whole range, with weight at the ends.
fn integer() -> impl Strategy<Value = i64> {
    prop_oneof![
        -1000_i64..=1000,
        Just(i64::MAX),
        Just(-i64::MAX),
        Just(i64::MIN),
        any::<i64>(),
    ]
}

fn rational() -> impl Strategy<Value = Rational> {
    (integer(), integer()).prop_filter_map("a rational in range", |(n, d)| Rational::new(n, d).ok())
}

/// Finite floating-point numbers over the whole range, with weight at the ends and on the
/// subnormal numbers.
fn float() -> impl Strategy<Value = f64> {
    prop_oneof![
        -10.0..10.0,
        Just(f64::MAX),
        Just(-f64::MAX),
        Just(f64::MIN_POSITIVE),
        Just(5e-324),
        Just(-0.0),
        (1_u64..(1 << 52)).prop_map(f64::from_bits),
        any::<f64>().prop_filter("finite", |x| x.is_finite()),
    ]
}

fn matrix() -> impl Strategy<Value = [[f64; 3]; 3]> {
    [
        [float(), float(), float()],
        [float(), float(), float()],
        [float(), float(), float()],
    ]
}

fn same_bits<const N: usize>(a: &Matrix<f64, N>, b: &Matrix<f64, N>) -> bool {
    a.rows()
        .iter()
        .flatten()
        .zip(b.rows().iter().flatten())
        .all(|(x, y)| x.to_bits() == y.to_bits())
}

proptest! {
    #[test]
    fn a_rational_is_read_back(r in rational()) {
        prop_assert_eq!(read_back(&r), r);
    }

    #[test]
    fn a_floating_point_matrix_is_read_back_bit_for_bit(rows in matrix()) {
        let m = Matrix::new(rows);
        prop_assert!(same_bits(&read_back(&m), &m));
    }

    #[test]
    fn a_lattice_is_read_back_bit_for_bit(rows in matrix()) {
        if let Ok(lattice) = Lattice::new(rows) {
            prop_assert!(same_bits(read_back(&lattice).basis(), lattice.basis()));
        }
    }

    #[test]
    fn an_affine_operation_is_read_back(
        class in 0..CrystalClass::ALL.len(),
        index in 0_usize..48,
        translation in [rational(), rational(), rational()],
    ) {
        let operations = CrystalClass::ALL[class].settings()[0].operations();
        let w = *operations[index % operations.len()].linear_part();
        let op = AffineOp::new(w, Vector::new(translation), symcrys_next::NonMagnetic)
            .expect("a unimodular W");
        prop_assert_eq!(read_back(&op), op);
    }

    #[test]
    fn a_change_of_coordinates_is_read_back(
        rows in [[rational(), rational()], [rational(), rational()]],
        exact in [rational(), rational()],
        float in [float(), float()],
    ) {
        let p = Matrix::new(rows);
        if let Ok(change) = CoordinateChange::new(p, Vector::new(exact)) {
            prop_assert_eq!(read_back(&change), change);
        }
        if let Ok(change) = CoordinateChange::with_float_shift(p, Vector::new(float)) {
            prop_assert_eq!(read_back(&change), change);
        }
    }

    #[test]
    fn a_cartesian_operation_is_read_back_bit_for_bit(rows in matrix()) {
        if let Ok(op) = CartesianOp::new(rows, symcrys_next::NonMagnetic) {
            prop_assert!(same_bits(read_back(&op).matrix(), op.matrix()));
        }
    }
}

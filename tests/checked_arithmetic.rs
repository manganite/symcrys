//! Public regressions for checked lattice arithmetic and finite matrix inverses.

use symcrys::linalg::{inverse, matrices_equal, multiply};
use symcrys::{
    AffineOperation, CoordinateQuantities, CoordinateTransformation, ErrorKind, IDENTITY,
    OrbitInput, PointGroupKey, change_of_coordinates, orbit,
};

#[test]
fn lattice_operations_reject_large_non_unimodular_determinants() {
    let d = 1_i64 << 43;
    // Determinant 2^129 + 1, which wraps to 1 in unchecked i128 arithmetic.
    let matrix = [[d, 0, 1], [1, d, 0], [0, 1, d]];
    let quantities =
        CoordinateQuantities::default().with_operations(vec![AffineOperation::new(matrix)]);
    let error =
        change_of_coordinates(&CoordinateTransformation::new(IDENTITY), &quantities).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    assert_eq!(
        symcrys::residual_operations_of(&[matrix], IDENTITY)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );
}

#[test]
fn orbit_reports_unrepresentable_indices() {
    for input in [
        OrbitInput::Uvw([i64::MIN, 0, 0]),
        OrbitInput::Hkl([i64::MIN, 0, 0]),
    ] {
        assert_eq!(
            orbit(PointGroupKey::PgBar1, input).unwrap_err().kind(),
            ErrorKind::ArithmeticOverflow
        );
    }
    assert_eq!(
        orbit(PointGroupKey::Pg1, OrbitInput::Uvw([i64::MIN, 0, 0]))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn plane_determinant_allows_cancelling_wide_products() {
    use symcrys::plane::{PlaneOperation, PlaneOperationKind, describe_operations_of};

    let n = 4_000_000_000;
    let reflection = PlaneOperation::new([[n, n - 1], [-n - 1, -n]], [0.0; 2]);
    let descriptions = describe_operations_of(&[reflection]).unwrap();
    assert_eq!(descriptions[0].kind, PlaneOperationKind::Reflection);
}

#[test]
fn plane_description_rejects_out_of_range_matrix_entries() {
    use symcrys::plane::{PlaneOperation, describe_operations_of};

    let operation = PlaneOperation::new([[1, i64::MIN], [0, -1]], [0.0; 2]);
    assert_eq!(
        describe_operations_of(&[operation]).unwrap_err().kind(),
        ErrorKind::ArithmeticOverflow
    );
}

#[test]
fn inverse_scales_without_an_overflowing_column_length() {
    let h = f64::MAX;
    let matrix = [[h, 0.0, 0.0], [h, h, 0.0], [0.0, 0.0, h]];
    assert!(matrices_equal(
        multiply(matrix, inverse(matrix).unwrap()),
        IDENTITY
    ));
    let mut tiny = IDENTITY;
    tiny[0][0] = 1e-320;
    assert_eq!(
        inverse(tiny).unwrap_err().kind(),
        ErrorKind::ArithmeticOverflow
    );
}

#[test]
fn non_finite_entries_never_compare_equal() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut matrix = IDENTITY;
        matrix[0][0] = value;
        assert!(!matrices_equal(matrix, IDENTITY));
        assert!(!matrices_equal(matrix, matrix));
    }
}

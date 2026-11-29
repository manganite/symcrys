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

#[test]
#[allow(clippy::float_cmp, clippy::cast_precision_loss)]
fn integer_cells_keep_exact_metric_and_correctly_rounded_reciprocal_basis() {
    let cells_3d: [[[i64; 3]; 3]; 3] = [
        [[1, 1, 1], [0, 2, 3], [0, 0, 5]],
        [[3, -1, 2], [1, 4, 0], [-2, 1, 5]],
        [[2, -3, 1], [4, 1, -2], [-1, 5, 3]],
    ];
    for a in cells_3d {
        let af = a.map(|row| row.map(|x| x as f64));
        let expected_g = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                (a[0][i] * a[0][j] + a[1][i] * a[1][j] + a[2][i] * a[2][j]) as f64
            })
        });
        assert_eq!(symcrys::metric_tensor(af).unwrap(), expected_g);
        assert_eq!(symcrys::magnetic::metric_tensor(af).unwrap(), expected_g);

        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        let cofactor = |i: usize, j: usize| -> i64 {
            let r0 = usize::from(i == 0);
            let r1 = if i == 2 { 1 } else { 2 };
            let c0 = usize::from(j == 0);
            let c1 = if j == 2 { 1 } else { 2 };
            let minor = a[r0][c0] * a[r1][c1] - a[r0][c1] * a[r1][c0];
            if (i + j).is_multiple_of(2) {
                minor
            } else {
                -minor
            }
        };
        let expected_rec = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let v = (cofactor(i, j) as f64) / (det as f64);
                if v == 0.0 { 0.0 } else { v }
            })
        });
        assert_eq!(symcrys::reciprocal_basis(af).unwrap(), expected_rec);
        assert_eq!(
            symcrys::magnetic::reciprocal_basis(af).unwrap(),
            expected_rec
        );
    }

    let cells_2d: [[[i64; 2]; 2]; 3] = [[[1, 2], [0, 1]], [[3, -1], [2, 7]], [[-4, 3], [5, -2]]];
    for a in cells_2d {
        let af = a.map(|row| row.map(|x| x as f64));
        let expected_g = std::array::from_fn(|i| {
            std::array::from_fn(|j| (a[0][i] * a[0][j] + a[1][i] * a[1][j]) as f64)
        });
        assert_eq!(symcrys::plane::metric_tensor(af).unwrap(), expected_g);

        let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
        let adj_t = [[a[1][1], -a[1][0]], [-a[0][1], a[0][0]]];
        let expected_rec = adj_t.map(|row| {
            row.map(|x| {
                let v = (x as f64) / (det as f64);
                if v == 0.0 { 0.0 } else { v }
            })
        });
        assert_eq!(symcrys::plane::reciprocal_basis(af).unwrap(), expected_rec);
    }
}

#[test]
#[allow(clippy::float_cmp)]
fn metric_tensor_preserves_tiny_off_diagonal_and_hexagonal_directions() {
    let basis3 = [[1e150, 0.0, 0.0], [1e-300, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert_eq!(symcrys::metric_tensor(basis3).unwrap()[0][1], 1e-300);
    assert_eq!(
        symcrys::magnetic::metric_tensor(basis3).unwrap()[0][1],
        1e-300
    );
    let basis2 = [[1e150, 0.0], [1e-300, 1.0]];
    assert_eq!(symcrys::plane::metric_tensor(basis2).unwrap()[0][1], 1e-300);

    for key in [
        PointGroupKey::Pg6OverMmm,
        PointGroupKey::Pg622,
        PointGroupKey::PgBar6M2,
        PointGroupKey::Pg6Mm,
    ] {
        let dirs = symcrys::symmetry_directions(key);
        let dir010 = dirs
            .iter()
            .flat_map(|p| &p.directions)
            .find(|d| d.lattice == [0, 1, 0])
            .unwrap();
        // The unit vector of the column (-1/2, 0.8660254037844386, 0) of the hexagonal basis goes
        // through `f64::hypot`, which rounds the norm to 1 where it is correctly rounded and to the
        // next double below 1 on some CPUs; any other value, like that of a normalisation without
        // power-of-two scaling (0.8660254037844385), is wrong.
        let column = [-0.5, 0.866_025_403_784_438_6, 0.0];
        let accepted = [1.0, 1.0 - f64::EPSILON / 2.0].map(|n: f64| column.map(|x| x / n));
        assert!(
            accepted.contains(&dir010.cartesian),
            "{key}: {:?} is neither of {accepted:?}",
            dir010.cartesian
        );
    }
}

#[test]
fn plane_wyckoff_distances_handle_extreme_aspect_ratios() {
    use symcrys::plane::{PlaneGroupKey, WyckoffDistanceOptions, wyckoff_distances_with};

    let (s30, c30) = 30.0_f64.to_radians().sin_cos();
    let rotate = |b: [[f64; 2]; 2]| {
        [
            [c30 * b[0][0] - s30 * b[1][0], c30 * b[0][1] - s30 * b[1][1]],
            [s30 * b[0][0] + c30 * b[1][0], s30 * b[0][1] + c30 * b[1][1]],
        ]
    };

    for r in [1e10_f64, 1e100_f64] {
        let rect = [[r, 0.0], [0.0, 1.0 / r]];
        for basis in [rect, rotate(rect)] {
            let opts = WyckoffDistanceOptions::new().with_basis(basis);
            // pm has mirror lines along b at x = 0 and x = 0.5 (distance = 0.1 * r for x = 0.1)
            let pm = wyckoff_distances_with(PlaneGroupKey::Pm, [0.1, 0.2], &opts).unwrap();
            let line_a = pm.iter().find(|d| d.letter == "a").unwrap();
            assert!((line_a.distance - 0.1 * r).abs() <= 1e-12 * 0.1 * r);

            // p2mm has both point positions and lines along both edges
            let p2mm = wyckoff_distances_with(PlaneGroupKey::P2mm, [0.1, 0.2], &opts).unwrap();
            let pt_a = p2mm.iter().find(|d| d.letter == "a").unwrap();
            assert!((pt_a.distance - 0.1 * r).abs() <= 1e-12 * 0.1 * r);
            // Line e = (x, 0) along a: distance is 0.2 / r (short edge must not be swamped by r!)
            let line_e = p2mm.iter().find(|d| d.letter == "e").unwrap();
            assert!((line_e.distance - 0.2 / r).abs() <= 1e-12 * (0.2 / r));
            // Line g = (0, y) along b: distance is 0.1 * r
            let line_g = p2mm.iter().find(|d| d.letter == "g").unwrap();
            assert!((line_g.distance - 0.1 * r).abs() <= 1e-12 * (0.1 * r));
        }
    }

    // Aspect ratio > 2^2000 is rejected for groups with special positions, but allowed for p1.
    let extreme = [[1e305, 0.0], [0.0, 1e-305]];
    let opts = WyckoffDistanceOptions::new().with_basis(extreme);
    assert_eq!(
        wyckoff_distances_with(PlaneGroupKey::Pm, [0.1, 0.2], &opts)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidGeometry
    );
    assert_eq!(
        wyckoff_distances_with(PlaneGroupKey::P1, [0.1, 0.2], &opts)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn residual_operations_refuse_non_closed_kept_set_and_return_indices() {
    // #316 & #317: cell distorted by two amounts — at default tolerance 1e-5, two kept operations
    // have a dropped product in the input list, so residual_operations_of must refuse.
    let m3m = symcrys::operations(PointGroupKey::PgMBar3M);
    let basis = [
        [1.0, 0.0, 0.0],
        [0.0, (1.0 + 6e-6_f64).sqrt(), 0.0],
        [0.0, 0.0, (1.0 + 12e-6_f64).sqrt()],
    ];
    let err = symcrys::residual_operations_of(&m3m, basis).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidInput);
    assert!(err.to_string().contains("not closed under products"));

    // Smaller tolerance keeps only orthorhombic mmm (8 operations, closed); larger keeps all 48.
    let small = symcrys::residual_operations_of_with(
        &m3m,
        basis,
        symcrys::ToleranceOptions::new().with_tolerance(1e-6),
    )
    .unwrap();
    assert_eq!(small.operations.len(), 8);
    assert_eq!(small.indices.len(), 8);
    for (&idx, op) in small.indices.iter().zip(&small.operations) {
        assert_eq!(m3m[idx], *op);
    }

    // Same closure refusal in 2D plane groups.
    let p4mm = symcrys::plane::operations(symcrys::plane::PlaneGroupKey::P4mm);
    let err_2d = symcrys::plane::residual_operations_of(&p4mm, [[1.0, 5e-6], [0.0, 1.0 + 1e-6]])
        .unwrap_err();
    assert_eq!(err_2d.kind(), ErrorKind::InvalidInput);
    assert!(err_2d.to_string().contains("not closed under products"));
}

#[test]
fn site_symmetry_and_wyckoff_position_decide_integer_inputs_exactly() {
    // #318: [1, 0, 1_000_000] is within 1e-5 of the 4-fold axis [0, 0, 1] of 4mm, but in exact
    // integers it lies only in the mirror plane (multiplicity 4), not on the 4-fold axis (1).
    let site_uvw = symcrys::site_symmetry(
        PointGroupKey::Pg4Mm,
        symcrys::DirectionInput::Uvw([1, 0, 1_000_000]),
    )
    .unwrap();
    assert_eq!(site_uvw.multiplicity, 4);
    assert_eq!(site_uvw.operations.len(), 2);

    let wyck_uvw = symcrys::wyckoff_position(
        PointGroupKey::Pg4Mm,
        symcrys::DirectionInput::Uvw([1, 0, 1_000_000]),
    )
    .unwrap();
    assert_eq!(wyck_uvw.multiplicity, 4);

    let site_hkl = symcrys::site_symmetry(
        PointGroupKey::Pg4Mm,
        symcrys::DirectionInput::Hkl([1, 0, 1_000_000]),
    )
    .unwrap();
    assert_eq!(site_hkl.multiplicity, 4);

    let wyck_hkl = symcrys::wyckoff_position(
        PointGroupKey::Pg4Mm,
        symcrys::DirectionInput::Hkl([1, 0, 1_000_000]),
    )
    .unwrap();
    assert_eq!(wyck_hkl.multiplicity, 4);

    // Invalid tolerance is still rejected even for integer input.
    let bad_tol = symcrys::DirectionSettingOptions::new().with_tolerance(-1.0);
    assert_eq!(
        symcrys::site_symmetry_with(
            PointGroupKey::Pg4Mm,
            symcrys::DirectionInput::Uvw([1, 0, 0]),
            &bad_tol,
        )
        .unwrap_err()
        .kind(),
        ErrorKind::InvalidTolerance
    );
}

#[test]
fn extreme_column_scaling_preserves_representable_inverse_entries() {
    let matrix = [[1e-300, 1e-300, 0.0], [0.0, 1e100, 0.0], [0.0, 0.0, 1.0]];
    let result = inverse(matrix).unwrap();
    assert!((result[0][1] / -1e-100 - 1.0).abs() < 1e-14);
}

#[test]
fn operator_norm_preserves_extreme_finite_scales() {
    use symcrys::linalg::operator_norm;

    for scale in [1e-200, 1e200] {
        let matrix = IDENTITY.map(|row| row.map(|entry| entry * scale));
        assert!((operator_norm(matrix) / scale - 1.0).abs() < 1e-14);
    }
}

#[test]
fn plane_sites_and_orbits_use_wide_operation_determinants() {
    use symcrys::plane::{OrbitEntry, PlaneOperation, SiteInput, orbit_of, site_symmetry_of};

    let n = 4_000_000_000;
    let operations = [
        PlaneOperation::new([[1, 0], [0, 1]], [0.0; 2]),
        PlaneOperation::new([[n, n - 1], [-n - 1, -n]], [0.0; 2]),
    ];
    let input = SiteInput::Point { point: [0.0; 2] };
    let site = site_symmetry_of(&operations, input).unwrap();
    let site = site.as_point().unwrap();
    assert_eq!(site.operations, vec![0, 1]);
    assert_eq!(site.multiplicity, 1);
    let orbit = orbit_of(&operations, input).unwrap();
    assert!(matches!(orbit.as_slice(), [OrbitEntry::Point(p)] if p.operations == [0, 1]));
}

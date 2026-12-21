//! A tensor value: its checks, and the laws of its rotation: the identity keeps it, rotations
//! compose, an improper matrix gives an axial tensor the sign det R, a basis tensor of a form is
//! kept by each operation of its group, and a tensor far from 1 in magnitude gives the bits of the
//! same tensor scaled by a power of 2.

#![allow(clippy::float_cmp)] // the values compared are exact

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass};
use crate::tensor::form::index_flat;
use crate::tensor::{IntrinsicSymmetry, TensorRank};
use crate::tolerances::{Operations, Tolerance};

fn spec(rank: TensorRank, kind: TensorKind, intrinsic: IntrinsicSymmetry) -> TensorSpec {
    TensorSpec::new(rank, kind, intrinsic).unwrap()
}

fn general(rank: TensorRank, kind: TensorKind) -> TensorSpec {
    spec(rank, kind, IntrinsicSymmetry::General)
}

/// Deterministic components without symmetry.
fn raw(rank: TensorRank) -> Vec<f64> {
    let dim = 3_usize.pow(u32::try_from(rank.number()).unwrap());
    #[allow(clippy::cast_precision_loss)]
    (0..dim)
        .map(|n| (1.7 * n as f64 + 0.3).sin() + 0.1 * n as f64)
        .collect()
}

fn orthogonal(m: [[f64; 3]; 3]) -> OrthogonalMatrix<3> {
    OrthogonalMatrix::new(m).unwrap()
}

/// A rotation by `angle` about the unit axis `u`, times `det` (±1).
fn rotation(u: [f64; 3], angle: f64, det: f64) -> [[f64; 3]; 3] {
    let (s, c) = angle.sin_cos();
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let delta = if i == j { 1.0 } else { 0.0 };
            let cross = match (i, j) {
                (0, 1) => -u[2],
                (0, 2) => u[1],
                (1, 0) => u[2],
                (1, 2) => -u[0],
                (2, 0) => -u[1],
                (2, 1) => u[0],
                _ => 0.0,
            };
            det * (c * delta + (1.0 - c) * u[i] * u[j] + s * cross)
        })
    })
}

fn product(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn close(a: &[f64], b: &[f64]) {
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-12, "{a:?} {b:?}");
    }
}

#[test]
fn a_tensor_has_three_to_the_rank_finite_components_with_its_intrinsic_symmetry() {
    let s = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricLastPair,
    );
    let tolerance = Tolerance::default();
    assert!(matches!(
        Tensor::<3>::new_with(s, vec![0.0; 8], tolerance),
        Err(Error::InvalidInput { .. })
    ));
    let mut t = vec![1.0, 2.0, 3.0, 2.0, 5.0, 6.0, 3.0, 6.0, 9.0];
    assert_eq!(
        Tensor::<3>::new_with(s, t.clone(), tolerance)
            .unwrap()
            .components(),
        &t[..]
    );
    t[4] = f64::NAN;
    assert!(matches!(
        Tensor::<3>::new_with(s, t.clone(), tolerance),
        Err(Error::NotFinite { .. })
    ));
    // t_12 and t_21 differ by 0.9 and 1.1 times the tolerance, relative to the largest component.
    let eps = tolerance.value();
    for (factor, holds) in [(0.9, true), (1.1, false)] {
        let mut u = vec![10.0, 2.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        u[3] = 2.0 + factor * eps * 10.0;
        let result = Tensor::<3>::new_with(s, u, tolerance);
        assert_eq!(result.is_ok(), holds, "{factor}");
        if let Err(e) = result {
            assert!(matches!(
                e,
                Error::NotIntrinsicallySymmetric {
                    component: 1,
                    partner: 3,
                    ..
                }
            ));
        }
    }
    // A deviation of exactly the tolerance is refused; a tolerance other than the default holds.
    let loose = Tolerance::<Components>::new(0.25).unwrap();
    let u = vec![1.0, 0.5, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0];
    assert!(matches!(
        Tensor::<3>::new_with(s, u.clone(), loose),
        Err(Error::NotIntrinsicallySymmetric { deviation, .. }) if deviation == 0.25
    ));
    assert!(Tensor::<3>::new_with(s, u, Tolerance::new(0.26).unwrap()).is_ok());
    // Antisymmetry: t_12 = −t_21, the diagonal zero.
    let a = spec(
        TensorRank::Two,
        TensorKind::Axial,
        IntrinsicSymmetry::Antisymmetric,
    );
    assert!(
        Tensor::<3>::new_with(
            a,
            vec![0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            tolerance
        )
        .is_ok()
    );
    assert!(
        Tensor::<3>::new_with(
            a,
            vec![1.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            tolerance
        )
        .is_err()
    );
    // Components near f64::MAX of opposite sign: their difference is not formed unscaled.
    let big = f64::MAX;
    assert!(matches!(
        Tensor::<3>::new_with(s, vec![0.0, big, 0.0, -big, 0.0, 0.0, 0.0, 0.0, 0.0], tolerance),
        Err(Error::NotIntrinsicallySymmetric { deviation, .. }) if deviation == 2.0
    ));
    // The zero tensor has every intrinsic symmetry.
    assert!(Tensor::<3>::new_with(a, vec![0.0; 9], tolerance).is_ok());
}

#[test]
fn the_orthogonal_matrix_is_checked_once() {
    assert!(matches!(
        OrthogonalMatrix::new([[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 1.0]]),
        Err(Error::NotOrthogonal { index: 0, .. })
    ));
    assert!(matches!(
        OrthogonalMatrix::new([[f64::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        Err(Error::NotFinite { .. })
    ));
    // Within the tolerance: an entry off by 0.9 and 1.1 times it, at a tolerance above EPSILON.
    let tolerance = Tolerance::<Operations>::new(1e-3).unwrap();
    for (factor, holds) in [(0.9, true), (1.1, false)] {
        let m = [
            [1.0 + factor * 1e-3 / 2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        assert_eq!(
            OrthogonalMatrix::new_with(m, tolerance).is_ok(),
            holds,
            "{factor}"
        );
    }
    // Below EPSILON the check takes the caller's tolerance as given: |MᵀM − 1| is 2·10⁻⁷ + 10⁻¹⁴.
    let m = [[1.0 + 1e-7, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(OrthogonalMatrix::new_with(m, Tolerance::new(1e-6).unwrap()).is_ok());
    assert!(matches!(
        OrthogonalMatrix::new_with(m, Tolerance::new(1e-12).unwrap()),
        Err(Error::NotOrthogonal { index: 0, .. })
    ));
    assert!(orthogonal(rotation([0.0, 0.0, 1.0], 0.3, 1.0)).is_proper());
    assert!(!orthogonal(rotation([0.0, 0.0, 1.0], 0.3, -1.0)).is_proper());
}

#[test]
fn rotations_compose_and_axial_tensors_take_the_determinant() {
    let r1 = rotation([0.6, 0.0, 0.8], 0.7, 1.0);
    let r2 = rotation([0.0, 0.8, -0.6], -1.9, -1.0);
    let both = product(&r2, &r1);
    for rank in TensorRank::ALL {
        for kind in [TensorKind::Polar, TensorKind::Axial] {
            let t = Tensor::<3>::new(general(rank, kind), raw(rank)).unwrap();
            // The identity keeps every bit.
            let identity = orthogonal([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            assert_eq!(t.rotated(&identity).unwrap(), t);
            // R₂ after R₁ is R₂R₁.
            let stepwise = t
                .rotated(&orthogonal(r1))
                .unwrap()
                .rotated(&orthogonal(r2))
                .unwrap();
            close(
                stepwise.components(),
                t.rotated(&orthogonal(both)).unwrap().components(),
            );
            // Rᵀ takes it back.
            let back = t
                .rotated(&orthogonal(r2))
                .unwrap()
                .rotated(&orthogonal(std::array::from_fn(|i| {
                    std::array::from_fn(|j| r2[j][i])
                })))
                .unwrap();
            close(back.components(), t.components());
            // The inversion: (−1)ⁿ for a polar tensor, (−1)ⁿ⁺¹ for an axial one.
            let inversion = orthogonal([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]);
            let odd = (rank.number() % 2 == 1) != (kind == TensorKind::Axial);
            let sign = if odd { -1.0 } else { 1.0 };
            let expected: Vec<f64> = t.components().iter().map(|x| sign * x).collect();
            assert_eq!(t.rotated(&inversion).unwrap().components(), &expected[..]);
        }
    }
}

#[test]
fn a_basis_tensor_of_a_form_is_kept_by_each_operation_of_its_group() {
    for &class in CrystalClass::ALL {
        let s = class.standard_setting();
        for rank in [TensorRank::One, TensorRank::Two, TensorRank::Three] {
            for kind in [TensorKind::Polar, TensorKind::Axial] {
                let spec = general(rank, kind);
                for row in s.tensor_form(spec).basis() {
                    let t = Tensor::<3>::new(spec, row.clone()).unwrap();
                    for op in s.cartesian_operations() {
                        let m = orthogonal(*op.matrix().rows());
                        close(t.rotated(&m).unwrap().components(), t.components());
                    }
                }
            }
        }
    }
}

#[test]
fn a_tensor_far_from_one_rotates_as_the_tensor_scaled_by_a_power_of_two() {
    let r = orthogonal(rotation([0.48, 0.6, 0.64], 1.1, -1.0));
    for rank in TensorRank::ALL {
        let spec = general(rank, TensorKind::Axial);
        let unit = Tensor::<3>::new(spec, raw(rank)).unwrap();
        let expected = unit.rotated(&r).unwrap();
        for k in [700, -700, 1000, -1000] {
            let scaled: Vec<f64> = raw(rank).iter().map(|x| x * 2f64.powi(k)).collect();
            let t = Tensor::<3>::new(spec, scaled).unwrap();
            let rotated = t.rotated(&r).unwrap();
            for (x, y) in rotated.components().iter().zip(expected.components()) {
                // Exact while the scaled result stays normal.
                assert_eq!(*x, y * 2f64.powi(k), "rank {} 2^{k}", rank.number());
            }
        }
    }
}

#[test]
fn a_component_that_cannot_be_represented_is_refused() {
    let quarter = std::f64::consts::FRAC_PI_4;
    let r = orthogonal(rotation([0.0, 0.0, 1.0], quarter, 1.0));
    let vector = general(TensorRank::One, TensorKind::Polar);
    // (MAX, −MAX, 0) turned by 45° has the component √2·MAX.
    let t = Tensor::<3>::new(vector, vec![f64::MAX, -f64::MAX, 0.0]).unwrap();
    assert!(matches!(t.rotated(&r), Err(Error::OutOfRange { .. })));
    // (MAX/2, MAX/2, 0) turned by 45° is (0, MAX/√2, 0), up to the rounding of cos and sin.
    let t = Tensor::<3>::new(vector, vec![f64::MAX / 2.0, f64::MAX / 2.0, 0.0]).unwrap();
    let rotated = t.rotated(&r).unwrap();
    assert!(rotated.components()[0].abs() < 1e-15 * f64::MAX);
    assert!(rotated.components()[1].is_finite());
    // A sum beyond f64::MAX on the way to a result that is not: 0.9·MAX (1, 1, 1) under the
    // reflection with rows (2, 2, −1)/3, (2, −1, 2)/3, (−1, 2, 2)/3, where 2/3 + 2/3 of it
    // overflows; the result is that of the vector scaled by 2⁻¹⁰⁰⁰, scaled back.
    let m = [
        [2.0 / 3.0, 2.0 / 3.0, -1.0 / 3.0],
        [2.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0],
        [-1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0],
    ];
    let reflection = orthogonal(m);
    let big = 0.9 * f64::MAX;
    let t = Tensor::<3>::new(vector, vec![big; 3]).unwrap();
    let small = Tensor::<3>::new(vector, vec![big * 2f64.powi(-1000); 3]).unwrap();
    let expected: Vec<f64> = small
        .rotated(&reflection)
        .unwrap()
        .components()
        .iter()
        .map(|x| x * 2f64.powi(1000))
        .collect();
    assert_eq!(t.rotated(&reflection).unwrap().components(), &expected[..]);
    assert!(
        expected
            .iter()
            .all(|x| x.is_finite() && *x > 0.8 * f64::MAX)
    );
    // A non-zero component below the subnormal range is refused, not made zero.
    let tilt = orthogonal(rotation([0.0, 0.0, 1.0], 1e-20, 1.0));
    let t = Tensor::<3>::new(vector, vec![f64::from_bits(1), 0.0, 0.0]).unwrap();
    assert!(matches!(t.rotated(&tilt), Err(Error::OutOfRange { .. })));
    // An entry of R below 2⁻¹⁰⁰ takes the computation off the plain path: t₁₁₁₁ = 1 turned about
    // z by 10⁻⁹⁰ has t′₂₂₂₂ = sin⁴ ≈ 10⁻³⁶⁰, refused; by 10⁻⁸⁰ it is about 10⁻³²⁰, given.
    let rank4 = general(TensorRank::Four, TensorKind::Polar);
    let mut c = vec![0.0; 81];
    c[0] = 1.0;
    let t4 = Tensor::<3>::new(rank4, c).unwrap();
    let tiny_turn = orthogonal(rotation([0.0, 0.0, 1.0], 1e-90, 1.0));
    assert!(matches!(
        t4.rotated(&tiny_turn),
        Err(Error::OutOfRange { .. })
    ));
    let small_turn = orthogonal(rotation([0.0, 0.0, 1.0], 1e-80, 1.0));
    let y4 = t4.rotated(&small_turn).unwrap().components()[40];
    assert!(y4 > 0.0 && (y4 / 1e-320 - 1.0).abs() < 1e-3, "{y4}");
    // The smallest subnormal number turned by 90° stays exact.
    let quarter_turn = orthogonal([[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    assert_eq!(
        t.rotated(&quarter_turn).unwrap().components(),
        &[0.0, -f64::from_bits(1), 0.0]
    );
}

#[test]
fn deviations_along_several_swaps_of_the_indices_do_not_add_up_past_the_tolerance() {
    use crate::tensor::VoigtFactor;
    // Totally symmetric of rank 3: around the hexagon of the index permutations of (0, 1, 2) each
    // swap of two neighbours differs by 0.9·10⁻⁵, below the tolerance 10⁻⁵, while t₂₁₀ and t₀₁₂,
    // also related by a swap (of the first and the last index), differ by 2.7·10⁻⁵.
    let symmetric = spec(
        TensorRank::try_from(3).unwrap(),
        TensorKind::Polar,
        IntrinsicSymmetry::TotallySymmetric,
    );
    let tolerance = Tolerance::<Components>::new(1e-5).unwrap();
    let a = 0.9e-5;
    let mut t = vec![0.0; 27];
    t[0] = 1.0;
    for (index, value) in [
        ([0, 1, 2], 0.0),
        ([1, 0, 2], a),
        ([1, 2, 0], 2.0 * a),
        ([2, 1, 0], 3.0 * a),
        ([2, 0, 1], 2.0 * a),
        ([0, 2, 1], a),
    ] {
        t[index_flat::<3>(&index)] = value;
    }
    let refused = Tensor::<3>::new_with(symmetric, t, tolerance);
    let Err(Error::NotIntrinsicallySymmetric {
        component,
        partner,
        deviation,
        ..
    }) = refused
    else {
        panic!("{refused:?}")
    };
    assert!(deviation >= 1e-5, "{component} {partner} {deviation}");
    // A tensor that is accepted keeps its own Voigt round trip.
    let mut close_enough = vec![0.0; 27];
    close_enough[0] = 1.0;
    for index in [
        [0, 1, 2],
        [1, 0, 2],
        [1, 2, 0],
        [2, 1, 0],
        [2, 0, 1],
        [0, 2, 1],
    ] {
        close_enough[index_flat::<3>(&index)] = 0.5;
    }
    close_enough[index_flat::<3>(&[2, 1, 0])] = 0.5 + 0.9e-5;
    let kept = Tensor::<3>::new_with(symmetric, close_enough, tolerance).unwrap();
    let voigt = kept.to_voigt(&[VoigtFactor::One]).unwrap();
    assert!(
        Tensor::<3>::read_voigt_with(symmetric, &voigt, &[VoigtFactor::One], tolerance).is_ok()
    );
}

#[test]
fn tensors_of_one_dimension_are_checked_and_rotated() {
    use crate::cartesian::OrthogonalMatrix;
    let t = Tolerance::default();
    let spec = |rank, kind, intrinsic| TensorSpec::new(rank, kind, intrinsic).unwrap();
    // A polar vector of one component is reversed by m, an axial one kept (det m = −1).
    let m = OrthogonalMatrix::new([[-1.0]]).unwrap();
    let polar = Tensor::<1>::new_with(
        spec(
            TensorRank::One,
            TensorKind::Polar,
            IntrinsicSymmetry::General,
        ),
        vec![2.0],
        t,
    )
    .unwrap();
    assert_eq!(polar.rotated(&m).unwrap().components(), &[-2.0]);
    let axial = Tensor::<1>::new_with(
        spec(
            TensorRank::One,
            TensorKind::Axial,
            IntrinsicSymmetry::General,
        ),
        vec![2.0],
        t,
    )
    .unwrap();
    assert_eq!(axial.rotated(&m).unwrap().components(), &[2.0]);
    // A rank-2 tensor of one dimension has one component, kept by m; antisymmetric, it vanishes.
    let general = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    );
    let t2 = Tensor::<1>::new_with(general, vec![3.0], t).unwrap();
    assert_eq!(t2.rotated(&m).unwrap().components(), &[3.0]);
    let antisymmetric = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::Antisymmetric,
    );
    assert!(Tensor::<1>::new_with(antisymmetric, vec![0.0], t).is_ok());
    assert!(matches!(
        Tensor::<1>::new_with(antisymmetric, vec![1.0], t),
        Err(Error::NotIntrinsicallySymmetric { .. })
    ));
    assert!(matches!(
        Tensor::<1>::new_with(general, vec![1.0, 2.0], t),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn a_rotated_tensor_is_accepted_again_at_the_tolerance_it_was_accepted_at() {
    // Totally symmetric of rank 2 in the plane with t₀₁ = 1.8·10⁻⁵ and t₁₀ = 0, within 10⁻⁵ of
    // the largest component 2, turned by 45°: the result is the rotation of its symmetric
    // part, t₀₁ = t₁₀ = 0.9·10⁻⁵, and has the intrinsic symmetry exactly.
    let symmetric = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::TotallySymmetric,
    );
    let t = Tensor::<2>::new(symmetric, vec![2.0, 1.8e-5, 0.0, 0.0]).unwrap();
    let c = std::f64::consts::FRAC_1_SQRT_2;
    let r = OrthogonalMatrix::new([[c, -c], [c, c]]).unwrap();
    let rotated = t.rotated(&r).unwrap();
    let x = rotated.components();
    assert_eq!(x[1], x[2]);
    // R S Rᵀ for S = [[2, a], [a, 0]], a = 0.9·10⁻⁵: [[1 − a, 1], [1, 1 + a]].
    let a = 0.9e-5;
    for (y, expected) in x.iter().zip([1.0 - a, 1.0, 1.0, 1.0 + a]) {
        assert!((y - expected).abs() < 1e-15, "{x:?}");
    }
    let least = Tolerance::<Components>::new(f64::from_bits(1)).unwrap();
    assert_eq!(
        Tensor::<2>::new_with(symmetric, x.to_vec(), least).as_ref(),
        Ok(&rotated)
    );
    // The constructor keeps a caller's components as given.
    assert_eq!(t.components(), &[2.0, 1.8e-5, 0.0, 0.0]);
}

#[test]
fn a_rotated_symmetric_tensor_is_symmetric_bit_for_bit_where_the_contraction_is_not() {
    // The totally symmetric polar tensor of rank 2 with the rows (1, 2, 3), (2, 4, 5), (3, 5, 6),
    // turned by 30° about z. Mathematically t′₀₁ = t′₁₀ = 1 − 3√3/4; the contraction alone, the
    // rotation of the same components without intrinsic symmetry, gives two neighbouring
    // numbers. The rotated tensor gives one of them, the same bits for both, and keeps every
    // component that the contraction gives symmetric already.
    let h = 3f64.sqrt() / 2.0;
    let r = orthogonal([[h, -0.5, 0.0], [0.5, h, 0.0], [0.0, 0.0, 1.0]]);
    let c = vec![1.0, 2.0, 3.0, 2.0, 4.0, 5.0, 3.0, 5.0, 6.0];
    let symmetric = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::TotallySymmetric,
    );
    let rotated = Tensor::<3>::new(symmetric, c.clone())
        .unwrap()
        .rotated(&r)
        .unwrap();
    let contracted = Tensor::<3>::new(general(TensorRank::Two, TensorKind::Polar), c)
        .unwrap()
        .rotated(&r)
        .unwrap();
    let (x, y) = (rotated.components(), contracted.components());
    assert_eq!(y[1].to_bits().abs_diff(y[3].to_bits()), 1, "{y:?}");
    assert_eq!(x[1].to_bits(), x[3].to_bits(), "{x:?}");
    assert!(x[1] == y[1] || x[1] == y[3], "{x:?} {y:?}");
    assert!((x[1] - (1.0 - 0.75 * 3f64.sqrt())).abs() < 1e-15, "{x:?}");
    for i in 0..3 {
        for j in 0..3 {
            let (ij, ji) = (3 * i + j, 3 * j + i);
            if y[ij].to_bits() == y[ji].to_bits() {
                assert_eq!(x[ij].to_bits(), y[ij].to_bits(), "{x:?} {y:?}");
            }
        }
    }
}

#[test]
fn the_projection_of_a_rotated_tensor_is_finite_and_zero_where_the_symmetry_forbids() {
    let identity = orthogonal([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    // A symmetric pair near f64::MAX, whose sum overflows: the mean lies between them.
    let symmetric = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    );
    let below = f64::MAX * (1.0 - 1e-6);
    let mut c = vec![0.0; 9];
    c[1] = f64::MAX;
    c[3] = below;
    let t = Tensor::<3>::new(symmetric, c).unwrap();
    let x = t.rotated(&identity).unwrap().components().to_vec();
    assert_eq!(x[1], x[3]);
    assert!(x[1] > below && x[1] < f64::MAX, "{x:?}");
    // An antisymmetric tensor: the diagonal is zero, the pairs opposite.
    let antisymmetric = spec(
        TensorRank::Two,
        TensorKind::Axial,
        IntrinsicSymmetry::Antisymmetric,
    );
    let t = Tensor::<3>::new(
        antisymmetric,
        vec![0.0, 1.0, -2.0, -1.0, 0.0, 3.0, 2.0, -3.0, 0.0],
    )
    .unwrap();
    let r = orthogonal(rotation([0.48, 0.6, 0.64], 1.1, -1.0));
    let x = t.rotated(&r).unwrap().components().to_vec();
    for i in 0..3 {
        assert_eq!(x[4 * i].to_bits(), 0, "{x:?}");
        for j in 0..3 {
            assert_eq!(x[3 * i + j], -x[3 * j + i]);
        }
    }
    // A tensor with the intrinsic symmetry exactly is kept whole by the identity.
    let t = Tensor::<3>::new(antisymmetric, x.clone()).unwrap();
    assert_eq!(t.rotated(&identity).unwrap().components(), &x[..]);
}

#[test]
fn a_projected_component_below_the_subnormal_range_is_zero() {
    let tiny = f64::from_bits(1);
    let totally = |rank| {
        spec(
            TensorRank::try_from(rank).unwrap(),
            TensorKind::Polar,
            IntrinsicSymmetry::TotallySymmetric,
        )
    };
    let identity = OrthogonalMatrix::new([[1.0, 0.0], [0.0, 1.0]]).unwrap();
    let swap = OrthogonalMatrix::new([[0.0, 1.0], [1.0, 0.0]]).unwrap();
    // Rank 2: t₀₁ = 2⁻¹⁰⁷⁴ against t₁₀ = 0, accepted within the tolerance; their mean, 2⁻¹⁰⁷⁵, is
    // a tie between 0 and 2⁻¹⁰⁷⁴ and rounds to even, 0. The swap takes t₀₀ to t₁₁.
    let t = Tensor::<2>::new(totally(2), vec![1.0, tiny, 0.0, 0.0]).unwrap();
    for (m, expected) in [
        (&identity, [1.0, 0.0, 0.0, 0.0]),
        (&swap, [0.0, 0.0, 0.0, 1.0]),
    ] {
        let rotated = t.rotated(m).unwrap();
        assert_eq!(rotated.components(), &expected[..]);
        assert!(
            rotated
                .components()
                .iter()
                .all(|x| x.to_bits() == 0 || *x == 1.0)
        );
        let least = Tolerance::<Components>::new(tiny).unwrap();
        assert_eq!(
            Tensor::<2>::new_with(totally(2), expected.to_vec(), least).as_ref(),
            Ok(&rotated)
        );
    }
    // Rank 3: t₀₀₁ = 2⁻¹⁰⁷⁴ against t₀₁₀ = t₁₀₀ = 0; their mean, 2⁻¹⁰⁷⁴/3, is below half the least
    // subnormal number and rounds to 0.
    let mut c = vec![0.0; 8];
    c[0] = 1.0;
    c[1] = tiny;
    let t = Tensor::<2>::new(totally(3), c).unwrap();
    for (m, one) in [(&identity, 0), (&swap, 7)] {
        let rotated = t.rotated(m).unwrap();
        let mut expected = vec![0.0; 8];
        expected[one] = 1.0;
        assert_eq!(rotated.components(), &expected[..]);
        assert_eq!(
            Tensor::<2>::new_with(totally(3), expected, Tolerance::default()).as_ref(),
            Ok(&rotated)
        );
    }
}

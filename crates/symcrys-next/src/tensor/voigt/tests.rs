//! Voigt's notation: its layout per specification, the factors, the round trip, and the input it
//! refuses.

use super::*;
use crate::tensor::form::index_digits;
use crate::tensor::{MagneticTensorProperty, TensorKind};

fn spec(rank: TensorRank, intrinsic: IntrinsicSymmetry) -> TensorSpec {
    TensorSpec::new(rank, TensorKind::Polar, intrinsic).unwrap()
}

/// A deterministic tensor with the index symmetry of the specification: pseudo-random components
/// averaged over the group of signed permutations that the symmetry generates.
fn symmetric(s: TensorSpec) -> Tensor<3> {
    let rank = s.rank().value();
    let dim = 3_usize.pow(u32::try_from(rank).unwrap());
    #[allow(clippy::cast_precision_loss)]
    let raw: Vec<f64> = (0..dim)
        .map(|n| (1.7 * n as f64 + 0.3).sin() + 0.1 * n as f64)
        .collect();
    let generators = s.intrinsic().permutations(s.rank());
    let mut group: Vec<(Vec<usize>, f64)> = vec![((0..rank).collect(), 1.0)];
    let mut k = 0;
    while k < group.len() {
        for (g, sign) in &generators {
            let (h, h_sign) = &group[k];
            let composed: Vec<usize> = (0..rank).map(|r| h[g[r]]).collect();
            if !group.iter().any(|(p, _)| *p == composed) {
                group.push((composed, h_sign * sign));
            }
        }
        k += 1;
    }
    #[allow(clippy::cast_precision_loss)]
    let order = group.len() as f64;
    let t: Vec<f64> = (0..dim)
        .map(|c| {
            let d = index_digits::<3>(c, rank);
            group
                .iter()
                .map(|(p, sign)| {
                    let image: Vec<usize> = p.iter().map(|&k| d[k]).collect();
                    sign * raw[super::super::form::index_flat::<3>(&image)]
                })
                .sum::<f64>()
                / order
        })
        .collect();
    Tensor::<3>::new(s, t, Tolerance::default()).unwrap()
}

#[test]
fn the_shape_follows_the_symmetric_pairs() {
    use IntrinsicSymmetry as I;
    let cases = [
        (TensorRank::Two, I::SymmetricLastPair, 1),
        (TensorRank::Two, I::TotallySymmetric, 1),
        (TensorRank::Three, I::SymmetricLastPair, 1),
        (TensorRank::Three, I::SymmetricFirstPair, 1),
        (TensorRank::Three, I::TotallySymmetric, 1),
        (TensorRank::Four, I::SymmetricPairs, 2),
        (TensorRank::Four, I::SymmetricPairsExchangeable, 2),
        (TensorRank::Four, I::TotallySymmetric, 2),
    ];
    for (rank, intrinsic, pairs) in cases {
        let t = symmetric(spec(rank, intrinsic));
        for factors in [
            [VoigtFactor::One; 2],
            [VoigtFactor::Two; 2],
            [VoigtFactor::One, VoigtFactor::Two],
        ] {
            let v = t.to_voigt(&factors[..pairs]).unwrap();
            let shape = match (&v, rank, intrinsic) {
                (Voigt::Vector(_), TensorRank::Two, _)
                | (Voigt::SixByThree(_), TensorRank::Three, I::SymmetricFirstPair)
                | (Voigt::SixBySix(_), TensorRank::Four, _) => true,
                (Voigt::ThreeBySix(_), TensorRank::Three, i) => i != I::SymmetricFirstPair,
                _ => false,
            };
            assert!(shape, "{rank:?} {intrinsic:?} {v:?}");
            let back =
                Tensor::<3>::from_voigt(t.spec(), &v, &factors[..pairs], Tolerance::default())
                    .unwrap();
            for (a, b) in back.components().iter().zip(t.components()) {
                // The averaged components agree up to rounding; to_voigt reads one of each class.
                assert!((a - b).abs() < 1e-13, "{rank:?} {intrinsic:?} {a} {b}");
            }
        }
        let wrong = if pairs == 1 {
            &[VoigtFactor::One, VoigtFactor::One][..]
        } else {
            &[VoigtFactor::One][..]
        };
        assert!(matches!(t.to_voigt(wrong), Err(Error::InvalidInput { .. })));
        assert!(matches!(t.to_voigt(&[]), Err(Error::InvalidInput { .. })));
    }
    // No symmetric pair: no Voigt form.
    for (rank, intrinsic) in [
        (TensorRank::Zero, I::General),
        (TensorRank::One, I::General),
        (TensorRank::Two, I::General),
        (TensorRank::Two, I::Antisymmetric),
        (TensorRank::Three, I::General),
        (TensorRank::Four, I::General),
        (TensorRank::Four, I::SymmetricFirstPair),
        (TensorRank::Four, I::SymmetricLastPair),
    ] {
        let t = symmetric(spec(rank, intrinsic));
        assert!(matches!(
            t.to_voigt(&[VoigtFactor::One]),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            Tensor::<3>::from_voigt(
                t.spec(),
                &Voigt::Vector([0.0; 6]),
                &[VoigtFactor::One],
                Tolerance::default()
            ),
            Err(Error::InvalidInput { .. })
        ));
    }
}

#[test]
fn the_factor_multiplies_the_components_of_the_off_diagonal_pairs() {
    // Rank 2: S₄ = 2S₂₃ with the factor 2, T₄ = T₂₃ with 1 (ITC Vol. D eq. (1.1.4.6)).
    let s = spec(TensorRank::Two, IntrinsicSymmetry::SymmetricLastPair);
    let t = Tensor::<3>::new(
        s,
        vec![1.0, 6.0, 5.0, 6.0, 2.0, 4.0, 5.0, 4.0, 3.0],
        Tolerance::default(),
    )
    .unwrap();
    assert_eq!(
        t.to_voigt(&[VoigtFactor::Two]),
        Ok(Voigt::Vector([1.0, 2.0, 3.0, 8.0, 10.0, 12.0]))
    );
    assert_eq!(
        t.to_voigt(&[VoigtFactor::One]),
        Ok(Voigt::Vector([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]))
    );
    // Rank 4: each pair with α ≥ 4 takes its factor, s₄₄ = 4 s₂₃₂₃ with [2, 2].
    let r4 = spec(TensorRank::Four, IntrinsicSymmetry::SymmetricPairs);
    let mut c = vec![0.0; 81];
    for idx in [[1, 2, 1, 2], [2, 1, 1, 2], [1, 2, 2, 1], [2, 1, 2, 1]] {
        c[super::super::form::index_flat::<3>(&idx)] = 1.0;
    }
    c[0] = 1.0;
    let t = Tensor::<3>::new(r4, c, Tolerance::default()).unwrap();
    let Ok(Voigt::SixBySix(m)) = t.to_voigt(&[VoigtFactor::Two, VoigtFactor::Two]) else {
        panic!("rank 4 gives 6 × 6");
    };
    assert_eq!((m[0][0], m[3][3]), (1.0, 4.0));
    let Ok(Voigt::SixBySix(m)) = t.to_voigt(&[VoigtFactor::One, VoigtFactor::Two]) else {
        panic!("rank 4 gives 6 × 6");
    };
    assert_eq!((m[0][0], m[3][3]), (1.0, 2.0));
    assert_eq!(
        MagneticTensorProperty::Piezomagnetic.voigt_factors(),
        Some(&[VoigtFactor::Two][..])
    );
    assert_eq!(MagneticTensorProperty::Piezoelectric.voigt_factors(), None);
}

#[test]
fn a_voigt_array_that_is_no_tensor_of_the_specification_is_refused() {
    let exchangeable = spec(
        TensorRank::Four,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    );
    let mut m = [[0.0; 6]; 6];
    m[0][1] = 1.0;
    let factors = [VoigtFactor::One, VoigtFactor::One];
    assert!(matches!(
        Tensor::<3>::from_voigt(
            exchangeable,
            &Voigt::SixBySix(m),
            &factors,
            Tolerance::default()
        ),
        Err(Error::NotIndexSymmetric { .. })
    ));
    m[1][0] = 1.0;
    assert!(
        Tensor::<3>::from_voigt(
            exchangeable,
            &Voigt::SixBySix(m),
            &factors,
            Tolerance::default()
        )
        .is_ok()
    );
    // Within a tolerance other than the default: m₁₀ off by a fifth of the largest entry.
    m[1][0] = 0.8;
    assert!(
        Tensor::<3>::from_voigt(
            exchangeable,
            &Voigt::SixBySix(m),
            &factors,
            Tolerance::default()
        )
        .is_err()
    );
    assert!(
        Tensor::<3>::from_voigt(
            exchangeable,
            &Voigt::SixBySix(m),
            &factors,
            Tolerance::new(0.21).unwrap()
        )
        .is_ok()
    );
    // A shape that does not fit.
    let d = spec(TensorRank::Three, IntrinsicSymmetry::SymmetricLastPair);
    assert!(matches!(
        Tensor::<3>::from_voigt(
            d,
            &Voigt::SixByThree([[0.0; 3]; 6]),
            &[VoigtFactor::Two],
            Tolerance::default()
        ),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        Tensor::<3>::from_voigt(
            d,
            &Voigt::ThreeBySix([[f64::NAN; 6]; 3]),
            &[VoigtFactor::Two],
            Tolerance::default()
        ),
        Err(Error::NotFinite { .. })
    ));
    // Totally symmetric at rank 3: d₁₄ = 2d₁₂₃ needs d₂₁₃ = d₁₂₃, that is d₂₅ = d₁₄.
    let total = spec(TensorRank::Three, IntrinsicSymmetry::TotallySymmetric);
    let mut v = [[0.0; 6]; 3];
    v[0][3] = 2.0;
    assert!(matches!(
        Tensor::<3>::from_voigt(
            total,
            &Voigt::ThreeBySix(v),
            &[VoigtFactor::Two],
            Tolerance::default()
        ),
        Err(Error::NotIndexSymmetric { .. })
    ));
    v[1][4] = 2.0;
    v[2][5] = 2.0;
    assert!(
        Tensor::<3>::from_voigt(
            total,
            &Voigt::ThreeBySix(v),
            &[VoigtFactor::Two],
            Tolerance::default()
        )
        .is_ok()
    );
}

#[test]
fn a_component_that_cannot_be_represented_is_refused() {
    let s = spec(TensorRank::Two, IntrinsicSymmetry::SymmetricLastPair);
    let mut c = vec![0.0; 9];
    c[5] = f64::MAX;
    c[7] = f64::MAX;
    let t = Tensor::<3>::new(s, c, Tolerance::default()).unwrap();
    assert!(matches!(
        t.to_voigt(&[VoigtFactor::Two]),
        Err(Error::OutOfRange { .. })
    ));
    assert!(t.to_voigt(&[VoigtFactor::One]).is_ok());
    // The smallest subnormal number halved is not a double.
    let tiny = f64::from_bits(1);
    let v = Voigt::Vector([0.0, 0.0, 0.0, tiny, 0.0, 0.0]);
    assert!(matches!(
        Tensor::<3>::from_voigt(s, &v, &[VoigtFactor::Two], Tolerance::default()),
        Err(Error::OutOfRange { .. })
    ));
    assert_eq!(
        Tensor::<3>::from_voigt(s, &v, &[VoigtFactor::One], Tolerance::default())
            .map(|t| t.components()[5]),
        Ok(tiny)
    );
    // Subnormal components keep their digits through the round trip with the factor 2.
    let mut c = vec![0.0; 9];
    c[5] = f64::from_bits(6);
    c[7] = f64::from_bits(6);
    let t = Tensor::<3>::new(s, c, Tolerance::default()).unwrap();
    let v = t.to_voigt(&[VoigtFactor::Two]).unwrap();
    assert_eq!(
        Tensor::<3>::from_voigt(s, &v, &[VoigtFactor::Two], Tolerance::default()),
        Ok(t)
    );
}

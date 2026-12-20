//! Laws of a tensor turned into another frame, on generated tensors of every intrinsic symmetry,
//! rank and dimension and generated orthogonal matrices: a tensor that `Tensor::new_with` accepts
//! within a tolerance, exactly symmetric or with deviations within it, turned by `rotated`, is
//! accepted by `new_with` again within the same tolerance, at tolerances below the internal
//! constants of the crate as well as at the public ones; and the identity keeps a rotated tensor.
//!
//! The tensors with an intrinsic symmetry are built here from its definition (Gallego et al.,
//! _Acta Cryst._ A75, 438 (2019), pp. 439–440): each component is the value of its index tuple
//! with the exchangeable indices sorted, times −1 for an odd exchange of an antisymmetric pair,
//! and zero for an antisymmetric pair of equal indices.

use proptest::prelude::*;
use symcrys::{
    Components, EPSILON, Error, IntrinsicSymmetry, OrthogonalMatrix, Tensor, TensorKind,
    TensorRank, TensorSpec, Tolerance,
};

/// The index tuple whose value a component takes under the intrinsic symmetry, with its sign;
/// none where the component vanishes.
fn representative(symmetry: IntrinsicSymmetry, index: &[usize]) -> Option<(Vec<usize>, f64)> {
    let mut key = index.to_vec();
    let n = key.len();
    match symmetry {
        IntrinsicSymmetry::General => {}
        IntrinsicSymmetry::SymmetricFirstPair => key[..2].sort_unstable(),
        IntrinsicSymmetry::SymmetricLastPair => key[n - 2..].sort_unstable(),
        IntrinsicSymmetry::TotallySymmetric => key.sort_unstable(),
        IntrinsicSymmetry::Antisymmetric => {
            if key[0] == key[1] {
                return None;
            }
            if key[0] > key[1] {
                key.swap(0, 1);
                return Some((key, -1.0));
            }
        }
        IntrinsicSymmetry::SymmetricPairs => {
            key[..2].sort_unstable();
            key[2..].sort_unstable();
        }
        IntrinsicSymmetry::SymmetricPairsExchangeable => {
            key[..2].sort_unstable();
            key[2..].sort_unstable();
            if key[..2] > key[2..] {
                key.rotate_left(2);
            }
        }
    }
    Some((key, 1.0))
}

/// The indices of the flat index `flat` of a tensor of rank `rank` in N dimensions.
fn digits<const N: usize>(flat: usize, rank: usize) -> Vec<usize> {
    (0..rank)
        .map(|k| flat / N.pow(u32::try_from(rank - 1 - k).unwrap()) % N)
        .collect()
}

fn flat<const N: usize>(index: &[usize]) -> usize {
    index.iter().fold(0, |acc, &d| acc * N + d)
}

/// The product of the rotations by `angles` in the planes of the axes i < j, in order, with the
/// first row negated for an improper one.
fn orthogonal<const N: usize>(angles: &[f64], proper: bool) -> OrthogonalMatrix<N> {
    let mut m = [[0.0; N]; N];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let mut angle = angles.iter();
    for i in 0..N {
        for j in i + 1..N {
            let (s, c) = angle.next().unwrap().sin_cos();
            for row in &mut m {
                let (a, b) = (row[i], row[j]);
                row[i] = c * a - s * b;
                row[j] = s * a + c * b;
            }
        }
    }
    if !proper {
        for x in &mut m[0] {
            *x = -*x;
        }
    }
    OrthogonalMatrix::new(m).unwrap()
}

/// A tensor with the intrinsic symmetry of `spec` from the values `raw`, scaled by 2^`scale`,
/// each component moved by `noise` times 0.3 · tolerance of the largest, so that a component and
/// a partner differ by at most 0.6 · tolerance of the largest before it moves.
fn components<const N: usize>(
    spec: TensorSpec,
    raw: &[f64],
    noise: &[f64],
    tolerance: f64,
    scale: i32,
) -> Vec<f64> {
    let rank = spec.rank().number();
    let count = N.pow(u32::try_from(rank).unwrap());
    let exact: Vec<f64> = (0..count)
        .map(
            |c| match representative(spec.intrinsic_symmetry(), &digits::<N>(c, rank)) {
                Some((key, sign)) => sign * raw[flat::<N>(&key)],
                None => 0.0,
            },
        )
        .collect();
    let largest = exact.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    exact
        .iter()
        .zip(noise)
        .map(|(x, d)| (x + d * 0.3 * tolerance * largest) * 2f64.powi(scale))
        .collect()
}

fn law<const N: usize>(
    spec: TensorSpec,
    raw: &[f64],
    noise: &[f64],
    tolerance: f64,
    scale: i32,
    angles: &[f64],
    proper: bool,
) {
    let t = Tolerance::<Components>::new(tolerance).unwrap();
    let given = components::<N>(spec, raw, noise, tolerance, scale);
    let tensor = Tensor::<N>::new_with(spec, given, t).unwrap();
    let rotated = match tensor.rotated(&orthogonal::<N>(angles, proper)) {
        Ok(rotated) => rotated,
        // A component of a tensor near the end of the range that underflows.
        Err(Error::OutOfRange { .. }) if scale < 0 => return,
        Err(e) => panic!("{e}"),
    };
    let again = Tensor::<N>::new_with(spec, rotated.components().to_vec(), t);
    assert_eq!(
        again.as_ref(),
        Ok(&rotated),
        "{spec:?} {tolerance:e} 2^{scale}"
    );
    let identity = orthogonal::<N>(&[0.0; 3], true);
    assert_eq!(rotated.rotated(&identity).as_ref(), Ok(&rotated));
}

fn specs() -> Vec<TensorSpec> {
    TensorRank::ALL
        .into_iter()
        .flat_map(|rank| {
            IntrinsicSymmetry::ALL
                .into_iter()
                .filter(move |s| s.applies_at(rank))
                .flat_map(move |s| {
                    [TensorKind::Polar, TensorKind::Axial]
                        .map(|kind| TensorSpec::new(rank, kind, s).unwrap())
                })
        })
        .collect()
}

/// Tolerances below the internal constants of the crate (the least positive number, 10⁻³⁰⁰, one
/// below the rounding of binary64) and the public and wide ones.
const TOLERANCES: [f64; 6] = [5e-324, 1e-300, 1e-17, EPSILON, 1e-3, 0.5];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn a_rotated_tensor_is_accepted_again_within_the_tolerance_it_was_accepted_in(
        spec in prop::sample::select(specs()),
        dimension in 1usize..=3,
        raw in prop::collection::vec(-1.0f64..1.0, 81),
        noise in prop::collection::vec(-1.0f64..1.0, 81),
        tolerance in prop::sample::select(TOLERANCES.to_vec()),
        scale in prop::sample::select(vec![0, 0, 0, 700, -700, 1000]),
        angles in prop::array::uniform3(-std::f64::consts::PI..std::f64::consts::PI),
        proper in any::<bool>(),
    ) {
        match dimension {
            1 => law::<1>(spec, &raw, &noise, tolerance, scale, &angles, proper),
            2 => law::<2>(spec, &raw, &noise, tolerance, scale, &angles, proper),
            _ => law::<3>(spec, &raw, &noise, tolerance, scale, &angles, proper),
        }
    }
}

#[test]
fn an_exactly_symmetric_tensor_is_accepted_after_every_rotation_at_the_least_tolerance() {
    // Exactly symmetric of rank 4 under the exchange of all indices, at the least tolerance, where
    // the rounding of a rotation alone would part the components of an orbit.
    let spec = TensorSpec::new(
        TensorRank::Four,
        TensorKind::Polar,
        IntrinsicSymmetry::TotallySymmetric,
    )
    .unwrap();
    let raw: Vec<f64> = (0..81).map(|n| (1.7 * f64::from(n) + 0.3).sin()).collect();
    let least = 5e-324;
    for k in 0..400 {
        let a = f64::from(k);
        let angles = [0.37 * a, -1.3 * a + 0.2, 2.1 * a - 0.4];
        law::<3>(spec, &raw, &[0.0; 81], least, 0, &angles, k % 2 == 0);
    }
}

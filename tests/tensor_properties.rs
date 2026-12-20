//! Laws of a tensor turned into another frame, on generated tensors of every intrinsic symmetry,
//! rank and dimension and generated orthogonal matrices: a tensor that `Tensor::new_with` accepts
//! within a tolerance, exactly symmetric or with deviations within it, turned by `rotated`, is
//! accepted by `new_with` again within the same tolerance, at tolerances below the internal
//! constants of the crate as well as at the public ones; the result is R applied to the symmetric
//! part of the tensor, within a bound of rounding; and the identity keeps a rotated tensor.
//!
//! The tensors with an intrinsic symmetry are built here from its definition (Gallego et al.,
//! _Acta Cryst._ A75, 438 (2019), pp. 439–440): each component is the value of its index tuple
//! with the exchangeable indices sorted, times −1 for an odd exchange of an antisymmetric pair,
//! and zero for an antisymmetric pair of equal indices. The symmetric part of a tensor is the mean
//! of each class of components with one representative, each with its sign, and zero where the
//! component vanishes; it is rotated here by the sum over all index tuples, independently of the
//! crate.

use std::collections::HashMap;

use proptest::prelude::*;
use symcrys::{
    Components, EPSILON, IntrinsicSymmetry, OrthogonalMatrix, Tensor, TensorKind, TensorRank,
    TensorSpec, Tolerance,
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
    // The sum x + d·0.3·tolerance·largest errs by up to 2⁻⁵³ of the largest, which for a tolerance
    // below 0.4 · 2⁻⁵⁰ could carry two partners apart by more than it: there they are exact.
    let step = if 0.3 * tolerance >= 2f64.powi(-50) {
        0.3 * tolerance * largest
    } else {
        0.0
    };
    exact
        .iter()
        .zip(noise)
        .map(|(x, d)| (x + d * step) * 2f64.powi(scale))
        .collect()
}

/// The symmetric part of the components `t` under the intrinsic symmetry of `spec`, with, per
/// component, the largest magnitude of a component of its class.
fn symmetric_part<const N: usize>(spec: TensorSpec, t: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let rank = spec.rank().number();
    let keys: Vec<Option<(Vec<usize>, f64)>> = (0..t.len())
        .map(|c| representative(spec.intrinsic_symmetry(), &digits::<N>(c, rank)))
        .collect();
    let mut classes: HashMap<&[usize], Vec<usize>> = HashMap::new();
    for (c, key) in keys.iter().enumerate() {
        if let Some((key, _)) = key {
            classes.entry(key).or_default().push(c);
        }
    }
    let sign = |c: usize| keys[c].as_ref().map_or(0.0, |k| k.1);
    let mut sym = vec![0.0; t.len()];
    let mut largest: Vec<f64> = t.iter().map(|x| x.abs()).collect();
    for members in classes.values() {
        #[allow(clippy::cast_precision_loss)]
        let mean = members.iter().map(|&c| sign(c) * t[c]).sum::<f64>() / members.len() as f64;
        let most = members.iter().fold(0.0_f64, |m, &c| m.max(t[c].abs()));
        for &c in members {
            sym[c] = sign(c) * mean;
            largest[c] = most;
        }
    }
    (sym, largest)
}

/// `f · R ⊗ … ⊗ R` applied to the components `t`, each output the sum over all index tuples, and
/// the same sum of the magnitudes of the products with the magnitudes `sizes`.
fn turned<const N: usize>(
    m: &[[f64; N]; N],
    f: f64,
    rank: usize,
    t: &[f64],
    sizes: &[f64],
) -> (Vec<f64>, Vec<f64>) {
    (0..t.len())
        .map(|out| {
            let i = digits::<N>(out, rank);
            (0..t.len()).fold((0.0, 0.0), |(sum, size), a| {
                let j = digits::<N>(a, rank);
                let r: f64 = (0..rank).map(|k| m[i[k]][j[k]]).product();
                (sum + f * r * t[a], size + r.abs() * sizes[a])
            })
        })
        .unzip()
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
    let tensor = Tensor::<N>::new_with(spec, given.clone(), t).unwrap();
    let r = orthogonal::<N>(angles, proper);
    let rotated = tensor.rotated(&r).unwrap();
    let again = Tensor::<N>::new_with(spec, rotated.components().to_vec(), t);
    assert_eq!(
        again.as_ref(),
        Ok(&rotated),
        "{spec:?} {tolerance:e} 2^{scale}"
    );
    let identity = orthogonal::<N>(&[0.0; 3], true);
    assert_eq!(rotated.rotated(&identity).as_ref(), Ok(&rotated));
    // R applied to the symmetric part. The crate's n contractions of N products and its mean of
    // an orbit of at most 12 members, and here the sum of Nⁿ products of n + 1 factors and the
    // mean of a class, each err by at most their number of operations in units of 2⁻⁵³ of the
    // sum M of the magnitudes of their terms (each component of a class at most the largest of
    // it); a term below the normal range errs by at most 2⁻¹⁰⁷⁴ more.
    let rank = spec.rank().number();
    let f = if spec.kind() == TensorKind::Axial && !r.is_proper() {
        -1.0
    } else {
        1.0
    };
    let (sym, largest) = symmetric_part::<N>(spec, &given);
    let (expected, sizes) = turned::<N>(r.matrix().rows(), f, rank, &sym, &largest);
    let m = sizes.iter().fold(0.0_f64, |a, &b| a.max(b));
    #[allow(clippy::cast_precision_loss)]
    let units = (2 * (rank * (N + 2) + given.len() + 16)) as f64;
    let bound = units * f64::EPSILON / 2.0 * m + 200.0 * f64::from_bits(1);
    for (c, (x, y)) in rotated.components().iter().zip(&expected).enumerate() {
        assert!(
            (x - y).abs() <= bound,
            "{spec:?} N = {N} component {c}: {x:e} against {y:e}, bound {bound:e}"
        );
    }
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

#[test]
fn the_orbits_of_eight_and_twelve_components_take_their_mean() {
    // Rank 4 in space with deviations within the tolerance: under the exchange of all indices the
    // class of (0, 0, 1, 2) has 12 members, under the exchange of the symmetric pairs that of
    // (0, 1, 0, 2) has 8; a deviation of 0.3·10⁻⁵ of the largest component is far above the bound
    // of rounding, so that the law tells the mean from any other value of the class.
    let raw: Vec<f64> = (0..81).map(|n| (1.7 * f64::from(n) + 0.3).sin()).collect();
    let noise: Vec<f64> = (0..81).map(|n| (2.3 * f64::from(n) + 0.1).cos()).collect();
    for symmetry in [
        IntrinsicSymmetry::TotallySymmetric,
        IntrinsicSymmetry::SymmetricPairsExchangeable,
    ] {
        for kind in [TensorKind::Polar, TensorKind::Axial] {
            let spec = TensorSpec::new(TensorRank::Four, kind, symmetry).unwrap();
            for k in 0..50 {
                let a = f64::from(k);
                let angles = [0.37 * a + 0.1, -1.3 * a + 0.2, 2.1 * a - 0.4];
                for scale in [0, 700, -700] {
                    law::<3>(spec, &raw, &noise, EPSILON, scale, &angles, k % 2 == 0);
                }
            }
        }
    }
}

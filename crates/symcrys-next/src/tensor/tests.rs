//! The laws of the tensor forms over the settings of the 122 groups: each basis tensor is invariant
//! under each operation and has its index symmetry, the basis is in reduced row echelon form with
//! coefficients 1 or 2 at most, the number of parameters is the dimension the characters of the
//! group give, and time reversal acts as Birss reads it.

use super::spec::MagneticTensorSpec;
use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::math::Matrix;

fn specs() -> Vec<TensorSpec> {
    let mut out = Vec::new();
    for rank in TensorRank::ALL {
        for kind in [TensorKind::Polar, TensorKind::Axial] {
            for intrinsic in IntrinsicSymmetry::ALL {
                if let Ok(s) = TensorSpec::new(rank, kind, intrinsic) {
                    out.push(s);
                }
            }
        }
    }
    out
}

/// The dimension of the invariant tensors: (1/|G|) Σ s(g)·χ(g), χ the character of the tensors of
/// the index symmetry from the traces of W, W², W³, W⁴ (integers, in the lattice basis), s the sign
/// of the kind and the time parity.
fn dimension(
    setting: crate::catalogue::Setting<MagneticPointGroup>,
    spec: MagneticTensorSpec,
) -> usize {
    let n = spec.spec().rank().value();
    #[allow(clippy::cast_precision_loss)]
    let order = setting.operations().len() as f64;
    let sum: f64 = setting
        .operations()
        .iter()
        .map(|op| {
            let w = *op.linear_part();
            let power = |k: usize| {
                let mut p = Matrix::new([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);
                for _ in 0..k {
                    p = p.checked_mul(&w).unwrap();
                }
                #[allow(clippy::cast_precision_loss)]
                let t = p.trace().unwrap() as f64;
                t
            };
            let (x, c2, c3, c4) = (power(1), power(2), power(3), power(4));
            let pair = f64::midpoint(x * x, c2);
            let pair_squared = f64::midpoint(c2 * c2, c4);
            let chi = match spec.spec().intrinsic() {
                IntrinsicSymmetry::General => x.powi(i32::try_from(n).unwrap()),
                IntrinsicSymmetry::SymmetricFirstPair | IntrinsicSymmetry::SymmetricLastPair => {
                    pair * x.powi(i32::try_from(n - 2).unwrap())
                }
                IntrinsicSymmetry::SymmetricPairs => pair * pair,
                IntrinsicSymmetry::SymmetricPairsExchangeable => {
                    f64::midpoint(pair * pair, pair_squared)
                }
                IntrinsicSymmetry::Antisymmetric => (x * x - c2) / 2.0,
                IntrinsicSymmetry::TotallySymmetric => match n {
                    2 => pair,
                    3 => (x.powi(3) + 3.0 * x * c2 + 2.0 * c3) / 6.0,
                    _ => {
                        (x.powi(4) + 6.0 * x * x * c2 + 3.0 * c2 * c2 + 8.0 * x * c3 + 6.0 * c4)
                            / 24.0
                    }
                },
            };
            let det = w.det().unwrap();
            let axial = if spec.spec().kind() == TensorKind::Axial && det < 0 {
                -1.0
            } else {
                1.0
            };
            let odd = if spec.time_parity() == TimeParity::Odd && op.reverses_time() {
                -1.0
            } else {
                1.0
            };
            axial * odd * chi
        })
        .sum();
    let d = sum / order;
    assert!((d - d.round()).abs() < 1e-9, "{d}");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let d = d.round() as usize;
    d
}

/// The flat index of a list of indices.
fn flat(indices: &[u8]) -> usize {
    indices.iter().fold(0, |acc, &i| acc * 3 + usize::from(i))
}

fn check(s: crate::catalogue::Setting<MagneticPointGroup>, spec: MagneticTensorSpec) {
    let form = s.tensor_form(spec);
    let what = format!("{s:?} {spec:?}");
    assert_eq!(form.parameters().len(), dimension(s, spec), "{what}");
    assert!(form.largest_coefficient() <= 2.0, "{what}");
    let rank = spec.spec().rank().value();
    let dim = 3_usize.pow(u32::try_from(rank).unwrap());
    let pivots: Vec<usize> = form.parameters().iter().map(|p| flat(p)).collect();
    let odd = spec.time_parity() == TimeParity::Odd;
    let signs = super::form::signed(s.cartesian_operations(), spec.spec(), odd);
    let perms = spec.spec().intrinsic().permutations(spec.spec().rank());
    for (k, t) in form.basis().iter().enumerate() {
        // Reduced row echelon form: 1 at its pivot, 0 at the others and before it.
        assert!(pivots.windows(2).all(|w| w[0] < w[1]), "{what}");
        for (c, &x) in t.iter().enumerate() {
            if c == pivots[k] {
                assert!((x - 1.0).abs() < f64::EPSILON, "{what}");
            } else if c < pivots[k] || pivots.contains(&c) {
                assert!(x.abs() < f64::EPSILON, "{what}");
            }
        }
        // The index symmetry: t at the permuted indices is sign · t.
        for (perm, sign) in &perms {
            for c in 0..dim {
                let digits: Vec<usize> = (0..rank)
                    .map(|r| c / 3_usize.pow(u32::try_from(rank - 1 - r).unwrap()) % 3)
                    .collect();
                let image = (0..rank).fold(0, |acc, r| acc * 3 + digits[perm[r]]);
                assert!((t[image] - sign * t[c]).abs() < 1e-12, "{what}");
            }
        }
        // Invariant under every operation, with its sign.
        for (m, sign) in &signs {
            for o in 0..dim {
                let mut sum = 0.0;
                for (i, ti) in t.iter().enumerate() {
                    let mut p = *sign * ti;
                    let (mut a, mut b) = (o, i);
                    for _ in 0..rank {
                        p *= m[(a % 3) * 3 + b % 3];
                        a /= 3;
                        b /= 3;
                    }
                    sum += p;
                }
                assert!((sum - t[o]).abs() < 1e-9, "{what}");
            }
        }
    }
}

#[test]
fn a_specification_is_checked_and_numbered_once() {
    let all = specs();
    let mut ordinals: Vec<usize> = all
        .iter()
        .flat_map(|&s| {
            [
                MagneticTensorSpec::new(s, TimeParity::Even),
                MagneticTensorSpec::new(s, TimeParity::Odd),
            ]
        })
        .map(MagneticTensorSpec::ordinal)
        .collect();
    let count = ordinals.len();
    ordinals.sort_unstable();
    ordinals.dedup();
    assert_eq!(ordinals.len(), count);
    assert!(ordinals.iter().all(|&o| o < MagneticTensorSpec::COUNT));
    assert!(all.iter().all(|s| s.ordinal() < TensorSpec::COUNT));
    for (rank, intrinsic) in [
        (TensorRank::One, IntrinsicSymmetry::SymmetricLastPair),
        (TensorRank::Three, IntrinsicSymmetry::SymmetricPairs),
        (TensorRank::Three, IntrinsicSymmetry::Antisymmetric),
    ] {
        assert!(TensorSpec::new(rank, TensorKind::Polar, intrinsic).is_err());
    }
    assert!(TensorRank::new(5).is_err());
}

/// Ranks 0 to 3 in every setting of every group; rank 4 in the default settings.
#[test]
fn the_forms_of_every_group_obey_their_laws() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                if spec.rank() == TensorRank::Four && s.index() > 1 {
                    continue;
                }
                for parity in [TimeParity::Even, TimeParity::Odd] {
                    check(s, MagneticTensorSpec::new(spec, parity));
                }
            }
            for p in MagneticTensorProperty::ALL {
                assert_eq!(
                    group.allows_property(p),
                    !s.tensor_form(p.spec()).basis().is_empty(),
                    "{s:?} {p:?}"
                );
            }
        }
    }
}

#[test]
fn the_crystal_classes_have_the_time_even_forms_of_their_white_groups() {
    for &class in CrystalClass::ALL {
        for (&s, &w) in class
            .settings()
            .iter()
            .zip(MagneticPointGroup::from(class).settings())
        {
            for spec in specs().into_iter().filter(|s| s.rank().value() <= 3) {
                assert_eq!(
                    s.tensor_form(spec),
                    w.tensor_form(spec.into()),
                    "{s:?} {spec:?}"
                );
            }
        }
        for p in TensorProperty::ALL {
            assert_eq!(
                class.allows_property(p),
                MagneticPointGroup::from(class).allows_property(p.into())
            );
        }
    }
}

#[test]
fn time_reversal_acts_as_birss_reads_it() {
    for &class in CrystalClass::ALL {
        for (&white, &grey) in MagneticPointGroup::from(class)
            .settings()
            .iter()
            .zip(MagneticPointGroup::Grey(class).settings())
        {
            for p in MagneticTensorProperty::ALL {
                let spec = p.spec();
                let even = MagneticTensorSpec::new(spec.spec(), TimeParity::Even);
                // A white group has no time reversal: its time-odd forms are its time-even ones.
                assert_eq!(
                    white.tensor_form(spec),
                    white.tensor_form(even),
                    "{class:?} {p:?}"
                );
                // A grey group holds time reversal: every time-odd tensor vanishes.
                if spec.time_parity() == TimeParity::Odd {
                    assert!(grey.tensor_form(spec).basis().is_empty(), "{class:?} {p:?}");
                } else {
                    assert_eq!(grey.tensor_form(spec), white.tensor_form(spec));
                }
            }
        }
    }
}

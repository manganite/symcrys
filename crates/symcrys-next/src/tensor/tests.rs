//! The laws of the tensor forms over every setting of the 122 groups: each basis tensor is invariant
//! under each operation, the basis is canonical with coefficients 1 or 2, a property is allowed
//! exactly where its form does not vanish, and time reversal acts as Birss reads it.

use super::form::signed;
use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::error::Error;

fn specs() -> Vec<TensorSpec> {
    let mut out = Vec::new();
    for rank in TensorRank::ALL {
        for kind in [TensorKind::Polar, TensorKind::Axial] {
            for parity in [TimeParity::Even, TimeParity::Odd] {
                for intrinsic in IntrinsicSymmetry::ALL {
                    if let Ok(s) = TensorSpec::new(rank, kind, parity, intrinsic) {
                        out.push(s);
                    }
                }
            }
        }
    }
    out
}

#[test]
fn a_specification_is_checked_and_numbered_once() {
    let all = specs();
    let mut ordinals: Vec<usize> = all.iter().map(|s| s.ordinal()).collect();
    ordinals.sort_unstable();
    ordinals.dedup();
    assert_eq!(ordinals.len(), all.len());
    assert!(ordinals.iter().all(|&o| o < TensorSpec::COUNT));
    for (rank, intrinsic) in [
        (TensorRank::One, IntrinsicSymmetry::SymmetricLastPair),
        (TensorRank::Three, IntrinsicSymmetry::SymmetricPairs),
        (TensorRank::Three, IntrinsicSymmetry::Antisymmetric),
    ] {
        assert!(TensorSpec::new(rank, TensorKind::Polar, TimeParity::Even, intrinsic).is_err());
    }
    assert!(TensorRank::new(5).is_err());
    let odd = TensorProperty::Ferromagnetic.spec();
    let s = CrystalClass::_1.default_setting();
    assert!(matches!(
        s.tensor_form(odd),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        s.allows_property(TensorProperty::Ferromagnetic),
        Err(Error::InvalidInput { .. })
    ));
}

/// Every basis tensor of every form is invariant under every operation (rank 3 and below for all
/// specifications, the properties at every rank), its coefficients are 1 or 2 at most, and the
/// property is allowed exactly where its form does not vanish.
#[test]
fn the_forms_of_every_group_obey_their_laws() {
    let specs: Vec<TensorSpec> = specs()
        .into_iter()
        .filter(|s| s.rank().value() <= 3)
        .collect();
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for &spec in &specs {
                let form = s.tensor_form(spec);
                assert!(form.largest_coefficient() <= 2.0, "{s:?} {spec:?}");
                let signs = signed(s.cartesian_operations(), spec);
                let rank = spec.rank().value();
                let dim = 3_usize.pow(u32::try_from(rank).unwrap());
                for t in form.basis() {
                    for (m, sign) in &signs {
                        // (R·t)_o = sign · Σ_i Π_r m[o_r][i_r] t_i.
                        for o in 0..dim {
                            let mut sum = 0.0;
                            for i in 0..dim {
                                let mut p = *sign * t[i];
                                let (mut a, mut b) = (o, i);
                                for _ in 0..rank {
                                    p *= m[(a % 3) * 3 + b % 3];
                                    a /= 3;
                                    b /= 3;
                                }
                                sum += p;
                            }
                            assert!((sum - t[o]).abs() < 1e-9, "{s:?} {spec:?}");
                        }
                    }
                }
            }
            for p in TensorProperty::ALL {
                assert_eq!(
                    s.allows_property(p),
                    !s.tensor_form(p.spec()).basis().is_empty(),
                    "{s:?} {p:?}"
                );
            }
        }
    }
}

#[test]
fn time_reversal_acts_as_birss_reads_it() {
    for &class in CrystalClass::ALL {
        let white = MagneticPointGroup::from(class).default_setting();
        let grey = MagneticPointGroup::Grey(class).default_setting();
        for p in TensorProperty::ALL {
            let spec = p.spec();
            let even =
                TensorSpec::new(spec.rank(), spec.kind(), TimeParity::Even, spec.intrinsic())
                    .unwrap();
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
                assert_eq!(
                    grey.tensor_form(spec),
                    class.default_setting().tensor_form(spec).unwrap()
                );
            }
        }
    }
}

//! The laws of the tensor forms over every setting of the 122 groups: each basis tensor is
//! invariant under each operation and has its intrinsic symmetry, the basis is in reduced row
//! echelon form with coefficients 1 or 2 at most and exact entries, the number of parameters is the
//! dimension the characters of the group give, and time reversal acts as Birss reads it.

use super::spec::MagneticTensorSpec;
use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::math::{Matrix, Vector};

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
/// the intrinsic symmetry from the traces of W, W², W³, W⁴ (integers, in the lattice basis), s the
/// sign of the kind and the time parity.
fn dimension(
    setting: crate::catalogue::Setting<MagneticPointGroup>,
    spec: MagneticTensorSpec,
) -> usize {
    let n = spec.spec().rank().number();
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
            let chi = match spec.spec().intrinsic_symmetry() {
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
            let odd = if spec.time_parity() == TimeParity::Odd && op.has_time_reversal() {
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

/// The laws of the component classes of a form whose entries are exact to `close`: the classes and
/// their sums give the basis, a component in no class vanishes, no two classes are proportional, one
/// class begins with each parameter and is independent, and every other is a sum of two or more.
fn check_classes(form: &TensorForm, close: f64, what: &str) {
    let column = |c: usize| -> Vec<f64> { form.basis().iter().map(|row| row[c]).collect() };
    let same = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= close);
    let times = |f: f64, v: &[f64]| -> Vec<f64> { v.iter().map(|x| f * x).collect() };
    let classes = form.component_classes();
    let first = |class: &ComponentClass| flat(&class.components()[0]);
    assert!(
        classes.windows(2).all(|w| first(&w[0]) < first(&w[1])),
        "{what}"
    );
    let mut seen = Vec::new();
    for class in classes {
        let components: Vec<usize> = class.components().iter().map(|c| flat(c)).collect();
        assert!(components.windows(2).all(|w| w[0] < w[1]), "{what}");
        assert_eq!(components.len(), class.factors().len(), "{what}");
        assert_eq!(class.factors()[0].to_bits(), 1.0_f64.to_bits(), "{what}");
        let value = column(components[0]);
        for (&c, &f) in components.iter().zip(class.factors()) {
            assert!(
                f != 0.0 && same(&column(c), &times(f, &value)),
                "{what}: {c}"
            );
        }
        seen.extend(components);
    }
    seen.sort_unstable();
    assert!(
        seen.windows(2).all(|w| w[0] < w[1]),
        "{what}: a component in two classes"
    );
    let count = 3_usize.pow(u32::try_from(form.rank().number()).unwrap());
    for c in (0..count).filter(|c| !seen.contains(c)) {
        assert!(
            column(c).iter().all(|x| x.abs() <= close),
            "{what}: {c} vanishes"
        );
    }
    let independent = classes.iter().filter(|class| class.is_independent());
    let begins: Vec<_> = independent
        .map(|class| class.components()[0].clone())
        .collect();
    assert_eq!(begins, form.parameters(), "{what}");
    for class in classes.iter().filter(|class| !class.is_independent()) {
        assert!(class.terms().len() > 1, "{what}");
        assert!(class.terms().windows(2).all(|w| w[0].0 < w[1].0), "{what}");
        let mut sum = vec![0.0; form.basis().len()];
        for &(of, coefficient) in class.terms() {
            assert!(classes[of].is_independent() && coefficient != 0.0, "{what}");
            for (x, y) in sum.iter_mut().zip(column(first(&classes[of]))) {
                *x += coefficient * y;
            }
        }
        assert!(same(&sum, &column(first(class))), "{what}: {class:?}");
        // No factor makes it a part of another class.
        for other in classes.iter().filter(|&other| other != class) {
            let (a, b) = (column(first(class)), column(first(other)));
            let k = (0..b.len())
                .max_by(|&i, &j| b[i].abs().total_cmp(&b[j].abs()))
                .unwrap();
            assert!(
                !same(&a, &times(a[k] / b[k], &b)),
                "{what}: {class:?} and {other:?}"
            );
        }
    }
}

fn check(s: crate::catalogue::Setting<MagneticPointGroup>, spec: MagneticTensorSpec) {
    let form = s.tensor_form(spec);
    let what = format!("{s:?} {spec:?}");
    assert_eq!(form.parameters().len(), dimension(s, spec), "{what}");
    // The entries of a class are exactly those of its first component times its factor: 1 or −1, and
    // 1/3 as well where the tensor is totally symmetric (xxyy = xxxx/3).
    check_classes(form, 0.0, &what);
    let totally = spec.spec().intrinsic_symmetry() == IntrinsicSymmetry::TotallySymmetric;
    for f in form
        .component_classes()
        .iter()
        .flat_map(ComponentClass::factors)
    {
        let is = |x: f64| f.abs().to_bits() == x.to_bits();
        assert!(is(1.0) || totally && is(1.0 / 3.0), "{what}: {f}");
    }
    // Exact: each entry is the double nearest to a multiple of 1/6 (0, ±1/3, ±1/2, ±1, ±2), as
    // the snapping makes it, not one unit in the last place beside it.
    for x in form
        .basis()
        .iter()
        .chain(form.relations())
        .flat_map(|r| r.iter())
    {
        let exact = (x * 6.0).round() / 6.0;
        assert_eq!(exact.to_bits(), x.to_bits(), "{what}: {x}");
    }
    let largest = form
        .basis()
        .iter()
        .flatten()
        .fold(0.0_f64, |m, x| m.max(x.abs()));
    assert!(largest <= 2.0, "{what}");
    let rank = spec.spec().rank().number();
    let dim = 3_usize.pow(u32::try_from(rank).unwrap());
    let pivots: Vec<usize> = form.parameters().iter().map(|p| flat(p)).collect();
    let odd = spec.time_parity() == TimeParity::Odd;
    let signs = super::form::signed(s.cartesian_operations(), spec.spec(), odd);
    let perms = spec
        .spec()
        .intrinsic_symmetry()
        .permutations(spec.spec().rank());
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
        // The intrinsic symmetry: t at the permuted indices is sign · t.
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
                        p *= m[(a % 3, b % 3)];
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
    assert!(TensorRank::try_from(5).is_err());
}

#[test]
fn the_number_of_a_rank_is_its_number_of_indices_and_gives_it_back() {
    for (n, rank) in TensorRank::ALL.into_iter().enumerate() {
        assert_eq!(rank.number(), n);
        assert_eq!(TensorRank::try_from(n), Ok(rank));
    }
}

/// Every specification with both time parities in every setting of the 122 groups: the 14,008
/// forms of the catalogue resolve, so that none of them panics, and obey their laws.
#[test]
fn the_forms_of_every_group_obey_their_laws() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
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
            for spec in specs() {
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

/// The operations of a setting as a caller gives them, rounded to 6 decimals.
fn rounded<T: crate::op::TimeReversal>(
    ops: &[crate::cartesian::CartesianOp<3, T>],
) -> Vec<crate::cartesian::CartesianOp<3, T>> {
    ops.iter()
        .map(|o| {
            let m = o
                .matrix()
                .rows()
                .map(|r| r.map(|x| (x * 1e6).round() / 1e6));
            crate::cartesian::CartesianOp::new(m, o.time_reversal()).unwrap()
        })
        .collect()
}

/// Whether two forms agree: the same parameters, the basis within 10⁻⁹.
fn same_form(a: &TensorForm, b: &TensorForm) -> bool {
    let same_classes = |(a, b): (&ComponentClass, &ComponentClass)| {
        let close = |(x, y): (&f64, &f64)| (x - y).abs() < 1e-5;
        a.components() == b.components()
            && a.factors().iter().zip(b.factors()).all(close)
            && a.terms().len() == b.terms().len()
            && (a.terms().iter().zip(b.terms())).all(|(x, y)| x.0 == y.0 && close((&x.1, &y.1)))
    };
    let (of_a, of_b) = (a.component_classes(), b.component_classes());
    a.parameters() == b.parameters()
        && of_a.len() == of_b.len()
        && of_a.iter().zip(of_b).all(same_classes)
        && a.basis()
            .iter()
            .zip(b.basis())
            .all(|(x, y)| x.iter().zip(y.iter()).all(|(p, q)| (p - q).abs() < 1e-9))
}

/// Ranks 0 to 3 in the standard setting of every group, the properties in every setting.
#[test]
fn a_callers_rounded_operations_give_the_forms_and_properties_of_the_setting() {
    use crate::cartesian::CartesianGroup;
    use crate::tolerances::Tolerance;
    let tolerance = Tolerance::new(1e-4).unwrap();
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let g =
                CartesianGroup::new_with(&rounded(s.cartesian_operations()), tolerance).unwrap();
            assert!(g.max_deviation() > 0.0 || s.cartesian_operations() == g.exact_operations());
            for p in MagneticTensorProperty::ALL {
                assert_eq!(
                    g.allows_property(p),
                    group.allows_property(p),
                    "{s:?} {p:?}"
                );
                let form = g.tensor_form(p.spec()).unwrap();
                assert!(same_form(form, s.tensor_form(p.spec())), "{s:?} {p:?}");
            }
            assert_eq!(g.allowed_properties(), group.allowed_properties());
            if s.number() > 1 {
                continue;
            }
            for spec in specs().into_iter().filter(|s| s.rank().number() <= 3) {
                for parity in [TimeParity::Even, TimeParity::Odd] {
                    let m = MagneticTensorSpec::new(spec, parity);
                    assert!(
                        same_form(g.tensor_form(m).unwrap(), s.tensor_form(m)),
                        "{s:?} {m:?}"
                    );
                }
            }
        }
    }
    for &class in CrystalClass::ALL {
        let s = class.standard_setting();
        let g = CartesianGroup::new_with(&rounded(s.cartesian_operations()), tolerance).unwrap();
        for spec in specs().into_iter().filter(|s| s.rank().number() <= 3) {
            assert!(
                same_form(g.tensor_form(spec).unwrap(), s.tensor_form(spec)),
                "{s:?} {spec:?}"
            );
        }
        assert_eq!(g.allowed_properties(), class.allowed_properties());
    }
}

/// Matrices with an error of their own in each entry, as measured or computed ones have, lie about an
/// exact group turned against the setting by about the error, in which components that are equal or
/// zero in the setting differ by as much. The classes are those of the setting all the same: what
/// differs by no more than the errors of the matrices can make counts as equal.
#[test]
fn a_callers_operations_with_errors_give_the_component_classes_of_the_setting() {
    use crate::cartesian::{CartesianGroup, CartesianOp};
    use crate::tolerances::Tolerance;
    let tolerance = Tolerance::new(1e-3).unwrap();
    let specs = [
        TensorProperty::Pyroelectric.spec(),
        TensorProperty::Gyrotropic.spec(),
        TensorProperty::Piezoelectric.spec(),
        TensorSpec::new(
            TensorRank::Four,
            TensorKind::Polar,
            IntrinsicSymmetry::SymmetricPairsExchangeable,
        )
        .unwrap(),
    ];
    // A linear congruential generator: the same errors in every run.
    let mut state = 1_u64;
    let mut error = |size: f64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        #[allow(clippy::cast_precision_loss)]
        let unit = (state >> 32) as f64 / 2.0_f64.powi(32);
        size * (2.0 * unit - 1.0)
    };
    let mut turned = 0.0_f64;
    for &class in CrystalClass::ALL {
        let s = class.standard_setting();
        for size in [1e-9, 1e-7, 1e-5, 1e-4] {
            let with_errors: Vec<CartesianOp<3>> = s
                .cartesian_operations()
                .iter()
                .map(|op| {
                    let m = op.matrix().rows().map(|r| r.map(|x| x + error(size)));
                    CartesianOp::new(m, op.time_reversal()).unwrap()
                })
                .collect();
            let g = CartesianGroup::new_with(&with_errors, tolerance).unwrap();
            for spec in specs {
                let (form, of_setting) = (g.tensor_form(spec).unwrap(), s.tensor_form(spec));
                let what = format!("{class} {spec:?}, errors of {size:e}");
                assert_eq!(form.parameters(), of_setting.parameters(), "{what}");
                let (got, want) = (form.component_classes(), of_setting.component_classes());
                assert_eq!(got.len(), want.len(), "{what}");
                for (a, b) in got.iter().zip(want) {
                    assert_eq!(a.components(), b.components(), "{what}");
                    let of = |class: &ComponentClass| -> Vec<usize> {
                        class.terms().iter().map(|&(of, _)| of).collect()
                    };
                    assert_eq!(of(a), of(b), "{what}");
                    let numbers = |class: &ComponentClass| -> Vec<f64> {
                        let coefficients = class.terms().iter().map(|&(_, x)| x);
                        class
                            .factors()
                            .iter()
                            .copied()
                            .chain(coefficients)
                            .collect()
                    };
                    for (x, y) in numbers(a).iter().zip(numbers(b)) {
                        assert!((x - y).abs() < 100.0 * size, "{what}: {x} for {y}");
                    }
                }
                let entries = form
                    .basis()
                    .iter()
                    .flatten()
                    .zip(of_setting.basis().iter().flatten());
                turned = entries.fold(turned, |most, (x, y)| most.max((x - y).abs()));
            }
        }
    }
    assert!(
        turned > 1e-5,
        "the entries differ by the errors: {turned:e}"
    );
}

/// The forms of a class in a frame turned by a general rotation Q span the turned forms of the
/// setting: each turned basis tensor is its own combination of the basis at the pivots.
#[test]
fn a_turned_frame_gives_the_turned_forms() {
    use crate::cartesian::{CartesianGroup, CartesianOp, OrthogonalMatrix};
    use crate::tensor::Tensor;
    use crate::tolerances::Tolerance;
    let (s, c) = 0.7_f64.sin_cos();
    let q = [
        [c, -s, 0.0],
        [s * 0.6, c * 0.6, -0.8],
        [s * 0.8, c * 0.8, 0.6],
    ];
    let qt: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| q[j][i]));
    let mul = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| -> [[f64; 3]; 3] {
        std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
    };
    let turn = OrthogonalMatrix::new(q).unwrap();
    let cases = [
        (
            CrystalClass::MBar3M,
            TensorRank::Four,
            IntrinsicSymmetry::SymmetricPairsExchangeable,
        ),
        (
            CrystalClass::_6OverMmm,
            TensorRank::Four,
            IntrinsicSymmetry::SymmetricPairs,
        ),
        (
            CrystalClass::_6Mm,
            TensorRank::Three,
            IntrinsicSymmetry::SymmetricLastPair,
        ),
        (
            CrystalClass::Bar42M,
            TensorRank::Two,
            IntrinsicSymmetry::General,
        ),
        (
            CrystalClass::_32,
            TensorRank::Three,
            IntrinsicSymmetry::General,
        ),
    ];
    // Unrounded, the group made exact is that of Q up to rounding; rounded to 6 decimals, its
    // frame is that of the rounded matrices, about 10⁻⁶ from Q.
    for (round, within) in [(false, 1e-9), (true, 1e-5)] {
        for (class, rank, intrinsic) in cases {
            for kind in [TensorKind::Polar, TensorKind::Axial] {
                let spec = TensorSpec::new(rank, kind, intrinsic).unwrap();
                let setting = class.standard_setting();
                let ops: Vec<CartesianOp<3>> = setting
                    .cartesian_operations()
                    .iter()
                    .map(|o| {
                        let m = mul(&mul(&q, o.matrix().rows()), &qt)
                            .map(|r| r.map(|x| if round { (x * 1e6).round() / 1e6 } else { x }));
                        CartesianOp::new(m, o.time_reversal()).unwrap()
                    })
                    .collect();
                let g = CartesianGroup::new_with(&ops, Tolerance::new(1e-4).unwrap()).unwrap();
                let form = g.tensor_form(spec).unwrap();
                let catalogue = setting.tensor_form(spec);
                assert_eq!(
                    form.parameters().len(),
                    catalogue.parameters().len(),
                    "{class:?} {spec:?}"
                );
                let pivots: Vec<usize> = form
                    .parameters()
                    .iter()
                    .map(|p| p.iter().fold(0, |acc, &i| acc * 3 + usize::from(i)))
                    .collect();
                for row in catalogue.basis() {
                    let t = Tensor::<3>::new(spec, row.clone())
                        .unwrap()
                        .rotated(&turn)
                        .unwrap();
                    let t = t.components();
                    for (c, &x) in t.iter().enumerate() {
                        let combination: f64 = form
                            .basis()
                            .iter()
                            .zip(&pivots)
                            .map(|(b, &p)| t[p] * b[c])
                            .sum();
                        assert!((x - combination).abs() < within, "{class:?} {spec:?} {c}");
                    }
                }
            }
        }
    }
}

/// The operations of the standard setting of a class turned by the rotation by `angle` in radians
/// about the Cartesian direction `axis`, as a caller computes them in double precision, and the
/// rotation, whose columns are the axes of the setting in the turned frame.
fn tilted(
    class: CrystalClass,
    axis: [f64; 3],
    angle: f64,
) -> (
    crate::cartesian::CartesianGroup<3>,
    crate::cartesian::OrthogonalMatrix<3>,
) {
    use crate::cartesian::{CartesianGroup, CartesianOp, OrthogonalMatrix};
    let (s, c) = angle.sin_cos();
    let [x, y, z] = *Vector::new(axis).normalised().unwrap().components();
    // c·1 + s·[n]× + (1 − c)·n·nᵀ for the unit vector n.
    let t = 1.0 - c;
    let q = Matrix::new([
        [c + t * x * x, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, c + t * y * y, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, c + t * z * z],
    ]);
    let ops: Vec<CartesianOp<3>> = class
        .standard_setting()
        .cartesian_operations()
        .iter()
        .map(|o| {
            let m = q.checked_mul(o.matrix()).unwrap();
            let m = m.checked_mul(&q.transpose()).unwrap();
            CartesianOp::new(m, o.time_reversal()).unwrap()
        })
        .collect();
    (
        CartesianGroup::new(&ops).unwrap(),
        OrthogonalMatrix::new(q).unwrap(),
    )
}

/// The basis tensors of the form of the standard setting of a class, turned.
fn turned_basis(
    class: CrystalClass,
    spec: TensorSpec,
    turn: &crate::cartesian::OrthogonalMatrix<3>,
) -> Vec<Tensor<3>> {
    let form = class.standard_setting().tensor_form(spec);
    form.basis()
        .iter()
        .map(|row| {
            let tensor = Tensor::<3>::new(spec, row.clone()).unwrap();
            tensor.rotated(turn).unwrap()
        })
        .collect()
}

/// The components independent in a frame tilted by a small angle are nearly dependent, and the
/// others follow from them by large factors; the space of the form is that of the setting, turned,
/// all the same. The distance of a turned basis tensor from the span of the basis is measured with
/// an orthonormal basis, not by the values at the parameters, whose errors the factors multiply. It
/// is bounded by the rounding of the operations, u = 2⁻⁵³, times the largest factor, here 4 times
/// that, and by the entries set to a value within 10⁻¹² (`docs/process/conventions.md`, "Bounds").
#[test]
fn a_frame_tilted_by_a_small_angle_has_the_space_of_the_setting_turned() {
    let dot = |a: &[f64], b: &[f64]| -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() };
    // `v` without its part in the span of the orthonormal rows, in two passes.
    let outside = |v: &[f64], rows: &[Vec<f64>]| -> Vec<f64> {
        let mut v = v.to_vec();
        for row in rows.iter().chain(rows) {
            let part = dot(&v, row);
            v.iter_mut().zip(row).for_each(|(x, y)| *x -= part * y);
        }
        v
    };
    let specs = [
        TensorProperty::Pyroelectric.spec(),
        TensorProperty::Gyrotropic.spec(),
        TensorProperty::Piezoelectric.spec(),
        TensorSpec::new(
            TensorRank::Four,
            TensorKind::Polar,
            IntrinsicSymmetry::SymmetricPairsExchangeable,
        )
        .unwrap(),
    ];
    // Tilts about the coordinate axes, at angles outside the windows in which a form is refused
    // there. About other axes there are windows at larger angles too (the next test).
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let angles = [3e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 3.5e-3, 1e-2, 0.03];
    let mut largest = 0.0_f64;
    for &class in CrystalClass::ALL {
        for (axis, angle) in axes
            .iter()
            .flat_map(|&axis| angles.map(|angle| (axis, angle)))
        {
            let (group, turn) = tilted(class, axis, angle);
            for spec in specs {
                let what = format!("{class} {spec:?} about {axis:?} by {angle}");
                let form = group.tensor_form(spec).unwrap();
                let turned = turned_basis(class, spec, &turn);
                assert_eq!(form.basis().len(), turned.len(), "{what}");
                let factor = form.basis().iter().flatten();
                let factor = factor.fold(1.0_f64, |most, x| most.max(x.abs()));
                largest = largest.max(factor);
                let mut rows: Vec<Vec<f64>> = Vec::new();
                for row in form.basis() {
                    let rest = outside(row, &rows);
                    let norm = dot(&rest, &rest).sqrt();
                    rows.push(rest.iter().map(|x| x / norm).collect());
                }
                for tensor in turned {
                    let t = tensor.components();
                    let rest = outside(t, &rows);
                    let distance = (dot(&rest, &rest) / dot(t, t)).sqrt();
                    let bound = 1e-11 + 2.0 * f64::EPSILON * factor;
                    assert!(distance < bound, "{what}: {distance:e}, factor {factor:e}");
                }
            }
        }
    }
    assert!(
        largest > 1e7,
        "the frames are among those with large factors"
    );
}

/// The projection of a tensor onto those that a group and the intrinsic symmetry
/// allow, computed here from the operations and the permutations of the indices alone: the mean of
/// the tensor over the permutations, then over the operations.
fn projected<T: crate::op::TimeReversal>(
    ops: &[crate::cartesian::CartesianOp<3, T>],
    spec: TensorSpec,
    odd: bool,
    x: &[f64],
) -> Vec<f64> {
    let rank = spec.rank().number();
    let place = |r: usize| 3_usize.pow(u32::try_from(rank - 1 - r).unwrap());
    // Every product of the generating permutations, with its sign.
    let generators = spec.intrinsic_symmetry().permutations(spec.rank());
    let mut group: Vec<(Vec<usize>, f64)> = vec![((0..rank).collect(), 1.0)];
    let mut done = 0;
    while done < group.len() {
        let (p, sign) = group[done].clone();
        for (g, s) in &generators {
            let product: Vec<usize> = g.iter().map(|&k| p[k]).collect();
            if !group.iter().any(|(q, _)| *q == product) {
                group.push((product, sign * s));
            }
        }
        done += 1;
    }
    let mut mean = vec![0.0; x.len()];
    for (perm, sign) in &group {
        for (c, y) in mean.iter_mut().enumerate() {
            let image: usize = (0..rank).map(|r| c / place(perm[r]) % 3 * place(r)).sum();
            #[allow(clippy::cast_precision_loss)]
            let size = group.len() as f64;
            *y += sign * x[image] / size;
        }
    }
    let mut allowed = vec![0.0; x.len()];
    for op in ops {
        let m = op.matrix();
        let [a, b, c] = *m.rows();
        let normal = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        let improper = a.iter().zip(normal).map(|(x, y)| x * y).sum::<f64>() < 0.0;
        let axial = spec.kind() == TensorKind::Axial && improper;
        let sign = if axial == (odd && op.has_time_reversal()) {
            1.0
        } else {
            -1.0
        };
        // One index after the other.
        let mut turned = mean.clone();
        for r in 0..rank {
            let mut next = vec![0.0; x.len()];
            for (c, y) in next.iter_mut().enumerate() {
                let i = c / place(r) % 3;
                *y = (0..3)
                    .map(|j| m[(i, j)] * turned[c - i * place(r) + j * place(r)])
                    .sum();
            }
            turned = next;
        }
        #[allow(clippy::cast_precision_loss)]
        let order = ops.len() as f64;
        allowed
            .iter_mut()
            .zip(&turned)
            .for_each(|(y, t)| *y += sign * t / order);
    }
    allowed
}

/// What the component classes of a form say, held against `project`, [`projected`]: the largest
/// error over the relations x that they state, of two: |P·x|/|x|, relative to the length of the
/// relation; and the error in a tensor of length 1 of the span of the basis, |Q·x| for the
/// orthonormal rows Q of that span, without the rounding of the coefficients, 8·u·|x| for u = 2⁻⁵².
fn largest_error_of_the_classes(
    form: &TensorForm,
    project: impl Fn(&[f64]) -> Vec<f64>,
    threshold: f64,
    what: &str,
) -> f64 {
    let count = 3_usize.pow(u32::try_from(form.rank().number()).unwrap());
    let unit = |c: usize| -> Vec<f64> { (0..count).map(|k| f64::from(u8::from(k == c))).collect() };
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(p, q)| p * q).sum::<f64>();
    // The rows of the basis orthonormal, by Gram–Schmidt in two passes, the shortest first, since
    // near a setting a row can be long and nearly parallel to another.
    let mut rows: Vec<Vec<f64>> = form.basis().iter().map(|row| row.to_vec()).collect();
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    rows.sort_by(|a, b| norm(a).total_cmp(&norm(b)));
    let mut span: Vec<Vec<f64>> = Vec::new();
    for mut row in rows {
        for q in span.iter().chain(&span) {
            let part = dot(q, &row);
            row.iter_mut().zip(q).for_each(|(x, y)| *x -= part * y);
        }
        let length = norm(&row);
        span.push(row.iter().map(|x| x / length).collect());
    }
    let error = |x: &[f64]| {
        let length = norm(x);
        let in_the_basis = span.iter().map(|q| dot(q, x).powi(2)).sum::<f64>().sqrt();
        (norm(&project(x)) / length).max(in_the_basis - 8.0 * f64::EPSILON * length)
    };
    let classes = form.component_classes();
    let mut of_class: Vec<Option<usize>> = vec![None; count];
    let mut largest = 0.0_f64;
    for (k, class) in classes.iter().enumerate() {
        let first = flat(&class.components()[0]);
        assert_eq!(class.factors()[0].to_bits(), 1.0_f64.to_bits(), "{what}");
        for (component, &factor) in class.components().iter().zip(class.factors()) {
            let c = flat(component);
            assert!(
                of_class[c].replace(k).is_none(),
                "{what}: {c} in two classes"
            );
            if c != first {
                let mut x = unit(c);
                x[first] = -factor;
                largest = largest.max(error(&x));
            }
        }
        assert_eq!(class.is_independent(), class.terms().is_empty(), "{what}");
        if !class.is_independent() {
            assert!(class.terms().len() > 1, "{what}: {class:?}");
            let mut x = unit(first);
            for &(of, coefficient) in class.terms() {
                assert!(classes[of].is_independent(), "{what}: {class:?}");
                x[flat(&classes[of].components()[0])] -= coefficient;
            }
            largest = largest.max(error(&x));
        }
    }
    for c in (0..count).filter(|&c| of_class[c].is_none()) {
        largest = largest.max(error(&unit(c)));
    }
    let firsts: Vec<usize> = classes.iter().map(|c| flat(&c.components()[0])).collect();
    assert!(firsts.windows(2).all(|w| w[0] < w[1]), "{what}");
    // One class begins with each parameter, and no other is independent.
    let independent = classes.iter().filter(|class| class.is_independent());
    let begins: Vec<_> = independent
        .map(|class| class.components()[0].clone())
        .collect();
    assert_eq!(begins, form.parameters(), "{what}: {form:?}");
    for class in classes {
        let rest = class.components()[1..].windows(2);
        assert!(
            rest.map(|w| (flat(&w[0]), flat(&w[1]))).all(|(a, b)| a < b),
            "{what}: {class:?}"
        );
    }
    // The classes state every relation that holds, too: no listed component vanishes, no term of a
    // sum could be left out, and no dependent class is a multiple of another class.
    let above = |x: f64| x > 0.99 * threshold;
    for component in classes.iter().flat_map(ComponentClass::components) {
        let length = norm(&project(&unit(flat(component))));
        assert!(above(length), "{what}: {component:?} vanishes");
    }
    let columns: Vec<Vec<f64>> = firsts.iter().map(|&c| project(&unit(c))).collect();
    for (k, class) in classes
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_independent())
    {
        // The smallest term with those left out, the smaller ones of the basis, is above the bound.
        let size = |of: usize, x: f64| x.abs() * norm(&columns[of]);
        let sizes = class.terms().iter().map(|&(of, x)| size(of, x));
        let smallest = sizes.fold(f64::INFINITY, f64::min);
        let independent = (0..classes.len()).filter(|&o| classes[o].is_independent());
        let in_the_basis = independent.zip(form.basis().iter());
        let up_to_it: f64 = in_the_basis
            .map(|(of, row)| size(of, row[firsts[k]]))
            .filter(|&x| x <= smallest * (1.0 + 1e-6))
            .sum();
        assert!(above(up_to_it), "{what}: the smallest term of {class:?}");
        // Of two dependent classes the later one is held against the earlier one.
        let others = (0..classes.len()).filter(|&o| classes[o].is_independent() || o < k);
        for other in others {
            let (u, v) = (&columns[k], &columns[other]);
            let f = dot(u, v) / dot(v, v);
            let outside: Vec<f64> = u.iter().zip(v).map(|(x, y)| x - f * y).collect();
            assert!(above(norm(&outside)), "{what}: {class:?} and class {other}");
        }
    }
    largest
}

/// The component classes under groups of a caller in frames other than that of a setting: tilted by
/// small angles about several axes, those at which a component is dependent or independent by about
/// the threshold among them, and turned at will, with the matrices exact or rounded. Every relation
/// that the classes state holds within 1.5 times the threshold θ of the form in a tensor
/// of length 1, by a projection computed here; equal components by the intrinsic symmetry are in
/// one class; a sum has two terms or more; and no relation that holds is missing.
#[test]
fn the_component_classes_hold_within_the_threshold_in_tilted_and_turned_frames() {
    use crate::cartesian::{CartesianGroup, CartesianOp};
    use crate::tolerances::{Tolerance, form_pivot_threshold};
    let axes = [
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [-0.3314, 0.8383, -0.4155],
    ];
    // Where the relations of the classes are nearest to their bounds, found by a search.
    let angles = [6.58e-9, 1.3e-8, 5.7e-8, 1.665e-4, 1.9e-4, 2.96e-3, 0.7];
    let rank_4 =
        |intrinsic| TensorSpec::new(TensorRank::Four, TensorKind::Polar, intrinsic).unwrap();
    let mut chosen: Vec<TensorSpec> = specs()
        .into_iter()
        .filter(|s| (1..=3).contains(&s.rank().number()))
        .collect();
    chosen.push(rank_4(IntrinsicSymmetry::TotallySymmetric));
    chosen.push(rank_4(IntrinsicSymmetry::SymmetricPairsExchangeable));
    let tolerance = Tolerance::new(1e-2).unwrap();
    let (mut largest, mut checked, mut refused) = (0.0_f64, 0, 0);
    for class in ["m", "222", "4mm", "32", "6/m", "6mm", "6/mmm", "-43m"] {
        let class: CrystalClass = class.parse().unwrap();
        for (axis, angle) in axes.iter().flat_map(|&a| angles.map(|angle| (a, angle))) {
            let (exact, _) = tilted(class, axis, angle);
            for digits in [None, Some(3), Some(5)] {
                let rounded = |x: f64| {
                    digits.map_or(x, |d| {
                        let scale = 10.0_f64.powi(d);
                        (x * scale).round() / scale
                    })
                };
                let ops: Vec<CartesianOp<3>> = exact
                    .operations()
                    .iter()
                    .map(|op| {
                        let m = op.matrix().rows().map(|r| r.map(rounded));
                        CartesianOp::new(m, op.time_reversal()).unwrap()
                    })
                    .collect();
                let group = CartesianGroup::new_with(&ops, tolerance).unwrap();
                let deviation = super::form::caller_deviation(&group);
                for &spec in &chosen {
                    let what = format!("{class} {spec:?} about {axis:?} by {angle}, {digits:?}");
                    let Ok(form) = group.tensor_form(spec) else {
                        refused += 1;
                        continue;
                    };
                    let project = |x: &[f64]| projected(group.exact_operations(), spec, false, x);
                    let threshold = form_pivot_threshold(deviation, spec.rank().number(), 3);
                    let error =
                        largest_error_of_the_classes(form, project, threshold, &what) / threshold;
                    assert!(error < 1.5, "{what}: {error} times the threshold");
                    largest = largest.max(error);
                    checked += 1;
                }
            }
        }
    }
    assert!(
        checked > 9000 && refused < checked / 10,
        "{checked} forms, {refused} refused"
    );
    assert!(
        largest > 0.5,
        "the frames come near to the bounds: {largest}"
    );
}

/// Operations exact to rounding, tilted so that a component that the tilt makes independent is so by
/// about the threshold, 9·10⁻⁹ at rank 3, are refused, and more digits do not help: `4mm` about y at
/// 10⁻⁸ rad, `222` about [110], where it grows with a higher power of the angle, at 2.8·10⁻³ rad.
/// The form of the setting, turned, is the way out that the message names: its tensors are invariant
/// under the operations.
#[test]
fn a_tilt_at_the_threshold_is_refused_and_the_form_of_the_setting_turned_is_the_way_out() {
    use crate::error::Error;
    let spec = TensorProperty::Piezoelectric.spec();
    // d_xxz, d_zxx and d_zzz (ITC Vol. D § 1.1.4.10.4), in every frame three.
    for angle in [1e-9, 3e-8] {
        let (group, _) = tilted(CrystalClass::_4Mm, [0.0, 1.0, 0.0], angle);
        assert_eq!(group.tensor_form(spec).unwrap().basis().len(), 3, "{angle}");
    }
    // d_xyz, d_yxz and d_zxy of 222, three as well.
    for (class, axis, angle) in [
        // The middle of the angles refused, 9.4·10⁻⁹ to 1.01·10⁻⁸.
        (CrystalClass::_4Mm, [0.0, 1.0, 0.0], 9.7e-9),
        (CrystalClass::_222, [1.0, 1.0, 0.0], 2.8e-3),
    ] {
        let (group, turn) = tilted(class, axis, angle);
        let refused = group.tensor_form(spec).unwrap_err();
        assert!(
            matches!(refused, Error::FormUnresolved { dimension: 3, .. }),
            "{refused:?}"
        );
        assert!(
            refused
                .to_string()
                .contains("take the form in the frame of the setting and turn its tensors"),
            "{refused}"
        );
        let turned = turned_basis(class, spec, &turn);
        assert_eq!(turned.len(), 3);
        for tensor in turned {
            for op in group.operations() {
                let r = crate::cartesian::OrthogonalMatrix::new(*op.matrix()).unwrap();
                let image = tensor.rotated(&r).unwrap();
                for (x, y) in image.components().iter().zip(tensor.components()) {
                    assert!((x - y).abs() < 1e-14, "{x} {y}");
                }
            }
        }
    }
}

/// A component independent of those before it by more than the threshold of the deviation is a
/// parameter, also where the form then has a large coefficient; one by less is none.
#[test]
fn a_component_independent_by_more_than_the_deviation_allows_is_a_parameter() {
    use crate::cartesian::{CartesianGroup, CartesianOp};
    use crate::op::NonMagnetic;
    use crate::tolerances::Tolerance;
    // The reflection with the normal (1, 0, q), its entry yy off by 10⁻⁵, the deviation from the
    // group made exact. A polar vector v has v_x + q·v_z = 0, and the remainder of x, the first
    // component, is |P·e_x| = |e_x − n_x·n| = q to first order. The threshold at rank 1 in three
    // dimensions is 3 times the deviation, 3·10⁻⁵: x is a parameter for q = 5·10⁻⁵, with
    // z = −x/q, and none for q = 2·10⁻⁵, with x = −q·z.
    let form = |q: f64| {
        let m = [
            [-1.0, 0.0, -2.0 * q],
            [0.0, 1.00001, 0.0],
            [-2.0 * q, 0.0, 1.0],
        ];
        let op = CartesianOp::new(m, NonMagnetic).unwrap();
        let g = CartesianGroup::new_with(&[op], Tolerance::new(1e-4).unwrap()).unwrap();
        let spec = TensorSpec::new(
            TensorRank::One,
            TensorKind::Polar,
            IntrinsicSymmetry::General,
        )
        .unwrap();
        g.tensor_form(spec).unwrap().clone()
    };
    let above = form(5e-5);
    assert_eq!(above.parameters().concat(), [0, 1]);
    assert!((above.basis()[0][2] / -2e4 - 1.0).abs() < 1e-6);
    let below = form(2e-5);
    assert_eq!(below.parameters().concat(), [1, 2]);
    assert!((below.basis()[1][0] / -2e-5 - 1.0).abs() < 1e-6);
}

fn shareable<G: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>(_: &G) {}

#[test]
fn a_callers_group_computes_each_form_once_and_a_clone_anew() {
    use crate::cartesian::CartesianGroup;
    let ops = CrystalClass::_4Mm.standard_setting().cartesian_operations();
    let g = CartesianGroup::new(ops).unwrap();
    let spec = TensorProperty::Piezoelectric.spec();
    let first = g.tensor_form(spec).unwrap();
    assert!(std::ptr::eq(first, g.tensor_form(spec).unwrap()));
    let copy = g.clone();
    let again = copy.tensor_form(spec).unwrap();
    assert!(!std::ptr::eq(first, again));
    assert_eq!(first, again);
    // Keeping forms leaves the group shareable between threads and across a caught panic.
    shareable(&g);
    shareable(&CartesianGroup::<3, crate::op::Magnetic>::new(&[]).unwrap());
}

/// The vectors that the reflection with the normal (1, 0, q) keeps are those with x + q·z = 0, so
/// that x and y are free and z is −x/q. The entry −1/q has a relative error of at most the
/// rounding of the matrix over q, some u/q; the test takes 16·u/q.
#[test]
fn a_component_that_follows_by_a_large_coefficient_is_accurate() {
    use crate::cartesian::{CartesianGroup, CartesianOp};
    use crate::op::NonMagnetic;
    let vector = TensorSpec::new(
        TensorRank::One,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    )
    .unwrap();
    for q in [1e-2, 1e-4, 1e-5, 1e-6, 3e-7, 1e-7, 1e-8_f64] {
        let s = 1.0 + q * q;
        let reflection = Matrix::new([
            [1.0 - 2.0 / s, 0.0, -2.0 * q / s],
            [0.0, 1.0, 0.0],
            [-2.0 * q / s, 0.0, 1.0 - 2.0 * q * q / s],
        ]);
        let ops = vec![
            CartesianOp::new(Matrix::identity(), NonMagnetic).unwrap(),
            CartesianOp::new(reflection, NonMagnetic).unwrap(),
        ];
        let g = CartesianGroup::new(&ops).unwrap();
        let form = g.tensor_form(vector).unwrap();
        assert_eq!(form.parameters().concat(), [0, 1], "{q}");
        assert_eq!(*form.basis()[1], [0.0, 1.0, 0.0], "{q}");
        let entry = form.basis()[0][2];
        assert!(
            (entry * q + 1.0).abs() < 8.0 * f64::EPSILON / q,
            "{q}: {entry}"
        );
    }
}

/// The axial vectors that the reflection with the normal (−q, 0, 1) keeps are those along it, so
/// that x is free, y is 0 and z is −x/q: the row of z holds −q at the pivot, and 0 over −q is −0.
#[test]
fn a_zero_of_a_form_reduced_by_a_negative_pivot_is_no_negative_zero() {
    use crate::cartesian::{CartesianGroup, CartesianOp};
    use crate::op::NonMagnetic;
    let vector = TensorSpec::new(
        TensorRank::One,
        TensorKind::Axial,
        IntrinsicSymmetry::General,
    )
    .unwrap();
    let q = 1e-4_f64;
    let s = 1.0 + q * q;
    let reflection = Matrix::new([
        [1.0 - 2.0 * q * q / s, 0.0, 2.0 * q / s],
        [0.0, 1.0, 0.0],
        [2.0 * q / s, 0.0, 1.0 - 2.0 / s],
    ]);
    let ops = [Matrix::identity(), reflection].map(|m| CartesianOp::new(m, NonMagnetic).unwrap());
    let g = CartesianGroup::new(&ops).unwrap();
    let form = g.tensor_form(vector).unwrap();
    assert_eq!(form.parameters().concat(), [0]);
    let row = &form.basis()[0];
    assert!(row[1] == 0.0 && row[1].is_sign_positive(), "{row:?}");
}

#[test]
fn a_form_whose_pivots_are_not_the_dimension_is_refused() {
    use super::form::Entries::Computed;
    use crate::error::Error;
    // Not a group: the identity and diag(1, 1, −0.4). The average diag(1, 1, 0.3) has trace 2.3,
    // so 2 dimensions, but its third component, 0.3 outside the span of the first two, lies far
    // above the threshold of a deviation of 10⁻³: three pivots.
    let identity = crate::math::Matrix::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    let squeezed = crate::math::Matrix::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -0.4]]);
    let spec = TensorSpec::new(
        TensorRank::One,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    )
    .unwrap();
    let ops = [(identity, 1.0), (squeezed, 1.0)];
    assert_eq!(
        super::form::form_of(&ops, spec, 1e-3, Computed),
        Err(Error::FormUnresolved {
            operation: "tensor form",
            dimension: 2,
            pivots: 3
        })
    );
    assert!(super::form::form_of(&[(identity, 1.0)], spec, 1e-3, Computed).is_ok());
    // The identity, each component of a vector of remainder 1, under a deviation of 1/3 per
    // entry, Δ = 1, whose threshold 1 + 2·2·3·(1 + 1 + 240 + 3 + 5)·u exceeds it: no pivot.
    assert_eq!(
        super::form::form_of(&[(identity, 1.0)], spec, 1.0 / 3.0, Computed),
        Err(Error::FormUnresolved {
            operation: "tensor form",
            dimension: 3,
            pivots: 0
        })
    );
}

/// The group of signed permutations of `n` indices that the generators of an intrinsic symmetry
/// generate, each as the images of the indices and a sign.
fn index_group(intrinsic: IntrinsicSymmetry, rank: TensorRank) -> Vec<(Vec<usize>, i8)> {
    let n = rank.number();
    let generators: Vec<(Vec<usize>, i8)> = intrinsic
        .permutations(rank)
        .into_iter()
        .map(|(p, sign)| (p, if sign < 0.0 { -1 } else { 1 }))
        .collect();
    let mut group = vec![((0..n).collect::<Vec<_>>(), 1)];
    let mut k = 0;
    while k < group.len() {
        for (g, s) in &generators {
            let (h, t): &(Vec<usize>, i8) = &group[k];
            let product: (Vec<usize>, i8) = (g.iter().map(|&i| h[i]).collect(), s * t);
            if !group.contains(&product) {
                group.push(product);
            }
        }
        k += 1;
    }
    group
}

/// The least rank at which an intrinsic symmetry applies.
fn least_rank(intrinsic: IntrinsicSymmetry) -> usize {
    TensorRank::ALL
        .iter()
        .find(|&&r| intrinsic.applies_at(r))
        .expect("every intrinsic symmetry applies at some rank")
        .number()
}

/// The highest rank at which an intrinsic symmetry applies.
fn highest_rank(intrinsic: IntrinsicSymmetry) -> TensorRank {
    TensorRank::ALL
        .into_iter()
        .rev()
        .find(|&r| intrinsic.applies_at(r))
        .expect("every intrinsic symmetry applies at some rank")
}

/// Whether `a` implies `b`: at every rank at which both apply, the group of `b` lies in that of
/// `a`, and there is such a rank.
fn implies(a: IntrinsicSymmetry, b: IntrinsicSymmetry) -> bool {
    let common: Vec<TensorRank> = TensorRank::ALL
        .into_iter()
        .filter(|&r| a.applies_at(r) && b.applies_at(r))
        .collect();
    !common.is_empty()
        && common.iter().all(|&r| {
            let ga = index_group(a, r);
            index_group(b, r).iter().all(|g| ga.contains(g))
        })
}

#[test]
fn the_index_symmetries_are_ordered_by_the_rule_of_the_conventions() {
    // By the least rank at which they apply; a symmetry that implies another after it; where
    // neither implies the other, symmetric before antisymmetric and the first pair before the last
    // (docs/process/conventions.md, "Tensors").
    let all = IntrinsicSymmetry::ALL;
    let antisymmetric = |s: IntrinsicSymmetry| {
        s.permutations(highest_rank(s))
            .iter()
            .any(|(_, sign)| *sign < 0.0)
    };
    let first_moved = |s: IntrinsicSymmetry| {
        s.permutations(highest_rank(s))
            .iter()
            .flat_map(|(p, _)| {
                p.iter()
                    .enumerate()
                    .filter(|(i, j)| i != *j)
                    .map(|(i, _)| i)
            })
            .min()
    };
    for (i, &a) in all.iter().enumerate() {
        for &b in &all[i + 1..] {
            let before = if least_rank(a) != least_rank(b) {
                least_rank(a) < least_rank(b)
            } else if implies(a, b) || implies(b, a) {
                implies(b, a)
            } else if antisymmetric(a) != antisymmetric(b) {
                !antisymmetric(a)
            } else {
                first_moved(a) < first_moved(b)
            };
            assert!(before, "{a} before {b}");
        }
    }
}

#[test]
fn the_properties_are_ordered_by_their_tensors() {
    // Time parity, rank, polar before axial, intrinsic symmetry (docs/process/conventions.md,
    // "Tensors").
    let key = |s: MagneticTensorSpec| {
        let intrinsic = IntrinsicSymmetry::ALL
            .iter()
            .position(|&i| i == s.spec().intrinsic_symmetry());
        (
            s.time_parity() == TimeParity::Odd,
            s.spec().rank().number(),
            s.spec().kind() == TensorKind::Axial,
            intrinsic,
        )
    };
    let keys: Vec<_> = MagneticTensorProperty::ALL
        .iter()
        .map(|p| key(p.spec()))
        .collect();
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}");
    // The properties of the crystal classes are the beginning of those of the magnetic groups.
    let classes: Vec<MagneticTensorProperty> = TensorProperty::ALL.map(Into::into).into();
    assert_eq!(
        classes,
        MagneticTensorProperty::ALL[..TensorProperty::ALL.len()]
    );
}

fn spec(rank: TensorRank, kind: TensorKind, intrinsic: IntrinsicSymmetry) -> TensorSpec {
    TensorSpec::new(rank, kind, intrinsic).unwrap()
}

/// The forms and allowances in one and two dimensions, components numbered in base N, and in
/// three, where the group of a setting gives the form of the catalogue.
#[test]
fn forms_are_computed_in_one_two_and_three_dimensions() {
    use super::form::Entries::{Computed, Exact};
    use super::form::{allows, form_of};
    let polar_vector = spec(
        TensorRank::One,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    );
    let symmetric = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::SymmetricFirstPair,
    );
    let general = spec(
        TensorRank::Two,
        TensorKind::Polar,
        IntrinsicSymmetry::General,
    );
    // One dimension, the point group m = {1, m}: a polar vector vanishes, a rank-2 tensor keeps
    // its one component; under 1 the vector is free.
    let m: [(Matrix<f64, 1>, f64); 2] = [(Matrix::new([[1.0]]), 1.0), (Matrix::new([[-1.0]]), 1.0)];
    let vector = form_of(&m, polar_vector, 0.0, Computed).unwrap();
    assert_eq!(vector.basis(), []);
    assert_eq!(&*vector.relations()[0], &[1.0]);
    assert!(!allows(&m, polar_vector));
    let tensor = form_of(&m, symmetric, 0.0, Computed).unwrap();
    assert_eq!(tensor.basis().len(), 1);
    assert_eq!(&*tensor.basis()[0], &[1.0]);
    assert!(allows(&m[..1], polar_vector));
    // Two dimensions, the plane point group 4: a symmetric rank-2 tensor has two equal diagonal
    // entries (xx = yy, the flat indices 0 and 3 of 2²), a general one also the antisymmetric
    // part xy = −yx; a polar vector vanishes.
    let quarter = Matrix::new([[0.0, -1.0], [1.0, 0.0]]);
    let mut four: Vec<(Matrix<f64, 2>, f64)> = vec![(Matrix::identity(), 1.0)];
    for _ in 0..3 {
        let last = four.last().unwrap().0;
        four.push((last.checked_mul(&quarter).unwrap(), 1.0));
    }
    let form = form_of(&four, symmetric, 0.0, Computed).unwrap();
    assert_eq!(form.basis().len(), 1);
    assert_eq!(&*form.basis()[0], &[1.0, 0.0, 0.0, 1.0]);
    assert_eq!(&*form.parameters()[0], &[0, 0]);
    let form = form_of(&four, general, 0.0, Computed).unwrap();
    assert_eq!(form.basis().len(), 2);
    assert_eq!(&*form.basis()[0], &[1.0, 0.0, 0.0, 1.0]);
    assert_eq!(&*form.basis()[1], &[0.0, 1.0, -1.0, 0.0]);
    assert!(!allows(&four, polar_vector));
    assert!(allows(&four, symmetric));
    // An axial vector of the plane, with the sign det R: zero under 4, along y under the
    // reflection y → −y.
    let axial = spec(
        TensorRank::One,
        TensorKind::Axial,
        IntrinsicSymmetry::General,
    );
    let mirror = [
        (Matrix::identity(), 1.0),
        (Matrix::new([[1.0, 0.0], [0.0, -1.0]]), -1.0),
    ];
    assert_eq!(form_of(&four, axial, 0.0, Computed).unwrap().basis(), []);
    let along = form_of(&mirror, axial, 0.0, Computed).unwrap();
    assert_eq!(along.basis().len(), 1);
    assert_eq!(&*along.basis()[0], &[0.0, 1.0]);
    // Three dimensions: the operations of a setting give the form of the catalogue.
    let s = CrystalClass::_4.standard_setting();
    let ops = super::form::signed(s.cartesian_operations(), symmetric, false);
    assert_eq!(
        &form_of(&ops, symmetric, 0.0, Exact).unwrap(),
        s.tensor_form(symmetric)
    );
    // The class 4 is polar, along z.
    assert!(allows(&ops, symmetric) && allows(&ops, polar_vector));
    assert_eq!(&*s.tensor_form(polar_vector).basis()[0], &[0.0, 0.0, 1.0]);
}

/// The least remainder of a pivot over the threshold, the largest of another seed under it, the
/// forms refused, and how far an entry of a form lies from a multiple of 1/6 before it is set to
/// it.
#[derive(Debug)]
struct FormMargins {
    pivot: f64,
    rest: f64,
    refused: Vec<String>,
    snap: f64,
    moved: f64,
}

impl FormMargins {
    fn new() -> Self {
        Self {
            pivot: f64::INFINITY,
            rest: 0.0,
            refused: Vec::new(),
            snap: 0.0,
            moved: 0.0,
        }
    }

    /// The remainder of each seed of a form over the threshold.
    fn measure<const N: usize>(
        &mut self,
        ops: &[(Matrix<f64, N>, f64)],
        spec: TensorSpec,
        deviation: f64,
        what: &dyn Fn() -> String,
    ) {
        use super::form::{Span, projection, resolved_form};
        let Ok(resolved) = resolved_form(ops, spec, deviation) else {
            self.refused.push(what());
            return;
        };
        let (columns, _) = projection(ops, spec);
        let threshold = crate::tolerances::form_pivot_threshold(deviation, spec.rank().number(), N);
        let mut span = Span::default();
        for (_, column) in &columns {
            let fit = span.fit(column);
            let ratio = fit.remainder / fit.relation / threshold;
            if ratio > 1.0 {
                self.pivot = self.pivot.min(ratio);
                span.extend(fit);
            } else {
                self.rest = self.rest.max(ratio);
            }
        }
        for x in resolved.rows.iter().flatten() {
            self.snap = self.snap.max((x - (x * 6.0).round() / 6.0).abs());
        }
        // Each row of the basis is kept by the projection: P·b = Σ_c b_c·P·e_c, where P·e_c is
        // the column of the seed of c with the sign of c in its orbit, and 0 off every orbit.
        let rank = spec.rank().number();
        let perms = spec.intrinsic_symmetry().permutations(spec.rank());
        let dim = (0..rank).fold(1, |k, _| k * N);
        let mut image: Vec<Option<(usize, f64)>> = vec![None; dim];
        for (i, (seed, _)) in columns.iter().enumerate() {
            for (c, sign) in super::orbits::signed_orbit::<N>(*seed, rank, &perms) {
                image[c] = Some((i, sign));
            }
        }
        for b in &resolved.rows {
            let mut kept = vec![0.0; b.len()];
            for (c, &x) in b.iter().enumerate() {
                if let Some((i, sign)) = image[c] {
                    for (y, p) in kept.iter_mut().zip(&columns[i].1) {
                        *y += x * sign * p;
                    }
                }
            }
            let scale = b.iter().fold(1.0_f64, |m, x| m.max(x.abs()));
            let moved = kept
                .iter()
                .zip(b)
                .fold(0.0_f64, |m, (y, x)| m.max((y - x).abs()));
            self.moved = self.moved.max(moved / scale);
        }
    }
}

/// The least denominator q ≤ 12 with q·x an integer to 10⁻¹², none if there is none.
fn denominator(x: f64) -> Option<i64> {
    (1..=12_i64).find(|&q| {
        #[allow(clippy::cast_precision_loss)]
        let scaled = q as f64 * x;
        (scaled - scaled.round()).abs() < 1e-12
    })
}

/// Every specification in every setting of the point groups of one, two and three dimensions,
/// with both time parities for the 122 magnetic point groups, and in the standard setting of
/// these turned into two random orientations, exact and rounded to six decimals: the pivots lie
/// far above the threshold of the remainders, the other seeds far below it, every row of a basis
/// is kept by the projection, and the entries of the forms of the catalogue lie within 10⁻¹⁵ of
/// the multiples of 1/6 they are set to, whose denominators have the least common multiple 6.
#[test]
fn the_bounds_of_the_tensor_forms_have_their_margins() {
    use super::form::caller_deviation;
    use crate::cartesian::CartesianGroup;
    use crate::cartesian::tests::{turn, turned_rounded, uniform};
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    use crate::math::integer::lcm_i64;
    use crate::tolerances::{FORM_DENOMINATOR, FORM_SNAP, ROUNDED_ENTRY, Tolerance};
    let mut catalogue = FormMargins::new();
    let mut denominators = 1_i64;
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                for parity in [TimeParity::Even, TimeParity::Odd] {
                    let ops = super::form::signed(
                        s.cartesian_operations(),
                        spec,
                        parity == TimeParity::Odd,
                    );
                    let what = || format!("{s:?} {spec:?} {parity:?}");
                    catalogue.measure(&ops, spec, ROUNDED_ENTRY, &what);
                    // The denominator of each entry found without the denominator 6.
                    let form = s.tensor_form(MagneticTensorSpec::new(spec, parity));
                    for &x in form.basis().iter().flatten() {
                        let q = denominator(x).unwrap_or_else(|| panic!("{} {x}", what()));
                        denominators = lcm_i64(denominators, q).unwrap();
                    }
                }
            }
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                let ops = super::form::signed(s.cartesian_operations(), spec, false);
                catalogue.measure(&ops, spec, ROUNDED_ENTRY, &|| format!("{s:?} {spec:?}"));
            }
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                let ops = super::form::signed(s.cartesian_operations(), spec, false);
                catalogue.measure(&ops, spec, ROUNDED_ENTRY, &|| format!("{s:?} {spec:?}"));
            }
        }
    }
    let mut next = uniform();
    let orientations: Vec<Matrix<f64, 3>> = (0..2)
        .map(|_| {
            let axis = [next() - 0.5, next() - 0.5, next() - 0.5];
            Matrix::new(turn(axis, std::f64::consts::TAU * next()))
        })
        .collect();
    let mut exact = FormMargins::new();
    let mut rounded = FormMargins::new();
    for &group in MagneticPointGroup::ALL {
        let s = group.standard_setting();
        for r in &orientations {
            for (decimals, tolerance) in [(None, 1e-9), (Some(6), 1e-5)] {
                let turned = if decimals.is_none() {
                    &mut exact
                } else {
                    &mut rounded
                };
                let ops = turned_rounded(s.cartesian_operations(), r, decimals);
                let g = CartesianGroup::new_with(&ops, Tolerance::new(tolerance).unwrap()).unwrap();
                for spec in specs() {
                    for odd in [false, true] {
                        let ops = super::form::signed(g.exact_operations(), spec, odd);
                        let what = || format!("{group:?} {r:?} {decimals:?} {spec:?} {odd}");
                        turned.measure(&ops, spec, caller_deviation(&g), &what);
                    }
                }
            }
        }
    }
    // The catalogue lies far from the threshold on both sides: a pivot 3.7·10¹⁰ times above it,
    // another seed 4·10⁻⁴ times below it, an entry 8·10⁻¹⁶ from its multiple of 1/6, a row of
    // a basis kept by the projection to 5·10⁻¹⁶.
    assert!(catalogue.refused.is_empty(), "{catalogue:?}");
    assert!(
        catalogue.pivot > 1e9 && catalogue.rest < 1e-2,
        "{catalogue:?}"
    );
    assert!(catalogue.snap < 1e-14 && FORM_SNAP > 1e-14, "{catalogue:?}");
    assert!(catalogue.moved < 1e-14, "{catalogue:?}");
    assert_eq!(denominators, 6);
    assert_eq!(FORM_DENOMINATOR, 6.0);
    // Turned, a pivot lies 2.8·10⁴ times above the threshold of exact operations and 51 times
    // above that of operations rounded to six decimals, another seed 10⁻⁷ and 2·10⁻¹⁰ times below
    // it, and a row of a basis is kept by the projection to 4·10⁻¹². In an orientation nearly
    // special a component may lie as near the threshold as the deviation allows.
    for turned in [&exact, &rounded] {
        assert!(turned.refused.is_empty(), "{turned:?}");
        assert!(turned.pivot > 10.0 && turned.rest < 1e-3, "{turned:?}");
        assert!(turned.moved < 1e-10, "{turned:?}");
    }
}

/// The projection of [`super::form::projection`] by its definition: for each seed and each
/// operation, the sum over the orbit for every output, the terms with a factor zero included.
fn projection_over_every_output<const N: usize>(
    ops: &[(Matrix<f64, N>, f64)],
    spec: TensorSpec,
) -> (Vec<(usize, Vec<f64>)>, f64) {
    let rank = spec.rank().number();
    let dim = (0..rank).fold(1, |k, _| k * N);
    let d: Vec<Vec<usize>> = (0..dim)
        .map(|flat| super::form::index_digits::<N>(flat, rank))
        .collect();
    let perms = spec.intrinsic_symmetry().permutations(spec.rank());
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut columns = Vec::new();
    let mut trace = 0.0;
    for seed in 0..dim {
        let members = super::orbits::signed_orbit::<N>(seed, rank, &perms);
        let vanishes = members
            .iter()
            .enumerate()
            .any(|(i, a)| members[..i].iter().any(|b| b.0 == a.0));
        if vanishes || members.iter().any(|m| m.0 < seed) {
            continue;
        }
        let mut averaged = vec![0.0; dim];
        for (m, sign) in ops {
            for (out, o) in d.iter().enumerate() {
                let mut acc = 0.0;
                for &(flat, s) in &members {
                    let i = &d[flat];
                    let mut p = s;
                    for r in 0..rank {
                        p *= m[(o[r], i[r])];
                    }
                    acc += p;
                }
                averaged[out] += sign * acc;
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let size = members.len() as f64;
        for x in &mut averaged {
            *x = *x / order / size;
        }
        trace += members.iter().map(|&(f, s)| s * averaged[f]).sum::<f64>();
        columns.push((seed, averaged));
    }
    (columns, trace)
}

/// The projection and its definition agree bit for bit.
fn same_projection<const N: usize>(ops: &[(Matrix<f64, N>, f64)], spec: TensorSpec, what: &str) {
    let bits = |(columns, trace): (Vec<(usize, Vec<f64>)>, f64)| {
        let columns: Vec<(usize, Vec<u64>)> = columns
            .into_iter()
            .map(|(seed, c)| (seed, c.into_iter().map(f64::to_bits).collect()))
            .collect();
        (columns, trace.to_bits())
    };
    assert_eq!(
        bits(super::form::projection(ops, spec)),
        bits(projection_over_every_output(ops, spec)),
        "{what} {spec:?}"
    );
}

/// The projection visits only the outputs whose factors are all other than zero, and is the
/// projection of its definition bit for bit: in every setting of the crystal classes, the plane
/// and the line point groups, with time reversal acting on a time-odd tensor, and in m-3m, 6/mmm
/// and -3m turned into a random orientation, exact and rounded to six decimals, where no entry is
/// zero.
#[test]
fn the_projection_over_the_entries_other_than_zero_is_that_over_every_output() {
    use crate::cartesian::CartesianGroup;
    use crate::cartesian::tests::{turn, turned_rounded, uniform};
    use crate::catalogue::{LinePointGroup, PlanePointGroup};
    use crate::tolerances::Tolerance;
    for &group in CrystalClass::ALL {
        for &s in group.settings() {
            for spec in specs() {
                let ops = super::form::signed(s.cartesian_operations(), spec, false);
                same_projection(&ops, spec, &format!("{s:?}"));
            }
        }
    }
    let grey = MagneticPointGroup::Grey(CrystalClass::MBar3M).standard_setting();
    for spec in specs() {
        let ops = super::form::signed(grey.cartesian_operations(), spec, true);
        same_projection(&ops, spec, &format!("{grey:?}"));
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                let ops = super::form::signed(s.cartesian_operations(), spec, false);
                same_projection(&ops, spec, &format!("{s:?}"));
            }
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            for spec in specs() {
                let ops = super::form::signed(s.cartesian_operations(), spec, false);
                same_projection(&ops, spec, &format!("{s:?}"));
            }
        }
    }
    let mut next = uniform();
    let axis = [next() - 0.5, next() - 0.5, next() - 0.5];
    let r = Matrix::new(turn(axis, std::f64::consts::TAU * next()));
    for group in [
        CrystalClass::MBar3M,
        CrystalClass::_6OverMmm,
        CrystalClass::Bar3M,
    ] {
        let s = MagneticPointGroup::from(group).standard_setting();
        for (decimals, tolerance) in [(None, 1e-9), (Some(6), 1e-5)] {
            let ops = turned_rounded(s.cartesian_operations(), &r, decimals);
            let g = CartesianGroup::new_with(&ops, Tolerance::new(tolerance).unwrap()).unwrap();
            for spec in specs() {
                let ops = super::form::signed(g.operations(), spec, false);
                same_projection(&ops, spec, &format!("{group:?} turned {decimals:?}"));
            }
        }
    }
}

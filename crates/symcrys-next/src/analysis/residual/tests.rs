//! The residual operations of cells of every family, at both sides of the tolerance, at extreme
//! scales and in another basis of the same cell; the list as it is, with time reversal.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::op::Magnetic;

fn lattice(columns: [[f64; 3]; 3]) -> Lattice<3> {
    // The edge vectors as columns.
    Lattice::new(Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| columns[j][i])
    })))
    .unwrap()
}

fn diagonal(a: f64, b: f64, c: f64) -> Lattice<3> {
    lattice([[a, 0.0, 0.0], [0.0, b, 0.0], [0.0, 0.0, c]])
}

fn hexagonal(scale: f64) -> Lattice<3> {
    let s = 0.866_025_403_784_438_6;
    lattice([
        [scale, 0.0, 0.0],
        [-0.5 * scale, s * scale, 0.0],
        [0.0, 0.0, 1.6 * scale],
    ])
}

fn tolerance(t: f64) -> Tolerance<Metric> {
    Tolerance::new(t).unwrap()
}

fn kept(class: CrystalClass, l: &Lattice<3>, t: f64) -> Result<Vec<usize>> {
    residual_operations_of(class.default_setting().operations(), l, tolerance(t))
}

#[test]
fn a_number_is_an_integer_times_a_power_of_two() {
    for x in [
        1.0,
        -0.5,
        0.866_025_403_784_438_6,
        1e-300,
        f64::MIN_POSITIVE / 3.0,
        5e-324,
        f64::MAX,
        -1e200,
    ] {
        let (m, e) = binary(x);
        assert!(m.unsigned_abs() < 1 << 53, "{x}");
        // m·2^e, exactly (|m| < 2⁵³), in two steps that stay in range.
        let half = e / 2;
        #[allow(clippy::cast_precision_loss)]
        let value = (m as f64) * 2f64.powi(half) * 2f64.powi(e - half);
        assert_eq!(value, x, "{x}");
    }
    assert_eq!(binary(0.0), (0, 0));
}

#[test]
fn every_family_keeps_the_operations_of_its_lattice() {
    let all = |n: usize| (0..n).collect::<Vec<_>>();
    let cubic = CrystalClass::MBar3M;
    assert_eq!(kept(cubic, &diagonal(1.0, 1.0, 1.0), 1e-5), Ok(all(48)));
    // a = b ≠ c: the 16 operations of 4/mmm; a ≠ b ≠ c: the 8 of mmm.
    assert_eq!(
        kept(cubic, &diagonal(2.0, 2.0, 3.0), 1e-5).unwrap().len(),
        16
    );
    assert_eq!(
        kept(cubic, &diagonal(2.0, 2.5, 3.0), 1e-5).unwrap().len(),
        8
    );
    let hexagonal_class = CrystalClass::_6OverMmm;
    assert_eq!(kept(hexagonal_class, &hexagonal(1.0), 1e-5), Ok(all(24)));
    // Far below the rounding of √3/2 only what keeps the rounded cell exactly stays: 1, −1, 2 and
    // m along c, and the operations that keep the axes a and b each.
    let exact = kept(hexagonal_class, &hexagonal(1.0), 1e-300).unwrap();
    let ops = hexagonal_class.default_setting().operations();
    assert!(exact.len() < 24);
    for w in [
        [[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
        [[1, 0, 0], [0, 1, 0], [0, 0, -1]],
    ] {
        let i = ops
            .iter()
            .position(|o| o.linear_part().rows() == &w)
            .unwrap();
        assert!(exact.contains(&i));
    }
}

#[test]
fn the_tolerance_decides_on_both_sides_of_the_deviation() {
    // b = s·a: swapping a and b deviates by s² − 1 in RᵀR.
    let s = 1.001_f64;
    let cell = diagonal(1.0, s, 1.0);
    let ops = CrystalClass::MBar3M.default_setting().operations();
    let swap = ops
        .iter()
        .position(|o| o.linear_part().rows() == &[[0, 1, 0], [1, 0, 0], [0, 0, 1]])
        .unwrap();
    let deviation = s * s - 1.0;
    let below = kept(CrystalClass::MBar3M, &cell, 0.9 * deviation).unwrap();
    let above = kept(CrystalClass::MBar3M, &cell, 1.1 * deviation).unwrap();
    assert!(!below.contains(&swap));
    assert_eq!(below.len(), 16);
    assert!(above.contains(&swap));
    assert_eq!(above.len(), 48);
}

#[test]
fn a_tolerance_between_two_distortions_is_refused() {
    // a, b, c in the ratio 1 : 1 + 3·10⁻⁶ : 1 + 6·10⁻⁶: swapping neighbours deviates by about
    // 6·10⁻⁶, swapping a and c by about 1.2·10⁻⁵.
    let cell = diagonal(1.0, 1.000_003, 1.000_006);
    let error = kept(CrystalClass::MBar3M, &cell, 1e-5).unwrap_err();
    let Error::NotClosed {
        left,
        right,
        product,
    } = error
    else {
        panic!("{error:?}")
    };
    let ops = CrystalClass::MBar3M.default_setting().operations();
    assert_eq!(ops[left].compose(&ops[right]).unwrap(), ops[product]);
    assert!(error.to_string().contains("between two distortions"));
}

#[test]
fn the_scale_of_the_cell_does_not_matter() {
    let class = CrystalClass::_6OverMmm;
    let reference = kept(class, &hexagonal(1.0), 1e-5).unwrap();
    for scale in [1e-200, 1e200, 3.0, 2f64.powi(-1000), 2f64.powi(1000)] {
        assert_eq!(
            kept(class, &hexagonal(scale), 1e-5).unwrap(),
            reference,
            "{scale}"
        );
    }
    let strained = |scale: f64| diagonal(scale, 1.001 * scale, scale);
    let reference = kept(CrystalClass::MBar3M, &strained(1.0), 1e-3).unwrap();
    for scale in [1e-200, 1e200, 2f64.powi(-1000)] {
        assert_eq!(
            kept(CrystalClass::MBar3M, &strained(scale), 1e-3).unwrap(),
            reference
        );
    }
}

#[test]
fn the_basis_of_the_cell_does_not_matter() {
    // The cubic cell in the basis (a, a + b, c) and the operations carried into it, W′ = P⁻¹WP.
    let p = Matrix::new([[1, 1, 0], [0, 1, 0], [0, 0, 1]]);
    let q = p.unimodular_inverse().unwrap();
    for cell in [diagonal(1.0, 1.0, 1.0), diagonal(1.0, 1.0005, 1.0)] {
        let b = cell.basis();
        let changed = Lattice::new(Matrix::new(std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                (0..3)
                    .map(|k| b.rows()[i][k] * f64::from(i32::try_from(p.rows()[k][j]).unwrap()))
                    .sum::<f64>()
            })
        })))
        .unwrap();
        let ops = CrystalClass::MBar3M.default_setting().operations();
        let carried: Vec<PointOp<3>> = ops
            .iter()
            .map(|o| {
                let w = q
                    .checked_mul(o.linear_part())
                    .and_then(|m| m.checked_mul(&p))
                    .unwrap();
                PointOp::new(w, (), crate::op::NonMagnetic).unwrap()
            })
            .collect();
        assert_eq!(
            residual_operations_of(&carried, &changed, tolerance(1e-4)),
            residual_operations_of(ops, &cell, tolerance(1e-4))
        );
    }
}

#[test]
fn the_list_is_taken_as_it_is() {
    // Duplicates are kept or dropped together; time reversal makes an operation of its own and
    // enters the product.
    let ops = CrystalClass::MBar3M.default_setting().operations();
    let twice: Vec<PointOp<3>> = ops.iter().chain(ops).copied().collect();
    let cell = diagonal(2.0, 2.0, 3.0);
    let once = kept(CrystalClass::MBar3M, &cell, 1e-5).unwrap();
    let both = residual_operations_of(&twice, &cell, tolerance(1e-5)).unwrap();
    let expected: Vec<usize> = once
        .iter()
        .copied()
        .chain(once.iter().map(|i| i + 48))
        .collect();
    let mut sorted = expected.clone();
    sorted.sort_unstable();
    assert_eq!(both, sorted);
    for &g in MagneticPointGroup::ALL {
        let s = g.default_setting();
        let got = residual_operations_of(s.operations(), &diagonal(1.0, 1.0, 1.0), tolerance(1e-5));
        if s.key().crystal_class().crystal_system() == crate::catalogue::CrystalSystem::Cubic {
            assert_eq!(got.unwrap().len(), s.operations().len(), "{g:?}");
        }
    }
    let primed: Vec<PointOp<3, Magnetic>> = [false, true]
        .into_iter()
        .map(|t| {
            PointOp::new(
                Matrix::new([[1, 0, 0], [0, 1, 0], [0, 0, 1]]),
                (),
                Magnetic(t),
            )
            .unwrap()
        })
        .collect();
    assert_eq!(
        residual_operations_of(&primed, &diagonal(1.0, 2.0, 3.0), tolerance(1e-5)),
        Ok(vec![0, 1])
    );
}

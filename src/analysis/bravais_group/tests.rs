//! The operations in the Bravais group of cells of every family, at both sides of the tolerance,
//! at extreme scales and in another basis of the same cell; the list as it is, with time reversal.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, MagneticPointGroup};
use crate::lattices::CellParameters;
use crate::op::Magnetic;

fn lattice(columns: [[f64; 3]; 3]) -> LatticeBasis<3> {
    // The edge vectors as columns.
    LatticeBasis::new(Matrix::new(std::array::from_fn(|i| {
        std::array::from_fn(|j| columns[j][i])
    })))
    .unwrap()
}

fn diagonal(a: f64, b: f64, c: f64) -> LatticeBasis<3> {
    lattice([[a, 0.0, 0.0], [0.0, b, 0.0], [0.0, 0.0, c]])
}

fn hexagonal(scale: f64) -> LatticeBasis<3> {
    let s = 0.866_025_403_784_438_6;
    lattice([
        [scale, 0.0, 0.0],
        [-0.5 * scale, s * scale, 0.0],
        [0.0, 0.0, 1.6 * scale],
    ])
}

fn tolerance(t: f64) -> Tolerance<MetricTensors> {
    Tolerance::new(t).unwrap()
}

fn kept(class: CrystalClass, l: &LatticeBasis<3>, t: f64) -> Result<Vec<usize>> {
    l.operations_in_bravais_group_with(class.standard_setting().operations(), tolerance(t))
}

#[test]
fn cubic_tetragonal_orthorhombic_and_hexagonal_cells_keep_their_operations() {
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
    // m along c, and the four that take a to ±a and b to ±(a + b), as a·b = −1/2 exactly gives
    // |a + b| = |b| (an exact computation in fractions gives these eight).
    let exact = kept(hexagonal_class, &hexagonal(1.0), 1e-300).unwrap();
    assert_eq!(exact, vec![0, 3, 7, 10, 12, 15, 19, 22]);
    let ops = hexagonal_class.standard_setting().operations();
    for i in exact {
        let w = ops[i].linear_part().rows();
        assert_eq!(w[2], [0, 0, w[2][2]]);
        assert!(w[0][0].abs() == 1 && w[1][0] == 0, "{w:?}");
    }
}

#[test]
fn the_tolerance_decides_on_both_sides_of_the_deviation() {
    // b = s·a: swapping a and b deviates by s² − 1 in RᵀR.
    let s = 1.001_f64;
    let cell = diagonal(1.0, s, 1.0);
    let ops = CrystalClass::MBar3M.standard_setting().operations();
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
fn the_tolerance_decides_exactly_at_the_deviation() {
    // b = 1 + 2⁻²⁰: swapping a and b deviates by exactly 2⁻¹⁹ + 2⁻⁴⁰, which is kept below the
    // tolerance only, never at it.
    let s = 1.0 + 2f64.powi(-20);
    let deviation = 2f64.powi(-19) + 2f64.powi(-40);
    assert_eq!(s * s - 1.0, deviation);
    let cell = diagonal(1.0, s, 1.0);
    let count = |t: f64| kept(CrystalClass::MBar3M, &cell, t).unwrap().len();
    assert_eq!(count(deviation.next_down()), 16);
    assert_eq!(count(deviation), 16);
    assert_eq!(count(deviation.next_up()), 48);
}

#[test]
fn the_ends_of_the_tolerance_and_of_the_numbers_are_decided() {
    let cubic = CrystalClass::MBar3M;
    let count = |l: &LatticeBasis<3>, t: f64| kept(cubic, l, t).unwrap().len();
    // The least and the greatest tolerance.
    assert_eq!(count(&diagonal(1.0, 1.0, 1.0), 5e-324), 48);
    assert_eq!(count(&diagonal(2.0, 2.0, 3.0), 0.999_999_999_999_999_9), 16);
    // Subnormal edges, and edges at both ends of the range in one cell.
    assert_eq!(count(&diagonal(1e-310, 1e-310, 1e-310), 1e-5), 48);
    assert_eq!(count(&diagonal(1e308, 1e308, 1e-300), 1e-5), 16);
    let skew = lattice([[1e308, 0.0, 0.0], [5e-324, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    assert!(kept(cubic, &skew, 1e-5).is_ok());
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
        deviation,
        ..
    } = error
    else {
        panic!("{error:?}")
    };
    let ops = CrystalClass::MBar3M.standard_setting().operations();
    assert_eq!(ops[left].compose(&ops[right]).unwrap(), ops[product]);
    assert!(
        error.to_string().contains(
            "which distorts the cell by 1.20e-5, beyond the tolerance, while they do not"
        )
    );
    // The product z,x,y carries c onto a: 1 − (a/c)².
    assert_eq!(ops[product].to_string(), "z,x,y");
    let expected = 1.0 - 1.000_006_f64.powi(-2);
    assert!((deviation - expected).abs() < 1e-15, "{deviation}");
    // Just above it an operation that carries a onto c is missing, (c/a)² − 1, and above that none.
    let above = |t: f64| kept(CrystalClass::MBar3M, &cell, t * (1.0 + 1e-9));
    let Err(Error::NotClosed { deviation, .. }) = above(deviation) else {
        panic!("an operation from a to c is missing")
    };
    let expected = 1.000_006_f64.powi(2) - 1.0;
    assert!((deviation - expected).abs() < 1e-15, "{deviation}");
    assert_eq!(above(deviation).unwrap().len(), 48);
}

#[test]
fn the_deviations_of_the_errors_lead_to_a_group_that_holds_the_operations() {
    // Cells near the cubic one, from a tolerance between their distortions: each error gives a
    // larger deviation than the tolerance, and the last answer is a group with the operations that
    // the first tolerance keeps.
    let class = CrystalClass::MBar3M;
    let ops = class.standard_setting().operations();
    let mut refused = 0;
    for (b, c, beta) in [
        (1.000_003, 1.000_006, 90.0),
        (1.000_01, 0.999_98, 90.000_4),
        (1.0, 1.0, 90.000_04),
        (0.999_995, 1.000_004, 89.999_7),
    ] {
        let p = CellParameters {
            a: 1.0,
            b,
            c,
            alpha: 90.0,
            beta,
            gamma: 90.0,
        };
        let cell = p.lattice_basis().unwrap();
        for start in [1e-6, 3e-6, 1e-5, 2e-5] {
            let first: Vec<usize> = (0..ops.len())
                .filter(|&i| kept_alone(&cell, &ops[i], start))
                .collect();
            let mut t = start;
            let group = loop {
                match kept(class, &cell, t) {
                    Ok(group) => break group,
                    Err(Error::NotClosed { deviation, .. }) => {
                        assert!(deviation >= t, "{deviation} at {t}");
                        refused += 1;
                        t = deviation * (1.0 + 1e-12);
                    }
                    Err(error) => panic!("{error:?}"),
                }
            };
            assert!(
                first.iter().all(|i| group.contains(i)),
                "{p:?} from {start}"
            );
            // No tolerance from the first up to the last gives a group.
            for k in 0..200 {
                let between = start + (t - start) * f64::from(k) / 200.0;
                assert!(
                    t <= start || kept(class, &cell, between).is_err(),
                    "{p:?}: {between} below {t}"
                );
            }
        }
    }
    assert!(refused > 2, "{refused} refusals");
}

#[test]
fn a_product_that_no_tolerance_keeps_is_said_to_be_one() {
    // Edges 1, 1.3 and 1.6: the threefold rotation z,x,y deviates by 1 − 1/1.6² = 0.61 and more, its
    // square by 1.6² − 1 = 1.56, above every tolerance.
    let cell = diagonal(1.0, 1.3, 1.6);
    let error = kept(CrystalClass::MBar3M, &cell, 0.7).unwrap_err();
    let Error::NotClosed { deviation, .. } = error else {
        panic!("{error:?}")
    };
    assert!((deviation - 1.56).abs() < 1e-12, "{deviation}");
    let text = error.to_string();
    assert!(
        text.contains("beyond the tolerance, while they do not"),
        "{text}"
    );
    assert!(
        text.ends_with("; no tolerance, being below 1, keeps operation 8"),
        "{text}"
    );
}

/// Whether the cell keeps an operation, asked alone.
fn kept_alone(cell: &LatticeBasis<3>, op: &PointOp<3>, t: f64) -> bool {
    let list = [*op];
    !cell
        .operations_in_bravais_group_with(&list, tolerance(t))
        .is_ok_and(|kept| kept.is_empty())
}

#[test]
fn a_product_is_found_by_its_linear_part_whatever_its_time_reversal() {
    // The operations of m-3m, the product of the refused pair alone carrying time reversal: the
    // list still holds the linear part of the product, which the cell does not keep.
    let cell = diagonal(1.0, 1.000_003, 1.000_006);
    let ops = CrystalClass::MBar3M.standard_setting().operations();
    let Err(Error::NotClosed { product, .. }) = kept(CrystalClass::MBar3M, &cell, 1e-5) else {
        panic!("the cell lies between two distortions")
    };
    let magnetic: Vec<PointOp<3, Magnetic>> = ops
        .iter()
        .enumerate()
        .map(|(i, op)| PointOp::new(*op.linear_part(), (), Magnetic(i == product)).unwrap())
        .collect();
    let error = cell
        .operations_in_bravais_group_with(&magnetic, tolerance(1e-5))
        .unwrap_err();
    assert!(
        matches!(error, Error::NotClosed { product: p, .. } if p == product),
        "{error:?}"
    );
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
        let changed = LatticeBasis::new(Matrix::new(std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                (0..3)
                    .map(|k| b.rows()[i][k] * f64::from(i32::try_from(p.rows()[k][j]).unwrap()))
                    .sum::<f64>()
            })
        })))
        .unwrap();
        let ops = CrystalClass::MBar3M.standard_setting().operations();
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
            changed.operations_in_bravais_group_with(&carried, tolerance(1e-4)),
            cell.operations_in_bravais_group_with(ops, tolerance(1e-4))
        );
    }
}

#[test]
fn the_list_is_taken_as_it_is() {
    // Duplicates are kept or dropped together; time reversal makes an operation of its own and
    // enters the product.
    let ops = CrystalClass::MBar3M.standard_setting().operations();
    let twice: Vec<PointOp<3>> = ops.iter().chain(ops).copied().collect();
    let cell = diagonal(2.0, 2.0, 3.0);
    let once = kept(CrystalClass::MBar3M, &cell, 1e-5).unwrap();
    let both = cell
        .operations_in_bravais_group_with(&twice, tolerance(1e-5))
        .unwrap();
    let expected: Vec<usize> = once
        .iter()
        .copied()
        .chain(once.iter().map(|i| i + 48))
        .collect();
    let mut sorted = expected.clone();
    sorted.sort_unstable();
    assert_eq!(both, sorted);
    // In a cubic cell every group whose matrices are signed permutations keeps all its
    // operations, with and without time reversal.
    let mut n = 0;
    for &g in MagneticPointGroup::ALL {
        let ops = g.standard_setting().operations();
        let signed_permutation = ops.iter().all(|o| {
            o.linear_part().rows().iter().all(|r| {
                r.iter().filter(|x| **x != 0).count() == 1 && r.iter().all(|x| x.abs() <= 1)
            })
        });
        if signed_permutation {
            let all: Vec<usize> = (0..ops.len()).collect();
            assert_eq!(
                diagonal(1.0, 1.0, 1.0).operations_in_bravais_group_with(ops, tolerance(1e-5)),
                Ok(all),
                "{g:?}"
            );
            n += 1;
        }
    }
    assert!(n > 60, "{n}");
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
        diagonal(1.0, 2.0, 3.0).operations_in_bravais_group_with(&primed, tolerance(1e-5)),
        Ok(vec![0, 1])
    );
}

#[test]
fn a_line_of_one_dimension_keeps_the_reflection_of_its_lattice() {
    use crate::op::NonMagnetic;
    let ops = [
        PointOp::new(Matrix::new([[1]]), (), NonMagnetic).unwrap(),
        PointOp::new(Matrix::new([[-1]]), (), NonMagnetic).unwrap(),
    ];
    let lattice = LatticeBasis::new(Matrix::new([[2.0]])).unwrap();
    assert_eq!(lattice.operations_in_bravais_group(&ops), Ok(vec![0, 1]));
}

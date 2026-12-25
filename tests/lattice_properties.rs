//! Lattices agree with the textbook computation in plain floating point, keep exact what scaling by
//! a power of two keeps, give back their parameters, and give finite results or errors for cells
//! of edges near either end of the range.

#![allow(clippy::float_cmp)] // exact comparisons are the point of these tests

mod common;

use proptest::prelude::*;
use symcrys::lattices::{CellParameters, LatticeBasis};
use symcrys::{Error, Hkl, Matrix, Uvw, Vector};

/// Angles come from the platform's `atan2` (GUIDE.md §4): two computations of one angle agree
/// within this many degrees.
const LIBRARY_DEGREES: f64 = 1e-10;

/// A cell from its parameters goes through `sin` and `cos` of the platform: its basis agrees with
/// another computation within this, relative to the largest edge (for the z component of the third
/// edge, divided by [`flatness`] and sin γ).
const LIBRARY_RELATIVE: f64 = 1e-14;

/// The ratio V/(abc) = √D of a cell, D = 1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ. The z
/// component of the third edge of the basis is c·√D/sin γ: an error δ of D, from the last bits of
/// `cos`, changes it by about c·δ/(2√D·sin γ), so that two computations of a nearly flat cell agree
/// in that entry only within a bound divided by √D·sin γ.
fn flatness(p: &CellParameters) -> f64 {
    let [ca, cb, cg] = [p.alpha, p.beta, p.gamma].map(|x| x.to_radians().cos());
    (1.0 - ca * ca - cb * cb - cg * cg + 2.0 * ca * cb * cg).sqrt()
}

/// The textbook computation in plain floating point, the reference of these tests: the basis with a
/// along x and b in the xy plane, edges as columns; its metric `AᵀA`; its reciprocal basis A⁻ᵀ from
/// cross products over the volume; and angles as `atan2` of the cross and the dot product of
/// Cartesian vectors.
mod plain {
    use symcrys::lattices::CellParameters;

    pub fn basis(p: &CellParameters) -> [[f64; 3]; 3] {
        let [ca, cb, cg] = [p.alpha, p.beta, p.gamma].map(|x| x.to_radians().cos());
        let sg = p.gamma.to_radians().sin();
        let d = 1.0 - ca * ca - cb * cb - cg * cg + 2.0 * ca * cb * cg;
        [
            [p.a, p.b * cg, p.c * cb],
            [0.0, p.b * sg, p.c * (ca - cb * cg) / sg],
            [0.0, 0.0, p.c * d.sqrt() / sg],
        ]
    }

    fn column(m: &[[f64; 3]; 3], j: usize) -> [f64; 3] {
        [m[0][j], m[1][j], m[2][j]]
    }

    fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    pub fn metric(a: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let mut g = [[0.0; 3]; 3];
        for (i, row) in g.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = dot(column(a, i), column(a, j));
            }
        }
        g
    }

    /// A⁻ᵀ: its columns are b × c, c × a, a × b over the volume.
    pub fn reciprocal(a: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let [x, y, z] = [0, 1, 2].map(|j| column(a, j));
        let volume = dot(x, cross(y, z));
        let columns = [cross(y, z), cross(z, x), cross(x, y)];
        let mut r = [[0.0; 3]; 3];
        for (j, c) in columns.iter().enumerate() {
            for i in 0..3 {
                r[i][j] = c[i] / volume;
            }
        }
        r
    }

    pub fn apply(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|i| dot(m[i], v))
    }

    fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
        dot(cross(a, b), cross(a, b))
            .sqrt()
            .atan2(dot(a, b))
            .to_degrees()
    }

    pub fn angle_between_directions(a: &[[f64; 3]; 3], u: [f64; 3], v: [f64; 3]) -> f64 {
        angle(apply(a, u), apply(a, v))
    }

    pub fn angle_between_faces(a: &[[f64; 3]; 3], h: [f64; 3], k: [f64; 3]) -> f64 {
        let r = reciprocal(a);
        angle(apply(&r, h), apply(&r, k))
    }

    pub fn face_normal(a: &[[f64; 3]; 3], h: [f64; 3]) -> [f64; 3] {
        let n = apply(&reciprocal(a), h);
        let length = dot(n, n).sqrt();
        n.map(|x| x / length)
    }
}

fn pow2(k: i32) -> f64 {
    f64::from_bits(u64::try_from(k + 1023).unwrap() << 52)
}

/// Cells of every shape: edge lengths from 2⁻¹⁰ to 2¹⁰, angles from 20° to 160° that give a cell.
fn parameters() -> impl Strategy<Value = CellParameters> {
    (
        prop::array::uniform3(0.001..1000.0_f64),
        prop::array::uniform3(20.0..160.0_f64),
    )
        .prop_map(|([a, b, c], [alpha, beta, gamma])| CellParameters {
            a,
            b,
            c,
            alpha,
            beta,
            gamma,
        })
        .prop_filter("a cell", |p| {
            common::volume_ratio(p.alpha, p.beta, p.gamma) > 0.05
        })
}

fn index() -> impl Strategy<Value = [f64; 3]> {
    prop::array::uniform3(-4_i32..=4)
        .prop_filter("not zero", |v| v.iter().any(|&x| x != 0))
        .prop_map(|v| v.map(f64::from))
}

fn relative(a: f64, b: f64) -> f64 {
    if a == b {
        0.0
    } else {
        (a - b).abs() / a.abs().max(b.abs())
    }
}

/// Two bases of the cell `p` agree: every entry within `LIBRARY_RELATIVE` times the largest edge,
/// the z component of the third edge within that bound divided by √D·sin γ.
fn close_basis(p: &CellParameters, a: &Matrix<f64, 3>, b: &[[f64; 3]; 3]) -> bool {
    let size = p.a.max(p.b).max(p.c);
    let condition = flatness(p) * p.gamma.to_radians().sin();
    (0..3).all(|i| {
        (0..3).all(|j| {
            let bound = if (i, j) == (2, 2) {
                LIBRARY_RELATIVE / condition
            } else {
                LIBRARY_RELATIVE
            };
            (a[(i, j)] - b[i][j]).abs() <= bound * size
        })
    })
}

fn close_matrix(a: &Matrix<f64, 3>, b: &[[f64; 3]; 3], scale: f64, bound: f64) -> bool {
    a.rows()
        .iter()
        .flatten()
        .zip(b.iter().flatten())
        .all(|(&x, &y)| (x - y).abs() <= bound * scale)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn lattices_agree_with_the_textbook_computation(p in parameters(), u in index(), v in index()) {
        let lattice = p.lattice_basis().unwrap();
        let plain_basis = plain::basis(&p);
        prop_assert!(close_basis(&p, lattice.basis(), &plain_basis), "{:?} against {plain_basis:?}", lattice.basis());
        let basis = *lattice.basis().rows();
        // Each entry of the metric within a few roundings of |a_i| |a_j|, the size of its products.
        let g = lattice.metric().unwrap();
        let plain_g = plain::metric(&basis);
        let edges = [p.a, p.b, p.c];
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            let bound = 4.0 * f64::EPSILON * edges[i] * edges[j];
            prop_assert!((g[(i, j)] - plain_g[i][j]).abs() <= bound, "{g:?} against {plain_g:?}");
        }
        let r = lattice.reciprocal().unwrap();
        let plain_r = plain::reciprocal(&basis);
        let r_size = plain_r.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
        prop_assert!(close_matrix(&r, &plain_r, r_size, 1e-12), "{r:?} against {plain_r:?}");
        let angle = lattice.angle_between_directions(Vector::new(u), Vector::new(v)).unwrap();
        prop_assert!((angle - plain::angle_between_directions(&basis, u, v)).abs() <= LIBRARY_DEGREES);
        let angle = lattice.angle_between_faces(Vector::new(u), Vector::new(v)).unwrap();
        prop_assert!((angle - plain::angle_between_faces(&basis, u, v)).abs() <= LIBRARY_DEGREES);
        let n = lattice.face_normal(Vector::new(u)).unwrap();
        let plain_n = plain::face_normal(&basis, u);
        prop_assert!(n.components().iter().zip(plain_n).all(|(x, y)| (x - y).abs() <= 1e-12), "{n:?} against {plain_n:?}");
        // Indices give what the floating-point vector of their integers gives.
        #[allow(clippy::cast_possible_truncation)]
        let indices = u.map(|x| x as i64);
        prop_assert_eq!(lattice.direction(Uvw(indices)), lattice.direction(Vector::new(u)));
        prop_assert_eq!(lattice.face_normal(Hkl(indices)), Ok(n));
    }

    #[test]
    fn the_coefficients_of_a_vector_give_the_vector_again(p in parameters(), v in index()) {
        let lattice = p.lattice_basis().unwrap();
        let reciprocal = lattice.reciprocal().unwrap();
        let frobenius = |m: &Matrix<f64, 3>| m.rows().iter().flatten().map(|x| x * x).sum::<f64>().sqrt();
        let length = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let bound = 32.0 * f64::EPSILON * frobenius(lattice.basis()) * frobenius(&reciprocal) * length;
        let v = Vector::new(v);
        // A·(uvw) = v and A⁻ᵀ·(hkl) = v.
        let uvw = lattice.direct_coefficients(v).unwrap();
        let hkl = lattice.reciprocal_coefficients(v).unwrap();
        for (m, coefficients) in [(lattice.basis(), uvw), (&reciprocal, hkl)] {
            let back = plain::apply(m.rows(), *coefficients.components());
            prop_assert!((0..3).all(|i| (back[i] - v[i]).abs() <= bound), "{back:?} against {v:?}");
        }
        // The scalar product of a direct and a reciprocal vector is uh + vk + wl.
        let squared: f64 = (0..3).map(|i| uvw[i] * hkl[i]).sum();
        prop_assert!((squared - length * length).abs() <= 3.0 * bound * length, "{squared}");
    }

    #[test]
    fn a_cell_gives_back_its_parameters(p in parameters()) {
        let back = p.lattice_basis().unwrap().parameters();
        for (x, y) in [(back.a, p.a), (back.b, p.b), (back.c, p.c)] {
            prop_assert!(relative(x, y) <= 8.0 * f64::EPSILON, "{x} against {y}");
        }
        for (x, y) in [(back.alpha, p.alpha), (back.beta, p.beta), (back.gamma, p.gamma)] {
            prop_assert!((x - y).abs() <= LIBRARY_DEGREES, "{x} against {y}");
        }
    }

    #[test]
    fn the_reciprocal_basis_is_dual_to_the_basis(p in parameters()) {
        let lattice = p.lattice_basis().unwrap();
        let reciprocal = lattice.reciprocal().unwrap();
        let product = lattice.basis().transpose().checked_mul(&reciprocal).unwrap();
        // The rounding of an inverse grows with the condition number ‖A‖·‖A⁻¹‖ of the basis.
        let frobenius = |m: &Matrix<f64, 3>| m.rows().iter().flatten().map(|x| x * x).sum::<f64>().sqrt();
        let condition = frobenius(lattice.basis()) * frobenius(&reciprocal);
        let bound = 16.0 * f64::EPSILON * condition;
        prop_assert!(product.max_deviation(&Matrix::identity()) <= bound, "{product:?}, bound {bound:e}");
    }

    #[test]
    fn scaling_a_basis_by_a_power_of_two_scales_its_results_exactly(
        p in parameters(),
        u in index(),
        v in index(),
        k in -900_i32..=900,
    ) {
        let lattice = p.lattice_basis().unwrap();
        let s = pow2(k / 2) * pow2(k - k / 2);
        let Ok(scaled) = LatticeBasis::new(lattice.basis().map(|x| x * s)) else {
            return Ok(());
        };
        let (q, qs) = (lattice.parameters(), scaled.parameters());
        prop_assert_eq!((qs.alpha, qs.beta, qs.gamma), (q.alpha, q.beta, q.gamma));
        prop_assert_eq!(qs.a, q.a * s);
        let (u, v) = (Vector::new(u), Vector::new(v));
        prop_assert_eq!(lattice.angle_between_directions(u, v), scaled.angle_between_directions(u, v));
        prop_assert_eq!(lattice.angle_between_faces(u, v), scaled.angle_between_faces(u, v));
        prop_assert_eq!(lattice.face_normal(u), scaled.face_normal(u));
        if let (Ok(g), Ok(gs)) = (lattice.metric(), scaled.metric()) {
            let expected = g.map(|x| x * s * s);
            if expected.rows().iter().flatten().all(|x| *x == 0.0 || x.is_normal()) {
                prop_assert_eq!(gs, expected);
            }
        }
    }
}

#[test]
fn a_nearly_flat_cell_agrees_with_the_textbook_computation_within_its_condition() {
    // (#40) α + β + γ ≈ 359.86°: V/(abc) = √D ≈ 0.056. Two computations of D differ by about
    // 10⁻¹⁵, and the z component of the third edge by c·δ/(2√D·sin γ) ≈ 10⁻¹⁷.
    let p = CellParameters {
        a: 0.001,
        b: 0.001,
        c: 0.001,
        alpha: 123.258_608_629_481_84,
        beta: 114.091_818_174_837_67,
        gamma: 122.509_047_596_352_63,
    };
    let lattice = p.lattice_basis().unwrap();
    let plain_basis = plain::basis(&p);
    let ratio = flatness(&p);
    assert!((0.05..0.06).contains(&ratio), "{ratio}");
    assert!(
        close_basis(&p, lattice.basis(), &plain_basis),
        "{:?} against {plain_basis:?}",
        lattice.basis()
    );
}

#[test]
fn cells_of_extreme_edges_are_regular_and_refuse_only_what_does_not_fit() {
    let l = LatticeBasis::new([[1e200, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1e-200]]).unwrap();
    assert!(matches!(l.metric(), Err(Error::OutOfRange { .. })));
    let p = l.parameters();
    assert_eq!((p.a, p.b, p.c), (1e200, 1.0, 1e-200));
    assert_eq!((p.alpha, p.beta, p.gamma), (90.0, 90.0, 90.0));
    let r = l.reciprocal().unwrap();
    assert_eq!(
        r,
        Matrix::new([[1e-200, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1e200]])
    );
    assert_eq!(
        l.angle_between_directions(Uvw([1, 0, 0]), Uvw([0, 0, 1])),
        Ok(90.0)
    );
    let big = CellParameters {
        a: 1e300,
        b: 1e300,
        c: 1e300,
        alpha: 90.0,
        beta: 90.0,
        gamma: 120.0,
    };
    let lattice = big.lattice_basis().unwrap();
    assert!((lattice.parameters().gamma - 120.0).abs() < 1e-12);
    let flat = CellParameters {
        a: 1.0,
        b: 1.0,
        c: 1.0,
        alpha: 90.0,
        beta: 90.0,
        gamma: 179.999_999_9,
    };
    assert!(matches!(
        flat.lattice_basis(),
        Err(Error::InvalidInput { .. })
    ));
    let negative = CellParameters {
        a: -1.0,
        b: 1.0,
        c: 1.0,
        alpha: 90.0,
        beta: 90.0,
        gamma: 90.0,
    };
    assert!(matches!(
        negative.lattice_basis(),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        LatticeBasis::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]]),
        Err(Error::Singular { .. })
    ));
}

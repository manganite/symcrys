//! Laws of the Wyckoff distances of the plane groups, on generated cells and points: the
//! Euclidean distance to each position is the least distance to its points or lines among their
//! lattice translates, found here by brute force in floating point; the nearest point lies on the
//! position at that distance; and for the oblique groups another basis of the same lattice gives
//! the same distances, as a set. Exactly: of two points of a position equally near the least is
//! named, and a basis too oblique to be reduced in doubles has the distances derived by hand.

use proptest::prelude::*;
use symcrys::lattices::LatticeBasis;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlaneCrystalSystem;
use symcrys::{CatalogueKey, Matrix, Rational, Vector, WyckoffDistanceOptions};

/// A cell of the crystal system: edges and angle as its restrictions allow.
fn basis(system: PlaneCrystalSystem, a: f64, b: f64, gamma: f64) -> [[f64; 2]; 2] {
    // The exact cosines of the fixed angles: 0 for 90°, −1/2 for 120°.
    match system {
        PlaneCrystalSystem::Oblique => {
            let (s, c) = gamma.to_radians().sin_cos();
            [[a, b * c], [0.0, b * s]]
        }
        PlaneCrystalSystem::Rectangular => [[a, 0.0], [0.0, b]],
        PlaneCrystalSystem::Square => [[a, 0.0], [0.0, a]],
        PlaneCrystalSystem::Hexagonal => [[a, -a / 2.0], [0.0, a * 3f64.sqrt() / 2.0]],
    }
}

fn cartesian(m: &[[f64; 2]; 2], x: [f64; 2]) -> [f64; 2] {
    [
        m[0][0] * x[0] + m[0][1] * x[1],
        m[1][0] * x[0] + m[1][1] * x[1],
    ]
}

fn length(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
}

/// The least Euclidean distance of q to the points or lines of a position, over the translates
/// by |tᵢ| ≤ `reach` and the centrings.
fn brute_force(group: PlaneGroup, m: &[[f64; 2]; 2], q: [f64; 2], index: usize, reach: i32) -> f64 {
    let position = &group.standard_setting().wyckoff_positions()[index];
    let mut shifts = vec![[0.0, 0.0]];
    shifts.extend(
        group
            .centring_translations()
            .iter()
            .map(|t| [t[0].to_f64(), t[1].to_f64()]),
    );
    let mut best = f64::INFINITY;
    for c in position.coordinates() {
        let w = c.linear.rows();
        let k = [c.constant[0].to_f64(), c.constant[1].to_f64()];
        let det = w[0][0] * w[1][1] - w[0][1] * w[1][0];
        if det != 0 {
            return 0.0;
        }
        let direction = (0..2).find(|&j| w[0][j] != 0 || w[1][j] != 0).map(|j| {
            #[allow(clippy::cast_precision_loss)]
            [w[0][j] as f64, w[1][j] as f64]
        });
        for s in &shifts {
            for i in -reach..=reach {
                for j in -reach..=reach {
                    let x = [k[0] + s[0] + f64::from(i), k[1] + s[1] + f64::from(j)];
                    let r = cartesian(m, [q[0] - x[0], q[1] - x[1]]);
                    let d = match direction {
                        None => length(r),
                        Some(v) => {
                            let v = cartesian(m, v);
                            (r[0] * v[1] - r[1] * v[0]).abs() / length(v)
                        }
                    };
                    best = best.min(d);
                }
            }
        }
    }
    best
}

fn least_over_the_translates(
    group: PlaneGroup,
    a: f64,
    b: f64,
    gamma: f64,
    q: [f64; 2],
) -> Result<(), TestCaseError> {
    let m = basis(group.crystal_system(), a, b, gamma);
    let lattice = LatticeBasis::new(Matrix::new(m)).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(lattice);
    let found = group
        .standard_setting()
        .wyckoff_distances_with(Vector::new(q), options)
        .unwrap();
    for (index, d) in found.iter().enumerate() {
        let expected = brute_force(group, &m, q, index, 4);
        prop_assert!(
            (d.distance - expected).abs() <= 1e-12 * a.max(b),
            "{:?} {} {} {}",
            group,
            d.position.letter(),
            d.distance,
            expected
        );
        // The nearest point is that far from q, modulo the lattice.
        let mut least = f64::INFINITY;
        for i in -2..=2 {
            for j in -2..=2 {
                let r = [
                    q[0] - d.point[0] - f64::from(i),
                    q[1] - d.point[1] - f64::from(j),
                ];
                least = least.min(length(cartesian(&m, r)));
            }
        }
        prop_assert!(
            (least - d.distance).abs() <= 1e-12 * a.max(b),
            "{:?} {} {}",
            group,
            least,
            d.distance
        );
    }
    Ok(())
}

fn same_for_another_basis(
    group: PlaneGroup,
    a: f64,
    b: f64,
    gamma: f64,
    q: [f64; 2],
    u: [[i32; 2]; 2],
) -> Result<(), TestCaseError> {
    let m = basis(PlaneCrystalSystem::Oblique, a, b, gamma);
    // B′ = B·U, and the coordinates q′ = U⁻¹·q of the same point.
    let mu: [[f64; 2]; 2] = std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..2).map(|k| m[i][k] * f64::from(u[k][j])).sum())
    });
    let det = f64::from(u[0][0] * u[1][1] - u[0][1] * u[1][0]);
    let inverse = [
        [f64::from(u[1][1]) / det, -f64::from(u[0][1]) / det],
        [-f64::from(u[1][0]) / det, f64::from(u[0][0]) / det],
    ];
    let q2 = [
        inverse[0][0] * q[0] + inverse[0][1] * q[1],
        inverse[1][0] * q[0] + inverse[1][1] * q[1],
    ];
    let setting = group.standard_setting();
    let one = setting
        .wyckoff_distances_with(
            Vector::new(q),
            WyckoffDistanceOptions::default()
                .lattice_basis(LatticeBasis::new(Matrix::new(m)).unwrap()),
        )
        .unwrap();
    let two = setting
        .wyckoff_distances_with(
            Vector::new(q2),
            WyckoffDistanceOptions::default()
                .lattice_basis(LatticeBasis::new(Matrix::new(mu)).unwrap()),
        )
        .unwrap();
    // The twofold points of p2 are other positions in another basis: the distances agree as
    // a set, the origin's and the general position's one by one.
    let sorted = |v: &[symcrys::WyckoffDistance<2, Vector<f64, 2>, f64>]| {
        let mut d: Vec<f64> = v.iter().map(|x| x.distance).collect();
        d.sort_by(f64::total_cmp);
        d
    };
    for (x, y) in sorted(&one).iter().zip(sorted(&two)) {
        prop_assert!((x - y).abs() <= 1e-12 * a.max(b), "{} {}", x, y);
    }
    prop_assert!((one[0].distance - two[0].distance).abs() <= 1e-12 * a.max(b));
    let last = one.len() - 1;
    prop_assert!((one[last].distance - two[last].distance).abs() <= 1e-12 * a.max(b));
    Ok(())
}

fn oblique_least(
    group: PlaneGroup,
    a: f64,
    ratio: f64,
    gamma: f64,
    q: [f64; 2],
) -> Result<(), TestCaseError> {
    let (s, c) = gamma.to_radians().sin_cos();
    let b = a * ratio;
    let m = [[a, b * c], [0.0, b * s]];
    let lattice = LatticeBasis::new(Matrix::new(m)).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(lattice);
    let found = group
        .standard_setting()
        .wyckoff_distances_with(Vector::new(q), options)
        .unwrap();
    for (index, d) in found.iter().enumerate() {
        let expected = brute_force(group, &m, q, index, 60);
        prop_assert!(
            (d.distance - expected).abs() <= 1e-9 * a.max(b),
            "{:?} {} {} {}",
            group,
            d.position.letter(),
            d.distance,
            expected
        );
    }
    Ok(())
}

/// Changes of basis U with det U = ±1, shears and an exchange of the axes.
const UNIMODULAR: [[[i32; 2]; 2]; 4] = [
    [[1, 1], [0, 1]],
    [[2, 1], [1, 1]],
    [[1, 0], [-3, 1]],
    [[0, 1], [1, 0]],
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_euclidean_distance_is_the_least_over_the_translates(
        group in prop::sample::select(PlaneGroup::ALL.to_vec()),
        a in 0.5f64..3.0,
        b in 0.5f64..3.0,
        gamma in 60.0f64..120.0,
        q in prop::array::uniform2(0.0f64..1.0),
    ) {
        least_over_the_translates(group, a, b, gamma, q)?;
    }

    #[test]
    fn a_euclidean_distance_in_a_very_oblique_cell_is_the_least_over_the_translates(
        group in prop::sample::select(vec![PlaneGroup::P1, PlaneGroup::P2]),
        a in 0.5f64..2.0,
        ratio in 1.0f64..20.0,
        gamma in prop_oneof![3.0f64..30.0, 150.0f64..177.0],
        q in prop::array::uniform2(0.0f64..1.0),
    ) {
        oblique_least(group, a, ratio, gamma, q)?;
    }

    #[test]
    fn another_basis_of_the_lattice_gives_the_same_oblique_distances(
        group in prop::sample::select(vec![PlaneGroup::P1, PlaneGroup::P2]),
        a in 0.5f64..3.0,
        b in 0.5f64..3.0,
        gamma in 60.0f64..120.0,
        q in prop::array::uniform2(0.0f64..1.0),
        u in prop::sample::select(UNIMODULAR.to_vec()),
    ) {
        same_for_another_basis(group, a, b, gamma, q, u)?;
    }
}

#[test]
fn of_two_points_of_a_position_equally_near_the_least_is_named() {
    // At 1/2,0, per coordinate: in p4mm the points 1/4,1/4 and 3/4,3/4 of f lie 1/4 away, in
    // p31m, p6 and p6mm the points 1/3,2/3 and 2/3,1/3 of b lie 1/3 away.
    let r = |n, d| Rational::new(n, d).unwrap();
    let x = Vector::new([r(1, 2), Rational::ZERO]);
    for (group, letter, least, distance) in [
        (PlaneGroup::P4mm, 'f', [r(1, 4), r(1, 4)], r(1, 4)),
        (PlaneGroup::P31m, 'b', [r(1, 3), r(2, 3)], r(1, 3)),
        (PlaneGroup::P6, 'b', [r(1, 3), r(2, 3)], r(1, 3)),
        (PlaneGroup::P6mm, 'b', [r(1, 3), r(2, 3)], r(1, 3)),
    ] {
        let found = group
            .standard_setting()
            .wyckoff_distances(x)
            .unwrap()
            .into_iter()
            .find(|d| d.position.letter() == letter)
            .unwrap();
        assert_eq!(found.point, Vector::new(least), "{group:?}");
        assert_eq!(found.distance, distance, "{group:?}");
    }
}

#[test]
fn of_two_points_equally_near_in_the_metric_of_a_basis_the_least_is_named() {
    // c2mm with a = 3 and b = 4, at 0,0.9: the points 1/4,3/4 and −1/4,3/4 of c (1/4,1/4 and its
    // images) lie at (±3/4, −3/5), √(9/16 + 9/25) = √0.9225 away; the least is 1/4,3/4, not 3/4,3/4.
    let basis = LatticeBasis::new(Matrix::new([[3.0, 0.0], [0.0, 4.0]])).unwrap();
    let found = PlaneGroup::C2mm
        .standard_setting()
        .wyckoff_distances_with(
            Vector::new([0.0, 0.9]),
            WyckoffDistanceOptions::default().lattice_basis(basis),
        )
        .unwrap()
        .into_iter()
        .find(|d| d.position.letter() == 'c')
        .unwrap();
    assert_eq!(found.point, Vector::new([0.25, 0.75]));
    assert!((found.distance - 0.9225_f64.sqrt()).abs() < 1e-15);
}

#[test]
fn a_basis_too_oblique_for_a_reduction_in_doubles_is_reduced_exactly() {
    // a = (10⁻¹⁰, 0), b = (10⁶, 10⁶): reducing b by a in doubles needs a multiple of 10¹⁶, beyond
    // 2⁵³. The short edge a cancels the first Cartesian component of B·(q − x), so the distance
    // to a twofold point is 10⁶ times the difference of the y.
    let basis = LatticeBasis::new(Matrix::new([[1e-10, 1e6], [0.0, 1e6]])).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(basis);
    let distances: Vec<(char, f64)> = PlaneGroup::P2
        .standard_setting()
        .wyckoff_distances_with(Vector::new([0.1, 0.2]), options)
        .unwrap()
        .iter()
        .map(|d| (d.position.letter(), d.distance))
        .collect();
    assert_eq!(
        distances,
        [('e', 0.0), ('d', 3e5), ('c', 2e5), ('b', 3e5), ('a', 2e5)]
    );
}

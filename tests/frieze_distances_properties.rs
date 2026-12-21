//! Laws of the Wyckoff distances of the frieze groups, on generated points and cells: a point on a
//! position is at distance 0 from it and its own nearest point; the distances do not change under
//! the operations of the group nor under a translation along a; the nearest point lies within the
//! distance of the point, along a modulo 1 and along b plainly, so that y is never reduced; an
//! exact point and the same point in floating point give the same distances; and the Euclidean
//! distance in a cell is the least over the translates along a, found by brute force in floating
//! point. Of two points of a position equally near the least is named.

use proptest::prelude::*;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::LatticeBasis;
use symcrys::plane_point_groups::PlaneCrystalSystem;
use symcrys::{CatalogueKey, Matrix, Rational, Vector, WyckoffDistanceOptions};

fn group() -> impl Strategy<Value = FriezeGroup> {
    (0..FriezeGroup::ALL.len()).prop_map(|i| FriezeGroup::ALL[i])
}

/// Exact points with small denominators, so that many lie on, or halfway between, the points and
/// lines of the positions.
fn exact_point() -> impl Strategy<Value = Vector<Rational, 2>> {
    (1..=24_i64, -72..=72_i64, -72..=72_i64).prop_map(|(d, x, y)| {
        Vector::new([Rational::new(x, d).unwrap(), Rational::new(y, d).unwrap()])
    })
}

/// The coordinates `c` of a position at the parameters p.
fn at(c: &symcrys::Coordinates<2>, p: [Rational; 2]) -> Vector<Rational, 2> {
    c.linear
        .to_rational()
        .unwrap()
        .checked_apply(&Vector::new(p))
        .unwrap()
        .checked_add(&c.constant)
        .unwrap()
}

/// A cell as the restrictions of the crystal system allow (ITC Vol. E Table 1.2.1.3): any for the
/// oblique frieze groups, γ = 90° for the rectangular ones.
fn basis(system: PlaneCrystalSystem, a: f64, b: f64, gamma: f64) -> [[f64; 2]; 2] {
    match system {
        PlaneCrystalSystem::Oblique => {
            let (s, c) = gamma.to_radians().sin_cos();
            [[a, b * c], [0.0, b * s]]
        }
        _ => [[a, 0.0], [0.0, b]],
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

/// The least Euclidean distance of q to the points or lines of a position, over the translates by
/// n·a with |n| ≤ `reach`.
fn brute_force(
    group: FriezeGroup,
    m: &[[f64; 2]; 2],
    q: [f64; 2],
    index: usize,
    reach: i32,
) -> f64 {
    let position = &group.standard_setting().wyckoff_positions()[index];
    let mut best = f64::INFINITY;
    for c in position.coordinates() {
        let w = c.linear.rows();
        let k = [c.constant[0].to_f64(), c.constant[1].to_f64()];
        if w[0][0] * w[1][1] - w[0][1] * w[1][0] != 0 {
            return 0.0;
        }
        let direction = (0..2).find(|&j| w[0][j] != 0 || w[1][j] != 0).map(|j| {
            #[allow(clippy::cast_precision_loss)]
            [w[0][j] as f64, w[1][j] as f64]
        });
        for n in -reach..=reach {
            let x = [k[0] + f64::from(n), k[1]];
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
    best
}

fn on_a_position_at_distance_zero(
    g: FriezeGroup,
    index: usize,
    parameters: [Rational; 2],
) -> Result<(), TestCaseError> {
    let s = g.standard_setting();
    let position = &s.wyckoff_positions()[index % s.wyckoff_positions().len()];
    for c in position.coordinates() {
        let x = at(c, parameters);
        let found = s.wyckoff_distances(x).unwrap();
        let own = found.iter().find(|d| d.position == position).unwrap();
        prop_assert_eq!(own.distance, Rational::ZERO);
        // The point modulo ℤa: x in [0, 1), y as it is.
        prop_assert_eq!(own.point, Vector::new([x[0].fract(), x[1]]));
    }
    Ok(())
}

fn invariant_under_the_operations(
    g: FriezeGroup,
    x: Vector<Rational, 2>,
) -> Result<(), TestCaseError> {
    let s = g.standard_setting();
    let found = s.wyckoff_distances(x).unwrap();
    for op in s.operations() {
        let image = op.point(x).unwrap();
        let moved = s.wyckoff_distances(image).unwrap();
        for (d, e) in found.iter().zip(&moved) {
            prop_assert_eq!(d.position, e.position);
            prop_assert_eq!(d.distance, e.distance, "{} {}", g, d.position.letter());
        }
    }
    Ok(())
}

fn within_the_distance(g: FriezeGroup, x: Vector<Rational, 2>) -> Result<(), TestCaseError> {
    let s = g.standard_setting();
    for d in s.wyckoff_distances(x).unwrap() {
        let along_a = x[0].checked_sub(d.point[0]).unwrap();
        let along_a = along_a
            .checked_sub(Rational::try_from(along_a.floor()).unwrap())
            .unwrap();
        let along_a = along_a.min(Rational::ONE.checked_sub(along_a).unwrap());
        let along_b = x[1].checked_sub(d.point[1]).unwrap().abs();
        // The larger of the two is the distance: for a point both count, for a line the one that
        // moves, the other being 0.
        prop_assert_eq!(
            along_a.max(along_b),
            d.distance,
            "{} {}",
            g,
            d.position.letter()
        );
        prop_assert!(Rational::ZERO <= d.point[0] && d.point[0] < Rational::ONE);
    }
    Ok(())
}

fn exact_and_floating_point_agree(g: FriezeGroup, k: i32, l: i32) -> Result<(), TestCaseError> {
    let s = g.standard_setting();
    let exact = s
        .wyckoff_distances(Vector::new([
            Rational::new(k.into(), 64).unwrap(),
            Rational::new(l.into(), 64).unwrap(),
        ]))
        .unwrap();
    let float = s
        .wyckoff_distances(Vector::new([f64::from(k) / 64.0, f64::from(l) / 64.0]))
        .unwrap();
    for (e, f) in exact.iter().zip(&float) {
        prop_assert_eq!(e.position, f.position);
        prop_assert_eq!(e.distance.to_f64().to_bits(), f.distance.to_bits());
        prop_assert_eq!(e.point.map(Rational::to_f64), f.point);
    }
    Ok(())
}

fn least_over_the_translates(
    g: FriezeGroup,
    a: f64,
    b: f64,
    gamma: f64,
    q: [f64; 2],
) -> Result<(), TestCaseError> {
    let m = basis(g.crystal_system(), a, b, gamma);
    let options =
        WyckoffDistanceOptions::default().lattice_basis(LatticeBasis::new(Matrix::new(m)).unwrap());
    let found = g
        .standard_setting()
        .wyckoff_distances_with(Vector::new(q), options)
        .unwrap();
    let scale = a.max(b) * (1.0 + q[1].abs());
    for (index, d) in found.iter().enumerate() {
        let expected = brute_force(g, &m, q, index, 60);
        prop_assert!(
            (d.distance - expected).abs() <= 1e-12 * scale,
            "{} {} {} {}",
            g,
            d.position.letter(),
            d.distance,
            expected
        );
        // The nearest point is that far from q, along a modulo 1, along b plainly.
        let mut least = f64::INFINITY;
        for n in -60..=60 {
            let r = [q[0] - d.point[0] - f64::from(n), q[1] - d.point[1]];
            least = least.min(length(cartesian(&m, r)));
        }
        prop_assert!(
            (least - d.distance).abs() <= 1e-12 * scale,
            "{} {} {}",
            g,
            least,
            d.distance
        );
        prop_assert!((0.0..1.0).contains(&d.point[0]));
    }
    Ok(())
}

fn euclidean_invariant_under_the_operations(
    g: FriezeGroup,
    a: f64,
    b: f64,
    gamma: f64,
    q: [f64; 2],
) -> Result<(), TestCaseError> {
    let m = basis(g.crystal_system(), a, b, gamma);
    let options =
        WyckoffDistanceOptions::default().lattice_basis(LatticeBasis::new(Matrix::new(m)).unwrap());
    let s = g.standard_setting();
    let found = s.wyckoff_distances_with(Vector::new(q), options).unwrap();
    let scale = a.max(b) * (1.0 + q[1].abs());
    for op in s.operations() {
        let image = op.point(Vector::new(q)).unwrap();
        let moved = s.wyckoff_distances_with(image, options).unwrap();
        for (d, e) in found.iter().zip(&moved) {
            prop_assert!(
                (d.distance - e.distance).abs() <= 1e-12 * scale,
                "{} {} {} {}",
                g,
                d.position.letter(),
                d.distance,
                e.distance
            );
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_point_on_a_position_is_at_distance_zero_and_its_own_nearest_point(
        g in group(),
        index in 0..6_usize,
        p in exact_point(),
    ) {
        on_a_position_at_distance_zero(g, index, *p.components())?;
    }

    #[test]
    fn the_distances_do_not_change_under_the_operations_of_the_group(
        g in group(),
        x in exact_point(),
    ) {
        invariant_under_the_operations(g, x)?;
    }

    #[test]
    fn a_translation_along_a_changes_nothing(
        g in group(),
        x in exact_point(),
        shift in -3..=3_i32,
    ) {
        let s = g.standard_setting();
        let moved = x
            .checked_add(&Vector::new([Rational::from(shift), Rational::ZERO]))
            .unwrap();
        prop_assert_eq!(s.wyckoff_distances(moved).unwrap(), s.wyckoff_distances(x).unwrap());
    }

    #[test]
    fn the_nearest_point_lies_within_the_distance_along_a_modulo_1_and_along_b_plainly(
        g in group(),
        x in exact_point(),
    ) {
        within_the_distance(g, x)?;
    }

    #[test]
    fn an_exact_point_and_the_same_point_in_floating_point_give_the_same_distances(
        g in group(),
        k in -200..200_i32,
        l in -200..200_i32,
    ) {
        exact_and_floating_point_agree(g, k, l)?;
    }

    #[test]
    fn a_euclidean_distance_is_the_least_over_the_translates_along_a(
        g in group(),
        a in 0.5f64..3.0,
        b in 0.5f64..3.0,
        gamma in prop_oneof![60.0f64..120.0, 5.0f64..30.0, 150.0f64..175.0],
        q in (-2.0f64..2.0, -3.0f64..3.0),
    ) {
        least_over_the_translates(g, a, b, gamma, [q.0, q.1])?;
    }

    #[test]
    fn a_euclidean_distance_does_not_change_under_the_operations_of_the_group(
        g in group(),
        a in 0.5f64..3.0,
        b in 0.5f64..3.0,
        gamma in 30.0f64..150.0,
        q in (-2.0f64..2.0, -3.0f64..3.0),
    ) {
        euclidean_invariant_under_the_operations(g, a, b, gamma, [q.0, q.1])?;
    }
}

#[test]
fn of_two_points_of_a_position_equally_near_the_least_is_named() {
    // p2mg: at x = 1/2 the mirror lines 1/4,y and 3/4,−y of b are both 1/4 away, and at 1/4,0
    // and 3/4,0 the twofold points 0,0 and 1/2,0 of a are; the least point is named.
    let r = |n, d| Rational::new(n, d).unwrap();
    let p2mg = FriezeGroup::P2mg.standard_setting();
    for (q, letter, point, distance) in [
        ([r(1, 2), r(5, 3)], 'b', [r(1, 4), r(5, 3)], r(1, 4)),
        ([r(1, 4), Rational::ZERO], 'a', [Rational::ZERO; 2], r(1, 4)),
        ([r(3, 4), r(1, 5)], 'a', [Rational::ZERO; 2], r(1, 4)),
        ([r(-1, 4), r(-1, 5)], 'a', [Rational::ZERO; 2], r(1, 4)),
    ] {
        let found = p2mg
            .wyckoff_distances(Vector::new(q))
            .unwrap()
            .into_iter()
            .find(|d| d.position.letter() == letter)
            .unwrap();
        assert_eq!(found.point, Vector::new(point), "{q:?}");
        assert_eq!(found.distance, distance, "{q:?}");
    }
    // In a rectangular cell the same ties, measured Euclidean.
    let cell = LatticeBasis::new(Matrix::new([[2.0, 0.0], [0.0, 3.0]])).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(cell);
    for (q, letter, point, distance) in [
        ([0.5, 0.375], 'b', [0.25, 0.375], 0.5),
        ([0.25, 0.0], 'a', [0.0, 0.0], 0.5),
        ([0.75, 0.0], 'a', [0.0, 0.0], 0.5),
    ] {
        let found = p2mg
            .wyckoff_distances_with(Vector::new(q), options)
            .unwrap()
            .into_iter()
            .find(|d| d.position.letter() == letter)
            .unwrap();
        assert_eq!(found.point, Vector::new(point), "{q:?}");
        assert_eq!(found.distance, distance, "{q:?}");
    }
}

#[test]
fn y_is_never_reduced() {
    // p11m: a point 1 above the mirror line x,0 is 1 from it, not on a translate; the general
    // position names the point with its y.
    let p11m = FriezeGroup::P11m.standard_setting();
    for y in [1, 2, -3, 100] {
        let q = Vector::new([Rational::new(1, 3).unwrap(), Rational::from(y)]);
        let found = p11m.wyckoff_distances(q).unwrap();
        assert_eq!(found[1].distance, Rational::from(y).abs());
        assert_eq!(found[0].point, q);
    }
}

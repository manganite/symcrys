use super::{WyckoffDistance, WyckoffDistanceOptions};
use crate::catalogue::{CatalogueKey, FriezeGroup, PlaneGroup, Setting};
use crate::error::Error;
use crate::group::translations::TranslationLattice;
use crate::lattice::Lattice;
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::{Metric, Tolerance};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn an_exact_point_gives_the_exact_distances_whose_doubles_the_point_in_floating_point_gives() {
    let q = Vector::new([r(1, 10), r(2, 7)]);
    let f = Vector::new([0.1, 2.0 / 7.0]);
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let exact = setting.wyckoff_distances(q).unwrap();
        let float = setting.wyckoff_distances(f).unwrap();
        for (e, d) in exact.iter().zip(&float) {
            assert_eq!(e.position, d.position);
            assert!(
                (e.distance.to_f64() - d.distance).abs() < 1e-15,
                "{group:?}"
            );
            for k in 0..2 {
                assert!(
                    (e.point[k].to_f64() - d.point[k]).abs() < 1e-15,
                    "{group:?}"
                );
            }
        }
    }
}

#[test]
fn a_point_on_a_position_has_the_distance_zero_and_is_its_own_nearest_point() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        for position in setting.wyckoff_positions() {
            // The first coordinates at x = 1/5, y = 2/7, in the cell.
            let c = &position.coordinates()[0];
            let at = c
                .linear
                .to_rational()
                .unwrap()
                .checked_apply(&Vector::new([r(1, 5), r(2, 7)]))
                .unwrap()
                .checked_add(&c.constant)
                .unwrap()
                .fract();
            let found = setting.wyckoff_distances(at).unwrap();
            let own = found.iter().find(|d| d.position == position).unwrap();
            assert_eq!(
                own.distance,
                Rational::ZERO,
                "{group:?} {}",
                position.letter()
            );
            assert_eq!(own.point, at, "{group:?} {}", position.letter());
        }
    }
}

fn hexagonal(a: f64) -> Lattice<2> {
    Lattice::new(Matrix::new([[a, -a / 2.0], [0.0, a * 3f64.sqrt() / 2.0]])).unwrap()
}

#[test]
fn a_basis_that_contradicts_the_cell_restrictions_is_refused_with_the_operation() {
    let p4mm = PlaneGroup::P4mm.default_setting();
    let rectangular = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1.5]])).unwrap();
    let options = WyckoffDistanceOptions::default().basis(rectangular);
    let Err(Error::MetricNotKept { index, deviation }) =
        p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), &options)
    else {
        panic!("a rectangular cell does not keep a fourfold rotation");
    };
    assert_eq!(index, 2);
    // The fourfold rotation turns a (1) onto b (1.5): RᵀR − 1 has the entry 1.5² − 1.
    assert!((deviation - 1.25).abs() < 1e-12, "{deviation}");
    // A tolerance of a metric is below 1, so no tolerance takes a distortion of 1.25.
    let loose = options.tolerance(Tolerance::<Metric>::new(0.9).unwrap());
    assert!(matches!(
        p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), &loose),
        Err(Error::MetricNotKept { .. })
    ));
}

#[test]
fn euclidean_distances_in_a_hexagonal_cell_are_those_of_its_geometry() {
    // p6mm in a cell of edge 2: the point 1/2,0, the midpoint of an edge, lies 1 from the sixfold
    // points at its ends, on the twofold point itself, and 1/√3 from the threefold points, the
    // centres of the two triangles of edge 2 on that edge (their inradius 2/(2√3)).
    let p6mm = PlaneGroup::P6mm.default_setting();
    let options = WyckoffDistanceOptions::default().basis(hexagonal(2.0));
    let found = p6mm
        .wyckoff_distances_with(Vector::new([0.5, 0.0]), &options)
        .unwrap();
    let by = |letter: char| {
        found
            .iter()
            .find(|d| d.position.letter() == letter)
            .unwrap()
    };
    assert_eq!(by('a').distance, 1.0);
    assert!((by('b').distance - 1.0 / 3f64.sqrt()).abs() < 1e-15);
    assert_eq!(by('c').distance, 0.0);
}

#[test]
fn a_basis_too_oblique_for_doubles_is_reduced_exactly() {
    // The basis of the pin that symcrys refuses: a = (10⁻¹⁰, 0), b = (10⁶, 10⁶).
    let p2 = PlaneGroup::P2.default_setting();
    let oblique = Lattice::new(Matrix::new([[1e-10, 1e6], [0.0, 1e6]])).unwrap();
    let options = WyckoffDistanceOptions::default().basis(oblique);
    let found = p2
        .wyckoff_distances_with(Vector::new([0.1, 0.2]), &options)
        .unwrap();
    // The edge a of 10⁻¹⁰ lets a translate cancel the first Cartesian component of B·(q − x)
    // almost entirely, so the distance to a twofold point is 10⁶·|Δy| for its nearest Δy: 0.2 to
    // the points on y = 0 (c, a), 0.3 to those on y = 1/2 (d, b).
    let distances: Vec<(char, f64)> = found
        .iter()
        .map(|d| (d.position.letter(), d.distance))
        .collect();
    assert_eq!(
        distances,
        [('e', 0.0), ('d', 3e5), ('c', 2e5), ('b', 3e5), ('a', 2e5)]
    );
}

#[test]
fn edges_that_differ_by_more_than_two_to_the_two_thousand_give_their_distances() {
    // a = 10³⁰⁸, b = 5·10⁻³²⁴: symcrys refuses edges that differ beyond 2²⁰⁰⁰ for a group with
    // more than the general position. The distance to a twofold point is 10³⁰⁸·|Δx|: 0.1 to the
    // points on x = 0 (a, b), 0.4 to those on x = 1/2 (c, d).
    let p2 = PlaneGroup::P2.default_setting();
    let uneven = Lattice::new(Matrix::new([[1e308, 0.0], [0.0, 5e-324]])).unwrap();
    let found = p2
        .wyckoff_distances_with(
            Vector::new([0.1, 0.2]),
            &WyckoffDistanceOptions::default().basis(uneven),
        )
        .unwrap();
    let expected = [
        ('e', 0.0),
        ('d', 4e307),
        ('c', 4e307),
        ('b', 1e307),
        ('a', 1e307),
    ];
    assert_eq!(found.len(), expected.len());
    for (d, (letter, distance)) in found.iter().zip(expected) {
        assert_eq!(d.position.letter(), letter);
        assert!(
            (d.distance - distance).abs() <= 1e-15 * distance,
            "{letter}: {}",
            d.distance
        );
    }
}

#[test]
fn cells_of_edges_near_either_end_of_the_range_give_finite_distances() {
    let p4 = PlaneGroup::P4.default_setting();
    let point = Vector::new([0.3, 0.1]);
    let unit = p4
        .wyckoff_distances_with(
            point,
            &WyckoffDistanceOptions::default()
                .basis(Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap()),
        )
        .unwrap();
    for scale in [1e200, 1e-200, 2f64.powi(-1000)] {
        let lattice = Lattice::new(Matrix::new([[scale, 0.0], [0.0, scale]])).unwrap();
        let found = p4
            .wyckoff_distances_with(point, &WyckoffDistanceOptions::default().basis(lattice))
            .unwrap();
        for (a, b) in found.iter().zip(&unit) {
            assert!(
                ((a.distance / scale) - b.distance).abs() <= 1e-15 * b.distance,
                "{scale:e}"
            );
            assert_eq!(a.point, b.point);
        }
    }
    // A cell of edges near f64::MAX: its distances are at most half its diagonal, finite.
    let huge = Lattice::new(Matrix::new([[1.7e308, 0.0], [0.0, 1.7e308]])).unwrap();
    let far = p4
        .wyckoff_distances_with(
            Vector::new([0.0, 0.5]),
            &WyckoffDistanceOptions::default().basis(huge),
        )
        .unwrap();
    assert!(far.iter().all(|d| d.distance.is_finite()));
    // In a cell of subnormal edges a distance that is not zero can round to zero: refused.
    let tiny = Lattice::new(Matrix::new([[1e-323, 0.0], [0.0, 1e-323]])).unwrap();
    let found = p4.wyckoff_distances_with(
        Vector::new([0.01, 0.0]),
        &WyckoffDistanceOptions::default().basis(tiny),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    assert!(matches!(
        p4.wyckoff_distances_with(
            Vector::new([f64::NAN, 0.0]),
            &WyckoffDistanceOptions::default()
        ),
        Err(Error::NotFinite { .. })
    ));
}

#[test]
fn the_square_root_is_rounded_once_to_the_nearest_double() {
    for x in [
        2.0_f64,
        3.0,
        0.5,
        1e-300,
        1e300,
        5e-324,
        0.1,
        7.0 / 3.0,
        1.0 + f64::EPSILON,
    ] {
        let exact = BigFraction::from_f64(x);
        assert_eq!(exact.sqrt_to_f64(), x.sqrt(), "{x:e}");
    }
    let r = |n: i64, d: i64| BigFraction::of(Rational::new(n, d).unwrap());
    assert_eq!(r(9, 4).sqrt_to_f64(), 1.5);
    assert_eq!(
        r(1, 3).sqrt_to_f64(),
        // √(1/3) = 0.57735026918962576450…, whose nearest double this is.
        0.577_350_269_189_625_7
    );
    for n in [0_i64, 1, 2, 15, 16, 17, i64::MAX] {
        let root = BigInt::from_i64(n).isqrt().to_i64().unwrap();
        assert!(i128::from(root).pow(2) <= i128::from(n));
        assert!(i128::from(root + 1).pow(2) > i128::from(n));
    }
}

#[test]
fn both_translates_of_a_line_halfway_between_them_are_candidates() {
    let half = BigFraction::of(r(1, 2));
    let zero = BigFraction::of(Rational::ZERO);
    assert_eq!(super::nearest_integers(&half).len(), 2);
    assert_eq!(super::nearest_integers(&BigFraction::of(r(2, 5))).len(), 1);
    // The lines x − y = m through the origin: q = (1/2, 0) lies halfway between m = 0 and m = 1,
    // and both feet, (1/4, 1/4) and (3/4, −1/4), are candidates at the distance 1/4.
    let candidates = super::onto_lines(
        [1, 1],
        &[zero.clone(), zero],
        &[half, BigFraction::of(Rational::ZERO)],
        &TranslationLattice::full(),
    );
    assert_eq!(candidates.len(), 2);
    let points: Vec<[Rational; 2]> = candidates
        .iter()
        .map(|(on, d)| {
            assert_eq!(d.to_rational("test").unwrap(), r(1, 4));
            [
                on[0].to_rational("test").unwrap(),
                on[1].to_rational("test").unwrap(),
            ]
        })
        .collect();
    assert!(points.contains(&[r(1, 4), r(1, 4)]), "{points:?}");
    assert!(points.contains(&[r(3, 4), r(-1, 4)]), "{points:?}");
}

#[test]
fn a_very_oblique_basis_gives_the_nearest_twofold_point_found_by_brute_force() {
    // p2 in the basis a = (1, 0), b = (7.3, 0.2): the reduced basis is far from (a, b), and the
    // nearest twofold point of each class lies many translates away in its coordinates.
    let p2 = PlaneGroup::P2.default_setting();
    let m = [[1.0, 7.3], [0.0, 0.2]];
    let lattice = Lattice::new(Matrix::new(m)).unwrap();
    let q = [0.37, 0.81];
    let found = p2
        .wyckoff_distances_with(
            Vector::new(q),
            &WyckoffDistanceOptions::default().basis(lattice),
        )
        .unwrap();
    for d in &found[1..] {
        let x = d.position.coordinates()[0].constant.map(Rational::to_f64);
        let mut least = f64::INFINITY;
        for i in -60..=60 {
            for j in -60..=60 {
                let r = [q[0] - x[0] - f64::from(i), q[1] - x[1] - f64::from(j)];
                let c = [
                    m[0][0] * r[0] + m[0][1] * r[1],
                    m[1][0] * r[0] + m[1][1] * r[1],
                ];
                least = least.min(c[0].hypot(c[1]));
            }
        }
        assert!(
            (d.distance - least).abs() < 1e-12,
            "{} {} {least}",
            d.position.letter(),
            d.distance
        );
    }
}

#[test]
fn the_square_root_of_many_doubles_is_that_of_the_platform_correctly_rounded() {
    // f64::sqrt is correctly rounded (IEEE 754); 20 000 doubles over many exponents meet values
    // whose root lies near a halfway point, where the sticky bit decides.
    let mut state: u64 = 0x2545_f491_4f6c_dd1d;
    for _ in 0..20_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bits = (state >> 12) | (u64::from(u16::try_from(state % 1600).unwrap() + 200) << 52);
        let x = f64::from_bits(bits);
        assert_eq!(BigFraction::from_f64(x).sqrt_to_f64(), x.sqrt(), "{x:e}");
    }
}

#[test]
fn a_basis_is_reduced_to_one_of_a_shortest_vector_and_an_angle_from_60_to_120_degrees() {
    // Lagrange–Gauss: |g₁₂| ≤ g₁₁/2 and g₁₁ ≤ g₂₂ in the reduced basis, whatever the basis given.
    let half = BigFraction::of(r(1, 2));
    for b in [
        [0.8, 0.1],
        [7.3, 0.2],
        [-0.6, 0.9],
        [1e3, 1e-3],
        [0.5, 0.866_025_403_784_438_6],
    ] {
        let lattice = Lattice::new(Matrix::new([[1.0, b[0]], [0.0, b[1]]])).unwrap();
        let (g, _) = super::metric(&lattice);
        let (u, m) = super::reduced(&g);
        let det = u[0][0].mul(&u[1][1]).sub(&u[1][0].mul(&u[0][1]));
        assert!(det.abs() == BigInt::from_i64(1), "{b:?}");
        assert!(
            m[0][1].abs().cmp_value(&m[0][0].mul(&half)) != std::cmp::Ordering::Greater,
            "{b:?}"
        );
        assert!(
            m[0][0].cmp_value(&m[1][1]) != std::cmp::Ordering::Greater,
            "{b:?}"
        );
    }
}

#[test]
fn a_basis_of_fibonacci_shears_is_reduced_in_integers_without_growth() {
    // b = F(n)·a′ + …: the reduction takes about n steps; on an integer metric the numbers do not
    // grow from step to step, whatever the scale of the cell.
    let p2 = PlaneGroup::P2.default_setting();
    let (mut f0, mut f1) = (0.0_f64, 1.0_f64);
    for _ in 0..33 {
        (f0, f1) = (f1, f0 + f1);
    }
    for x in [0.1, 3.3e-300, 1.7e-310] {
        let m = [
            [x * f1, x * (f1 + f0)],
            [x * f0 * 1.000_000_1, x * f1 + 0.7 * x],
        ];
        let lattice = Lattice::new(Matrix::new(m)).unwrap();
        let start = std::time::Instant::now();
        let found = p2
            .wyckoff_distances_with(
                Vector::new([0.37, 0.81]),
                &WyckoffDistanceOptions::default().basis(lattice),
            )
            .unwrap();
        assert!(found.iter().all(|d| d.distance.is_finite()), "{x:e}");
        assert!(
            start.elapsed().as_secs_f64() < 2.0,
            "{x:e}: {:?}",
            start.elapsed()
        );
    }
}

#[test]
fn a_basis_is_refused_exactly_where_the_residual_operations_drop_an_operation() {
    // p4mm in a cell of edges 1 and 1 + 10⁻⁴: the fourfold rotation deviates by (1 + 10⁻⁴)² − 1.
    let p4mm = PlaneGroup::P4mm.default_setting();
    let lattice = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1.0 + 1e-4]])).unwrap();
    let deviation = (1.0_f64 + 1e-4).powi(2) - 1.0;
    let point_ops: Vec<crate::op::PointOp<2>> = p4mm
        .operations()
        .iter()
        .map(|op| crate::op::PointOp::new(*op.linear_part(), (), crate::op::NonMagnetic).unwrap())
        .collect();
    for tolerance in [deviation * 0.999, deviation * 1.001, 1e-5, 1e-3] {
        let t = Tolerance::<Metric>::new(tolerance).unwrap();
        let kept = super::super::residual_operations_of(&point_ops, &lattice, t).unwrap();
        let options = WyckoffDistanceOptions::default()
            .basis(lattice)
            .tolerance(t);
        let result = p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), &options);
        if kept.len() == point_ops.len() {
            assert!(result.is_ok(), "{tolerance:e}");
        } else {
            let Err(Error::MetricNotKept { index, .. }) = result else {
                panic!("{tolerance:e}: {result:?}");
            };
            assert!(!kept.contains(&index), "{tolerance:e}");
            assert_eq!(
                index,
                (0..point_ops.len()).find(|i| !kept.contains(i)).unwrap()
            );
        }
    }
}

fn frieze(group: FriezeGroup) -> Setting<FriezeGroup> {
    group.default_setting()
}

fn letter_of<P, D>(found: &[WyckoffDistance<P, D>], letter: char) -> &WyckoffDistance<P, D> {
    found
        .iter()
        .find(|d| d.position.letter() == letter)
        .unwrap()
}

#[test]
fn a_frieze_coordinate_y_far_from_the_axis_is_measured_as_it_is() {
    // p211: the twofold points 0,0 (a) and 1/2,0 (b) lie on y = 0 only, so a point at y is |y|
    // from them along b, whatever y; x is taken modulo 1.
    let p211 = frieze(FriezeGroup::P211);
    for y in [
        1e300,
        -1e300,
        f64::MAX,
        -f64::MAX,
        1e-300,
        5e-324,
        2.0,
        -7.5,
    ] {
        let found = p211.wyckoff_distances(Vector::new([3.1, y])).unwrap();
        for (letter, along_a) in [('a', 3.1 - 3.0), ('b', 3.5 - 3.1)] {
            let d = letter_of(&found, letter);
            assert_eq!(d.distance, f64::max(along_a, y.abs()), "{letter} {y:e}");
            assert_eq!(d.point[1], 0.0);
        }
        // The general position holds the point itself, x modulo 1 and y as it is.
        assert_eq!(found[0].distance, 0.0);
        assert_eq!(found[0].point, Vector::new([3.1 - 3.0, y]));
    }
    // An exact y of ±(2⁶³ − 1): the exact distance to the points on y = 0.
    let big = Rational::integer(i64::MAX).unwrap();
    let found = p211.wyckoff_distances(Vector::new([r(1, 3), big])).unwrap();
    assert_eq!(letter_of(&found, 'a').distance, big);
    assert_eq!(found[0].point, Vector::new([r(1, 3), big]));
    let below = Rational::ZERO.checked_sub(big).unwrap();
    let found = p211
        .wyckoff_distances(Vector::new([r(-5, 3), below]))
        .unwrap();
    assert_eq!(letter_of(&found, 'b').distance, big);
    assert_eq!(
        letter_of(&found, 'b').point,
        Vector::new([r(1, 2), Rational::ZERO])
    );
    assert_eq!(found[0].point, Vector::new([r(1, 3), below]));
}

#[test]
fn a_frieze_mirror_line_along_a_has_no_translate_along_b() {
    // p11m: the mirror line x,0 (a). In the plane y = 1 would lie on a translate of it; in the
    // frieze it is 1 away, and 10⁻¹⁶ below 1 is that far.
    let p11m = frieze(FriezeGroup::P11m);
    for y in [1.0, 1.0 - 1e-16, -1.0, 0.75] {
        let found = p11m.wyckoff_distances(Vector::new([0.25, y])).unwrap();
        let a = letter_of(&found, 'a');
        assert_eq!(a.distance, f64::abs(y), "{y}");
        assert_eq!(a.point, Vector::new([0.25, 0.0]), "{y}");
    }
    let found = p11m
        .wyckoff_distances(Vector::new([r(1, 4), r(3, 1)]))
        .unwrap();
    assert_eq!(letter_of(&found, 'a').distance, r(3, 1));
}

#[test]
fn a_frieze_point_that_is_not_finite_is_refused() {
    let p2mm = frieze(FriezeGroup::P2mm);
    let basis = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap();
    let options = WyckoffDistanceOptions::default().basis(basis);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for point in [Vector::new([bad, 0.0]), Vector::new([0.0, bad])] {
            assert!(matches!(
                p2mm.wyckoff_distances(point),
                Err(Error::NotFinite { .. })
            ));
            assert!(matches!(
                p2mm.wyckoff_distances_with(point, &options),
                Err(Error::NotFinite { .. })
            ));
        }
    }
}

#[test]
fn a_frieze_distance_or_nearest_point_beyond_the_range_of_doubles_is_refused() {
    // p211 with b of 10¹⁰: a point at y = 10³⁰⁰ is 10³¹⁰ from the twofold points.
    let p211 = frieze(FriezeGroup::P211);
    let long = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1e10]])).unwrap();
    let found = p211.wyckoff_distances_with(
        Vector::new([0.1, 1e300]),
        &WyckoffDistanceOptions::default().basis(long),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // p11m with b of 10⁻¹⁰: a point at y = 5·10⁻³²⁴ is 5·10⁻³³⁴ from the mirror line, not zero,
    // which no double holds.
    let p11m = frieze(FriezeGroup::P11m);
    let short = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1e-10]])).unwrap();
    let found = p11m.wyckoff_distances_with(
        Vector::new([0.1, 5e-324]),
        &WyckoffDistanceOptions::default().basis(short),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // p1m1 with a = (10³⁰⁰, 0) and b = (10⁻³⁰⁹, 10⁻³⁰⁰), a ⟂ b within the tolerance (the mirror
    // deviates by 2·10⁻⁹): the foot of the perpendicular onto the mirror line 0,y lies about
    // 10⁵⁹⁰ along b, beyond the range of a coordinate.
    let p1m1 = frieze(FriezeGroup::P1m1);
    let skew = Lattice::new(Matrix::new([[1e300, 1e-309], [0.0, 1e-300]])).unwrap();
    let found = p1m1.wyckoff_distances_with(
        Vector::new([0.1, 0.0]),
        &WyckoffDistanceOptions::default().basis(skew),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // The same edges at right angles put the foot at y = 0, 10²⁹⁹ away.
    let rectangular = Lattice::new(Matrix::new([[1e300, 0.0], [0.0, 1e-300]])).unwrap();
    let found = p1m1
        .wyckoff_distances_with(
            Vector::new([0.1, 0.0]),
            &WyckoffDistanceOptions::default().basis(rectangular),
        )
        .unwrap();
    let a = letter_of(&found, 'a');
    assert_eq!(a.point, Vector::new([0.0, 0.0]));
    assert!(
        (a.distance - 1e299).abs() <= 1e-15 * 1e299,
        "{}",
        a.distance
    );
}

#[test]
fn frieze_cells_of_edges_near_either_end_of_the_range_give_finite_distances() {
    let p2mg = frieze(FriezeGroup::P2mg);
    let point = Vector::new([0.3, 0.1]);
    let unit = p2mg
        .wyckoff_distances_with(
            point,
            &WyckoffDistanceOptions::default()
                .basis(Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap()),
        )
        .unwrap();
    for scale in [1e200, 1e-200, 2f64.powi(-1000)] {
        let lattice = Lattice::new(Matrix::new([[scale, 0.0], [0.0, scale]])).unwrap();
        let found = p2mg
            .wyckoff_distances_with(point, &WyckoffDistanceOptions::default().basis(lattice))
            .unwrap();
        for (a, b) in found.iter().zip(&unit) {
            assert!(
                ((a.distance / scale) - b.distance).abs() <= 1e-15 * b.distance,
                "{scale:e}"
            );
            assert_eq!(a.point, b.point, "{scale:e}");
        }
    }
    // Edges of 10³⁰⁸ and 5·10⁻³²⁴: the distances along a, to the mirror line 1/4,y (b) 0.05·10³⁰⁸
    // and to the twofold point 1/2,0 (a) 0.2·10³⁰⁸; the part along b is negligible.
    let uneven = Lattice::new(Matrix::new([[1e308, 0.0], [0.0, 5e-324]])).unwrap();
    let found = p2mg
        .wyckoff_distances_with(point, &WyckoffDistanceOptions::default().basis(uneven))
        .unwrap();
    for (letter, expected) in [('b', 0.05e308), ('a', 0.2e308)] {
        let d = letter_of(&found, letter).distance;
        assert!((d - expected).abs() <= 1e-15 * expected, "{letter}: {d}");
    }
}

#[test]
fn a_frieze_basis_is_refused_exactly_where_the_residual_operations_drop_an_operation() {
    // In the basis a = (1, 0), b = (δ, 1) a reflection or glide reflection deviates by 2δ
    // (RᵀR − 1 has the entry −2δ). Tolerances on both sides of it, down to the least positive
    // double; the first operation refused is the first reflection.
    for (group, first) in [
        (FriezeGroup::P11m, 1),
        (FriezeGroup::P1m1, 1),
        (FriezeGroup::P11g, 1),
        (FriezeGroup::P2mg, 2),
    ] {
        let setting = frieze(group);
        let point_ops: Vec<crate::op::PointOp<2>> = setting
            .operations()
            .iter()
            .map(|op| {
                crate::op::PointOp::new(*op.linear_part(), (), crate::op::NonMagnetic).unwrap()
            })
            .collect();
        for delta in [2f64.powi(-60), 1e-3, 1e-300] {
            let lattice = Lattice::new(Matrix::new([[1.0, delta], [0.0, 1.0]])).unwrap();
            for tolerance in [
                5e-324,
                f64::MIN_POSITIVE,
                delta * 1.999,
                delta * 2.001,
                1e-5,
                0.5,
            ] {
                let t = Tolerance::<Metric>::new(tolerance).unwrap();
                let kept = super::super::residual_operations_of(&point_ops, &lattice, t).unwrap();
                let options = WyckoffDistanceOptions::default()
                    .basis(lattice)
                    .tolerance(t);
                let result = setting.wyckoff_distances_with(Vector::new([0.1, 0.2]), &options);
                let label = format!("{group:?} {delta:e} {tolerance:e}");
                if kept.len() == point_ops.len() {
                    assert!(result.is_ok(), "{label}");
                    assert!(tolerance > 2.0 * delta, "{label}");
                } else {
                    let Err(Error::MetricNotKept { index, deviation }) = result else {
                        panic!("{label}: {result:?}");
                    };
                    assert_eq!(index, first, "{label}");
                    assert!(!kept.contains(&index), "{label}");
                    assert!(tolerance < 2.0 * delta, "{label}");
                    assert_eq!(deviation, 2.0 * delta, "{label}");
                }
            }
        }
        // An exactly rectangular basis is kept at the least positive tolerance.
        let rectangular = Lattice::new(Matrix::new([[1.0, 0.0], [0.0, 3.0]])).unwrap();
        let options = WyckoffDistanceOptions::default()
            .basis(rectangular)
            .tolerance(Tolerance::<Metric>::new(5e-324).unwrap());
        assert!(
            setting
                .wyckoff_distances_with(Vector::new([0.1, 0.2]), &options)
                .is_ok()
        );
    }
}

#[test]
fn both_translates_along_a_of_a_frieze_line_halfway_between_them_are_candidates() {
    let half = BigFraction::of(r(1, 2));
    let zero = BigFraction::of(Rational::ZERO);
    let y = BigFraction::of(r(7, 3));
    let exact = |on: &[BigFraction; 2]| {
        [
            on[0].to_rational("test").unwrap(),
            on[1].to_rational("test").unwrap(),
        ]
    };
    // The lines x = m: q = (1/2, 7/3) lies halfway between m = 0 and m = 1; both feet keep y.
    let candidates = super::onto_lines(
        [0, 1],
        &[zero.clone(), zero.clone()],
        &[half.clone(), y.clone()],
        &FriezeGroup::lattice(),
    );
    assert_eq!(candidates.len(), 2);
    for (on, d) in &candidates {
        assert_eq!(d.to_rational("test").unwrap(), r(1, 2));
        let on = exact(on);
        assert!(
            on == [r(0, 1), r(7, 3)] || on == [r(1, 1), r(7, 3)],
            "{on:?}"
        );
    }
    // The line y = 0 alone: q = (1/2, 7/3) is 7/3 from it, not 1/3 from a translate y = 2.
    let candidates = super::onto_lines(
        [1, 0],
        &[zero.clone(), zero.clone()],
        &[half.clone(), y],
        &FriezeGroup::lattice(),
    );
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].1.to_rational("test").unwrap(), r(7, 3));
    assert_eq!(exact(&candidates[0].0), [r(1, 2), Rational::ZERO]);
    // A point x + k·a in an oblique metric: the translates nearest to q by the least of the
    // quadratic, both where it lies halfway. G = [[4, 2], [2, 5]]: for r = (0, 1/2) the least
    // lies at k = 1/4, so k = 0; for r = (1/4, 1/2) at k = 1/2, both 0 and 1.
    let g = [
        [BigFraction::of(r(4, 1)), BigFraction::of(r(2, 1))],
        [BigFraction::of(r(2, 1)), BigFraction::of(r(5, 1))],
    ];
    let origin = [zero.clone(), zero.clone()];
    let one = super::translates_along_a(&origin, &[zero, half.clone()], &g);
    assert_eq!(one.len(), 1);
    // (0, 1/2)·G·(0, 1/2) = 5/4.
    assert_eq!(exact(&one[0].0), [Rational::ZERO, Rational::ZERO]);
    assert_eq!(one[0].1.to_rational("test").unwrap(), r(5, 4));
    let two = super::translates_along_a(&origin, &[BigFraction::of(r(1, 4)), half], &g);
    let ks: Vec<[Rational; 2]> = two.iter().map(|(on, _)| exact(on)).collect();
    assert_eq!(ks, [[Rational::ZERO; 2], [r(1, 1), Rational::ZERO]]);
    // (1/4, 1/2) and (−3/4, 1/2): 1/4 + 1/2 + 5/4 = 2 and 9/4 − 3/2 + 5/4 = 2.
    for (_, d) in &two {
        assert_eq!(d.to_rational("test").unwrap(), r(2, 1));
    }
}

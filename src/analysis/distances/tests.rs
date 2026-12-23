use super::{WyckoffDistance, WyckoffDistanceOptions};
use crate::analysis::elements::fixed::{FixedSet, directions, flat};
use crate::analysis::nearest::Measure;
use crate::analysis::orbits::points::sealed::{Of, Point as _};
use crate::basis::Coordinates;
use crate::basis::LatticeBasis;
use crate::catalogue::{CatalogueKey, FriezeGroup, PlaneGroup, Setting};
use crate::error::Error;
use crate::group::translations::TranslationLattice;
use crate::math::exact::BigFraction;
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::tolerances::{MetricTensors, Tolerance};

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn an_exact_point_gives_the_exact_distances_whose_doubles_the_point_in_floating_point_gives() {
    let q = Vector::new([r(1, 10), r(2, 7)]);
    let f = Vector::new([0.1, 2.0 / 7.0]);
    for &group in PlaneGroup::ALL {
        let setting = group.standard_setting();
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
        let setting = group.standard_setting();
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

fn hexagonal(a: f64) -> LatticeBasis<2> {
    LatticeBasis::new(Matrix::new([[a, -a / 2.0], [0.0, a * 3f64.sqrt() / 2.0]])).unwrap()
}

#[test]
fn a_basis_that_contradicts_the_cell_restrictions_is_refused_with_the_operation() {
    let p4mm = PlaneGroup::P4mm.standard_setting();
    let rectangular = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.5]])).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(rectangular);
    let Err(Error::MetricNotKept {
        index, deviation, ..
    }) = p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), options)
    else {
        panic!("a rectangular cell does not keep a fourfold rotation");
    };
    assert_eq!(index, 2);
    // The fourfold rotation turns a (1) onto b (1.5): RᵀR − 1 has the entry 1.5² − 1.
    assert!((deviation - 1.25).abs() < 1e-12, "{deviation}");
    // A tolerance of a metric is below 1, so no tolerance takes a distortion of 1.25.
    let loose = options.tolerance(Tolerance::<MetricTensors>::new(0.9).unwrap());
    assert!(matches!(
        p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), loose),
        Err(Error::MetricNotKept { .. })
    ));
}

#[test]
fn euclidean_distances_in_a_hexagonal_cell_are_those_of_its_geometry() {
    // p6mm in a cell of edge 2: the point 1/2,0, the midpoint of an edge, lies 1 from the sixfold
    // points at its ends, on the twofold point itself, and 1/√3 from the threefold points, the
    // centres of the two triangles of edge 2 on that edge (their inradius 2/(2√3)).
    let p6mm = PlaneGroup::P6mm.standard_setting();
    let options = WyckoffDistanceOptions::default().lattice_basis(hexagonal(2.0));
    let found = p6mm
        .wyckoff_distances_with(Vector::new([0.5, 0.0]), options)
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
    // a = (10⁻¹⁰, 0), b = (10⁶, 10⁶): a basis too oblique for a reduction in doubles.
    let p2 = PlaneGroup::P2.standard_setting();
    let oblique = LatticeBasis::new(Matrix::new([[1e-10, 1e6], [0.0, 1e6]])).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(oblique);
    let found = p2
        .wyckoff_distances_with(Vector::new([0.1, 0.2]), options)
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
    // a = 10³⁰⁸, b = 5·10⁻³²⁴, edges that differ beyond 2²⁰⁰⁰, for a group with more than the
    // general position. The distance to a twofold point is 10³⁰⁸·|Δx|: 0.1 to the
    // points on x = 0 (a, b), 0.4 to those on x = 1/2 (c, d).
    let p2 = PlaneGroup::P2.standard_setting();
    let uneven = LatticeBasis::new(Matrix::new([[1e308, 0.0], [0.0, 5e-324]])).unwrap();
    let found = p2
        .wyckoff_distances_with(
            Vector::new([0.1, 0.2]),
            WyckoffDistanceOptions::default().lattice_basis(uneven),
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
fn a_tolerance_without_a_lattice_basis_is_refused() {
    let p4 = PlaneGroup::P4.standard_setting();
    let point = Vector::new([0.3, 0.1]);
    let alone = WyckoffDistanceOptions::default();
    let basis = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap();
    // Also one equal to the default: what counts is that it was given.
    for tolerance in [Tolerance::default(), Tolerance::new(0.1).unwrap()] {
        assert!(matches!(
            p4.wyckoff_distances_with(point, alone.tolerance(tolerance)),
            Err(Error::InvalidInput {
                operation: "Setting::wyckoff_distances_with",
                ..
            })
        ));
        for options in [
            alone.tolerance(tolerance).lattice_basis(basis),
            alone.lattice_basis(basis).tolerance(tolerance),
        ] {
            assert!(p4.wyckoff_distances_with(point, options).is_ok());
        }
    }
    assert_eq!(
        p4.wyckoff_distances_with(point, alone),
        p4.wyckoff_distances(point)
    );
}

#[test]
fn cells_of_edges_near_either_end_of_the_range_give_finite_distances() {
    let p4 = PlaneGroup::P4.standard_setting();
    let point = Vector::new([0.3, 0.1]);
    let unit = p4
        .wyckoff_distances_with(
            point,
            WyckoffDistanceOptions::default()
                .lattice_basis(LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap()),
        )
        .unwrap();
    for scale in [1e200, 1e-200, 2f64.powi(-1000)] {
        let lattice = LatticeBasis::new(Matrix::new([[scale, 0.0], [0.0, scale]])).unwrap();
        let found = p4
            .wyckoff_distances_with(
                point,
                WyckoffDistanceOptions::default().lattice_basis(lattice),
            )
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
    let huge = LatticeBasis::new(Matrix::new([[1.7e308, 0.0], [0.0, 1.7e308]])).unwrap();
    let far = p4
        .wyckoff_distances_with(
            Vector::new([0.0, 0.5]),
            WyckoffDistanceOptions::default().lattice_basis(huge),
        )
        .unwrap();
    assert!(far.iter().all(|d| d.distance.is_finite()));
    // In a cell of subnormal edges a distance that is not zero can round to zero: refused.
    let tiny = LatticeBasis::new(Matrix::new([[1e-323, 0.0], [0.0, 1e-323]])).unwrap();
    let found = p4.wyckoff_distances_with(
        Vector::new([0.01, 0.0]),
        WyckoffDistanceOptions::default().lattice_basis(tiny),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    assert!(matches!(
        p4.wyckoff_distances_with(
            Vector::new([f64::NAN, 0.0]),
            WyckoffDistanceOptions::default()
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

/// The set of the points through `through` along `directions`, with its lattice translates.
fn set(
    directions: &[[i64; 2]],
    through: [Rational; 2],
    lattice: &TranslationLattice<2>,
) -> FixedSet<2> {
    let mut linear = [[0; 2]; 2];
    for d in directions {
        let first = d.iter().position(|&x| x != 0).unwrap();
        for (row, x) in linear.iter_mut().zip(d) {
            row[first] = *x;
        }
    }
    FixedSet::new(
        &Coordinates {
            linear: Matrix::new(linear),
            constant: Vector::new(through),
        },
        lattice,
    )
    .unwrap()
}

/// The points of a set nearest to q, modulo the lattice, with their distances, exact.
fn onto(
    e: &FixedSet<2>,
    q: [Rational; 2],
    lattice: &TranslationLattice<2>,
    measure: Measure<'_, 2>,
) -> Vec<([Rational; 2], Rational)> {
    super::super::orbits::placement::onto(e, &q.map(BigFraction::of), lattice, measure)
        .unwrap()
        .iter()
        .map(|near| {
            (
                [
                    near.point[0].to_rational("test").unwrap(),
                    near.point[1].to_rational("test").unwrap(),
                ],
                near.distance.to_rational("test").unwrap(),
            )
        })
        .collect()
}

#[test]
fn both_translates_of_a_line_halfway_between_them_are_candidates() {
    // The lines x − y = m through the origin: q = (1/2, 0) lies halfway between m = 0 and m = 1,
    // and both feet, (1/4, 1/4) and (3/4, −1/4) ≡ (3/4, 3/4), are candidates at the distance 1/4.
    let lattice = TranslationLattice::full();
    let line = set(&[[1, 1]], [Rational::ZERO; 2], &lattice);
    let candidates = onto(
        &line,
        [r(1, 2), Rational::ZERO],
        &lattice,
        Measure::PerCoordinate,
    );
    assert_eq!(candidates.len(), 2);
    for (_, d) in &candidates {
        assert_eq!(*d, r(1, 4));
    }
    let points: Vec<[Rational; 2]> = candidates.iter().map(|c| c.0).collect();
    assert!(points.contains(&[r(1, 4), r(1, 4)]), "{points:?}");
    assert!(points.contains(&[r(3, 4), r(3, 4)]), "{points:?}");
}

#[test]
fn a_very_oblique_basis_gives_the_nearest_twofold_point_found_by_brute_force() {
    // p2 in the basis a = (1, 0), b = (7.3, 0.2): the reduced basis is far from (a, b), and the
    // nearest twofold point of each class lies many translates away in its coordinates.
    let p2 = PlaneGroup::P2.standard_setting();
    let m = [[1.0, 7.3], [0.0, 0.2]];
    let lattice = LatticeBasis::new(Matrix::new(m)).unwrap();
    let q = [0.37, 0.81];
    let found = p2
        .wyckoff_distances_with(
            Vector::new(q),
            WyckoffDistanceOptions::default().lattice_basis(lattice),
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
fn a_basis_of_fibonacci_shears_is_reduced_in_integers_without_growth() {
    // b = F(n)·a′ + …: the reduction takes about n steps; on an integer metric the numbers do not
    // grow from step to step, whatever the scale of the cell. At n = 25 the area over ab is about
    // 2.5·10⁻⁶, above the bound 10⁻⁶ of a degenerate basis; at n = 27 it is below.
    let p2 = PlaneGroup::P2.standard_setting();
    let (mut f0, mut f1) = (0.0_f64, 1.0_f64);
    for _ in 0..25 {
        (f0, f1) = (f1, f0 + f1);
    }
    for x in [0.1, 3.3e-300, 1.7e-310] {
        let m = [
            [x * f1, x * (f1 + f0)],
            [x * f0 * 1.000_000_1, x * f1 + 0.7 * x],
        ];
        let lattice = LatticeBasis::new(Matrix::new(m)).unwrap();
        let start = std::time::Instant::now();
        let found = p2
            .wyckoff_distances_with(
                Vector::new([0.37, 0.81]),
                WyckoffDistanceOptions::default().lattice_basis(lattice),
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
fn a_basis_is_refused_exactly_where_an_operation_leaves_the_bravais_group() {
    // p4mm in a cell of edges 1 and 1 + 10⁻⁴: the fourfold rotation deviates by (1 + 10⁻⁴)² − 1.
    let p4mm = PlaneGroup::P4mm.standard_setting();
    let lattice = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.0 + 1e-4]])).unwrap();
    let deviation = (1.0_f64 + 1e-4).powi(2) - 1.0;
    let point_ops: Vec<crate::op::PointOp<2>> = p4mm
        .operations()
        .iter()
        .map(|op| crate::op::PointOp::new(*op.linear_part(), (), crate::op::NonMagnetic).unwrap())
        .collect();
    for tolerance in [deviation * 0.999, deviation * 1.001, 1e-5, 1e-3] {
        let t = Tolerance::<MetricTensors>::new(tolerance).unwrap();
        let kept = lattice
            .operations_in_bravais_group_with(&point_ops, t)
            .unwrap();
        let options = WyckoffDistanceOptions::default()
            .lattice_basis(lattice)
            .tolerance(t);
        let result = p4mm.wyckoff_distances_with(Vector::new([0.1, 0.2]), options);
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
    group.standard_setting()
}

fn letter_of<const N: usize, P, D>(
    found: &[WyckoffDistance<N, P, D>],
    letter: char,
) -> &WyckoffDistance<N, P, D> {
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
    let big = Rational::try_from(i64::MAX).unwrap();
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
    let basis = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap();
    let options = WyckoffDistanceOptions::default().lattice_basis(basis);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for point in [Vector::new([bad, 0.0]), Vector::new([0.0, bad])] {
            assert!(matches!(
                p2mm.wyckoff_distances(point),
                Err(Error::NotFinite { .. })
            ));
            assert!(matches!(
                p2mm.wyckoff_distances_with(point, options),
                Err(Error::NotFinite { .. })
            ));
        }
    }
}

#[test]
fn a_frieze_distance_or_nearest_point_beyond_the_range_of_doubles_is_refused() {
    // p211 with b of 10¹⁰: a point at y = 10³⁰⁰ is 10³¹⁰ from the twofold points.
    let p211 = frieze(FriezeGroup::P211);
    let long = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1e10]])).unwrap();
    let found = p211.wyckoff_distances_with(
        Vector::new([0.1, 1e300]),
        WyckoffDistanceOptions::default().lattice_basis(long),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // p11m with b of 10⁻¹⁰: a point at y = 5·10⁻³²⁴ is 5·10⁻³³⁴ from the mirror line, not zero,
    // which no double holds.
    let p11m = frieze(FriezeGroup::P11m);
    let short = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1e-10]])).unwrap();
    let found = p11m.wyckoff_distances_with(
        Vector::new([0.1, 5e-324]),
        WyckoffDistanceOptions::default().lattice_basis(short),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // p1m1 with a = (10³⁰⁰, 0) and b = (10⁻³⁰⁹, 10⁻³⁰⁰), a ⟂ b within the tolerance (the mirror
    // deviates by 2·10⁻⁹): the foot of the perpendicular onto the mirror line 0,y lies about
    // 10⁵⁹⁰ along b, beyond the range of a coordinate.
    let p1m1 = frieze(FriezeGroup::P1m1);
    let skew = LatticeBasis::new(Matrix::new([[1e300, 1e-309], [0.0, 1e-300]])).unwrap();
    let found = p1m1.wyckoff_distances_with(
        Vector::new([0.1, 0.0]),
        WyckoffDistanceOptions::default().lattice_basis(skew),
    );
    assert!(matches!(found, Err(Error::OutOfRange { .. })), "{found:?}");
    // The same edges at right angles put the foot at y = 0, 10²⁹⁹ away.
    let rectangular = LatticeBasis::new(Matrix::new([[1e300, 0.0], [0.0, 1e-300]])).unwrap();
    let found = p1m1
        .wyckoff_distances_with(
            Vector::new([0.1, 0.0]),
            WyckoffDistanceOptions::default().lattice_basis(rectangular),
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
fn of_points_of_a_position_equally_near_per_coordinate_the_euclidean_nearer_is_named() {
    // p2mg 2a (ITC Vol. E, 2nd ed. (2010), p. 38), its two printed points 0,0 and 1/2,0. From
    // 2/5,7/3 both are 7/3 away per coordinate (along b); along a 1/10 to the second and 2/5 to
    // the first, so the second is named.
    let printed = crate::tests::frieze_groups()
        .into_iter()
        .find(|g| g.symbol == "p2mg")
        .unwrap();
    let points: Vec<Vector<Rational, 2>> = printed
        .positions
        .iter()
        .find(|p| p.letter == 'a')
        .unwrap()
        .coordinates
        .iter()
        .map(|c| c.parse::<Coordinates<2>>().unwrap().constant)
        .collect();
    let p2mg = frieze(FriezeGroup::P2mg);
    let found = p2mg
        .wyckoff_distances(Vector::new([r(2, 5), r(7, 3)]))
        .unwrap();
    let a = found.iter().find(|d| d.position.letter() == 'a').unwrap();
    assert_eq!(a.distance, r(7, 3));
    assert_eq!(a.point, points[1]);
}

#[test]
fn frieze_cells_of_edges_near_either_end_of_the_range_give_finite_distances() {
    let p2mg = frieze(FriezeGroup::P2mg);
    let point = Vector::new([0.3, 0.1]);
    let unit = p2mg
        .wyckoff_distances_with(
            point,
            WyckoffDistanceOptions::default()
                .lattice_basis(LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 1.0]])).unwrap()),
        )
        .unwrap();
    for scale in [1e200, 1e-200, 2f64.powi(-1000)] {
        let lattice = LatticeBasis::new(Matrix::new([[scale, 0.0], [0.0, scale]])).unwrap();
        let found = p2mg
            .wyckoff_distances_with(
                point,
                WyckoffDistanceOptions::default().lattice_basis(lattice),
            )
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
    let uneven = LatticeBasis::new(Matrix::new([[1e308, 0.0], [0.0, 5e-324]])).unwrap();
    let found = p2mg
        .wyckoff_distances_with(
            point,
            WyckoffDistanceOptions::default().lattice_basis(uneven),
        )
        .unwrap();
    for (letter, expected) in [('b', 0.05e308), ('a', 0.2e308)] {
        let d = letter_of(&found, letter).distance;
        assert!((d - expected).abs() <= 1e-15 * expected, "{letter}: {d}");
    }
}

#[test]
fn a_frieze_basis_is_refused_exactly_where_an_operation_leaves_the_bravais_group() {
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
            let lattice = LatticeBasis::new(Matrix::new([[1.0, delta], [0.0, 1.0]])).unwrap();
            for tolerance in [
                5e-324,
                f64::MIN_POSITIVE,
                delta * 1.999,
                delta * 2.001,
                1e-5,
                0.5,
            ] {
                let t = Tolerance::<MetricTensors>::new(tolerance).unwrap();
                let kept = lattice
                    .operations_in_bravais_group_with(&point_ops, t)
                    .unwrap();
                let options = WyckoffDistanceOptions::default()
                    .lattice_basis(lattice)
                    .tolerance(t);
                let result = setting.wyckoff_distances_with(Vector::new([0.1, 0.2]), options);
                let label = format!("{group:?} {delta:e} {tolerance:e}");
                if kept.len() == point_ops.len() {
                    assert!(result.is_ok(), "{label}");
                    assert!(tolerance > 2.0 * delta, "{label}");
                } else {
                    let Err(Error::MetricNotKept {
                        index, deviation, ..
                    }) = result
                    else {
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
        let rectangular = LatticeBasis::new(Matrix::new([[1.0, 0.0], [0.0, 3.0]])).unwrap();
        let options = WyckoffDistanceOptions::default()
            .lattice_basis(rectangular)
            .tolerance(Tolerance::<MetricTensors>::new(5e-324).unwrap());
        assert!(
            setting
                .wyckoff_distances_with(Vector::new([0.1, 0.2]), options)
                .is_ok()
        );
    }
}

#[test]
fn both_translates_along_a_of_a_frieze_line_halfway_between_them_are_candidates() {
    let (zero, half, y) = (Rational::ZERO, r(1, 2), r(7, 3));
    let lattice = FriezeGroup::lattice();
    // The lines x = m: q = (1/2, 7/3) lies halfway between m = 0 and m = 1; both feet keep y,
    // (0, 7/3) and (1, 7/3) ≡ (0, 7/3).
    let lines = set(&[[0, 1]], [zero, zero], &lattice);
    let candidates = onto(&lines, [half, y], &lattice, Measure::PerCoordinate);
    assert_eq!(candidates, [([zero, y], half), ([zero, y], half)]);
    // The line y = 0 alone: q = (1/2, 7/3) is 7/3 from it, not 1/3 from a translate y = 2.
    let line = set(&[[1, 0]], [zero, zero], &lattice);
    let candidates = onto(&line, [half, y], &lattice, Measure::PerCoordinate);
    assert_eq!(candidates, [([half, zero], y)]);
    // A point x + k·a in an oblique metric: the translates nearest to q by the least of the
    // quadratic, both where it lies halfway. G = [[4, 2], [2, 5]]: for r = (0, 1/2) the least
    // lies at k = 1/4, so k = 0; for r = (1/4, 1/2) at k = 1/2, both 0 and 1.
    let g = [
        [BigFraction::of(r(4, 1)), BigFraction::of(r(2, 1))],
        [BigFraction::of(r(2, 1)), BigFraction::of(r(5, 1))],
    ];
    let origin = set(&[], [zero, zero], &lattice);
    // (0, 1/2)·G·(0, 1/2) = 5/4.
    let one = onto(&origin, [zero, half], &lattice, Measure::Metric(&g));
    assert_eq!(one, [([zero, zero], r(5, 4))]);
    // (1/4, 1/2) and (−3/4, 1/2): 1/4 + 1/2 + 5/4 = 2 and 9/4 − 3/2 + 5/4 = 2; both translates
    // are the origin modulo ℤa.
    let two = onto(&origin, [r(1, 4), half], &lattice, Measure::Metric(&g));
    assert_eq!(two, [([zero, zero], r(2, 1)), ([zero, zero], r(2, 1))]);
}

#[test]
fn the_distances_of_a_line_group_are_those_to_its_reflection_points() {
    // pm (Litvin (2007), Table 3 - 1D): a 0, b 1/2, c the general position x, −x. The point 0.8
    // is 1/5 from 0 (the translate 1) and 3/10 from 1/2.
    use crate::catalogue::LineGroup;
    let k = LineGroup::ALL
        .iter()
        .position(|&g| g == LineGroup::Pm)
        .unwrap();
    let printed = &crate::analysis::wyckoff::tests::printed_line_group_positions()[k];
    let point_of = |letter: char| {
        let (_, _, _, coordinates) = printed.iter().find(|row| row.1 == letter).unwrap();
        Vector::new([coordinates[0].parse::<Rational>().unwrap()])
    };
    let pm = LineGroup::Pm.standard_setting();
    let found = pm.wyckoff_distances(Vector::new([r(4, 5)])).unwrap();
    assert_eq!(letter_of(&found, 'a').distance, r(1, 5));
    assert_eq!(letter_of(&found, 'a').point, point_of('a'));
    assert_eq!(letter_of(&found, 'b').distance, r(3, 10));
    assert_eq!(letter_of(&found, 'b').point, point_of('b'));
    assert_eq!(letter_of(&found, 'c').distance, Rational::ZERO);
    // In a basis of length 3 the distances are three times as long.
    let options = WyckoffDistanceOptions::default()
        .lattice_basis(LatticeBasis::new(Matrix::new([[3.0]])).unwrap());
    let found = pm
        .wyckoff_distances_with(Vector::new([0.8]), options)
        .unwrap();
    assert!((letter_of(&found, 'a').distance - 0.6).abs() < 1e-15);
    assert!((letter_of(&found, 'b').distance - 0.9).abs() < 1e-15);
}

/// Per coordinate, the distance of q to x modulo ℤ³: the largest distance of a coordinate
/// difference to the nearest integer.
fn per_coordinate_modulo(q: &Vector<Rational, 3>, x: &Vector<Rational, 3>) -> Rational {
    (0..3)
        .map(|i| {
            let f = q[i].checked_sub(x[i]).unwrap().fract();
            f.min(Rational::ONE.checked_sub(f).unwrap())
        })
        .max()
        .unwrap()
}

/// The index of the position whose orbit holds the flat of printed first coordinates: the
/// settings of the space groups here carry no convention data, so that their letters are those
/// of the order of the crate, not ITA's.
fn printed_position(
    of: Of<3, crate::op::NonMagnetic, Vector<Rational, 3>>,
    c: &Coordinates<3>,
) -> usize {
    let point = crate::math::exact::components(c.constant.components());
    let set = FixedSet::new(
        &flat(&point, &directions(c), "test").unwrap(),
        of.translations(),
    )
    .unwrap();
    crate::analysis::wyckoff::position_of(of.wyckoff_positions(), &set)
}

#[test]
fn the_distances_to_the_positions_of_four_space_groups_are_those_a_search_of_their_printed_points_finds()
 {
    // ITA 2006, Part 7, pp. 299, 469, 601, 717. A point position: the least distance per
    // coordinate modulo ℤ³ over the images of its printed point under the operations, the
    // centred ones included. A line or plane position: no point of its printed first coordinates
    // on a grid of its parameters, nor of their images, is nearer, and the nearest point found
    // lies in the position or a more special one, at the distance found.
    use crate::analysis::orbits::points::tests::space_group_settings;
    let q = Vector::new([r(2, 7), r(5, 11), r(3, 13)]);
    let exact = q.components().map(BigFraction::of);
    for (name, of, printed) in space_group_settings() {
        let found = super::distances(of, &exact, Measure::PerCoordinate).unwrap();
        let positions = of.wyckoff_positions();
        let image = |op: &crate::op::AffineOp<3>, x: &Vector<Rational, 3>| op.point(*x).unwrap();
        for (label, _, coordinates) in printed {
            let c: Coordinates<3> = coordinates[0].parse().unwrap();
            let index = printed_position(of, &c);
            let d = found[index].distance.to_rational("test").unwrap();
            if c.linear == Matrix::zero() {
                let least = of
                    .operations()
                    .iter()
                    .map(|op| per_coordinate_modulo(&q, &image(op, &c.constant)))
                    .min()
                    .unwrap();
                assert_eq!(d, least, "{name} {label}");
                continue;
            }
            for i in -20..=20 {
                for j in -20..=20 {
                    let t = [r(i, 20), r(j, 20), r(i + j, 40)];
                    let x = Vector::new(std::array::from_fn(|k| {
                        (0..3).fold(c.constant[k], |s, m| {
                            s.checked_add(
                                Rational::try_from(c.linear.rows()[k][m])
                                    .unwrap()
                                    .checked_mul(t[m])
                                    .unwrap(),
                            )
                            .unwrap()
                        })
                    }));
                    for op in of.operations() {
                        assert!(
                            per_coordinate_modulo(&q, &image(op, &x)) >= d,
                            "{name} {label}"
                        );
                    }
                }
            }
            let point = Vector::new(
                found[index]
                    .point
                    .each_ref()
                    .map(|x| x.to_rational("test").unwrap()),
            );
            assert_eq!(per_coordinate_modulo(&q, &point), d, "{name} {label}");
            let at = of.wyckoff_positions()
                [point.locate(of, Tolerance::default()).unwrap().position]
                .multiplicity();
            assert!(at <= positions[index].multiplicity(), "{name} {label}");
        }
    }
}

#[test]
fn euclidean_distances_to_the_point_positions_of_four_space_groups_are_those_of_their_geometry() {
    // ITA 2006, Part 7, pp. 299, 469, 601, 717, in an orthorhombic, tetragonal, hexagonal or
    // cubic cell, the first one the group keeps: the distance to a point position is the least
    // Cartesian distance to an image of its printed point and its lattice translates.
    use crate::analysis::orbits::points::tests::space_group_settings;
    let s3 = 3f64.sqrt();
    let cells = [
        [[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 5.0]],
        [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]],
        [[2.0, -1.0, 0.0], [0.0, s3, 0.0], [0.0, 0.0, 3.0]],
        [[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]],
    ];
    let p = Vector::new([0.29, 0.43, 0.21]);
    for (name, of, printed) in space_group_settings() {
        let (cell, found) = cells
            .iter()
            .find_map(|m| {
                let options = WyckoffDistanceOptions::default()
                    .lattice_basis(LatticeBasis::new(Matrix::new(*m)).unwrap());
                super::distances_with(of, p, &options).ok().map(|f| (*m, f))
            })
            .unwrap();
        for (label, _, coordinates) in printed {
            let c: Coordinates<3> = coordinates[0].parse().unwrap();
            if c.linear != Matrix::zero() {
                continue;
            }
            let found = &found[printed_position(of, &c)];
            let mut least = f64::INFINITY;
            for op in of.operations() {
                let x = op.point(c.constant).unwrap();
                for l in 0..27 {
                    let shift = [l % 3 - 1, l / 3 % 3 - 1, l / 9 - 1];
                    let delta: [f64; 3] = std::array::from_fn(|k| {
                        let s = f64::from(shift[k]);
                        p[k] - x[k].fract().to_f64() - s
                    });
                    let cartesian: [f64; 3] =
                        std::array::from_fn(|k| (0..3).map(|m| cell[k][m] * delta[m]).sum());
                    least = least.min(cartesian.iter().map(|v| v * v).sum::<f64>().sqrt());
                }
            }
            assert!(
                (found.distance - least).abs() < 1e-12,
                "{name} {label}: {} {least}",
                found.distance
            );
        }
    }
}

/// The distance per coordinate and the nearest point of each position of a setting of a point
/// group, by its site-symmetry symbol.
fn by_symbol<K, const N: usize>(
    s: Setting<K>,
    q: [Rational; N],
) -> Vec<(String, Rational, Vector<Rational, N>)>
where
    K: crate::catalogue::CatalogueKey + crate::catalogue::sealed::Operations,
    K::Operation:
        crate::analysis::orbits::points::PointsOf<K, N, TimeReversal = crate::op::NonMagnetic>,
{
    s.wyckoff_distances(Vector::new(q))
        .unwrap()
        .into_iter()
        .map(|d| {
            (
                d.position.site_symmetry_symbol().to_string(),
                d.distance,
                d.point,
            )
        })
        .collect()
}

#[test]
fn the_distances_to_the_positions_of_a_point_group_are_those_to_its_subspaces() {
    use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
    // A point group takes no point modulo a lattice: the distance to the origin o is the largest
    // coordinate, to a line or a plane through it the largest amount a coordinate moves onto it.
    let zero = Rational::ZERO;
    // m (x ↦ −x): 3/10 from the origin.
    let m = by_symbol(LinePointGroup::M.standard_setting(), [r(3, 10)]);
    assert_eq!(
        m,
        [
            ("1".into(), zero, Vector::new([r(3, 10)])),
            ("m".into(), r(3, 10), Vector::new([zero])),
        ]
    );
    // 4mm at 1/10,1/3: the line x,x 7/60 away at 13/60,13/60, the line 0,y 1/10 away.
    let p = by_symbol(
        PlanePointGroup::_4Mm.standard_setting(),
        [r(1, 10), r(1, 3)],
    );
    assert_eq!(
        p,
        [
            ("1".into(), zero, Vector::new([r(1, 10), r(1, 3)])),
            ("..m".into(), r(7, 60), Vector::new([r(13, 60), r(13, 60)])),
            (".m.".into(), r(1, 10), Vector::new([zero, r(1, 3)])),
            ("4mm".into(), r(1, 3), Vector::new([zero, zero])),
        ]
    );
    // mmm at 1/10,1/5,1/3: each plane the coordinate it fixes away, each axis the larger of the
    // two it fixes, the origin the largest.
    let q = [r(1, 10), r(1, 5), r(1, 3)];
    let mmm = by_symbol(CrystalClass::Mmm.standard_setting(), q);
    let expected = [
        ("1", zero, q),
        ("..m", r(1, 3), [q[0], q[1], zero]),
        (".m.", r(1, 5), [q[0], zero, q[2]]),
        ("m..", r(1, 10), [zero, q[1], q[2]]),
        ("mm2", r(1, 5), [zero, zero, q[2]]),
        ("m2m", r(1, 3), [zero, q[1], zero]),
        ("2mm", r(1, 3), [q[0], zero, zero]),
        ("mmm", r(1, 3), [zero; 3]),
    ];
    let expected: Vec<(String, Rational, Vector<Rational, 3>)> = expected
        .into_iter()
        .map(|(s, d, p)| (s.to_string(), d, Vector::new(p)))
        .collect();
    assert_eq!(mmm, expected);
}

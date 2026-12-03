use super::WyckoffDistanceOptions;
use crate::catalogue::{CatalogueKey, PlaneGroup};
use crate::error::Error;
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
    // The general position holds the point; a twofold point lies within half a short edge along
    // a and 0.2·b … of it: each distance is finite and below |b|.
    assert_eq!(found[0].distance, 0.0);
    for d in &found[1..] {
        assert!(d.distance > 0.0 && d.distance < 1.5e6, "{d:?}");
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

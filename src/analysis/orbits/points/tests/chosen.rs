//! A point in floating point set onto a symmetry element is decided on the point in lowest terms,
//! and its Wyckoff position is that of the fixed set chosen: both give what the point as computed
//! and the position solved from its site symmetry give, on every setting of every family with
//! points and on four space groups, where the point in lowest terms fits in rationals and where it
//! does not.

use super::super::super::caller::{Found, exactly_at, orbit};
use super::super::super::placement::{choose, located_f64, place, to_f64};
use super::super::*;
use super::space_group_settings;
use crate::catalogue::sealed::Operations;
use crate::catalogue::{
    CrystalClass, FriezeGroup, LineGroup, LinePointGroup, MagneticPointGroup, PlaneGroup,
    PlanePointGroup,
};
use crate::math::exact::to_rationals;
use std::cmp::Ordering;

/// [`check_all`] on the settings of every group of a family.
fn check_family<K, const N: usize>() -> usize
where
    K: CatalogueKey + Operations,
    K::Operation: PointsOf<K, N>,
    Setting<K>: std::fmt::Display,
{
    let settings: Vec<_> = K::ALL
        .iter()
        .flat_map(|&key| K::settings_of(key))
        .map(|&s| (s.to_string(), <K::Operation as PointsOf<K, N>>::of(s)))
        .collect();
    check_all(&settings)
}

/// Generic values of the parameters of a fixed set.
fn parameters() -> [Rational; 3] {
    [
        Rational::new(1, 7).unwrap(),
        Rational::new(2, 11).unwrap(),
        Rational::new(3, 13).unwrap(),
    ]
}

/// Points in floating point near each fixed set of each position of a setting: the set at generic
/// values of its parameters, moved by less than 10⁻⁶ per coordinate; and a general point.
fn points_near<const N: usize, T, W>(of: Of<N, T, W>) -> Vec<Vector<f64, N>> {
    let s = parameters();
    let moves = [3e-7, -2e-7, 1e-7];
    let general = [0.123, 0.373, 0.623];
    let mut points = vec![Vector::new(std::array::from_fn(|i| general[i]))];
    for (_, set, _) in fixed_sets(of.wyckoff_positions()) {
        let mut x: [Rational; N] = *set.constant().components();
        for (d, s) in set.directions().iter().zip(s) {
            for (c, &dc) in x.iter_mut().zip(d) {
                *c = c
                    .checked_add(Rational::try_from(dc).unwrap().checked_mul(s).unwrap())
                    .unwrap();
            }
        }
        points.push(Vector::new(std::array::from_fn(|i| {
            x[i].to_f64() + moves[i]
        })));
    }
    points
}

/// Whether two exact points are equal in value.
fn equal<const N: usize>(a: &[BigFraction; N], b: &[BigFraction; N]) -> bool {
    a.iter()
        .zip(b)
        .all(|(x, y)| x.cmp_value(y) == Ordering::Equal)
}

/// Checks a point in a setting: the site symmetry decided on the point in lowest terms against
/// the one decided on the point as computed, with the point written and the orbit; and the
/// position of the fixed set chosen against the position solved from the site symmetry. Returns
/// whether the point was set onto an element and whether it fits in rationals in lowest terms.
fn check<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    name: &str,
    of: Of<N, T, W>,
    p: Vector<f64, N>,
    tolerance: Tolerance<Points>,
) -> (bool, bool) {
    let (ops, lattice) = (of.operations(), of.translations());
    let (found, chosen) = place(ops, candidates(of), &p, tolerance, lattice).unwrap();
    let solved = position(of, &found.operations, &found.translations).unwrap();
    assert_eq!(chosen.unwrap_or(0), solved, "{name} {p:?}");
    assert_eq!(p.locate(of, tolerance).unwrap().position, solved);
    let (order, on, _) = choose(candidates(of), &p, tolerance, lattice).unwrap();
    if order == 1 {
        return (false, true);
    }
    let general: Found<N> = exactly_at(ops, on.clone(), lattice).unwrap();
    assert!(equal(&found.point, &general.point), "{name} {p:?}");
    assert_eq!(found.operations, general.operations, "{name} {p:?}");
    assert_eq!(found.translations, general.translations, "{name} {p:?}");
    let as_f64 = |x: &[BigFraction; N]| to_f64(x, lattice, "test");
    let orbits = [&found, &general].map(|f| orbit(ops, of.group(), lattice, f, as_f64).unwrap());
    assert_eq!(orbits[0], orbits[1], "{name} {p:?}");
    let fits = to_rationals(&found.point, "test").is_ok();
    let written = located_f64(ops, found, lattice).unwrap();
    let written_general = located_f64(ops, general, lattice).unwrap();
    assert_eq!(written.point, written_general.point, "{name} {p:?}");
    assert_eq!(written.translations, written_general.translations);
    (true, fits)
}

/// Checks the points near the fixed sets of every setting, at the default tolerance and at one
/// large enough that a point may be set onto a more special set than the one it is near. Returns
/// the number of points set onto an element.
fn check_all<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    settings: &[(String, Of<N, T, W>)],
) -> usize {
    let mut special = 0;
    for (name, of) in settings {
        for p in points_near(*of) {
            for tolerance in [Tolerance::default(), Tolerance::new(0.05).unwrap()] {
                let (on, fits) = check(name, *of, p, tolerance);
                assert!(fits, "{name} {p:?}");
                special += usize::from(on);
            }
        }
    }
    special
}

#[test]
fn the_position_of_the_set_chosen_is_the_position_solved_on_every_setting() {
    let counts = [
        check_family::<LinePointGroup, 1>(),
        check_family::<PlanePointGroup, 2>(),
        check_family::<CrystalClass, 3>(),
        check_family::<MagneticPointGroup, 3>(),
        check_family::<LineGroup, 1>(),
        check_family::<FriezeGroup, 2>(),
        check_family::<PlaneGroup, 2>(),
        check_all(
            &space_group_settings()
                .into_iter()
                .map(|(name, of, _)| (name, of))
                .collect::<Vec<_>>(),
        ),
    ];
    // Every family has points set onto an element, where the point in lowest terms is decided.
    assert!(counts.iter().all(|&n| n > 0), "{counts:?}");
}

#[test]
fn a_point_set_onto_an_element_is_decided_alike_where_it_does_not_fit_in_rationals() {
    // Each point lies on a mirror within the default tolerance and keeps a coordinate along it
    // whose lowest terms do not fit in rationals: 10⁻⁵ has the denominator 2⁶⁹ and 10⁻³⁰ the
    // denominator 2¹⁵², beyond the 128 bits of the small form of the exact integers; 10³⁰ is an
    // integer beyond 2⁶³ and 10⁴⁰ one beyond 2¹²⁷ along a direction without translations. Beside
    // them, points whose lowest terms fit: 1/3 and 2/3 as written in floating point, and 0.3 with
    // the denominator 2⁵⁴.
    let tolerance = Tolerance::default();
    let cases = |fits: bool| -> Vec<(bool, bool)> {
        let p2mm = <AffineOp<2> as PointsOf<_, 2>>::of(PlaneGroup::P2mm.standard_setting());
        let p6mm = <AffineOp<2> as PointsOf<_, 2>>::of(PlaneGroup::P6mm.standard_setting());
        let p1m1 = <AffineOp<2> as PointsOf<_, 2>>::of(FriezeGroup::P1m1.standard_setting());
        let mmm = <PointOp<3> as PointsOf<_, 3>>::of(CrystalClass::Mmm.standard_setting());
        if fits {
            vec![
                check("p2mm", p2mm, Vector::new([1e-7, 0.3]), tolerance),
                check("p6mm", p6mm, Vector::new([1.0 / 3.0, 2.0 / 3.0]), tolerance),
                check("p6mm", p6mm, Vector::new([0.3, 1e-9]), tolerance),
                check("p1m1", p1m1, Vector::new([1e-7, 0.3]), tolerance),
                check("mmm", mmm, Vector::new([1e-7, 0.3, 0.6]), tolerance),
            ]
        } else {
            vec![
                check("p2mm", p2mm, Vector::new([1e-7, 1e-5]), tolerance),
                check("p6mm", p6mm, Vector::new([1e-5, 1e-9]), tolerance),
                check("p1m1", p1m1, Vector::new([1e-7, 1e30]), tolerance),
                check("mmm", mmm, Vector::new([1e-7, 1e30, 0.3]), tolerance),
                check("p1m1", p1m1, Vector::new([1e-7, 1e-30]), tolerance),
                check("mmm", mmm, Vector::new([1e-7, 1e40, 0.3]), tolerance),
            ]
        }
    };
    for fits in [true, false] {
        for (i, result) in cases(fits).into_iter().enumerate() {
            assert_eq!(result, (true, fits), "case {i} of fits = {fits}");
        }
    }
}

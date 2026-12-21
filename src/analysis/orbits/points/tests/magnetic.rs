//! The site symmetry and orbit of a point under a magnetic group, decided by the engine of points
//! on the operations of the group, against their definition: the operations (W, θ) with W·x = x,
//! with or without time reversal, and the images W·x with the operations that give each. In three
//! dimensions on every setting of every magnetic point group; in one and two dimensions on the
//! magnetic superfamilies of the point groups, built as test data.

use super::super::*;
use crate::analysis::OrbitEntry;
use crate::analysis::wyckoff::point::Family;
use crate::catalogue::{CatalogueKey, LinePointGroup, MagneticPointGroup, PlanePointGroup};
use crate::error::Error;
use crate::group::magnetic::{Member, generators};
use crate::group::{Group, PointLaw};
use crate::math::{Matrix, Rational};

/// A point in the general position of every setting of every point group of one, two and three
/// dimensions, its first N coordinates taken.
const GENERAL: [i64; 3] = [1, 3, 5];

/// Points of special and general positions: the origin, points on the axes, on the diagonals of
/// the cubic, tetragonal and hexagonal cells, the point 1,2,3 on the mirror x,2x,z of the
/// hexagonal settings, and the point [`GENERAL`], each also scaled by 1/3.
fn points<const N: usize>() -> Vec<Vector<Rational, N>> {
    let rows: &[[i64; 3]] = &[
        [0, 0, 0],
        [1, 0, 0],
        [0, 1, 0],
        [0, 0, 1],
        [1, 1, 0],
        [1, -1, 0],
        [2, 1, 0],
        [1, 2, 0],
        [1, 0, 1],
        [1, 1, 1],
        [1, 1, 2],
        [1, 2, 3],
        GENERAL,
    ];
    let mut points = Vec::new();
    for row in rows {
        for scale in [1, 3] {
            let point = Vector::new(std::array::from_fn(|i| {
                Rational::new(row[i], scale).unwrap()
            }));
            if !points.contains(&point) {
                points.push(point);
            }
        }
    }
    points
}

/// Checks a site symmetry and an orbit of `x` under the operations of a magnetic point group
/// against their definition.
fn check<const N: usize>(
    operations: &[PointOp<N, Magnetic>],
    x: Vector<Rational, N>,
    site: &SiteSymmetry<Vector<Rational, N>, PointOp<N, Magnetic>>,
    orbit: &[OrbitEntry<Vector<Rational, N>>],
) {
    let image = |k: usize| operations[k].point(x).unwrap();
    let fixing: Vec<usize> = (0..operations.len()).filter(|&k| image(k) == x).collect();
    assert_eq!(site.site, x);
    assert_eq!(site.operations, fixing, "{x:?}");
    assert_eq!(site.translations.len(), site.operations.len());
    assert!(site.translations.iter().all(|t| *t == Vector::zero()));
    assert_eq!(site.multiplicity * fixing.len(), operations.len());
    let identity = Matrix::identity();
    assert_eq!(
        site.is_general,
        fixing
            .iter()
            .all(|&k| *operations[k].linear_part() == identity)
    );
    assert_eq!(orbit.len(), site.multiplicity, "{x:?}");
    assert_eq!(orbit[0].image, x);
    let mut covered: Vec<usize> = Vec::new();
    for entry in orbit {
        let giving: Vec<usize> = (0..operations.len())
            .filter(|&k| image(k) == entry.image)
            .collect();
        assert_eq!(entry.operations, giving, "{x:?}");
        covered.extend(&giving);
    }
    covered.sort_unstable();
    assert_eq!(covered, (0..operations.len()).collect::<Vec<_>>());
    assert!(
        orbit
            .windows(2)
            .all(|w| w[0].operations[0] < w[1].operations[0])
    );
}

#[test]
fn every_magnetic_point_group_answers_the_points_by_their_definition() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            for x in points::<3>() {
                let site = setting.site_symmetry(x).unwrap();
                let orbit = setting.orbit(x).unwrap();
                check(setting.operations(), x, &site, &orbit);
            }
            let general = Vector::new(GENERAL.map(|c| Rational::new(c, 1).unwrap()));
            assert!(
                setting.site_symmetry(general).unwrap().is_general,
                "{setting}"
            );
        }
    }
}

#[test]
fn a_point_in_floating_point_is_set_onto_a_site_within_the_tolerance_only() {
    // 4'mm': the point 10⁻⁹ from the fourfold axis lies exactly on the mirror y = 0.
    let setting = "4'mm'"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .standard_setting();
    let near = Vector::new([1e-9, 0.0, 1.0]);
    let on_axis = setting
        .site_symmetry(Vector::new([Rational::ZERO, Rational::ZERO, Rational::ONE]))
        .unwrap();
    let on_mirror = setting
        .site_symmetry(Vector::new([
            Rational::new(1, 1_000_000_000).unwrap(),
            Rational::ZERO,
            Rational::ONE,
        ]))
        .unwrap();
    // Within 10⁻⁸ it is set onto the axis, its orbit one point that every operation gives.
    let wide = Tolerance::<Points>::new(1e-8).unwrap();
    let site = setting.site_symmetry_with(near, wide).unwrap();
    assert_eq!(site.site, Vector::new([0.0, 0.0, 1.0]));
    assert_eq!(site.operations, on_axis.operations);
    assert_eq!(site.multiplicity, 1);
    let orbit = setting.orbit_with(near, wide).unwrap();
    assert_eq!(orbit.len(), 1);
    assert_eq!(orbit[0].operations, (0..8).collect::<Vec<_>>());
    // Within 10⁻¹⁰ it stays on the mirror: four images, each given by two operations.
    let narrow = Tolerance::<Points>::new(1e-10).unwrap();
    let site = setting.site_symmetry_with(near, narrow).unwrap();
    assert_eq!(site.site, near);
    assert_eq!(site.operations, on_mirror.operations);
    assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    let orbit = setting.orbit_with(near, narrow).unwrap();
    assert_eq!(orbit.len(), 4);
    assert!(orbit.iter().all(|entry| entry.operations.len() == 2));
    let mut covered: Vec<usize> = orbit.iter().flat_map(|e| e.operations.clone()).collect();
    covered.sort_unstable();
    assert_eq!(covered, (0..8).collect::<Vec<_>>());
}

#[test]
fn a_point_in_floating_point_under_a_grey_group_is_fixed_with_and_without_time_reversal() {
    let setting = "4mm1'"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .standard_setting();
    let operations = setting.operations();
    // A general point: fixed by 1 and 1', in the general position, its orbit eight pairs.
    let general = setting.site_symmetry(Vector::new([0.1, 0.3, 0.5])).unwrap();
    assert_eq!(general.operations.len(), 2);
    assert!(
        general
            .operations
            .iter()
            .any(|&k| operations[k].has_time_reversal())
    );
    assert!(general.is_general);
    assert_eq!(general.multiplicity, 8);
    let orbit = setting.orbit(Vector::new([0.1, 0.3, 0.5])).unwrap();
    assert_eq!(orbit.len(), 8);
    // 10⁻⁹ from the fourfold axis: set onto it, fixed by all sixteen operations.
    let site = setting
        .site_symmetry(Vector::new([1e-9, -1e-9, 0.5]))
        .unwrap();
    assert_eq!(site.site, Vector::new([0.0, 0.0, 0.5]));
    assert_eq!(site.operations, (0..16).collect::<Vec<_>>());
    assert!(!site.is_general);
}

#[test]
fn a_coordinate_that_is_not_finite_is_refused() {
    let setting = "4'/m"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .standard_setting();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let point = Vector::new([0.0, bad, 0.5]);
        assert!(matches!(
            setting.site_symmetry(point),
            Err(Error::NotFinite { .. })
        ));
        assert!(matches!(setting.orbit(point), Err(Error::NotFinite { .. })));
    }
}

/// Checks that the site symmetry of a magnetic group is the preimage of that of F under the map
/// onto F, with the multiplicity and the general position of F.
fn check_preimage(
    correspondence: &[usize],
    magnetic: &SiteSymmetry<impl Site + std::fmt::Debug, impl Sized>,
    family: &SiteSymmetry<impl Site, impl Sized>,
    what: &str,
) {
    let preimage: Vec<usize> = (0..correspondence.len())
        .filter(|&k| family.operations.contains(&correspondence[k]))
        .collect();
    assert_eq!(magnetic.operations, preimage, "{what}");
    assert_eq!(magnetic.multiplicity, family.multiplicity, "{what}");
    assert_eq!(magnetic.is_general, family.is_general, "{what}");
}

#[test]
fn the_site_symmetry_of_a_magnetic_group_is_the_preimage_of_that_of_its_family_group_map() {
    // Consistency: time reversal moves no point, so the operations of the magnetic group that fix
    // a point are those mapped onto the operations of F that fix it, exactly and in floating
    // point, at the default tolerance and at one below every internal constant.
    let tight = Tolerance::<Points>::new(1e-300).unwrap();
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let map = setting.family_group_map();
            let family = map.setting();
            let correspondence = map.correspondence();
            for x in points::<3>() {
                let what = format!("{setting} {x:?}");
                let exact = setting.site_symmetry(x).unwrap();
                check_preimage(
                    correspondence,
                    &exact,
                    &family.site_symmetry(x).unwrap(),
                    &what,
                );
                let x = x.components().map(Rational::to_f64);
                for shift in [0.0, 1e-12, -3e-11] {
                    let y = Vector::new([x[0] + shift, x[1] - shift, x[2] + shift]);
                    let what = format!("{setting} {y:?}");
                    let near = setting.site_symmetry(y).unwrap();
                    assert_eq!(near.operations, exact.operations, "{what}");
                    assert_eq!(
                        setting.orbit(y).unwrap().len(),
                        exact.multiplicity,
                        "{what}"
                    );
                    let family_near = family.site_symmetry(y).unwrap();
                    assert_eq!(near.site, family_near.site, "{what}");
                    check_preimage(correspondence, &near, &family_near, &what);
                    let at = setting.site_symmetry_with(y, tight).unwrap();
                    let family_at = family.site_symmetry_with(y, tight).unwrap();
                    assert_eq!(at.site, family_at.site, "{what}");
                    check_preimage(correspondence, &at, &family_at, &what);
                }
            }
        }
    }
}

#[test]
fn numbers_at_the_ends_of_the_range_are_answered_as_by_the_family_group_map() {
    let inputs = [
        [1e300, 1e300, 1e300],
        [f64::MAX, 0.0, 0.0],
        [f64::MAX, f64::MAX, -f64::MAX],
        [5e-324, 0.0, 0.0],
        [1e-310, -1e-310, 2e-310],
    ];
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let map = setting.family_group_map();
            let family = map.setting();
            for input in inputs {
                let y = Vector::new(input);
                let what = format!("{setting} {y:?}");
                match (setting.site_symmetry(y), family.site_symmetry(y)) {
                    (Ok(magnetic), Ok(of_family)) => {
                        assert!(magnetic.site.components().iter().all(|c| c.is_finite()));
                        assert_eq!(magnetic.site, of_family.site, "{what}");
                        check_preimage(map.correspondence(), &magnetic, &of_family, &what);
                    }
                    (Err(a), Err(b)) => assert_eq!(
                        std::mem::discriminant(&a),
                        std::mem::discriminant(&b),
                        "{what}"
                    ),
                    (a, b) => panic!("{what}: {a:?} against {b:?}"),
                }
                match (setting.orbit(y), family.orbit(y)) {
                    (Ok(magnetic), Ok(of_family)) => {
                        assert_eq!(magnetic.len(), of_family.len(), "{what}");
                        assert!(
                            magnetic.iter().all(|e| e
                                .image
                                .components()
                                .iter()
                                .all(|c| c.is_finite()))
                        );
                    }
                    (Err(a), Err(b)) => assert_eq!(
                        std::mem::discriminant(&a),
                        std::mem::discriminant(&b),
                        "{what}"
                    ),
                    (a, b) => panic!("{what}: {a:?} against {b:?}"),
                }
            }
        }
    }
}

/// The site symmetry and orbit of the points of every member of the superfamily of each point
/// group of the family `K`, decided by the engine on the operations of the member with the fixed
/// sets of F, against their definition.
fn check_family<const N: usize, K>()
where
    K: Family<N>,
{
    for setting in K::ALL.iter().flat_map(|&key| K::settings_of(key)) {
        let setting: Setting<K> = *setting;
        let order = setting.operations().len();
        let count = setting.generators().len();
        let assignments: Vec<Vec<bool>> = (0_u32..(1 << count))
            .map(|flags| (0..count).map(|i| flags >> i & 1 == 1).collect())
            .collect();
        let members = assignments
            .iter()
            .map(|reversed| Member::BlackWhite(reversed))
            .chain([Member::Grey]);
        for member in members {
            let group = Group::from_generators(
                PointLaw::default(),
                &generators(setting.generators(), member),
                2 * order,
            )
            .unwrap();
            if group.order() != member.order(order) {
                continue;
            }
            let group: &'static Group<PointLaw<N, Magnetic>> = Box::leak(Box::new(group));
            let of = Of {
                operations: group.elements(),
                group,
                lattice: TranslationLattice::ZERO,
                positions: positions_of(setting),
            };
            for x in points::<N>() {
                let site = site_symmetry(of, x.locate(of, Tolerance::default()).unwrap()).unwrap();
                let orbit = x.orbit_in(of, Tolerance::default()).unwrap();
                check(group.elements(), x, &site, &orbit);
            }
            let general = Vector::new(std::array::from_fn(|i| {
                Rational::new(GENERAL[i], 1).unwrap()
            }));
            let located = general.locate(of, Tolerance::default()).unwrap();
            assert!(
                site_symmetry(of, located).unwrap().is_general,
                "{setting:?}"
            );
        }
    }
}

#[test]
fn the_magnetic_point_groups_of_one_dimension_answer_the_points_by_their_definition() {
    check_family::<1, LinePointGroup>();
}

#[test]
fn the_magnetic_point_groups_of_two_dimensions_answer_the_points_by_their_definition() {
    check_family::<2, PlanePointGroup>();
}

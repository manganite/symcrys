//! The site symmetry and orbit of a point under a magnetic group, taken through the map onto its
//! family group, against their definition: the operations (W, θ) with W·x = x, with or without
//! time reversal, and the images W·x with the operations that give each. In three dimensions on
//! every setting of every magnetic point group; in one and two dimensions on the magnetic
//! superfamilies of the point groups, built as test data.

use super::*;
use crate::catalogue::point_group::PointGroupKey;
use crate::catalogue::{CatalogueKey, FamilyGroupMap, LinePointGroup, PlanePointGroup};
use crate::catalogue::{MagneticPointGroup, Setting};
use crate::group::magnetic::{Member, generators};
use crate::group::{Group, PointLaw};
use crate::math::Rational;
use crate::op::PointOp;

/// Points of special and general positions: the origin, points on the axes, on the diagonals of
/// the cubic, tetragonal and hexagonal cells, and a general point, each also scaled by 1/3.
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
    site: &SiteSymmetry<Vector<Rational, N>>,
    orbit: &[OrbitEntry<Vector<Rational, N>>],
) {
    let image = |k: usize| operations[k].point(x).unwrap();
    let fixing: Vec<usize> = (0..operations.len()).filter(|&k| image(k) == x).collect();
    assert_eq!(site.site, x);
    assert_eq!(site.operations, fixing, "{x:?}");
    assert!(site.translations.iter().all(|t| *t == Vector::zero()));
    assert_eq!(site.multiplicity * fixing.len(), operations.len());
    let identity = crate::math::Matrix::identity();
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
        }
    }
}

#[test]
fn a_point_in_floating_point_is_set_onto_the_site_of_the_family_group() {
    // 4'mm': 10⁻⁹ from the fourfold axis, set onto it within the default tolerance.
    let setting = "4'mm'"
        .parse::<MagneticPointGroup>()
        .unwrap()
        .default_setting();
    let exact = setting
        .site_symmetry(Vector::new([Rational::ZERO, Rational::ZERO, Rational::ONE]))
        .unwrap();
    let near = setting
        .site_symmetry(Vector::new([1e-9, 0.0, 1.0]))
        .unwrap();
    assert_eq!(near.site, Vector::new([0.0, 0.0, 1.0]));
    assert_eq!(near.operations, exact.operations);
    assert_eq!(near.multiplicity, 1);
    let orbit = setting
        .orbit_with(Vector::new([1e-9, 0.0, 1.0]), Tolerance::default())
        .unwrap();
    assert_eq!(orbit.len(), 1);
    assert_eq!(orbit[0].operations, (0..8).collect::<Vec<_>>());
}

/// The site symmetry and orbit of the points of the superfamily of each point group of the family
/// `K`, taken through the map onto F, against their definition.
fn check_family<const N: usize, K>()
where
    K: PointGroupKey<Operation = PointOp<N>>,
    PointOp<N>: super::super::family::Sites<K, Vector<Rational, N>>,
{
    for &key in K::ALL {
        let setting: Setting<K> = K::settings_of(key)[0];
        let order = setting.operations().len();
        let count = setting.generators().len();
        let mut members: Vec<Vec<bool>> = (1_u32..(1 << count))
            .map(|flags| (0..count).map(|i| flags >> i & 1 == 1).collect())
            .collect();
        members.push(Vec::new());
        for reversed in &members {
            let member = if reversed.is_empty() {
                Member::Grey
            } else {
                Member::BlackWhite(reversed)
            };
            let group = Group::from_generators(
                PointLaw::default(),
                &generators(setting.generators(), member),
                2 * order,
            )
            .unwrap();
            if group.order() != member.order(order) {
                continue;
            }
            let operations = group.elements();
            let map = FamilyGroupMap::new(setting, operations);
            for x in points::<N>() {
                let site = lifted(setting.site_symmetry(x).unwrap(), map.correspondence());
                let orbit = lifted_orbit(setting.orbit(x).unwrap(), map.correspondence());
                check(operations, x, &site, &orbit);
            }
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

//! The axis of each element is a symmetry direction of its lattice, and the elements of point groups
//! of every dimension are classified.

use super::*;
use crate::catalogue::point::CoordinateSystem;
use crate::catalogue::{CrystalClass, SymmetryDirections};
use crate::math::Matrix;

#[test]
fn the_axis_of_an_element_is_a_symmetry_direction_up_to_sign() {
    let ops = CrystalClass::_6OverMmm.standard_setting().operations();
    let all: Vec<[i64; 3]> = CoordinateSystem::Hexagonal
        .symmetry_directions()
        .iter()
        .flat_map(|set| set.iter().map(|&d| direction(d.0)))
        .collect();
    for e in elements(ops) {
        if let Some(axis) = e.axis() {
            assert!(all.contains(&axis), "{axis:?}");
        }
    }
}

/// Whether each element is proper, and its order, sorted.
fn kinds<const N: usize>(elements: &[Element<N>]) -> Vec<(bool, u8)> {
    let mut kinds: Vec<(bool, u8)> = elements.iter().map(|e| (e.proper(), e.order())).collect();
    kinds.sort_unstable();
    kinds
}

#[test]
fn the_elements_of_point_groups_of_one_two_and_three_dimensions() {
    use crate::catalogue::{CatalogueKey, PlanePointGroup};
    use crate::op::{NonMagnetic, PointOp};
    // The point group m of one dimension.
    let m = [[[1]], [[-1]]].map(|w| PointOp::new(Matrix::new(w), (), NonMagnetic).unwrap());
    let line = elements(&m);
    assert_eq!(kinds(&line), [(false, 2), (true, 1)]);
    assert_eq!(line[1].axis(), Some([1]));
    // 4mm: the identity, three rotations (2, 4⁺, 4⁻) and four reflections.
    let group = PlanePointGroup::ALL
        .iter()
        .find(|g| g.to_string() == "4mm")
        .unwrap();
    let plane = elements(group.standard_setting().operations());
    assert_eq!(
        kinds(&plane),
        [
            (false, 2),
            (false, 2),
            (false, 2),
            (false, 2),
            (true, 1),
            (true, 2),
            (true, 4),
            (true, 4)
        ]
    );
    assert!(
        plane
            .iter()
            .filter(|e| e.proper())
            .all(|e| e.axis().is_none())
    );
    // m-3m: 48 operations, among them the inversion and six fourfold rotoinversions.
    let space = elements(CrystalClass::MBar3M.standard_setting().operations());
    assert_eq!(space.len(), 48);
    assert_eq!(
        space
            .iter()
            .filter(|e| !e.proper() && e.order() == 1)
            .count(),
        1
    );
    assert_eq!(
        space
            .iter()
            .filter(|e| !e.proper() && e.order() == 4)
            .count(),
        6
    );
    assert!(
        space
            .iter()
            .filter(|e| e.order() > 1)
            .all(|e| e.axis().is_some())
    );
}

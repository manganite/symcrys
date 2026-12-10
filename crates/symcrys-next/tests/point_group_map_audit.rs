//! The point group of every line, frieze and plane group as the map (W, w) ↦ W (ITA 2016 § 1.3.3,
//! pp. 28–30): its operations are those of the setting of the point group the catalogue names, in
//! their order; each operation of the group is mapped onto its linear part; the cosets of the
//! translations partition the operations of the group, one per operation of the point group, all of
//! one size; and a caller's group of the same operations has the same map.

use symcrys_next::frieze_groups::FriezeGroup;
use symcrys_next::line_groups::LineGroup;
use symcrys_next::plane_groups::PlaneGroup;
use symcrys_next::{AffineGroup, AffineOp, CatalogueKey, PointGroupMap, PointOp};

fn check<const N: usize>(
    name: &str,
    operations: &[AffineOp<N>],
    map: &PointGroupMap<N>,
    point_group: &[PointOp<N>],
) {
    assert_eq!(map.operations(), point_group, "{name}: the point group");
    assert_eq!(
        map.correspondence().len(),
        operations.len(),
        "{name}: one index per operation"
    );
    for (op, &i) in operations.iter().zip(map.correspondence()) {
        assert_eq!(
            op.linear_part(),
            map.operations()[i].linear_part(),
            "{name}: the operation {op:?} is mapped onto its linear part"
        );
    }
    let size = operations.len() / point_group.len();
    let mut seen = vec![false; operations.len()];
    for i in 0..point_group.len() {
        let coset: Vec<usize> = map.coset(i).collect();
        assert_eq!(coset.len(), size, "{name}: the coset of operation {i}");
        for g in coset {
            assert!(!seen[g], "{name}: the operation {g} lies in one coset");
            seen[g] = true;
        }
    }
    assert!(
        seen.iter().all(|&s| s),
        "{name}: the cosets cover the group"
    );
    assert_eq!(
        map.coset(point_group.len()).count(),
        0,
        "{name}: no further coset"
    );
    let caller = AffineGroup::new(operations).expect("the operations of a setting are a group");
    assert_eq!(caller.point_group_map(), map, "{name}: a caller's group");
}

#[test]
fn the_point_group_of_every_plane_group_is_its_map_onto_the_linear_parts() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        check(
            &group.to_string(),
            setting.operations(),
            setting.point_group_map(),
            setting.point_group().operations(),
        );
        // A centring doubles each coset.
        let centred = group.to_string().starts_with('c');
        let size = setting.operations().len() / setting.point_group().operations().len();
        assert_eq!(size, if centred { 2 } else { 1 }, "{group}: a coset");
    }
}

#[test]
fn the_point_group_of_every_frieze_group_is_its_map_onto_the_linear_parts() {
    for &group in FriezeGroup::ALL {
        let setting = group.default_setting();
        check(
            &group.to_string(),
            setting.operations(),
            setting.point_group_map(),
            setting.point_group().operations(),
        );
        assert_eq!(
            setting.operations().len(),
            setting.point_group().operations().len(),
            "{group}: one operation per coset"
        );
    }
}

#[test]
fn the_point_group_of_every_line_group_is_its_map_onto_the_linear_parts() {
    for &group in LineGroup::ALL {
        let setting = group.default_setting();
        check(
            &group.to_string(),
            setting.operations(),
            setting.point_group_map(),
            setting.point_group().operations(),
        );
        assert_eq!(
            setting.operations().len(),
            setting.point_group().operations().len(),
            "{group}: one operation per coset"
        );
    }
}

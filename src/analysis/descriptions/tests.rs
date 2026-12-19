//! Every operation of every setting has a description, whose axis is fixed by it and whose sense
//! turns as its name says; in the plane it is the description without symmetry directions. A
//! setting has the entries of its symbol along its symmetry directions, none where the symbol
//! leaves a position out.

use super::*;
use crate::catalogue::{
    CatalogueKey, CrystalClass, LinePointGroup, MagneticPointGroup, PlanePointGroup,
};

#[test]
fn every_operation_is_described_with_an_axis_it_keeps() {
    for &group in MagneticPointGroup::ALL {
        for &s in group.settings() {
            let described = s.describe_operations();
            assert_eq!(described.len(), s.operations().len(), "{group:?}");
            for (d, op) in described.iter().zip(s.operations()) {
                assert_eq!(d.has_time_reversal, op.has_time_reversal());
                if let Some(axis) = d.axis {
                    assert!(axis.0.iter().any(|&x| x > 0), "{group:?} {d:?}");
                    let w = op.linear_part();
                    let rotation = if w.det() == Ok(1) {
                        *w
                    } else {
                        w.checked_neg().unwrap()
                    };
                    let image: [i64; 3] = std::array::from_fn(|i| {
                        (0..3).map(|k| rotation.rows()[i][k] * axis.0[k]).sum()
                    });
                    assert_eq!(image, axis.0, "{group:?} {d:?}");
                }
            }
        }
    }
}

#[test]
fn every_operation_of_the_plane_is_described_along_a_symmetry_direction_as_without_one() {
    // Along the symmetry directions of its setting, the normal of a reflection is the vector that
    // describe_point gives without them: the shortest one with its first non-zero component
    // positive.
    let mut counted = 0;
    for &p in PlanePointGroup::ALL {
        for &s in p.settings() {
            let described = s.describe_operations();
            assert_eq!(described.len(), s.operations().len(), "{p:?}");
            for (d, op) in described.iter().zip(s.operations()) {
                assert_eq!(*d, describe_point(op.linear_part()).unwrap(), "{p:?} {d:?}");
            }
            counted += described.len();
        }
    }
    assert_eq!(counted, 56);
}

#[test]
fn the_fourfold_rotation_about_c_is_positive_and_its_inverse_negative() {
    let s = CrystalClass::_4.default_setting();
    let d = s.describe_operations();
    // ITA's general position of 4: x,y,z; -x,-y,z; -y,x,z (4+); y,-x,z (4-).
    assert_eq!(d[2].sense, Some(Sense::Plus));
    assert_eq!(d[3].sense, Some(Sense::Minus));
    assert_eq!(d[2].axis, Some(Uvw([0, 0, 1])));
}

#[test]
fn a_point_operation_is_described_in_one_two_and_three_dimensions() {
    let line = describe_point(&Matrix::new([[-1]])).unwrap();
    assert_eq!(
        (line.kind, line.n, line.axis, line.sense),
        (OperationKind::Reflection, 2, Some(Uvw([1])), None)
    );
    let plane = describe_point(&Matrix::new([[0, -1], [1, 0]])).unwrap();
    assert_eq!(
        (plane.kind, plane.n, plane.axis, plane.sense),
        (OperationKind::Rotation, 4, None, Some(Sense::Plus))
    );
    // −y, x, z is 4⁺ about [001] (ITA 2016 Table 1.4.2.1, p. 52).
    let space = describe_point(&Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]])).unwrap();
    assert_eq!(
        (space.kind, space.n, space.axis, space.sense),
        (
            OperationKind::Rotation,
            4,
            Some(Uvw([0, 0, 1])),
            Some(Sense::Plus)
        )
    );
    assert!(describe_point(&Matrix::new([[1, 1], [0, 1]])).is_err());
}

#[test]
fn a_position_left_out_of_the_full_symbol_has_no_entry() {
    let s = CrystalClass::_4.default_setting();
    let positions = s.symbol_positions();
    assert_eq!(positions.len(), 3);
    assert_eq!(positions[0].symbol, Some("4"));
    assert_eq!((positions[1].symbol, positions[2].symbol), (None, None));
    assert_eq!(
        CrystalClass::_1.default_setting().symbol_positions(),
        &[] as &[SymbolPosition<3>]
    );
}

#[test]
fn a_plane_point_group_has_the_entries_of_its_symbol_after_the_rotation_point() {
    // The symbols along the symmetry directions are those of the symmorphic plane groups with the
    // lattice letter and the rotation point left out: p1m1, p2mm, p4mm, p3m1, p31m and p6mm
    // (ITA 2016 pp. 178, 181, 186, 189, 190, 192), p11m (ITC Vol. E, 2nd ed. (2010), p. 35);
    // where the symbol is the rotation point alone (p4, p3, p6), no position has an entry, and
    // the oblique groups have no symmetry directions.
    let printed: [(PlanePointGroup, usize, [Option<&str>; 2]); 12] = [
        (PlanePointGroup::M, 1, [Some("m"), Some("1")]),
        (PlanePointGroup::M, 2, [Some("1"), Some("m")]),
        (PlanePointGroup::_2Mm, 1, [Some("m"), Some("m")]),
        (PlanePointGroup::_4, 1, [None, None]),
        (PlanePointGroup::_4Mm, 1, [Some("m"), Some("m")]),
        (PlanePointGroup::_3, 1, [None, None]),
        (PlanePointGroup::_3M, 1, [Some("m"), Some("1")]),
        (PlanePointGroup::_3M, 2, [Some("1"), Some("m")]),
        (PlanePointGroup::_6, 1, [None, None]),
        (PlanePointGroup::_6Mm, 1, [Some("m"), Some("m")]),
        (PlanePointGroup::_1, 1, [None, None]),
        (PlanePointGroup::_2, 1, [None, None]),
    ];
    for (group, number, entries) in printed {
        let positions = group.setting(number).unwrap().symbol_positions();
        // The directions of each position are those of the coordinate system of the setting, in order
        // (ITA 2016 Table 2.1.3.1, p. 151).
        let sets = group
            .setting(number)
            .unwrap()
            .coordinate_system()
            .symmetry_directions();
        assert_eq!(positions.len(), sets.len(), "{group:?} {number}");
        for (k, (position, set)) in positions.iter().zip(sets).enumerate() {
            assert_eq!(position.position, k + 1);
            assert_eq!(position.symbol, entries[k], "{group:?} {number} {k}");
            let directions: Vec<_> = position
                .directions
                .iter()
                .map(DirectionElements::direction)
                .collect();
            assert_eq!(directions, *set, "{group:?} {number} {k}");
            // A mirror line stands across each direction of a position whose entry is m, and
            // across none of a position whose entry is 1 or left out; no rotation has an axis in
            // the plane.
            for d in &position.directions {
                assert_eq!(
                    d.has_mirror(),
                    position.symbol == Some("m"),
                    "{group:?} {number}"
                );
                assert_eq!(
                    (d.rotation, d.rotoinversion),
                    (None, None),
                    "{group:?} {number}"
                );
            }
        }
    }
    assert_eq!(
        PlanePointGroup::ALL
            .iter()
            .map(|g| g.settings().len())
            .sum::<usize>(),
        printed.len()
    );
}

#[test]
fn the_elements_along_the_directions_of_bar3m1_are_those_of_its_full_symbol() {
    // The full symbol 3̄ 2/m 1 of 3̄m1 (ITA 2016 Table 3.2.3.2, p. 758), hexagonal axes: along
    // [001] the rotation 3 and the rotoinversion 3̄, along [100] the rotation 2 with its mirror,
    // along [1-10] nothing.
    let s = CrystalClass::Bar3M.default_setting();
    let positions = s.symbol_positions();
    let first = |k: usize| {
        let d = &positions[k].directions[0];
        (
            d.direction(),
            d.rotation(),
            d.rotoinversion(),
            d.has_mirror(),
        )
    };
    assert_eq!(first(0), (Uvw([0, 0, 1]), Some(3), Some(3), false));
    assert_eq!(first(1), (Uvw([1, 0, 0]), Some(2), None, true));
    assert_eq!(first(2), (Uvw([1, -1, 0]), None, None, false));
}

#[test]
fn no_direction_of_the_line_has_a_rotation_or_a_rotoinversion() {
    for &group in LinePointGroup::ALL {
        for setting in group.settings() {
            for position in setting.symbol_positions() {
                for d in &position.directions {
                    assert_eq!((d.rotation, d.rotoinversion), (None, None), "{group:?}");
                }
            }
        }
    }
}

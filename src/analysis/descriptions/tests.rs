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
    // The rows -y,x,z and y,-x,z of ITA 2016 Table 1.4.2.1 (p. 52), operations of 4.
    let s = CrystalClass::_4.standard_setting();
    let d = s.describe_operations();
    for triplet in ["-y,x,z", "y,-x,z"] {
        let row = crate::tests::seitz::<3>("1.4.2.1", triplet);
        let k = s
            .operations()
            .iter()
            .position(|op| *op.linear_part() == row.linear)
            .unwrap();
        assert_eq!(d[k].sense, row.sense, "{triplet}");
        assert_eq!(d[k].axis, row.direction.map(Uvw), "{triplet}");
    }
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
    // The row -y,x,z of ITA 2016 Table 1.4.2.1 (p. 52): 4⁺ about [001].
    let row = crate::tests::seitz::<3>("1.4.2.1", "-y,x,z");
    assert_eq!(row.symbol, "4");
    let space = describe_point(&row.linear).unwrap();
    assert_eq!(
        (space.kind, space.n, space.axis, space.sense),
        (
            OperationKind::Rotation,
            4,
            row.direction.map(Uvw),
            row.sense
        )
    );
    assert!(describe_point(&Matrix::new([[1, 1], [0, 1]])).is_err());
}

#[test]
fn a_position_left_out_of_the_full_symbol_has_no_entry() {
    let s = CrystalClass::_4.standard_setting();
    let positions = s.symbol_positions();
    assert_eq!(positions.len(), 3);
    assert_eq!(positions[0].symbol, Some("4"));
    assert_eq!((positions[1].symbol, positions[2].symbol), (None, None));
    assert_eq!(
        CrystalClass::_1.standard_setting().symbol_positions(),
        &[] as &[SymbolPosition<3>]
    );
}

#[test]
fn a_plane_point_group_has_the_entries_of_its_symbol_after_the_rotation_point() {
    // The symbols along the symmetry directions are those of the full symbols of the symmorphic
    // plane groups with the lattice letter and the rotation point left out: of p1m1, p2mm, p4mm,
    // p3m1, p31m and p6mm (ITA 2016 pp. 178, 181, 186, 189, 190, 192), and of the frieze group
    // p11m (ITC Vol. E, 2nd ed. (2010), p. 35); where the symbol is the rotation point alone (p4,
    // p3, p6), no position has an entry, and the oblique groups have no symmetry directions.
    // Each setting with the entries of the full symbol of its printed group, by its number.
    let entries = |full: &str| -> Vec<String> { full.chars().skip(2).map(String::from).collect() };
    let plane_groups = crate::tests::plane_groups();
    let plane = |n: usize| entries(plane_groups[n - 1].field("Full symbol").unwrap());
    let frieze = |n: usize| entries(&crate::tests::frieze_groups()[n - 1].symbol);
    let printed: [(PlanePointGroup, usize, Vec<String>); 12] = [
        (PlanePointGroup::M, 1, plane(3)),
        (PlanePointGroup::M, 2, frieze(4)),
        (PlanePointGroup::_2Mm, 1, plane(6)),
        (PlanePointGroup::_4, 1, plane(10)),
        (PlanePointGroup::_4Mm, 1, plane(11)),
        (PlanePointGroup::_3, 1, plane(13)),
        (PlanePointGroup::_3M, 1, plane(14)),
        (PlanePointGroup::_3M, 2, plane(15)),
        (PlanePointGroup::_6, 1, plane(16)),
        (PlanePointGroup::_6Mm, 1, plane(17)),
        (PlanePointGroup::_1, 1, plane(1)),
        (PlanePointGroup::_2, 1, plane(2)),
    ];
    for (group, number, entries) in &printed {
        let (group, number) = (*group, *number);
        let positions = group.setting(number).unwrap().symbol_positions();
        // The directions of each position are those of the coordinate system of the setting, in
        // order (ITA 2016 Table 2.1.3.1, p. 151).
        let sets = group.setting(number).unwrap().symmetry_directions();
        assert_eq!(positions.len(), sets.len(), "{group:?} {number}");
        for (k, (position, set)) in positions.iter().zip(sets).enumerate() {
            assert_eq!(position.position, k + 1);
            assert_eq!(
                position.symbol,
                entries.get(k).map(String::as_str),
                "{group:?} {number} {k}"
            );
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

/// The headlines of ITA 2016 Table 3.2.3.2, pp. 745–769.
const HEADLINES: &str = include_str!("../../../references/itc/vol-a-table-3.2.3.2-headlines.md");

/// The elements an entry of a full symbol names along its direction: the rotation n of `n` and
/// `n/m`, the mirror of `m` and `n/m`, the rotoinversion n̄ of `-n` with n odd and the rotation n
/// it holds (n̄ = n × 1̄); `1` names none.
fn named(entry: &str) -> (Option<u8>, Option<u8>, bool) {
    let n = |text: &str| -> u8 { text.parse().unwrap() };
    match entry {
        "1" => (None, None, false),
        "m" => (None, None, true),
        _ => match (entry.strip_prefix('-'), entry.strip_suffix("/m")) {
            (Some(odd), None) if n(odd) % 2 == 1 => (Some(n(odd)), Some(n(odd)), false),
            (None, Some(rotation)) => (Some(n(rotation)), None, true),
            (None, None) => (Some(n(entry)), None, false),
            _ => panic!("no entry {entry} here"),
        },
    }
}

#[test]
fn the_elements_along_the_directions_of_bar3m1_are_those_of_its_full_symbol() {
    // The full symbol of 3̄m1 (ITA 2016 Table 3.2.3.2, p. 758), hexagonal axes, one entry per
    // position along the first direction of its set. The directions are those of
    // `symmetry_directions()`, which
    // `the_symmetry_directions_of_the_coordinate_systems_of_space_are_those_of_table_2_1_3_1`
    // (`catalogue/directions/tests.rs`) checks against ITA 2016 Table 2.1.3.1 (p. 151).
    let headlines = crate::tests::table(HEADLINES, "ITA Table 3.2.3.2");
    let column = headlines.column("Full").unwrap();
    let full = &crate::tests::row(&headlines, "Short", "-3m1")[column];
    let entries: Vec<&str> = full.split(' ').collect();
    let s = CrystalClass::Bar3M.standard_setting();
    let positions = s.symbol_positions();
    assert_eq!(positions.len(), entries.len());
    for (k, entry) in entries.iter().enumerate() {
        let d = &positions[k].directions[0];
        let (rotation, rotoinversion, mirror) = named(entry);
        assert_eq!(d.direction(), s.symmetry_directions()[k][0], "{entry}");
        assert_eq!(
            (d.rotation(), d.rotoinversion(), d.has_mirror()),
            (rotation, rotoinversion, mirror),
            "{entry}"
        );
    }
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

#[test]
fn every_kind_of_operation_reads_back_from_its_name() {
    use crate::analysis::AffineOperationKind;
    use crate::error::Error;
    for kind in AffineOperationKind::ALL {
        let name = kind.to_string();
        assert_eq!(name, name.to_lowercase());
        let shouted = format!(" {} ", name.to_uppercase().replace(' ', " \t "));
        assert_eq!(shouted.parse(), Ok(kind), "{shouted:?}");
    }
    for kind in OperationKind::ALL {
        assert_eq!(kind.to_string().parse(), Ok(kind));
        assert_eq!(
            kind.to_string()
                .parse::<AffineOperationKind>()
                .map(|k| k.to_string()),
            Ok(kind.to_string())
        );
    }
    assert_eq!(
        AffineOperationKind::GlideReflection.to_string(),
        "glide reflection"
    );
    for text in ["screw_rotation", "screwrotation", "translation", "glide"] {
        let error = text.parse::<OperationKind>().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Parse {
                    operation: "OperationKind::from_str",
                    ..
                }
            ),
            "{text}: {error}"
        );
    }
    for text in [
        "screw_rotation",
        "",
        "glide plane",
        "reflection through a line",
    ] {
        assert!(text.parse::<AffineOperationKind>().is_err(), "{text}");
    }
    // The other terms of ITA 2016 § 1.2.1 for a type.
    assert_eq!(
        " Identity  Operation ".parse(),
        Ok(AffineOperationKind::Identity)
    );
    assert_eq!(
        "reflection through a plane".parse(),
        Ok(OperationKind::Reflection)
    );
}

#[test]
fn every_sense_reads_back_from_its_name() {
    use crate::error::Error;
    assert_eq!(Sense::Plus.to_string(), "positive");
    assert_eq!(Sense::Minus.to_string(), "negative");
    for sense in Sense::ALL {
        let name = sense.to_string();
        assert_eq!(name.parse(), Ok(sense));
        assert_eq!(format!(" {} ", name.to_uppercase()).parse(), Ok(sense));
    }
    for text in ["+", "-", "plus", "minus", "counter-clockwise", ""] {
        let error = text.parse::<Sense>().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Parse {
                    operation: "Sense::from_str",
                    ..
                }
            ),
            "{text}: {error}"
        );
    }
}

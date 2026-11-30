//! Every setting of every class has its Wyckoff positions, which partition its directions, and
//! every entry of the convention data is in use.

use super::*;
use crate::catalogue::CatalogueKey;
use crate::lattice::Uvw;

#[test]
fn every_setting_has_positions_whose_first_faces_lie_in_them() {
    for &class in CrystalClass::ALL {
        for &s in class.settings() {
            let positions = s.wyckoff_positions();
            assert_eq!(positions[0].multiplicity(), class.order(), "{class:?}");
            assert_eq!(positions[0].site_symmetry(), "1");
            for p in positions {
                assert_eq!(
                    p.coordinates().len(),
                    p.multiplicity(),
                    "{class:?} {}",
                    p.letter()
                );
                assert_eq!(
                    p.site_symmetry_operations().len() * p.multiplicity(),
                    class.order()
                );
            }
            for d in [[3, 2, 1], [1, 1, 0], [0, 0, 1], [1, 0, 0], [1, 1, 1]] {
                let p = s.wyckoff_position(Uvw(d)).unwrap();
                assert_eq!(
                    p.multiplicity(),
                    s.site_symmetry(Uvw(d)).unwrap().multiplicity
                );
            }
        }
    }
}

#[test]
fn the_triplets_read_back() {
    for t in ["x,-x,z", "-x+y,-x,0", "x,2x,0", "-2x,-x,-z", "0,0,z"] {
        let read: CoordinateTriplet = t.parse().unwrap();
        assert_eq!(read.to_string(), t);
    }
    for bad in [
        "x,y", "x,,z", "x,y,w", "xx,y,z", "x+,y,z", "0x,y,z", "+x,y,z", "x-x,y,z",
    ] {
        assert!(bad.parse::<CoordinateTriplet>().is_err(), "{bad}");
    }
}

/// What print shows of the special positions of a setting.
fn summary(
    s: Setting<CrystalClass>,
    conventions: &Conventions,
) -> Vec<(usize, String, Vec<String>, String)> {
    special_rows(s, conventions)
        .into_iter()
        .map(|r| {
            (
                r.multiplicity,
                r.site_symmetry,
                r.coordinates.iter().map(ToString::to_string).collect(),
                r.face,
            )
        })
        .collect()
}

#[test]
fn every_entry_of_the_convention_data_is_needed() {
    let standard = Conventions::standard();
    let tables: [fn(&mut Conventions) -> &mut Table; 3] = [
        |c| &mut c.letter_order,
        |c| &mut c.first_points,
        |c| &mut c.first_faces,
    ];
    for table in tables {
        let mut probe = standard.clone();
        let entries = table(&mut probe).clone();
        for (e, (class, index, list)) in entries.iter().enumerate() {
            for (j, entry) in list.iter().enumerate() {
                let mut without = standard.clone();
                table(&mut without)[e].2.remove(j);
                let s = class.setting(*index).unwrap();
                let expected = summary(s, &standard);
                let result = std::panic::catch_unwind(|| summary(s, &without));
                // Without the entry the result departs from print, or the order is undecided.
                assert!(
                    result.as_ref().map_or(true, |r| *r != expected),
                    "{class:?} {index}: {entry} is not needed"
                );
            }
        }
    }
}

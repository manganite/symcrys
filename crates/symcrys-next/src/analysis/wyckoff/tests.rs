//! Every setting of every point group without time reversal has its Wyckoff positions, each the
//! position of its first face (edge), and every entry of the convention data is needed.

use super::*;
use crate::catalogue::{CrystalClass, PlanePointGroup};
use crate::lattice::CoordinateTriplet;

/// Each position of every setting of a family is the position of its first face, and of each
/// direction the position with its multiplicity.
fn check_positions<K: Family<N>, const N: usize>(directions: &[[i64; N]]) {
    for &group in K::ALL {
        for &s in K::settings_of(group) {
            let order = s.operations().len();
            let positions = s.wyckoff_positions();
            assert_eq!(positions[0].multiplicity(), order, "{group:?}");
            assert_eq!(positions[0].site_symmetry(), "1");
            for p in positions {
                let face = Hkl(p.first_face());
                assert_eq!(s.wyckoff_position(face).unwrap().letter(), p.letter());
                assert_eq!(
                    p.coordinates().len(),
                    p.multiplicity(),
                    "{group:?} {}",
                    p.letter()
                );
                assert_eq!(p.site_symmetry_operations().len() * p.multiplicity(), order);
            }
            for &d in directions {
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
fn every_position_is_the_position_of_its_first_face() {
    check_positions::<CrystalClass, 3>(&[[3, 2, 1], [1, 1, 0], [0, 0, 1], [1, 0, 0], [1, 1, 1]]);
}

#[test]
fn every_position_of_the_plane_is_the_position_of_its_first_edge() {
    check_positions::<PlanePointGroup, 2>(&[[2, 1], [1, 1], [0, 1], [1, 0], [1, -1]]);
}

#[test]
fn the_triplets_read_back() {
    for t in ["x,-x,z", "-x+y,-x,0", "x,2x,0", "-2x,-x,-z", "0,0,z"] {
        let read: CoordinateTriplet = t.parse().unwrap();
        assert_eq!(read.to_string(), t);
    }
    assert_eq!(
        "x , -x,z "
            .parse::<CoordinateTriplet>()
            .map(|t| t.to_string()),
        Ok("x,-x,z".into())
    );
    for bad in [
        "x,y",
        "x,,z",
        "x,y,w",
        "xx,y,z",
        "x+,y,z",
        "0x,y,z",
        "+x,y,z",
        "x-x,y,z",
        "1 2x,y,z",
        "x + y,y,z",
    ] {
        assert!(bad.parse::<CoordinateTriplet>().is_err(), "{bad}");
    }
}

/// What print shows of the special positions of a setting.
fn summary<K: Family<N>, const N: usize>(
    s: Setting<K>,
    conventions: &Conventions<K>,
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

/// One of the tables of the convention data.
type TableOf<K> = fn(&mut Conventions<K>) -> &mut Table<K>;

/// Without any one entry of the convention data of a family, the result departs from print or the
/// order is undecided.
fn check_conventions<K: Family<N> + std::panic::RefUnwindSafe, const N: usize>() {
    let standard = K::conventions();
    let tables: [TableOf<K>; 3] = [
        |c| &mut c.letter_order,
        |c| &mut c.first_points,
        |c| &mut c.first_faces,
    ];
    for table in tables {
        let mut probe = standard.clone();
        let entries = table(&mut probe).clone();
        for (e, (group, index, list)) in entries.iter().enumerate() {
            for (j, entry) in list.iter().enumerate() {
                let mut without = standard.clone();
                table(&mut without)[e].2.remove(j);
                let s = K::settings_of(*group)[*index - 1];
                let expected = summary(s, &standard);
                let result = std::panic::catch_unwind(|| summary(s, &without));
                assert!(
                    result.as_ref().map_or(true, |r| *r != expected),
                    "{group:?} {index}: {entry} is not needed"
                );
            }
        }
    }
}

#[test]
fn every_entry_of_the_convention_data_is_needed() {
    check_conventions::<CrystalClass, 3>();
}

#[test]
fn every_entry_of_the_convention_data_of_the_plane_is_needed() {
    check_conventions::<PlanePointGroup, 2>();
}

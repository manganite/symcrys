//! Every setting of every point group without time reversal, in one, two and three dimensions, has
//! its Wyckoff positions of points: the general position first, the special ones lettered from the
//! last, the origin `o` last where it is the only fixed point; the first point of each lies in it
//! with its site symmetry, also moved by less than the tolerance in floating point, and the origin
//! in the position of the fixed points of the group. Every entry of the convention data is needed.

use super::*;
use crate::catalogue::{CrystalClass, LinePointGroup, PlanePointGroup};
use crate::error::Error;
use crate::lattice::Coordinates;
use crate::tolerances::{Points, Tolerance};

/// Generic values of the parameters x, y, z of a first point: they keep it in its position.
const PARAMETERS: [(i64, i64); 3] = [(1, 17), (3, 23), (7, 29)];

/// The first point of a position at the generic values of its parameters.
fn first_point<const N: usize>(c: &Coordinates<N>) -> Vector<Rational, N> {
    let parameters = PARAMETERS.map(|(n, d)| Rational::new(n, d).unwrap());
    Vector::new(std::array::from_fn(|i| {
        (0..N).fold(c.constant[i], |sum, j| {
            let term = Rational::integer(c.linear.rows()[i][j])
                .unwrap()
                .checked_mul(parameters[j])
                .unwrap();
            sum.checked_add(term).unwrap()
        })
    }))
}

/// The positions of every setting of a family are positions of points, as the module states.
fn check_positions<K: Family<N>, const N: usize>() {
    let origin = Vector::new([Rational::ZERO; N]);
    for &group in K::ALL {
        for &s in K::settings_of(group) {
            let order = s.operations().len();
            let positions = s.wyckoff_positions();
            let what = |p: &WyckoffPosition<N>| format!("{group:?} {} {}", s.index(), p.letter());
            assert_eq!(positions[0].multiplicity(), order, "{group:?}");
            assert_eq!(positions[0].site_symmetry(), "1");
            for p in positions {
                assert_eq!(p.coordinates().len(), p.multiplicity(), "{}", what(p));
                assert_eq!(p.site_symmetry_operations().len() * p.multiplicity(), order);
                let first = first_point(&p.coordinates()[0]);
                assert_eq!(s.wyckoff_position(first).unwrap(), p, "{}", what(p));
                assert_eq!(
                    s.site_symmetry(first).unwrap().operations,
                    p.site_symmetry_operations(),
                    "{}",
                    what(p)
                );
            }
            // Lettered a, b, … from the last position but the origin.
            let lettered: Vec<char> = positions
                .iter()
                .rev()
                .map(WyckoffPosition::letter)
                .filter(|&l| l != 'o')
                .collect();
            let expected: Vec<char> = ('a'..).take(lettered.len()).collect();
            assert_eq!(lettered, expected, "{group:?} {}", s.index());
            // The origin: its site symmetry is the group; the position `o`, last, where it is the
            // only fixed point, otherwise the position of the fixed points, of multiplicity 1.
            let at_origin = s.wyckoff_position(origin).unwrap();
            assert_eq!(at_origin.multiplicity(), 1, "{group:?} {}", s.index());
            assert_eq!(at_origin.site_symmetry_operations().len(), order);
            let fixed_space = at_origin.coordinates()[0]
                .linear
                .rows()
                .iter()
                .any(|r| r.iter().any(|&x| x != 0));
            let last = positions.last().unwrap();
            assert_eq!(
                last.letter() == 'o',
                !fixed_space,
                "{group:?} {}",
                s.index()
            );
            if !fixed_space {
                assert_eq!(at_origin, last);
                assert_eq!(
                    at_origin.coordinates()[0].to_string(),
                    vec!["0"; N].join(",")
                );
            }
        }
    }
}

#[test]
fn every_position_of_a_crystal_class_is_a_position_of_points() {
    check_positions::<CrystalClass, 3>();
}

#[test]
fn every_position_of_a_plane_point_group_is_a_position_of_points() {
    check_positions::<PlanePointGroup, 2>();
}

#[test]
fn every_position_of_a_point_group_of_one_dimension_is_a_position_of_points() {
    check_positions::<LinePointGroup, 1>();
}

/// The first point of each position of every setting of a family, moved by less than the
/// tolerance in floating point, lies in it with its site symmetry and an orbit of its multiplicity,
/// set onto its element within the tolerance.
fn check_points_in_floating_point<K: Family<N>, const N: usize>() {
    let tolerance = Tolerance::<Points>::default();
    for &group in K::ALL {
        for &s in K::settings_of(group) {
            for p in s.wyckoff_positions() {
                let first = first_point(&p.coordinates()[0]);
                #[allow(clippy::cast_precision_loss)]
                let moved: [f64; N] =
                    std::array::from_fn(|i| first[i].to_f64() + 1e-7 * (i + 1) as f64);
                let v = Vector::new(moved);
                let what = format!("{group:?} {} {}", s.index(), p.letter());
                assert_eq!(s.wyckoff_position_with(v, tolerance).unwrap(), p, "{what}");
                let site = s.site_symmetry_with(v, tolerance).unwrap();
                assert_eq!(site.operations, p.site_symmetry_operations(), "{what}");
                assert!(site.translations.iter().all(Vector::is_zero), "{what}");
                assert!(
                    (0..N).all(|i| (site.point[i] - moved[i]).abs() < 1e-5),
                    "{what}"
                );
                let orbit = s.orbit_with(v, tolerance).unwrap();
                assert_eq!(orbit.len(), p.multiplicity(), "{what}");
            }
        }
    }
}

#[test]
fn a_point_near_a_position_of_a_crystal_class_lies_in_it() {
    check_points_in_floating_point::<CrystalClass, 3>();
}

#[test]
fn a_point_near_a_position_of_a_plane_point_group_lies_in_it() {
    check_points_in_floating_point::<PlanePointGroup, 2>();
}

#[test]
fn a_point_near_a_position_of_a_point_group_of_one_dimension_lies_in_it() {
    check_points_in_floating_point::<LinePointGroup, 1>();
}

/// A point group has no lattice to reduce its images by: an image of a point in floating point
/// beyond the range of `f64` is refused, in two and three dimensions, where a rotation mixes the
/// coordinates; in one dimension the images ±x stay in range.
#[test]
fn an_image_beyond_the_range_of_f64_is_refused() {
    let t = Tolerance::<Points>::default();
    let out_of_range = Error::OutOfRange {
        operation: "site symmetry and orbit of a point",
    };
    let three = PlanePointGroup::_3.default_setting();
    // x,y ↦ −y,x−y sends (MAX, −MAX) to (MAX, 2·MAX).
    let far = Vector::new([f64::MAX, -f64::MAX]);
    assert_eq!(three.orbit_with(far, t).unwrap_err(), out_of_range);
    assert_eq!(three.orbit(far).unwrap_err(), out_of_range);
    let hexagonal = CrystalClass::_6OverMmm.default_setting();
    // On no mirror of 6/mmm; x − y = 2·10³⁰⁸.
    let far = Vector::new([1.5e308, -0.5e308, 0.3]);
    assert_eq!(hexagonal.orbit_with(far, t).unwrap_err(), out_of_range);
    // The site symmetry is that of the point itself, which is in range.
    assert!(hexagonal.site_symmetry_with(far, t).unwrap().general);
    let m = LinePointGroup::M.default_setting();
    let images: Vec<_> = m
        .orbit_with(Vector::new([f64::MAX]), t)
        .unwrap()
        .into_iter()
        .map(|e| e.image)
        .collect();
    assert_eq!(images, [Vector::new([f64::MAX]), Vector::new([-f64::MAX])]);
}

#[test]
fn the_triplets_read_back() {
    for t in ["x,-x,z", "-x+y,-x,0", "x,2x,0", "-2x,-x,-z", "0,0,z"] {
        let read: Coordinates<3> = t.parse().unwrap();
        assert_eq!(read.to_string(), t);
    }
    assert_eq!(
        "x , -x,z ".parse::<Coordinates<3>>().map(|t| t.to_string()),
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
        assert!(bad.parse::<Coordinates<3>>().is_err(), "{bad}");
    }
}

/// What print shows of the positions of a setting: letter, multiplicity, site symmetry, the
/// coordinates and the first face.
type Summary = Vec<(char, usize, String, Vec<String>, Option<String>)>;

/// The positions of a setting with the given convention data, as print shows them.
fn summary<K: Family<N>, const N: usize>(
    s: Setting<K>,
    conventions: &PointConventions<K>,
) -> Summary {
    with_faces(s, computed(s, conventions), conventions)
        .iter()
        .map(|p| {
            (
                p.letter(),
                p.multiplicity(),
                p.site_symmetry().to_string(),
                p.coordinates().iter().map(ToString::to_string).collect(),
                p.face().map(ToString::to_string),
            )
        })
        .collect()
}

/// One of the tables of the convention data.
type TableOf<K> = fn(&mut PointConventions<K>) -> &mut Table<K>;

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

#[test]
fn every_entry_of_the_convention_data_of_one_dimension_is_needed() {
    check_conventions::<LinePointGroup, 1>();
}

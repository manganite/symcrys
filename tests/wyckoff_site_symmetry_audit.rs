//! The site-symmetry operations of every Wyckoff position of every setting of every family are
//! those that fix its first coordinates, as a point of a family with a lattice modulo its lattice
//! translations, for every value of the parameters (ITA 2016 § 1.4.4.2, p. 63): the crate's indices
//! against the operations and the coordinates, which other tests compare with print where print
//! lists them, in exact arithmetic.

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, Coordinates, Matrix, Rational, Vector};

/// Whether the operation that carries x to Wx + w fixes the coordinates Lx + c for every x: WL = L,
/// and Wc + w − c is a translation of the lattice, which has integer components along the first
/// `rank` basis vectors and none along the others.
fn fixes<const N: usize>(
    w: &Matrix<i64, N>,
    image_of_constant: &Vector<Rational, N>,
    coordinates: &Coordinates<N>,
    rank: usize,
) -> bool {
    let shift = image_of_constant
        .checked_sub(&coordinates.constant)
        .unwrap();
    w.checked_mul(&coordinates.linear).unwrap() == coordinates.linear
        && (0..N).all(|i| {
            if i < rank {
                shift[i].is_integer()
            } else {
                shift[i] == Rational::ZERO
            }
        })
}

/// Checks the settings of families, each with the rank of its lattice, and counts settings and
/// positions.
macro_rules! check {
    ($($family:ty: $rank:expr),*) => {{
        let (mut settings, mut positions) = (0, 0);
        $(
            for &key in <$family as CatalogueKey>::ALL {
                for &s in key.settings() {
                    settings += 1;
                    for p in s.wyckoff_positions() {
                        positions += 1;
                        let first = &p.coordinates()[0];
                        let fixing: Vec<usize> = s
                            .operations()
                            .iter()
                            .enumerate()
                            .filter(|(_, op)| {
                                let image = op.point(first.constant).unwrap();
                                fixes(op.linear_part(), &image, first, $rank)
                            })
                            .map(|(i, _)| i)
                            .collect();
                        assert_eq!(p.site_symmetry_operations(), fixing, "{s} {}", p.letter());
                    }
                }
            }
        )*
        (settings, positions)
    }};
}

#[test]
fn the_site_symmetry_operations_of_every_position_are_those_that_fix_its_coordinates() {
    let (settings, positions) = check!(
        LinePointGroup: 0,
        PlanePointGroup: 0,
        CrystalClass: 0,
        MagneticPointGroup: 0,
        LineGroup: 1,
        FriezeGroup: 1,
        PlaneGroup: 2
    );
    // 2, 12, 50, 206, 2, 7 and 17 settings, each with its general position and most with more.
    assert_eq!(settings, 2 + 12 + 50 + 206 + 2 + 7 + 17);
    assert!(positions > 2 * settings, "{positions} positions");
}

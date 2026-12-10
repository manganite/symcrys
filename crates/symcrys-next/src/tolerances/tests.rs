//! The derived bounds against what they are derived from: the orders of the families against the
//! catalogue, the bounds of fractions against the representation of a `Rational`.

use super::*;
use crate::catalogue::{
    CatalogueKey, CrystalClass, FriezeGroup, LineGroup, LinePointGroup, MagneticPointGroup,
    PlaneGroup, PlanePointGroup,
};

/// The largest number of operations of a setting of the family.
fn largest<K: CatalogueKey + crate::catalogue::sealed::Operations>() -> usize {
    K::ALL
        .iter()
        .flat_map(|&k| K::settings_of(k).iter().map(|&s| s.operations().len()))
        .max()
        .expect("a family has groups")
}

#[test]
fn the_order_of_each_family_is_the_largest_of_its_catalogue() {
    assert_eq!(largest::<CrystalClass>(), CRYSTAL_CLASS_ORDER);
    assert_eq!(largest::<MagneticPointGroup>(), MAGNETIC_POINT_GROUP_ORDER);
    assert_eq!(largest::<PlanePointGroup>(), PLANE_POINT_GROUP_ORDER);
    assert_eq!(largest::<PlaneGroup>(), PLANE_GROUP_ORDER);
    assert_eq!(largest::<LinePointGroup>(), LINE_POINT_GROUP_ORDER);
    assert_eq!(largest::<LineGroup>(), LINE_GROUP_ORDER);
    assert_eq!(largest::<FriezeGroup>(), FRIEZE_GROUP_ORDER);
    // The magnetic point groups bound the orders of the point groups of every dimension.
    assert!(CALLER_GROUP_ORDER >= MAGNETIC_POINT_GROUP_ORDER);
}

#[test]
fn the_bounds_of_fractions_are_those_of_the_representation() {
    assert_eq!(FRACTION_BOUND, 2.0_f64.powi(63));
    assert_eq!(DENOMINATOR_CAP, 1_i64 << 62);
    // F(n + 1) for n quotients after the first: F(93) is the first Fibonacci number above 2⁶³.
    let (mut previous, mut current) = (0_u128, 1_u128);
    let mut index = 1;
    while current <= 1_u128 << 63 {
        (previous, current) = (current, previous + current);
        index += 1;
    }
    assert_eq!(index, 93);
    assert!(CONTINUED_FRACTION_QUOTIENTS > index - 1);
    assert_eq!(FLAT_CELL_RADICAND, FLAT_CELL_RATIO * FLAT_CELL_RATIO);
}

#[test]
fn half_the_least_distance_separates_the_operations_of_every_point_group() {
    // The least distance per entry of two operations of a crystal class, in its settings, is
    // above twice the bound; it is reached only in an orientation where the difference has
    // equal entries, so that the catalogue stays above it.
    let mut least = f64::INFINITY;
    for &class in CrystalClass::ALL {
        for s in class.settings() {
            let ops = s.cartesian_operations();
            for (i, a) in ops.iter().enumerate() {
                for b in &ops[i + 1..] {
                    least = least.min(a.matrix().max_deviation(b.matrix()));
                }
            }
        }
    }
    assert!(least >= 2.0 * HALF_LEAST_DISTANCE, "{least}");
}

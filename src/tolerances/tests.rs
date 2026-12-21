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

/// The dimension of the operations of a family.
fn dimension<K, const N: usize, T, W>() -> usize
where
    K: crate::catalogue::sealed::Operations<Operation = crate::op::SymOp<N, T, W>>,
    T: crate::op::TimeReversal,
    W: crate::op::TranslationPart<N>,
{
    N
}

#[test]
fn the_largest_dimension_is_the_largest_of_the_families() {
    let dimensions = [
        dimension::<CrystalClass, 3, _, _>(),
        dimension::<MagneticPointGroup, 3, _, _>(),
        dimension::<PlanePointGroup, 2, _, _>(),
        dimension::<PlaneGroup, 2, _, _>(),
        dimension::<FriezeGroup, 2, _, _>(),
        dimension::<LinePointGroup, 1, _, _>(),
        dimension::<LineGroup, 1, _, _>(),
    ];
    assert_eq!(dimensions.into_iter().max(), Some(LARGEST_DIMENSION));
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
    const { assert!(CALLER_GROUP_ORDER >= MAGNETIC_POINT_GROUP_ORDER) };
}

#[test]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn every_integer_up_to_the_largest_exact_count_and_one_more_is_a_binary64() {
    // Every integer up to 2⁵³ is a binary64, 2⁵³ + 1 is not: it rounds to 2⁵³.
    let n = LARGEST_EXACT_COUNT;
    assert_eq!(n as f64 as u64, n);
    assert_eq!((n + 1) as f64 as u64, n + 1);
    assert_eq!((n + 2) as f64 as u64, n + 1);
    assert_eq!(n + 1, 1 << f64::MANTISSA_DIGITS);
}

#[test]
fn the_bounds_of_fractions_are_those_of_the_representation() {
    // A numerator or denominator lies in (−2⁶³, 2⁶³): the bound is the magnitude of i64::MIN.
    #[allow(clippy::cast_precision_loss)]
    let magnitude = -(i64::MIN as f64);
    assert_eq!(FRACTION_BOUND, magnitude);
    #[allow(clippy::cast_precision_loss)]
    let cap = DENOMINATOR_CAP as f64;
    assert_eq!(2.0 * cap, FRACTION_BOUND);
    // F(n + 1) for n quotients after the first: F(93) is the first Fibonacci number above 2⁶³.
    let (mut previous, mut current) = (0_u128, 1_u128);
    let mut index = 1;
    while current <= 1_u128 << 63 {
        (previous, current) = (current, previous + current);
        index += 1;
    }
    assert_eq!(index, 93);
    assert!(CONTINUED_FRACTION_QUOTIENTS > index - 1);
}

/// The least distance per entry of two operations of a list.
fn least_distance<const N: usize>(ops: &[crate::cartesian::CartesianOp<N>]) -> f64 {
    let mut least = f64::INFINITY;
    for (i, a) in ops.iter().enumerate() {
        for b in &ops[i + 1..] {
            least = least.min(a.matrix().max_deviation(b.matrix()));
        }
    }
    least
}

#[test]
fn half_the_least_distance_separates_the_operations_of_every_point_group() {
    // In every setting of the point groups of three, two and one dimensions the operations lie
    // at least twice the bound apart, the lower bound √2/3 of the derivation; the magnetic point
    // groups have the matrices of the crystal classes.
    let mut least = f64::INFINITY;
    for &class in CrystalClass::ALL {
        for s in class.settings() {
            least = least.min(least_distance(s.cartesian_operations()));
        }
    }
    for &group in PlanePointGroup::ALL {
        for s in group.settings() {
            least = least.min(least_distance(s.cartesian_operations()));
        }
    }
    for &group in LinePointGroup::ALL {
        least = least.min(least_distance(
            group.standard_setting().cartesian_operations(),
        ));
    }
    assert!(least >= 2.0 * HALF_LEAST_DISTANCE, "{least}");
}

#[test]
fn the_largest_denominator_is_the_largest_q_with_q_cubed_times_the_tolerance_at_most_1_within_its_slack()
 {
    assert_eq!(largest_denominator(1e-5), 46);
    assert_eq!(largest_denominator(1.25e-19), 2_000_000);
    assert_eq!(largest_denominator(1e-9), 1000);
    assert_eq!(largest_denominator(1e-21), 10_000_000);
    assert_eq!(largest_denominator(0.037_037_037_037_037_18), 2);
    assert_eq!(largest_denominator(1.0 / 27.0), 3);
    assert_eq!(largest_denominator(0.099), 2);
    assert_eq!(largest_denominator(5e-324), 1 << 62);
    // The slack on both sides: 1/8 and the binary64 numbers above it up to 8t = 1 + 3ε admit 2;
    // the next, 8t = 1 + 4ε, does not.
    let eighth = |ulps: u64| f64::from_bits(0.125_f64.to_bits() + ulps);
    for ulps in 0..=3 {
        assert_eq!(largest_denominator(eighth(ulps)), 2, "{ulps}");
    }
    assert_eq!(largest_denominator(eighth(4)), 1);
}

#[test]
fn a_tolerance_meant_as_one_over_q_cubed_allows_q_written_or_computed() {
    // Computed in binary64 as (1/q)³: 1/q (or 0.1 read), then two products.
    assert_eq!(largest_denominator(0.1_f64.powi(3)), 10);
    assert_eq!(largest_denominator(0.1 * 0.1 * 0.1), 10);
    // For q = 127 635, q³ · (i·i·i) is about 1 + 4.47u: above 1 + 2ε, within 1 + 3ε.
    for q in [5_u32, 10, 20, 127_635] {
        let inverse = 1.0 / f64::from(q);
        assert_eq!(
            largest_denominator(inverse * inverse * inverse),
            i64::from(q)
        );
    }
    // Written as decimals and read: one rounding.
    assert_eq!(largest_denominator(1e-3), 10);
    assert_eq!(largest_denominator(8e-3), 5);
    assert_eq!(largest_denominator(1.25e-4), 20);
    for q in 1..=2000_u32 {
        let x = f64::from(q);
        let inverse = 1.0 / x;
        // Exact: q³ ≤ 8·10⁹ < 2⁵³.
        let cube = x * x * x;
        let forms = [
            // Correctly rounded 1/q³: q³ is exact, one division.
            1.0 / cube,
            inverse * inverse * inverse,
            inverse * (inverse * inverse),
            inverse.powi(3),
        ];
        for (k, t) in forms.into_iter().enumerate() {
            assert_eq!(largest_denominator(t), i64::from(q), "q = {q}, form {k}");
        }
    }
}

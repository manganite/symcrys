//! Changes of coordinates (P, p) form a group: composition is associative, the identity is
//! neutral, and a change followed by its inverse, or the inverse followed by the change, is the
//! identity.

use proptest::prelude::*;
use symcrys_next::lattice::CoordinateChange;
use symcrys_next::math::{Matrix, Rational, Vector};

fn rational() -> impl Strategy<Value = Rational> {
    (-6_i64..=6, 1_i64..=4).prop_map(|(n, d)| Rational::new(n, d).unwrap())
}

fn change() -> impl Strategy<Value = CoordinateChange<3>> {
    (
        prop::array::uniform3(prop::array::uniform3(rational())),
        prop::array::uniform3(rational()),
    )
        .prop_filter_map("not singular", |(p, shift)| {
            CoordinateChange::new(Matrix::new(p), Vector::new(shift)).ok()
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn changes_of_coordinates_form_a_group(a in change(), b in change(), c in change()) {
        let identity = CoordinateChange::identity();
        prop_assert_eq!(a.then(&identity).unwrap(), a);
        prop_assert_eq!(identity.then(&a).unwrap(), a);
        let inverse = a.inverse().unwrap();
        prop_assert_eq!(a.then(&inverse).unwrap(), identity);
        prop_assert_eq!(inverse.then(&a).unwrap(), identity);
        prop_assert_eq!(inverse.inverse().unwrap(), a);
        let ab = a.then(&b).unwrap();
        prop_assert_eq!(ab.then(&c).unwrap(), a.then(&b.then(&c).unwrap()).unwrap());
        prop_assert_eq!(ab.inverse().unwrap(), b.inverse().unwrap().then(&inverse).unwrap());
        // The new origin p, in the new coordinates, is the origin: Q·p + q = 0.
        let back = inverse.linear_part().checked_apply(a.origin_shift()).unwrap();
        prop_assert!(back.checked_add(inverse.origin_shift()).unwrap().is_zero());
    }
}

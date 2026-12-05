//! Changes of coordinates (P, p) form a group: composition is associative, the identity is
//! neutral, and a change followed by its inverse, or the inverse followed by the change, is the
//! identity. Read from floating point, a change carries a point to one that the inverse change
//! carries back to it.

use proptest::prelude::*;
use symcrys_next::{CoordinateChange, Error, Matrix, Rational, Tolerance, Vector};

/// Entries of a change between lattice bases, written in floating point.
fn entry() -> impl Strategy<Value = f64> {
    prop::sample::select(vec![
        0.0,
        1.0,
        -1.0,
        2.0,
        -2.0,
        0.5,
        -0.5,
        1.0 / 3.0,
        -1.0 / 3.0,
        2.0 / 3.0,
        -2.0 / 3.0,
        0.333_333_3,
        1.5,
    ])
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
}

fn close_all(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).all(|(&x, &y)| close(x, y))
}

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
        let back = inverse.linear_part().checked_apply(a.origin_shift().exact().unwrap()).unwrap();
        prop_assert!(back.checked_add(inverse.origin_shift().exact().unwrap()).unwrap().is_zero());
    }

    #[test]
    fn a_change_read_from_floats_changes_a_point_and_back_to_the_point(
        p in prop::array::uniform3(prop::array::uniform3(entry())),
        shift in prop::array::uniform3(prop::sample::select(vec![0.0, 0.25, -0.5, 1.0 / 3.0, -2.0 / 3.0, 0.1234, 1e-4, 0.414_213_562_373_095_1])),
        x in prop::array::uniform3(-10.0..10.0_f64),
    ) {
        let change = match CoordinateChange::from_f64(&Matrix::new(p), &Vector::new(shift), Tolerance::default()) {
            Ok(change) => change,
            Err(e) => {
                // The entries are fractions of small denominators: only a singular P is refused.
                prop_assert!(matches!(e, Error::Singular { .. }), "{e:?}");
                return Ok(());
            }
        };
        let back = change.inverse().unwrap();
        let point = change.point_f64(&Vector::new(x)).unwrap();
        let again = back.point_f64(&point).unwrap();
        prop_assert!(close_all(again.components(), &x), "{again:?} against {x:?}");
    }
}

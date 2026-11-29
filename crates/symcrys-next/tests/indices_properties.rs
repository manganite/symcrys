//! Indices convert back and forth, reduce to coprime integers, obey the zone law, and give an
//! overflow, never a panic or a wrapped value, at the ends of the range.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::lattice::indices::{
    MillerValues, SymbolicIndices, direction_from_four_indices, direction_to_four_indices,
    plane_from_four_indices, plane_to_four_indices, reduce, zone_axis,
};

fn integer() -> impl Strategy<Value = i64> + Clone {
    prop_oneof![
        3 => -100_i64..=100,
        2 => -(1_i64 << 40)..=(1 << 40),
        1 => any::<i64>(),
        1 => prop::sample::select(vec![i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX]),
    ]
}

fn index() -> impl Strategy<Value = [i64; 3]> {
    prop::array::uniform3(integer())
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn reduced_indices_are_coprime_multiples_of_the_given_ones(v in index()) {
        match reduce(v) {
            Ok(r) => {
                prop_assert_eq!(r.iter().fold(0, |g, &x| gcd(g, i128::from(x))), 1);
                let g = v.iter().fold(0, |g, &x| gcd(g, i128::from(x)));
                prop_assert!((0..3).all(|i| i128::from(r[i]) * g == i128::from(v[i])));
            }
            Err(Error::ZeroVector { .. }) => prop_assert_eq!(v, [0, 0, 0]),
            Err(Error::Overflow { .. }) => prop_assert!(v.contains(&i64::MIN)),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn planes_convert_to_four_indices_and_back(v in index()) {
        match plane_to_four_indices(v) {
            Ok(four) => prop_assert_eq!(plane_from_four_indices(four), Ok(v)),
            Err(Error::ZeroVector { .. }) => prop_assert_eq!(v, [0, 0, 0]),
            Err(Error::Overflow { .. }) => {
                let i = -(i128::from(v[0]) + i128::from(v[1]));
                prop_assert!(i64::try_from(i).is_err() || i == i128::from(i64::MIN));
            }
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn directions_convert_to_four_indices_and_back_as_reduced_symbols(v in index()) {
        match direction_to_four_indices(v) {
            Ok(four) => {
                prop_assert_eq!(four[2], -(four[0] + four[1]));
                if let Ok(r) = reduce(v) {
                    prop_assert_eq!(direction_from_four_indices(four), Ok(r));
                }
            }
            Err(Error::ZeroVector { .. }) => prop_assert_eq!(v, [0, 0, 0]),
            Err(Error::Overflow { .. }) => {}
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn the_zone_axis_obeys_the_zone_law(a in index(), b in index()) {
        match zone_axis(a, b) {
            Ok(Some(z)) => {
                for h in [a, b] {
                    let s: i128 = (0..3).map(|i| i128::from(h[i]) * i128::from(z[i])).sum();
                    prop_assert_eq!(s, 0);
                }
                prop_assert_eq!(z.iter().fold(0, |g, &x| gcd(g, i128::from(x))), 1);
                prop_assert_eq!(zone_axis(b, a), Ok(Some(z.map(|x| -x))));
            }
            Ok(None) => {
                // Parallel: a × b is zero.
                let c = [
                    i128::from(a[1]) * i128::from(b[2]) - i128::from(a[2]) * i128::from(b[1]),
                    i128::from(a[2]) * i128::from(b[0]) - i128::from(a[0]) * i128::from(b[2]),
                    i128::from(a[0]) * i128::from(b[1]) - i128::from(a[1]) * i128::from(b[0]),
                ];
                prop_assert_eq!(c, [0, 0, 0]);
            }
            Err(Error::ZeroVector { .. }) => prop_assert!(a == [0, 0, 0] || b == [0, 0, 0]),
            Err(Error::Overflow { .. }) => {}
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn symbolic_indices_read_back_as_written_and_substitute_linearly(
        coefficients in prop::array::uniform3(prop::array::uniform4(-5_i64..=5)),
        values in prop::array::uniform3(-1000_i64..=1000),
    ) {
        let forms: Vec<String> = coefficients
            .iter()
            .map(|[h, k, l, c]| symcrys_next::lattice::indices::IndexForm { h: *h, k: *k, l: *l, constant: *c }.to_string())
            .collect();
        let text = forms.join(",");
        let indices: SymbolicIndices = text.parse().unwrap();
        prop_assert_eq!(indices.to_string().parse::<SymbolicIndices>(), Ok(indices));
        let [h, k, l] = values;
        let given = MillerValues { h: Some(h), k: Some(k), l: Some(l) };
        let expected = coefficients.map(|[a, b, c, d]| a * h + b * k + c * l + d);
        match indices.substitute(given) {
            Ok(face) => prop_assert_eq!(face, expected),
            Err(Error::InvalidInput { .. }) => prop_assert_eq!(expected, [0, 0, 0]),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }
}

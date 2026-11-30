//! Indices convert back and forth, reduce to coprime integers, obey the zone law, and give an
//! overflow, never a panic or a wrapped value, at the ends of the range.

use proptest::prelude::*;
use symcrys_next::Error;
use symcrys_next::lattice::indices::{
    IndexForm, MillerValues, SymbolicIndices, direction_from_four_indices,
    direction_to_four_indices, plane_from_four_indices, plane_to_four_indices, reduce, zone_axis,
};
use symcrys_next::lattice::{Hkl, Uvw};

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

/// Exact integers divided by their gcd; true if one of them then does not fit an `i64` of
/// magnitude below 2⁶³: the overflow the crate must report.
fn reduced_overflows(v: &[i128]) -> bool {
    let g = v.iter().fold(0, |g, &x| gcd(g, x));
    g != 0 && v.iter().any(|&x| (x / g).unsigned_abs() >= 1 << 63)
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
        match plane_to_four_indices(Hkl(v)) {
            Ok(four) => prop_assert_eq!(plane_from_four_indices(four), Ok(Hkl(v))),
            Err(Error::ZeroVector { .. }) => prop_assert_eq!(v, [0, 0, 0]),
            Err(Error::Overflow { .. }) => {
                let i = -(i128::from(v[0]) + i128::from(v[1]));
                prop_assert!(
                    v.contains(&i64::MIN) || i64::try_from(i).is_err() || i == i128::from(i64::MIN)
                );
            }
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn directions_convert_to_four_indices_and_back_as_reduced_symbols(v in index()) {
        match direction_to_four_indices(Uvw(v)) {
            Ok(four) => {
                prop_assert_eq!(four[2], -(four[0] + four[1]));
                if let Ok(r) = reduce(v) {
                    prop_assert_eq!(direction_from_four_indices(four), Ok(Uvw(r)));
                }
            }
            Err(Error::ZeroVector { .. }) => prop_assert_eq!(v, [0, 0, 0]),
            Err(Error::Overflow { .. }) => {
                let [u, w2, w] = v.map(i128::from);
                let exact = [2 * u - w2, 2 * w2 - u, -(u + w2), 3 * w];
                prop_assert!(v.contains(&i64::MIN) || reduced_overflows(&exact), "{v:?}");
            }
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn the_zone_axis_obeys_the_zone_law(a in index(), b in index()) {
        match zone_axis(Hkl(a), Hkl(b)) {
            Ok(Some(Uvw(z))) => {
                for h in [a, b] {
                    let s: i128 = (0..3).map(|i| i128::from(h[i]) * i128::from(z[i])).sum();
                    prop_assert_eq!(s, 0);
                }
                prop_assert_eq!(z.iter().fold(0, |g, &x| gcd(g, i128::from(x))), 1);
                prop_assert_eq!(zone_axis(Hkl(b), Hkl(a)), Ok(Some(Uvw(z.map(|x| -x)))));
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
            Err(Error::Overflow { .. }) => {
                let [a0, a1, a2] = a.map(i128::from);
                let [b0, b1, b2] = b.map(i128::from);
                let exact = [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0];
                prop_assert!(a.contains(&i64::MIN) || b.contains(&i64::MIN) || reduced_overflows(&exact));
            }
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn symbolic_indices_read_back_as_written_and_substitute_exactly(
        coefficients in prop::array::uniform3(prop::array::uniform4(prop_oneof![
            4 => -5_i64..=5,
            1 => prop::sample::select(vec![i64::MIN + 1, -(1 << 40), 1 << 40, i64::MAX]),
        ])),
        values in prop::array::uniform3(prop_oneof![
            3 => -1000_i64..=1000,
            1 => prop::sample::select(vec![i64::MIN + 1, -(1 << 62), 1 << 62, i64::MAX]),
        ]),
        four in prop::bool::ANY,
    ) {
        let forms: Vec<IndexForm> = coefficients
            .iter()
            .map(|&[h, k, l, c]| IndexForm::new(h, k, l, c).unwrap())
            .collect();
        let mut parts: Vec<String> = forms.iter().map(ToString::to_string).collect();
        if four {
            parts.insert(2, "i".to_string());
        }
        let text = parts.join(",");
        let indices: SymbolicIndices = text.parse().unwrap();
        prop_assert_eq!(indices.is_four(), four);
        prop_assert_eq!(indices.to_string().parse::<SymbolicIndices>(), Ok(indices));
        let [h, k, l] = values;
        let given = MillerValues { h: Some(h), k: Some(k), l: Some(l) };
        // The exact values, or None where one overflows even i128 (and so does not fit).
        let exact: Vec<Option<i128>> = coefficients
            .iter()
            .map(|&[a, b, c, d]| {
                [(a, h), (b, k), (c, l)]
                    .iter()
                    .try_fold(i128::from(d), |s, &(x, y)| s.checked_add(i128::from(x) * i128::from(y)))
            })
            .collect();
        let fits = exact.iter().all(|x| x.is_some_and(|x| x.unsigned_abs() < 1 << 63));
        let exact: Vec<i128> = exact.into_iter().map(|x| x.unwrap_or(0)).collect();
        // Compared only where the face fits, as the crate does: then the sum is exact.
        let i_ok = !four || !fits || -(i128::from(h) + i128::from(k)) == -(exact[0] + exact[1]);
        match indices.substitute(given) {
            Ok(face) => {
                prop_assert!(fits && i_ok);
                prop_assert_eq!(face.map(i128::from).to_vec(), exact);
            }
            Err(Error::InvalidInput { .. }) => prop_assert!(!i_ok || exact.iter().all(|&x| x == 0)),
            Err(Error::Overflow { .. }) => prop_assert!(!fits),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn four_indices_whose_i_is_minus_h_minus_k_substitute_to_the_face(
        coefficients in prop::array::uniform3(prop::array::uniform4(-5_i64..=5)),
        values in prop::array::uniform3(-1000_i64..=1000),
    ) {
        // The third index written as the form −(first + second): consistent for every value.
        let [a, b, c] = coefficients;
        let i: [i64; 4] = std::array::from_fn(|n| -(a[n] + b[n]));
        let form = |x: [i64; 4]| IndexForm::new(x[0], x[1], x[2], x[3]).unwrap().to_string();
        let text = format!("{},{},{},{}", form(a), form(b), form(i), form(c));
        let indices: SymbolicIndices = text.parse().unwrap();
        prop_assert!(indices.is_four());
        let [h, k, l] = values;
        let given = MillerValues { h: Some(h), k: Some(k), l: Some(l) };
        let face = [a, b, c].map(|[x, y, z, d]| x * h + y * k + z * l + d);
        match indices.substitute(given) {
            Ok(got) => prop_assert_eq!(got, face),
            Err(Error::InvalidInput { .. }) => prop_assert_eq!(face, [0, 0, 0]),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }
}

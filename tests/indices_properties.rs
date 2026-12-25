//! Indices convert back and forth, reduce to coprime integers, obey the zone law, and give an
//! overflow, never a panic or a wrapped value, at the ends of the range.

use proptest::prelude::*;
use symcrys::{Error, Hkil, Hkl, SymbolicDirection, SymbolicIndex, SymbolicIndices, Uvtw, Uvw};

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
        match Hkl(v).reduced().map(|h| h.0) {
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
        match Hkl(v).to_hkil() {
            Ok(four) => {
                prop_assert_eq!(Hkil::new(four.indices()), Ok(four));
                prop_assert_eq!(four.to_hkl(), Hkl(v));
            }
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
        match Uvw(v).to_uvtw() {
            Ok(four) => {
                let [u, w2, t, _] = four.indices();
                prop_assert_eq!(t, -(u + w2));
                prop_assert_eq!(Uvtw::new(four.indices()), Ok(four));
                if let Ok(r) = Uvw(v).reduced() {
                    prop_assert_eq!(four.to_uvw(), Ok(r));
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
        match Hkl(a).zone_axis(Hkl(b)) {
            Ok(Some(Uvw(z))) => {
                for h in [a, b] {
                    let s: i128 = (0..3).map(|i| i128::from(h[i]) * i128::from(z[i])).sum();
                    prop_assert_eq!(s, 0);
                }
                prop_assert_eq!(z.iter().fold(0, |g, &x| gcd(g, i128::from(x))), 1);
                prop_assert_eq!(Hkl(b).zone_axis(Hkl(a)), Ok(Some(Uvw(z.map(|x| -x)))));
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
        let forms: Vec<SymbolicIndex<3>> = coefficients
            .iter()
            .map(|&[h, k, l, c]| SymbolicIndex::new([h, k, l], c).unwrap())
            .collect();
        let mut parts: Vec<String> = forms.iter().map(ToString::to_string).collect();
        // The third index −(first + second), where it can be written.
        let [first, second, _] = coefficients.map(|form| form.map(i128::from));
        let third: Vec<i64> = first
            .iter()
            .zip(&second)
            .filter_map(|(a, b)| i64::try_from(-(a + b)).ok().filter(|&i| i != i64::MIN))
            .collect();
        let four = four && third.len() == 4;
        if four {
            let i = SymbolicIndex::new([third[0], third[1], third[2]], third[3]).unwrap();
            parts.insert(2, i.to_string());
        }
        let text = parts.join(",");
        let indices: SymbolicIndices<3> = text.parse().unwrap();
        prop_assert_eq!(indices.has_i(), four);
        prop_assert_eq!(indices.to_string().parse::<SymbolicIndices<3>>(), Ok(indices));
        let [h, k, l] = values;
        let given = Hkl(values);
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
        match indices.substitute(given) {
            Ok(face) => {
                prop_assert!(fits);
                prop_assert_eq!(face.0.map(i128::from).to_vec(), exact);
            }
            Err(Error::InvalidInput { .. }) => prop_assert!(exact.iter().all(|&x| x == 0)),
            Err(Error::Overflow { .. }) => prop_assert!(!fits),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn directions_in_letters_are_read_back_and_hold_what_their_letters_give(
        rows in prop::array::uniform3(prop::array::uniform3(-5_i64..=5)),
        values in prop::array::uniform3(-1000_i64..=1000),
    ) {
        let index = |row: &[i64; 3]| -> String {
            let terms = row.iter().zip(["u", "v", "w"]).filter(|&(&x, _)| x != 0);
            let text = terms.map(|(x, letter)| format!("{x:+}{letter}")).collect::<Vec<_>>().concat();
            if text.is_empty() { "0".to_string() } else { text.trim_start_matches('+').to_string() }
        };
        let text = format!("[{}]", rows.each_ref().map(index).join(","));
        let read = text.parse::<SymbolicDirection<3>>();
        if rows == [[0; 3]; 3] {
            prop_assert!(matches!(read, Err(Error::ZeroVector { .. })), "{text}");
            return Ok(());
        }
        let directions = read.unwrap();
        prop_assert_eq!(directions.coefficients().rows(), &rows);
        prop_assert_eq!(directions.to_string().parse::<SymbolicDirection<3>>(), Ok(directions));
        let exact = rows.map(|row| row.iter().zip(&values).map(|(a, b)| a * b).sum::<i64>());
        match directions.substitute(Uvw(values)) {
            Ok(d) => {
                prop_assert_eq!(d, Uvw(exact));
                prop_assert_eq!(directions.contains(d), Ok(true));
            }
            Err(Error::InvalidInput { .. }) => prop_assert_eq!(exact, [0; 3]),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }

    #[test]
    fn four_indices_are_read_where_the_third_is_minus_the_sum_of_the_first_two(
        coefficients in prop::array::uniform3(prop::array::uniform4(-5_i64..=5)),
        values in prop::array::uniform3(-1000_i64..=1000),
        off in (0_usize..4, prop_oneof![-3_i64..=-1, 1_i64..=3]),
    ) {
        let [a, b, c] = coefficients;
        let i: [i64; 4] = std::array::from_fn(|n| -(a[n] + b[n]));
        let form = |[h, k, l, c]: [i64; 4]| SymbolicIndex::new([h, k, l], c).unwrap().to_string();
        let text = |i| format!("{},{},{},{}", form(a), form(b), form(i), form(c));
        // A third index that differs in one coefficient or in the constant is refused.
        let mut other = i;
        other[off.0] += off.1;
        let refused = matches!(
            text(other).parse::<SymbolicIndices<3>>(),
            Err(Error::InvalidInput { .. })
        );
        prop_assert!(refused);
        let indices: SymbolicIndices<3> = text(i).parse().unwrap();
        prop_assert!(indices.has_i());
        let [h, k, l] = values;
        let given = Hkl(values);
        let face = [a, b, c].map(|[x, y, z, d]| x * h + y * k + z * l + d);
        match indices.substitute(given) {
            Ok(got) => prop_assert_eq!(got, Hkl(face)),
            Err(Error::InvalidInput { .. }) => prop_assert_eq!(face, [0, 0, 0]),
            Err(e) => prop_assert!(false, "{e}"),
        }
    }
}

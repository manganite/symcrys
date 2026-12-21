//! A linear form in letters reads as the same value whatever the order of its terms, the constant
//! anywhere among them, and every form the crate writes reads back, at the ends of the range too:
//! coordinates with rational constants, symbolic Miller indices with integer ones. A single index
//! of a line reads back as written, and digits side by side with a leading zero are refused on a
//! line and read as indices of one digit each in more dimensions.

use proptest::prelude::*;
use symcrys::{Coordinates, Error, Hkl, Matrix, Rational, SymbolicIndex, Uvw, Vector};

fn coefficient() -> impl Strategy<Value = i64> + Clone {
    prop_oneof![
        6 => -3_i64..=3,
        1 => any::<i64>(),
        1 => prop::sample::select(vec![i64::MIN, i64::MIN + 1, i64::MAX]),
    ]
}

fn constant() -> impl Strategy<Value = Rational> + Clone {
    (
        prop_oneof![3 => -7_i64..=7, 1 => -i64::MAX..=i64::MAX],
        prop_oneof![3 => 1_i64..=12, 1 => 1..=i64::MAX],
    )
        .prop_map(|(n, d)| Rational::new(n, d).expect("a fraction in range"))
}

/// The term of a letter with its coefficient, its sign always written (`+2x`, `-y`), or `None`
/// for a zero coefficient.
fn term(coefficient: i64, letter: char) -> Option<String> {
    let sign = if coefficient < 0 { '-' } else { '+' };
    match coefficient.unsigned_abs() {
        0 => None,
        1 => Some(format!("{sign}{letter}")),
        m => Some(format!("{sign}{m}{letter}")),
    }
}

/// The terms joined in the order `order` (a permutation of their places, taken modulo their
/// number), the leading `+` dropped; `0` without terms.
fn joined(mut terms: Vec<String>, order: &[usize]) -> String {
    let mut out = String::new();
    for &o in order {
        if terms.is_empty() {
            break;
        }
        out.push_str(&terms.remove(o % terms.len()));
    }
    out.extend(terms);
    match out.strip_prefix('+') {
        Some(rest) => rest.to_string(),
        None if out.is_empty() => "0".to_string(),
        None => out,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn coordinates_read_in_any_order_of_their_terms(
        rows in prop::array::uniform3(prop::array::uniform3(coefficient())),
        constants in prop::array::uniform3(constant()),
        orders in prop::array::uniform3(prop::array::uniform4(0_usize..4)),
    ) {
        let coordinates = Coordinates::<3> {
            linear: Matrix::new(rows),
            constant: Vector::new(constants),
        };
        prop_assert_eq!(coordinates.to_string().parse(), Ok(coordinates));
        let forms: Vec<String> = rows
            .iter()
            .zip(constants)
            .zip(orders)
            .map(|((row, c), order)| {
                let mut terms: Vec<String> =
                    row.iter().zip("xyz".chars()).filter_map(|(&a, l)| term(a, l)).collect();
                if !c.is_zero() {
                    let sign = if c.signum() < 0 { "" } else { "+" };
                    terms.push(format!("{sign}{c}"));
                }
                joined(terms, &order)
            })
            .collect();
        let text = forms.join(",");
        prop_assert_eq!(text.parse(), Ok(coordinates), "{}", text);
    }

    #[test]
    fn symbolic_indices_read_in_any_order_of_their_terms(
        coefficients in prop::array::uniform3(coefficient()),
        constant in coefficient(),
        order in prop::array::uniform4(0_usize..4),
    ) {
        let mut terms: Vec<String> = coefficients
            .iter()
            .zip("hkl".chars())
            .filter_map(|(&a, l)| term(a, l))
            .collect();
        if constant != 0 {
            let sign = if constant < 0 { '-' } else { '+' };
            terms.push(format!("{sign}{}", constant.unsigned_abs()));
        }
        let text = joined(terms, &order);
        match SymbolicIndex::new(coefficients, constant) {
            Ok(index) => {
                prop_assert_eq!(index.to_string().parse(), Ok(index));
                prop_assert_eq!(text.parse(), Ok(index), "{}", text);
            }
            // A coefficient or a constant of magnitude 2⁶³ is no index, read or made.
            Err(e) => prop_assert_eq!(
                text.parse::<SymbolicIndex<3>>(),
                Err(e.with_operation("SymbolicIndex::from_str"))
            ),
        }
    }

    #[test]
    fn a_single_index_of_a_line_reads_back_and_a_leading_zero_is_refused(
        x in any::<i64>().prop_filter("an index", |&x| x != i64::MIN),
        digits in prop::array::uniform2(0_i64..=9),
    ) {
        prop_assert_eq!(Uvw([x]).to_string().parse(), Ok(Uvw([x])));
        prop_assert_eq!(Hkl([x]).to_string().parse(), Ok(Hkl([x])));
        // Three digits with a leading 0 are three indices, refused on a line.
        let [a, b] = digits;
        let text = format!("[0{a}{b}]");
        prop_assert!(matches!(text.parse::<Uvw<1>>(), Err(Error::Parse { .. })), "{}", text);
        prop_assert_eq!(text.parse::<Uvw<3>>(), Ok(Uvw([0, a, b])));
    }
}

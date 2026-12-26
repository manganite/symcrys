use super::*;
use crate::catalogue::{AffineGroupKey, FriezeGroup, LineGroup, PlaneGroup};
use crate::op::AffineOp;

/// The inequality of the coefficients a and the bound c.
fn of<const N: usize>(coefficients: [i64; N], bound: i64) -> Inequality<N> {
    Inequality {
        coefficients,
        bound,
    }
}

/// Every inequality of the catalogue is read back from its text, and the conditions of a unit hold
/// its inequalities in their order, each once.
fn check_units<K, const N: usize>()
where
    K: AffineGroupKey<Operation = AffineOp<N>>,
{
    for &group in K::ALL {
        for s in K::settings_of(group) {
            let unit = s.asymmetric_unit();
            for e in unit.inequalities() {
                assert_eq!(e.to_string().parse(), Ok(*e), "{s:?}");
                assert_eq!(e.to_string().replace('≤', "<=").parse(), Ok(*e), "{s:?}");
            }
            let conditions = unit.conditions();
            let held: Vec<Inequality<N>> = conditions
                .iter()
                .flat_map(|c| c.inequalities().iter().copied())
                .collect();
            assert_eq!(held, unit.inequalities(), "{s:?}");
            let texts: Vec<String> = conditions.iter().map(ToString::to_string).collect();
            assert_eq!(unit.to_string(), texts.join("; "), "{s:?}");
            for c in &conditions {
                if let [one] = c.inequalities() {
                    assert_eq!(c.to_string(), one.to_string(), "{s:?}");
                }
            }
        }
    }
}

#[test]
fn the_inequalities_of_every_unit_read_back_and_stand_in_its_conditions() {
    check_units::<PlaneGroup, 2>();
    check_units::<FriezeGroup, 2>();
    check_units::<LineGroup, 1>();
}

/// The conditions of a unit made of these inequalities, `[a, b, c]` for a·x + b·y ≤ c.
fn conditions_of(rows: &[[i64; 3]]) -> Vec<String> {
    let inequalities = rows.iter().map(|&[a, b, c]| of([a, b], c)).collect();
    let unit: AsymmetricUnit<2> = AsymmetricUnit::new(inequalities);
    unit.conditions().iter().map(ToString::to_string).collect()
}

/// An upper bound joins the bound of the same coordinate before it, a lower one never: in orders
/// that no unit of the catalogue has.
#[test]
fn only_an_upper_bound_joins_the_inequality_before_it() {
    // x ≤ 1; 0 ≤ x; 0 ≤ y; -1 ≤ y; y ≤ 1: an upper bound, then a lower one of the same coordinate,
    // two lower ones, and an upper one that joins the second.
    let rows = [[1, 0, 1], [-1, 0, 0], [0, -1, 0], [0, -1, 1], [0, 1, 1]];
    assert_eq!(
        conditions_of(&rows),
        ["x ≤ 1", "0 ≤ x", "0 ≤ y", "-1 ≤ y ≤ 1"]
    );
    // Three upper bounds are one `min`; one after a double inequality begins a condition.
    let rows = [
        [0, 1, 1],
        [1, 1, 1],
        [-1, 1, 0],
        [-1, 0, 0],
        [1, 0, 1],
        [2, 0, 1],
        [0, -1, 0],
    ];
    assert_eq!(
        conditions_of(&rows),
        ["y ≤ min(1, 1 - x, x)", "0 ≤ x ≤ 1", "x ≤ 1/2", "0 ≤ y"]
    );
}

#[test]
fn an_inequality_is_solved_for_one_coordinate() {
    for (e, text) in [
        (of([2, 0, 0], 1), "x ≤ 1/2"),
        (of([-1, 0, 0], 0), "0 ≤ x"),
        (of([0, 0, -8], 1), "-1/8 ≤ z"),
        (of([1, 1, 0], 1), "y ≤ 1 - x"),
        (of([2, 2, 0], 1), "y ≤ 1/2 - x"),
        (of([1, -2, 0], 0), "x ≤ 2y"),
        (of([-1, 2, 0], 0), "y ≤ x/2"),
        (of([-2, 3, 0], 0), "y ≤ 2x/3"),
        (of([2, -1, 0], 1), "x ≤ (1 + y)/2"),
        (of([2, 1, 3], -1), "z ≤ (-1 - 2x - y)/3"),
        (of([1, -1, 1], 0), "z ≤ y - x"),
        (of([-1, -1, 0], -1), "1 - x ≤ y"),
        (of([-1, -3, 0], 0), "-x/3 ≤ y"),
        (of([0, 1, 0], 0), "y ≤ 0"),
        (of([0, 1, 0], -3), "y ≤ -3"),
    ] {
        assert_eq!(e.to_string(), text);
        assert_eq!(text.parse(), Ok(e), "{text}");
    }
}

#[test]
fn an_inequality_is_read_solved_for_any_coordinate_or_for_none() {
    let expected = of([2, -1], 1);
    for text in [
        "x ≤ (1 + y)/2",
        "x<=(1+y)/2",
        " x  <=  ( y + 1 ) / 2 ",
        "x ≤ 1/2 + 1/2y",
        "x ≤ 1/2(1 + y)",
        "2x ≤ 1 + y",
        "2x - y ≤ 1",
        "2x - 1 ≤ y",
        "4x - 2y ≤ 2",
        "-1 ≤ y - 2x",
        "-y/2 ≤ 1/2 - x",
        "0 ≤ -(2x - 1 - y)",
        "x - y/2 ≤ 1/2",
        "2x/3 ≤ (1 + y)/3",
        "x/3 - y/6 ≤ 1/6",
    ] {
        assert_eq!(text.parse(), Ok(expected), "{text}");
    }
}

#[test]
fn other_texts_are_refused_with_what_is_wrong() {
    let operation = "Inequality::from_str";
    for text in [
        "",
        "x",
        "x ≤",
        "≤ 1",
        "x < 1",
        "x ≥ 0",
        "x = 1",
        "0 ≤ x ≤ 1/2",
        "0 <= x <= 1/2",
        "y ≤ min(1 - x, 2x)",
        "x ≤ 1 2",
        "2 x ≤ 1",
        "x y ≤ 1",
        "x ≤ (1 + y",
        "x ≤ 1 + y)/2",
        "x ≤ (1 + y)/2/2",
        "x ≤ (1 + y)/",
        "x ≤ y/x",
        "1/2x/3 ≤ 1",
        "x ≤ y/2/3",
        "x ≤ y/",
        "x/1.5 ≤ 1",
        "3.x/2 ≤ 1",
        "x ≤ 1; y ≤ 1",
        "h ≤ 1",
    ] {
        let refused = text.parse::<Inequality<2>>();
        assert!(
            matches!(refused, Err(Error::Parse { operation: o, .. }) if o == operation),
            "{text}: {refused:?}"
        );
    }
    let message = |text: &str| text.parse::<Inequality<2>>().unwrap_err().to_string();
    assert!(
        message("0 ≤ x ≤ 1/2").ends_with(
            "one inequality in the coordinates x, y, two sums of terms with ≤ or <= between \
             them, such as x ≤ 1/2 (0 ≤ x ≤ 1/2 is two of them)"
        ),
        "{}",
        message("0 ≤ x ≤ 1/2")
    );
    assert!(message("z ≤ 1").ends_with("; z is no letter of dimension 2"));
    assert!(message("x + x ≤ 1").contains("x stands twice in x+x"));
    assert!(message("x ≤ 0.5").contains("0.5 is a decimal"));
    assert!(message("0x ≤ 1").contains("a coefficient that is zero"));
    // The side is quoted as it was given, without its white space.
    assert!(message("x ≤ y/2 + y/2").contains("y stands twice in y/2+y/2,"));
    assert!(message("0x/2 ≤ 1").contains("; 0x/2 has a coefficient that is zero"));
    assert!(message("x ≤ (1 + y + 1)/2").contains("; (1+y+1)/2 has two constants"));
    assert!(message("x/1.5 ≤ 1").contains("; 1.5 is a decimal"));
    assert!(!message("3.x/2 ≤ 1").contains("decimal"));
    for text in ["0 ≤ 1", "x ≤ x + 1", "x - y ≤ x - y"] {
        let refused = text.parse::<Inequality<2>>();
        assert!(matches!(refused, Err(Error::InvalidInput { .. })), "{text}");
    }
    for text in ["x ≤ 1/0", "x ≤ (1 + y)/0", "x/0 ≤ 1"] {
        assert_eq!(
            text.parse::<Inequality<2>>(),
            Err(Error::DivisionByZero { operation }),
            "{text}"
        );
    }
}

/// The fields are a caller's: every value is written, and a text whose numbers fit is read exactly,
/// also where they do not fit on the way.
#[test]
fn the_largest_numbers_are_written_and_read_exactly() {
    let n = i64::MAX;
    for e in [of([n, 1], n - 1), of([-n, -1], n), of([1, -n], -n)] {
        assert_eq!(e.to_string().parse(), Ok(e), "{e}");
    }
    assert_eq!(
        of([i64::MIN, 0], i64::MIN).to_string(),
        "1 ≤ x",
        "−2⁶³x ≤ −2⁶³"
    );
    assert_eq!(
        of([3, i64::MIN], i64::MIN).to_string(),
        "x ≤ (9223372036854775808y - 9223372036854775808)/3"
    );
    // −2⁶³ is written, but a number read has a magnitude below 2⁶³.
    let least = of([1, 0], i64::MIN);
    assert_eq!(least.to_string(), "x ≤ -9223372036854775808");
    assert_eq!(
        least.to_string().parse::<Inequality<2>>(),
        Err(Error::Overflow {
            operation: "Inequality::from_str"
        })
    );
    assert_eq!(of([0, 0], 2).to_string(), "0 ≤ 2");
    // A number beyond 2⁶³ on the way, as a coefficient and as the constant.
    assert_eq!(
        "1/18446744073709551616x ≤ 1/18446744073709551616".parse(),
        Ok(of([1, 0], 1))
    );
    assert_eq!(
        format!("{n}x ≤ {n}y + {n}").parse(),
        Ok(of([1, -1], 1)),
        "a common factor"
    );
    assert_eq!(
        format!("1/{n}x ≤ 1/{}y", n - 1).parse::<Inequality<2>>(),
        Ok(of([n - 1, -n], 0))
    );
    assert_eq!(
        format!("1/{n}x ≤ 1/{}y + 1", n - 1).parse::<Inequality<2>>(),
        Err(Error::Overflow {
            operation: "Inequality::from_str"
        })
    );
}

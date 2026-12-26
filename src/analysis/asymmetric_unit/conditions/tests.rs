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

/// Litvin, _Magnetic Space Groups_ (2007), Table 3-1D, prints the units of the line groups in the
/// coordinate z or x; on the line of the crate it is x.
#[test]
fn the_units_of_the_line_groups_are_those_of_print() {
    let text = |g: LineGroup| g.standard_setting().asymmetric_unit().to_string();
    assert_eq!(text(LineGroup::P1), "0 ≤ x ≤ 1");
    assert_eq!(text(LineGroup::Pm), "0 ≤ x ≤ 1/2");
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
    assert_eq!(of([0, 0], 2).to_string(), "0 ≤ 2");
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

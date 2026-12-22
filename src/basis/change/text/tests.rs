//! The text form of a change of coordinates: written as ITA eq. (1.5.1.8) and Vol. A1 write it,
//! read back as the same change, read in the spellings of print, and refused otherwise.

use super::*;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn change<const N: usize>(
    columns: [[Rational; N]; N],
    shift: [Rational; N],
) -> CoordinateChange<N> {
    let rows = std::array::from_fn(|i| std::array::from_fn(|j| columns[j][i]));
    CoordinateChange::new(Matrix::new(rows), Vector::new(shift)).unwrap()
}

fn integers<const N: usize>(columns: [[i64; N]; N]) -> CoordinateChange<N> {
    change(columns.map(|c| c.map(|x| r(x, 1))), [Rational::ZERO; N])
}

fn read<const N: usize>(text: &str) -> Result<CoordinateChange<N>> {
    text.parse()
}

#[test]
fn changes_are_written_as_the_basis_then_the_origin() {
    let z = Rational::ZERO;
    assert_eq!(CoordinateChange::<1>::identity().to_string(), "a;0");
    assert_eq!(CoordinateChange::<2>::identity().to_string(), "a,b;0,0");
    assert_eq!(CoordinateChange::<3>::identity().to_string(), "a,b,c;0,0,0");
    assert_eq!(
        integers([[1, -1, 0], [1, 2, 0], [0, 0, 1]]).to_string(),
        "a-b,a+2b,c;0,0,0"
    );
    let t = |n| r(n, 3);
    let q = change(
        [
            [t(2), t(1), t(1)],
            [t(-1), t(1), t(1)],
            [t(-1), t(-2), t(1)],
        ],
        [z; 3],
    );
    assert_eq!(q.to_string(), "1/3(2a+b+c),1/3(-a+b+c),1/3(-a-2b+c);0,0,0");
    let quarter = r(1, 4);
    let shifted = change(
        [[r(1, 1), z, z], [z, r(1, 1), z], [z, z, r(1, 1)]],
        [quarter; 3],
    );
    assert_eq!(shifted.to_string(), "a,b,c;1/4,1/4,1/4");
}

#[test]
fn a_fraction_stands_before_the_vector_and_integers_as_they_are() {
    let z = Rational::ZERO;
    let one = r(1, 1);
    for (vector, written) in [
        // A vector of integers is written as it is, also with a common factor.
        ([r(2, 1), r(2, 1), z], "2a+2b"),
        // One term: the fraction before its letter, with the sign before it.
        ([r(2, 3), z, z], "2/3a"),
        ([z, z, r(1, 3)], "1/3c"),
        ([z, r(-1, 2), z], "-1/2b"),
        // Several: the content, the greatest common divisor of the numerators over the least
        // common multiple of the denominators, before the sum of integer multiples.
        ([r(1, 2), one, z], "1/2(a+2b)"),
        ([r(-1, 2), r(-1, 2), z], "1/2(-a-b)"),
        ([r(2, 3), r(4, 3), z], "2/3(a+2b)"),
        ([r(1, 2), r(1, 3), z], "1/6(3a+2b)"),
        ([r(-3, 4), r(1, 6), r(5, 2)], "1/12(-9a+2b+30c)"),
    ] {
        // The vector as the basis vector j of its first entry that is not zero, the others kept.
        let j = vector.iter().position(|x| !x.is_zero()).unwrap();
        let mut columns = [[z, z, z]; 3];
        for (k, column) in columns.iter_mut().enumerate() {
            column[k] = one;
        }
        columns[j] = vector;
        let c = change(columns, [z; 3]);
        let text = c.to_string();
        let basis = text.split(';').next().unwrap();
        assert_eq!(basis.split(',').nth(j), Some(written), "{text}");
        assert_eq!(read::<3>(&text), Ok(c), "{text}");
    }
}

/// The decimal digits of `digits` times `k`, by long multiplication, independently of the crate.
fn times(digits: &str, k: u64) -> String {
    let mut carry = 0_u128;
    let mut out: Vec<u8> = Vec::new();
    for d in digits.bytes().rev() {
        let x = u128::from(d - b'0') * u128::from(k) + carry;
        out.push(b'0' + u8::try_from(x % 10).unwrap());
        carry = x / 10;
    }
    while carry > 0 {
        out.push(b'0' + u8::try_from(carry % 10).unwrap());
        carry /= 10;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

#[test]
fn every_change_is_written_exactly_at_the_ends_of_the_range() {
    // Three coprime denominators near 2⁶³, whose least common multiple, their product, is about
    // 2¹⁸⁹, beyond i128: the content and the integers it multiplies are computed in wide integers
    // and written in full.
    let (d1, d2, d3) = (i64::MAX, i64::MAX - 1, i64::MAX - 2);
    let z = Rational::ZERO;
    let one = r(1, 1);
    let column = [r(1, d1), r(-1, d2), r(1, d3)];
    let c = change(
        [column, [z, one, z], [z, z, one]],
        [r(-1, d1), r(i64::MAX, 1), z],
    );
    let u = |x: i64| u64::try_from(x).unwrap();
    let product = |a: i64, b: i64| (u128::from(u(a)) * u128::from(u(b))).to_string();
    let lcm = times(&product(d1, d2), u(d3));
    let first = format!(
        "1/{lcm}({}a-{}b+{}c)",
        product(d2, d3),
        product(d1, d3),
        product(d1, d2)
    );
    assert_eq!(c.to_string(), format!("{first},b,c;-1/{d1},{},0", i64::MAX));
    assert_eq!(read::<3>(&c.to_string()), Ok(c));
    // The largest numerators and denominators of the fractions.
    let extreme = change(
        [
            [r(i64::MAX, 1), z, z],
            [z, r(-i64::MAX, d2), z],
            [z, z, r(1, d3)],
        ],
        [r(-i64::MAX, d1), r(i64::MAX, d2), z],
    );
    assert_eq!(read::<3>(&extreme.to_string()), Ok(extreme));
}

#[test]
fn the_spellings_of_print_are_read_as_the_change() {
    let written = "a-b,a+b,2c;0,0,1/2";
    let c: CoordinateChange<3> = read(written).unwrap();
    for spelling in [
        "(a-b,a+b,2c;0,0,1/2)",
        "(a \u{2212} b, a + b, 2c; 0, 0, 1/2)",
        "a\u{2010}b,a+b,2c;0,0,1/2",
        "-b+a,b+a,2c;0,0,1/2",
        "a-b,a+b,2c;0,0,2/4",
        "a+b\u{305},a+b,2c;0,0,1/2",
        "a+b\u{304},b+a,2c;0,0,1/2",
    ] {
        assert_eq!(read::<3>(spelling), Ok(c), "{spelling}");
    }
    // Without the shift, the shift 0.
    assert_eq!(read::<3>("a-b,a+b,2c"), read::<3>("a-b,a+b,2c;0,0,0"));
    assert_eq!(read::<2>("(b,a)"), Ok(integers([[0, 1], [1, 0]])));
    // An overbar over a letter, also with a macron, and over a term with a fraction.
    assert_eq!(read::<3>("b,a,c\u{305}"), read::<3>("b,a,-c"));
    assert_eq!(read::<3>("\u{101},b,c"), read::<3>("-a,b,c"));
    assert_eq!(read::<3>("(\u{101}+b)/2,b,c"), read::<3>("(-a+b)/2,b,c"));
    assert_eq!(read::<3>("1/2a\u{305}+b,b,c"), read::<3>("-1/2a+b,b,c"));
    // A fraction on each term, after the vector, or before it with a sign.
    let half = r(1, 2);
    let z = Rational::ZERO;
    let one = r(1, 1);
    let mixed = change([[half, one, z], [z, half, half], [z, z, one]], [z; 3]);
    for spelling in [
        "1/2a+b,1/2b+1/2c,c",
        "1/2(a+2b),(b+c)/2,c",
        "b+1/2a,1/2c+1/2b,1c",
        "1/2(2b+a),1/2(b+c),2/2c",
    ] {
        assert_eq!(read::<3>(spelling), Ok(mixed), "{spelling}");
    }
    assert_eq!(read::<1>("-1/2(a);1/4"), read::<1>("-1/2a;1/4"));
    assert_eq!(read::<2>("2(a+b),b"), read::<2>("2a+2b,b"));
    // Before the parentheses a number, a sign or nothing; after them a divisor or nothing.
    assert_eq!(read::<3>("(a+b),b,c"), read::<3>("a+b,b,c"));
    assert_eq!(read::<3>("-(a+b),b,c"), read::<3>("-a-b,b,c"));
    assert_eq!(read::<3>("-(a+b)/2,b,c"), read::<3>("1/2(-a-b),b,c"));
    assert_eq!(read::<3>("2(a+b)/3,b,c"), read::<3>("2/3(a+b),b,c"));
}

#[test]
fn other_texts_are_refused_with_what_is_wrong() {
    let refusal = |t: &str| read::<3>(t).unwrap_err();
    for bad in [
        "",
        "a,b",
        "a,b,c,a",
        "a,b,c;0,0",
        "a,b,c;0,0,0,0",
        "a,b,c;0;0,0",
        "a,b,c;x,0,0",
        "a,b,c;+1/2,0,0",
        "a,b,c;1/,0,0",
        "a,b,c;1 2,0,0",
        "a,b,2 c",
        "1/2((a+b)),b,c",
        "1/2(a+b)c,b,c",
        "(a+b)/2b,b,c",
        "(a+b)/-2,b,c",
        "1/2a/2,b,c",
        "x,y,z",
        "a;0",
        "a,b,c;0,0,0)",
        "((a,b,c;0,0,0)",
        "[a,b,c]",
    ] {
        assert!(
            matches!(
                refusal(bad),
                Error::Parse {
                    operation: "CoordinateChange::from_str",
                    ..
                }
            ),
            "{bad}: {:?}",
            refusal(bad)
        );
    }
    let message = |t: &str| refusal(t).to_string();
    assert!(
        message("a+1/2,b,c").ends_with(
            "; a+1/2 has a constant term, which a basis vector does not have: the origin shift \
             follows the semicolon"
        ),
        "{}",
        message("a+1/2,b,c")
    );
    assert!(message("a+a,b,c").contains("; a stands twice in a+a"));
    assert!(message("a+0b,b,c").contains("; a+0b has a coefficient that is zero"));
    assert!(message("0(a+b),b,c").contains("; 0(a+b) has a coefficient that is zero"));
    assert_eq!(read::<3>("a,b,c;0.000,-0,0/2"), read::<3>("a,b,c"));
    assert!(
        read::<2>("a,c")
            .unwrap_err()
            .to_string()
            .ends_with("; c is no letter of dimension 2")
    );
    // What the text should be, with an example that the crate writes.
    let expected = message("q");
    assert!(
        expected.starts_with(
            "CoordinateChange::from_str: \"q\" is not a change of coordinates: the new basis \
             vectors, one for each of a, b, c,"
        ),
        "{expected}"
    );
    assert!(
        expected.ends_with("such as 1/2(a+b+c),b,c;0,0,1/2"),
        "{expected}"
    );
    assert!(
        read::<1>("q")
            .unwrap_err()
            .to_string()
            .ends_with("such as 1/2a;1/2")
    );
    assert!(
        read::<2>("q")
            .unwrap_err()
            .to_string()
            .ends_with("such as 1/2(a+b),b;0,1/2")
    );
}

#[test]
fn a_shift_is_read_from_decimals_as_from_floating_point() {
    for (text, fractions) in [
        ("a,b,c;0.5,0,-0.25", "a,b,c;1/2,0,-1/4"),
        ("a,b,c;0.3333333333,0.666666667,0", "a,b,c;1/3,2/3,0"),
        // With the places written, 0.330 is no rounding of 1/3.
        ("a,b,c;0.330,0.1700,0.0", "a,b,c;33/100,17/100,0"),
        (
            "(a\u{2212}b,a+b,2c; 0.3, 1.0, 0.142857143)",
            "a-b,a+b,2c;3/10,1,1/7",
        ),
    ] {
        assert_eq!(read::<3>(text), read::<3>(fractions), "{text}");
        assert!(read::<3>(text).is_ok(), "{text}");
    }
    let message = |t: &str| read::<1>(t).unwrap_err().to_string();
    // A rounded third or sixth may be that or the decimal.
    for (number, sixth, decimal) in [
        ("0.333", "1/3", "333/1000"),
        ("-0.67", "-2/3", "-67/100"),
        ("1.167", "7/6", "1167/1000"),
    ] {
        let refused = message(&format!("a;{number}"));
        assert!(
            refused.ends_with(&format!(
                "; {number} may be {sixth}, rounded, or {decimal}: write the one that is meant as \
                 a fraction"
            )),
            "{refused}"
        );
    }
    let refused = message("a;0.3333");
    assert!(
        refused.ends_with(
            "; 0.3333 is no fraction written to rounding, within 1e-9 of a fraction with a \
             denominator of at most 1000 (1/4 written as 0.25, 1/3 to ten digits as \
             0.3333333333): write any other number as a fraction"
        ),
        "{refused}"
    );
    // The numbers of a basis vector are integers and fractions.
    for (text, number) in [
        ("0.5a;0", "0.5"),
        ("0.5(a);0", "0.5"),
        ("-1.5a;0", "-1.5"),
        ("(a)/2.0;0", "2.0"),
    ] {
        let refused = message(text);
        assert!(
            refused.contains(&format!("; {number} is a decimal, where a number is")),
            "{refused}"
        );
    }
    for beyond in ["a;9223372036854775808.0", "a;9000000000000000000.5"] {
        assert_eq!(
            read::<1>(beyond),
            Err(Error::Overflow {
                operation: "CoordinateChange::from_str"
            }),
            "{beyond}"
        );
    }
}

#[test]
fn a_denominator_or_a_divisor_of_zero_is_a_division_by_zero_and_the_first_fault_is_reported() {
    for text in [
        "1/0a,b",
        "1/0(a+b),b",
        "(a+b)/0,b",
        "a+1/0,b",
        "a,b;1/0,0",
        "a,b;0,-0/0",
        // Before a later fault, a singular basis among them.
        "1/0a,q",
        "(a+a)/0,b",
        "a,1/0b;q,0",
        "a,a;1/0,0",
    ] {
        assert_eq!(
            read::<2>(text),
            Err(Error::DivisionByZero {
                operation: "CoordinateChange::from_str"
            }),
            "{text}"
        );
    }
    for text in ["1/0a", "q,1/0b", "a+a,b;1/0,0", "a,b;q,1/0", "1/0(a+b,b"] {
        assert!(
            matches!(read::<2>(text), Err(Error::Parse { .. })),
            "{text}"
        );
    }
}

#[test]
fn a_singular_basis_and_values_that_do_not_fit_are_refused() {
    assert_eq!(
        read::<2>("a+b,2a+2b;0,0"),
        Err(Error::Singular {
            operation: "CoordinateChange::from_str"
        })
    );
    let overflow = Err(Error::Overflow {
        operation: "CoordinateChange::from_str",
    });
    let big = "9223372036854775808";
    assert_eq!(read::<1>(&format!("{big}a")), overflow);
    assert_eq!(read::<1>(&format!("a;{big}")), overflow);
    assert_eq!(read::<1>(&format!("1/{big}a")), overflow);
    assert_eq!(read::<1>(&format!("(a)/{big}")), overflow);
    // The product of the factor and a coefficient, and the inverse Q, that do not fit.
    assert_eq!(read::<1>("4611686018427387904(2a)"), overflow);
    assert_eq!(
        read::<2>("4611686018427387904a,b"),
        Ok(change(
            [[r(1 << 62, 1), Rational::ZERO], [Rational::ZERO, r(1, 1)]],
            [Rational::ZERO; 2]
        ))
    );
    // A written number is read as the value it denotes: 2⁶⁴/2 is 2⁶³, which does not fit; 2⁶⁴/4
    // is 2⁶².
    assert_eq!(read::<1>("18446744073709551616/2a"), overflow);
    assert_eq!(
        read::<1>("18446744073709551616/4a").map(|c| c.to_string()),
        Ok("4611686018427387904a;0".to_string())
    );
}

#[test]
fn a_text_of_any_length_is_read_or_refused_in_time_linear_in_its_length() {
    let overflow = Err(Error::Overflow {
        operation: "CoordinateChange::from_str",
    });
    // A megabyte of digits, in a basis vector and in the shift: beyond the bounds, refused from
    // the number of the digits; a megabyte of leading zeros, read as the value.
    let digits = "9".repeat(1 << 20);
    let zeros = "0".repeat(1 << 20);
    let start = std::time::Instant::now();
    assert_eq!(read::<1>(&format!("{digits}a")), overflow);
    assert_eq!(read::<1>(&format!("1/{digits}(a)")), overflow);
    assert_eq!(read::<1>(&format!("(a)/{digits}")), overflow);
    assert_eq!(read::<1>(&format!("a;{digits}")), overflow);
    assert_eq!(read::<1>(&format!("a;1/{digits}")), overflow);
    assert_eq!(
        read::<1>(&format!("{zeros}2a;{zeros}1/{zeros}4")),
        read::<1>("2a;1/4")
    );
    // A megabyte of white space, passed once.
    let spaces = " ".repeat(1 << 20);
    assert_eq!(read::<1>(&format!("a{spaces};{spaces}0")), read::<1>("a;0"));
    let elapsed = start.elapsed();
    assert!(elapsed.as_secs_f64() < 5.0, "{elapsed:?}");
}

/// Whether the change is written without spaces and read back as itself.
fn reads_back<const N: usize>(c: CoordinateChange<N>) {
    let text = c.to_string();
    assert!(!text.contains(' '), "{text}");
    assert_eq!(text.parse(), Ok(c), "{text}");
}

#[test]
fn every_text_written_is_read_back_as_its_change() {
    let z = Rational::ZERO;
    let one = r(1, 1);
    reads_back(change([[r(2, 1)]], [r(1, 4)]));
    reads_back(change([[r(-1, 3)]], [r(-7, 8)]));
    reads_back(change([[z, one], [one, z]], [z, r(1, 2)]));
    reads_back(change(
        [[r(1, 2), r(1, 2)], [r(-1, 2), r(1, 2)]],
        [r(1, 3), r(-2, 3)],
    ));
    reads_back(change(
        [
            [z, r(1, 2), r(1, 2)],
            [r(1, 2), z, r(1, 2)],
            [r(1, 2), r(1, 2), z],
        ],
        [r(1, 4), z, r(-1, 8)],
    ));
}

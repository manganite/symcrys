use super::*;
use crate::op::{AffineOp, Magnetic, NonMagnetic, PointOp};

/// ITA 2016 Tables 3.6.3.1–3.6.3.2, pp. 861–862.
const TABLES_3_6_3: &str =
    include_str!("../../../references/itc/vol-a-2016-tables-3.6.3.1-3.6.3.2.md");

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn magnetic<const N: usize>(
    rows: [[i64; N]; N],
    translation: [Rational; N],
    reverses: bool,
) -> AffineOp<N, Magnetic> {
    SymOp::new(
        Matrix::new(rows),
        Vector::new(translation),
        Magnetic(reverses),
    )
    .unwrap()
}

fn magnetic_point<const N: usize>(rows: [[i64; N]; N], reverses: bool) -> PointOp<N, Magnetic> {
    SymOp::new(Matrix::new(rows), (), Magnetic(reverses)).unwrap()
}

/// The text of the error of reading `text` as a `T`.
fn refusal<T: FromStr<Err = Error> + fmt::Debug>(text: &str) -> String {
    text.parse::<T>()
        .expect_err("the text is refused")
        .to_string()
}

#[test]
fn operations_are_written_as_coordinates_and_magnetic_ones_with_the_image_of_the_moment() {
    let zero = Rational::ZERO;
    // The rotation 3⁺ of hexagonal axes is written as the row of ITA 2016 Table 1.4.2.2 (p. 52)
    // that prints it; the screw rotation 6₁, the 6⁺ of the row x-y,x,z of the same table with the
    // translation 1/6 along c, with its translation (the table prints no translations).
    let three = PointOp::<3>::new(
        Matrix::new([[0, -1, 0], [1, -1, 0], [0, 0, 1]]),
        (),
        NonMagnetic,
    )
    .unwrap();
    let row = crate::tests::seitz::<3>("1.4.2.2", &three.to_string());
    assert_eq!(
        (row.linear, row.symbol.as_str(), row.sense),
        (
            *three.linear_part(),
            "3",
            Some(crate::analysis::Sense::Plus)
        )
    );
    let six = crate::tests::seitz::<3>("1.4.2.2", "x-y,x,z");
    assert_eq!(
        (six.symbol.as_str(), six.sense),
        ("6", Some(crate::analysis::Sense::Plus))
    );
    let screw =
        AffineOp::<3>::new(six.linear, Vector::new([zero, zero, r(1, 6)]), NonMagnetic).unwrap();
    assert_eq!(screw.to_string(), "x-y,x,z+1/6");
    // det(W)·W, negated with time reversal: the moment shows the prime.
    for (rows, reverses, text) in [
        (
            [[-1, 0, 0], [0, -1, 0], [0, 0, -1]],
            true,
            "-x,-y,-z [-u,-v,-w]",
        ),
        (
            [[-1, 0, 0], [0, -1, 0], [0, 0, -1]],
            false,
            "-x,-y,-z [u,v,w]",
        ),
        ([[1, 0, 0], [0, 1, 0], [0, 0, -1]], true, "x,y,-z [u,v,-w]"),
        (
            [[0, -1, 0], [1, -1, 0], [0, 0, 1]],
            false,
            "-y,x-y,z [-v,u-v,w]",
        ),
        ([[1, 0, 0], [0, 1, 0], [0, 0, 1]], true, "x,y,z [-u,-v,-w]"),
    ] {
        assert_eq!(magnetic_point(rows, reverses).to_string(), text);
    }
    assert_eq!(
        magnetic(
            [[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
            [r(1, 2), zero, zero],
            false
        )
        .to_string(),
        "-x+1/2,-y,z [-u,-v,w]"
    );
    // In the plane the moment is [u,v], on the line [u]: on the line det(W)·W is 1.
    assert_eq!(
        magnetic_point([[0, -1], [1, 0]], false).to_string(),
        "-y,x [-v,u]"
    );
    assert_eq!(
        magnetic_point([[-1, 0], [0, 1]], true).to_string(),
        "-x,y [-u,v]"
    );
    assert_eq!(magnetic_point([[-1]], false).to_string(), "-x [u]");
    assert_eq!(magnetic_point([[-1]], true).to_string(), "-x [-u]");
    assert_eq!(magnetic([[1]], [r(1, 2)], true).to_string(), "x+1/2 [-u]");
    let plain: PointOp<1> = SymOp::new(Matrix::new([[-1]]), (), NonMagnetic).unwrap();
    assert_eq!(plain.to_string(), "-x");
}

#[test]
fn the_spellings_of_print_are_read_as_the_operation() {
    let zero = Rational::ZERO;
    let two = magnetic(
        [[-1, 0, 0], [0, -1, 0], [0, 0, 1]],
        [r(1, 2), zero, zero],
        false,
    );
    // The row -x+1/2,-y,z of ITA 2016 Table 3.6.3.2 (p. 862), as transcribed, and spelled as
    // print writes it: the overbars combining (U+0304, U+0305), a macron (U+00AF) and
    // precomposed (ȳ U+0233, ū U+016B), with spaces.
    let general = crate::tests::table(TABLES_3_6_3, "Table 3.6.3.2");
    let printed = crate::tests::row(&general, "Coordinate triplet", "-x+1/2,-y,z");
    let moment = &printed[general.column("Moment").unwrap()];
    let transcribed = format!("{} {moment}", printed[1]);
    assert_eq!(transcribed.parse::<AffineOp<3, Magnetic>>(), Ok(two));
    for text in [
        "-x+1/2,-y,z[-u,-v,w]",
        "x\u{304}+1/2, \u{233}, z [\u{16b}, v\u{305}, w]",
        "x\u{af}+1/2,y\u{304},z [u\u{304},v\u{304},w]",
        "\u{2212}x + 1/2 , \u{2010}y , z  [ \u{2011}u , \u{2212}v , w ]",
        "x\u{304} + 1/2 , y\u{304},z [ u\u{304} , v\u{304},w ]",
        " -x+1 /2,-y,z [-u,-v,w] ",
        "-x+1/2,-y,z,+1",
        "-x+1/2,-y,z, +1",
    ] {
        assert_eq!(text.parse::<AffineOp<3, Magnetic>>(), Ok(two), "{text}");
    }
    // The time reversal as a last entry ±1, in every dimension.
    let primed = magnetic_point([[-1, 0, 0], [0, 1, 0], [0, 0, -1]], true);
    assert_eq!("-x,y,-z,-1".parse(), Ok(primed));
    assert_eq!("x\u{304},y,z\u{304},\u{2212}1".parse(), Ok(primed));
    assert_eq!("-x,y,-z [u,-v,w]".parse(), Ok(primed));
    assert_eq!(
        "-x,y,-1".parse(),
        Ok(magnetic_point([[-1, 0], [0, 1]], true))
    );
    assert_eq!("-x,-1".parse(), Ok(magnetic_point([[-1]], true)));
    assert_eq!("-x,+1".parse(), Ok(magnetic_point([[-1]], false)));
    // An overbar over a term with a coefficient, and over a term after `+`, negates the term.
    let shear = PointOp::<2>::new(Matrix::new([[-1, -2], [0, -1]]), (), NonMagnetic).unwrap();
    assert_eq!("x\u{304}+2y\u{304},y\u{304}".parse(), Ok(shear));
    assert_eq!("2y\u{304}-x,-y".parse(), Ok(shear));
    let shear = PointOp::<2>::new(Matrix::new([[1, 2], [0, 1]]), (), NonMagnetic).unwrap();
    assert_eq!("x+2y,y".parse(), Ok(shear));
}

#[test]
fn the_terms_of_a_coordinate_and_of_the_moment_read_in_any_order() {
    let zero = Rational::ZERO;
    let screw = magnetic(
        [[0, -1, 0], [1, -1, 0], [0, 0, 1]],
        [zero, zero, r(1, 3)],
        true,
    );
    assert_eq!(screw.to_string(), "-y,x-y,z+1/3 [v,-u+v,-w]");
    for text in [
        "-y,-y+x,1/3+z [v,v-u,-w]",
        "-y, x-y, 1/3+z, -1",
        "ȳ,x+ȳ,1/3+z [v,ū+v,w\u{304}]",
    ] {
        assert_eq!(text.parse(), Ok(screw), "{text}");
    }
    let half = AffineOp::<1>::new(Matrix::new([[-1]]), Vector::new([r(1, 2)]), NonMagnetic);
    assert_eq!("1/2-x".parse(), half);
    // A letter or the constant twice, a coefficient that is zero and a letter of another
    // dimension are refused, with what is wrong.
    for (text, wrong) in [
        (
            "x+x,y,z,+1",
            "; x stands twice in x+x, where each letter stands once",
        ),
        ("x,y,z [u,v-v,w]", "; v stands twice in v-v"),
        ("x+1/2-1/2,y,z,-1", "; x+1/2-1/2 has two constants"),
        ("x,0y,z [u,v,w]", "; 0y has a coefficient that is zero"),
    ] {
        let refused = refusal::<AffineOp<3, Magnetic>>(text);
        assert!(refused.contains(wrong), "{refused}");
    }
    assert!(refusal::<PointOp<2>>("x,z").ends_with("; z is no letter of dimension 2"));
    assert!(
        refusal::<PointOp<2, Magnetic>>("x,y [u,w]").ends_with("; w is no letter of dimension 2")
    );
    assert_eq!(
        "x+9223372036854775808,y".parse::<AffineOp<2>>(),
        Err(Error::Overflow {
            operation: "SymOp::from_str"
        })
    );
}

#[test]
fn a_translation_part_is_read_from_decimals_as_from_fractions() {
    for (text, fractions) in [
        ("x+0.5,-y,z", "x+1/2,-y,z"),
        ("-y,x-y,z+0.333", "-y,x-y,z+1/3"),
        ("-y,x-y,z+0.3333333333333333", "-y,x-y,z+1/3"),
        ("0.667-x,y-0.167,z+0.0833", "2/3-x,y-1/6,z+1/12"),
        ("x+1.25,y-12.0,-0.125+z", "x+5/4,y-12,z-1/8"),
        ("x+00.50,y,z", "x+1/2,y,z"),
        (
            " x\u{304} + 0.5 , y\u{304}\u{2212}0.25,z",
            "-x+1/2,-y-1/4,z",
        ),
    ] {
        let op: AffineOp<3> = fractions.parse().unwrap();
        assert_eq!(text.parse(), Ok(op), "{text}");
        assert_eq!(
            format!("{text},-1").parse::<AffineOp<3, Magnetic>>(),
            format!("{fractions},-1").parse(),
            "{text}"
        );
    }
    // What is written is the fraction.
    let op: AffineOp<1, Magnetic> = "x+0.500 [-u]".parse().unwrap();
    assert_eq!(op.to_string(), "x+1/2 [-u]");
}

#[test]
fn a_denominator_of_zero_is_a_division_by_zero_and_the_first_fault_is_reported() {
    let zero = Error::DivisionByZero {
        operation: "SymOp::from_str",
    };
    assert_eq!("x+1/0,-y".parse::<AffineOp<2>>(), Err(zero.clone()));
    assert_eq!("x+1/0,-y".parse::<PointOp<2>>(), Err(zero.clone()));
    assert_eq!("1/0x,-y".parse::<PointOp<2>>(), Err(zero.clone()));
    for text in [
        "x,-y+1/0,-1",
        "x+0/0,-y [u,-v]",
        "x,-y [u+1/0,-v]",
        // Before a later fault of the coordinates, of the moment, of the linear part.
        "x+1/0,q,-1",
        "x+1/0,-y [u,q]",
        "x+1/0,x,+1",
    ] {
        assert_eq!(
            text.parse::<AffineOp<2, Magnetic>>(),
            Err(zero.clone()),
            "{text}"
        );
    }
    // After an earlier one: an entry, the kind of the text, a coordinate, the coordinates before
    // the moment.
    for text in [
        "x+1/0",
        "x+1/0,-y",
        "x+1/0,-y [u,-v",
        "q,-y+1/0,-1",
        "q,-y [u+1/0,-v]",
        "x+1/0 2,-y,-1",
    ] {
        assert!(
            matches!(
                text.parse::<AffineOp<2, Magnetic>>(),
                Err(Error::Parse { .. })
            ),
            "{text}"
        );
    }
    assert!(refusal::<AffineOp<2>>("x+1/0,-y,-1").contains("which has no magnetic moment"));
    // The operation that the coordinates make, before the moment.
    assert!(matches!(
        "x,x [u+1/0,v]".parse::<PointOp<2, Magnetic>>(),
        Err(Error::NotUnimodular { .. })
    ));
    assert!(
        refusal::<PointOp<2, Magnetic>>("x+1/2,y [u+1/0,v]").contains("which has no translation")
    );
}

#[test]
fn a_constant_term_of_zero_drops_out() {
    // As programs write every translation part.
    let half: AffineOp<3> = "x+1/2,y,z+1/4".parse().unwrap();
    for text in [
        "x+0.5,y+0.000,z+0.25",
        "x+1/2,y+0,z+1/4",
        "x+1/2,y-0/1,1/4+z",
        "x+0.500,0.000+y,z+0.250",
        // Within 10⁻⁹ of 0, as in floating point.
        "x+0.5,y+0.0000000001,z+0.25",
    ] {
        assert_eq!(text.parse(), Ok(half), "{text}");
    }
    let two: PointOp<2, Magnetic> = "-x,-y [-u,-v]".parse().unwrap();
    assert_eq!("-x+0,-y+0.0,+1".parse(), Ok(two));
    assert_eq!("-x+0,-y [-u+0,-v]".parse(), Ok(two));
}

#[test]
fn other_decimals_of_an_operation_are_refused_with_what_is_wrong() {
    let affine = |text: &str| refusal::<AffineOp<3>>(text);
    for number in ["0.337", "0.1", "0.33", "0.666", "-0.12", "1.13"] {
        let sign = if number.starts_with('-') { "" } else { "+" };
        let message = affine(&format!("x{sign}{number},y,z"));
        assert!(
            message.ends_with(&format!(
                "; {number} is no multiple of 1/24, neither exactly (0.5, 0.125) nor rounded to 3 \
                 decimals or more (0.333 for 1/3): write any other number as a fraction, such as \
                 1/10 for 0.1"
            )),
            "{message}"
        );
    }
    // A coefficient is an integer.
    assert!(affine("1.0x,y,z").ends_with("; 1.0 is a decimal, where a number is an integer"));
    assert!(
        affine("0.5x\u{304},y,z").ends_with("; -0.5 is a decimal, where a number is an integer")
    );
    assert!(affine("x+0.5+0.25,y,z").contains("; x+0.5+0.25 has two constants"));
    // A point and an exponent stand between digits only, and no white space beside a point.
    for bad in [
        "x+.5,y,z",
        "x+5.,y,z",
        "x+0.5.5,y,z",
        "x+0.5/2,y,z",
        "x+1/2.5,y,z",
        "x+5e-1,y,z",
        "x+5.0e-1,y,z",
        "x+0. 5,y,z",
        "x+0 .5,y,z",
        "x+0,5,y,z",
    ] {
        assert!(
            matches!(bad.parse::<AffineOp<3>>(), Err(Error::Parse { .. })),
            "{bad}"
        );
    }
    // A point operation has no translation, whichever decimal it is given.
    for text in ["x+0.5,y,z", "x+0.337,y,z"] {
        assert!(refusal::<PointOp<3>>(text).contains("which has no translation"));
    }
    // The digits are read as those of a fraction are, below 2¹²⁷.
    let overflow = Err(Error::Overflow {
        operation: "SymOp::from_str",
    });
    let threes = |n: usize| format!("x+0.{}", "3".repeat(n));
    assert_eq!(threes(38).parse::<AffineOp<1>>(), "x+1/3".parse());
    assert_eq!(threes(39).parse::<AffineOp<1>>(), overflow);
    assert_eq!("x+9223372036854775808.0".parse::<AffineOp<1>>(), overflow);
    let start = std::time::Instant::now();
    assert_eq!(threes(1 << 20).parse::<AffineOp<1>>(), overflow);
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn other_texts_and_operations_of_another_kind_are_refused() {
    let parse = |text: &str| {
        matches!(
            text.parse::<AffineOp<3, Magnetic>>(),
            Err(Error::Parse { .. })
        )
    };
    for bad in [
        // Without time reversal; a moment that is no image of [u,v,w]; a moment with a constant.
        "x,y,z",
        "-x,y,-z [u,v,w]",
        "-x,y,-z [x,-y,z]",
        "x,y,z [u+1/2,v,w]",
        "x,y,z [u,v]",
        "x,y,z [u,v,w",
        "x,y,z [u,v,w]]",
        "x,y,z [u,v,w] [u,v,w]",
        // The last entry is +1 or -1, written with its sign, and not beside a moment.
        "x,y,z,1",
        "x,y,z,0",
        "x,y,z,+2",
        "x,y,z,-1 [-u,-v,-w]",
        "x,y,-1",
        // A space between two digits; an overbar over no term or over a negated term.
        "x+1 2,y,z,+1",
        "x+1/2 2,y,z,+1",
        // A space between a digit and a letter, and before an overbar.
        "x+1 y,y,z,+1",
        "x+1/2 y,-y,z,+1",
        "2 x,y,z,+1",
        "x \u{304},y,z,+1",
        "x,y\u{2003}\u{305},z [u,v,w]",
        "x,y,z [u,v \u{305},w]",
        "-x\u{304},y,z,+1",
        "x+1\u{304}/2,y,z,+1",
        "x,y,z\u{304}\u{304},+1",
        "m\u{304},y,z,+1",
        "\u{304}x,y,z,+1",
    ] {
        assert!(parse(bad), "{bad}");
    }
    assert!(" x,y,z [u,v,w] ".parse::<AffineOp<3, Magnetic>>().is_ok());
    // An operation without time reversal has no moment and no last entry.
    for bad in ["-x,y,-z [-u,v,-w]", "x,y,z,+1", "x,y,z,-1"] {
        assert!(
            refusal::<AffineOp<3>>(bad).contains("which has no magnetic moment"),
            "{bad}"
        );
    }
    assert!(refusal::<PointOp<2>>("x,y,+1").contains("which has no magnetic moment"));
    // Also where the moment holds a letter with a macron that is no letter of an operation.
    assert!(refusal::<AffineOp<3>>("x,y,z[u,v,\u{101}]").contains("which has no magnetic moment"));
    // A point operation has no translation.
    assert!(refusal::<PointOp<3>>("x+1/2,y,z").contains("which has no translation"));
    assert!(refusal::<PointOp<1, Magnetic>>("x+1 [u]").contains("which has no translation"));
    // A moment has no constant term, whichever number it is given as.
    for constant in ["1/2", "0.5", "0.337"] {
        let message = refusal::<PointOp<2, Magnetic>>(&format!("x,y [u+{constant},v]"));
        assert!(
            message.ends_with(&format!(
                "; [u+{constant},v] has a constant term, which the image of a magnetic moment does \
                 not have"
            )),
            "{message}"
        );
    }
    // The moment must be the image of [u,v,w]: the text gives both.
    assert!(
        refusal::<PointOp<3, Magnetic>>("-x,y,-z [u,v,w]")
            .contains("after -x,y,-z the moment is [-u,v,-w] or [u,-v,w]")
    );
    // A linear part that is no operation; a text of another dimension.
    assert_eq!(
        "2x,y,z".parse::<PointOp<3>>(),
        Err(Error::NotUnimodular {
            operation: "SymOp::from_str",
            determinant: "2".into()
        })
    );
    assert_eq!(
        "x,x,z [u,u,w]".parse::<PointOp<3, Magnetic>>(),
        Err(Error::NotUnimodular {
            operation: "SymOp::from_str",
            determinant: "0".into()
        })
    );
    for bad in ["x,y", "x,y,z,w", "x", ""] {
        assert!(bad.parse::<PointOp<3>>().is_err(), "{bad}");
    }
    for bad in ["x,y,z", "x,z", "y"] {
        assert!(bad.parse::<AffineOp<1>>().is_err(), "{bad}");
    }
}

#[test]
fn every_operation_reads_back_from_its_text() {
    let zero = Rational::ZERO;
    let big = (1 << 62) + 1;
    let point = PointOp::<2>::new(Matrix::new([[1, big], [0, 1]]), (), NonMagnetic).unwrap();
    assert_eq!(point.to_string().parse(), Ok(point));
    let far = AffineOp::<2>::new(
        Matrix::new([[1, -big], [0, 1]]),
        Vector::new([r(-i64::MAX, i64::MAX - 1), zero]),
        NonMagnetic,
    )
    .unwrap();
    assert_eq!(far.to_string().parse(), Ok(far));
    for reverses in [false, true] {
        let op = magnetic(
            [[0, 1, 0], [1, 0, 0], [0, 0, -1]],
            [zero, r(1, 3), r(-5, 4)],
            reverses,
        );
        assert_eq!(op.to_string().parse(), Ok(op), "{op}");
        let op = magnetic_point([[1, big], [0, 1]], reverses);
        assert_eq!(op.to_string().parse(), Ok(op), "{op}");
    }
}

#[test]
fn a_text_with_a_long_run_of_white_space_is_read_in_time_linear_in_its_length() {
    let spaces = " ".repeat(1 << 20);
    let start = std::time::Instant::now();
    assert_eq!(
        format!("-x{spaces}+1/2").parse::<AffineOp<1>>(),
        "-x+1/2".parse()
    );
    assert_eq!(
        format!("x,{spaces}-y{spaces}[u,{spaces}-v]").parse::<PointOp<2, Magnetic>>(),
        "x,-y [u,-v]".parse()
    );
    assert!(format!("x{spaces}").parse::<PointOp<1>>().is_ok());
    assert!(
        start.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
}

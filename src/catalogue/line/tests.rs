//! The keys of the groups of one dimension are in their order, their data generate the groups ITA
//! 2016 § 2.1.3.16 (p. 172) names, and the generic analyses give them what one dimension has: one
//! symmetry direction, no system, the reflection m ≡ 1̄.

use super::*;
use crate::analysis::descriptions::OperationKind;
use crate::basis::Uvw;
use crate::error::Error;
use crate::math::Rational;

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn every_key_is_at_its_ordinal_and_every_line_group_has_its_number() {
    assert_eq!(
        LinePointGroup::ALL,
        &[LinePointGroup::_1, LinePointGroup::M]
    );
    assert_eq!(LineGroup::ALL, &[LineGroup::P1, LineGroup::Pm]);
    for (i, &p) in LinePointGroup::ALL.iter().enumerate() {
        assert_eq!(p.ordinal(), i);
    }
    for (i, &g) in LineGroup::ALL.iter().enumerate() {
        assert_eq!(g.ordinal(), i);
        assert_eq!(usize::from(g.number()), i + 1);
    }
}

#[test]
fn every_group_of_one_dimension_has_one_setting() {
    for &p in LinePointGroup::ALL {
        assert_eq!(p.settings(), &[p.standard_setting()]);
        assert_eq!(p.setting(1), Ok(p.standard_setting()));
        assert_eq!(
            p.setting(2),
            Err(Error::UnknownSetting {
                operation: "LinePointGroup::setting",
                number: 2,
                count: 1
            })
        );
    }
    for &g in LineGroup::ALL {
        assert_eq!(g.settings(), &[g.standard_setting()]);
        assert_eq!(
            g.setting(0),
            Err(Error::UnknownSetting {
                operation: "LineGroup::setting",
                number: 0,
                count: 1
            })
        );
    }
}

#[test]
fn the_point_groups_are_the_identity_and_the_reflection_through_the_origin() {
    let one = LinePointGroup::_1.standard_setting();
    assert_eq!(
        one.operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect::<Vec<_>>(),
        [Matrix::identity()]
    );
    assert_eq!(one.generators(), &[]);
    let m = LinePointGroup::M.standard_setting();
    assert_eq!(
        m.operations()
            .iter()
            .map(|op| *op.linear_part())
            .collect::<Vec<_>>(),
        [Matrix::identity(), Matrix::new(REFLECTION)]
    );
    assert_eq!(m.generators().len(), 1);
    assert_eq!(*m.generators()[0].linear_part(), Matrix::new(REFLECTION));
}

#[test]
fn the_reflection_is_the_centre_and_reverses_the_line() {
    // m ≡ 1̄ (ITA 2016 § 2.1.3.16): the reflection is −I, which reverses the one direction; the
    // identity alone fixes it and keeps its sense.
    use LinePointGroup::{_1, M};
    assert_eq!((_1.order(), M.order()), (1, 2));
    assert_eq!(
        (_1.is_centrosymmetric(), M.is_centrosymmetric()),
        (false, true)
    );
    assert_eq!((_1.is_polar(), M.is_polar()), (true, false));
    assert_eq!(
        (_1.is_enantiomorphic(), M.is_enantiomorphic()),
        (true, false)
    );
    assert_eq!((_1.laue_class(), M.laue_class()), (M, M));
}

#[test]
fn the_point_group_of_a_line_group_is_that_of_its_symbol() {
    for (&g, &p) in LineGroup::ALL.iter().zip(LinePointGroup::ALL) {
        let setting = g.standard_setting();
        assert_eq!(setting.point_group(), p.standard_setting(), "{g}");
        let map = setting.point_group_map();
        assert_eq!(map.operations(), p.standard_setting().operations());
        assert_eq!(point_group_of_symbol(g), p);
    }
}

#[test]
fn both_line_groups_are_symmorphic_and_their_patterson_symmetry_is_pm() {
    // Each operation (W, w) of p1 and pm has w = 0 (D. B. Litvin, Magnetic Space Groups (2007),
    // Table 3-1D: p1 (1|0); pm (1|0), (m|0)), so both hold (W, 0). The Laue class of 1 and of m,
    // the group with −I added (ITA 2016 § 3.2.1.1, p. 720), is m, since 1̄ ≡ m on the line
    // (ITA 2016 § 2.1.3.16, p. 172); its symmorphic group of the lattice is pm (ITA 2016
    // § 2.1.3.5, p. 152).
    for &g in LineGroup::ALL {
        let setting = g.standard_setting();
        assert!(setting.is_symmorphic(), "{g}");
        assert!(
            setting
                .operations()
                .iter()
                .all(|op| op.translation_part() == &Vector::zero()),
            "{g}"
        );
        assert_eq!(g.patterson_symmetry(), LineGroup::Pm, "{g}");
    }
}

#[test]
fn a_line_group_has_one_operation_per_coset_of_the_integer_translations() {
    // pm: (1|0) and (m|0); the reflection through 1/2 is (m|1) ≡ (m|0) modulo ℤ.
    let pm = LineGroup::Pm.standard_setting().operations();
    assert_eq!(pm.len(), 2);
    for op in pm {
        assert_eq!(op.translation_part(), &Vector::new([Rational::ZERO]));
    }
    assert_eq!(LineGroup::P1.standard_setting().operations().len(), 1);
    let reflection =
        AffineOp::new(Matrix::new(REFLECTION), Vector::new([r(1, 1)]), NonMagnetic).unwrap();
    let group = crate::group::AffineGroup::new(pm).unwrap();
    let half = Vector::new([r(1, 2)]);
    assert_eq!(reflection.point(half).unwrap(), half);
    assert_eq!(group.site_symmetry(half).unwrap().operations.len(), 2);
}

#[test]
fn the_symbols_are_written_and_read_with_the_printed_spellings() {
    assert_eq!(LinePointGroup::_1.to_string(), "1");
    assert_eq!(LinePointGroup::M.to_string(), "m");
    assert_eq!(LineGroup::P1.to_string(), "p1");
    assert_eq!(LineGroup::Pm.to_string(), "pm");
    // The full symbol spaces the lattice letter; that of a point group is its symbol.
    assert_eq!(LineGroup::P1.standard_setting().full_symbol(), "p 1");
    assert_eq!(LineGroup::Pm.standard_setting().full_symbol(), "p m");
    assert_eq!(LinePointGroup::M.standard_setting().full_symbol(), "m");
    assert_eq!(LinePointGroup::_1.standard_setting().full_symbol(), "1");
    for (text, key) in [
        ("1", LinePointGroup::_1),
        ("m", LinePointGroup::M),
        ("-1", LinePointGroup::M),
        ("1̄", LinePointGroup::M),
        (" m ", LinePointGroup::M),
    ] {
        assert_eq!(text.parse::<LinePointGroup>(), Ok(key), "{text}");
    }
    for (text, key) in [
        ("p1", LineGroup::P1),
        ("pm", LineGroup::Pm),
        ("p-1", LineGroup::Pm),
        ("p1̄", LineGroup::Pm),
        ("p m", LineGroup::Pm),
    ] {
        assert_eq!(text.parse::<LineGroup>(), Ok(key), "{text}");
    }
    // Symbols of other families and of magnetic groups name no group of one dimension.
    for text in ["2", "mm", "1'", "m'", "-1'", "p1", ""] {
        assert!(text.parse::<LinePointGroup>().is_err(), "{text}");
    }
    for text in ["P1", "Pm", "p2", "pg", "p1m1", "pm'", "m", ""] {
        assert!(text.parse::<LineGroup>().is_err(), "{text}");
    }
}

#[test]
fn the_one_symmetry_direction_is_the_line_and_m_is_its_reflection() {
    let one = LinePointGroup::_1.standard_setting();
    let positions = one.symbol_positions();
    assert_eq!(positions.len(), 1);
    assert_eq!(positions[0].position, 1);
    assert_eq!(positions[0].symbol, Some("1"));
    assert_eq!(positions[0].directions.len(), 1);
    assert_eq!(positions[0].directions[0].direction(), Uvw([1]));
    assert!(!positions[0].directions[0].has_mirror());
    let m = LinePointGroup::M.standard_setting();
    let positions = m.symbol_positions();
    assert_eq!(positions[0].symbol, Some("m"));
    assert!(positions[0].directions[0].has_mirror());
}

#[test]
fn the_reflection_is_described_as_m_along_the_line() {
    let descriptions = LinePointGroup::M.standard_setting().describe_operations();
    assert_eq!(descriptions.len(), 2);
    assert_eq!(descriptions[0].kind, OperationKind::Identity);
    assert_eq!(descriptions[0].axis, None);
    assert_eq!(descriptions[1].kind, OperationKind::Reflection);
    assert_eq!(descriptions[1].axis, Some(Uvw([1])));
    assert_eq!(descriptions[1].to_string(), "m_1");
    assert_eq!(
        LinePointGroup::_1.standard_setting().describe_operations()[0].to_string(),
        "1"
    );
}

#[test]
fn a_point_group_of_one_dimension_has_the_positions_of_its_points() {
    // 1: the general position x alone, every point fixed; m (x ↦ −x): 2a 1 at x, x̄, and the
    // origin, its only fixed point, the position o with the site symmetry m.
    let rows = |p: LinePointGroup| -> Vec<(usize, char, String, Vec<String>)> {
        p.standard_setting()
            .wyckoff_positions()
            .iter()
            .map(|position| {
                (
                    position.multiplicity(),
                    position.letter(),
                    position.site_symmetry_symbol().to_string(),
                    position
                        .coordinates()
                        .iter()
                        .map(ToString::to_string)
                        .collect(),
                )
            })
            .collect()
    };
    let row = |m, l, s: &str, c: &[&str]| {
        (
            m,
            l,
            s.to_string(),
            c.iter().map(ToString::to_string).collect(),
        )
    };
    assert_eq!(rows(LinePointGroup::_1), [row(1, 'a', "1", &["x"])]);
    assert_eq!(
        rows(LinePointGroup::M),
        [row(2, 'a', "1", &["x", "-x"]), row(1, 'o', "m", &["0"])]
    );
}

#[test]
fn a_cell_of_one_dimension_has_its_length_alone() {
    // A line has the one parameter a, which no operation restricts.
    for &p in LinePointGroup::ALL {
        let restrictions = p.standard_setting().cell_restrictions();
        assert_eq!(
            restrictions.parameters,
            [crate::lattices::CellParameter::A],
            "{p}"
        );
        assert_eq!(
            restrictions.equal_parameters,
            Vec::<Vec<crate::lattices::CellParameter>>::new()
        );
        assert_eq!(restrictions.fixed_angles, []);
        assert_eq!(restrictions.non_acute_angles, []);
    }
}

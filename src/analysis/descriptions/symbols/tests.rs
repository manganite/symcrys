use std::collections::HashMap;

use super::*;
use crate::catalogue::{CatalogueKey, FriezeGroup, PlaneGroup};
use crate::op::AffineOp;

fn symbol_of<const N: usize>(text: &str) -> String {
    let op: AffineOp<N> = text.parse().unwrap();
    symbol(&op.describe().unwrap())
}

/// The letter of a glide stands for exactly half of a basis vector; other vectors are written.
#[test]
fn a_glide_has_a_letter_for_half_a_basis_vector_only() {
    for (text, expected) in [
        ("x+1/2,-y", "a x,0"),
        ("x+1/2,-y+1/2", "a x,1/4"),
        ("-x,y+1/2", "b 0,y"),
        ("x-1/2,-y", "g(-1/2,0) x,0"),
        ("x+3/2,-y", "g(3/2,0) x,0"),
        ("x+1,-y", "g(1,0) x,0"),
        ("x+1/3,-y", "g(1/3,0) x,0"),
        ("y+1/2,x+1/2", "g(1/2,1/2) x,x"),
        ("y+1/2,x-1/2", "m x+1/2,x"),
        ("x,-y", "m x,0"),
        // The hexagonal line x,2x with the glide by half its shortest vector.
        ("-x+y+1/2,y+1", "g(1/2,1) x,2x"),
    ] {
        assert_eq!(symbol_of::<2>(text), expected, "{text}");
    }
}

#[test]
fn a_rotation_a_translation_and_the_operations_of_a_line_have_their_symbols() {
    for (text, expected) in [
        ("x,y", "1"),
        ("x+1/2,y", "t(1/2,0)"),
        ("x+1,y-1/3", "t(1,-1/3)"),
        ("-x+1,-y", "2 1/2,0"),
        ("-y,x", "4+ 0,0"),
        ("y,-x+1", "4- 1/2,1/2"),
        ("-y,x-y", "3+ 0,0"),
        ("x-y,x", "6+ 0,0"),
        ("-y+1,x-y+1", "3+ 1/3,2/3"),
    ] {
        assert_eq!(symbol_of::<2>(text), expected, "{text}");
    }
    for (text, expected) in [
        ("x", "1"),
        ("x+1/2", "t(1/2)"),
        ("-x", "m 0"),
        ("-x+1/2", "m 1/4"),
    ] {
        assert_eq!(symbol_of::<1>(text), expected, "{text}");
    }
}

/// The vector is that of the kind, whatever a caller sets beside it, and a kind that the plane does
/// not have is written by its linear part.
#[test]
fn fields_set_by_hand_give_the_symbol_of_the_kind() {
    let describe = |text: &str| text.parse::<AffineOp<2>>().unwrap().describe().unwrap();
    let third = Vector::new([Rational::new(1, 3).unwrap(), Rational::ZERO]);
    let glide = AffineOperationDescription {
        translation: Some(third),
        ..describe("x+1/2,-y")
    };
    assert_eq!(glide.symbol(), "a x,0");
    let translation = AffineOperationDescription {
        intrinsic_translation: Some(third),
        ..describe("x+1/2,y")
    };
    assert_eq!(translation.symbol(), "t(1/2,0)");
    let rotation = AffineOperationDescription {
        intrinsic_translation: Some(third),
        ..describe("-y,x")
    };
    assert_eq!(rotation.symbol(), "4+ 0,0");
    for kind in [
        AffineOperationKind::ScrewRotation,
        AffineOperationKind::Inversion,
        AffineOperationKind::Rotoinversion,
    ] {
        let other = AffineOperationDescription { kind, ..rotation };
        assert_eq!(other.symbol(), "4+ 0,0", "{kind}");
    }
}

/// No two operations of a group share a symbol: of every plane and frieze group, its operations
/// followed by the translations of a few cells. (In different metrics one symbol names two
/// matrices: `m x,0` is `x,-y` on perpendicular and `x-y,-y` on hexagonal axes.)
#[test]
fn different_operations_of_a_group_have_different_symbols() {
    let plane = PlaneGroup::ALL
        .iter()
        .map(|g| g.standard_setting().operations());
    let frieze = FriezeGroup::ALL
        .iter()
        .map(|g| g.standard_setting().operations());
    for operations in plane.chain(frieze) {
        let mut met: HashMap<String, AffineOp<2>> = HashMap::new();
        for op in operations {
            for (i, j) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))) {
                let moved = op.translated(&Vector::new([i, j])).unwrap();
                let text = moved.describe().unwrap().symbol();
                if let Some(other) = met.insert(text.clone(), moved) {
                    panic!("{text}: {other} and {moved}");
                }
            }
        }
        assert_eq!(met.len(), 25 * operations.len());
    }
}

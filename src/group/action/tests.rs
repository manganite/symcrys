//! The engine on actions of one, two and three dimensions: orbit and stabiliser agree with the
//! orbit–stabiliser theorem, and the orbit by images is the orbit by cosets.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalClass, PlanePointGroup};
use crate::math::{Matrix, Vector};
use crate::op::{NonMagnetic, PointOp};

/// The orbit and stabiliser of a direction under a list of point operations that form a group.
fn check<const N: usize>(ops: &[PointOp<N>], x: [i64; N]) -> usize {
    let act = |op: &PointOp<N>| {
        Ok::<_, crate::Error>(*op.direction(Vector::new(x)).unwrap().components())
    };
    let h = stabiliser(ops, |op| Ok::<_, crate::Error>(act(op)? == x)).unwrap();
    let o = orbit(ops, act).unwrap();
    // |G| = |orbit| · |H|; the elements onto the first image are H; each element of an entry maps
    // x onto its image.
    assert_eq!(ops.len(), o.len() * h.len());
    assert_eq!(o[0], (x, h.clone()));
    for (image, elements) in &o {
        assert!(elements.iter().all(|&i| act(&ops[i]).unwrap() == *image));
    }
    let product = |a: usize, b: usize| {
        let ab = ops[a].compose(&ops[b]).unwrap();
        Ok::<_, crate::Error>(ops.iter().position(|op| *op == ab).unwrap())
    };
    let by_cosets: Vec<Vec<usize>> = cosets(ops.len(), &h, product)
        .unwrap()
        .into_iter()
        .map(|(g, coset)| {
            assert_eq!(coset[0], g);
            coset
        })
        .collect();
    let by_images: Vec<Vec<usize>> = o.iter().map(|(_, c)| c.clone()).collect();
    assert_eq!(by_cosets, by_images);
    assert_eq!(images(ops, act).unwrap().len(), o.len());
    // The orbit by the cosets of a known subgroup of the stabiliser, in the reversed order of the
    // elements: the stabiliser itself, none, and the stabiliser with products not at hand for
    // every other element; each element is mapped onto its image.
    let reversed: Vec<usize> = (0..ops.len()).rev().collect();
    for (subgroup, every_other) in [(h.clone(), false), (vec![], false), (h.clone(), true)] {
        let (seen, image_of) = orbit_by_cosets(
            &reversed,
            &subgroup,
            |g| act(&ops[g]),
            |a, b| {
                let ab = ops[a].compose(&ops[b]).unwrap();
                let j = ops.iter().position(|op| *op == ab).unwrap();
                (!every_other || j % 2 == 0).then_some(j)
            },
        )
        .unwrap();
        assert_eq!(seen.len(), o.len());
        assert!(o.iter().all(|(y, _)| seen.contains(y)));
        for (g, &k) in image_of.iter().enumerate() {
            assert_eq!(seen[k], act(&ops[g]).unwrap());
        }
        assert_eq!(seen[0], act(&ops[reversed[0]]).unwrap());
        if subgroup.is_empty() {
            let in_order: Vec<_> = reversed.iter().map(|&g| ops[g]).collect();
            assert_eq!(seen, images(&in_order, act).unwrap());
        }
    }
    o.len()
}

#[test]
fn orbits_and_stabilisers_of_directions_in_one_two_and_three_dimensions() {
    let m = [[[1]], [[-1]]].map(|w| PointOp::new(Matrix::new(w), (), NonMagnetic).unwrap());
    assert_eq!(check(&m, [1]), 2);
    let square = PlanePointGroup::ALL
        .iter()
        .find(|g| g.to_string() == "4mm")
        .unwrap()
        .default_setting();
    // [10] has the mirror normal to [01] as its site symmetry: 4 directions; [11] likewise; [12]
    // is general: 8.
    assert_eq!(check(square.operations(), [1, 0]), 4);
    assert_eq!(check(square.operations(), [1, 1]), 4);
    assert_eq!(check(square.operations(), [1, 2]), 8);
    let cubic = CrystalClass::MBar3M.default_setting();
    assert_eq!(check(cubic.operations(), [0, 0, 1]), 6);
    assert_eq!(check(cubic.operations(), [1, 1, 1]), 8);
    assert_eq!(check(cubic.operations(), [1, 1, 0]), 12);
    assert_eq!(check(cubic.operations(), [1, 2, 3]), 48);
}

#[test]
fn an_error_of_the_action_is_passed_on() {
    let ops = [0, 1, 2];
    let err = || crate::Error::ZeroVector { operation: "test" };
    assert_eq!(
        stabiliser(&ops, |&i| if i == 1 { Err(err()) } else { Ok(true) }),
        Err(err())
    );
    assert_eq!(
        orbit(&ops, |&i| if i == 2 { Err(err()) } else { Ok(i) }),
        Err(err())
    );
}

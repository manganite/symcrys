//! An entry of a symbol does not depend on the representative of its set of directions; the
//! characters of a group with translations follow from reflections and glide reflections modulo
//! the integer translations; the short symbol leaves out what the conventions say.

use super::*;
use crate::catalogue::{CatalogueKey, CrystalSystem, MagneticPointGroup, PlaneCrystalSystem};
use crate::math::Rational;
use crate::op::NonMagnetic;

#[test]
fn every_representative_of_a_set_of_directions_gives_the_same_entry() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let elements = elements(setting.operations());
            for set in MagneticPointGroup::symmetry_directions_of(setting) {
                let first = position(&elements, direction(set[0].0));
                for &d in *set {
                    assert_eq!(
                        position(&elements, direction(d.0)),
                        first,
                        "{group:?} {} {d:?}",
                        setting.number()
                    );
                }
            }
        }
    }
}

fn op(w: [[i64; 2]; 2], t: [(i64, i64); 2]) -> AffineOp<2> {
    AffineOp::new(
        Matrix::new(w),
        Vector::new(t.map(|(n, d)| Rational::new(n, d).unwrap())),
        NonMagnetic,
    )
    .unwrap()
}

const MIRROR_X: [[i64; 2]; 2] = [[-1, 0], [0, 1]];
const SWAP: [[i64; 2]; 2] = [[0, 1], [1, 0]];

#[test]
fn a_reflection_is_one_with_a_glide_vector_in_the_lattice() {
    // −x, y and −x + 1/2, y are reflections (in x = 0 and x = 1/4); −x, y + 1/2 glides by b/2.
    assert!(is_reflection(&op(MIRROR_X, [(0, 1), (0, 1)])));
    assert!(is_reflection(&op(MIRROR_X, [(1, 2), (0, 1)])));
    assert!(!is_reflection(&op(MIRROR_X, [(0, 1), (1, 2)])));
    // y + 1/2, x + 1/2 glides by (1/2, 1/2) along x, x; with the translation (−1, 0) it is
    // y − 1/2, x + 1/2, the reflection in the line y = x + 1/2.
    assert!(is_reflection(&op(SWAP, [(1, 2), (1, 2)])));
    assert!(is_reflection(&op(SWAP, [(-1, 2), (1, 2)])));
    // y + 1/2, x: its glide vector (1/4, 1/4) is no multiple of (1/2, 1/2) by an integer.
    assert!(!is_reflection(&op(SWAP, [(1, 2), (0, 1)])));
}

/// The character of a set of directions of the operations, a glide reflection written `g`.
fn character_of(operations: &[AffineOp<2>], set: &[Uvw<2>]) -> char {
    let linear: Vec<Element<2>> = operations
        .iter()
        .map(|op| Element {
            class: classify(op.linear_part()).unwrap(),
            reversed: false,
        })
        .collect();
    character(operations, &linear, set, 'g')
}

#[test]
fn a_set_of_directions_is_m_before_g_before_1() {
    let identity = op([[1, 0], [0, 1]], [(0, 1), (0, 1)]);
    let mirror = op(MIRROR_X, [(0, 1), (0, 1)]);
    let glide = op(MIRROR_X, [(0, 1), (1, 2)]);
    let along_a: &[Uvw<2>] = &[Uvw([1, 0])];
    let along_b: &[Uvw<2>] = &[Uvw([0, 1])];
    assert_eq!(character_of(&[identity, glide, mirror], along_a), 'm');
    assert_eq!(character_of(&[identity, glide], along_a), 'g');
    assert_eq!(character_of(&[identity, mirror], along_b), '1');
    // A normal −[10] is along [10].
    assert_eq!(character_of(&[mirror], &[Uvw([-1, 0])]), 'm');
}

fn strings(positions: &[&str]) -> Vec<String> {
    positions.iter().map(ToString::to_string).collect()
}

#[test]
fn the_short_symbol_writes_the_mirrors_and_leaves_out_the_ones_the_conventions_name() {
    let rectangular = PlaneCrystalSystem::Rectangular.symbol_conventions();
    let hexagonal = PlaneCrystalSystem::Hexagonal.symbol_conventions();
    // The rectangular groups without a twofold rotation lose their `1`s, the others have none.
    assert_eq!(short(&strings(&["1", "m", "1"]), rectangular), "m");
    assert_eq!(short(&strings(&["2", "m", "g"]), rectangular), "2mg");
    assert_eq!(short(&strings(&["1", "g", "1"]), rectangular), "g");
    assert_eq!(short(&strings(&["3", "1", "m"]), hexagonal), "31m");
    assert_eq!(full(&strings(&["1", "m", "1"])), "1 m 1");
    assert_eq!(spaced(Some('p'), &strings(&["1", "m", "1"])), "p 1 m 1");
    // `n/m` is `m` for the orders the conventions name, with the prime of the mirror.
    let cubic = CrystalSystem::Cubic.symbol_conventions();
    let tetragonal = CrystalSystem::Tetragonal.symbol_conventions();
    let monoclinic = CrystalSystem::Monoclinic.symbol_conventions();
    assert_eq!(short(&strings(&["4/m", "-3", "2'/m'"]), cubic), "m-3m'");
    assert_eq!(short(&strings(&["4/m", "2/m", "2/m"]), tetragonal), "4/mmm");
    assert_eq!(short(&strings(&["1", "2/m", "1"]), monoclinic), "2/m");
    assert_eq!(
        key(
            &strings(&["-3", "2/m", "1"]),
            CrystalSystem::Trigonal.symbol_conventions()
        ),
        "-3m"
    );
}

#[test]
fn a_full_symbol_leaves_out_the_ones_the_conventions_name() {
    let origin = || "-1".to_string();
    let entries = |p: &[&str]| strings(p);
    assert_eq!(assembled(None, vec![], origin, OmittedOnes::None), ["-1"]);
    assert_eq!(
        assembled(None, entries(&["1", "2", "1"]), origin, OmittedOnes::None),
        ["1", "2", "1"]
    );
    assert_eq!(
        assembled(None, entries(&["2", "3", "1"]), origin, OmittedOnes::Last),
        ["2", "3"]
    );
    assert_eq!(
        assembled(
            Some("4".into()),
            entries(&["1", "1"]),
            origin,
            OmittedOnes::AfterFirst
        ),
        ["4"]
    );
    assert_eq!(
        assembled(
            Some("2".into()),
            entries(&["1", "1"]),
            origin,
            OmittedOnes::All
        ),
        ["2", "1", "1"]
    );
    assert_eq!(
        assembled(
            Some("1".into()),
            entries(&["1", "1"]),
            origin,
            OmittedOnes::All
        ),
        ["1"]
    );
}

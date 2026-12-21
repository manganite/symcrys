use super::{
    FixedSet, Flat, Order, constant_change, coset_descriptions, directions, flat, flat_in,
    flat_solved, least_translate, least_translate_in, representatives, special_orbits,
};
use crate::analysis::AffineOperationKind;
use crate::analysis::orbits::caller::{fixing, image};
use crate::analysis::wyckoff::Family;
use crate::basis::Coordinates;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::{
    CatalogueKey, CrystalClass, FriezeGroup, LineGroup, LinePointGroup, PlaneGroup, PlanePointGroup,
};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group, Law};
use crate::math::exact::{self, BigFraction};
use crate::math::normal_form::nullspace;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, SymOp, TranslationPart};

/// The fixed sets of the operations (W, w + t) of a group, t in the lattice and W ≠ I, each once
/// modulo the lattice, in the order of the operations: of a rotation, a reflection and the
/// inversion their location, of a screw rotation or a glide reflection whose intrinsic
/// translation is a lattice vector the location too, of a rotoinversion its inversion point.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where a fixed set does not fit.
pub(crate) fn fixed_sets<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
) -> Result<Vec<FixedSet<N>>> {
    let mut found: Vec<FixedSet<N>> = Vec::new();
    for (_, d) in coset_descriptions(ops, lattice)? {
        let location = match d.kind {
            AffineOperationKind::Rotoinversion => Coordinates {
                linear: Matrix::zero(),
                constant: d.inversion_point.expect("a rotoinversion has its point"),
            },
            AffineOperationKind::ScrewRotation | AffineOperationKind::GlideReflection => {
                let g = d
                    .intrinsic_translation
                    .expect("a screw or glide has its translation");
                if !lattice.contains(&g)? {
                    continue;
                }
                d.location
                    .expect("an operation other than 1 has a location")
            }
            _ => d
                .location
                .expect("an operation other than 1 has a location"),
        };
        let set = FixedSet::new(&location, lattice)?;
        if !found.contains(&set) {
            found.push(set);
        }
    }
    Ok(found)
}

pub(crate) fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

/// A space group of the transcription of ITA 2006 Part 7 (`crate::tests::space_group_sections`):
/// its operations modulo ℤ³, the general position and for Ia3̄d its copy moved by the centring,
/// the centring, and its printed entries of "Symmetry operations", each with the centring of its
/// block.
pub(crate) struct SpaceGroup {
    pub(crate) heading: String,
    pub(crate) ops: Vec<AffineOp<3>>,
    pub(crate) centring: Vec<Vector<Rational, 3>>,
    pub(crate) printed: Vec<(Vector<Rational, 3>, String)>,
}

pub(crate) fn printed_vector(text: &str) -> Vector<Rational, 3> {
    let parts: Vec<Rational> = text.split(',').map(|x| x.parse().unwrap()).collect();
    Vector::new([parts[0], parts[1], parts[2]])
}

/// The space groups of the transcription, Pnma, P4₂/mnm, P6₃/mmc and Ia3̄d, in its order.
pub(crate) fn space_groups() -> Vec<SpaceGroup> {
    crate::tests::space_group_sections()
        .iter()
        .map(|section| {
            let general: Vec<AffineOp<3>> = section
                .block("General position")
                .unwrap()
                .lines
                .iter()
                .map(|line| {
                    let c: Coordinates<3> = numbered_entry(line).parse().unwrap();
                    AffineOp::new(c.linear, c.constant, NonMagnetic).unwrap()
                })
                .collect();
            let mut group = SpaceGroup {
                heading: section.heading.to_string(),
                ops: general.clone(),
                centring: Vec::new(),
                printed: Vec::new(),
            };
            for block in section.blocks_named("Symmetry operations") {
                let tau = if block.title.contains("(1/2,1/2,1/2)+ set") {
                    printed_vector("1/2,1/2,1/2")
                } else {
                    Vector::zero()
                };
                if !tau.is_zero() {
                    group.centring.push(tau);
                    group.ops.extend(general.iter().map(|op| {
                        let w = op.translation_part().checked_add(&tau).unwrap().fract();
                        AffineOp::new(*op.linear_part(), w, NonMagnetic).unwrap()
                    }));
                }
                group.printed.extend(
                    block
                        .lines
                        .iter()
                        .map(|line| (tau, numbered_entry(line).to_string())),
                );
            }
            group
        })
        .collect()
}

/// The text of a numbered entry `(n) text` of a block.
pub(crate) fn numbered_entry(line: &str) -> &str {
    line.strip_prefix('(')
        .and_then(|rest| rest.split_once(") "))
        .filter(|(n, _)| n.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or_else(|| panic!("a numbered entry: {line}"))
        .1
}

/// The translations of a group with the lattice ℤᴺ in its periodic coordinates and its
/// centring: τ + z for |zᵢ| ≤ reach.
pub(crate) fn translations_near<const N: usize>(
    lattice: &TranslationLattice<N>,
    centring: &[Vector<Rational, N>],
    reach: i64,
) -> Vec<Vector<Rational, N>> {
    let mut out = vec![Vector::zero()];
    for j in (0..N).filter(|&j| lattice.periodic(j)) {
        out = out
            .into_iter()
            .flat_map(|v| {
                (-reach..=reach).map(move |k| {
                    let mut v = v;
                    v[j] = r(k, 1);
                    v
                })
            })
            .collect();
    }
    let mut all = out.clone();
    for tau in centring {
        all.extend(out.iter().map(|v| v.checked_add(tau).unwrap()));
    }
    all
}

/// The whole part of b − a in the periodic coordinates of the lattice: a lattice vector that
/// brings a translate of `a` near `b`, so that the shifts to try stay few.
pub(crate) fn whole<const N: usize>(
    a: &Vector<Rational, N>,
    b: &Vector<Rational, N>,
    lattice: &TranslationLattice<N>,
) -> Vector<Rational, N> {
    let v = b.checked_sub(a).unwrap();
    Vector::new(std::array::from_fn(|j| {
        if lattice.periodic(j) {
            r(v[j].floor(), 1)
        } else {
            Rational::ZERO
        }
    }))
}

/// Whether two flats are translates of each other by a lattice vector near b − a plus one of
/// `shifts`, decided from the directions and the normals, independently of the least translate.
pub(crate) fn translates<const N: usize>(
    a: &Coordinates<N>,
    b: &Coordinates<N>,
    shifts: &[Vector<Rational, N>],
    lattice: &TranslationLattice<N>,
) -> Option<Vector<Rational, N>> {
    let along = directions(a);
    if along != directions(b) {
        return None;
    }
    let normals = nullspace(&along);
    let base = whole(&a.constant, &b.constant, lattice);
    shifts
        .iter()
        .map(|s| s.checked_add(&base).unwrap())
        .find(|s| {
            let v = b
                .constant
                .checked_sub(&a.constant.checked_add(s).unwrap())
                .unwrap();
            normals.iter().all(|n| {
                n.iter()
                    .zip(v.components())
                    .fold(Rational::ZERO, |acc, (&c, x)| {
                        acc.checked_add(x.checked_mul(r(c, 1)).unwrap()).unwrap()
                    })
                    .is_zero()
            })
        })
}

/// The fixed set of an operation as it is, independently of the representatives: none for the
/// identity, a translation and a screw or glide whose intrinsic translation is no lattice vector.
fn fixed_set_of<const N: usize>(
    op: &AffineOp<N>,
    lattice: &TranslationLattice<N>,
) -> Option<Coordinates<N>> {
    let d = op.describe().unwrap();
    match d.kind {
        AffineOperationKind::Identity | AffineOperationKind::Translation => None,
        AffineOperationKind::Rotoinversion => Some(Coordinates {
            linear: Matrix::zero(),
            constant: d.inversion_point.unwrap(),
        }),
        AffineOperationKind::ScrewRotation | AffineOperationKind::GlideReflection => lattice
            .contains(&d.intrinsic_translation.unwrap())
            .unwrap()
            .then(|| d.location.unwrap()),
        _ => d.location,
    }
}

/// Every fixed set of the operations (W, w + t) with |tᵢ| ≤ 2, by brute force.
fn brute_force<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
) -> Vec<Coordinates<N>> {
    let shifts = translations_near(lattice, &[], 2);
    let mut out: Vec<Coordinates<N>> = Vec::new();
    for op in ops {
        for t in &translations_near(lattice, &[], 2) {
            let shifted = AffineOp::new(
                *op.linear_part(),
                op.translation_part().checked_add(t).unwrap(),
                NonMagnetic,
            )
            .unwrap();
            if let Some(set) = fixed_set_of(&shifted, lattice)
                && !out
                    .iter()
                    .any(|x| translates(x, &set, &shifts, lattice).is_some())
            {
                out.push(set);
            }
        }
    }
    out
}

/// The fixed sets agree with those found by brute force, modulo the lattice, each once.
fn agrees<const N: usize>(ops: &[AffineOp<N>], lattice: &TranslationLattice<N>, name: &str) {
    let shifts = translations_near(lattice, &[], 2);
    let found = fixed_sets(ops, lattice).unwrap();
    let expected = brute_force(ops, lattice);
    assert_eq!(found.len(), expected.len(), "{name}");
    for e in &expected {
        assert!(
            found
                .iter()
                .any(|f| translates(f.location_for_tests(), e, &shifts, lattice).is_some()),
            "{name}: {e} is missing"
        );
    }
    for (i, a) in found.iter().enumerate() {
        for b in &found[i + 1..] {
            assert!(
                translates(
                    a.location_for_tests(),
                    b.location_for_tests(),
                    &shifts,
                    lattice
                )
                .is_none(),
                "{name}: {a:?} twice"
            );
        }
    }
}

impl<const N: usize> FixedSet<N> {
    fn location_for_tests(&self) -> &Coordinates<N> {
        &self.location
    }
}

#[test]
fn one_representative_per_class_of_the_operations_of_a_coset() {
    let full = TranslationLattice::<3>::full();
    let count = |w: [[i64; 3]; 3]| representatives(&Matrix::new(w), &full).len();
    // 1̄: the eight centres of the cell; 2 along c: four axes; m normal to c: two planes; the
    // fourfold axis: two (0,0,z and 1/2,1/2,z modulo the lattice, 1/2,0,z is the image of 0,1/2,z
    // under the axis, a translate of no other); the threefold axis of hexagonal axes: three; the
    // sixfold axis: one.
    assert_eq!(count([[-1, 0, 0], [0, -1, 0], [0, 0, -1]]), 8);
    assert_eq!(count([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]), 4);
    assert_eq!(count([[1, 0, 0], [0, 1, 0], [0, 0, -1]]), 2);
    assert_eq!(count([[0, -1, 0], [1, 0, 0], [0, 0, 1]]), 2);
    assert_eq!(count([[0, -1, 0], [1, -1, 0], [0, 0, 1]]), 3);
    assert_eq!(count([[1, -1, 0], [1, 0, 0], [0, 0, 1]]), 1);
    // The threefold axis along [111]: three, the 3̄ there: two.
    assert_eq!(count([[0, 0, 1], [1, 0, 0], [0, 1, 0]]), 3);
    assert_eq!(count([[0, 0, -1], [-1, 0, 0], [0, -1, 0]]), 2);
    // Modulo ℤa the twofold rotation of the plane has two, the reflection x,−y one; modulo {0}
    // every operation one; on a line the reflection two.
    let frieze = FriezeGroup::lattice();
    assert_eq!(
        representatives(&Matrix::new([[-1, 0], [0, -1]]), &frieze).len(),
        2
    );
    assert_eq!(
        representatives(&Matrix::new([[1, 0], [0, -1]]), &frieze).len(),
        1
    );
    let zero = TranslationLattice::<3>::zero();
    assert_eq!(
        representatives(&Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, -1]]), &zero),
        [[0; 3]]
    );
    assert_eq!(
        representatives(&Matrix::new([[-1]]), &TranslationLattice::<1>::full()).len(),
        2
    );
}

fn found(group: PlaneGroup) -> Vec<FixedSet<2>> {
    fixed_sets(
        group.standard_setting().operations(),
        &TranslationLattice::full(),
    )
    .unwrap()
}

/// The line along d through p, with all its translates modulo the lattice.
fn line(d: [i64; 2], p: [Rational; 2], lattice: &TranslationLattice<2>) -> FixedSet<2> {
    let p = p.map(BigFraction::of);
    FixedSet::new(&flat(&p, &[d], "a test").unwrap(), lattice).unwrap()
}

#[test]
fn the_twofold_points_of_p2_are_the_four_halves_of_the_cell() {
    let mut points: Vec<[Rational; 2]> = found(PlaneGroup::P2)
        .iter()
        .map(|e| {
            assert!(e.directions().is_empty(), "p2 has no mirror line");
            *e.constant().components()
        })
        .collect();
    points.sort();
    let (zero, half) = (r(0, 1), r(1, 2));
    assert_eq!(
        points,
        [[zero, zero], [zero, half], [half, zero], [half, half]]
    );
}

#[test]
fn a_glide_line_fixes_no_point_and_a_mirror_line_is_one_per_translate() {
    let full = TranslationLattice::full();
    assert_eq!(found(PlaneGroup::Pg), []);
    // pm: the mirror lines 1/2,y and 0,y.
    assert_eq!(
        found(PlaneGroup::Pm),
        [
            line([0, 1], [r(0, 1), r(0, 1)], &full),
            line([0, 1], [r(1, 2), r(0, 1)], &full),
        ]
    );
    // cm: the mirror line 0,y once, its translate by the centring 1/2,y too.
    assert_eq!(found(PlaneGroup::Cm).len(), 2);
}

#[test]
fn a_flat_is_kept_as_its_least_translate() {
    let full = TranslationLattice::full();
    // x − y = 3: the line x+1/2... written from its point on y = 0, x modulo 1.
    let l = line([1, 1], [r(3, 1), r(0, 1)], &full);
    assert_eq!(l.constant(), Vector::new([r(0, 1), r(0, 1)]));
    assert_eq!(l.directions(), [[1, 1]]);
    // The line along a through y = 5/3: y modulo 1.
    let l = line([1, 0], [r(7, 2), r(5, 3)], &full);
    assert_eq!(l.constant(), Vector::new([r(0, 1), r(2, 3)]));
    // The line along [12] meets y = 0 every 1/2 along x: x modulo 1/2.
    let l = line([1, 2], [r(3, 4), r(0, 1)], &full);
    assert_eq!(l.constant(), Vector::new([r(1, 4), r(0, 1)]));
    // A point modulo the lattice, also one beyond the integers on the way.
    let p = FixedSet::point(&Vector::new([r(-1, 3), r(7, 4)]), &full).unwrap();
    assert_eq!(p.constant(), Vector::new([r(2, 3), r(3, 4)]));
    let far = Vector::new([r(i64::MAX, 2), r(-i64::MAX, 3)]);
    let p = FixedSet::point(&far, &full).unwrap();
    assert_eq!(p.constant(), Vector::new([r(1, 2), r(2, 3)]));
}

#[test]
fn the_least_translate_under_a_centring_is_the_least_from_the_back() {
    let full = TranslationLattice::full();
    let c = [Vector::new([r(1, 2), r(1, 2)])];
    let at = |x: Rational, y: Rational| Coordinates {
        linear: Matrix::zero(),
        constant: Vector::new([x, y]),
    };
    // 0,1/2 and 1/2,0 are related by the centring: 1/2,0 is the least by y, then x.
    let (p, shift) = least_translate(&at(r(0, 1), r(1, 2)), &full, &c).unwrap();
    assert_eq!(p, Vector::new([r(1, 2), r(0, 1)]));
    let moved = exact::to_rationals(&shift, "a test").unwrap();
    assert_eq!(
        Vector::new([r(0, 1), r(1, 2)])
            .checked_add(&Vector::new(moved))
            .unwrap(),
        p
    );
}

#[test]
fn the_image_of_a_line_is_the_line_moved_by_the_operation() {
    let full = TranslationLattice::full();
    // x − y = 0 moved by (1/4, 1/3): x − y = −1/12, through (−1/12, 0), modulo 1 (11/12, 0).
    let shift = AffineOp::new(
        Matrix::identity(),
        Vector::new([r(1, 4), r(1, 3)]),
        NonMagnetic,
    )
    .unwrap();
    let l = line([1, 1], [r(0, 1), r(0, 1)], &full);
    assert_eq!(
        l.image(&shift, &full).unwrap(),
        line([1, 1], [r(11, 12), r(0, 1)], &full)
    );
    // y = 1/3 under the fourfold rotation -y,x followed by (1/4, 0) is x = −1/3 + 1/4.
    let rotation = AffineOp::new(
        Matrix::new([[0, -1], [1, 0]]),
        Vector::new([r(1, 4), r(0, 1)]),
        NonMagnetic,
    )
    .unwrap();
    let l = line([1, 0], [r(0, 1), r(1, 3)], &full);
    assert_eq!(
        l.image(&rotation, &full).unwrap(),
        line([0, 1], [r(-1, 12), r(0, 1)], &full)
    );
}

#[test]
fn every_fixed_set_is_fixed_by_an_operation_and_its_images_are_fixed_sets() {
    for &group in PlaneGroup::ALL {
        let ops = group.standard_setting().operations();
        let all = found(group);
        for e in &all {
            assert!(
                ops.iter()
                    .skip(1)
                    .any(|op| e.is_fixed_by(op, &TranslationLattice::full()).unwrap())
            );
            for op in ops {
                assert!(
                    all.contains(&e.image(op, &TranslationLattice::full()).unwrap()),
                    "{group:?} {e:?}"
                );
            }
        }
    }
}

fn frieze(group: FriezeGroup) -> Vec<FixedSet<2>> {
    fixed_sets(
        group.standard_setting().operations(),
        &FriezeGroup::lattice(),
    )
    .unwrap()
}

#[test]
fn modulo_za_the_mirror_line_y_0_has_no_translates_and_x_0_has_them_along_a() {
    let za = FriezeGroup::lattice();
    // p11m: the one line y = 0; modulo ℤ² there would be y = 1/2 as well.
    assert_eq!(
        frieze(FriezeGroup::P11m),
        [line([1, 0], [r(0, 1), r(0, 1)], &za)]
    );
    // The constant of y = c is kept, that of x = c is taken modulo 1.
    assert_eq!(
        line([1, 0], [r(0, 1), r(3, 2)], &za).constant(),
        Vector::new([r(0, 1), r(3, 2)])
    );
    assert_eq!(
        line([0, 1], [r(5, 4), r(0, 1)], &za),
        line([0, 1], [r(1, 4), r(0, 1)], &za)
    );
    // p1m1: x = 0 and x = 1/2; p11g and p1 have none.
    assert_eq!(frieze(FriezeGroup::P1m1).len(), 2);
    assert_eq!(frieze(FriezeGroup::P11g), []);
    assert_eq!(frieze(FriezeGroup::P1), []);
    // p211: the twofold points 0,0 and 1/2,0 only, not 0,1/2 and 1/2,1/2.
    let mut points: Vec<[Rational; 2]> = frieze(FriezeGroup::P211)
        .iter()
        .map(|e| *e.constant().components())
        .collect();
    points.sort();
    assert_eq!(points, [[r(0, 1), r(0, 1)], [r(1, 2), r(0, 1)]]);
}

#[test]
fn modulo_za_an_operation_fixes_a_point_only_with_a_translation_along_a() {
    let p11m = FriezeGroup::P11m.standard_setting().operations();
    let up = exact::components(&[r(0, 1), r(1, 2)]);
    // x,-y maps 0,1/2 onto 0,-1/2: a translation along b, which ℤa does not hold.
    assert_eq!(fixing(&p11m[1], &up, &FriezeGroup::lattice()), Ok(None));
    assert_eq!(
        fixing(&p11m[1], &up, &TranslationLattice::full()),
        Ok(Some(Vector::new([0, 1])))
    );
    // -x,-y fixes 1/2,0 with the translation (1, 0).
    let p211 = FriezeGroup::P211.standard_setting().operations();
    let half = exact::components(&[r(1, 2), r(0, 1)]);
    assert_eq!(
        fixing(&p211[1], &half, &FriezeGroup::lattice()),
        Ok(Some(Vector::new([1, 0])))
    );
}

#[test]
fn every_fixed_set_of_a_frieze_group_is_fixed_by_an_operation_and_its_images_are_fixed_sets() {
    for &group in FriezeGroup::ALL {
        let ops = group.standard_setting().operations();
        let all = frieze(group);
        for e in &all {
            assert!(
                ops.iter()
                    .skip(1)
                    .any(|op| e.is_fixed_by(op, &FriezeGroup::lattice()).unwrap())
            );
            for op in ops {
                let image = e.image(op, &FriezeGroup::lattice()).unwrap();
                assert!(all.contains(&image), "{group:?} {e:?}");
            }
        }
    }
}

#[test]
fn the_fixed_sets_are_those_found_by_brute_force_in_every_dimension() {
    for &group in PlaneGroup::ALL {
        let ops = group.standard_setting().operations();
        agrees(ops, &TranslationLattice::full(), &format!("{group:?}"));
    }
    for &group in FriezeGroup::ALL {
        let ops = group.standard_setting().operations();
        agrees(ops, &FriezeGroup::lattice(), &format!("{group:?}"));
    }
    for &group in LineGroup::ALL {
        let ops = group.standard_setting().operations();
        agrees(ops, &TranslationLattice::full(), &format!("{group:?}"));
    }
    for group in space_groups() {
        agrees(&group.ops, &TranslationLattice::full(), &group.heading);
    }
}

#[test]
fn the_fixed_sets_of_pnma_are_the_sets_of_its_special_positions() {
    // Every rotation of Pnma is a screw rotation and every reflection but m x,1/4,z a glide
    // reflection (ITA 2006 p. 298), so that its fixed sets are the centres of 1̄ and the mirror
    // planes: the sets of the coordinates of its special positions 4a, 4b and 4c (p. 299), each
    // once modulo ℤ³.
    let lattice = TranslationLattice::full();
    let pnma = &space_groups()[0];
    let printed = crate::analysis::wyckoff::tests::printed_special_positions()
        .into_iter()
        .find(|(heading, _)| *heading == pnma.heading)
        .unwrap()
        .1;
    let mut expected: Vec<FixedSet<3>> = Vec::new();
    for (_, _, coordinates) in &printed {
        for c in coordinates {
            let c: Coordinates<3> = c.parse().unwrap();
            let point = exact::components(c.constant.components());
            let location = flat(&point, &directions(&c), "a test").unwrap();
            let set = FixedSet::new(&location, &lattice).unwrap();
            if !expected.contains(&set) {
                expected.push(set);
            }
        }
    }
    let sets = fixed_sets(&pnma.ops, &lattice).unwrap();
    assert_eq!(sets.len(), expected.len());
    assert!(sets.iter().all(|s| expected.contains(s)), "{sets:?}");
}

#[test]
fn the_fixed_sets_on_a_line_are_its_mirror_points() {
    // The fixed sets of a line group are the points of its special positions (Litvin (2007),
    // Table 3 - 1D): in pm (p1̄) the mirror points 1a at 0 and 1b at 1/2, in p1 none.
    let printed = crate::analysis::wyckoff::tests::printed_line_group_positions();
    assert_eq!(printed.len(), LineGroup::ALL.len());
    for (&group, rows) in LineGroup::ALL.iter().zip(&printed) {
        let ops = group.standard_setting().operations();
        let mut points: Vec<Rational> = fixed_sets(ops, &TranslationLattice::full())
            .unwrap()
            .iter()
            .map(|s| s.constant()[0])
            .collect();
        points.sort();
        let mut expected: Vec<Rational> = rows
            .iter()
            .filter(|(_, _, site, _)| site != "1")
            .map(|(_, _, _, coordinates)| coordinates[0].parse().unwrap())
            .collect();
        expected.sort();
        assert_eq!(points, expected, "{group:?}");
    }
}

/// Groups by name with their operations, and with their lattice where it is not of full rank.
type Named<const N: usize> = Vec<(String, Vec<AffineOp<N>>)>;
type NamedWithLattice<const N: usize> = Vec<(String, Vec<AffineOp<N>>, TranslationLattice<N>)>;

/// Every group of the tests with its lattice.
fn groups_of_every_dimension() -> (Named<1>, NamedWithLattice<2>, Named<3>) {
    let lines = LineGroup::ALL
        .iter()
        .map(|g| (format!("{g:?}"), g.standard_setting().operations().to_vec()))
        .collect();
    let planes = PlaneGroup::ALL
        .iter()
        .map(|g| {
            (
                format!("{g:?}"),
                g.standard_setting().operations().to_vec(),
                TranslationLattice::full(),
            )
        })
        .chain(FriezeGroup::ALL.iter().map(|g| {
            (
                format!("{g:?}"),
                g.standard_setting().operations().to_vec(),
                FriezeGroup::lattice(),
            )
        }))
        .collect();
    let spaces = space_groups()
        .into_iter()
        .map(|g| (g.heading, g.ops))
        .collect();
    (lines, planes, spaces)
}

/// The sets of the whole space fixed by the operations other than translations are the fixed
/// sets of the operations.
fn fixed_by_from_the_whole_space<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
    name: &str,
) {
    let mut found: Vec<FixedSet<N>> = Vec::new();
    for op in ops
        .iter()
        .filter(|op| *op.linear_part() != Matrix::identity())
    {
        for set in FixedSet::whole().fixed_by(op, lattice).unwrap() {
            if !found.contains(&set) {
                found.push(set);
            }
        }
    }
    let expected = fixed_sets(ops, lattice).unwrap();
    assert_eq!(found.len(), expected.len(), "{name}");
    for e in &expected {
        assert!(found.contains(e), "{name}: {e:?} is missing");
    }
}

#[test]
fn the_sets_of_the_whole_space_fixed_by_an_operation_are_its_fixed_sets() {
    let (lines, planes, spaces) = groups_of_every_dimension();
    for (name, ops) in lines {
        fixed_by_from_the_whole_space(&ops, &TranslationLattice::full(), &name);
    }
    for (name, ops, lattice) in planes {
        fixed_by_from_the_whole_space(&ops, &lattice, &name);
    }
    for (name, ops) in spaces {
        fixed_by_from_the_whole_space(&ops, &TranslationLattice::full(), &name);
    }
}

/// Each flat of a fixed set that an operation fixes lies in the set, is fixed by the operation,
/// and is found once.
fn fixed_by_within_the_fixed_sets<const N: usize>(
    ops: &[AffineOp<N>],
    lattice: &TranslationLattice<N>,
    name: &str,
) {
    let shifts = translations_near(lattice, &[], 2);
    for set in fixed_sets(ops, lattice).unwrap() {
        for op in ops {
            let parts = set.fixed_by(op, lattice).unwrap();
            for (i, part) in parts.iter().enumerate() {
                assert!(part.is_fixed_by(op, lattice).unwrap(), "{name}: {part:?}");
                // A point of the part lies on a translate of the set.
                let on_set = Coordinates {
                    linear: set.location.linear,
                    constant: part.constant(),
                };
                assert!(
                    translates(&set.location, &on_set, &shifts, lattice).is_some(),
                    "{name}: {part:?} is not in {set:?}"
                );
                assert!(part.dimension() <= set.dimension());
                assert!(!parts[i + 1..].contains(part));
            }
            if parts.contains(&set) {
                assert!(set.is_fixed_by(op, lattice).unwrap());
                assert_eq!(parts.len(), 1);
            }
        }
    }
}

#[test]
fn the_flats_of_a_fixed_set_fixed_by_an_operation_lie_in_it_and_are_fixed() {
    let (lines, planes, spaces) = groups_of_every_dimension();
    for (name, ops) in lines {
        fixed_by_within_the_fixed_sets(&ops, &TranslationLattice::full(), &name);
    }
    for (name, ops, lattice) in planes {
        fixed_by_within_the_fixed_sets(&ops, &lattice, &name);
    }
    for (name, ops) in spaces {
        fixed_by_within_the_fixed_sets(&ops, &TranslationLattice::full(), &name);
    }
}

/// The constants of the flats that (W, w) fixes modulo ℤᴺ, met with the whole space and compared
/// in `order`, sorted.
fn constants_fixed_by<const N: usize>(
    w: [[i64; N]; N],
    translation: [(i64, i64); N],
    order: Order,
) -> Vec<[Rational; N]> {
    let translation = translation.map(|(n, d)| BigFraction::of(Rational::new(n, d).unwrap()));
    let mut constants: Vec<[Rational; N]> = Flat::whole(order)
        .fixed_by(&Matrix::new(w), &translation, &TranslationLattice::full())
        .unwrap()
        .iter()
        .map(|f| exact::to_rationals(f.constant(), "test").unwrap())
        .collect();
    constants.sort();
    constants
}

#[test]
fn a_fixed_flat_is_written_as_its_least_translate_compared_in_either_order_in_every_dimension() {
    let r = |n, d| Rational::new(n, d).unwrap();
    // The reflection −x + 3/5 of a line fixes 3/10 and 4/5 modulo ℤ.
    for order in [Order::Forwards, Order::Backwards] {
        assert_eq!(
            constants_fixed_by([[-1]], [(3, 5)], order),
            vec![[r(3, 10)], [r(4, 5)]]
        );
    }
    // (y + 1/3, x − 1/3) fixes the line y = x − 1/3 modulo ℤ², of the points (x, x + 2/3): the
    // least from the first coordinate on is (0, 2/3), from the last backwards (1/3, 0).
    let swap = [[0, 1], [1, 0]];
    assert_eq!(
        constants_fixed_by(swap, [(1, 3), (-1, 3)], Order::Forwards),
        vec![[r(0, 1), r(2, 3)]]
    );
    assert_eq!(
        constants_fixed_by(swap, [(1, 3), (-1, 3)], Order::Backwards),
        vec![[r(1, 3), r(0, 1)]]
    );
    // (y + 1/3, x − 1/3, −z) fixes these lines at z = 0 and z = 1/2.
    let twofold = [[0, 1, 0], [1, 0, 0], [0, 0, -1]];
    assert_eq!(
        constants_fixed_by(twofold, [(1, 3), (-1, 3), (0, 1)], Order::Forwards),
        vec![[r(0, 1), r(2, 3), r(0, 1)], [r(0, 1), r(2, 3), r(1, 2)]]
    );
    assert_eq!(
        constants_fixed_by(twofold, [(1, 3), (-1, 3), (0, 1)], Order::Backwards),
        vec![[r(1, 3), r(0, 1), r(0, 1)], [r(1, 3), r(0, 1), r(1, 2)]]
    );
    // The screw rotation (−x + 1/2, −y, z + 1/4) fixes no point.
    let screw = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]];
    assert_eq!(
        constants_fixed_by(screw, [(1, 2), (0, 1), (1, 4)], Order::Forwards),
        Vec::<[Rational; 3]>::new()
    );
}

/// The orbits of the fixed sets of the site-symmetry groups other than the identity by their
/// definition: from the whole space on, the flats of each representative fixed by every operation
/// that does not fix all of it, each new one with its images under every operation of `order`.
fn special_orbits_from_every_operation<const N: usize, W: TranslationPart<N>>(
    ops: &[SymOp<N, NonMagnetic, W>],
    lattice: &TranslationLattice<N>,
    order: &[usize],
) -> Vec<Vec<FixedSet<N>>> {
    let mut orbits: Vec<Vec<FixedSet<N>>> = Vec::new();
    let mut queue = vec![FixedSet::whole()];
    let mut i = 0;
    while i < queue.len() {
        let f = queue[i];
        i += 1;
        for op in ops
            .iter()
            .filter(|op| *op.linear_part() != Matrix::identity())
        {
            for g in f.fixed_by(op, lattice).unwrap() {
                if g != f && !orbits.iter().any(|o| o.contains(&g)) {
                    let mut orbit: Vec<FixedSet<N>> = Vec::new();
                    for &j in order {
                        let y = g.image(&ops[j], lattice).unwrap();
                        if !orbit.contains(&y) {
                            orbit.push(y);
                        }
                    }
                    orbits.push(orbit);
                    queue.push(g);
                }
            }
        }
    }
    orbits
}

/// The special orbits of a group are those of their definition, in the same order, each in the
/// order of `order`: the elements left out are those whose flats and images are known.
fn same_special_orbits<
    const N: usize,
    W: TranslationPart<N>,
    L: Law<Element = SymOp<N, NonMagnetic, W>>,
>(
    group: &Group<L>,
    lattice: &TranslationLattice<N>,
    name: &str,
) {
    // The elements backwards, so that the identity is not the first.
    let order: Vec<usize> = (0..group.order()).rev().collect();
    assert_eq!(
        special_orbits(group, lattice, &order).unwrap(),
        special_orbits_from_every_operation(group.elements(), lattice, &order),
        "{name}"
    );
}

#[test]
fn the_special_orbits_are_those_from_every_operation_in_every_family() {
    for &group in CrystalClass::ALL {
        for &s in group.settings() {
            same_special_orbits(
                CrystalClass::group(s),
                TranslationLattice::ZERO,
                &format!("{s}"),
            );
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            same_special_orbits(
                PlanePointGroup::group(s),
                TranslationLattice::ZERO,
                &format!("{s}"),
            );
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            same_special_orbits(
                LinePointGroup::group(s),
                TranslationLattice::ZERO,
                &format!("{s}"),
            );
        }
    }
    for &group in PlaneGroup::ALL {
        for &s in group.settings() {
            let lattice = TranslationLattice::full();
            same_special_orbits(&PlaneGroup::affine_of(s).group, &lattice, &format!("{s}"));
        }
    }
    for &group in FriezeGroup::ALL {
        for &s in group.settings() {
            let lattice = FriezeGroup::lattice();
            same_special_orbits(&FriezeGroup::affine_of(s).group, &lattice, &format!("{s}"));
        }
    }
    for &group in LineGroup::ALL {
        for &s in group.settings() {
            let lattice = TranslationLattice::full();
            same_special_orbits(&LineGroup::affine_of(s).group, &lattice, &format!("{s}"));
        }
    }
    let lattice = TranslationLattice::<3>::full();
    for group in space_groups() {
        let elements =
            Group::from_elements(AffineLaw::new(lattice.clone()), &group.ops, group.ops.len())
                .unwrap();
        same_special_orbits(&elements, &lattice, &group.heading);
        // The same group with its origin moved to p, as a caller may give it: (W, Wp + w − p).
        let p = Vector::new([r(1, 8), r(1, 3), r(1, 5)]);
        let moved: Vec<AffineOp<3>> = group
            .ops
            .iter()
            .map(|op| {
                let w = op.point(p).unwrap().checked_sub(&p).unwrap();
                AffineOp::new(*op.linear_part(), w, NonMagnetic).unwrap()
            })
            .collect();
        let elements =
            Group::from_elements(AffineLaw::new(lattice.clone()), &moved, moved.len()).unwrap();
        same_special_orbits(&elements, &lattice, &format!("{} moved", group.heading));
    }
}

/// Bases of the subspaces of space spanned by vectors with entries −1 to 2: none, one vector,
/// two independent ones, and the unit vectors.
fn subspaces_of_space() -> Vec<Vec<[i64; 3]>> {
    let vectors: Vec<[i64; 3]> = (0..64)
        .map(|i| [i % 4 - 1, i / 4 % 4 - 1, i / 16 - 1])
        .filter(|v| *v != [0; 3])
        .collect();
    let mut sets: Vec<Vec<[i64; 3]>> = vec![vec![], vec![[1, 0, 0], [0, 1, 0], [0, 0, 1]]];
    for (i, &a) in vectors.iter().enumerate() {
        sets.push(vec![a]);
        for &b in &vectors[i + 1..] {
            // Linearly independent: their cross product is not zero.
            let cross = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            if cross != [0; 3] {
                sets.push(vec![a, b]);
            }
        }
    }
    sets
}

#[test]
fn a_flat_through_the_origin_is_the_one_solved_for() {
    let zero: [BigFraction; 3] = std::array::from_fn(|_| BigFraction::of(Rational::ZERO));
    let sets = subspaces_of_space();
    for directions in &sets {
        for order in [Order::Backwards, Order::Forwards] {
            let shortcut = flat_in(&zero, directions, order, "test").unwrap();
            let solved = flat_solved(&zero, directions, order, "test").unwrap();
            assert_eq!(shortcut.0, solved.0, "{directions:?}");
            assert!(solved.1.iter().all(BigFraction::is_zero), "{directions:?}");
            // Its constant 0 is its own least translate modulo ℤ³, in either order.
            let lattice = TranslationLattice::full();
            let least = least_translate_in(&solved.0, &zero, &lattice, &[], order).unwrap();
            assert!(least.0.iter().all(BigFraction::is_zero), "{directions:?}");
            let kept = Flat::new(solved.0, &zero, &lattice, order).unwrap();
            assert!(
                kept.constant.iter().all(BigFraction::is_zero),
                "{directions:?}"
            );
        }
    }
}

/// The image of each fixed set under each element, whether the element fixes it pointwise and
/// the flats of it the element fixes are those computed without the shortcuts for sets through
/// the origin: by the image of the constant, by a lattice translation that fixes it, by the
/// least translate and by the lattice translations of the operation.
fn same_through_the_origin<
    const N: usize,
    W: TranslationPart<N>,
    L: Law<Element = SymOp<N, NonMagnetic, W>>,
>(
    group: &Group<L>,
    lattice: &TranslationLattice<N>,
    name: &str,
) {
    let order: Vec<usize> = (0..group.order()).collect();
    let sets: Vec<FixedSet<N>> = std::iter::once(FixedSet::whole())
        .chain(
            special_orbits(group, lattice, &order)
                .unwrap()
                .into_iter()
                .flatten(),
        )
        .collect();
    for set in &sets {
        let c = exact::components(set.constant().components());
        for op in group.elements() {
            let along: Vec<[i64; N]> = set
                .directions()
                .iter()
                .map(|d| {
                    *op.linear_part()
                        .checked_apply(&Vector::new(*d))
                        .unwrap()
                        .components()
                })
                .collect();
            let (linear, constant) =
                flat_solved(&image(op, &c, lattice), &along, Order::Backwards, "test").unwrap();
            let constant = if (0..N).any(|j| lattice.periodic(j)) {
                least_translate_in(&linear, &constant, lattice, &[], Order::Backwards)
                    .unwrap()
                    .0
            } else {
                constant
            };
            let expected = FixedSet::of(&Flat {
                linear,
                constant,
                order: Order::Backwards,
            })
            .unwrap();
            assert_eq!(set.image(op, lattice).unwrap(), expected, "{name}: {set:?}");
            let fixed = set.directions().iter().zip(&along).all(|(d, a)| d == a)
                && fixing(op, &c, lattice).unwrap().is_some();
            assert_eq!(
                set.is_fixed_by(op, lattice).unwrap(),
                fixed,
                "{name}: {set:?}"
            );
            let w = exact::components(op.translation_vector().components());
            assert_eq!(
                set.exact().fixed_by(op.linear_part(), &w, lattice).unwrap(),
                set.exact()
                    .fixed_by_translations(op.linear_part(), &w, lattice)
                    .unwrap(),
                "{name}: {set:?}"
            );
        }
    }
}

#[test]
fn the_flats_fixed_through_the_origin_are_those_of_the_lattice_translations() {
    for &group in CrystalClass::ALL {
        for &s in group.settings() {
            let name = format!("{s}");
            same_through_the_origin(CrystalClass::group(s), TranslationLattice::ZERO, &name);
        }
    }
    for &group in PlanePointGroup::ALL {
        for &s in group.settings() {
            let name = format!("{s}");
            same_through_the_origin(PlanePointGroup::group(s), TranslationLattice::ZERO, &name);
        }
    }
    for &group in LinePointGroup::ALL {
        for &s in group.settings() {
            let name = format!("{s}");
            same_through_the_origin(LinePointGroup::group(s), TranslationLattice::ZERO, &name);
        }
    }
    for &group in PlaneGroup::ALL {
        for &s in group.settings() {
            let lattice = TranslationLattice::full();
            let name = format!("{s}");
            same_through_the_origin(&PlaneGroup::affine_of(s).group, &lattice, &name);
        }
    }
    for &group in FriezeGroup::ALL {
        for &s in group.settings() {
            let lattice = FriezeGroup::lattice();
            let name = format!("{s}");
            same_through_the_origin(&FriezeGroup::affine_of(s).group, &lattice, &name);
        }
    }
    for &group in LineGroup::ALL {
        for &s in group.settings() {
            let lattice = TranslationLattice::full();
            let name = format!("{s}");
            same_through_the_origin(&LineGroup::affine_of(s).group, &lattice, &name);
        }
    }
    let lattice = TranslationLattice::<3>::full();
    for group in space_groups() {
        let elements =
            Group::from_elements(AffineLaw::new(lattice.clone()), &group.ops, group.ops.len())
                .unwrap();
        same_through_the_origin(&elements, &lattice, &group.heading);
    }
}

/// The change of the constant of each flat along `sets` by a translation is the constant of the
/// flat through the translation, solved for, in either order.
fn same_change_of_the_constant<const N: usize>(sets: &[Vec<[i64; N]>]) {
    let zero: [BigFraction; N] = std::array::from_fn(|_| BigFraction::of(Rational::ZERO));
    let fractions = [r(0, 1), r(1, 1), r(-1, 1), r(1, 2), r(-2, 3), r(5, 7)];
    let translations: Vec<Vector<Rational, N>> =
        (0..fractions.len().pow(u32::try_from(N).unwrap()))
            .map(|k| {
                Vector::new(std::array::from_fn(|i| {
                    fractions[k / fractions.len().pow(u32::try_from(i).unwrap()) % fractions.len()]
                }))
            })
            .collect();
    for directions in sets {
        for order in [Order::Backwards, Order::Forwards] {
            let (linear, _) = flat_solved(&zero, directions, order, "test").unwrap();
            let change = constant_change(&linear, order).unwrap();
            for s in &translations {
                let (_, solved) = flat_solved(
                    &exact::components(s.components()),
                    &super::columns(&linear),
                    order,
                    "test",
                )
                .unwrap();
                assert_eq!(
                    *change.checked_apply(s).unwrap().components(),
                    exact::to_rationals(&solved, "test").unwrap(),
                    "{directions:?} {order:?} {s:?}"
                );
            }
        }
    }
}

#[test]
fn the_change_of_the_constant_is_the_constant_of_the_flat_through_the_translation() {
    same_change_of_the_constant(&subspaces_of_space());
    let plane: Vec<[i64; 2]> = (0..25)
        .map(|i| [i % 5 - 2, i / 5 - 2])
        .filter(|v| *v != [0; 2])
        .collect();
    let mut sets: Vec<Vec<[i64; 2]>> = vec![vec![], vec![[1, 0], [0, 1]]];
    sets.extend(plane.iter().map(|&v| vec![v]));
    same_change_of_the_constant(&sets);
    same_change_of_the_constant(&[vec![], vec![[1]], vec![[-3]]]);
}

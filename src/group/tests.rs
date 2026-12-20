//! Groups closed from ITA's generators list their elements in ITA's order, complete lists are
//! validated with the defect that refutes them, and the group functions obey the group laws.

use super::*;
use crate::basis::Uvw;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{Magnetic, NonMagnetic};
use crate::tolerances::CALLER_GROUP_ORDER;
use proptest::prelude::*;

const POSITIONS: &str =
    include_str!("../../references/itc/vol-a-table-3.2.3.2-general-positions.md");
const OPERATIONS: &str = include_str!("../../references/itc/vol-a-2006-symmetry-operations.md");

/// A coordinate triplet such as `-x+y,-x,z` as the matrix whose rows are its components.
fn triplet(s: &str) -> Matrix<i64, 3> {
    let rows: Vec<[i64; 3]> = s
        .split(',')
        .map(|component| {
            let mut row = [0; 3];
            let mut sign = 1;
            for c in component.chars() {
                match c {
                    '-' => sign = -1,
                    '+' => sign = 1,
                    'x' | 'y' | 'z' => {
                        row[usize::from(c as u8 - b'x')] += sign;
                        sign = 1;
                    }
                    _ => panic!("a triplet of x, y, z: {s}"),
                }
            }
            row
        })
        .collect();
    Matrix::new(rows.try_into().expect("three components"))
}

/// The printed general positions: (short symbol, axes, triplets in order).
fn general_positions() -> Vec<(String, String, Vec<Matrix<i64, 3>>)> {
    POSITIONS
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Short"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            let triplets = cells[4].split_whitespace().map(triplet).collect();
            (cells[0].to_string(), cells[1].to_string(), triplets)
        })
        .collect()
}

/// The numbers of ITA's selected generators of the entry with this short symbol and axes.
fn selected_generators(short: &str, axes: &str) -> Vec<usize> {
    let heading = match axes {
        "" | "hexagonal axes" => format!("## {short} — "),
        _ => format!("## {short}, {axes} — "),
    };
    let start = OPERATIONS
        .find(&heading)
        .unwrap_or_else(|| panic!("no entry {heading}"));
    let line = OPERATIONS[start..]
        .lines()
        .find(|l| l.starts_with("Generators selected"))
        .expect("a line of generators");
    let list = line.split_once(": ").expect("generators after the colon").1;
    if list == "none" {
        return Vec::new();
    }
    list.split("; ")
        .map(|n| n.trim_matches(|c| c == '(' || c == ')').parse().unwrap())
        .collect()
}

fn point(w: Matrix<i64, 3>) -> PointOp<3> {
    SymOp::new(w, (), NonMagnetic).unwrap()
}

#[test]
fn ita_generators_give_the_general_positions_in_printed_order() {
    let entries = general_positions();
    assert_eq!(entries.len(), 45);
    for (short, axes, triplets) in entries {
        let generators: Vec<PointOp<3>> = selected_generators(&short, &axes)
            .iter()
            .map(|&n| point(triplets[n - 1]))
            .collect();
        let group = Group::from_generators(PointLaw::default(), &generators, 48).unwrap();
        let listed: Vec<Matrix<i64, 3>> =
            group.elements().iter().map(|e| *e.linear_part()).collect();
        assert_eq!(listed, triplets, "{short} {axes}");
        let numbers: Vec<usize> = group
            .generators()
            .iter()
            .map(|&i| usize::from(i) + 1)
            .collect();
        assert_eq!(
            numbers,
            selected_generators(&short, &axes),
            "{short} {axes}"
        );
        // The printed list is a group, in the order given.
        let given: Vec<PointOp<3>> = triplets.iter().copied().map(point).collect();
        let complete = Group::from_elements(PointLaw::default(), &given, 48).unwrap();
        assert_eq!(complete.elements(), group.elements(), "{short} {axes}");
        assert_eq!(complete.table(), group.table(), "{short} {axes}");
    }
}

fn m_3m() -> Vec<PointOp<3>> {
    general_positions()
        .into_iter()
        .find(|(short, _, _)| short == "m-3m")
        .unwrap()
        .2
        .into_iter()
        .map(point)
        .collect()
}

#[test]
fn a_list_without_the_identity_is_reported_as_such() {
    // The elements of m-3m but the identity: the identity is reported, before the products that
    // are missing too.
    let mut ops = m_3m();
    let _identity = ops.remove(0);
    assert_eq!(
        Group::from_elements(PointLaw::default(), &ops, 48).map(|_| ()),
        Err(Error::NotGroup {
            operation: "group of operations",
            group_defect: GroupDefect::IdentityMissing
        })
    );
    // Only the identity missing from a closed list.
    let two = [point(Matrix::new([[-1, 0, 0], [0, -1, 0], [0, 0, 1]]))];
    assert_eq!(
        Group::from_elements(PointLaw::default(), &two, 48).map(|_| ()),
        Err(Error::NotGroup {
            operation: "group of operations",
            group_defect: GroupDefect::IdentityMissing
        })
    );
}

#[test]
fn duplicates_and_missing_products_are_reported_with_their_indices() {
    let ops = m_3m();
    let mut twice = ops[..4].to_vec();
    twice.push(ops[2]);
    assert_eq!(
        Group::from_elements(PointLaw::default(), &twice, 48).map(|_| ()),
        Err(Error::NotGroup {
            operation: "group of operations",
            group_defect: GroupDefect::Duplicate {
                first: 2,
                second: 4
            }
        })
    );
    // 1, 2 along z, 4⁺: the first missing product is 2 · 4⁺ = 4⁻.
    let four = point(Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]]));
    let list = [ops[0], ops[1], four];
    assert_eq!(
        Group::from_elements(PointLaw::default(), &list, 48).map(|_| ()),
        Err(Error::NotGroup {
            operation: "group of operations",
            group_defect: GroupDefect::ProductMissing { left: 1, right: 2 }
        })
    );
}

#[test]
fn the_bound_of_the_order_is_kept() {
    let ops = m_3m();
    assert_eq!(
        Group::from_elements(PointLaw::default(), &ops, 47).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "group of operations",
            bound: 47
        })
    );
    let generators = [ops[1], ops[2], ops[4], ops[12], ops[24]];
    assert_eq!(
        Group::from_generators(PointLaw::default(), &generators, 47).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "group of operations",
            bound: 47
        })
    );
    // A shear has infinite order: its powers exceed any bound.
    let shear = point(Matrix::new([[1, 1, 0], [0, 1, 0], [0, 0, 1]]));
    assert_eq!(
        Group::from_generators(PointLaw::default(), &[shear], CALLER_GROUP_ORDER).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "group of operations",
            bound: CALLER_GROUP_ORDER
        })
    );
}

fn r(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn affine(w: [[i64; 2]; 2], t: [Rational; 2]) -> AffineOp<2> {
    SymOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

const PLANE_GROUPS: &str = include_str!("../../references/itc/vol-a-2016-plane-groups.md");

/// A coordinate pair such as `-x+1/2,y+1/2` as an affine operation of the plane.
fn pair(s: &str) -> AffineOp<2> {
    let mut w = [[0; 2]; 2];
    let mut t = [Rational::ZERO; 2];
    for (i, component) in s.split(',').enumerate() {
        let mut term = String::new();
        let flush = |term: &mut String, w: &mut [[i64; 2]; 2], t: &mut [Rational; 2]| {
            let (sign, body) = match term.strip_prefix('-') {
                Some(b) => (-1, b.to_string()),
                None => (1, term.trim_start_matches('+').to_string()),
            };
            match body.as_str() {
                "" => {}
                "x" => w[i][0] += sign,
                "y" => w[i][1] += sign,
                f => {
                    let (n, d) = f.split_once('/').unwrap_or((f, "1"));
                    let v = Rational::new(sign * n.parse::<i64>().unwrap(), d.parse().unwrap())
                        .unwrap();
                    t[i] = t[i].checked_add(v).unwrap();
                }
            }
            term.clear();
        };
        for c in component.chars() {
            if (c == '+' || c == '-') && !term.is_empty() {
                flush(&mut term, &mut w, &mut t);
            }
            term.push(c);
        }
        flush(&mut term, &mut w, &mut t);
    }
    SymOp::new(Matrix::new(w), Vector::new(t), NonMagnetic).unwrap()
}

/// The printed plane groups: (symbol, centred, general position of the (0,0)+ set, selected
/// generators as operations).
fn plane_groups() -> Vec<(String, bool, Vec<AffineOp<2>>, Vec<AffineOp<2>>)> {
    PLANE_GROUPS
        .split("\n## ")
        .skip(1)
        .map(|entry| {
            let symbol = entry
                .split(" — ")
                .nth(1)
                .unwrap()
                .split(',')
                .next()
                .unwrap();
            let centred = entry.contains("Centring: (0,0)+ (1/2,1/2)+");
            let general = entry
                .lines()
                .find(|l| l.starts_with("| ") && !l.starts_with("| Multiplicity"))
                .unwrap();
            let coordinates = general.trim_matches('|').split('|').nth(3).unwrap().trim();
            let positions: Vec<AffineOp<2>> = coordinates.split("; ").map(pair).collect();
            let line = entry
                .lines()
                .find(|l| l.starts_with("Generators selected:"))
                .unwrap();
            let list = line.split_once(": ").unwrap().1;
            let h = r(1, 2);
            let generators = if list == "none" {
                Vec::new()
            } else {
                list.split("; ")
                    .map(|g| match g {
                        "t(1/2,1/2)" => affine([[1, 0], [0, 1]], [h, h]),
                        n => {
                            positions[n
                                .trim_matches(|c| c == '(' || c == ')')
                                .parse::<usize>()
                                .unwrap()
                                - 1]
                        }
                    })
                    .collect()
            };
            (symbol.to_string(), centred, positions, generators)
        })
        .collect()
}

#[test]
fn ita_generators_give_the_plane_groups_modulo_the_unit_cell_lattice() {
    let groups = plane_groups();
    assert_eq!(groups.len(), 17);
    let law = AffineLaw::new(TranslationLattice::full());
    let h = r(1, 2);
    let centring = affine([[1, 0], [0, 1]], [h, h]);
    for (symbol, centred, positions, generators) in groups {
        let group = Group::from_generators(law.clone(), &generators, 12).unwrap();
        if centred {
            // The (0,0)+ set and the same operations plus (1/2, 1/2), as sets: the closure
            // interleaves the centred cosets with the others.
            let mut printed: Vec<AffineOp<2>> = positions.clone();
            for p in &positions {
                printed.push(law.canonical(&centring.compose(p).unwrap()).unwrap());
            }
            assert_eq!(group.order(), printed.len(), "{symbol}");
            for p in &printed {
                assert!(group.find(p).unwrap().is_some(), "{symbol}: {p:?}");
            }
        } else {
            let printed: Vec<AffineOp<2>> = positions
                .iter()
                .map(|p| law.canonical(p).unwrap())
                .collect();
            assert_eq!(group.elements(), printed.as_slice(), "{symbol}");
        }
    }
}

#[test]
fn reduction_modulo_the_lattice_makes_affine_groups_finite() {
    // p2mg (ITA 2016, p. 182) without reduction: the glide squared is a translation, and the group
    // is infinite.
    let z = Rational::ZERO;
    let h = r(1, 2);
    let rotation = affine([[-1, 0], [0, -1]], [z, z]);
    let glide = affine([[-1, 0], [0, 1]], [h, z]);
    let unreduced = AffineLaw::new(TranslationLattice::zero());
    assert_eq!(
        Group::from_generators(unreduced, &[rotation, glide], 12).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "group of operations",
            bound: 12
        })
    );
    // Modulo ℤ², a translation by a lattice vector is the identity.
    let law = AffineLaw::new(TranslationLattice::full());
    let group = Group::from_generators(law, &[rotation, glide], 12).unwrap();
    let shifted = affine([[-1, 0], [0, 1]], [r(-3, 2), r(2, 1)]);
    assert_eq!(group.find(&shifted), Ok(Some(2)));
    // The frieze glide x + 1/2, −y modulo ℤ×{0} has order 2.
    let frieze = AffineLaw::new(TranslationLattice::new(&[Vector::new([1, 0])]).unwrap());
    let frieze_glide = affine([[1, 0], [0, -1]], [h, z]);
    assert_eq!(
        Group::from_generators(frieze, &[frieze_glide], 4).map(|g| g.order()),
        Ok(2)
    );
}

#[test]
fn an_operation_that_does_not_keep_the_lattice_is_refused() {
    // x ↔ y does not map ℤ×{0} onto itself: modulo that lattice its products would depend on the
    // representatives.
    let frieze = AffineLaw::new(TranslationLattice::new(&[Vector::new([1, 0])]).unwrap());
    let swap = affine([[0, 1], [1, 0]], [Rational::ZERO, r(1, 2)]);
    assert_eq!(
        Group::from_generators(frieze.clone(), &[swap], 200)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        Err(
            "group of affine operations: the linear part of an operation does not map the \
             lattice of translations onto itself: pass operations whose linear parts keep that \
             lattice"
                .to_string()
        )
    );
    let identity = affine([[1, 0], [0, 1]], [Rational::ZERO, Rational::ZERO]);
    assert!(matches!(
        Group::from_elements(frieze, &[identity, swap], 200),
        Err(Error::InvalidInput { .. })
    ));
    // A bound of 0 admits no group, not even the trivial one.
    assert_eq!(
        Group::from_generators(PointLaw::<3, NonMagnetic>::default(), &[], 0).map(|_| ()),
        Err(Error::OrderExceeded {
            operation: "group of operations",
            bound: 0
        })
    );
}

#[test]
fn magnetic_groups_combine_time_reversal() {
    // 4'/m: 4⁺ with time reversal, the inversion without; order 8, the elements 4⁺ and 4⁻ primed.
    let four = SymOp::new(
        Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]]),
        (),
        Magnetic(true),
    )
    .unwrap();
    let inversion = SymOp::new(Matrix::identity().map(|x: i64| -x), (), Magnetic(false)).unwrap();
    let group = Group::from_generators(PointLaw::default(), &[four, inversion], 96).unwrap();
    assert_eq!(group.order(), 8);
    let primed = group
        .elements()
        .iter()
        .filter(|e| e.has_time_reversal())
        .count();
    assert_eq!(primed, 4);
    // The time-reversed identity is no element.
    let reversed = SymOp::new(Matrix::identity(), (), Magnetic(true)).unwrap();
    assert_eq!(group.find(&reversed), Ok(None));
}

#[test]
fn subgroups_cosets_and_stabilisers_of_m_3m_have_the_orders_of_their_point_groups() {
    let group = Group::from_elements(PointLaw::default(), &m_3m(), 48).unwrap();
    // The subgroup generated by the fourfold rotation about z, (15) in ITA's list, is 4.
    let four = group
        .find(&point(Matrix::new([[0, -1, 0], [1, 0, 0], [0, 0, 1]])))
        .unwrap()
        .unwrap();
    let c4 = group.generated(&[four]).unwrap();
    assert_eq!(c4.len(), 4);
    assert!(group.is_subgroup(&c4).unwrap());
    assert!(!group.is_subgroup(&c4[..3]).unwrap());
    let representatives = group.left_coset_representatives(&c4).unwrap();
    assert_eq!(representatives.len(), 12);
    assert_eq!(representatives[0], group.identity());
    assert!(matches!(
        group.left_coset_representatives(&c4[..3]),
        Err(Error::InvalidInput {
            operation: "cosets",
            reason: "the elements given form no subgroup",
        })
    ));
    // The stabiliser in m-3m of the direction [001] is 4mm, of order 8; of [111], 3m, of
    // order 6.
    let act = |e: &PointOp<3>, u: &Uvw<3>| e.direction(*u);
    let s001 = group.stabiliser(&Uvw([0, 0, 1]), act).unwrap();
    assert_eq!(s001.len(), 8);
    assert!(group.is_subgroup(&s001).unwrap());
    assert_eq!(group.stabiliser(&Uvw([1, 1, 1]), act).unwrap().len(), 6);
}

/// The 48 elements of m-3m as a strategy of index lists.
fn indices() -> impl Strategy<Value = Vec<u16>> {
    prop::collection::vec(0_u16..48, 0..4)
}

/// Affine operations of the plane with the linear parts of p4mm and translations in eighths.
fn plane_operation() -> impl Strategy<Value = AffineOp<2>> {
    let linear = prop::sample::select(vec![
        [[1, 0], [0, 1]],
        [[0, -1], [1, 0]],
        [[-1, 0], [0, -1]],
        [[0, 1], [-1, 0]],
        [[-1, 0], [0, 1]],
        [[1, 0], [0, -1]],
        [[0, 1], [1, 0]],
        [[0, -1], [-1, 0]],
    ]);
    (linear, prop::array::uniform2(-8_i64..=8)).prop_map(|(w, t)| affine(w, t.map(|v| r(v, 8))))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn affine_groups_modulo_the_unit_cell_lattice_obey_the_group_laws(
        generators in prop::collection::vec(plane_operation(), 0..3),
        x in prop::array::uniform2(-8_i64..=8),
    ) {
        let law = AffineLaw::new(TranslationLattice::full());
        // Translations in eighths and the 8 linear parts: at most 8 · 64 elements modulo ℤ².
        let group = Group::from_generators(law.clone(), &generators, 512).unwrap();
        let n = u16::try_from(group.order()).unwrap();
        for g in &generators {
            prop_assert!(group.find(g).unwrap().is_some());
        }
        for a in 0..n {
            prop_assert_eq!(group.product(a, group.inverse(a)), Ok(group.identity()));
        }
        // The product of the representatives acts on a point as the two in turn, modulo ℤ².
        let x = Vector::new(x.map(|v| r(v, 8)));
        let e = group.elements();
        for a in 0..n.min(8) {
            for b in 0..n.min(8) {
                let ab = &e[usize::from(group.product(a, b).unwrap())];
                let direct = e[usize::from(a)].point(e[usize::from(b)].point(x).unwrap()).unwrap();
                prop_assert!(law.lattice.equivalent(&ab.point(x).unwrap(), &direct).unwrap());
            }
        }
        // Given in another order, the elements validate as the same group.
        let mut reversed = e.to_vec();
        reversed.reverse();
        let again = Group::from_elements(law, &reversed, 512).unwrap();
        prop_assert_eq!(again.order(), group.order());
    }

    #[test]
    fn the_product_table_is_a_group_table(a in 0_u16..48, b in 0_u16..48, c in 0_u16..48) {
        let group = Group::from_elements(PointLaw::default(), &m_3m(), 48).unwrap();
        let p = |x, y| group.product(x, y).unwrap();
        prop_assert_eq!(p(p(a, b), c), p(a, p(b, c)));
        prop_assert_eq!(p(a, group.identity()), a);
        prop_assert_eq!(p(group.inverse(a), a), group.identity());
        // The table agrees with the operations.
        let e = group.elements();
        prop_assert_eq!(&e[usize::from(p(a, b))], &e[usize::from(a)].compose(&e[usize::from(b)]).unwrap());
    }

    #[test]
    fn generated_subgroups_do_not_depend_on_the_order_of_the_generators(g in indices()) {
        let group = Group::from_elements(PointLaw::default(), &m_3m(), 48).unwrap();
        let h = group.generated(&g).unwrap();
        prop_assert!(group.is_subgroup(&h).unwrap());
        let mut reversed = g.clone();
        reversed.reverse();
        let mut a = h.clone();
        let mut b = group.generated(&reversed).unwrap();
        a.sort_unstable();
        b.sort_unstable();
        prop_assert_eq!(a, b);
        // Lagrange: the cosets partition the group.
        prop_assert_eq!(group.left_coset_representatives(&h).unwrap().len() * h.len(), 48);
        // The group closed from the same elements as operations is the same set.
        let ops: Vec<PointOp<3>> = g.iter().map(|&i| group.elements()[usize::from(i)]).collect();
        let closed = Group::from_generators(PointLaw::default(), &ops, 48).unwrap();
        let mut c: Vec<u16> = closed.elements().iter().map(|e| group.find(e).unwrap().unwrap()).collect();
        c.sort_unstable();
        let mut a = h.clone();
        a.sort_unstable();
        prop_assert_eq!(c, a);
    }
}

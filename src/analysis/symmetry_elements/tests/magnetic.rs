//! The symmetry elements of the magnetic point groups against their definition, on every setting:
//! the elements of the family group F, each with the time reversal of its defining operation, of
//! a grey group each without and with time reversal; and against the printed symbols of ITC
//! Vol. D Table 1.5.2.3 (pp. 111–112); in one and two dimensions on the magnetic superfamilies
//! built from the generators of F.

use super::super::elements_of;
use super::{Kind, SYMMETRY_OPERATIONS, printed};
use crate::analysis::descriptions::family::Described;
use crate::analysis::elements::fixed::directions;
use crate::analysis::{OperationDescription, SymmetryElement, SymmetryElementKind};
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::{CatalogueKey, MagneticPointGroup, PlanePointGroup, PointGroupKey};
use crate::group::magnetic::{self, Member};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
use crate::math::normal_form::nullspace;
use crate::op::PointOp;

type Rows = [[i64; 3]; 3];

fn product(a: &Rows, b: &Rows) -> Rows {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

fn image(w: &Rows, u: [i64; 3]) -> [i64; 3] {
    std::array::from_fn(|i| (0..3).map(|k| w[i][k] * u[k]).sum())
}

fn determinant(w: &Rows) -> i64 {
    w[0][0] * (w[1][1] * w[2][2] - w[1][2] * w[2][1])
        - w[0][1] * (w[1][0] * w[2][2] - w[1][2] * w[2][0])
        + w[0][2] * (w[1][0] * w[2][1] - w[1][1] * w[2][0])
}

/// The order of a matrix of finite order.
fn order(w: &Rows) -> u8 {
    let identity: Rows = std::array::from_fn(|i| std::array::from_fn(|j| i64::from(i == j)));
    let mut power = *w;
    let mut n = 1;
    while power != identity {
        power = product(&power, w);
        n += 1;
    }
    n
}

/// Whether W is an operation of the element set an element is named after, by its matrix: a
/// rotation of order n about the axis, a rotoinversion n̄ (a reflection 2̄) that reverses the
/// axis, or the inversion.
fn defines(w: &Rows, e: &SymmetryElement<3>) -> bool {
    let minus: Rows = w.map(|row| row.map(|x| -x));
    let axis = e.axis.map(|u| u.0);
    match e.kind {
        SymmetryElementKind::Rotation => {
            let u = axis.expect("a rotation axis of space has its axis");
            determinant(w) == 1 && image(w, u) == u && order(w) == e.n
        }
        SymmetryElementKind::Mirror | SymmetryElementKind::Rotoinversion => {
            let u = axis.expect("a mirror or rotoinversion axis has its axis");
            determinant(w) == -1 && image(w, u) == u.map(|x| -x) && order(&minus) == e.n
        }
        SymmetryElementKind::Centre => order(&minus) == 1,
        SymmetryElementKind::Glide | SymmetryElementKind::Screw => {
            unreachable!("a point group has no glide or screw")
        }
    }
}

/// The element without its time reversal.
fn geometry(e: &SymmetryElement<3>) -> SymmetryElement<3> {
    SymmetryElement {
        has_time_reversal: false,
        ..*e
    }
}

#[test]
fn the_elements_are_those_of_the_family_group_and_of_a_grey_group_twice() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let family = setting.family_group_map().setting().symmetry_elements();
            let elements = setting.symmetry_elements();
            let expected: Vec<SymmetryElement<3>> = if matches!(group, MagneticPointGroup::Grey(_))
            {
                family
                    .iter()
                    .flat_map(|e| {
                        [
                            *e,
                            SymmetryElement {
                                has_time_reversal: true,
                                ..*e
                            },
                        ]
                    })
                    .collect()
            } else {
                family.to_vec()
            };
            let found: Vec<SymmetryElement<3>> = if matches!(group, MagneticPointGroup::Grey(_)) {
                elements.to_vec()
            } else {
                elements.iter().map(geometry).collect()
            };
            assert_eq!(found, expected, "{setting}");
        }
    }
}

#[test]
fn each_element_carries_the_time_reversal_of_its_defining_operations() {
    for &group in MagneticPointGroup::ALL {
        for &setting in group.settings() {
            let elements = setting.symmetry_elements();
            for e in elements {
                // The time reversal of the operations the element is named after, by their
                // matrices.
                let mut reversal: Vec<bool> = setting
                    .operations()
                    .iter()
                    .filter(|op| defines(&(*op.linear_part()).into(), e))
                    .map(crate::op::PointOp::has_time_reversal)
                    .collect();
                reversal.sort_unstable();
                reversal.dedup();
                // And of the elements of that geometry.
                let listed: Vec<bool> = elements
                    .iter()
                    .filter(|o| geometry(o) == geometry(e))
                    .map(|o| o.has_time_reversal)
                    .collect();
                assert_eq!(listed, reversal, "{setting} {}", e.location);
            }
        }
    }
}

/// The elements written as their symbol, a prime for time reversal, and their location, sorted
/// as text.
fn written(group: &str) -> Vec<String> {
    let setting = group
        .parse::<MagneticPointGroup>()
        .unwrap()
        .standard_setting();
    let mut out: Vec<String> = setting
        .symmetry_elements()
        .iter()
        .map(|e| {
            let symbol = match e.kind {
                SymmetryElementKind::Rotation => e.n.to_string(),
                SymmetryElementKind::Rotoinversion => format!("-{}", e.n),
                SymmetryElementKind::Mirror => "m".to_owned(),
                SymmetryElementKind::Centre => "-1".to_owned(),
                SymmetryElementKind::Glide | SymmetryElementKind::Screw => {
                    unreachable!("a point group has no glide or screw")
                }
            };
            let prime = if e.has_time_reversal { "'" } else { "" };
            format!("{symbol}{prime} {}", e.location)
        })
        .collect();
    out.sort();
    out
}

/// ITC Vol. D Table 1.5.2.3, pp. 111–112.
const MAGNETIC_POINT_GROUPS: &str =
    include_str!("../../../../references/itc/vol-d-table-1.5.2.3.md");

/// A printed point operation other than 1: its kind and n, whether it has a sense, its axis (of
/// a reflection its normal) and its location written with the first non-zero component of each
/// of its directions positive (`docs/conventions.md`, "Locations of operations with
/// translations").
struct PrintedOperation {
    kind: Kind,
    n: u8,
    signed: bool,
    axis: Option<[i64; 3]>,
    location: String,
}

/// The printed operations of the symmorphic space group of a family (ITA 2006, Part 7,
/// `references/itc/vol-a-2006-symmetry-operations.md`), by the heading of its entry.
fn printed_operations(heading: &str) -> Vec<PrintedOperation> {
    let heading = format!("## {heading} — ");
    let start = SYMMETRY_OPERATIONS.find(&heading).unwrap();
    let block = &SYMMETRY_OPERATIONS[start + heading.len()..];
    let block = &block[..block.find("\n## ").unwrap_or(block.len())];
    block
        .lines()
        .filter(|l| l.starts_with('('))
        .filter_map(|l| printed::<3>(l.split_once(") ").unwrap().1))
        .map(|op| {
            let mut location = op.location;
            let mut lines = directions(&location);
            for (j, line) in lines.iter_mut().enumerate() {
                if line.iter().find(|&&x| x != 0).is_some_and(|&x| x < 0) {
                    *line = line.map(|x| -x);
                    let mut rows = *location.linear.rows();
                    for row in &mut rows {
                        row[j] = -row[j];
                    }
                    location.linear = Matrix::new(rows);
                }
            }
            let axis = match op.kind {
                Kind::Inversion => None,
                Kind::Reflection => Some(nullspace(&lines)[0]),
                Kind::Rotation | Kind::Rotoinversion => Some(lines[0]),
            };
            PrintedOperation {
                kind: op.kind,
                n: op.n,
                signed: op.n > 2,
                axis,
                location: location.to_string(),
            }
        })
        .collect()
}

/// Whether two directions lie on one line.
fn parallel(a: &[i64; 3], b: &[i64; 3]) -> bool {
    (0..3).all(|i| a[(i + 1) % 3] * b[(i + 2) % 3] == a[(i + 2) % 3] * b[(i + 1) % 3])
}

/// The number of axes, each line once, of the operations given.
fn axes(operations: &[PrintedOperation], named: &[usize]) -> usize {
    let mut found: Vec<[i64; 3]> = Vec::new();
    for &i in named {
        let axis = operations[i].axis.unwrap();
        if !found.iter().any(|a| parallel(a, &axis)) {
            found.push(axis);
        }
    }
    found.len()
}

/// The primes that the column "Symmetry operators" of Table 1.5.2.3 gives the printed
/// operations of the family, in their order: each operator (`2'_y`, `±-6'_z`, `3(2'_⊥)`,
/// `4(±-3')`) names the operations of its symbol, of its sense ± and of its subscript (`x`, `y`,
/// `z`, `xy`, `-xy`, or `⊥`, perpendicular to the principal axis c), the count k the number of
/// their axes; a count without a subscript, as the cubic rows print it, names the operations
/// about the k axes of one kind, those whose directions have one, two or three non-zero
/// components, or about all axes of its symbol where they are k.
fn primes(operations: &[PrintedOperation], operators: &str) -> Vec<bool> {
    let mut primes: Vec<Option<bool>> = vec![None; operations.len()];
    for operator in operators.split(", ").filter(|&o| o != "1") {
        let (count, rest) = match operator.split_once('(') {
            Some((k, rest)) => (
                Some(k.parse::<usize>().unwrap()),
                rest.trim_end_matches(')'),
            ),
            None => (None, operator),
        };
        let (signed, rest) = match rest.strip_prefix('±') {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        let (rest, subscript) = match rest.split_once('_') {
            Some((o, s)) => (o, Some(s)),
            None => (rest, None),
        };
        let (symbol, prime) = match rest.strip_suffix('\'') {
            Some(o) => (o, true),
            None => (rest, false),
        };
        let (kind, n) = match (symbol.strip_prefix('-'), symbol) {
            (Some("1"), _) => (Kind::Inversion, 1),
            (Some(n), _) => (Kind::Rotoinversion, n.parse().unwrap()),
            (None, "m") => (Kind::Reflection, 2),
            (None, n) => (Kind::Rotation, n.parse().unwrap()),
        };
        let along = |axis: &[i64; 3]| match subscript {
            None => true,
            Some("x") => parallel(axis, &[1, 0, 0]),
            Some("y") => parallel(axis, &[0, 1, 0]),
            Some("z") => parallel(axis, &[0, 0, 1]),
            Some("xy") => parallel(axis, &[1, 1, 0]),
            Some("-xy") => parallel(axis, &[1, -1, 0]),
            Some("⊥") => axis[2] == 0,
            Some(other) => panic!("no subscript {other}"),
        };
        let mut named: Vec<usize> = (0..operations.len())
            .filter(|&i| {
                let op = &operations[i];
                op.kind == kind
                    && op.n == n
                    && op.signed == signed
                    && op.axis.as_ref().is_none_or(along)
            })
            .collect();
        if let Some(k) = count {
            if subscript.is_none() && axes(operations, &named) != k {
                let kind_of = |i: usize| {
                    operations[i]
                        .axis
                        .unwrap()
                        .iter()
                        .filter(|&&x| x != 0)
                        .count()
                };
                let of_k: Vec<usize> = (1..=3)
                    .filter(|&c| {
                        let ops: Vec<usize> =
                            named.iter().copied().filter(|&i| kind_of(i) == c).collect();
                        !ops.is_empty() && axes(operations, &ops) == k
                    })
                    .collect();
                assert_eq!(of_k.len(), 1, "{operator}: one kind of axes");
                named.retain(|&i| kind_of(i) == of_k[0]);
            }
            assert_eq!(axes(operations, &named), k, "{operator}");
        }
        assert!(!named.is_empty(), "{operator} names no printed operation");
        for i in named {
            assert!(primes[i].is_none(), "{operator}: an operation named twice");
            primes[i] = Some(prime);
        }
    }
    primes
        .into_iter()
        .map(|p| p.expect("each printed operation is named"))
        .collect()
}

/// The elements of the printed operations, each operation with the primes `reversals` gives it,
/// written as `written` writes them: about each axis the rotation named after the highest n,
/// with the primes of its operations of that n; the rotoinversion n̄ of each n > 2; each mirror
/// (2̄) and the centre (1̄), each with the primes of its operations.
fn expected(operations: &[PrintedOperation], reversals: &[Vec<bool>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (op, primes) in operations.iter().zip(reversals) {
        let symbol = match op.kind {
            Kind::Rotation => {
                let highest = operations
                    .iter()
                    .filter(|o| o.kind == Kind::Rotation)
                    .filter(|o| parallel(&o.axis.unwrap(), &op.axis.unwrap()))
                    .map(|o| o.n)
                    .max()
                    .unwrap();
                if op.n != highest {
                    continue;
                }
                op.n.to_string()
            }
            Kind::Rotoinversion => format!("-{}", op.n),
            Kind::Reflection => "m".to_owned(),
            Kind::Inversion => "-1".to_owned(),
        };
        for &prime in primes {
            let prime = if prime { "'" } else { "" };
            let text = format!("{symbol}{prime} {}", op.location);
            if !out.contains(&text) {
                out.push(text);
            }
        }
    }
    out.sort();
    out
}

/// The elements read from ITC Vol. D Table 1.5.2.3 (pp. 111–112), whose column "Symmetry
/// operators" gives the prime of each operation, at the locations of the operations of P12/m1,
/// P−6m2, P6/m and Pm−3m (ITA 2006, Part 7, pp. 160, 586, 562, 674); of the grey group 2/m1′
/// the operations of 2/m, each without and with time reversal (Vol. D § 1.5.2.1,
/// eq. (1.5.2.1)).
#[test]
fn the_elements_carry_the_primes_of_the_printed_symbols() {
    let table = crate::tests::table(MAGNETIC_POINT_GROUPS, "ITC Vol. D Table 1.5.2.3");
    let column = table.column("Symmetry operators").unwrap();
    for (group, family, short, grey) in [
        ("2'/m", "2/m, unique axis b", "2'/m", false),
        ("-6'm2'", "-6m2", "-6'm2'", false),
        ("6'/m", "6/m", "6'/m", false),
        ("m'-3'm", "m-3m", "m'-3'm", false),
        ("2/m1'", "2/m, unique axis b", "2/m", true),
    ] {
        let operations = printed_operations(family);
        let operators = &crate::tests::row(&table, "Short", short)[column];
        let reversals: Vec<Vec<bool>> = primes(&operations, operators)
            .into_iter()
            .map(|p| if grey { vec![false, true] } else { vec![p] })
            .collect();
        assert_eq!(written(group), expected(&operations, &reversals), "{group}");
    }
}

/// Whether W of dimension 1 or 2 is an operation an element of a point group is named after, by
/// its matrix: the reflection −1 of the line; a rotation of the plane of order n, a reflection of
/// the plane reversing the normal.
fn defines_below_space<const N: usize>(w: &Matrix<i64, N>, e: &SymmetryElement<N>) -> bool {
    let det = w.det().unwrap();
    let mut power = *w;
    let mut order = 1;
    while power != Matrix::identity() {
        power = power.checked_mul(w).unwrap();
        order += 1;
    }
    match e.kind {
        SymmetryElementKind::Rotation => det == 1 && order == e.n,
        SymmetryElementKind::Mirror => {
            let u = e.axis.expect("a mirror has its normal").0;
            let image: [i64; N] =
                std::array::from_fn(|i| (0..N).map(|k| w.rows()[i][k] * u[k]).sum());
            det == -1 && image == u.map(|x| -x)
        }
        _ => unreachable!("a point group of the line or the plane has rotations and mirrors"),
    }
}

/// The elements of every member of the magnetic superfamily of every setting of a family of
/// point groups of dimension 1 or 2, built from its generators ([`magnetic::generators`]), against their
/// definition: those of F, of a grey group each without and with time reversal, each with the
/// time reversal of the operations it is named after.
fn elements_of_the_superfamily_against_their_definition<K, const N: usize>()
where
    K: Described<N> + PointGroupKey<Operation = PointOp<N>>,
{
    for &key in K::ALL {
        for &setting in K::settings_of(key) {
            let family = setting.symmetry_elements();
            let order = setting.operations().len();
            let count = setting.generators().len();
            let mut members = vec![Member::White, Member::Grey];
            let assignments: Vec<Vec<bool>> = (1_u32..1 << count)
                .map(|flags| (0..count).map(|i| flags >> i & 1 == 1).collect())
                .collect();
            for reversed in &assignments {
                let generated =
                    magnetic::generators(setting.generators(), Member::BlackWhite(reversed));
                let group =
                    Group::from_generators(PointLaw::default(), &generated, 2 * order).unwrap();
                // An assignment that defines no homomorphism onto {1, 1′} generates F1′.
                if group.order() == order {
                    members.push(Member::BlackWhite(reversed));
                }
            }
            for member in members {
                let grey = matches!(member, Member::Grey);
                let what = format!("{key:?} {} {member:?}", setting.number());
                let ops = Group::from_generators(
                    PointLaw::default(),
                    &magnetic::generators(setting.generators(), member),
                    2 * order,
                )
                .unwrap()
                .elements()
                .to_vec();
                let linear: Vec<OperationDescription<N>> = ops
                    .iter()
                    .map(|op| {
                        let k = setting
                            .operations()
                            .iter()
                            .position(|f| f.linear_part() == op.linear_part())
                            .unwrap();
                        OperationDescription {
                            has_time_reversal: op.has_time_reversal(),
                            ..K::descriptions_of(setting)[k]
                        }
                    })
                    .collect();
                let elements = elements_of(&ops, &linear, TranslationLattice::ZERO, &[]).unwrap();
                let expected: Vec<SymmetryElement<N>> = if grey {
                    family
                        .iter()
                        .flat_map(|e| {
                            [
                                *e,
                                SymmetryElement {
                                    has_time_reversal: true,
                                    ..*e
                                },
                            ]
                        })
                        .collect()
                } else {
                    family.to_vec()
                };
                let found: Vec<SymmetryElement<N>> = if grey {
                    elements.clone()
                } else {
                    elements
                        .iter()
                        .map(|e| SymmetryElement {
                            has_time_reversal: false,
                            ..*e
                        })
                        .collect()
                };
                assert_eq!(found, expected, "{what}");
                for e in &elements {
                    let mut reversal: Vec<bool> = ops
                        .iter()
                        .filter(|op| defines_below_space(op.linear_part(), e))
                        .map(PointOp::has_time_reversal)
                        .collect();
                    reversal.sort_unstable();
                    reversal.dedup();
                    let listed: Vec<bool> = elements
                        .iter()
                        .filter(|o| o.location == e.location && o.kind == e.kind && o.n == e.n)
                        .map(|o| o.has_time_reversal)
                        .collect();
                    assert_eq!(listed, reversal, "{what} {}", e.location);
                }
            }
        }
    }
}

#[test]
fn the_elements_of_the_magnetic_groups_of_the_line_are_those_of_their_definition() {
    elements_of_the_superfamily_against_their_definition::<LinePointGroup, 1>();
}

#[test]
fn the_elements_of_the_magnetic_groups_of_the_plane_are_those_of_their_definition() {
    elements_of_the_superfamily_against_their_definition::<PlanePointGroup, 2>();
}

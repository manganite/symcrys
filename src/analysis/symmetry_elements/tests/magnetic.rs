//! The symmetry elements of the magnetic point groups against their definition, on every setting:
//! the elements of the family group F, each with the time reversal of its defining operation, of
//! a grey group each without and with time reversal; and against the printed symbols of ITC
//! Vol. D Table 1.5.2.3 (pp. 111–112); in one and two dimensions on the magnetic superfamilies
//! built from the generators of F.

use super::super::elements_of;
use crate::analysis::descriptions::family::Described;
use crate::analysis::{OperationDescription, SymmetryElement, SymmetryElementKind};
use crate::catalogue::line::LinePointGroup;
use crate::catalogue::{CatalogueKey, MagneticPointGroup, PlanePointGroup, PointGroupKey};
use crate::group::magnetic::{self, Member};
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::Matrix;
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

fn sorted(printed: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = printed.iter().map(|&s| s.to_owned()).collect();
    out.sort();
    out
}

/// The elements read from the printed symbols (ITC Vol. D Table 1.5.2.3, pp. 111–112): the primes
/// of their entries, and those of the products of the operations the entries name. Of `2'/m` the
/// centre −1′ = 2′·m. Of `-6'm2'` the powers of −6′ alternate, (−6′)² = 3 and (−6′)³ = m′. Of
/// `6'/m` the axis 6′ holds 3 = (6′)² and 2′ = (6′)³, so −1′ = 2′·m, −3′ = −1′·3 and −6 = −1′·6′.
/// Of `m'-3'm` the centre −1′ = (−3′)³, the axis 4′ = m′·m of the mirrors at 45° with 2 = (4′)²,
/// −4 = −1′·4′, 3 = (−3′)², and 2′ = −1′·m along ⟨110⟩. The locations are those of the
/// operations of P12/m1, P−6m2, P6/m and Pm−3m (ITA 2006, Part 7, pp. 160, 586, 562, 674;
/// `references/itc/vol-a-2006-symmetry-operations.md`), each written with the first non-zero
/// component of its direction positive (`docs/conventions.md`, "Locations of operations with
/// translations"): the printed `-x,x,-x`, `-x,-x,x`, `-x,0,x` and `-x,y,x` as `x,-x,x`, `x,x,-x`,
/// `x,0,-x` and `x,y,-x`.
#[test]
fn the_elements_carry_the_primes_of_the_printed_symbols() {
    assert_eq!(
        written("2'/m"),
        sorted(&["-1' 0,0,0", "2' 0,y,0", "m x,0,z"])
    );
    assert_eq!(
        written("-6'm2'"),
        sorted(&[
            "-6' 0,0,z",
            "3 0,0,z",
            "m' x,y,0",
            "m x,-x,z",
            "m x,2x,z",
            "m 2x,x,z",
            "2' x,-x,0",
            "2' x,2x,0",
            "2' 2x,x,0",
        ])
    );
    assert_eq!(
        written("6'/m"),
        sorted(&["6' 0,0,z", "-6 0,0,z", "-3' 0,0,z", "m x,y,0", "-1' 0,0,0"])
    );
    assert_eq!(
        written("m'-3'm"),
        sorted(&[
            "-1' 0,0,0",
            "4' 0,0,z",
            "4' 0,y,0",
            "4' x,0,0",
            "-4 0,0,z",
            "-4 0,y,0",
            "-4 x,0,0",
            "3 x,x,x",
            "3 x,-x,x",
            "3 x,-x,-x",
            "3 x,x,-x",
            "-3' x,x,x",
            "-3' x,-x,x",
            "-3' x,-x,-x",
            "-3' x,x,-x",
            "2' x,x,0",
            "2' x,-x,0",
            "2' 0,y,y",
            "2' 0,y,-y",
            "2' x,0,x",
            "2' x,0,-x",
            "m' x,y,0",
            "m' x,0,z",
            "m' 0,y,z",
            "m x,-x,z",
            "m x,x,z",
            "m x,y,-y",
            "m x,y,y",
            "m x,y,-x",
            "m x,y,x",
        ])
    );
    assert_eq!(
        written("2/m1'"),
        sorted(&[
            "-1 0,0,0",
            "-1' 0,0,0",
            "2 0,y,0",
            "2' 0,y,0",
            "m x,0,z",
            "m' x,0,z",
        ])
    );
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

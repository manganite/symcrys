//! The symmetry elements of the magnetic point groups against their definition, on every setting:
//! the elements of the family group F, each with the time reversal of its defining operation, of
//! a grey group each without and with time reversal; and against the printed symbols of ITC
//! Vol. D Table 1.5.2.3 (pp. 111–112).

use crate::analysis::{SymmetryElement, SymmetryElementKind};
use crate::catalogue::{CatalogueKey, MagneticPointGroup};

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
            let family = setting.family_group().setting().symmetry_elements();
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
        .default_setting();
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

/// The elements read from the printed symbol: the primes of its entries on the elements of the
/// positions of F, the powers of a primed rotoinversion −6′ alternating, (−6′)² = 3 and
/// (−6′)³ = m′, and of 2′/m the centre −1′ = 2′·m. The locations are those of the operations of
/// the classes (ITA 2016 Tables 1.4.2.1–1.4.2.3, p. 52; for −6m2 the operations of P−6m2, No.
/// 187).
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

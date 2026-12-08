use std::fmt::Write;

use super::{SymmetryElement, SymmetryElementKind, elements_in, elements_of, order};
use crate::analysis::elements::fixed::tests::{
    printed_vector, r, space_groups, translations_near, whole,
};
use crate::analysis::elements::fixed::{FixedSet, directions, fixed_sets, flat};
use crate::analysis::orbits::caller::fixing;
use crate::analysis::{
    AffineOperationDescription, AffineOperationKind, OperationDescription, Sense,
};
use crate::catalogue::{CatalogueKey, FriezeGroup, LineGroup, PlaneGroup};
use crate::error::Error;
use crate::group::translations::TranslationLattice;
use crate::lattice::Coordinates;
use crate::math::exact::{self, BigFraction};
use crate::math::normal_form::nullspace;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::SYMMETRY_ELEMENTS;

fn point(x: Rational, y: Rational) -> Vector<Rational, 2> {
    Vector::new([x, y])
}

/// A group with translations as the tests take it: its operations modulo the lattice, centred
/// copies included, the lattice and the centring.
struct Group<const N: usize> {
    name: String,
    ops: Vec<AffineOp<N>>,
    lattice: TranslationLattice<N>,
    centring: Vec<Vector<Rational, N>>,
}

impl<const N: usize> Group<N> {
    fn elements(&self) -> Vec<SymmetryElement<N>> {
        let linear: Vec<OperationDescription<N>> = self
            .ops
            .iter()
            .map(|op| op.describe().unwrap().linear)
            .collect();
        elements_of(&self.ops, &linear, &self.lattice, &self.centring).unwrap()
    }

    fn shifts(&self, reach: i64) -> Vec<Vector<Rational, N>> {
        translations_near(&self.lattice, &self.centring, reach)
    }

    /// Whether a vector is a translation of the lattice or of the centring.
    fn translation(&self, v: &Vector<Rational, N>) -> bool {
        self.lattice.contains(v).unwrap()
            || self
                .centring
                .iter()
                .any(|tau| self.lattice.contains(&v.checked_sub(tau).unwrap()).unwrap())
    }
}

fn plane_groups() -> Vec<Group<2>> {
    PlaneGroup::ALL
        .iter()
        .map(|&g| Group {
            name: format!("{g:?}"),
            ops: g.default_setting().operations().to_vec(),
            lattice: TranslationLattice::full(),
            centring: g.centring_translations().to_vec(),
        })
        .collect()
}

fn frieze_groups() -> Vec<Group<2>> {
    FriezeGroup::ALL
        .iter()
        .map(|&g| Group {
            name: format!("{g:?}"),
            ops: g.default_setting().operations().to_vec(),
            lattice: FriezeGroup::lattice(),
            centring: Vec::new(),
        })
        .collect()
}

fn line_groups() -> Vec<Group<1>> {
    LineGroup::ALL
        .iter()
        .map(|&g| Group {
            name: format!("{g:?}"),
            ops: g.default_setting().operations().to_vec(),
            lattice: TranslationLattice::full(),
            centring: Vec::new(),
        })
        .collect()
}

/// The printed entries of "Symmetry operations", each with the centring of its block.
type Printed = Vec<(Vector<Rational, 3>, String)>;

fn space_groups_with_translations() -> Vec<(Group<3>, Printed)> {
    space_groups()
        .into_iter()
        .map(|g| {
            (
                Group {
                    name: g.heading,
                    ops: g.ops,
                    lattice: TranslationLattice::full(),
                    centring: g.centring,
                },
                g.printed,
            )
        })
        .collect()
}

/// The kind of an operation other than 1 and a translation, by its linear part.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Rotation,
    Reflection,
    Inversion,
    Rotoinversion,
}

/// An operation as print or a description gives it: its kind, its n, its sense about the
/// direction `about`, its location, its screw or glide vector and its inversion point.
#[derive(Debug)]
struct Operation<const N: usize> {
    kind: Kind,
    n: u8,
    sense: i64,
    about: [i64; N],
    location: Coordinates<N>,
    vector: Vector<Rational, N>,
    point: Option<Vector<Rational, N>>,
}

fn described<const N: usize>(d: &AffineOperationDescription<N>) -> Option<Operation<N>> {
    let kind = match d.kind {
        AffineOperationKind::Rotation | AffineOperationKind::ScrewRotation => Kind::Rotation,
        AffineOperationKind::Reflection | AffineOperationKind::GlideReflection => Kind::Reflection,
        AffineOperationKind::Inversion => Kind::Inversion,
        AffineOperationKind::Rotoinversion => Kind::Rotoinversion,
        AffineOperationKind::Identity | AffineOperationKind::Translation => return None,
    };
    Some(Operation {
        kind,
        n: d.linear.n,
        sense: if d.linear.sense == Some(Sense::Minus) {
            -1
        } else {
            1
        },
        about: d.linear.axis.map_or([0; N], |a| a.0),
        location: d.location.unwrap(),
        vector: d.intrinsic_translation.unwrap_or(Vector::zero()),
        point: d.inversion_point,
    })
}

/// An entry of a block "Symmetry operations" as printed (`2(0,0,1/2) 1/4,0,z`, `a x,y,1/4`,
/// `-4+ 1/2,0,z; 1/2,0,1/4`, `g x,0`); none for 1 and t(…). The sense of a rotation is about
/// the direction of the parameter of its printed location (ITA 2006 § 11.1.2, pp. 810–811).
fn printed<const N: usize>(body: &str) -> Option<Operation<N>> {
    let (symbol, rest) = body.split_once(' ')?;
    let (location, point) = match rest.split_once("; ") {
        Some((l, p)) => (l, Some(vector::<N>(p))),
        None => (rest, None),
    };
    let location: Coordinates<N> = location.parse().unwrap();
    let (name, printed_vector) = match symbol.split_once('(') {
        Some((n, v)) => (n, Some(vector::<N>(v.trim_end_matches(')')))),
        None => (symbol, None),
    };
    let (bar, name) = match name.strip_prefix('-') {
        Some(n) => (true, n),
        None => (false, name),
    };
    let (name, sense) = if let Some(n) = name.strip_suffix('+') {
        (n, 1)
    } else if let Some(n) = name.strip_suffix('-') {
        (n, -1)
    } else {
        (name, 1)
    };
    let half = |j: usize| {
        let mut v = Vector::zero();
        v[j] = r(1, 2);
        v
    };
    let (kind, n, vector) = match (bar, name) {
        (true, "1") => (Kind::Inversion, 1, None),
        (true, n) => (Kind::Rotoinversion, n.parse().unwrap(), None),
        (false, "m") => (Kind::Reflection, 2, None),
        (false, "a" | "g") => (Kind::Reflection, 2, Some(printed_vector.unwrap_or(half(0)))),
        (false, "b") => (Kind::Reflection, 2, Some(printed_vector.unwrap_or(half(1)))),
        (false, "c") => (Kind::Reflection, 2, Some(printed_vector.unwrap_or(half(2)))),
        (false, "n" | "d" | "e") => (Kind::Reflection, 2, printed_vector),
        (false, n) => (Kind::Rotation, n.parse().unwrap(), printed_vector),
    };
    Some(Operation {
        kind,
        n,
        sense,
        about: directions(&location).first().copied().unwrap_or([0; N]),
        location,
        vector: vector.unwrap_or(Vector::zero()),
        point,
    })
}

fn vector<const N: usize>(text: &str) -> Vector<Rational, N> {
    let parts: Vec<Rational> = text.split(',').map(|x| x.parse().unwrap()).collect();
    Vector::new(std::array::from_fn(|i| parts[i]))
}

fn dot<const N: usize>(n: &[i64; N], v: &[Rational; N]) -> Rational {
    n.iter().zip(v).fold(Rational::ZERO, |s, (&a, x)| {
        s.checked_add(x.checked_mul(r(a, 1)).unwrap()).unwrap()
    })
}

fn scaled<const N: usize>(v: &Vector<Rational, N>, k: i64) -> Vector<Rational, N> {
    Vector::new(v.components().map(|x| x.checked_mul(r(k, 1)).unwrap()))
}

/// The normals of the flat `a` where the flat `b` is parallel to it; none otherwise.
fn parallel<const N: usize>(a: &Coordinates<N>, b: &Coordinates<N>) -> Option<Vec<[i64; N]>> {
    let (da, db) = (directions(a), directions(b));
    let normals = nullspace(&da);
    (da.len() == db.len()
        && db.iter().all(|d| {
            normals
                .iter()
                .all(|n| n.iter().zip(d).map(|(x, y)| x * y).sum::<i64>() == 0)
        }))
    .then_some(normals)
}

/// Whether v lies in the span of the directions whose normals are given.
fn along<const N: usize>(normals: &[[i64; N]], v: &Vector<Rational, N>) -> bool {
    normals.iter().all(|n| dot(n, v.components()).is_zero())
}

/// The translations s near b − a, of those tried, with a + s on the flat through b of the
/// normals given.
fn moving<'a, const N: usize>(
    a: &'a Vector<Rational, N>,
    b: &'a Vector<Rational, N>,
    normals: &'a [[i64; N]],
    group: &Group<N>,
    shifts: &'a [Vector<Rational, N>],
) -> impl Iterator<Item = Vector<Rational, N>> + 'a {
    let base = whole(a, b, &group.lattice);
    shifts
        .iter()
        .map(move |s| s.checked_add(&base).unwrap())
        .filter(move |s| along(normals, &b.checked_sub(&a.checked_add(s).unwrap()).unwrap()))
}

/// Whether an operation, moved by a translation of the group, has the element as its element:
/// its location is a translate of the element, and its screw or glide vector and inversion
/// point are those of the element set moved alike. Independent of the least translate and of the
/// representative of the vector.
fn belongs<const N: usize>(
    op: &Operation<N>,
    e: &SymmetryElement<N>,
    group: &Group<N>,
    shifts: &[Vector<Rational, N>],
) -> bool {
    use SymmetryElementKind as E;
    let kind = match op.kind {
        Kind::Rotation => matches!(e.kind, E::Rotation | E::Screw) && e.n.is_multiple_of(op.n),
        Kind::Reflection => matches!(e.kind, E::Mirror | E::Glide),
        Kind::Inversion => e.kind == E::Centre,
        Kind::Rotoinversion => e.kind == E::Rotoinversion && e.n == op.n,
    };
    let Some(normals) = kind.then(|| parallel(&op.location, &e.location)).flatten() else {
        return false;
    };
    let own = e.intrinsic_translation.unwrap_or(Vector::zero());
    let vector = match op.kind {
        Kind::Reflection => group.translation(&op.vector.checked_sub(&own).unwrap()),
        // The operation is the power k of the rotation n⁺ about the direction of the element,
        // whose screw vector is k times that of n⁺.
        Kind::Rotation => directions(&e.location).first().is_none_or(|d| {
            let sign = dot(&op.about, &d.map(|x| r(x, 1))).signum();
            let k = sign * op.sense * i64::from(e.n / op.n);
            group.translation(&op.vector.checked_sub(&scaled(&own, k)).unwrap())
        }),
        Kind::Inversion | Kind::Rotoinversion => true,
    };
    vector
        && moving(
            &op.location.constant,
            &e.location.constant,
            &normals,
            group,
            shifts,
        )
        .any(|s| match op.kind {
            Kind::Rotoinversion => {
                let d = op
                    .point
                    .unwrap()
                    .checked_add(&s)
                    .unwrap()
                    .checked_sub(&e.inversion_point.unwrap())
                    .unwrap();
                group.translation(&d) && along(&normals, &d)
            }
            _ => true,
        })
}

#[test]
fn each_printed_symmetry_operation_belongs_to_a_symmetry_element() {
    // ITA 2006 pp. 298, 468, 600 and 715; ITC Vol. E (2010) pp. 32–38.
    for (group, entries) in space_groups_with_translations() {
        let elements = group.elements();
        let shifts = group.shifts(2);
        for (tau, body) in &entries {
            let Some(op) = printed::<3>(body) else {
                continue;
            };
            assert!(
                elements.iter().any(|e| belongs(&op, e, &group, &shifts)),
                "{} {tau:?}: {body}",
                group.name
            );
        }
    }
    let frieze = include_str!("../../../../../references/itc/vol-e-2010-frieze-groups.md");
    let lines: Vec<&str> = frieze
        .lines()
        .filter_map(|l| l.strip_prefix("Symmetry operations: "))
        .collect();
    for (group, line) in frieze_groups().iter().zip(&lines) {
        let elements = group.elements();
        let shifts = group.shifts(2);
        for entry in line.trim().split("; ") {
            let body = entry.split_once(") ").unwrap().1;
            let Some(op) = printed::<2>(body) else {
                continue;
            };
            assert!(
                elements.iter().any(|e| belongs(&op, e, group, &shifts)),
                "{}: {body}",
                group.name
            );
        }
    }
}

/// Whether two elements are the same modulo the translations of the group.
fn same<const N: usize>(
    a: &SymmetryElement<N>,
    b: &SymmetryElement<N>,
    group: &Group<N>,
    shifts: &[Vector<Rational, N>],
) -> bool {
    use SymmetryElementKind as E;
    let class = |k| match k {
        E::Rotation | E::Screw => 0,
        E::Mirror | E::Glide => 1,
        E::Centre => 2,
        E::Rotoinversion => 3,
    };
    if class(a.kind) != class(b.kind) || a.n != b.n {
        return false;
    }
    let Some(normals) = parallel(&a.location, &b.location) else {
        return false;
    };
    moving(
        &a.location.constant,
        &b.location.constant,
        &normals,
        group,
        shifts,
    )
    .any(|s| {
        a.inversion_point.is_none_or(|p| {
            let d = p
                .checked_add(&s)
                .unwrap()
                .checked_sub(&b.inversion_point.unwrap())
                .unwrap();
            group.translation(&d)
        })
    })
}

/// Every operation (W, w + t) of the group, |tᵢ| ≤ reach, belongs to an element; every element is the
/// element of one of them; no two elements are the same modulo the translations.
fn complete<const N: usize>(group: &Group<N>, reach: i64) {
    let elements = group.elements();
    let shifts = group.shifts(2);
    let mut used = vec![false; elements.len()];
    for op in &group.ops {
        for t in group.lattice_shifts(reach) {
            let moved = AffineOp::new(
                *op.linear_part(),
                op.translation_part().checked_add(&t).unwrap(),
                NonMagnetic,
            )
            .unwrap();
            let Some(op) = described(&moved.describe().unwrap()) else {
                continue;
            };
            let found: Vec<usize> = (0..elements.len())
                .filter(|&i| belongs(&op, &elements[i], group, &shifts))
                .collect();
            assert!(!found.is_empty(), "{}: {op:?}", group.name);
            for i in found {
                used[i] = true;
            }
        }
    }
    for (e, used) in elements.iter().zip(&used) {
        assert!(used, "{}: {e:?} is no element of an operation", group.name);
    }
    for (i, a) in elements.iter().enumerate() {
        for b in &elements[i + 1..] {
            assert!(
                !same(a, b, group, &shifts),
                "{}: {a:?} and {b:?}",
                group.name
            );
        }
    }
}

impl<const N: usize> Group<N> {
    /// The lattice translations with |tᵢ| ≤ reach.
    fn lattice_shifts(&self, reach: i64) -> Vec<Vector<Rational, N>> {
        translations_near(&self.lattice, &[], reach)
    }
}

#[test]
fn the_symmetry_elements_are_those_of_the_operations_each_once_in_every_dimension() {
    for group in line_groups() {
        complete(&group, 2);
    }
    for group in frieze_groups().iter().chain(&plane_groups()) {
        complete(group, 2);
    }
    for (group, _) in space_groups_with_translations() {
        complete(&group, 2);
    }
}

#[test]
fn the_symmetry_elements_of_the_catalogue_are_those_of_its_operations() {
    for (&g, group) in PlaneGroup::ALL.iter().zip(plane_groups()) {
        assert_eq!(g.default_setting().symmetry_elements(), group.elements());
    }
    for (&g, group) in FriezeGroup::ALL.iter().zip(frieze_groups()) {
        assert_eq!(g.default_setting().symmetry_elements(), group.elements());
    }
    for (&g, group) in LineGroup::ALL.iter().zip(line_groups()) {
        assert_eq!(g.default_setting().symmetry_elements(), group.elements());
    }
}

fn written<const N: usize>(elements: &[SymmetryElement<N>]) -> Vec<String> {
    elements
        .iter()
        .map(|e| {
            let mut s = format!("{:?} {} {}", e.kind, e.n, e.location);
            if let Some(v) = e.intrinsic_translation {
                write!(s, " {:?}", v.components().map(|x| x.to_string())).unwrap();
            }
            if let Some(p) = e.inversion_point {
                write!(s, " ; {:?}", p.components().map(|x| x.to_string())).unwrap();
            }
            s
        })
        .collect()
}

#[test]
fn the_symmetry_elements_of_pnma_once_modulo_the_lattice() {
    // ITA 2006 p. 298: 1̄ at 0,0,0, the screw axes 2(0,0,1/2) 1/4,0,z, 2(0,1/2,0) 0,y,0 and
    // 2(1/2,0,0) x,1/4,1/4, the glide plane a x,y,1/4, the mirror x,1/4,z and the glide plane
    // n(0,1/2,1/2) 1/4,y,z; with their translates modulo ℤ³: the eight centres of the halves of
    // the cell, four axes in each direction, two planes in each.
    let pnma = &space_groups_with_translations()[0].0;
    let z = "[\"0\", \"0\", \"1/2\"]";
    let y = "[\"0\", \"1/2\", \"0\"]";
    let x = "[\"1/2\", \"0\", \"0\"]";
    let n = "[\"0\", \"1/2\", \"1/2\"]";
    let mut expected: Vec<String> = [
        "0,0,0",
        "1/2,0,0",
        "0,1/2,0",
        "1/2,1/2,0",
        "0,0,1/2",
        "1/2,0,1/2",
        "0,1/2,1/2",
        "1/2,1/2,1/2",
    ]
    .iter()
    .map(|p| format!("Centre 1 {p}"))
    .collect();
    for at in ["1/4,0,z", "3/4,0,z", "1/4,1/2,z", "3/4,1/2,z"] {
        expected.push(format!("Screw 2 {at} {z}"));
    }
    for at in ["0,y,0", "1/2,y,0", "0,y,1/2", "1/2,y,1/2"] {
        expected.push(format!("Screw 2 {at} {y}"));
    }
    for at in ["x,1/4,1/4", "x,3/4,1/4", "x,1/4,3/4", "x,3/4,3/4"] {
        expected.push(format!("Screw 2 {at} {x}"));
    }
    for at in ["1/4,y,z", "3/4,y,z"] {
        expected.push(format!("Glide 2 {at} {n}"));
    }
    for at in ["x,1/4,z", "x,3/4,z"] {
        expected.push(format!("Mirror 2 {at}"));
    }
    for at in ["x,y,1/4", "x,y,3/4"] {
        expected.push(format!("Glide 2 {at} {x}"));
    }
    assert_eq!(written(&pnma.elements()), expected);
}

#[test]
fn a_screw_vector_is_that_of_n_plus_about_the_direction_of_the_axis() {
    // P4₂/mnm (ITA 2006 p. 468): 4⁺(0,0,1/2) at 0,1/2,z and 4⁻(0,0,1/2) at 1/2,0,z, both 4₂: the
    // power 4⁺ of the one is the power 4⁻ of the other moved by the cell.
    let group = &space_groups_with_translations()[1].0;
    let fourfold: Vec<String> = written(&group.elements())
        .into_iter()
        .filter(|e| e.starts_with("Screw 4"))
        .collect();
    assert_eq!(
        fourfold,
        [
            "Screw 4 1/2,0,z [\"0\", \"0\", \"1/2\"]",
            "Screw 4 0,1/2,z [\"0\", \"0\", \"1/2\"]"
        ]
    );
    // P6₃/mmc (ITA 2006 p. 600): 6⁺(0,0,1/2) at 0,0,z, the axis 6₃; the threefold axes at
    // 1/3,2/3,z and 2/3,1/3,z with the rotoinversion 6̄ there, its point on the mirror z = 1/4.
    let group = &space_groups_with_translations()[2].0;
    let axes: Vec<String> = written(&group.elements())
        .into_iter()
        .filter(|e| e.contains(",z") && !e.starts_with("Mirror") && !e.starts_with("Glide"))
        .collect();
    assert!(
        axes.contains(&"Screw 6 0,0,z [\"0\", \"0\", \"1/2\"]".to_string()),
        "{axes:?}"
    );
    assert!(
        axes.contains(&"Rotoinversion 6 1/3,2/3,z ; [\"1/3\", \"2/3\", \"1/4\"]".to_string()),
        "{axes:?}"
    );
}

#[test]
fn a_glide_vector_is_reduced_by_the_centring_along_the_plane() {
    // Ia3̄d (ITA 2006 p. 715): d(1/4,1/4,1/4) x,x,z, and d(3/4,3/4,3/4) x,x,z of the
    // (1/2,1/2,1/2)+ set, which differs from it by the centring. The translations along the
    // planes x − y = c have the basis (1/2,1/2,1/2), (0,0,1); moved by (1, 0, 0) the plane is
    // x+1/2,x,z with the glide vector (1/4,1/4,1/4) + (1/2,1/2,0), whose coefficients in that
    // basis, 3/2 and −1/2, become 1/2 and 1/2: the vector (1/4,1/4,3/4).
    let (group, _) = &space_groups_with_translations()[3];
    let along: Vec<SymmetryElement<3>> = group
        .elements()
        .into_iter()
        .filter(|e| directions(&e.location) == [[1, 1, 0], [0, 0, 1]])
        .collect();
    assert_eq!(
        written(&along),
        [
            "Glide 2 x,x,z [\"1/4\", \"1/4\", \"1/4\"]",
            "Glide 2 x+1/2,x,z [\"1/4\", \"1/4\", \"3/4\"]",
        ]
    );
    assert!(
        group.translation(
            &printed_vector("3/4,3/4,3/4")
                .checked_sub(&printed_vector("1/4,1/4,1/4"))
                .unwrap()
        )
    );
}

#[test]
fn the_symmetry_elements_of_a_frieze_group_are_taken_modulo_za() {
    // p2mg (ITC Vol. E (2010) p. 38): 2 0,0, m 1/4,y, g x,0; modulo ℤa the twofold points 0,0
    // and 1/2,0, the mirror lines 1/4,y and 3/4,y and the one glide line x,0.
    let p2mg = FriezeGroup::P2mg.default_setting().symmetry_elements();
    assert_eq!(
        written(p2mg),
        [
            "Rotation 2 0,0",
            "Rotation 2 1/2,0",
            "Mirror 2 1/4,y",
            "Mirror 2 3/4,y",
            "Glide 2 x,0 [\"1/2\", \"0\"]",
        ]
    );
}

#[test]
fn the_symmetry_elements_of_a_line_group_are_its_mirror_points() {
    // pm, which is p1̄, on a line: the points 0 and 1/2.
    let pm = LineGroup::Pm.default_setting().symmetry_elements();
    assert_eq!(written(pm), ["Mirror 2 0", "Mirror 2 1/2"]);
    assert_eq!(LineGroup::P1.default_setting().symmetry_elements(), []);
}

#[test]
fn each_rotation_point_has_the_highest_order_of_a_rotation_about_it() {
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        for p in setting
            .symmetry_elements()
            .iter()
            .filter(|e| e.dimension() == 0)
        {
            let at = exact::components(p.location.constant.components());
            let orders: Vec<u8> = setting
                .operations()
                .iter()
                .filter(|op| {
                    *op.linear_part() != Matrix::identity()
                        && op.linear_part().det() == Ok(1)
                        && fixing(op, &at, &TranslationLattice::full())
                            .unwrap()
                            .is_some()
                })
                .map(|op| op.describe().unwrap().linear.n)
                .collect();
            assert_eq!(orders.iter().max(), Some(&p.n), "{group:?} {p:?}");
            // The order of the site group's rotations: n − 1 rotations besides the identity.
            assert_eq!(orders.len(), usize::from(p.n) - 1, "{group:?} {p:?}");
        }
    }
}

#[test]
fn the_rotation_points_and_mirror_lines_are_the_fixed_sets_the_wyckoff_positions_are_built_on() {
    // The fixed sets modulo ℤ², computed apart, against the rotation points and mirror lines with
    // their centred translates.
    for &group in PlaneGroup::ALL {
        let setting = group.default_setting();
        let full = TranslationLattice::full();
        let own = fixed_sets(setting.operations(), &full).unwrap();
        let mut taus = vec![Vector::zero()];
        taus.extend_from_slice(group.centring_translations());
        let mut expected: Vec<FixedSet<2>> = Vec::new();
        for tau in &taus {
            for e in setting.symmetry_elements() {
                if matches!(
                    e.kind,
                    SymmetryElementKind::Rotation | SymmetryElementKind::Mirror
                ) {
                    let on = e.location.constant.checked_add(tau).unwrap();
                    let moved = flat(
                        &on.components().map(BigFraction::of),
                        &directions(&e.location),
                        "a test",
                    )
                    .unwrap();
                    expected.push(FixedSet::new(&moved, &full).unwrap());
                }
            }
        }
        for e in &own {
            assert!(expected.contains(e), "{group:?}: {e:?} is missing");
        }
        for e in &expected {
            assert!(own.contains(e), "{group:?}: {e:?} is no element");
        }
    }
}

#[test]
fn each_mirror_or_glide_carries_the_glide_of_an_operation_of_the_group() {
    // Independent of the descriptions: some operation (W, w) with a translation t of the group
    // maps the points x of the element to x + g, the same t for all, and none maps them to x (a
    // mirror) unless the element is one.
    fn check<const N: usize>(group: &Group<N>) {
        for e in group.elements().iter().filter(|e| {
            matches!(
                e.kind,
                SymmetryElementKind::Mirror | SymmetryElementKind::Glide
            )
        }) {
            let x0 = e.location.constant;
            let mut points = vec![x0];
            for d in directions(&e.location) {
                points.push(x0.checked_add(&Vector::new(d.map(|x| r(x, 1)))).unwrap());
            }
            let g = e.intrinsic_translation.unwrap_or(Vector::zero());
            let moves = |shift: &Vector<Rational, N>| {
                group.ops.iter().any(|op| {
                    let t: Vec<Vector<Rational, N>> = points
                        .iter()
                        .map(|x| {
                            op.point(x)
                                .unwrap()
                                .checked_sub(&x.checked_add(shift).unwrap())
                                .unwrap()
                        })
                        .collect();
                    op.linear_part().det() == Ok(-1)
                        && t.iter().all(|v| *v == t[0])
                        && group.translation(&t[0])
                })
            };
            assert!(moves(&g), "{} {e:?}", group.name);
            if e.kind == SymmetryElementKind::Glide {
                assert!(!moves(&Vector::zero()), "{} {e:?}: a mirror", group.name);
            }
        }
    }
    for group in frieze_groups().iter().chain(&plane_groups()) {
        check(group);
    }
    for group in &line_groups() {
        check(group);
    }
    for (group, _) in &space_groups_with_translations() {
        check(group);
    }
}

/// Whether a flat meets the box: a point inside it, a line or hyperplane crossing or touching it.
fn meets<const N: usize>(
    location: &Coordinates<N>,
    lower: &Vector<Rational, N>,
    upper: &Vector<Rational, N>,
) -> bool {
    let p = location.constant;
    let d = directions(location);
    match d.len() {
        0 => (0..N).all(|j| lower[j] <= p[j] && p[j] <= upper[j]),
        k if k + 1 == N => {
            let n = nullspace(&d)[0];
            let at = dot(&n, p.components());
            let (mut min, mut max) = (None::<Rational>, None::<Rational>);
            for corner in 0..1usize << N {
                let c: [Rational; N] = std::array::from_fn(|j| {
                    if corner >> j & 1 == 1 {
                        upper[j]
                    } else {
                        lower[j]
                    }
                });
                let v = dot(&n, &c);
                min = Some(min.map_or(v, |m| m.min(v)));
                max = Some(max.map_or(v, |m| m.max(v)));
            }
            min.unwrap() <= at && at <= max.unwrap()
        }
        1 => {
            let d = d[0];
            let (mut from, mut to) = (None::<Rational>, None::<Rational>);
            for j in 0..N {
                if d[j] == 0 {
                    if p[j] < lower[j] || p[j] > upper[j] {
                        return false;
                    }
                } else {
                    let dj = r(d[j], 1);
                    let a = lower[j].checked_sub(p[j]).unwrap().checked_div(dj).unwrap();
                    let b = upper[j].checked_sub(p[j]).unwrap().checked_div(dj).unwrap();
                    let (a, b) = (a.min(b), a.max(b));
                    from = Some(from.map_or(a, |f| f.max(a)));
                    to = Some(to.map_or(b, |t| t.min(b)));
                }
            }
            from.zip(to).is_none_or(|(f, t)| f <= t)
        }
        _ => unreachable!("a flat of N ≤ 3 is a point, a line or a hyperplane"),
    }
}

/// The translates of the elements by the translations of the group with |zᵢ| ≤ reach that meet
/// the box, by brute force, written as the elements are.
fn translates_in<const N: usize>(
    group: &Group<N>,
    lower: &Vector<Rational, N>,
    upper: &Vector<Rational, N>,
    reach: i64,
) -> Vec<SymmetryElement<N>> {
    let shifts = group.shifts(reach);
    let mut out: Vec<SymmetryElement<N>> = Vec::new();
    for e in group.elements() {
        for s in &shifts {
            let p = e.location.constant.checked_add(s).unwrap();
            let inversion_point = e.inversion_point.map(|q| q.checked_add(s).unwrap());
            let inside = match inversion_point {
                Some(q) => meets(
                    &Coordinates {
                        linear: Matrix::zero(),
                        constant: q,
                    },
                    lower,
                    upper,
                ),
                None => meets(
                    &Coordinates {
                        linear: e.location.linear,
                        constant: p,
                    },
                    lower,
                    upper,
                ),
            };
            if !inside {
                continue;
            }
            let location = flat(
                &p.components().map(BigFraction::of),
                &directions(&e.location),
                "a test",
            )
            .unwrap();
            let moved = SymmetryElement {
                location,
                inversion_point,
                ..e
            };
            if !out.contains(&moved) {
                out.push(moved);
            }
        }
    }
    out.sort_by(order);
    out
}

fn boxes_agree<const N: usize>(
    group: &Group<N>,
    boxes: &[([Rational; N], [Rational; N])],
    reach: i64,
) {
    for (lower, upper) in boxes {
        let (lower, upper) = (Vector::new(*lower), Vector::new(*upper));
        let found = elements_in(
            &group.elements(),
            &group.lattice,
            &group.centring,
            lower,
            upper,
        )
        .unwrap();
        for e in &found {
            let rewritten = flat(
                &e.location.constant.components().map(BigFraction::of),
                &directions(&e.location),
                "a test",
            )
            .unwrap();
            assert_eq!(
                e.location, rewritten,
                "{}: written as a location",
                group.name
            );
        }
        assert_eq!(
            written(&found),
            written(&translates_in(group, &lower, &upper, reach)),
            "{} in {lower:?} … {upper:?}",
            group.name
        );
    }
}

#[test]
fn the_elements_in_a_box_are_the_translates_that_meet_it_in_every_dimension() {
    let (q, h, t) = (r(1, 4), r(1, 2), r(3, 4));
    let (zero, one) = (Rational::ZERO, r(1, 1));
    for group in line_groups() {
        boxes_agree(
            &group,
            &[([zero], [one]), ([r(-1, 3)], [r(5, 4)]), ([h], [h])],
            3,
        );
    }
    let plane = [
        ([zero, zero], [one, one]),
        ([r(-1, 3), q], [r(5, 4), r(3, 2)]),
        ([h, zero], [h, zero]),
        ([zero, q], [one, q]),
    ];
    for group in frieze_groups().iter().chain(&plane_groups()) {
        boxes_agree(group, &plane, 4);
    }
    let space = [
        ([zero; 3], [one; 3]),
        ([r(-1, 3), q, r(-1, 2)], [r(5, 4), r(3, 2), h]),
        ([q, q, q], [q, q, q]),
        ([zero, q, zero], [one, q, t]),
    ];
    for (group, _) in space_groups_with_translations() {
        boxes_agree(&group, &space, 4);
    }
}

#[test]
fn a_box_far_from_the_origin_gives_distinct_exact_points() {
    // p2 in the cell at 10¹⁷: its nine twofold points, distinct.
    let p2 = PlaneGroup::P2.default_setting();
    let far = r(100_000_000_000_000_000, 1);
    let elements = p2
        .symmetry_elements_in(
            point(far, far),
            point(
                far.checked_add(r(1, 1)).unwrap(),
                far.checked_add(r(1, 1)).unwrap(),
            ),
        )
        .unwrap();
    assert_eq!(elements.len(), 9);
    for (i, a) in elements.iter().enumerate() {
        for b in &elements[i + 1..] {
            assert_ne!(a.location, b.location);
        }
    }
    // Near the end of the integers a box of one point gives its elements, which fit, although
    // values on the way to the count do not fit an i64.
    let two62 = r(1 << 62, 1);
    let p6 = PlaneGroup::P6
        .default_setting()
        .symmetry_elements_in(point(two62, two62), point(two62, two62))
        .unwrap();
    assert_eq!(p6.len(), 1);
    assert_eq!(p6[0].n, 6);
    let near = r(i64::MAX - 1, 1);
    for group in [
        PlaneGroup::P2,
        PlaneGroup::P2mm,
        PlaneGroup::Cm,
        PlaneGroup::P3,
    ] {
        let found = group
            .default_setting()
            .symmetry_elements_in(point(near, near), point(near, near))
            .unwrap();
        for p in found.iter().filter(|e| e.dimension() == 0) {
            assert_eq!(p.location.constant, point(near, near), "{group:?}");
        }
    }
    let p2mm = PlaneGroup::P2mm
        .default_setting()
        .symmetry_elements_in(point(near, near), point(near, near))
        .unwrap();
    let points = p2mm.iter().filter(|e| e.dimension() == 0).count();
    assert_eq!((points, p2mm.len() - points), (1, 2));
    // An element that does not fit is an overflow: the twofold point 1/2 beyond the last integer.
    let last = r(i64::MAX, 1);
    assert!(matches!(
        PlaneGroup::P2
            .default_setting()
            .symmetry_elements_in(point(near, near), point(last, last)),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn an_element_that_fits_is_given_where_its_offset_or_translation_does_not() {
    // p6mm at (3·2⁶¹, 0): the line along [12] has the offset −2x + y = −3·2⁶², beyond the
    // integers, and the point 3·2⁶¹ on y = 0, which fits.
    let x = r(3 << 61, 1);
    let at = point(x, Rational::ZERO);
    let p6mm = PlaneGroup::P6mm
        .default_setting()
        .symmetry_elements_in(at, at)
        .unwrap();
    assert_eq!(p6mm.len(), 7);
    assert_eq!((p6mm[0].dimension(), p6mm[0].n), (0, 6));
    let small = PlaneGroup::P6mm
        .default_setting()
        .symmetry_elements_in(
            point(r(6, 1), Rational::ZERO),
            point(r(6, 1), Rational::ZERO),
        )
        .unwrap();
    assert_eq!(small.iter().filter(|e| e.dimension() == 1).count(), 6);
    // c2mm at (−(2⁶³ − 1), 1/2): the twofold point (1, 1/2) translated by −2⁶³, which fits.
    let min = r(-i64::MAX, 1);
    let at = point(min, r(1, 2));
    let c2mm = PlaneGroup::C2mm
        .default_setting()
        .symmetry_elements_in(at, at)
        .unwrap();
    let points: Vec<&SymmetryElement<2>> = c2mm.iter().filter(|e| e.dimension() == 0).collect();
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].location.constant, at);
}

#[test]
fn an_empty_range_of_one_coordinate_is_not_walked() {
    // p2 on a segment y = 1/3 of length 2·10¹⁸ meets no twofold point; the range of x is long,
    // the range of y empty, and the call returns at once.
    let p2 = PlaneGroup::P2.default_setting();
    let far = r(1_000_000_000_000_000_000, 1);
    let found = p2
        .symmetry_elements_in(point(-far, r(1, 3)), point(far, r(1, 3)))
        .unwrap();
    assert_eq!(found, []);
}

#[test]
fn a_box_that_meets_more_elements_than_the_bound_is_refused_and_one_at_it_is_not() {
    // pm: mirror lines x = k/2. The box [0, X] × [0, 1] meets 2X + 1 of them.
    let pm = PlaneGroup::Pm.default_setting();
    let lines = |x: Rational| pm.symmetry_elements_in(Vector::zero(), point(x, r(1, 1)));
    let at = lines(r(999_999, 2)).unwrap();
    assert_eq!(at.len(), SYMMETRY_ELEMENTS);
    assert_eq!(
        lines(r(500_000, 1)),
        Err(Error::ElementsExceeded {
            count: 1_000_001,
            bound: SYMMETRY_ELEMENTS
        })
    );
    // p6mm in a box of 10¹⁸ cells: a count beyond u64, refused before anything is listed.
    let huge = r(1_000_000_000_000_000_000, 1);
    assert!(matches!(
        PlaneGroup::P6mm
            .default_setting()
            .symmetry_elements_in(point(-huge, -huge), point(huge, huge)),
        Err(Error::ElementsExceeded { count, .. }) if count > u128::from(u64::MAX)
    ));
    // The whole range of the integers: counted without an overflow on the way, in every
    // dimension.
    let max = r(i64::MAX, 1);
    for group in [
        PlaneGroup::P2,
        PlaneGroup::Pm,
        PlaneGroup::C2mm,
        PlaneGroup::P6mm,
    ] {
        assert!(
            matches!(
                group
                    .default_setting()
                    .symmetry_elements_in(point(-max, -max), point(max, max)),
                Err(Error::ElementsExceeded { .. })
            ),
            "{group:?}"
        );
    }
    assert!(matches!(
        LineGroup::Pm
            .default_setting()
            .symmetry_elements_in(Vector::new([-max]), Vector::new([max])),
        Err(Error::ElementsExceeded { .. })
    ));
    for (group, _) in space_groups_with_translations() {
        assert!(
            matches!(
                elements_in(
                    &group.elements(),
                    &group.lattice,
                    &group.centring,
                    Vector::new([-max; 3]),
                    Vector::new([max; 3])
                ),
                Err(Error::ElementsExceeded { .. })
            ),
            "{}",
            group.name
        );
    }
}

#[test]
fn rotation_points_and_lines_are_counted_together_against_the_bound() {
    // p2 on the segment from 0,0 to 0,250000: 500 001 twofold points, listed: the bound counts
    // the elements found, not the area of the box.
    let p2 = PlaneGroup::P2.default_setting();
    let found = p2
        .symmetry_elements_in(Vector::zero(), point(r(0, 1), r(250_000, 1)))
        .unwrap();
    assert_eq!(found.len(), 500_001);
    assert!(found.iter().all(|e| e.dimension() == 0));
    // p6mm on the segment from 0,0 to 83331,0: rotation points and lines together exceed 10⁶,
    // each kind alone does not; refused.
    assert_eq!(
        PlaneGroup::P6mm
            .default_setting()
            .symmetry_elements_in(Vector::zero(), point(r(83_331, 1), r(0, 1))),
        Err(Error::ElementsExceeded {
            count: 1_166_641,
            bound: SYMMETRY_ELEMENTS
        })
    );
}

#[test]
fn a_box_is_two_ordered_corners_and_may_be_a_line_or_a_point() {
    let p4mm = PlaneGroup::P4mm.default_setting();
    assert!(matches!(
        p4mm.symmetry_elements_in(point(r(1, 1), r(0, 1)), point(r(0, 1), r(1, 1))),
        Err(Error::InvalidInput { .. })
    ));
    // The point 1/2,0: one twofold point, and the four mirror lines through it, by direction
    // ([01], [1-1], [10], [11]), each written from its point on y = 0 or x = 0.
    let at = point(r(1, 2), r(0, 1));
    let elements = p4mm.symmetry_elements_in(at, at).unwrap();
    assert_eq!((elements[0].dimension(), elements[0].n), (0, 2));
    let lines: Vec<String> = elements[1..]
        .iter()
        .map(|l| l.location.to_string())
        .collect();
    assert_eq!(lines, ["1/2,y", "x+1/2,-x", "x,0", "x+1/2,x"]);
}

#[test]
fn a_box_translated_by_a_lattice_vector_translates_its_elements() {
    fn check<const N: usize>(
        group: &Group<N>,
        lower: Vector<Rational, N>,
        upper: Vector<Rational, N>,
        shift: Vector<Rational, N>,
    ) {
        let elements = group.elements();
        let here = elements_in(&elements, &group.lattice, &group.centring, lower, upper).unwrap();
        let there = elements_in(
            &elements,
            &group.lattice,
            &group.centring,
            lower.checked_add(&shift).unwrap(),
            upper.checked_add(&shift).unwrap(),
        )
        .unwrap();
        let mut moved: Vec<SymmetryElement<N>> = here
            .iter()
            .map(|e| SymmetryElement {
                location: flat(
                    &e.location
                        .constant
                        .checked_add(&shift)
                        .unwrap()
                        .components()
                        .map(BigFraction::of),
                    &directions(&e.location),
                    "a test",
                )
                .unwrap(),
                inversion_point: e.inversion_point.map(|p| p.checked_add(&shift).unwrap()),
                ..*e
            })
            .collect();
        moved.sort_by(order);
        assert_eq!(moved, there, "{}", group.name);
    }
    for group in &plane_groups() {
        check(
            group,
            point(r(-1, 3), r(1, 4)),
            point(r(5, 4), r(3, 2)),
            point(r(2, 1), r(-3, 1)),
        );
    }
    for group in &frieze_groups() {
        check(
            group,
            point(r(-1, 3), r(1, 4)),
            point(r(5, 4), r(3, 2)),
            point(r(-5, 1), r(0, 1)),
        );
    }
    for (group, _) in &space_groups_with_translations() {
        let lower = Vector::new([r(-1, 3), r(1, 4), r(-1, 2)]);
        let upper = Vector::new([r(5, 4), r(3, 2), r(1, 2)]);
        check(
            group,
            lower,
            upper,
            Vector::new([r(2, 1), r(-3, 1), r(1, 1)]),
        );
    }
}

//! The descriptions of the operations of a point group, as ITA names them (ITA 2016 Table 2.1.2.1,
//! p. 145, and § 1.4.2, pp. 50–52), and the symmetry elements along its symmetry directions; exact,
//! in the basis of a setting.

use super::elements::{Element, direction, elements, symmetry_directions};
use crate::catalogue::{Cache, CrystalClass, LatticeAxes, MagneticPointGroup, Setting};
use crate::lattice::Uvw;
use crate::op::{PointOp, TimeReversal};

/// The kind of a point operation (ITA 2016 Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum OperationKind {
    /// The identity 1.
    Identity,
    /// The inversion 1̄.
    Inversion,
    /// A rotation n, n = 2, 3, 4, 6.
    Rotation,
    /// A rotoinversion n̄, the inversion after a rotation n, n = 3, 4, 6.
    Rotoinversion,
    /// A reflection m, the rotoinversion 2̄.
    Reflection,
}

/// The sense of a rotation or rotoinversion of order 3, 4 or 6 (ITA 2016 § 1.4.2.1, p. 50): `+`
/// for a rotation by +360°/n, counter-clockwise seen from the tip of the axis towards the origin;
/// for a rotoinversion that of its rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum Sense {
    /// `+`, counter-clockwise.
    Plus,
    /// `−`, clockwise.
    Minus,
}

/// A point operation described as ITA names it: kind, order, axis and sense, the data of its Seitz
/// symbol (ITA 2016 § 1.4.2.2, pp. 51–52), whose text form `Display` writes (`3+_111`, `m_1-10`,
/// `2'_001`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct OperationDescription {
    /// The kind.
    pub kind: OperationKind,
    /// The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection (m = 2̄).
    pub n: u8,
    /// The axis of a rotation or rotoinversion, the normal of a reflection: the lattice symmetry
    /// direction of ITA 2016 Table 2.1.3.1 (p. 151) along it, reversed where none of its components
    /// is positive, which gives the subscript of every printed Seitz symbol (Tables 1.4.2.1–1.4.2.3,
    /// p. 52); none for the identity and the inversion.
    pub axis: Option<Uvw>,
    /// The sense, for n = 3, 4, 6; it refers to the sign of [`axis`](Self::axis).
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal; `false` in a crystal class.
    pub reverses_time: bool,
}

/// The description of an operation of a setting whose symmetry directions are `directions`.
fn describe(element: &Element, directions: &[&[Uvw]]) -> OperationDescription {
    let (kind, n) = match (element.proper, element.order) {
        (true, 1) => (OperationKind::Identity, 1),
        (false, 1) => (OperationKind::Inversion, 1),
        (true, n) => (OperationKind::Rotation, n),
        (false, 2) => (OperationKind::Reflection, 2),
        (false, n) => (OperationKind::Rotoinversion, n),
    };
    let axis = element.axis.map(|a| {
        let printed = directions
            .iter()
            .flat_map(|set| set.iter())
            .find(|d| direction(d.0) == a)
            .expect("every axis of a point group lies along one of its symmetry directions");
        if printed.0.iter().any(|&x| x > 0) {
            *printed
        } else {
            Uvw(printed.0.map(|x| -x))
        }
    });
    let sense = (n >= 3).then(|| {
        let a = axis.expect("a rotation of order 3 or more has an axis").0;
        // det[a, v, Rv] for a basis vector v off the axis: positive for a counter-clockwise turn,
        // in the right-handed basis of the setting.
        let v = [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
            .into_iter()
            .find(|v| cross(a, *v) != [0, 0, 0])
            .expect("a basis vector lies off the axis");
        let r = element.rotation.rows();
        let rv: [i64; 3] = std::array::from_fn(|i| (0..3).map(|k| r[i][k] * v[k]).sum());
        if dot(a, cross(v, rv)) > 0 {
            Sense::Plus
        } else {
            Sense::Minus
        }
    });
    OperationDescription {
        kind,
        n,
        axis,
        sense,
        reverses_time: element.reversed,
    }
}

// The components are those of symmetry directions and of the basis vectors, and the entries of a
// rotation of a point group, all small: no product overflows.
fn cross(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [i64; 3], b: [i64; 3]) -> i64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}

/// The elements along one lattice symmetry direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct DirectionElements {
    /// The direction, as ITA 2016 Table 2.1.3.1 (p. 151) prints it.
    pub direction: Uvw,
    /// The highest order of a rotation about it, 1 if there is none.
    pub rotation: u8,
    /// The highest n of a rotoinversion n̄ about it (n = 3, 4, 6), 0 if there is none.
    pub rotoinversion: u8,
    /// Whether a mirror is normal to it.
    pub mirror: bool,
}

/// The elements along each direction of each position of the symmetry directions of a setting.
pub(crate) fn direction_elements<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    system: crate::catalogue::CrystalSystem,
    axes: Option<LatticeAxes>,
) -> Vec<Vec<DirectionElements>> {
    let elements = elements(operations);
    symmetry_directions(system, axes == Some(LatticeAxes::Rhombohedral))
        .iter()
        .map(|set| {
            set.iter()
                .map(|&d| {
                    let a = direction(d.0);
                    let along = |proper: bool| {
                        elements
                            .iter()
                            .filter(move |e| e.proper == proper && e.axis == Some(a))
                            .map(|e| e.order)
                    };
                    DirectionElements {
                        direction: d,
                        rotation: along(true).max().unwrap_or(1),
                        rotoinversion: along(false).filter(|&n| n >= 3).max().unwrap_or(0),
                        mirror: along(false).any(|n| n == 2),
                    }
                })
                .collect()
        })
        .collect()
}

fn descriptions<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    system: crate::catalogue::CrystalSystem,
    axes: Option<LatticeAxes>,
) -> Box<[OperationDescription]> {
    let directions = symmetry_directions(system, axes == Some(LatticeAxes::Rhombohedral));
    elements(operations)
        .iter()
        .map(|e| describe(e, directions))
        .collect()
}

static CLASSES: Cache<CrystalClass, Box<[Box<[OperationDescription]>]>> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Box<[Box<[OperationDescription]>]>> = Cache::new();

impl Setting<CrystalClass> {
    /// The description of each operation, in the order of [`operations`](Self::operations): kind,
    /// n, axis and sense, the data of its Seitz symbol.
    #[must_use]
    pub fn describe_operations(self) -> &'static [OperationDescription] {
        let all = CLASSES.get(self.key(), |class| {
            let system = class.crystal_system();
            class
                .settings()
                .iter()
                .map(|s| descriptions(s.operations(), system, s.axes()))
                .collect()
        });
        &all[self.index() - 1]
    }
}

impl Setting<MagneticPointGroup> {
    /// The description of each operation, in the order of [`operations`](Self::operations), as for
    /// the crystal classes, with its time reversal.
    #[must_use]
    pub fn describe_operations(self) -> &'static [OperationDescription] {
        let all = MAGNETIC.get(self.key(), |group| {
            let system = group.crystal_system();
            group
                .settings()
                .iter()
                .map(|s| descriptions(s.operations(), system, s.axes()))
                .collect()
        });
        &all[self.index() - 1]
    }
}

#[cfg(test)]
mod tests;

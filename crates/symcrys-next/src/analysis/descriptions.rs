//! The descriptions of the operations of a group, as ITA names them (ITA 2016 Table 2.1.2.1,
//! p. 145, and § 1.4.2, pp. 50–53), and the symmetry elements along the symmetry directions of a
//! point group; exact, in the basis of a setting. A point operation is described by the data of
//! its Seitz symbol; an operation with a translation besides by the location of its symmetry
//! element and its glide part, as ITA's block "Symmetry operations" gives them.

use super::classification::classify;
use super::elements::{Element, direction, elements};
use crate::catalogue::{Cache, CrystalClass, LatticeAxes, MagneticPointGroup, Setting};
use crate::lattice::Uvw;
use crate::math::Matrix;
use crate::op::{PointOp, TimeReversal};

mod plane;

pub(crate) use plane::describe_plane;
pub use plane::{AffineOperationDescription, AffineOperationKind};

/// The kind of a point operation (ITA 2016 Table 2.1.2.1, p. 145). In the plane an operation is
/// the identity, a rotation or a reflection in a line: the inversion of the plane is the
/// rotation 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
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
/// for a rotoinversion that of its rotation. In the plane `+` is the sense that turns a towards b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum Sense {
    /// `+`, counter-clockwise.
    Plus,
    /// `-`, clockwise.
    Minus,
}

/// A point operation described as ITA names it: kind, order, axis and sense, the data of its Seitz
/// symbol (ITA 2016 § 1.4.2.2, pp. 51–53), whose text form `Display` writes (`3+_111`, `m_1-10`,
/// `2'_001`; in the plane `4+`, `m_10`). `N` is the dimension: 3 for the point groups, 2 for the
/// plane point groups and the linear parts of the plane groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct OperationDescription<const N: usize> {
    /// The kind.
    pub kind: OperationKind,
    /// The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection (m = 2̄).
    pub n: u8,
    /// The axis of a rotation or rotoinversion, the normal of a reflection: the lattice symmetry
    /// direction along it (ITA 2016 Table 2.1.3.1, p. 151; for a monoclinic setting a, b or c,
    /// [`lattice_symmetry_directions`](super::lattice_symmetry_directions)), reversed where none of
    /// its components is positive, which gives the subscript of every printed Seitz symbol (Tables
    /// 1.4.2.1–1.4.2.3, p. 52); none for the identity and the inversion.
    ///
    /// In the plane only a reflection has one: the normal of its line, the shortest lattice vector
    /// along the image of W − I with its first non-zero component positive, which is the subscript
    /// of every printed Seitz symbol of the plane (`m_10`, `m_12`, `m_1-1`; Tables 1.4.2.4 and
    /// 1.4.2.5, p. 53). Without a metric it is not the perpendicular of the line: in hexagonal axes
    /// the line along `[10]` has the normal `[12]`. The axis of a rotation of the plane is normal
    /// to the plane, so its Seitz symbol has no subscript.
    pub axis: Option<Uvw<N>>,
    /// The sense, for n = 3, 4, 6; it refers to the sign of [`axis`](Self::axis).
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal; `false` in a crystal class.
    pub reverses_time: bool,
}

/// The description of an operation of a setting whose symmetry directions are `directions`: its
/// axis the printed direction along it, reversed where none of its components is positive, and
/// its sense about that axis.
fn describe<const N: usize>(
    element: &Element<N>,
    directions: &[&[Uvw<N>]],
) -> OperationDescription<N> {
    let class = &element.class;
    let axis = element.axis().map(|a| {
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
    OperationDescription {
        kind: class.kind,
        n: class.n,
        axis,
        sense: class.sense(axis.as_ref().map(|a| &a.0)),
        reverses_time: element.reversed,
    }
}

/// The description of the point operation W without symmetry directions: kind, n, the axis or
/// normal of [`classify`], its first non-zero component positive, and the sense about it. In the
/// plane the normal is the subscript of the printed Seitz symbol (ITA 2016 Tables 1.4.2.4 and
/// 1.4.2.5, p. 53). In space the printed axis is the symmetry direction along it with a positive
/// component, which may be the opposite vector (−z, −x, y is 3⁺ about [-111] in ITA 2016 Table
/// 1.4.2.1, p. 52, and here 3⁻ about [1-1-1]): a setting describes its operations along its
/// symmetry directions (`describe`).
///
/// # Errors
///
/// [`Error::InvalidInput`](crate::Error::InvalidInput) where W is no operation of a
/// crystallographic point group; [`Error::Overflow`](crate::Error::Overflow) only where a
/// component of the normal does not fit.
pub(crate) fn describe_point<const N: usize>(
    w: &Matrix<i64, N>,
) -> crate::error::Result<OperationDescription<N>> {
    let class = classify(w)?;
    Ok(OperationDescription {
        kind: class.kind,
        n: class.n,
        axis: class.axis.map(Uvw),
        sense: class.sense(class.axis.as_ref()),
        reverses_time: false,
    })
}

/// The elements along one lattice symmetry direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct DirectionElements {
    /// The direction, as [`lattice_symmetry_directions`](super::lattice_symmetry_directions) gives
    /// it.
    pub direction: Uvw<3>,
    /// The highest order of a rotation about it, 1 if there is none.
    pub rotation: u8,
    /// The highest n of a rotoinversion n̄ about it (n = 3, 4, 6), 0 if there is none.
    pub rotoinversion: u8,
    /// Whether a mirror is normal to it.
    pub mirror: bool,
}

/// One position of the full Hermann–Mauguin symbol of a setting: its symmetry directions with the
/// elements along each.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct SymmetryPosition {
    /// The 1-based position in the full symbol.
    pub position: usize,
    /// The entry of the full symbol at the position, with the primes of time reversal (`4'/m`); none
    /// where the full symbol leaves the position out (positions 2 and 3 of the class 4, position 3
    /// of 23, whose full symbol is `2 3`).
    pub symbol: Option<&'static str>,
    /// The directions of the position (ITA 2016 Table 2.1.3.1, p. 151; for rhombohedral axes
    /// `[111]` and `[1-10]`, `[01-1]`, `[-101]`), in printed order and with printed signs.
    pub directions: Vec<DirectionElements>,
}

/// The elements along each direction of each position of the symmetry directions of a setting.
pub(crate) fn direction_elements<T: TimeReversal>(
    operations: &[PointOp<3, T>],
    system: crate::catalogue::CrystalSystem,
    axes: Option<LatticeAxes>,
) -> Vec<Vec<DirectionElements>> {
    let elements = elements(operations);
    system
        .symmetry_directions(axes == Some(LatticeAxes::Rhombohedral))
        .iter()
        .map(|set| {
            set.iter()
                .map(|&d| {
                    let a = direction(d.0);
                    let along = |proper: bool| {
                        elements
                            .iter()
                            .filter(move |e| e.proper() == proper && e.axis() == Some(a))
                            .map(Element::order)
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
) -> Box<[OperationDescription<3>]> {
    let directions = system.symmetry_directions(axes == Some(LatticeAxes::Rhombohedral));
    elements(operations)
        .iter()
        .map(|e| describe(e, directions))
        .collect()
}

static CLASSES: Cache<CrystalClass, Box<[Box<[OperationDescription<3>]>]>> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Box<[Box<[OperationDescription<3>]>]>> = Cache::new();

impl Setting<CrystalClass> {
    /// The description of each operation, in the order of [`operations`](Self::operations): kind,
    /// n, axis and sense, the data of its Seitz symbol.
    #[must_use]
    pub fn describe_operations(self) -> &'static [OperationDescription<3>] {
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
    pub fn describe_operations(self) -> &'static [OperationDescription<3>] {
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

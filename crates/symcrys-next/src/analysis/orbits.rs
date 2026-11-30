//! Site symmetry and orbits of the directions a point group acts on: lattice directions `[uvw]` and
//! faces (hkl), decided exactly in integers.

use crate::catalogue::{CrystalClass, MagneticPointGroup, Setting};
use crate::error::{Error, Result};
use crate::group::{Group, PointLaw};
use crate::lattice::{Hkl, Uvw};
use crate::math::Vector;
use crate::op::{PointOp, TimeReversal};

mod sealed {
    pub trait Direction {}
}

/// A direction a point group acts on: a lattice direction [`Uvw`] or a face [`Hkl`], each in the
/// basis of a setting. Its length matters: `[220]` is not `[110]`.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Direction: sealed::Direction + Copy + Eq + std::fmt::Debug {
    /// The image under a point operation: W·`[uvw]` for a lattice direction, W⁻ᵀ·(hkl) for a face.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where a component does not fit.
    fn image<T: TimeReversal>(self, op: &PointOp<3, T>) -> Result<Self>;

    /// The components.
    fn components(self) -> [i64; 3];
}

impl sealed::Direction for Uvw {}

impl Direction for Uvw {
    fn image<T: TimeReversal>(self, op: &PointOp<3, T>) -> Result<Self> {
        Ok(Self(*op.direction(&Vector::new(self.0))?.components()))
    }

    fn components(self) -> [i64; 3] {
        self.0
    }
}

impl sealed::Direction for Hkl {}

impl Direction for Hkl {
    fn image<T: TimeReversal>(self, op: &PointOp<3, T>) -> Result<Self> {
        Ok(Self(*op.face(&Vector::new(self.0))?.components()))
    }

    fn components(self) -> [i64; 3] {
        self.0
    }
}

/// The site symmetry of a direction: the operations of the setting that map it onto itself, a
/// subgroup.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct SiteSymmetry {
    /// The 0-based indices of the operations in [`operations`](Setting::operations), ascending.
    pub operations: Vec<usize>,
    /// The number of directions equivalent to it: the order of the group divided by the order of
    /// the site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: every operation of its site symmetry is the
    /// identity, with or without time reversal, which does not change a direction.
    pub general: bool,
}

/// One direction of an orbit, with the operations that map the given direction onto it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct OrbitEntry<D> {
    /// The direction, exactly as the operations give it.
    pub image: D,
    /// The 0-based indices of the operations in [`operations`](Setting::operations) that map the
    /// given direction onto it, ascending.
    pub operations: Vec<usize>,
}

const OPERATION: &str = "site symmetry and orbit";

fn checked<D: Direction>(direction: D) -> Result<D> {
    let v = direction.components();
    if v.contains(&i64::MIN) {
        return Err(Error::Overflow {
            operation: OPERATION,
        });
    }
    if v == [0, 0, 0] {
        return Err(Error::ZeroVector {
            operation: OPERATION,
        });
    }
    Ok(direction)
}

fn site_symmetry<T: TimeReversal, D: Direction>(
    group: &Group<PointLaw<3, T>>,
    direction: D,
) -> Result<SiteSymmetry> {
    let direction = checked(direction)?;
    let operations: Vec<usize> = group
        .stabiliser(&direction, |op, d| d.image(op))?
        .into_iter()
        .map(usize::from)
        .collect();
    let identity = crate::math::Matrix::identity();
    Ok(SiteSymmetry {
        multiplicity: group.order() / operations.len(),
        general: operations
            .iter()
            .all(|&i| group.elements()[i].linear_part() == &identity),
        operations,
    })
}

fn orbit<T: TimeReversal, D: Direction>(
    group: &Group<PointLaw<3, T>>,
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = checked(direction)?;
    let mut entries: Vec<OrbitEntry<D>> = Vec::new();
    for (i, op) in group.elements().iter().enumerate() {
        let image = direction.image(op)?;
        match entries.iter_mut().find(|e| e.image == image) {
            Some(entry) => entry.operations.push(i),
            None => entries.push(OrbitEntry {
                image,
                operations: vec![i],
            }),
        }
    }
    Ok(entries)
}

impl Setting<CrystalClass> {
    /// The site symmetry of a lattice direction or a face, decided exactly: the operations W with
    /// W·`[uvw]` = `[uvw]` (W⁻ᵀ·(hkl) = (hkl) for a face).
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for `[000]` or (000); [`Error::Overflow`] for a component `i64::MIN`
    /// or an image that does not fit.
    pub fn site_symmetry<D: Direction>(self, direction: D) -> Result<SiteSymmetry> {
        site_symmetry(self.group(), direction)
    }

    /// The orbit of a lattice direction or a face, exactly: the distinct images in the order the
    /// operations reach them, the given direction first, each with the operations that map the
    /// given direction onto it. Its length is the multiplicity of the
    /// [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry).
    pub fn orbit<D: Direction>(self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(self.group(), direction)
    }
}

impl Setting<MagneticPointGroup> {
    /// The site symmetry of a lattice direction or a face, as for the crystal classes; time
    /// reversal does not change a direction, so an operation counts with or without it.
    ///
    /// # Errors
    ///
    /// As for [`Setting<CrystalClass>::site_symmetry`].
    pub fn site_symmetry<D: Direction>(self, direction: D) -> Result<SiteSymmetry> {
        site_symmetry(self.group(), direction)
    }

    /// The orbit of a lattice direction or a face, as for the crystal classes.
    ///
    /// # Errors
    ///
    /// As for [`Setting<CrystalClass>::site_symmetry`].
    pub fn orbit<D: Direction>(self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(self.group(), direction)
    }
}

#[cfg(test)]
mod tests;

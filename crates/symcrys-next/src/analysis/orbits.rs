//! Site symmetry and orbits of the directions a point group acts on: lattice directions `[uvw]` and
//! faces (hkl), decided exactly in integers.

use crate::catalogue::{CrystalClass, MagneticPointGroup, PlanePointGroup, Setting};
use crate::error::{Error, Result};
use crate::group::{Group, PointLaw};
use crate::lattice::{Hkl, Uvw};
use crate::math::Vector;
use crate::op::{PointOp, TimeReversal};

pub(crate) mod caller;
pub(crate) mod plane;

pub use caller::Site;
pub use plane::{AffineSiteSymmetry, Point};

mod sealed {
    use crate::error::Result;
    use crate::op::{PointOp, TimeReversal};

    /// What the analyses ask of a direction; not part of the public interface.
    pub trait Direction<const N: usize>: Sized + Copy {
        /// The components.
        fn components(self) -> [i64; N];

        /// The image under a point operation: W·`[uvw]` for a lattice direction, W⁻ᵀ·(hkl) for a
        /// face.
        fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self>;

        /// Whether the operation maps it onto itself, decided without the image, which need not
        /// fit: W·u = u for a lattice direction, Wᵀ·h = h for a face (h·W⁻¹ = h).
        fn is_fixed_by<T: TimeReversal>(self, op: &PointOp<N, T>) -> bool {
            let w = op.linear_part().rows();
            let v = self.components();
            let transpose = self.is_face();
            (0..N).all(|i| {
                let sum = (0..N).try_fold(0_i128, |acc, k| {
                    let entry = if transpose { w[k][i] } else { w[i][k] };
                    acc.checked_add(i128::from(entry).checked_mul(i128::from(v[k]))?)
                });
                // A sum beyond i128 is far from any component of a direction.
                sum == Some(i128::from(v[i]))
            })
        }

        /// Whether it is a face.
        fn is_face(self) -> bool;
    }
}

/// A direction a point group acts on: a lattice direction [`Uvw`] or a face [`Hkl`], each in the
/// basis of a setting; in the plane (`N` = 2) a lattice direction `[uv]` or an edge (hk). Its
/// length matters: `[220]` is not `[110]`.
///
/// The trait is sealed: the kinds are those of the crate.
pub trait Direction<const N: usize = 3>:
    sealed::Direction<N> + Copy + Eq + std::fmt::Debug
{
}

impl<const N: usize> sealed::Direction<N> for Uvw<N> {
    fn components(self) -> [i64; N] {
        self.0
    }

    fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self> {
        Ok(Self(*op.direction(&Vector::new(self.0))?.components()))
    }

    fn is_face(self) -> bool {
        false
    }
}

impl<const N: usize> Direction<N> for Uvw<N> {}

impl<const N: usize> sealed::Direction<N> for Hkl<N> {
    fn components(self) -> [i64; N] {
        self.0
    }

    fn image<T: TimeReversal>(self, op: &PointOp<N, T>) -> Result<Self> {
        Ok(Self(*op.face(&Vector::new(self.0))?.components()))
    }

    fn is_face(self) -> bool {
        true
    }
}

impl<const N: usize> Direction<N> for Hkl<N> {}

/// The site symmetry of a direction: the operations of the setting, or of a caller's group, that
/// map it onto itself, a subgroup.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct SiteSymmetry {
    /// The 0-based indices of the operations, ascending, in [`operations`](Setting::operations)
    /// of a setting or in [`reduced_operations`](crate::group::AffineGroup::reduced_operations)
    /// of a caller's group.
    pub operations: Vec<usize>,
    /// The number of directions equivalent to it: the order of the group divided by the order of
    /// the site symmetry, which for a caller's group with a centring or a supercell is the number
    /// of distinct images under the linear parts.
    pub multiplicity: usize,
    /// Whether it lies in the general position: every operation of its site symmetry is the
    /// identity, with or without time reversal, which does not change a direction.
    pub general: bool,
}

/// One element of an orbit, a direction or a point, with the operations that map the given one
/// onto it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct OrbitEntry<D> {
    /// The direction, exactly as the operations give it; or the point, modulo the lattice.
    pub image: D,
    /// The 0-based indices of the operations that map the given direction or point onto it,
    /// ascending, in [`operations`](Setting::operations) of a setting or in
    /// [`reduced_operations`](crate::group::AffineGroup::reduced_operations) of a caller's group.
    pub operations: Vec<usize>,
}

const OPERATION: &str = "site symmetry and orbit";

fn checked<const N: usize, D: Direction<N>>(direction: D) -> Result<D> {
    let v = direction.components();
    if v.contains(&i64::MIN) {
        return Err(Error::Overflow {
            operation: OPERATION,
        });
    }
    if v.iter().all(|&x| x == 0) {
        return Err(Error::ZeroVector {
            operation: OPERATION,
        });
    }
    Ok(direction)
}

fn site_symmetry<const N: usize, T: TimeReversal, D: Direction<N>>(
    group: &Group<PointLaw<N, T>>,
    direction: D,
) -> Result<SiteSymmetry> {
    let direction = checked(direction)?;
    let operations: Vec<usize> = group
        .elements()
        .iter()
        .enumerate()
        .filter(|(_, op)| direction.is_fixed_by(op))
        .map(|(i, _)| i)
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

fn orbit<const N: usize, T: TimeReversal, D: Direction<N>>(
    group: &Group<PointLaw<N, T>>,
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = checked(direction)?;
    let mut entries: Vec<OrbitEntry<D>> = Vec::new();
    for (i, op) in group.elements().iter().enumerate() {
        let image = direction.image(op).map_err(|_| Error::Overflow {
            operation: OPERATION,
        })?;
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
    /// W·`[uvw]` = `[uvw]` (W⁻ᵀ·(hkl) = (hkl) for a face), also where another image would not fit.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for `[000]` or (000); [`Error::Overflow`] for a component `i64::MIN`.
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
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit.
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
    /// As for [`Setting<CrystalClass>::orbit`].
    pub fn orbit<D: Direction>(self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(self.group(), direction)
    }
}

impl Setting<PlanePointGroup> {
    /// The site symmetry of a lattice direction `[uv]` or an edge (hk), decided exactly: the
    /// operations W with W·`[uv]` = `[uv]` ((hk)·W⁻¹ = (hk) for an edge), also where another image
    /// would not fit.
    ///
    /// ```
    /// use symcrys_next::{Hkl, Uvw, plane::PlanePointGroup};
    ///
    /// let s = PlanePointGroup::_4Mm.default_setting();
    /// assert_eq!(s.site_symmetry(Uvw([1, 1]))?.multiplicity, 4);
    /// assert!(s.site_symmetry(Hkl([2, 1]))?.general);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for `[00]` or (00); [`Error::Overflow`] for a component `i64::MIN`.
    pub fn site_symmetry<D: Direction<2>>(self, direction: D) -> Result<SiteSymmetry> {
        site_symmetry(self.group(), direction)
    }

    /// The orbit of a lattice direction `[uv]` or an edge (hk), exactly: the distinct images in the
    /// order the operations reach them, the given one first, each with the operations that map the
    /// given one onto it. Its length is the multiplicity of the
    /// [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit.
    pub fn orbit<D: Direction<2>>(self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(self.group(), direction)
    }
}

#[cfg(test)]
mod tests;

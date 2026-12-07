//! Site symmetry and orbits of the directions a point group acts on: lattice directions `[uvw]` and
//! faces (hkl), decided exactly in integers; and the result types of the site symmetry and orbits
//! of directions and of points, each of its own.

use crate::catalogue::{PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::group::{PointGroupMap, action};
use crate::lattice::{Hkl, Uvw};
use crate::math::Vector;
use crate::op::{PointOp, TimeReversal};

pub(crate) mod caller;
pub(crate) mod placement;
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
pub trait Direction<const N: usize>: sealed::Direction<N> + Copy + Eq + std::fmt::Debug {}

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

/// The site symmetry of a direction: the operations of the setting, or of the point group of a
/// group with translations ([`PointGroupMap`]), that map it onto itself, a subgroup.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct SiteSymmetry {
    /// The 0-based indices of the operations, ascending, in [`operations`](Setting::operations)
    /// of a setting or in [`operations`](PointGroupMap::operations) of the point group of a group
    /// with translations.
    pub operations: Vec<usize>,
    /// The number of directions equivalent to it: the order of the point group divided by the
    /// order of the site symmetry.
    pub multiplicity: usize,
    /// Whether it lies in the general position: every operation of its site symmetry is the
    /// identity, with or without time reversal, which does not change a direction.
    pub general: bool,
}

/// One direction of the orbit of a lattice direction or a face ([`Direction`]), with the
/// operations that map the given one onto it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct OrbitEntry<D> {
    /// The direction, exactly as the operations give it.
    pub image: D,
    /// The 0-based indices of the operations that map the given direction onto it, ascending, in
    /// [`operations`](Setting::operations) of a setting or in
    /// [`operations`](PointGroupMap::operations) of the point group of a group with translations.
    pub operations: Vec<usize>,
}

/// One point of the orbit of a point ([`Point`] of a setting, [`Site`] of a caller's group) under a
/// group with a lattice of translations, with the operations that map the given point onto it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct AffineOrbitEntry<P> {
    /// The point modulo the lattice, in [0, 1)ᴺ (for a frieze group x in [0, 1), y as it is):
    /// exact for an exact point; for a point in floating point the image of the point set onto
    /// its symmetry element, exact, then each coordinate correctly rounded: one below the
    /// subnormal range becomes zero, and one that rounds to 1 is written 0.
    pub image: P,
    /// The 0-based indices of the operations that map the given point onto it, a left coset g·H
    /// of its site symmetry H, ascending, in [`operations`](Setting::operations) of a setting or
    /// in [`reduced_operations`](crate::group::AffineGroup::reduced_operations) of a caller's
    /// group.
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

pub(super) fn site_symmetry<const N: usize, T: TimeReversal, D: Direction<N>>(
    elements: &[PointOp<N, T>],
    direction: D,
) -> Result<SiteSymmetry> {
    let direction = checked(direction)?;
    let operations = action::stabiliser(elements, |op| Ok(direction.is_fixed_by(op)))?;
    let identity = crate::math::Matrix::identity();
    Ok(SiteSymmetry {
        multiplicity: elements.len() / operations.len(),
        general: operations
            .iter()
            .all(|&i| elements[i].linear_part() == &identity),
        operations,
    })
}

pub(super) fn orbit<const N: usize, T: TimeReversal, D: Direction<N>>(
    elements: &[PointOp<N, T>],
    direction: D,
) -> Result<Vec<OrbitEntry<D>>> {
    let direction = checked(direction)?;
    let orbit = action::orbit(elements, |op| {
        direction.image(op).map_err(|_| Error::Overflow {
            operation: OPERATION,
        })
    })?;
    Ok(orbit
        .into_iter()
        .map(|(image, operations)| OrbitEntry { image, operations })
        .collect())
}

impl<K: PointGroupKey> Setting<K> {
    /// The site symmetry of a lattice direction or a face (an edge in the plane), decided
    /// exactly: the operations W with W·`[uvw]` = `[uvw]` (W⁻ᵀ·(hkl) = (hkl) for a face), also
    /// where another image would not fit. Time reversal does not change a direction, so in a
    /// magnetic point group an operation counts with or without it.
    ///
    /// ```
    /// use symcrys_next::{Hkl, Uvw};
    /// use symcrys_next::plane_point_groups::PlanePointGroup;
    ///
    /// let s = PlanePointGroup::_4Mm.default_setting();
    /// assert_eq!(s.site_symmetry(Uvw([1, 1]))?.multiplicity, 4);
    /// assert!(s.site_symmetry(Hkl([2, 1]))?.general);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for the zero vector; [`Error::Overflow`] for a component `i64::MIN`.
    pub fn site_symmetry<const N: usize, T: TimeReversal, D: Direction<N>>(
        self,
        direction: D,
    ) -> Result<SiteSymmetry>
    where
        K: PointGroupKey<Operation = PointOp<N, T>>,
    {
        site_symmetry(self.operations(), direction)
    }

    /// The orbit of a lattice direction or a face (an edge in the plane), exactly: the distinct
    /// images in the order the operations reach them, the given one first, each with the
    /// operations that map the given one onto it. Its length is the multiplicity of the
    /// [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit.
    pub fn orbit<const N: usize, T: TimeReversal, D: Direction<N>>(
        self,
        direction: D,
    ) -> Result<Vec<OrbitEntry<D>>>
    where
        K: PointGroupKey<Operation = PointOp<N, T>>,
    {
        orbit(self.operations(), direction)
    }
}

impl<const N: usize> PointGroupMap<N> {
    /// The site symmetry of a lattice direction or a face (an edge in the plane) in the group with
    /// translations, decided by its point group exactly: the operations W with W·`[uvw]` = `[uvw]`
    /// (W⁻ᵀ·(hkl) = (hkl) for a face), with indices into [`operations`](Self::operations); the
    /// operations of the group that fix it are their cosets ([`coset`](Self::coset)).
    ///
    /// ```
    /// use symcrys_next::Hkl;
    /// use symcrys_next::plane_groups::PlaneGroup;
    ///
    /// // p4mm: the edge (10) is mapped onto itself by the reflection x,ȳ, whose mirror line along a
    /// // holds its normal.
    /// let map = PlaneGroup::P4mm.default_setting().point_group_map();
    /// let site = map.site_symmetry(Hkl([1, 0]))?;
    /// assert_eq!((site.operations.len(), site.multiplicity), (2, 4));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for the zero vector; [`Error::Overflow`] for a component `i64::MIN`.
    pub fn site_symmetry<D: Direction<N>>(&self, direction: D) -> Result<SiteSymmetry> {
        site_symmetry(self.operations(), direction)
    }

    /// The orbit of a lattice direction or a face (an edge in the plane) in the group with
    /// translations, by its point group exactly: the distinct images in the order the operations
    /// of the point group reach them, the given one first, each with the operations that map the
    /// given one onto it, indices into [`operations`](Self::operations). Its length is the
    /// multiplicity of the [`site_symmetry`](Self::site_symmetry).
    ///
    /// # Errors
    ///
    /// As [`site_symmetry`](Self::site_symmetry), and [`Error::Overflow`] where an image does not
    /// fit.
    pub fn orbit<D: Direction<N>>(&self, direction: D) -> Result<Vec<OrbitEntry<D>>> {
        orbit(self.operations(), direction)
    }
}

#[cfg(test)]
mod tests;

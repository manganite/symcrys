//! The magnetic families of the catalogue and the maps of a magnetic group onto its family group
//! F, time reversal dropped, and onto its unitary subgroup D, the operations without time reversal
//! (ITA 2016 § 3.6.2.1, p. 852), in every dimension.

use super::point_group::family::PointGroups;
use super::{CatalogueKey, Setting, sealed};
use crate::analysis::Identified;
use crate::analysis::identification::{identified, point_group_key};
use crate::error::Result;
use crate::op::{Magnetic, NonMagnetic, PointOp, SymOp, TranslationPart};

/// The key of a magnetic family: a family whose groups are those of the magnetic superfamilies of
/// the groups F of another family, its family group (ITA 2016 § 3.6.2.1, p. 852), the magnetic
/// point groups of the crystal classes. A setting of the family is mapped onto its family group F
/// ([`Setting::family_group`]) and onto its unitary subgroup D
/// ([`Setting::unitary_subgroup`]).
///
/// The trait is sealed: the families are those of the crate.
pub trait MagneticGroupKey: CatalogueKey + sealed::MagneticMaps {}

/// The family group F of a magnetic group and the map onto it, (W, w, θ) ↦ (W, w): the setting of
/// F in the same frame, and for each operation of the magnetic group the operation of F it is
/// mapped onto.
///
/// ```
/// use symcrys_next::crystal_classes::CrystalClass;
/// use symcrys_next::magnetic_point_groups::MagneticPointGroup;
///
/// // 41' maps each operation of 4 and the same one with time reversal onto it.
/// let grey = MagneticPointGroup::Grey(CrystalClass::_4).default_setting();
/// let map: &symcrys_next::FamilyGroupMap<CrystalClass> = grey.family_group();
/// assert_eq!(map.setting(), CrystalClass::_4.default_setting());
/// assert_eq!(map.correspondence(), [0, 1, 2, 3, 0, 1, 2, 3]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "Setting<F>: serde::Serialize"))
)]
#[must_use]
pub struct FamilyGroupMap<F: CatalogueKey> {
    setting: Setting<F>,
    correspondence: Box<[usize]>,
}

impl<F: CatalogueKey + sealed::Operations> FamilyGroupMap<F> {
    /// The map of `operations`, those of a magnetic group, onto the setting `setting` of its
    /// family group.
    ///
    /// # Panics
    ///
    /// Where an operation, time reversal dropped, is no operation of the setting, a fault of the
    /// crate's data.
    pub(crate) fn new<const N: usize, W>(
        setting: Setting<F>,
        operations: &[SymOp<N, Magnetic, W>],
    ) -> Self
    where
        W: TranslationPart<N>,
        F: sealed::Operations<Operation = SymOp<N, NonMagnetic, W>>,
    {
        let own = F::operations_of(setting);
        let correspondence = operations
            .iter()
            .map(|op| {
                let dropped = op.with_time_reversal(NonMagnetic);
                own.iter()
                    .position(|f| *f == dropped)
                    .expect("an operation of a magnetic group, time reversal dropped, is one of its family group")
            })
            .collect();
        Self {
            setting,
            correspondence,
        }
    }
}

impl<F: CatalogueKey> FamilyGroupMap<F> {
    /// The setting of the family group F in the frame of the magnetic group: the one with its
    /// operations, time reversal dropped.
    pub fn setting(&self) -> Setting<F> {
        self.setting
    }

    /// For each operation of the magnetic group, in its order, the 0-based index of the operation
    /// of [`setting`](Self::setting) it is mapped onto: operation k itself for a white or
    /// black-and-white group, and for a grey group, which lists the operations of F and then the
    /// same ones with time reversal, both onto the one of F.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

impl<K: MagneticGroupKey> Setting<K> {
    /// The family group F and the map onto it, (W, w, θ) ↦ (W, w) (ITA 2016 § 3.6.2.1, p. 852).
    #[must_use]
    pub fn family_group(self) -> &'static FamilyGroupMap<K::FamilyGroup> {
        K::family_group_of(self)
    }

    /// The unitary subgroup D, the operations without time reversal, identified as a group of the
    /// family of F ([`Identified`](crate::Identified) for a magnetic point group), with the
    /// change of basis that carries its default setting onto them: D of a white or grey group is
    /// F, D of a black-and-white group F(D) a subgroup of index 2. In a setting turned against the
    /// default of F(D), D need not be a setting of the catalogue.
    ///
    /// ```
    /// use symcrys_next::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
    /// use symcrys_next::crystal_classes::CrystalClass;
    ///
    /// // 4'/mmm': D = mmm, of the operations of 4/mmm without time reversal.
    /// let group = MagneticPointGroup::from(BlackWhitePointGroup::_4POverMmmP);
    /// let d = group.default_setting().unitary_subgroup();
    /// assert_eq!(d.key(), CrystalClass::Mmm);
    /// assert_eq!(d.correspondence().len(), 8);
    /// ```
    #[must_use]
    pub fn unitary_subgroup(self) -> &'static K::Identified {
        K::unitary_subgroup_of(self)
    }
}

/// The unitary subgroup D of a magnetic point group given by its operations: those without time
/// reversal, in their order, identified as a point group of the family of dimension N.
///
/// # Errors
///
/// [`Error::Overflow`](crate::Error::Overflow) where an entry of the change of basis or of its
/// inverse does not fit.
pub(crate) fn unitary_subgroup<const N: usize>(
    operations: &[PointOp<N, Magnetic>],
) -> Result<Identified<<NonMagnetic as PointGroups<N>>::Key, N>>
where
    NonMagnetic: PointGroups<N>,
{
    identified(&unitary(operations))
}

/// The key of the unitary subgroup D of a magnetic point group given by its operations, the key
/// [`unitary_subgroup`] identifies, without its change of basis.
pub(crate) fn unitary_class<const N: usize>(
    operations: &[PointOp<N, Magnetic>],
) -> <NonMagnetic as PointGroups<N>>::Key
where
    NonMagnetic: PointGroups<N>,
{
    point_group_key(&unitary(operations))
}

/// The operations without time reversal, in their order.
fn unitary<const N: usize>(operations: &[PointOp<N, Magnetic>]) -> Vec<PointOp<N>> {
    operations
        .iter()
        .filter(|op| !op.has_time_reversal())
        .map(|op| op.with_time_reversal(NonMagnetic))
        .collect()
}

#[cfg(test)]
mod tests;

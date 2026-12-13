//! Site symmetry and orbits of the points of a magnetic group, through the map onto its family
//! group F, (W, w, θ) ↦ (W, w) ([`FamilyGroupMap`]): time reversal moves no point, so the
//! operations of the magnetic group that fix a point are those mapped onto the operations of F
//! that fix it, and its images are those under F (ITA 2016 § 3.6.2.1, p. 852). One answer serves
//! every magnetic family, with or without translations; the points engine is that of F.

use super::family::{OfPoints, SitesOf, SitesWith};
use super::{OrbitEntry, Site, SiteSymmetry};
use crate::catalogue::sealed::Operations;
use crate::catalogue::{MagneticGroupKey, Setting};
use crate::error::Result;
use crate::math::Vector;
use crate::op::{Magnetic, NonMagnetic, SymOp, TranslationPart};
use crate::tolerances::Tolerance;

use super::points::Point;

/// The site symmetry under a magnetic group of a site whose site symmetry under its family group
/// F is `site`: the operations of the group mapped onto those of `site` by `correspondence`, in
/// their order, each with the translation of its operation of F.
pub(crate) fn lifted<X: Site>(site: SiteSymmetry<X>, correspondence: &[usize]) -> SiteSymmetry<X> {
    let mut operations = Vec::new();
    let mut translations = Vec::new();
    for (k, f) in correspondence.iter().enumerate() {
        if let Some(j) = site.operations.iter().position(|o| o == f) {
            operations.push(k);
            translations.push(site.translations[j]);
        }
    }
    SiteSymmetry::new(
        site.site,
        correspondence.len(),
        operations,
        translations,
        site.is_general,
    )
}

/// The orbit under a magnetic group of a site whose orbit under its family group F is `orbit`:
/// the same images, each with the operations of the group mapped onto its operations of F, the
/// entries in the order of their first operation.
pub(crate) fn lifted_orbit<X>(
    orbit: Vec<OrbitEntry<X>>,
    correspondence: &[usize],
) -> Vec<OrbitEntry<X>> {
    let mut entries: Vec<OrbitEntry<X>> = orbit
        .into_iter()
        .map(|entry| OrbitEntry {
            operations: correspondence
                .iter()
                .enumerate()
                .filter(|(_, f)| entry.operations.contains(f))
                .map(|(k, _)| k)
                .collect(),
            image: entry.image,
        })
        .collect();
    entries.sort_by_key(|entry| entry.operations.first().copied());
    entries
}

impl<K, P, const N: usize, W> SitesOf<K, P, OfPoints> for SymOp<N, Magnetic, W>
where
    K: MagneticGroupKey + Operations<Operation = Self>,
    P: Point<N>,
    W: TranslationPart<N>,
    SymOp<N, NonMagnetic, W>: SitesOf<K::FamilyGroup, P, OfPoints>,
{
    fn site_symmetry_of(setting: Setting<K>, point: P) -> Result<SiteSymmetry<P>> {
        let family = setting.family_group();
        let site =
            <SymOp<N, NonMagnetic, W> as SitesOf<K::FamilyGroup, P, OfPoints>>::site_symmetry_of(
                family.setting(),
                point,
            )?;
        Ok(lifted(site, family.correspondence()))
    }

    fn orbit_of(setting: Setting<K>, point: P) -> Result<Vec<OrbitEntry<P>>> {
        let family = setting.family_group();
        let orbit = <SymOp<N, NonMagnetic, W> as SitesOf<K::FamilyGroup, P, OfPoints>>::orbit_of(
            family.setting(),
            point,
        )?;
        Ok(lifted_orbit(orbit, family.correspondence()))
    }
}

impl<K, const N: usize, W> SitesWith<K, N> for SymOp<N, Magnetic, W>
where
    K: MagneticGroupKey + Operations<Operation = Self>,
    W: TranslationPart<N>,
    SymOp<N, NonMagnetic, W>: SitesWith<K::FamilyGroup, N>,
{
    type Kind = <SymOp<N, NonMagnetic, W> as SitesWith<K::FamilyGroup, N>>::Kind;

    fn site_symmetry_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Self::Kind>,
    ) -> Result<SiteSymmetry<Vector<f64, N>>> {
        let family = setting.family_group();
        let site =
            <SymOp<N, NonMagnetic, W> as SitesWith<K::FamilyGroup, N>>::site_symmetry_with_of(
                family.setting(),
                point,
                tolerance,
            )?;
        Ok(lifted(site, family.correspondence()))
    }

    fn orbit_with_of(
        setting: Setting<K>,
        point: Vector<f64, N>,
        tolerance: Tolerance<Self::Kind>,
    ) -> Result<Vec<OrbitEntry<Vector<f64, N>>>> {
        let family = setting.family_group();
        let orbit = <SymOp<N, NonMagnetic, W> as SitesWith<K::FamilyGroup, N>>::orbit_with_of(
            family.setting(),
            point,
            tolerance,
        )?;
        Ok(lifted_orbit(orbit, family.correspondence()))
    }
}

#[cfg(test)]
mod tests;

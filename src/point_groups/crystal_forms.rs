//! Crystal forms of the 32 crystal classes (basic and limiting forms per Wyckoff position).

use crate::error::Result;
use crate::point_groups::core::{SettingOptions, setting_index_of};
use crate::point_groups::form_rows::computed_form_rows;
use crate::point_groups::form_types::CrystalFormTypeKey;
use crate::point_groups::keys::{MagneticPointGroupKey, PointGroupKey};
use crate::point_groups::wyckoff::wyckoff_positions_raw;

/// One crystal form (a set of equivalent faces) belonging to a crystal class.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrystalForm {
    /// Wyckoff letter of the position to which the faces belong.
    pub letter: String,
    /// Number of faces (multiplicity of the Wyckoff position).
    pub multiplicity: usize,
    /// Oriented site-symmetry symbol (face symmetry), e.g. `"..m"`.
    pub site_symmetry: String,
    /// `true` for a basic form, `false` for a limiting form of higher eigensymmetry.
    pub basic: bool,
    /// Kind of form (key in [`crate::CRYSTAL_FORM_TYPES`]).
    pub form_type: CrystalFormTypeKey,
    /// Representative face in Miller (or Bravais–Miller) notation.
    pub miller_indices: String,
    /// Optional condition on cubic `(hhl)` indices (`"|h|<|l|"` or `"|h|>|l|"`).
    pub condition: Option<String>,
}

pub(crate) fn crystal_forms_raw(
    key: PointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<CrystalForm>> {
    let mkey = MagneticPointGroupKey::White(key);
    let setting = setting_index_of(mkey, options)?;
    let positions = wyckoff_positions_raw(key, &SettingOptions::default().with_index(setting))?;
    let rows = computed_form_rows(key, setting)?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let pos = positions
                .iter()
                .find(|p| p.letter == row.letter)
                .expect("Wyckoff letter exists");
            CrystalForm {
                letter: row.letter,
                multiplicity: pos.multiplicity,
                site_symmetry: pos.site_symmetry.clone(),
                basic: row.basic,
                form_type: row.form_type,
                miller_indices: row.miller_indices,
                condition: row.condition,
            }
        })
        .collect())
}

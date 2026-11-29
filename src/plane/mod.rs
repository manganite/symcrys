//! Plane-group and plane point-group API (`symcrys::plane`): all 17 plane groups and 10
//! plane point groups in the lattice basis (ITA Chapter 2.2 and Table 3.2.1.1).

mod affine;
mod cell;
mod coordinates;
mod describe;
mod forms;
mod group_data;
mod keys;
mod lattice;
mod lists;
mod sites;
mod wyckoff;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::notation::compact_symbol;
use crate::plane::affine::ExactOperation2;
use crate::plane::describe::describe_plane_operation_raw;
use crate::plane::forms::{crystal_forms_raw, point_group_wyckoff_positions_raw};
use crate::plane::group_data::{
    centring_translations_rational, plane_group_entry, plane_group_full_symbol,
    plane_group_generators, plane_group_operations, plane_group_patterson, plane_group_system,
    plane_point_group_generators, plane_point_group_of, plane_point_group_operations,
    plane_point_group_setting_count, plane_point_group_symbol, plane_point_group_system,
};
use crate::plane::lattice::{plane_bravais_lattice, plane_laue_class};
use crate::plane::lists::{VectorKind, vector_position_row};
use crate::plane::wyckoff::{
    plane_wyckoff_distances, plane_wyckoff_position_of, plane_wyckoff_rows,
    plane_wyckoff_site_operations,
};
use crate::tolerances::ToleranceKind;

pub use crate::VERSION;
pub use crate::cell::ResidualOperations;
pub use crate::point_groups::{SettingSelector, SymbolForm};
pub use crate::tolerances::{EPSILON, ToleranceOptions};
pub use affine::{IntMat2, IntVec2, Mat2, PlaneOperation, Vec2};
pub use cell::{
    AsymmetricUnit, RotationPoint, SymmetryElements, SymmetryElementsOptions, SymmetryLine,
    SymmetryLineKind, asymmetric_unit, symmetry_elements, symmetry_elements_with,
};
pub use coordinates::{
    AffineOperation, CoordinateChange, CoordinateQuantities, CoordinateTransformation,
    InverseTransformation, TransformedOperation, change_of_coordinates, change_of_coordinates_with,
};
pub use describe::{
    LatticeAxis, OperationDescription, PlaneOperationKind, describe_operations_of,
    describe_operations_of_with,
};
pub use forms::{
    CRYSTAL_FORM_TYPE_KEYS, CRYSTAL_FORM_TYPES, CrystalForm, CrystalFormType, CrystalFormTypeKey,
    crystal_form_type,
};
pub use group_data::{PLANE_SYSTEMS, PlaneSystem};
pub use keys::{
    PLANE_GROUP_KEYS, PLANE_POINT_GROUP_KEYS, PLANE_POINT_GROUP_KEYS as POINT_GROUP_KEYS,
    PlaneGroupKey, PlaneKey, PlanePointGroupKey, PlanePointGroupKey as PointGroupKey,
    is_plane_group_key, is_point_group_key,
};
pub use lattice::{
    CellRestrictions, HasPlaneLatticeMatrix, LatticeParameters, PlaneBravaisLattice,
    PlaneCellParameter, PlaneFixedAngles, cell_restrictions, lattice_from_parameters,
    lattice_parameters, metric_tensor, reciprocal_basis, residual_operations_of,
    residual_operations_of_with,
};
pub use lists::{
    DirectionOrbitEntry, DirectionSiteSymmetry, EdgeOrbitEntry, IdentifiedPlaneGroup,
    IdentifiedPointGroup, OrbitEntry, PointOrbitEntry, SiteInput, SiteSymmetryResult,
    plane_group_of, plane_group_of_with, point_group_of, point_group_of_with,
};
pub use sites::{
    SiteOptions, orbit, orbit_of, orbit_of_with, orbit_with, site_symmetry, site_symmetry_of,
    site_symmetry_of_with, site_symmetry_with,
};
pub use wyckoff::{SiteSymmetry, WyckoffPosition};

/// Options selecting the setting of a plane point group (`setting` 1 or 2 for `3m`, 1 for all
/// others and plane groups).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SettingOptions {
    /// Explicit setting by 1-based index or symbol (e.g. `1`, `2`, `"3m1"`, `"31m"`).
    pub setting: Option<SettingSelector>,
}

impl SettingOptions {
    /// Creates default setting options (setting 1).
    #[must_use]
    pub const fn new() -> Self {
        Self { setting: None }
    }

    /// Selects a setting by 1-based index or symbol.
    #[must_use]
    pub fn with_setting(mut self, setting: impl Into<SettingSelector>) -> Self {
        self.setting = Some(setting.into());
        self
    }

    /// Selects a setting by 1-based index.
    #[must_use]
    pub fn with_index(mut self, index: usize) -> Self {
        self.setting = Some(SettingSelector::Index(index));
        self
    }

    /// Selects a setting by symbol.
    #[must_use]
    pub fn with_symbol(mut self, symbol: impl Into<String>) -> Self {
        self.setting = Some(SettingSelector::Symbol(symbol.into()));
        self
    }
}

/// Options for [`symbol_with`], combining setting selection and symbol form (`Short` or `Full`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymbolOptions {
    /// Explicit setting index or symbol.
    pub setting: Option<SettingSelector>,
    /// Short (`"p2mg"`) or space-separated full (`"p 2 m g"`) Hermann–Mauguin symbol.
    pub form: Option<SymbolForm>,
}

impl SymbolOptions {
    /// Creates default options (`setting: None`, `form: Short`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            setting: None,
            form: None,
        }
    }

    /// Selects a setting by 1-based index or symbol.
    #[must_use]
    pub fn with_setting(mut self, setting: impl Into<SettingSelector>) -> Self {
        self.setting = Some(setting.into());
        self
    }

    /// Selects the symbol form (`Short` or `Full`).
    #[must_use]
    pub const fn with_form(mut self, form: SymbolForm) -> Self {
        self.form = Some(form);
        self
    }
}

/// Options for [`wyckoff_distances_with`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WyckoffDistanceOptions {
    /// Optional 2×2 Cartesian basis matrix (columns `a`, `b`) for Euclidean distances.
    pub basis: Option<Mat2>,
    /// Metric-preservation tolerance (`|R^T R - I|_max < tolerance`) when `basis` is provided.
    pub tolerance: Option<f64>,
}

impl WyckoffDistanceOptions {
    /// Creates default options (`basis: None`, `tolerance: None`).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            basis: None,
            tolerance: None,
        }
    }

    /// Sets a Cartesian 2×2 lattice basis for Euclidean distance calculation.
    #[must_use]
    pub const fn with_basis(mut self, basis: Mat2) -> Self {
        self.basis = Some(basis);
        self
    }

    /// Sets the metric-preservation tolerance when validating `basis`.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }
}

/// Metadata of one of the 17 crystallographic plane groups.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlaneGroup {
    /// Canonical short Hermann–Mauguin symbol (`"p2mg"`).
    pub key: PlaneGroupKey,
    /// ITA plane group number (`1..=17`).
    pub number: usize,
    /// Associated plane point group.
    pub point_group: PlanePointGroupKey,
    /// Setting index of `point_group` (`2` for `p31m`, `1` otherwise).
    pub point_group_setting: usize,
    /// Crystal system (`oblique`, `rectangular`, `square`, or `hexagonal`).
    pub crystal_system: PlaneSystem,
    /// 2D Bravais lattice (`mp`, `op`, `oc`, `tp`, `hp`).
    pub bravais_lattice: PlaneBravaisLattice,
    /// Symmorphic Patterson symmetry group.
    pub patterson_symmetry: PlaneGroupKey,
    /// Centring translations besides `(0, 0)` (`[[0.5, 0.5]]` for `cm`/`c2mm`).
    pub centring_translations: Vec<Vec2>,
    /// Oriented site symmetry at the origin `(0, 0)`.
    pub origin_site_symmetry: String,
}

/// Metadata of one of the 10 plane point groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointGroup {
    /// Canonical plane point-group key.
    pub key: PlanePointGroupKey,
    /// Crystal system.
    pub crystal_system: PlaneSystem,
    /// Group order.
    pub order: usize,
    /// Laue class (`2`, `2mm`, `4`, `4mm`, `6`, `6mm`).
    pub laue_class: PlanePointGroupKey,
}

/// One setting of a plane group or plane point group.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Setting {
    /// 1-based setting index.
    pub index: usize,
    /// Setting symbol (`"3m1"` or `"31m"` for `3m`, otherwise the key).
    pub symbol: String,
    /// `true` for setting 1 (default).
    pub is_default: bool,
}

/// Distance of a point to one Wyckoff position of a plane group, together with that position's
/// metadata and nearest point.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WyckoffDistance {
    /// Wyckoff letter.
    pub letter: String,
    /// Multiplicity in the conventional cell.
    pub multiplicity: usize,
    /// Oriented site-symmetry symbol.
    pub site_symmetry: String,
    /// Coordinate doublets of the `(0,0)+` set.
    pub coordinates: Vec<String>,
    /// Ascending operation indices fixing the first coordinate doublet.
    pub site_symmetry_operations: Vec<usize>,
    /// Nearest point of this position modulo the lattice, in `[0, 1)`.
    pub point: Vec2,
    /// Coordinate distance (without `basis`) or Euclidean distance (with `basis`).
    pub distance: f64,
}

fn old_short_symbol(compact: &str) -> Option<PlaneGroupKey> {
    match compact {
        "pmm" => Some(PlaneGroupKey::P2mm),
        "pmg" => Some(PlaneGroupKey::P2mg),
        "pgg" => Some(PlaneGroupKey::P2gg),
        "cmm" => Some(PlaneGroupKey::C2mm),
        "p4m" => Some(PlaneGroupKey::P4mm),
        "p4g" => Some(PlaneGroupKey::P4gm),
        "p6m" => Some(PlaneGroupKey::P6mm),
        _ => None,
    }
}

fn resolve_setting_for_plane_key(
    key: PlaneKey,
    selector: Option<&SettingSelector>,
) -> Result<usize> {
    match selector {
        None => Ok(1),
        Some(SettingSelector::Index(i)) => match key {
            PlaneKey::PlaneGroup(g) => {
                if *i == 1 {
                    Ok(1)
                } else {
                    Err(SymcrysError::new(
                        ErrorKind::InvalidSetting,
                        format!("The plane group {g} has no setting {i}"),
                    ))
                }
            }
            PlaneKey::PointGroup(p) => {
                let max = plane_point_group_setting_count(p);
                if (1..=max).contains(i) {
                    Ok(*i)
                } else {
                    Err(SymcrysError::new(
                        ErrorKind::InvalidSetting,
                        format!("The plane point group {p} has no setting {i}"),
                    ))
                }
            }
        },
        Some(SettingSelector::Symbol(sym)) => {
            let wanted = compact_symbol(sym);
            match key {
                PlaneKey::PlaneGroup(g) => {
                    if wanted == g.as_str() || wanted == plane_group_full_symbol(g) {
                        Ok(1)
                    } else {
                        Err(SymcrysError::new(
                            ErrorKind::InvalidSetting,
                            format!(
                                "The plane group {g} has no setting \"{sym}\" (symbols: {g}, {})",
                                plane_group_full_symbol(g)
                            ),
                        ))
                    }
                }
                PlaneKey::PointGroup(p) => {
                    let count = plane_point_group_setting_count(p);
                    for i in 1..=count {
                        if plane_point_group_symbol(p, i)? == wanted {
                            return Ok(i);
                        }
                    }
                    if wanted == p.as_str() {
                        return Ok(1);
                    }
                    Err(SymcrysError::new(
                        ErrorKind::InvalidSetting,
                        format!("The plane point group {p} has no setting \"{sym}\""),
                    ))
                }
            }
        }
    }
}

fn exact_ops(
    key: PlaneKey,
    options: &SettingOptions,
    generators_only: bool,
) -> Result<Vec<ExactOperation2>> {
    let s = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    match key {
        PlaneKey::PlaneGroup(g) => Ok(if generators_only {
            plane_group_generators(g)
        } else {
            plane_group_operations(g).to_vec()
        }),
        PlaneKey::PointGroup(p) => {
            if generators_only {
                plane_point_group_generators(p, s)
            } else {
                plane_point_group_operations(p, s)
            }
        }
    }
}

/// Returns all 17 plane groups in canonical ITA order (`p1` ..= `p6mm`).
#[must_use]
pub fn plane_groups() -> Vec<PlaneGroup> {
    PLANE_GROUP_KEYS.into_iter().map(plane_group).collect()
}

/// Returns all 10 plane point groups in canonical ITA Table 3.2.1.1 order.
#[must_use]
pub fn point_groups() -> Vec<PointGroup> {
    PLANE_POINT_GROUP_KEYS
        .into_iter()
        .map(point_group)
        .collect()
}

/// Finds a plane group by short symbol, full symbol (`"p 1 m 1"`, `"p1m1"`), or 1952 short
/// symbol (`"pmm"`, `"cmm"`, `"p4m"`, `"p4g"`, `"p6m"`), ignoring spaces.
#[must_use]
pub fn find_plane_group(symbol: &str) -> Option<IdentifiedPlaneGroup> {
    let compact = compact_symbol(symbol);
    if let Some(key) = old_short_symbol(&compact) {
        return Some(IdentifiedPlaneGroup {
            key,
            setting: Some(1),
        });
    }
    PLANE_GROUP_KEYS
        .into_iter()
        .find(|&k| k.as_str() == compact || plane_group_full_symbol(k) == compact)
        .map(|key| IdentifiedPlaneGroup {
            key,
            setting: Some(1),
        })
}

/// Finds a plane point group by key or setting symbol (`"3m1"`, `"31m"`, spaces ignored).
#[must_use]
pub fn find_point_group(symbol: &str) -> Option<IdentifiedPointGroup> {
    let wanted = compact_symbol(symbol);
    for key in PLANE_POINT_GROUP_KEYS {
        let count = plane_point_group_setting_count(key);
        for i in 1..=count {
            if plane_point_group_symbol(key, i).ok().as_deref() == Some(wanted.as_str()) {
                return Some(IdentifiedPointGroup {
                    key,
                    setting: Some(i),
                });
            }
        }
        if key.as_str() == wanted {
            return Some(IdentifiedPointGroup {
                key,
                setting: Some(1),
            });
        }
    }
    None
}

#[inline]
fn unwrap_default<T>(res: Result<T>) -> T {
    res.expect("valid enum key and default setting")
}

/// Returns metadata and symmetry properties of plane group `key`.
#[must_use]
pub fn plane_group(key: PlaneGroupKey) -> PlaneGroup {
    let entry = plane_group_entry(key);
    let (pg, pg_setting) = plane_point_group_of(key);
    let crystal_system = plane_group_system(key);
    let centring_translations = centring_translations_rational(entry)
        .into_iter()
        .map(|t| [t[0].to_f64(), t[1].to_f64()])
        .collect();
    let origin_idx = unwrap_default(plane_wyckoff_position_of(
        key,
        [0.0, 0.0],
        ToleranceOptions::new(),
    ));
    let origin_site_symmetry = plane_wyckoff_rows(key)[origin_idx].site_symmetry.clone();

    PlaneGroup {
        key,
        number: key.number(),
        point_group: pg,
        point_group_setting: pg_setting,
        crystal_system,
        bravais_lattice: plane_bravais_lattice(key),
        patterson_symmetry: plane_group_patterson(key),
        centring_translations,
        origin_site_symmetry,
    }
}

/// Returns metadata and symmetry properties of plane point group `key`.
#[must_use]
pub fn point_group(key: PlanePointGroupKey) -> PointGroup {
    PointGroup {
        key,
        crystal_system: plane_point_group_system(key),
        order: unwrap_default(plane_point_group_operations(key, 1)).len(),
        laue_class: plane_laue_class(key),
    }
}

/// Returns the available settings of a plane group or plane point group.
#[must_use]
pub fn settings(key: impl Into<PlaneKey>) -> Vec<Setting> {
    match key.into() {
        PlaneKey::PlaneGroup(g) => vec![Setting {
            index: 1,
            symbol: g.as_str().to_string(),
            is_default: true,
        }],
        PlaneKey::PointGroup(p) => (1..=plane_point_group_setting_count(p))
            .map(|i| Setting {
                index: i,
                symbol: unwrap_default(plane_point_group_symbol(p, i)),
                is_default: i == 1,
            })
            .collect(),
    }
}

/// Returns the default short symbol of a plane group or plane point group.
#[must_use]
pub fn symbol(key: impl Into<PlaneKey>) -> String {
    unwrap_default(symbol_with(key, &SymbolOptions::default()))
}

/// Returns the Hermann–Mauguin symbol of `key` with custom setting/form `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn symbol_with(key: impl Into<PlaneKey>, options: &SymbolOptions) -> Result<String> {
    let key = key.into();
    let s = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    let form = options.form.unwrap_or(SymbolForm::Short);
    let base = match key {
        PlaneKey::PlaneGroup(g) => {
            if form == SymbolForm::Full {
                plane_group_full_symbol(g)
            } else {
                g.as_str().to_string()
            }
        }
        PlaneKey::PointGroup(p) => plane_point_group_symbol(p, s)?,
    };
    if form == SymbolForm::Full {
        Ok(base
            .chars()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" "))
    } else {
        Ok(base)
    }
}

/// Returns all operations of `key` in ITA order (setting 1).
#[must_use]
pub fn operations(key: impl Into<PlaneKey>) -> Vec<PlaneOperation> {
    unwrap_default(operations_with(key, &SettingOptions::default()))
}

/// Returns all operations of `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn operations_with(
    key: impl Into<PlaneKey>,
    options: &SettingOptions,
) -> Result<Vec<PlaneOperation>> {
    Ok(exact_ops(key.into(), options, false)?
        .into_iter()
        .map(ExactOperation2::to_plain)
        .collect())
}

/// Returns ITA's selected generators of `key` in setting 1.
#[must_use]
pub fn generators(key: impl Into<PlaneKey>) -> Vec<PlaneOperation> {
    unwrap_default(generators_with(key, &SettingOptions::default()))
}

/// Returns ITA's selected generators of `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn generators_with(
    key: impl Into<PlaneKey>,
    options: &SettingOptions,
) -> Result<Vec<PlaneOperation>> {
    Ok(exact_ops(key.into(), options, true)?
        .into_iter()
        .map(ExactOperation2::to_plain)
        .collect())
}

/// Geometrically describes all operations of `key` in setting 1.
#[must_use]
pub fn describe_operations(key: impl Into<PlaneKey>) -> Vec<OperationDescription> {
    unwrap_default(describe_operations_with(key, &SettingOptions::default()))
}

/// Geometrically describes all operations of `key` in `options.setting`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn describe_operations_with(
    key: impl Into<PlaneKey>,
    options: &SettingOptions,
) -> Result<Vec<OperationDescription>> {
    exact_ops(key.into(), options, false)?
        .into_iter()
        .map(|op| Ok(describe_plane_operation_raw(op)?.to_public()))
        .collect()
}

/// Returns all Wyckoff positions of plane group or plane point group `key` (setting 1).
#[must_use]
pub fn wyckoff_positions(key: impl Into<PlaneKey>) -> Vec<WyckoffPosition> {
    unwrap_default(wyckoff_positions_with(key, &SettingOptions::default()))
}

/// Returns all Wyckoff positions of `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn wyckoff_positions_with(
    key: impl Into<PlaneKey>,
    options: &SettingOptions,
) -> Result<Vec<WyckoffPosition>> {
    let key = key.into();
    let s = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    match key {
        PlaneKey::PointGroup(p) => Ok(point_group_wyckoff_positions_raw(p, s)),
        PlaneKey::PlaneGroup(g) => {
            let site_ops = plane_wyckoff_site_operations(g);
            Ok(plane_wyckoff_rows(g)
                .iter()
                .enumerate()
                .map(|(row, r)| WyckoffPosition {
                    letter: r.letter.clone(),
                    multiplicity: r.multiplicity,
                    site_symmetry: r.site_symmetry.clone(),
                    coordinates: r.coordinates.clone(),
                    miller_indices: None,
                    site_symmetry_operations: site_ops[row].clone(),
                })
                .collect())
        }
    }
}

/// Returns all edge crystal forms of plane point group `key` in setting 1.
#[must_use]
pub fn crystal_forms(key: PlanePointGroupKey) -> Vec<CrystalForm> {
    unwrap_default(crystal_forms_with(key, &SettingOptions::default()))
}

/// Returns all edge crystal forms of plane point group `key` in the setting selected by `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`] if `options.setting` is invalid for `key`.
pub fn crystal_forms_with(
    key: PlanePointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<CrystalForm>> {
    let s = resolve_setting_for_plane_key(PlaneKey::PointGroup(key), options.setting.as_ref())?;
    Ok(crystal_forms_raw(key, s))
}

/// Returns the Wyckoff position of a point (plane group) or direction/edge (plane point group)
/// using setting 1 and default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `input` mismatches `key` or is out of range.
pub fn wyckoff_position(key: impl Into<PlaneKey>, input: SiteInput) -> Result<WyckoffPosition> {
    wyckoff_position_with(key, input, &SiteOptions::default())
}

/// Returns the Wyckoff position under `key` with custom setting/tolerance `options`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidSetting`], [`ErrorKind::InvalidTolerance`], or
/// [`ErrorKind::InvalidInput`] for invalid arguments.
pub fn wyckoff_position_with(
    key: impl Into<PlaneKey>,
    input: SiteInput,
    options: &SiteOptions,
) -> Result<WyckoffPosition> {
    let key = key.into();
    let setting = resolve_setting_for_plane_key(key, options.setting.as_ref())?;
    let tol_opts = ToleranceOptions {
        tolerance: options.tolerance,
    };
    match (key, input) {
        (PlaneKey::PlaneGroup(g), SiteInput::Point { point }) => {
            tol_opts.resolve(ToleranceKind::Points)?;
            let row = plane_wyckoff_position_of(g, point, tol_opts)?;
            Ok(wyckoff_positions(g).swap_remove(row))
        }
        (PlaneKey::PointGroup(p), SiteInput::Uv { uv }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            crate::plane::lists::check_vector(uv, VectorKind::Uv)?;
            let row = vector_position_row(p, setting, VectorKind::Uv, uv)?;
            let mut all =
                wyckoff_positions_with(p, &SettingOptions::default().with_index(setting))?;
            Ok(all.swap_remove(row))
        }
        (PlaneKey::PointGroup(p), SiteInput::Hk { hk }) => {
            tol_opts.resolve(ToleranceKind::Directions)?;
            crate::plane::lists::check_vector(hk, VectorKind::Hk)?;
            let row = vector_position_row(p, setting, VectorKind::Hk, hk)?;
            let mut all =
                wyckoff_positions_with(p, &SettingOptions::default().with_index(setting))?;
            Ok(all.swap_remove(row))
        }
        (PlaneKey::PlaneGroup(_), _) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "wyckoff_position of a plane group takes SiteInput::Point, not Uv/Hk",
        )),
        (PlaneKey::PointGroup(_), SiteInput::Point { .. }) => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "wyckoff_position of a plane point group takes SiteInput::Uv or SiteInput::Hk, not Point",
        )),
    }
}

/// Computes coordinate distances from `point` (lattice basis) to every Wyckoff position of
/// plane group `key`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `point` has non-finite or out-of-range coordinates.
pub fn wyckoff_distances(key: PlaneGroupKey, point: Vec2) -> Result<Vec<WyckoffDistance>> {
    wyckoff_distances_with(key, point, &WyckoffDistanceOptions::default())
}

/// Computes distances from `point` to every Wyckoff position of `key`, optionally using a
/// Cartesian `basis` for Euclidean distances.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`], [`ErrorKind::InvalidGeometry`],
/// [`ErrorKind::InvalidInput`], or [`ErrorKind::ArithmeticOverflow`] if validation or scaling fails.
pub fn wyckoff_distances_with(
    key: PlaneGroupKey,
    point: Vec2,
    options: &WyckoffDistanceOptions,
) -> Result<Vec<WyckoffDistance>> {
    let tolerance = ToleranceOptions {
        tolerance: options.tolerance,
    }
    .resolve(ToleranceKind::Metric)?;

    let mut scale = 1.0_f64;
    let scaled_basis = match options.basis {
        None => None,
        Some(basis) => {
            let [a, b] = lattice::plane_basis_columns(basis, "wyckoff_distances")?;
            let la = a[0].hypot(a[1]);
            let lb = b[0].hypot(b[1]);
            if (la.log2() - lb.log2()).abs() > 2000.0 && wyckoff_positions(key).len() > 1 {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidGeometry,
                    format!(
                        "wyckoff_distances: the edges of the basis {basis:?} differ by a factor beyond 2^2000 (about 1e602), beyond the range of this computation"
                    ),
                ));
            }
            #[allow(clippy::cast_possible_truncation)]
            let exp = (f64::midpoint(la.log2(), lb.log2()).round() as i32).clamp(-1074, 1023);
            scale = crate::linalg::pow2(exp);
            let sb = [
                [basis[0][0] / scale, basis[0][1] / scale],
                [basis[1][0] / scale, basis[1][1] / scale],
            ];
            let ops = operations(key);
            let kept = lattice::residual_operations_internal(
                &ops,
                basis,
                ToleranceOptions {
                    tolerance: Some(tolerance),
                },
                "wyckoff_distances",
                false,
            )?;
            if kept.operations.len() != ops.len() {
                let sys = plane_group_system(key);
                return Err(SymcrysError::new(
                    ErrorKind::InvalidGeometry,
                    format!(
                        "wyckoff_distances: the basis {basis:?} contradicts the cell restrictions of {key} ({sys}) within tolerance {tolerance}"
                    ),
                ));
            }
            Some(sb)
        }
    };

    let positions = wyckoff_positions(key);
    let dists = plane_wyckoff_distances(key, point, scaled_basis)?;
    let mut out = Vec::with_capacity(dists.len());
    for d in dists {
        let dist = d.distance * scale;
        if !dist.is_finite() || !d.point[0].is_finite() || !d.point[1].is_finite() {
            return Err(SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                "wyckoff_distances: distance exceeds finite f64 range",
            ));
        }
        let pos = &positions[d.row];
        out.push(WyckoffDistance {
            letter: pos.letter.clone(),
            multiplicity: pos.multiplicity,
            site_symmetry: pos.site_symmetry.clone(),
            coordinates: pos.coordinates.clone(),
            site_symmetry_operations: pos.site_symmetry_operations.clone(),
            point: d.point,
            distance: dist,
        });
    }
    Ok(out)
}

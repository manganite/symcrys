//! Unified 122-group core serving both the crystallographic API (`symcrys`) and the magnetic API
//! (`symcrys::magnetic`).

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::cell_transformation::{LatticeAxes, UniqueAxis};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::det3_checked;
use crate::lattice::{
    CrystalFamily, CrystalSystem, LatticeSystem, crystal_family, lattice_systems_of_system,
};
use crate::linalg::{INT_IDENTITY, INVERSION, IntMat3, Mat3, det, inverse, matrices_equal};
use crate::notation::compact_symbol;
use crate::operations::{RawCartesianOperation, compose, operations_equal};
use crate::point_groups::black_white_data::{
    black_white_class_setting, black_white_crystal_class, black_white_default_time_reversal,
    black_white_group, black_white_setting,
};
use crate::point_groups::class_data::{
    all_classes, cartesian_of, class_data, class_setting_data, setting_basis,
    setting_cartesian_operations, setting_lattice_generators, setting_lattice_operations,
};
use crate::point_groups::class_symbols::{ClassSymbols, class_setting_symbols};
use crate::point_groups::keys::{
    BLACK_WHITE_POINT_GROUP_KEYS, BlackWhitePointGroupKey, MAGNETIC_POINT_GROUP_KEYS,
    MagneticPointGroupKey, POINT_GROUP_KEYS, PointGroupKey, grey_schoenflies,
};
use crate::point_groups::magnetic_symbols::{magnetic_schoenflies, primed_symbols};
use crate::point_groups::shubnikov::{format_shubnikov_unicode, shubnikov_symbol};
use crate::tolerances::EPSILON;

/// Type of a magnetic point group (ITC Vol. D Table 1.2.6.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PointGroupType {
    /// Type I: crystallographic point group (white group, no time reversal).
    I,
    /// Type II: grey group (crystal class combined with `1'`).
    II,
    /// Type III: black-and-white group (half the operations combined with time reversal).
    III,
}

impl PointGroupType {
    /// Roman-numeral string (`"I"`, `"II"`, `"III"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::I => "I",
            Self::II => "II",
            Self::III => "III",
        }
    }
}

/// One ITC setting of a point group.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Setting {
    /// 1-based setting index.
    pub index: usize,
    /// Short Hermann–Mauguin symbol of the setting.
    pub symbol: String,
    /// Full Hermann–Mauguin symbol (positions separated by single spaces).
    pub full_symbol: String,
    /// Monoclinic settings only: unique axis (`a`, `b`, or `c`).
    pub unique_axis: Option<UniqueAxis>,
    /// Trigonal settings only: `Hexagonal` or `Rhombohedral` conventional axes.
    pub axes: Option<LatticeAxes>,
    /// True for the ITC default setting.
    pub is_default: bool,
}

/// Setting selector by 1-based index or symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum SettingSelector {
    /// 1-based setting index.
    Index(usize),
    /// Setting symbol (e.g. `"312"`, `"3 1 2"`, `"1 1 2"`).
    Symbol(String),
}

impl From<usize> for SettingSelector {
    fn from(index: usize) -> Self {
        Self::Index(index)
    }
}

impl From<&str> for SettingSelector {
    fn from(symbol: &str) -> Self {
        Self::Symbol(symbol.to_string())
    }
}

impl From<String> for SettingSelector {
    fn from(symbol: String) -> Self {
        Self::Symbol(symbol)
    }
}

/// Criteria from ITA headlines for disambiguating settings in `find_point_group_with`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AxesOptions {
    /// Conventional axes (`Hexagonal` or `Rhombohedral`) for trigonal/hexagonal groups.
    pub axes: Option<LatticeAxes>,
    /// Unique axis (`A`, `B`, or `C`) for monoclinic groups.
    pub unique_axis: Option<UniqueAxis>,
}

impl AxesOptions {
    /// Creates empty axes criteria.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            axes: None,
            unique_axis: None,
        }
    }

    /// Sets `axes`.
    #[must_use]
    pub const fn with_axes(mut self, axes: LatticeAxes) -> Self {
        self.axes = Some(axes);
        self
    }

    /// Sets `unique_axis`.
    #[must_use]
    pub const fn with_unique_axis(mut self, unique_axis: UniqueAxis) -> Self {
        self.unique_axis = Some(unique_axis);
        self
    }
}

/// Options selecting a setting of a point group.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SettingOptions {
    /// Explicit setting index or symbol; defaults to the ITC default setting.
    pub setting: Option<SettingSelector>,
    /// Trigonal/hexagonal axes filter.
    pub axes: Option<LatticeAxes>,
    /// Monoclinic unique-axis filter.
    pub unique_axis: Option<UniqueAxis>,
}

impl SettingOptions {
    /// Creates default setting options (ITC default setting).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            setting: None,
            axes: None,
            unique_axis: None,
        }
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

    /// Filters by trigonal/hexagonal `axes`.
    #[must_use]
    pub const fn with_axes(mut self, axes: LatticeAxes) -> Self {
        self.axes = Some(axes);
        self
    }

    /// Filters by monoclinic `unique_axis`.
    #[must_use]
    pub const fn with_unique_axis(mut self, unique_axis: UniqueAxis) -> Self {
        self.unique_axis = Some(unique_axis);
        self
    }
}

/// Form of a symbol returned by `symbol_with`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum SymbolForm {
    /// Short Hermann–Mauguin symbol (default).
    #[default]
    Short,
    /// Full Hermann–Mauguin symbol (positions separated by single spaces).
    Full,
    /// Schoenflies symbol (`C3v`, `Oh`, `C3i` / `S6`, `D3d(S6)`).
    Schoenflies,
    /// Shubnikov symbol in ITC Vol. D / Shubnikov–Belov Unicode notation.
    Shubnikov,
}

/// Options for `symbol_with`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SymbolOptions {
    /// Setting index or symbol.
    pub setting: Option<SettingSelector>,
    /// Trigonal/hexagonal axes filter.
    pub axes: Option<LatticeAxes>,
    /// Monoclinic unique-axis filter.
    pub unique_axis: Option<UniqueAxis>,
    /// Requested symbol form (defaults to [`SymbolForm::Short`]).
    pub form: Option<SymbolForm>,
}

impl SymbolOptions {
    /// Creates default symbol options (default setting, short Hermann–Mauguin symbol).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            setting: None,
            axes: None,
            unique_axis: None,
            form: None,
        }
    }

    /// Selects a setting by index or symbol.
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

    /// Filters by trigonal/hexagonal `axes`.
    #[must_use]
    pub const fn with_axes(mut self, axes: LatticeAxes) -> Self {
        self.axes = Some(axes);
        self
    }

    /// Filters by monoclinic `unique_axis`.
    #[must_use]
    pub const fn with_unique_axis(mut self, unique_axis: UniqueAxis) -> Self {
        self.unique_axis = Some(unique_axis);
        self
    }

    /// Selects the output symbol form.
    #[must_use]
    pub const fn with_form(mut self, form: SymbolForm) -> Self {
        self.form = Some(form);
        self
    }
}

/// A point group and setting index returned by `find_point_group`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PointGroupInSetting<K = PointGroupKey> {
    /// Key of the matched point group.
    pub key: K,
    /// 1-based setting index.
    pub setting: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct RawGroupRecord {
    pub matrix: IntMat3,
    pub cartesian: Mat3,
    pub time_reversal: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct RawPointGroup {
    pub key: MagneticPointGroupKey,
    pub group_type: PointGroupType,
    pub crystal_class: PointGroupKey,
    pub crystal_system: CrystalSystem,
    pub order: usize,
    pub centrosymmetric: bool,
    pub polar: bool,
    pub enantiomorphic: bool,
    pub laue_class: PointGroupKey,
}

#[derive(Debug, Clone, Copy)]
struct GroupMeta {
    key: MagneticPointGroupKey,
    group_type: PointGroupType,
    crystal_class: PointGroupKey,
    crystal_system: CrystalSystem,
}

fn meta_of(key: MagneticPointGroupKey) -> GroupMeta {
    match key {
        MagneticPointGroupKey::White(c) => GroupMeta {
            key,
            group_type: PointGroupType::I,
            crystal_class: c,
            crystal_system: class_data(c).crystal_system,
        },
        MagneticPointGroupKey::Grey(c) => GroupMeta {
            key,
            group_type: PointGroupType::II,
            crystal_class: c,
            crystal_system: class_data(c).crystal_system,
        },
        MagneticPointGroupKey::BlackWhite(bw) => {
            let cc = black_white_crystal_class(bw);
            GroupMeta {
                key,
                group_type: PointGroupType::III,
                crystal_class: cc,
                crystal_system: class_data(cc).crystal_system,
            }
        }
    }
}

fn default_setting_of(meta: GroupMeta) -> usize {
    match meta.group_type {
        PointGroupType::I | PointGroupType::II => {
            class_data(meta.crystal_class)
                .settings
                .iter()
                .find(|s| s.is_default)
                .expect("crystal class has default setting")
                .index
        }
        PointGroupType::III => {
            let MagneticPointGroupKey::BlackWhite(bw) = meta.key else {
                unreachable!()
            };
            black_white_group(bw)
                .settings
                .iter()
                .find(|s| s.is_default)
                .expect("bw group has default setting")
                .index
        }
    }
}

fn setting_count_of(meta: GroupMeta) -> usize {
    match meta.group_type {
        PointGroupType::I | PointGroupType::II => class_data(meta.crystal_class).settings.len(),
        PointGroupType::III => {
            let MagneticPointGroupKey::BlackWhite(bw) = meta.key else {
                unreachable!()
            };
            black_white_group(bw).settings.len()
        }
    }
}

fn schoenflies_of(meta: GroupMeta) -> String {
    match meta.group_type {
        PointGroupType::I => class_data(meta.crystal_class).schoenflies.to_string(),
        PointGroupType::II => grey_schoenflies(class_data(meta.crystal_class).schoenflies),
        PointGroupType::III => {
            let MagneticPointGroupKey::BlackWhite(bw) = meta.key else {
                unreachable!()
            };
            black_white_group(bw).schoenflies.clone()
        }
    }
}

fn class_setting_index(meta: GroupMeta, index: usize) -> Result<usize> {
    match meta.key {
        MagneticPointGroupKey::BlackWhite(bw) => black_white_class_setting(bw, index),
        _ => Ok(index),
    }
}

fn setting_unique_axis(meta: GroupMeta, index: usize) -> Result<Option<UniqueAxis>> {
    match meta.key {
        MagneticPointGroupKey::BlackWhite(bw) => Ok(black_white_setting(bw, index)?.unique_axis),
        _ => Ok(class_setting_data(meta.crystal_class, index)?.unique_axis),
    }
}

fn setting_axes(meta: GroupMeta, index: usize) -> Result<Option<LatticeAxes>> {
    match meta.key {
        MagneticPointGroupKey::BlackWhite(bw) => Ok(black_white_setting(bw, index)?.axes),
        _ => Ok(class_setting_data(meta.crystal_class, index)?.axes),
    }
}

fn setting_cartesian_ops(meta: GroupMeta, index: usize) -> Result<Vec<RawCartesianOperation>> {
    Ok(operations_at(meta, index)?
        .iter()
        .map(|op| RawCartesianOperation::magnetic(op.cartesian, op.time_reversal))
        .collect())
}

fn derived_symbols(meta: GroupMeta, index: usize) -> Result<ClassSymbols> {
    match meta.group_type {
        PointGroupType::I => class_setting_symbols(meta.crystal_class, index),
        PointGroupType::II => {
            let cs = class_setting_symbols(meta.crystal_class, index)?;
            Ok(ClassSymbols {
                short: format!("{}1'", cs.short),
                full: format!("{} 1'", cs.full),
            })
        }
        PointGroupType::III => {
            let cs = class_setting_symbols(meta.crystal_class, class_setting_index(meta, index)?)?;
            let ops = setting_cartesian_ops(meta, index)?;
            primed_symbols(&cs, meta.crystal_system, &ops)
        }
    }
}

fn setting_symbols(meta: GroupMeta, index: usize) -> Result<ClassSymbols> {
    let derived = derived_symbols(meta, index)?;
    if meta.group_type != PointGroupType::I && index == default_setting_of(meta) {
        Ok(ClassSymbols {
            short: meta.key.as_str().to_string(),
            full: derived.full,
        })
    } else {
        Ok(derived)
    }
}

fn validate_axes_criteria(
    meta: GroupMeta,
    axes: Option<LatticeAxes>,
    unique_axis: Option<UniqueAxis>,
) -> Result<()> {
    if axes.is_some() && crystal_family(meta.crystal_system) != CrystalFamily::Hexagonal {
        return Err(SymcrysError::new(
            ErrorKind::InvalidSetting,
            format!(
                "Point group {} ({}): axes applies to trigonal and hexagonal groups",
                meta.key, meta.crystal_system
            ),
        ));
    }
    if unique_axis.is_some() && meta.crystal_system != CrystalSystem::Monoclinic {
        return Err(SymcrysError::new(
            ErrorKind::InvalidSetting,
            format!(
                "Point group {} ({}): unique_axis applies to monoclinic groups",
                meta.key, meta.crystal_system
            ),
        ));
    }
    Ok(())
}

fn meets_criteria(
    meta: GroupMeta,
    index: usize,
    axes: Option<LatticeAxes>,
    unique_axis: Option<UniqueAxis>,
) -> Result<bool> {
    if let Some(ax) = axes {
        let s_ax = setting_axes(meta, index)?.unwrap_or(LatticeAxes::Hexagonal);
        if s_ax != ax {
            return Ok(false);
        }
    }
    if let Some(ua) = unique_axis
        && setting_unique_axis(meta, index)? != Some(ua)
    {
        return Ok(false);
    }
    Ok(true)
}

fn choose_setting(
    meta: GroupMeta,
    candidates: &[usize],
    axes: Option<LatticeAxes>,
    unique_axis: Option<UniqueAxis>,
    what: &str,
) -> Result<usize> {
    let mut met = Vec::new();
    for &i in candidates {
        if meets_criteria(meta, i, axes, unique_axis)? {
            met.push(i);
        }
    }
    if met.len() == 1 {
        return Ok(met[0]);
    }
    let def = default_setting_of(meta);
    if met.contains(&def) {
        return Ok(def);
    }
    Err(SymcrysError::new(
        ErrorKind::InvalidSetting,
        if met.is_empty() {
            format!("Point group {} has no setting {what}", meta.key)
        } else {
            format!(
                "Point group {}: {what} matches {} settings; pass an explicit index",
                meta.key,
                met.len()
            )
        },
    ))
}

fn key_spelling(compact: &str) -> Option<String> {
    if let Some(after_m) = compact.strip_prefix('m') {
        let (prime, after_prime) = if let Some(rest) = after_m.strip_prefix('\'') {
            ("'", rest)
        } else {
            ("", after_m)
        };
        let after_bar = after_prime.strip_prefix('-').unwrap_or(after_prime);
        if let Some(rest) = after_bar.strip_prefix('3')
            && !rest.starts_with('\'')
        {
            return Some(format!("m{prime}-3{prime}{rest}"));
        }
    }
    if compact == "1'" {
        return Some("11'".to_string());
    }
    if let Some((left, right)) = compact.split_once("1'/")
        && !right.is_empty()
    {
        let digits = left.strip_prefix('-').unwrap_or(left);
        if digits.len() == 1 && digits.as_bytes()[0].is_ascii_digit() {
            return Some(format!("{left}/{right}1'"));
        }
    }
    None
}

fn settings_named(meta: GroupMeta, text: &str) -> Result<Vec<usize>> {
    let compact_text = compact_symbol(text);
    let target = match key_spelling(&compact_text) {
        Some(sp) if sp == meta.key.as_str() => meta.key.as_str().to_string(),
        _ => compact_text,
    };
    let count = setting_count_of(meta);
    let def = default_setting_of(meta);
    let mut out = Vec::new();
    for i in 1..=count {
        if target == meta.key.as_str() && i == def {
            out.push(i);
            continue;
        }
        let s = setting_symbols(meta, i)?;
        let d = derived_symbols(meta, i)?;
        if compact_symbol(&s.short) == target
            || compact_symbol(&d.short) == target
            || compact_symbol(&s.full) == target
        {
            out.push(i);
        }
    }
    Ok(out)
}

pub(crate) fn setting_index_of(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<usize> {
    let meta = meta_of(key);
    if options.setting.is_none() && options.axes.is_none() && options.unique_axis.is_none() {
        return Ok(default_setting_of(meta));
    }
    validate_axes_criteria(meta, options.axes, options.unique_axis)?;
    let count = setting_count_of(meta);
    match &options.setting {
        None => {
            let all: Vec<usize> = (1..=count).collect();
            choose_setting(meta, &all, options.axes, options.unique_axis, "")
        }
        Some(SettingSelector::Symbol(sym)) => {
            let named = settings_named(meta, sym)?;
            if named.is_empty() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidSetting,
                    format!("Point group {key} has no setting {sym:?}"),
                ));
            }
            choose_setting(meta, &named, options.axes, options.unique_axis, sym)
        }
        Some(SettingSelector::Index(idx)) => {
            if *idx < 1 || *idx > count {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidSetting,
                    format!("Point group {key} has no setting {idx} (settings 1 to {count})"),
                ));
            }
            if !meets_criteria(meta, *idx, options.axes, options.unique_axis)? {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidSetting,
                    format!("Point group {key}: setting {idx} does not match axes/unique_axis"),
                ));
            }
            Ok(*idx)
        }
    }
}

pub(crate) fn class_setting_of(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<(PointGroupKey, usize)> {
    let meta = meta_of(key);
    let idx = setting_index_of(key, options)?;
    Ok((meta.crystal_class, class_setting_index(meta, idx)?))
}

fn build_records(
    class: PointGroupKey,
    index: usize,
    lattice: impl IntoIterator<Item = (IntMat3, bool)>,
) -> Result<Vec<RawGroupRecord>> {
    let basis = setting_basis(class, index)?;
    let basis_inverse = inverse(basis)?;
    Ok(lattice
        .into_iter()
        .map(|(matrix, time_reversal)| RawGroupRecord {
            matrix,
            cartesian: cartesian_of(matrix, basis, basis_inverse),
            time_reversal,
        })
        .collect())
}

fn build_setting_operations(meta: GroupMeta, index: usize) -> Result<Box<[RawGroupRecord]>> {
    let class_index = class_setting_index(meta, index)?;
    let matrices = setting_lattice_operations(meta.crystal_class, class_index)?;
    let records = match meta.key {
        MagneticPointGroupKey::White(_) => build_records(
            meta.crystal_class,
            class_index,
            matrices.into_iter().map(|w| (w, false)),
        ),
        MagneticPointGroupKey::Grey(_) => build_records(
            meta.crystal_class,
            class_index,
            matrices
                .iter()
                .map(|&w| (w, false))
                .chain(matrices.iter().map(|&w| (w, true))),
        ),
        MagneticPointGroupKey::BlackWhite(key) => {
            let flags = &black_white_setting(key, index)?.time_reversal;
            assert_eq!(
                matrices.len(),
                flags.len(),
                "one time-reversal flag per operation"
            );
            build_records(
                meta.crystal_class,
                class_index,
                matrices.into_iter().zip(flags.iter().copied()),
            )
        }
    };
    records.map(Vec::into_boxed_slice)
}

type CachedOperations = OnceLock<Result<Box<[RawGroupRecord]>>>;

static OPERATIONS_BY_SETTING: [OnceLock<Box<[CachedOperations]>>; MAGNETIC_POINT_GROUP_KEYS.len()] =
    [const { OnceLock::new() }; MAGNETIC_POINT_GROUP_KEYS.len()];

const fn catalogue_index(key: MagneticPointGroupKey) -> usize {
    match key {
        MagneticPointGroupKey::White(key) => key.ordinal(),
        MagneticPointGroupKey::Grey(key) => POINT_GROUP_KEYS.len() + key.ordinal(),
        MagneticPointGroupKey::BlackWhite(key) => 2 * POINT_GROUP_KEYS.len() + key.ordinal(),
    }
}

pub(crate) fn operations_raw(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<&'static [RawGroupRecord]> {
    operations_at(meta_of(key), setting_index_of(key, options)?)
}

fn operations_at(meta: GroupMeta, index: usize) -> Result<&'static [RawGroupRecord]> {
    let settings = OPERATIONS_BY_SETTING[catalogue_index(meta.key)].get_or_init(|| {
        (0..setting_count_of(meta))
            .map(|_| OnceLock::new())
            .collect()
    });
    settings[index - 1]
        .get_or_init(|| build_setting_operations(meta, index))
        .as_deref()
        .map_err(Clone::clone)
}

pub(crate) fn generators_raw(
    key: MagneticPointGroupKey,
    options: &SettingOptions,
) -> Result<Vec<RawGroupRecord>> {
    let meta = meta_of(key);
    let idx = setting_index_of(key, options)?;
    let class_index = class_setting_index(meta, idx)?;
    let matrices = setting_lattice_generators(meta.crystal_class, class_index)?;
    if let MagneticPointGroupKey::BlackWhite(_) = key {
        let operations = operations_at(meta, idx)?;
        return Ok(matrices
            .iter()
            .map(|w| {
                operations
                    .iter()
                    .find(|op| op.matrix == *w)
                    .expect("class generator in black-and-white operations")
                    .clone()
            })
            .collect());
    }
    let time_reversal = (meta.group_type == PointGroupType::II).then_some((INT_IDENTITY, true));
    build_records(
        meta.crystal_class,
        class_index,
        matrices
            .into_iter()
            .map(|w| (w, false))
            .chain(time_reversal),
    )
}

fn shubnikov_for(meta: GroupMeta) -> Result<String> {
    if meta.group_type == PointGroupType::II {
        let base = shubnikov_for(meta_of(MagneticPointGroupKey::White(meta.crystal_class)))?;
        return Ok(format!("{base}·1\u{0332}"));
    }
    let ops = operations_raw(meta.key, &SettingOptions::default())?;
    let cart: Vec<RawCartesianOperation> = ops
        .iter()
        .map(|o| RawCartesianOperation::magnetic(o.cartesian, o.time_reversal))
        .collect();
    Ok(format_shubnikov_unicode(&shubnikov_symbol(&cart)?))
}

pub(crate) fn symbol_raw(key: MagneticPointGroupKey, options: &SymbolOptions) -> Result<String> {
    let meta = meta_of(key);
    let setting_opts = SettingOptions {
        setting: options.setting.clone(),
        axes: options.axes,
        unique_axis: options.unique_axis,
    };
    let idx = setting_index_of(key, &setting_opts)?;
    let form = options.form.unwrap_or(SymbolForm::Short);
    match form {
        SymbolForm::Short => Ok(setting_symbols(meta, idx)?.short),
        SymbolForm::Full => Ok(setting_symbols(meta, idx)?.full),
        SymbolForm::Schoenflies => Ok(magnetic_schoenflies(&schoenflies_of(meta))),
        SymbolForm::Shubnikov => shubnikov_for(meta),
    }
}

pub(crate) fn class_schoenflies(key: PointGroupKey) -> &'static str {
    class_data(key).schoenflies
}

pub(crate) fn settings_raw(key: MagneticPointGroupKey) -> Result<Vec<Setting>> {
    let meta = meta_of(key);
    let count = setting_count_of(meta);
    let def = default_setting_of(meta);
    let mut out = Vec::with_capacity(count);
    for i in 1..=count {
        let syms = setting_symbols(meta, i)?;
        out.push(Setting {
            index: i,
            symbol: syms.short,
            full_symbol: syms.full,
            unique_axis: setting_unique_axis(meta, i)?,
            axes: setting_axes(meta, i)?,
            is_default: i == def,
        });
    }
    Ok(out)
}

fn has_fixed_direction(ops: &[RawCartesianOperation]) -> bool {
    #[allow(clippy::cast_precision_loss)]
    let n = ops.len() as f64;
    for i in 0..3 {
        for j in 0..3 {
            let sum: f64 = ops.iter().map(|op| op.cartesian[i][j]).sum();
            if (sum / n).abs() > EPSILON {
                return true;
            }
        }
    }
    false
}

fn laue_class_of(crystal_class: PointGroupKey) -> PointGroupKey {
    static LAUE_CACHE: OnceLock<[PointGroupKey; 32]> = OnceLock::new();
    let table = LAUE_CACHE.get_or_init(|| {
        let mut out = [PointGroupKey::PgBar1; 32];
        let inv = RawCartesianOperation::spatial(INVERSION);
        let all_class_ops: Vec<(PointGroupKey, Vec<RawCartesianOperation>)> = POINT_GROUP_KEYS
            .iter()
            .map(|&k| {
                let ops = setting_cartesian_operations(k, 1)
                    .expect("valid class ops")
                    .into_iter()
                    .map(RawCartesianOperation::spatial)
                    .collect();
                (k, ops)
            })
            .collect();

        for (idx, (k, ops)) in all_class_ops.iter().enumerate() {
            let mut with_inv = ops.clone();
            for &op in ops {
                let prod = compose(inv, op);
                if !with_inv.iter().any(|&x| operations_equal(x, prod)) {
                    with_inv.push(prod);
                }
            }
            let found = all_class_ops
                .iter()
                .find(|(_, other)| {
                    other.len() == with_inv.len()
                        && other
                            .iter()
                            .all(|&x| with_inv.iter().any(|&y| operations_equal(x, y)))
                })
                .map_or_else(|| panic!("no Laue class for {k}"), |(lk, _)| *lk);
            out[idx] = found;
        }
        out
    });
    table[crystal_class.ordinal()]
}

pub(crate) fn point_group_raw(key: MagneticPointGroupKey) -> Result<RawPointGroup> {
    let meta = meta_of(key);
    let ops = setting_cartesian_ops(meta, 1)?;
    let centrosymmetric = ops
        .iter()
        .any(|op| !op.time_reversal && matrices_equal(op.cartesian, INVERSION));
    let polar = has_fixed_direction(&ops);
    let enantiomorphic = ops.iter().all(|op| det(op.cartesian) > 0.0);
    Ok(RawPointGroup {
        key,
        group_type: meta.group_type,
        crystal_class: meta.crystal_class,
        crystal_system: meta.crystal_system,
        order: ops.len(),
        centrosymmetric,
        polar,
        enantiomorphic,
        laue_class: laue_class_of(meta.crystal_class),
    })
}

pub(crate) fn lattice_systems_raw(key: MagneticPointGroupKey) -> &'static [LatticeSystem] {
    lattice_systems_of_system(meta_of(key).crystal_system)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct OperationInvariant {
    pub det: i64,
    pub trace: i64,
    pub time_reversal: bool,
}

pub(crate) fn operation_invariants(key: MagneticPointGroupKey) -> Result<Vec<OperationInvariant>> {
    let meta = meta_of(key);
    let inv_of = |w: IntMat3, tr: bool| -> OperationInvariant {
        let d = det3_checked(w)
            .and_then(|det| i64::try_from(det).ok())
            .expect("catalogue operation determinant fits in i64");
        let t = w[0][0] + w[1][1] + w[2][2];
        OperationInvariant {
            det: d,
            trace: t,
            time_reversal: tr,
        }
    };
    match meta.group_type {
        PointGroupType::I => {
            let def = default_setting_of(meta);
            Ok(setting_lattice_operations(meta.crystal_class, def)?
                .into_iter()
                .map(|w| inv_of(w, false))
                .collect())
        }
        PointGroupType::II => {
            let mut own = operation_invariants(MagneticPointGroupKey::White(meta.crystal_class))?;
            let primed: Vec<_> = own
                .iter()
                .map(|inv| OperationInvariant {
                    time_reversal: true,
                    ..*inv
                })
                .collect();
            own.extend(primed);
            Ok(own)
        }
        PointGroupType::III => {
            let MagneticPointGroupKey::BlackWhite(bw) = key else {
                unreachable!()
            };
            let (cc, frame, tr) = black_white_default_time_reversal(bw)?;
            Ok(setting_lattice_operations(cc, frame)?
                .into_iter()
                .zip(tr)
                .map(|(w, t)| inv_of(w, t))
                .collect())
        }
    }
}

fn find_in(
    candidates: &[GroupMeta],
    symbol: &str,
    target: &str,
    options: AxesOptions,
) -> Result<Option<PointGroupInSetting<MagneticPointGroupKey>>> {
    let mut found: Vec<(GroupMeta, Vec<usize>)> = Vec::new();
    for &meta in candidates {
        let named = settings_named(meta, symbol)?;
        if !named.is_empty() {
            found.push((meta, named));
        }
    }
    if found.is_empty() {
        let mag_target = magnetic_schoenflies(target);
        for &meta in candidates {
            if magnetic_schoenflies(&schoenflies_of(meta)) == mag_target {
                let all = (1..=setting_count_of(meta)).collect();
                found.push((meta, all));
            }
        }
    }
    if found.len() > 1 {
        let names: Vec<&str> = found.iter().map(|(m, _)| m.key.as_str()).collect();
        return Err(SymcrysError::new(
            ErrorKind::InvalidKey,
            format!(
                "The symbol {symbol:?} names several point groups: {}",
                names.join(", ")
            ),
        ));
    }
    let Some((meta, named)) = found.into_iter().next() else {
        return Ok(None);
    };
    validate_axes_criteria(meta, options.axes, options.unique_axis)?;
    let setting = choose_setting(meta, &named, options.axes, options.unique_axis, symbol)?;
    Ok(Some(PointGroupInSetting {
        key: meta.key,
        setting,
    }))
}

pub(crate) fn find_raw(
    symbol: &str,
    classes_only: bool,
    options: AxesOptions,
) -> Result<Option<PointGroupInSetting<MagneticPointGroupKey>>> {
    if symbol
        .chars()
        .any(|c| matches!(c, '\u{0332}' | ':' | '·' | '\u{22C5}' | '\u{2219}'))
    {
        return Err(SymcrysError::new(
            ErrorKind::InvalidKey,
            format!(
                "find_point_group does not read Shubnikov symbols ({symbol:?}): give a Hermann–Mauguin or Schoenflies symbol"
            ),
        ));
    }

    let candidates: Vec<GroupMeta> = if classes_only {
        POINT_GROUP_KEYS
            .iter()
            .map(|&k| meta_of(MagneticPointGroupKey::White(k)))
            .collect()
    } else {
        MAGNETIC_POINT_GROUP_KEYS
            .iter()
            .map(|&k| meta_of(k))
            .collect()
    };

    // Detect Shubnikov symbols without low lines/colons/dots that clash with Hermann–Mauguin.
    let chars: Vec<char> = symbol.chars().filter(|c| !c.is_whitespace()).collect();
    let mut raw_shub = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit()
            && i + 1 < chars.len()
            && matches!(chars[i + 1], '\u{0304}' | '\u{00AF}')
        {
            raw_shub.push(c);
            raw_shub.push('\u{0305}');
            i += 2;
        } else {
            raw_shub.push(c);
            i += 1;
        }
    }

    let target = compact_symbol(symbol);
    for &meta in &candidates {
        if shubnikov_for(meta)? == raw_shub {
            let reading = find_in(&candidates, symbol, &target, AxesOptions::default())
                .ok()
                .flatten();
            if reading.map(|r| r.key) != Some(meta.key) {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!(
                        "The symbol {symbol:?} is {} in Shubnikov's notation; pass its Hermann–Mauguin or Schoenflies symbol",
                        meta.key
                    ),
                ));
            }
        }
    }

    find_in(&candidates, symbol, &target, options)
}

#[allow(dead_code)]
pub(crate) fn all_black_white_keys() -> &'static [BlackWhitePointGroupKey; 58] {
    &BLACK_WHITE_POINT_GROUP_KEYS
}

#[allow(dead_code)]
pub(crate) fn distinct_lattice_systems_count() -> usize {
    let mut set = HashSet::new();
    for c in all_classes() {
        for &ls in lattice_systems_of_system(c.crystal_system) {
            set.insert(ls);
        }
    }
    set.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_operations_are_shared_by_resolved_setting() {
        for key in MAGNETIC_POINT_GROUP_KEYS {
            let options = SettingOptions::default();
            let index = setting_index_of(key, &options).unwrap();
            let default = operations_raw(key, &options).unwrap();
            let explicit = operations_raw(key, &options.with_index(index)).unwrap();
            assert!(std::ptr::eq(default, explicit), "{key}");
        }
    }

    #[test]
    fn magnetic_catalogue_settings_preserve_exact_matrices_and_generator_flags() {
        for key in MAGNETIC_POINT_GROUP_KEYS {
            let meta = meta_of(key);
            for index in 1..=setting_count_of(meta) {
                let options = SettingOptions::default().with_index(index);
                let class_index = class_setting_index(meta, index).unwrap();
                let matrices = setting_lattice_operations(meta.crystal_class, class_index).unwrap();
                let records = operations_raw(key, &options).unwrap();
                match key {
                    MagneticPointGroupKey::White(_) => {
                        assert!(records.iter().all(|op| !op.time_reversal));
                        assert_eq!(records.len(), matrices.len());
                    }
                    MagneticPointGroupKey::Grey(_) => {
                        let (white, primed) = records.split_at(matrices.len());
                        assert_eq!(white.len(), primed.len());
                        for (w, p) in white.iter().zip(primed) {
                            assert_eq!(w.matrix, p.matrix);
                            assert!(!w.time_reversal && p.time_reversal);
                        }
                    }
                    MagneticPointGroupKey::BlackWhite(bw) => {
                        let setting = black_white_setting(bw, index).unwrap();
                        assert!(
                            records
                                .iter()
                                .map(|op| op.time_reversal)
                                .eq(setting.time_reversal.iter().copied())
                        );
                    }
                }
                assert!(
                    records
                        .iter()
                        .take(matrices.len())
                        .map(|op| op.matrix)
                        .eq(matrices)
                );
                for generator in generators_raw(key, &options).unwrap() {
                    assert!(records.iter().any(|op| op.matrix == generator.matrix
                        && op.time_reversal == generator.time_reversal));
                }
            }
        }
    }
}

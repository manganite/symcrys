//! The groups of one dimension (ITA 2016 § 2.1.3.16, p. 172): the 2 one-dimensional point groups,
//! `1` and `m` ≡ `-1`, and the 2 line groups (one-dimensional space groups), `p1` and `pm` ≡ `p-1`,
//! in the one setting each has: the point groups generated from their generators (ITA 2016
//! § 2.1.3.16), the line groups from those of the point group of their symbol, which are the
//! selected generators of D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D; and the
//! properties those operations decide.
//!
//! One dimension has one crystal family, one crystal system and one Bravais lattice, which need
//! no name (ITA 2016 § 2.1.3.16): the families have none. A line group is a group modulo the
//! lattice ℤ of the integer translations, one operation per coset, its translation in [0, 1); its
//! point group is the group of its linear parts. A line group is built from the generators of the
//! point group of its symbol, each with the translation 0, and the lattice ℤ.
//!
//! Every line of this file that names the dimension is data of the families of one dimension or
//! binds them to the generic analyses: their symmetry direction, their operations and groups,
//! their Wyckoff positions and crystal forms and the descriptions of their operations.

#![allow(clippy::used_underscore_items)]

mod cartesian;
mod symbols;

use super::affine_group::{self, AffineGroupKey, AffineSetting};
use super::point_group::{self, Holohedries, PointGroupKey, PointSetting, Properties, Requirement};
use super::{Cache, CatalogueKey, CoordinateSystems, Setting, SettingQuery, sealed, select};
use crate::analysis::descriptions::{DescriptionFamily, SettingDescriptions};
use crate::analysis::forms::{FaceOrder, FormConventions, FormFamily, FormFrame};
use crate::analysis::wyckoff::{
    Conventions, Family, Frame, Letters, PointConventions, SetOrder, Symbol, WyckoffPosition,
};
use crate::analysis::{AsymmetricUnit, CrystalForm, Inequality};
use crate::basis::Uvw;
use crate::catalogue::LineCrystalFormType;
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{Group, PointLaw};
use crate::math::{Matrix, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use crate::tolerances::{LINE_GROUP_ORDER, LINE_POINT_GROUP_ORDER};

/// A one-dimensional point group: `1` or `m` ≡ `-1` (ITA 2016 § 2.1.3.16, p. 172), in that order.
///
/// ITA calls them the one-dimensional point groups; the key is named, as
/// [`PlanePointGroup`](super::PlanePointGroup) after the plane groups, after the line groups whose
/// point groups they are, a name of the crate. A variant is named after the symbol of the group by
/// the rule of [`CrystalClass`](super::CrystalClass): `_1` for `1`, `M` for `m`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum LinePointGroup {
    /// `1`
    _1,
    /// `m`, which is `-1`: the reflection through a point.
    M,
}

/// A line group: one of the 2 one-dimensional space groups, `p1` and `pm` ≡ `p-1` (ITA 2016
/// § 2.1.3.16, p. 172), in the order of the numbers of their families in D. B. Litvin, _Magnetic
/// Space Groups_ (2007), Table 3-1D (1.1.1 and 2.1.4).
///
/// A variant is named after the symbol of the group, its lattice letter upper case (`Pm` for
/// `pm`), as the keys of the plane groups are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum LineGroup {
    /// `p1`, No. 1
    P1,
    /// `pm`, No. 2, which is `p-1`.
    Pm,
}

impl sealed::Key for LinePointGroup {}

impl sealed::Choices for LinePointGroup {
    type Choice = ();
}

impl CatalogueKey for LinePointGroup {
    const ALL: &'static [Self] = &[Self::_1, Self::M];

    fn ordinal(self) -> usize {
        self as usize
    }
}

impl sealed::Operations for LinePointGroup {
    type Operation = PointOp<1>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.key.entry().group.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.key.entry().group.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }
}

impl PointGroupKey for LinePointGroup {}

impl CoordinateSystems for LinePointGroup {
    type CoordinateSystem = ();

    /// The one conventional coordinate system of one dimension, whose symmetry direction is that
    /// of [`symmetry_directions`].
    fn coordinate_system_of(_setting: Setting<Self>) {}
}

impl point_group::Holohedries for LinePointGroup {
    type System = ();

    fn lattice_systems_of(key: Self) -> &'static [()] {
        std::slice::from_ref(&key.entry().properties.system)
    }
}

impl sealed::Key for LineGroup {}

impl sealed::Choices for LineGroup {
    type Choice = ();
}

impl CatalogueKey for LineGroup {
    const ALL: &'static [Self] = &[Self::P1, Self::Pm];

    fn ordinal(self) -> usize {
        self as usize
    }
}

impl sealed::Operations for LineGroup {
    type Operation = AffineOp<1>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.key.entry().affine.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.key.entry().affine.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }
}

impl affine_group::sealed::Affine for LineGroup {
    type PointGroup = LinePointGroup;

    fn affine_of(setting: Setting<Self>) -> &'static AffineSetting<1> {
        &setting.key.entry().affine
    }

    /// The asymmetric unit as D. B. Litvin, _Magnetic Space Groups_ (2007), Table 3-1D, prints it
    /// (convention data): `p1` 0 ≤ x ≤ 1, `pm` 0 ≤ x ≤ 1/2.
    fn asymmetric_unit_of(setting: Setting<Self>) -> AsymmetricUnit<1> {
        let (a, c) = match setting.key {
            LineGroup::P1 => (1, 1),
            LineGroup::Pm => (2, 1),
        };
        AsymmetricUnit::new(Box::new([
            Inequality {
                coefficients: [-1],
                bound: 0,
            },
            Inequality {
                coefficients: [a],
                bound: c,
            },
        ]))
    }

    /// The rules give the letters: `0` before `1/2`.
    fn wyckoff_conventions(
        _setting: Setting<Self>,
    ) -> <Self::Operation as affine_group::sealed::Operation>::Conventions {
        Conventions {
            symbol: Symbol::Oriented {
                rotation_point: false,
                directions: symmetry_directions(),
                set_order: SetOrder::Kind,
            },
            letters: Letters::Rule,
            first: Vec::new(),
        }
    }
}

impl AffineGroupKey for LineGroup {}

impl CoordinateSystems for LineGroup {
    type CoordinateSystem = ();

    /// The one conventional coordinate system of one dimension, whose symmetry direction is that
    /// of [`symmetry_directions`].
    fn coordinate_system_of(_setting: Setting<Self>) {}
}

// Convention data (GUIDE.md §3): the generators of the point groups of one dimension, none for `1`
// and the reflection x̄ through the origin for `m` (ITA 2016 § 2.1.3.16: m ≡ 1̄). A line group is
// built from the point group of its symbol and the lattice ℤ: both line groups are symmorphic,
// their selected generators besides the identity and t(1) those of the point group with the
// translation 0 (Litvin (2007), Table 3-1D: none for `p1`; (2) m 0, (m|0), for `pm`, with the
// origin on the reflection point).

/// x̄: the reflection through the origin.
const REFLECTION: [[i64; 1]; 1] = [[-1]];

/// The generators W of a point group of one dimension.
fn generators(key: LinePointGroup) -> &'static [[[i64; 1]; 1]] {
    match key {
        LinePointGroup::_1 => &[],
        LinePointGroup::M => &[REFLECTION],
    }
}

/// The point group of the symbol of a line group, whose generators it is built from with the
/// translation 0: both line groups are symmorphic with the origin on the reflection point (the
/// convention data above), so that the group with translations is built from its point group,
/// where `GUIDE.md` §4 ("Point groups first") lets a point operation become an affine one.
fn point_group_of_symbol(key: LineGroup) -> LinePointGroup {
    match key {
        LineGroup::P1 => LinePointGroup::_1,
        LineGroup::Pm => LinePointGroup::M,
    }
}

// Convention data (GUIDE.md §3): the one symmetry direction of a line, [1], the one position of a
// Hermann–Mauguin symbol of one dimension, which has no rotation point; a rule of the crate, as
// print names no symmetry direction on a line.
const DIRECTIONS: [&[Uvw<1>]; 1] = [&[Uvw([1])]];

/// The symmetry directions of the groups of one dimension, by position of the symbol: those of
/// its one conventional coordinate system, which has no type, so that they are a function of
/// their own and not a method of a kind of coordinate system as in the plane and in space.
pub(crate) fn symmetry_directions() -> &'static [&'static [Uvw<1>]] {
    &DIRECTIONS
}

/// The rule of the one crystal system of one dimension, which needs no name (ITA 2016
/// § 2.1.3.16): every group is of it.
pub(super) const ONE_SYSTEM: &[(Requirement, ())] = &[(Requirement::Always, ())];

/// What the catalogue derives for a point group of one dimension, computed on first use.
struct PointEntry {
    settings: [Setting<LinePointGroup>; 1],
    group: PointSetting<1, NonMagnetic>,
    properties: Properties<()>,
}

/// What the catalogue derives for a line group, computed on first use.
struct GroupEntry {
    settings: [Setting<LineGroup>; 1],
    affine: AffineSetting<1>,
}

static POINT_GROUPS: Cache<LinePointGroup, PointEntry> = Cache::new();
static GROUPS: Cache<LineGroup, GroupEntry> = Cache::new();
static LAUE_CLASSES: Cache<LinePointGroup, LinePointGroup> = Cache::new();
static PATTERSON: Cache<LineGroup, LineGroup> = Cache::new();
static POSITIONS: Cache<LinePointGroup, Box<[Box<[WyckoffPosition<1>]>]>> = Cache::new();
static DESCRIPTIONS: Cache<LinePointGroup, Box<[SettingDescriptions<1>]>> = Cache::new();

/// The operations of the catalogue have small entries.
const DATA: &str = "an operation of a group of one dimension has the entry ±1 and translation 0";

impl PointEntry {
    fn new(key: LinePointGroup) -> Self {
        let generators = generators(key)
            .iter()
            .map(|&w| PointOp::new(Matrix::new(w), (), NonMagnetic).expect(DATA))
            .collect();
        let group = PointSetting::generated(generators, LINE_POINT_GROUP_ORDER);
        Self {
            settings: [key.default_setting()],
            properties: Properties::of(&group, ONE_SYSTEM),
            group,
        }
    }
}

impl GroupEntry {
    fn new(key: LineGroup) -> Self {
        // (W, 0) of each generator W of the point group of the symbol: a group with translations
        // built from its point group, both line groups being symmorphic (above).
        let selected: Box<[_]> = generators(point_group_of_symbol(key))
            .iter()
            .map(|&w| AffineOp::new(Matrix::new(w), Vector::zero(), NonMagnetic).expect(DATA))
            .collect();
        Self {
            settings: [key.default_setting()],
            affine: AffineSetting::generated(
                TranslationLattice::full(),
                &[],
                &selected,
                LINE_GROUP_ORDER,
            ),
        }
    }
}

impl LinePointGroup {
    fn entry(self) -> &'static PointEntry {
        POINT_GROUPS.get(self, PointEntry::new)
    }

    /// The settings: a point group of one dimension has one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The setting, setting 1.
    pub fn default_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting numbered `number`: 1.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for any other number.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("LinePointGroup::setting", || {
            select(self.settings(), number)
        })
    }

    /// The setting `query` selects: the one its symbol names, or the default where it names
    /// several or the query has no symbol.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("LinePointGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of operations: 1 or 2.
    #[must_use]
    pub fn order(self) -> usize {
        self.entry().group.group.order()
    }

    /// Whether the group contains −I, the reflection through the origin, which is the symmetry
    /// centre of the line: `m` (ITA 2016 § 2.1.3.16, p. 172: m ≡ 1̄).
    #[must_use]
    pub fn is_centrosymmetric(self) -> bool {
        self.entry().properties.centrosymmetric
    }

    /// Whether the direction of the line is fixed by every operation: `1`, which allows a property
    /// vector along it.
    #[must_use]
    pub fn is_polar(self) -> bool {
        self.entry().properties.polar
    }

    /// Whether every operation keeps the sense of the line: `1`, whose patterns occur in two forms
    /// related by the reflection.
    #[must_use]
    pub fn is_enantiomorphic(self) -> bool {
        self.entry().properties.enantiomorphic
    }

    /// The Laue class: the group with the operations of the setting together with their products
    /// with −I, the reflection (ITA 2016 § 3.2.1.1, p. 720): `m` for both groups.
    ///
    /// # Panics
    ///
    /// Where the catalogue lacks that group, a fault of the crate's data.
    pub fn laue_class(self) -> Self {
        *LAUE_CLASSES.get(self, point_group::laue_class)
    }
}

impl LineGroup {
    fn entry(self) -> &'static GroupEntry {
        GROUPS.get(self, GroupEntry::new)
    }

    /// The settings: a line group has one.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The setting, setting 1.
    pub fn default_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting numbered `number`: 1.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for any other number.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("LineGroup::setting", || select(self.settings(), number))
    }

    /// The setting `query` selects: the one its symbol names, or the default where it names
    /// several or the query has no symbol.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("LineGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of the group, 1 or 2: the number of its family in Litvin (2007), Table 3-1D.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The Patterson symmetry: the symmorphic line group whose point group is the Laue class of
    /// the group (ITA 2016 § 2.1.3.5, p. 152), `pm` for both groups. A group is symmorphic where
    /// with each operation (W, w) it holds (W, 0).
    ///
    /// # Panics
    ///
    /// Where not exactly one symmorphic line group has the Laue class, a fault of the crate.
    pub fn patterson_symmetry(self) -> Self {
        *PATTERSON.get(self, affine_group::patterson_symmetry)
    }
}

impl Setting<LinePointGroup> {
    /// The operations of the setting as a group, for the analyses.
    pub(crate) fn group(self) -> &'static Group<PointLaw<1, NonMagnetic>> {
        &self.key.entry().group.group
    }
}

impl Family<1> for LinePointGroup {
    fn frame(_setting: Setting<Self>) -> Frame<Self, 1> {
        Frame {
            symbol: Symbol::Oriented {
                rotation_point: false,
                directions: symmetry_directions(),
                set_order: SetOrder::Directions,
            },
            derivation: None,
        }
    }

    fn conventions() -> PointConventions<Self> {
        PointConventions::new(&[], &[])
    }

    fn group(setting: Setting<Self>) -> &'static Group<PointLaw<1, NonMagnetic>> {
        setting.group()
    }

    fn cache() -> &'static Cache<Self, Box<[Box<[WyckoffPosition<1>]>]>> {
        &POSITIONS
    }
}

static FORMS: Cache<LinePointGroup, Box<[Box<[CrystalForm<1>]>]>> = Cache::new();

/// What the point groups of one dimension give the computation of their crystal forms: the
/// holohedry of their one lattice system, `m`; no convention data.
impl FormFamily<1> for LinePointGroup {
    type FormType = LineCrystalFormType;

    fn form_frame(setting: Setting<Self>) -> FormFrame<Self, 1> {
        FormFrame {
            holohedry: point_group::holohedry::<Self>(Self::lattice_systems_of(setting.key()))
                .default_setting(),
            change: None,
            order: FaceOrder::EarliestPivots,
            bravais_miller: false,
            last_axis_first: false,
        }
    }

    fn form_conventions() -> FormConventions<Self, LineCrystalFormType> {
        FormConventions::new(&[], &[], &[])
    }

    fn forms_cache() -> &'static Cache<Self, Box<[Box<[CrystalForm<1>]>]>> {
        &FORMS
    }
}

impl DescriptionFamily<1> for LinePointGroup {
    fn symmetry_directions_of(_setting: Setting<Self>) -> &'static [&'static [Uvw<1>]] {
        symmetry_directions()
    }

    fn descriptions() -> &'static Cache<Self, Box<[SettingDescriptions<1>]>> {
        &DESCRIPTIONS
    }
}

impl point_group::family::PointGroups<1> for NonMagnetic {
    type Key = LinePointGroup;
    const ORDER: usize = LINE_POINT_GROUP_ORDER;
}

impl affine_group::family::SpaceGroups<1> for NonMagnetic {
    type Key = LineGroup;
}

#[cfg(test)]
mod tests;

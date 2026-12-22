//! The 7 frieze groups: two-dimensional groups whose translations are those of a line, ℤa
//! (ITC Vol. E, 2nd ed., 2010, Part 2, pp. 32–38), in the one setting the tables print, (ab), with
//! a along x; their operations from the selected generators of Vol. E, and the properties those
//! operations decide.
//!
//! A frieze group is a group modulo the lattice ℤ×{0}: one operation per coset of the lattice
//! translations, its translation along a in [0, 1). Its coordinates along b are not taken modulo
//! anything: a frieze is no lattice along b.

mod symbols;

use super::affine_group::{self, AffineGroupKey, AffineSetting};
use super::plane::data as plane_data;
use super::{
    Cache, CatalogueKey, PlaneCrystalSystem, PlanePointGroup, Setting, SettingQuery, sealed, select,
};
use crate::analysis::AsymmetricUnit;
use crate::analysis::wyckoff::{Conventions, Letters, SetOrder, Symbol};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::FRIEZE_GROUP_ORDER;

/// One of the 7 frieze groups, the symmetry groups of patterns of the plane that repeat along one
/// direction only.
///
/// The pattern repeats along a, and along b not at all. After the lattice letter, the symbol gives
/// the rotation, the symmetry normal to a, and that normal to b: `p1m1` has mirror lines normal to
/// a, `p11m` one along a. Operations, Wyckoff positions and the asymmetric unit are asked of its
/// one setting ([`standard_setting`](Self::standard_setting)). A variant is named after the symbol,
/// its lattice letter in upper case: `P2mg`. Made from its symbol, `"p2mg".parse()`. `Ord` compares
/// the groups by their number.
///
/// # Printed source
///
/// ITC Vol. E, 2nd ed. (2010), Part 2 (pp. 32–38), the tables of the 7 groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum FriezeGroup {
    /// `p1`, No. 1
    P1,
    /// `p211`, No. 2
    P211,
    /// `p1m1`, No. 3
    P1m1,
    /// `p11m`, No. 4
    P11m,
    /// `p11g`, No. 5
    P11g,
    /// `p2mm`, No. 6
    P2mm,
    /// `p2mg`, No. 7
    P2mg,
}

impl sealed::Key for FriezeGroup {}

impl sealed::Choices for FriezeGroup {
    type Choice = ();
}

impl sealed::Operations for FriezeGroup {
    type Operation = AffineOp<2>;

    fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        setting.entry().affine.group.elements()
    }

    fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation] {
        &setting.entry().affine.generators
    }

    fn settings_of(key: Self) -> &'static [Setting<Self>] {
        key.settings()
    }

    fn change_from_standard_of(
        setting: Setting<Self>,
    ) -> &'static <Self::Operation as sealed::Changes>::Change {
        &setting.entry().affine.change
    }
}

impl affine_group::sealed::Affine for FriezeGroup {
    type PointGroup = PlanePointGroup;

    fn affine_of(setting: Setting<Self>) -> &'static AffineSetting<2> {
        &setting.entry().affine
    }

    /// The asymmetric unit Vol. E prints, its vertices in the order of the boundary.
    fn asymmetric_unit_of(setting: Setting<Self>) -> AsymmetricUnit<2> {
        AsymmetricUnit::new(super::plane::inequalities(setting.asymmetric_unit_bounds()))
            .in_boundary_order()
    }

    /// The rules of the plane groups give Vol. E's letters and first representatives.
    fn wyckoff_conventions(
        setting: Setting<Self>,
    ) -> <Self::Operation as affine_group::sealed::Operation>::Conventions {
        Conventions {
            symbol: Symbol::oriented(setting.coordinate_system(), SetOrder::Kind),
            letters: Letters::Rule,
            first: Vec::new(),
        }
    }
}

impl AffineGroupKey for FriezeGroup {}

impl CatalogueKey for FriezeGroup {
    const ALL: &'static [Self] = &[
        Self::P1,
        Self::P211,
        Self::P1m1,
        Self::P11m,
        Self::P11g,
        Self::P2mm,
        Self::P2mg,
    ];

    fn ordinal(self) -> usize {
        self as usize
    }
}

/// A selected generator (W, w) with w = (wₓ/2, 0): the frieze groups need no other translation.
/// W is a matrix of the plane point groups, whose settings the point groups of the frieze groups
/// are.
type Generator = (Matrix<i64, 2>, i64);

/// The data of a frieze group: the selected generators of Vol. E (the line "Generators selected"
/// without the identity and the lattice translation t(1) that begin it), and as convention data
/// the asymmetric unit, its inequalities `[a, b, c]` for a·x + b·y ≤ c in their printed order.
struct Data {
    generators: &'static [Generator],
    asymmetric_unit: &'static [[i64; 3]],
}

/// −x, −y: the twofold rotation about the origin.
const TWOFOLD: Generator = (plane_data::TWOFOLD, 0);
/// −x, y: the reflection in the line x = 0.
const MIRROR_X: Generator = (plane_data::MIRROR_X, 0);
/// −x + 1/2, y: the reflection in the line x = 1/4.
const MIRROR_QUARTER: Generator = (plane_data::MIRROR_X, 1);
/// x, −y: the reflection in the line y = 0.
const MIRROR_Y: Generator = (plane_data::MIRROR_Y, 0);
/// x + 1/2, −y: the glide reflection in the line y = 0.
const GLIDE_Y: Generator = (plane_data::MIRROR_Y, 1);

/// 0 ≤ x ≤ 1, as −x ≤ 0 and x ≤ 1.
const X_TO_ONE: [[i64; 3]; 2] = [[-1, 0, 0], [1, 0, 1]];

fn data(key: FriezeGroup) -> Data {
    let (generators, asymmetric_unit): (&'static [Generator], &'static [[i64; 3]]) = match key {
        FriezeGroup::P1 => (&[], &X_TO_ONE),
        FriezeGroup::P211 => (&[TWOFOLD], &[[-1, 0, 0], [2, 0, 1]]),
        FriezeGroup::P1m1 => (&[MIRROR_X], &[[-1, 0, 0], [2, 0, 1]]),
        FriezeGroup::P11m => (&[MIRROR_Y], &[[-1, 0, 0], [1, 0, 1], [0, -1, 0]]),
        FriezeGroup::P11g => (&[GLIDE_Y], &[[-1, 0, 0], [1, 0, 1], [0, -1, 0]]),
        FriezeGroup::P2mm => (&[TWOFOLD, MIRROR_X], &[[-1, 0, 0], [2, 0, 1], [0, -1, 0]]),
        FriezeGroup::P2mg => (&[TWOFOLD, MIRROR_QUARTER], &[[-1, 0, 0], [4, 0, 1]]),
    };
    Data {
        generators,
        asymmetric_unit,
    }
}

/// What a frieze group derives from its data, computed once.
struct Entry {
    settings: [Setting<FriezeGroup>; 1],
    affine: AffineSetting<2>,
}

const DATA: &str = "the selected generators of a frieze group are small exact data";

impl Entry {
    fn new(key: FriezeGroup) -> Self {
        let half = Rational::new(1, 2).expect(DATA);
        let selected: Box<[_]> = data(key)
            .generators
            .iter()
            .map(|&(w, t)| {
                let t = Rational::try_from(t)
                    .and_then(|t| t.checked_mul(half))
                    .expect(DATA);
                AffineOp::new(w, Vector::new([t, Rational::ZERO]), NonMagnetic).expect(DATA)
            })
            .collect();
        Self {
            settings: [key.standard_setting()],
            affine: AffineSetting::generated(
                FriezeGroup::lattice(),
                &[],
                &selected,
                FRIEZE_GROUP_ORDER,
            ),
        }
    }
}

static ENTRIES: Cache<FriezeGroup, Entry> = Cache::new();
static PATTERSON: Cache<FriezeGroup, FriezeGroup> = Cache::new();

impl FriezeGroup {
    fn entry(self) -> &'static Entry {
        ENTRIES.get(self, Entry::new)
    }

    /// The lattice of the translations of every frieze group: ℤa, the integer multiples of a, in
    /// the basis (a, b) of the plane.
    pub(crate) fn lattice() -> TranslationLattice<2> {
        TranslationLattice::new(&[Vector::new([1, 0])]).expect("the lattice ℤ×{0}")
    }

    /// The settings of the group: one, the standard setting, with the translations along a.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The standard setting, the only one.
    pub fn standard_setting(self) -> Setting<Self> {
        Setting {
            key: self,
            number: 1,
        }
    }

    /// The setting with a given number: 1, the only one.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for a number that no setting of the
    /// group has.
    pub fn setting(self, number: usize) -> Result<Setting<Self>> {
        crate::error::named("FriezeGroup::setting", || select(self.settings(), number))
    }

    /// The one setting of the group, for a symbol of the group, short or full, or without one.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that is not one of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("FriezeGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of the group, 1 (`p1`) to 7 (`p2mg`).
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The crystal system: rectangular with a reflection or glide reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.standard_setting().point_group().key().crystal_system()
    }

    /// The Patterson symmetry, that of the map of interatomic vectors of a structure with this
    /// group: the symmorphic group with the lattice of the group and with its Laue class as point
    /// group; `p211` for the oblique groups, `p2mm` for the rectangular ones.
    // ITC Vol. E § 1.2.5 and Table 1.2.5.1(c), p. 8. A group is symmorphic where with each
    // operation (W, w) it holds (W, 0). It panics where not exactly one symmorphic group of the
    // family has the Laue class, a fault of the data.
    pub fn patterson_symmetry(self) -> FriezeGroup {
        *PATTERSON.get(self, affine_group::patterson_symmetry)
    }
}

impl Setting<FriezeGroup> {
    fn entry(self) -> &'static Entry {
        self.key.entry()
    }

    /// The inequalities of the asymmetric unit, `[a, b, c]` for a·x + b·y ≤ c, in their printed
    /// order: convention data.
    pub(crate) fn asymmetric_unit_bounds(self) -> &'static [[i64; 3]] {
        data(self.key).asymmetric_unit
    }
}

#[cfg(test)]
mod tests {
    use super::FriezeGroup;
    use crate::catalogue::CatalogueKey;
    use crate::math::{Rational, Vector};

    #[test]
    fn every_operation_is_reduced_modulo_the_lattice_along_a_only() {
        for &g in FriezeGroup::ALL {
            for op in g.standard_setting().operations() {
                let t = op.translation_part();
                assert!(t[0] >= Rational::ZERO && t[0] < Rational::from(1), "{g:?}");
                assert_eq!(t[1], Rational::ZERO, "{g:?}");
            }
        }
        // Along b nothing is reduced: x, y + 1 is no operation of p1.
        let lattice = FriezeGroup::lattice();
        let up = Vector::new([Rational::ZERO, Rational::from(1)]);
        assert_eq!(lattice.contains(&up), Ok(false));
    }
}

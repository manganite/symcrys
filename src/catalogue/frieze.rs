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
use super::plane::PlaneCoordinateSystem;
use super::{
    Cache, CatalogueKey, CoordinateSystems, PlaneCrystalSystem, PlanePointGroup, Setting,
    SettingQuery, sealed, select,
};
use crate::analysis::AsymmetricUnit;
use crate::analysis::wyckoff::{Conventions, Letters, SetOrder, Symbol};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic};
use crate::tolerances::FRIEZE_GROUP_ORDER;

/// The 7 frieze groups, in the order and with the numbers of ITC Vol. E (2nd ed., 2010), Part 2;
/// each variant is named after the symbol of the group in the setting (ab).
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
            symbol: Symbol::Oriented {
                rotation_point: true,
                directions: setting.coordinate_system().symmetry_directions(),
                set_order: SetOrder::Kind,
            },
            letters: Letters::Rule,
            first: Vec::new(),
        }
    }
}

impl AffineGroupKey for FriezeGroup {}

impl CoordinateSystems for FriezeGroup {
    type CoordinateSystem = PlaneCoordinateSystem;

    /// That of the crystal system of the group, oblique or rectangular: ITC Vol. E (2010) Table
    /// 1.2.1.3 (p. 6) gives the restrictions on the conventional coordinate system by the crystal
    /// system of a frieze group, none for the oblique one and γ = 90° for the rectangular one,
    /// those of the oblique and the rectangular coordinate systems of the plane, and Table
    /// 1.2.4.1(b) (p. 8) the symmetry directions by the same rows: the rotation point alone for
    /// the oblique groups, after it \[10\] and \[01\] of the conventional basis (ab) for the
    /// rectangular ones.
    fn coordinate_system_of(setting: Setting<Self>) -> PlaneCoordinateSystem {
        setting
            .key()
            .crystal_system()
            .crystal_family()
            .coordinate_system()
    }
}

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
type Generator = ([[i64; 2]; 2], i64);

/// The data of a frieze group: the selected generators of Vol. E (the line "Generators selected"
/// without the identity and the lattice translation t(1) that begin it), and as convention data
/// the asymmetric unit, its inequalities `[a, b, c]` for a·x + b·y ≤ c in their printed order.
struct Data {
    generators: &'static [Generator],
    asymmetric_unit: &'static [[i64; 3]],
}

/// −x, −y: the twofold rotation about the origin.
const TWOFOLD: Generator = ([[-1, 0], [0, -1]], 0);
/// −x, y: the reflection in the line x = 0.
const MIRROR_X: Generator = ([[-1, 0], [0, 1]], 0);
/// −x + 1/2, y: the reflection in the line x = 1/4.
const MIRROR_QUARTER: Generator = ([[-1, 0], [0, 1]], 1);
/// x, −y: the reflection in the line y = 0.
const MIRROR_Y: Generator = ([[1, 0], [0, -1]], 0);
/// x + 1/2, −y: the glide reflection in the line y = 0.
const GLIDE_Y: Generator = ([[1, 0], [0, -1]], 1);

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
                AffineOp::new(
                    Matrix::new(w),
                    Vector::new([t, Rational::ZERO]),
                    NonMagnetic,
                )
                .expect(DATA)
            })
            .collect();
        Self {
            settings: [key.default_setting()],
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

    /// The settings: a frieze group has one, the setting (ab) the tables of Vol. E print.
    #[must_use]
    pub fn settings(self) -> &'static [Setting<Self>] {
        &self.entry().settings
    }

    /// The setting (ab), setting 1.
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
        crate::error::named("FriezeGroup::setting", || select(self.settings(), number))
    }

    /// The setting `query` selects: the one its symbol names, or the default where it names
    /// several or the query has no symbol.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for a symbol that names no setting of the group.
    pub fn setting_with(self, query: SettingQuery<'_, Self>) -> Result<Setting<Self>> {
        crate::error::named("FriezeGroup::setting_with", || {
            super::setting_with(self, query)
        })
    }

    /// The number of the group in Vol. E, 1 to 7.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The crystal system (Vol. E Table 1.2.1.3, p. 6), that of its point group: rectangular with
    /// a reflection or glide reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        self.default_setting().point_group().key().crystal_system()
    }

    /// The Patterson symmetry (ITC Vol. E § 1.2.5 and Table 1.2.5.1(c), p. 8): the symmorphic
    /// frieze group whose point group is the Laue class of the group, its point group with the
    /// twofold rotation added: `p211` for the oblique groups, `p2mm` for the rectangular ones. A
    /// group is symmorphic where with each operation (W, w) it holds (W, 0).
    ///
    /// # Panics
    ///
    /// Where not exactly one symmorphic frieze group has the Laue class, a fault of the crate.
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
            for op in g.default_setting().operations() {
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

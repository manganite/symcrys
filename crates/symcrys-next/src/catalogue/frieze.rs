//! The 7 frieze groups: two-dimensional groups whose translations are those of a line, ℤa
//! (ITC Vol. E, 2nd ed., 2010, Part 2, pp. 30–36), in the one setting the tables print, (ab), with
//! a along x; their operations from the selected generators of Vol. E, and the properties those
//! operations decide.
//!
//! A frieze group is a group modulo the lattice ℤ×{0}: one operation per coset of the lattice
//! translations, its translation along a in [0, 1). Its coordinates along b are not taken modulo
//! anything: a frieze is no lattice along b.

use super::{Cache, CatalogueKey, PlaneCrystalSystem, PlanePointGroup, Setting, sealed, select};
use crate::error::Result;
use crate::group::translations::TranslationLattice;
use crate::group::{AffineLaw, Group};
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
    generators: Box<[AffineOp<2>]>,
    group: Group<AffineLaw<2, NonMagnetic>>,
}

const DATA: &str = "the selected generators of a frieze group are small exact data";

impl Entry {
    fn new(key: FriezeGroup) -> Self {
        let half = Rational::new(1, 2).expect(DATA);
        let generators: Box<[AffineOp<2>]> = data(key)
            .generators
            .iter()
            .map(|&(w, t)| {
                let t = Rational::integer(t)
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
        let group = Group::from_generators(
            AffineLaw::new(FriezeGroup::lattice()),
            &generators,
            FRIEZE_GROUP_ORDER,
        )
        .expect("Vol. E's selected generators generate a frieze group modulo its lattice");
        Self {
            settings: [key.default_setting()],
            generators,
            group,
        }
    }
}

static ENTRIES: Cache<FriezeGroup, Entry> = Cache::new();
static PATTERSON: Cache<FriezeGroup, FriezeGroup> = Cache::new();

/// The distinct linear parts of operations, in the order in which they first occur.
fn linear_parts(operations: &[AffineOp<2>]) -> Vec<Matrix<i64, 2>> {
    let mut out: Vec<Matrix<i64, 2>> = Vec::new();
    for op in operations {
        if !out.contains(op.linear_part()) {
            out.push(*op.linear_part());
        }
    }
    out
}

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
            index: 1,
        }
    }

    /// The setting with the 1-based `index`: 1.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownSetting`](crate::Error::UnknownSetting) for any other index.
    pub fn setting(self, index: usize) -> Result<Setting<Self>> {
        select(self.settings(), index)
    }

    /// The number of the group in Vol. E, 1 to 7.
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// The point group: the plane point group of the geometric class of the linear parts, as
    /// Vol. E names it in the headline (1, 2, m, 2mm), without a setting: the mirror of `p11m`,
    /// x,−y, is no operation of a setting of `m` among the plane point groups. The orientation is
    /// in the operations and in the symbol of the frieze group.
    ///
    /// # Panics
    ///
    /// Where the linear parts have an order that no frieze group has, a fault of the crate.
    pub fn point_group(self) -> PlanePointGroup {
        let linear = linear_parts(self.default_setting().operations());
        let reflection = linear.iter().any(|m| m.det() == Ok(-1));
        match (linear.len(), reflection) {
            (1, _) => PlanePointGroup::_1,
            (2, false) => PlanePointGroup::_2,
            (2, true) => PlanePointGroup::M,
            (4, true) => PlanePointGroup::_2Mm,
            (order, _) => unreachable!("a frieze group has no point group of order {order}"),
        }
    }

    /// The crystal system (Vol. E Table 1.2.1.3, p. 6): rectangular with a reflection or glide
    /// reflection, oblique otherwise.
    pub fn crystal_system(self) -> PlaneCrystalSystem {
        let reflection = self
            .default_setting()
            .operations()
            .iter()
            .any(|op| op.linear_part().det() == Ok(-1));
        if reflection {
            PlaneCrystalSystem::Rectangular
        } else {
            PlaneCrystalSystem::Oblique
        }
    }

    /// The Patterson symmetry: the symmorphic frieze group whose point group is the Laue class of
    /// the group, its point group with the twofold rotation added: `p211` for the oblique groups,
    /// `p2mm` for the rectangular ones. A group is symmorphic where with each operation (W, w) it
    /// holds (W, 0).
    ///
    /// # Panics
    ///
    /// Where not exactly one symmorphic frieze group has the Laue class, a fault of the crate.
    pub fn patterson_symmetry(self) -> FriezeGroup {
        *PATTERSON.get(self, |key| {
            let mut laue = linear_parts(key.default_setting().operations());
            for m in laue.clone() {
                let negated = m.checked_neg().expect(DATA);
                if !laue.contains(&negated) {
                    laue.push(negated);
                }
            }
            // Of the frieze groups whose linear parts are the Laue class, exactly one is
            // symmorphic, whatever the order of the catalogue.
            let candidates: Vec<FriezeGroup> = FriezeGroup::ALL
                .iter()
                .copied()
                .filter(|g| {
                    let ops = g.default_setting().operations();
                    let own = linear_parts(ops);
                    let symmorphic = own.iter().all(|w| {
                        ops.iter().any(|op| {
                            op.linear_part() == w && *op.translation_part() == Vector::zero()
                        })
                    });
                    symmorphic && own.len() == laue.len() && laue.iter().all(|m| own.contains(m))
                })
                .collect();
            match candidates[..] {
                [g] => g,
                _ => unreachable!("one symmorphic frieze group per Laue class, not {candidates:?}"),
            }
        })
    }
}

impl Setting<FriezeGroup> {
    fn entry(self) -> &'static Entry {
        self.key.entry()
    }

    /// The operations, one per coset of the lattice translations ℤa, their translations along a in
    /// [0, 1), in the basis (a, b): the general position in the order of Vol. E (Part 2,
    /// pp. 30–36), which is that of ITA's rule (ITA 2016 § 1.4.3, p. 60): from the identity, each
    /// selected generator g extends the group H built so far by the cosets gH, g²H, … until a power
    /// of g lies in H.
    ///
    /// ```
    /// use symcrys_next::catalogue::FriezeGroup;
    ///
    /// let p2mg = FriezeGroup::P2mg.default_setting();
    /// let ops = p2mg.operations();
    /// // −x+1/2, y and x+1/2, −y: the reflection in x = 1/4 and the glide reflection in y = 0.
    /// assert_eq!(ops[3].translation_part().components()[0].to_string(), "1/2");
    /// assert_eq!(ops.len(), 4);
    /// ```
    #[must_use]
    pub fn operations(self) -> &'static [AffineOp<2>] {
        self.entry().group.elements()
    }

    /// The selected generators of Vol. E, in their order, without the identity and the lattice
    /// translation t(1).
    #[must_use]
    pub fn generators(self) -> &'static [AffineOp<2>] {
        &self.entry().generators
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
                assert!(
                    t[0] >= Rational::ZERO && t[0] < Rational::integer(1).unwrap(),
                    "{g:?}"
                );
                assert_eq!(t[1], Rational::ZERO, "{g:?}");
            }
        }
        // Along b nothing is reduced: x, y + 1 is no operation of p1.
        let lattice = FriezeGroup::lattice();
        let up = Vector::new([Rational::ZERO, Rational::integer(1).unwrap()]);
        assert_eq!(lattice.contains(&up), Ok(false));
    }
}

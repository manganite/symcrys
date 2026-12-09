//! The groups ITC tabulates, held as their generators per setting and computed from them on first
//! use: point groups, magnetic point groups, plane groups, plane point groups, frieze groups and
//! the point groups and line groups of one dimension;
//! besides, as convention data, what symmetry does not decide, such as the asymmetric units of the
//! plane groups.
//!
//! Each family has a key type ([`CatalogueKey`]) whose values are its groups. What the catalogue
//! derives from the data of a key (operations, properties) is computed once, on the first question
//! about that key, and handed out by reference from then on.

pub(crate) mod affine_group;
mod directions;
pub(crate) mod forms;
pub(crate) mod frieze;
pub(crate) mod line;
pub(crate) mod magnetic_point;
pub(crate) mod plane;
pub(crate) mod point;
pub(crate) mod point_group;

pub use affine_group::AffineGroupKey;
pub use forms::{
    CrystalFormType, Dimension, Eigensymmetry, FormTypes, HhlCondition, LineCrystalFormType,
    PlaneCrystalFormType,
};
pub use frieze::FriezeGroup;
pub use line::{LineGroup, LinePointGroup};
pub use magnetic_point::{BlackWhitePointGroup, MagneticPointGroup};
pub use plane::{PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
pub use point::{CrystalClass, CrystalFamily, CrystalSystem, LatticeAxes, LatticeSystem};
pub use point_group::PointGroupKey;

use crate::error::{Error, Result};
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::OnceLock;

pub(crate) mod sealed {
    use super::Setting;

    pub trait Key {}

    /// The operations of the settings of a family, held by the family.
    pub trait Operations: Sized {
        /// The operations of the family: point operations of its dimension, with time reversal
        /// where the family is magnetic, or affine operations of its dimension.
        type Operation: Copy + PartialEq + std::fmt::Debug + 'static;

        /// The operations of a setting.
        fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation];

        /// The selected generators of a setting.
        fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation];

        /// The settings of a group.
        fn settings_of(key: Self) -> &'static [Setting<Self>];
    }
}

/// The key of a group of a catalogue family: one value per group, in the order of the family.
///
/// The trait is sealed: the families are those of the crate.
pub trait CatalogueKey: sealed::Key + Copy + Eq + Hash + Debug + 'static {
    /// Every key of the family, in its order.
    const ALL: &'static [Self];

    /// The 0-based position of the key in [`ALL`](Self::ALL).
    fn ordinal(self) -> usize;
}

/// A setting of a group of a catalogue: the group placed in a coordinate system, one of those ITC
/// prints, or for a grey group one of its class (ITC Vol. D eq. (1.5.2.1), p. 110). Settings are
/// numbered from 1; setting 1 is the ITC default.
///
/// A setting is a handle: what it gives is computed once per group and handed out by reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Setting<K> {
    key: K,
    index: u8,
}

impl<K: CatalogueKey> Setting<K> {
    /// The group.
    pub fn key(self) -> K {
        self.key
    }

    /// The 1-based index of the setting.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.index)
    }

    /// Whether this is the ITC default, setting 1.
    #[must_use]
    pub fn is_default(self) -> bool {
        self.index == 1
    }
}

impl<K: CatalogueKey + sealed::Operations> Setting<K> {
    /// The operations, in the basis of the conventional coordinate system of the setting. Asked of
    /// the settings of a point group ([`PointGroupKey`]) and of a group with translations
    /// ([`AffineGroupKey`]).
    ///
    /// - **A point group** ([`PointGroupKey`]): matrices W, magnetic ones with their time
    ///   reversal. A crystal class or a plane point group generates them from its
    ///   [`generators`](Self::generators) coset by coset (ITA 2016 § 1.4.3, p. 60): ITA's order of
    ///   the general position (ITA 2016 Tables 3.2.3.1 and 3.2.3.2) for a setting ITA prints, the
    ///   order of the setting it is derived from for the others. Operation k of a white or
    ///   black-and-white group is operation k of the setting of its class
    ///   ([`class_setting`](Setting::class_setting)) with its time reversal; a grey group lists
    ///   the operations of the class, then the same ones combined with time reversal.
    /// - **A group with translations** ([`AffineGroupKey`]): operations (W, w), one per coset of
    ///   the translations of the lattice, their translations reduced modulo the lattice into
    ///   [0, 1): the general position, then for a centred group the same sequence with each
    ///   centring translation added, as ITA prints the sets "t +" (for the plane groups ITA 2016
    ///   Chapter 2.2, pp. 176–192; for the frieze groups ITC Vol. E, 2nd ed., 2010, Part 2,
    ///   pp. 32–38). The order of the general position is that of ITA's rule (ITA 2016 § 1.4.3,
    ///   p. 60): from the identity, each selected generator g extends the group H built so far by
    ///   the cosets gH, g²H, … until a power of g lies in H.
    ///
    /// ```
    /// use symcrys_next::frieze_groups::FriezeGroup;
    ///
    /// let p2mg = FriezeGroup::P2mg.default_setting();
    /// let ops = p2mg.operations();
    /// // −x+1/2, y and x+1/2, −y: the reflection in x = 1/4 and the glide reflection in y = 0.
    /// assert_eq!(ops[3].translation_part().components()[0].to_string(), "1/2");
    /// assert_eq!(ops.len(), 4);
    /// ```
    #[must_use]
    pub fn operations(self) -> &'static [K::Operation] {
        K::operations_of(self)
    }

    /// The generators, in their order. Asked of the settings of a point group
    /// ([`PointGroupKey`]) and of a group with translations ([`AffineGroupKey`]).
    ///
    /// - **A point group:** for a crystal class ITA's selected generators of the symmorphic space
    ///   group of the setting, as matrices W, or those of the setting it is derived from, in its
    ///   basis; for a plane point group those of the symmorphic plane group with a primitive
    ///   lattice of the setting (`p3m1` for `3m1`, `p31m` for `31m`), for `11m` that of the
    ///   frieze group `p11m`; for a magnetic point group those of the setting of its class, each
    ///   with the time reversal it has in the group, for a grey group followed by time reversal
    ///   `1'`.
    /// - **A group with translations:** ITA's selected generators (for the frieze groups those of
    ///   Vol. E), without the identity and the translations of the lattice; for a centred group
    ///   the centring translations first.
    #[must_use]
    pub fn generators(self) -> &'static [K::Operation] {
        K::generators_of(self)
    }
}

/// The setting with the 1-based `index` among `settings`, those of one group in their order.
pub(crate) fn select<K: CatalogueKey>(settings: &[Setting<K>], index: usize) -> Result<Setting<K>> {
    index
        .checked_sub(1)
        .and_then(|i| settings.get(i))
        .copied()
        .ok_or(Error::UnknownSetting {
            index,
            count: settings.len(),
        })
}

/// The setting among `named` (indices of settings that one symbol names) that meets a criterion:
/// the only one, or the default where several meet it; where several meet it without the default,
/// [`Error::Ambiguous`] lists them, each with `describe` (no symbol of the catalogue names such
/// settings); where none meets it, [`Error::Parse`] says what the symbol should have named,
/// `criterion`.
fn named_meeting<K: CatalogueKey>(
    settings: &[Setting<K>],
    symbol: &str,
    named: &[usize],
    meets: impl Fn(Setting<K>) -> bool,
    describe: impl Fn(Setting<K>) -> String,
    criterion: String,
) -> Result<Setting<K>> {
    let met: Vec<Setting<K>> = settings
        .iter()
        .copied()
        .filter(|s| named.contains(&s.index()) && meets(*s))
        .collect();
    match met[..] {
        [s] => Ok(s),
        [] => Err(Error::Parse {
            input: symbol.to_string(),
            expected: criterion.into(),
        }),
        _ => met
            .iter()
            .copied()
            .find(|s| s.is_default())
            .ok_or_else(|| Error::Ambiguous {
                input: symbol.to_string(),
                candidates: met.iter().map(|&s| describe(s)).collect(),
            }),
    }
}

/// The setting among `settings` that meets a criterion: the only one, or the default where it is
/// one of several.
fn meeting<K: CatalogueKey>(
    settings: &[Setting<K>],
    meets: impl Fn(Setting<K>) -> bool,
    operation: &'static str,
) -> Result<Setting<K>> {
    let met: Vec<Setting<K>> = settings.iter().copied().filter(|&s| meets(s)).collect();
    match met[..] {
        [s] => Ok(s),
        [] => Err(Error::InvalidInput {
            operation,
            reason: "the group has no such setting",
        }),
        _ => met
            .iter()
            .copied()
            .find(|s| s.is_default())
            .ok_or(Error::InvalidInput {
                operation,
                reason: "several settings meet it and none is the default; give the index",
            }),
    }
}

/// The cache of one derived quantity of a family: one slot per key, filled on the first question
/// about that key.
pub(crate) struct Cache<K, V> {
    slots: OnceLock<Box<[OnceLock<V>]>>,
    key: PhantomData<fn() -> K>,
}

impl<K: CatalogueKey, V> Cache<K, V> {
    /// An empty cache, for a `static`.
    pub(crate) const fn new() -> Self {
        Self {
            slots: OnceLock::new(),
            key: PhantomData,
        }
    }

    /// The value of `key`, computed by `init` on first use.
    pub(crate) fn get(&self, key: K, init: impl FnOnce(K) -> V) -> &V {
        let slots = self
            .slots
            .get_or_init(|| K::ALL.iter().map(|_| OnceLock::new()).collect());
        slots[key.ordinal()].get_or_init(|| init(key))
    }
}

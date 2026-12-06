//! The groups ITC tabulates, held as their generators per setting and computed from them on first
//! use: point groups, magnetic point groups, plane groups, plane point groups and frieze groups;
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
pub(crate) mod magnetic_point;
pub(crate) mod plane;
pub(crate) mod point;
pub(crate) mod point_group;

pub use forms::{CrystalFormType, Dimension, Eigensymmetry, FormTypes, PlaneCrystalFormType};
pub use frieze::FriezeGroup;
pub use magnetic_point::{BlackWhitePointGroup, MagneticPointGroup};
pub use plane::{PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
pub use point::{CrystalClass, CrystalFamily, CrystalSystem, LatticeAxes, LatticeSystem};
pub use point_group::PointGroupKey;

use crate::error::{Error, Result};
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::OnceLock;

mod sealed {
    pub trait Key {}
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

/// The setting with the 1-based `index` among `settings`, those of one group in their order.
fn select<K: CatalogueKey>(settings: &[Setting<K>], index: usize) -> Result<Setting<K>> {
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

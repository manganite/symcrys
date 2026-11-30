//! The groups ITC tabulates, held as their generators per setting and computed from them on first
//! use: point groups, magnetic point groups, plane groups, plane point groups and frieze groups.
//!
//! Each family has a key type ([`CatalogueKey`]) whose values are its groups. What the catalogue
//! derives from the data of a key (operations, properties) is computed once, on the first question
//! about that key, and handed out by reference from then on.

pub mod point;

pub use point::{CrystalClass, CrystalSystem, LatticeAxes, Setting};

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

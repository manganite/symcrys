//! The plane groups and the plane point groups, families of two dimensions: the conventions of
//! their Hermann–Mauguin symbols and their key as text.

use std::fmt;

use super::{PlaneCrystalSystem, PlaneGroup, PlanePointGroup};
use crate::catalogue::Cache;
use crate::notation::symbols::{
    AffineStyle, Conventions, OmittedOnes, PointStyle, SymbolFamily, Symbols, affine_symbols,
    point_symbols,
};

static GROUPS: Cache<PlaneGroup, Symbols> = Cache::new();
static POINT_GROUPS: Cache<PlanePointGroup, Symbols> = Cache::new();

impl PlaneCrystalSystem {
    /// The print conventions of the Hermann–Mauguin symbols of the system (ITA 2016 § 2.1.3.4,
    /// pp. 151–152). Convention data (GUIDE.md §3): a symbol begins with the rotation point; one of
    /// the square or hexagonal system whose positions after it are all `1` is its rotation (`p4`,
    /// `p6`); the short symbol of the rectangular system leaves out its `1`s (`pm` for `p1m1`).
    /// The rectangular groups whose short symbol leaves out a `1` are those without a twofold
    /// rotation: one with a twofold rotation and a reflection has a mirror or glide line normal to
    /// both directions.
    pub(crate) fn symbol_conventions(self) -> Conventions {
        Conventions {
            rotation_point: true,
            omitted: if matches!(self, Self::Square | Self::Hexagonal) {
                OmittedOnes::AfterFirst
            } else {
                OmittedOnes::None
            },
            short_mirrors: &[],
            short_without_ones: self == Self::Rectangular,
        }
    }
}

impl SymbolFamily for PlanePointGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &POINT_GROUPS
    }

    fn compute(key: Self) -> Symbols {
        point_symbols(
            key,
            key.crystal_system().symbol_conventions(),
            PointStyle {
                printed_full: false,
                distinct_short: true,
            },
        )
    }
}

impl SymbolFamily for PlaneGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &GROUPS
    }

    fn compute(key: Self) -> Symbols {
        let system = key.crystal_system();
        affine_symbols(
            key.default_setting().operations(),
            system.symmetry_directions(),
            system.symbol_conventions(),
            AffineStyle {
                letter: if key.centring_translations().is_empty() {
                    'p'
                } else {
                    'c'
                },
                glide: 'g',
                printed_full: true,
            },
        )
    }
}

impl fmt::Display for PlaneGroup {
    /// The key, the short symbol (`p2mg`, `pm`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&Self::symbols(*self).key)
    }
}

impl fmt::Display for PlanePointGroup {
    /// The key: the symbol of the default setting without the `1` that fixes the orientation
    /// (`3m` for `3m1`), as ITA 2016 Table 3.2.1.1 (p. 720) writes the groups.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&Self::symbols(*self).key)
    }
}

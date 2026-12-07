//! The frieze groups, a family of two dimensions: the conventions of their Hermann–Mauguin symbols
//! and their key as text.

use std::fmt;

use super::FriezeGroup;
use crate::catalogue::{Cache, PlaneCrystalSystem};
use crate::notation::symbols::{
    AffineStyle, Conventions, OmittedOnes, SymbolFamily, Symbols, affine_symbols,
};

static SYMBOLS: Cache<FriezeGroup, Symbols> = Cache::new();

/// Convention data (GUIDE.md §3): a frieze symbol begins with the rotation point and keeps its
/// `1`s, except the symbol of the group without symmetry, `p1` (ITC Vol. E Table 1.2.17.1, p. 22).
const CONVENTIONS: Conventions = Conventions {
    rotation_point: true,
    omitted: OmittedOnes::All,
    short_mirrors: &[],
    short_without_ones: false,
};

impl SymbolFamily for FriezeGroup {
    fn cache() -> &'static Cache<Self, Symbols> {
        &SYMBOLS
    }

    /// The symbol ITC Vol. E prints in the setting (ab), its script lattice letter 𝓅 written `p`,
    /// a glide reflection `g`, with one character for each of the directions \[10\] and \[01\]
    /// (§ 1.2.4 and Table 1.2.4.1(b), pp. 7–8): the symmetry directions of a rectangular lattice of
    /// the plane, a along x. Vol. E prints no full symbol of a frieze group.
    fn compute(key: Self) -> Symbols {
        affine_symbols(
            key.default_setting().operations(),
            PlaneCrystalSystem::Rectangular.symmetry_directions(),
            CONVENTIONS,
            AffineStyle {
                letter: 'p',
                glide: 'g',
                printed_full: false,
            },
        )
    }
}

impl fmt::Display for FriezeGroup {
    /// The symbol of the group, `p11g`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&Self::symbols(*self).key)
    }
}

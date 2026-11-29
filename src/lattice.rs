//! Crystal systems, crystal families, lattice systems, and conventional Cartesian bases.

use std::fmt;
use std::str::FromStr;

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{IDENTITY, Mat3};

/// One of the seven crystal systems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum CrystalSystem {
    /// Triclinic system.
    Triclinic,
    /// Monoclinic system.
    Monoclinic,
    /// Orthorhombic system.
    Orthorhombic,
    /// Tetragonal system.
    Tetragonal,
    /// Trigonal system.
    Trigonal,
    /// Hexagonal system.
    Hexagonal,
    /// Cubic system.
    Cubic,
}

impl CrystalSystem {
    /// Lowercase ITC name of the crystal system.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Trigonal => "trigonal",
            Self::Hexagonal => "hexagonal",
            Self::Cubic => "cubic",
        }
    }
}

impl fmt::Display for CrystalSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CrystalSystem {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "triclinic" => Ok(Self::Triclinic),
            "monoclinic" => Ok(Self::Monoclinic),
            "orthorhombic" => Ok(Self::Orthorhombic),
            "tetragonal" => Ok(Self::Tetragonal),
            "trigonal" => Ok(Self::Trigonal),
            "hexagonal" => Ok(Self::Hexagonal),
            "cubic" => Ok(Self::Cubic),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidKey,
                format!("Unknown crystal system: {s:?}"),
            )),
        }
    }
}

/// One of the six crystal families (the trigonal and hexagonal systems form the hexagonal family).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum CrystalFamily {
    /// Triclinic family.
    Triclinic,
    /// Monoclinic family.
    Monoclinic,
    /// Orthorhombic family.
    Orthorhombic,
    /// Tetragonal family.
    Tetragonal,
    /// Hexagonal family (contains trigonal and hexagonal crystal systems).
    Hexagonal,
    /// Cubic family.
    Cubic,
}

impl CrystalFamily {
    /// Lowercase ITC name of the crystal family.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Hexagonal => "hexagonal",
            Self::Cubic => "cubic",
        }
    }
}

impl fmt::Display for CrystalFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CrystalFamily {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "triclinic" => Ok(Self::Triclinic),
            "monoclinic" => Ok(Self::Monoclinic),
            "orthorhombic" => Ok(Self::Orthorhombic),
            "tetragonal" => Ok(Self::Tetragonal),
            "hexagonal" => Ok(Self::Hexagonal),
            "cubic" => Ok(Self::Cubic),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidKey,
                format!("Unknown crystal family: {s:?}"),
            )),
        }
    }
}

/// One of the seven lattice systems: lattices whose point symmetry is the same holohedry.
///
/// The hexagonal family has two lattice systems: `Hexagonal` (`hP`) and `Rhombohedral` (`hR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum LatticeSystem {
    /// Triclinic lattice system.
    Triclinic,
    /// Monoclinic lattice system.
    Monoclinic,
    /// Orthorhombic lattice system.
    Orthorhombic,
    /// Tetragonal lattice system.
    Tetragonal,
    /// Hexagonal lattice system (`hP`).
    Hexagonal,
    /// Rhombohedral lattice system (`hR`).
    Rhombohedral,
    /// Cubic lattice system.
    Cubic,
}

impl LatticeSystem {
    /// Lowercase ITC name of the lattice system.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Triclinic => "triclinic",
            Self::Monoclinic => "monoclinic",
            Self::Orthorhombic => "orthorhombic",
            Self::Tetragonal => "tetragonal",
            Self::Hexagonal => "hexagonal",
            Self::Rhombohedral => "rhombohedral",
            Self::Cubic => "cubic",
        }
    }
}

impl fmt::Display for LatticeSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for LatticeSystem {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "triclinic" => Ok(Self::Triclinic),
            "monoclinic" => Ok(Self::Monoclinic),
            "orthorhombic" => Ok(Self::Orthorhombic),
            "tetragonal" => Ok(Self::Tetragonal),
            "hexagonal" => Ok(Self::Hexagonal),
            "rhombohedral" => Ok(Self::Rhombohedral),
            "cubic" => Ok(Self::Cubic),
            _ => Err(SymcrysError::new(
                ErrorKind::InvalidKey,
                format!("Unknown lattice system: {s:?}"),
            )),
        }
    }
}

/// Crystal family of a crystal system: trigonal and hexagonal both belong to [`CrystalFamily::Hexagonal`].
#[must_use]
pub const fn crystal_family(system: CrystalSystem) -> CrystalFamily {
    match system {
        CrystalSystem::Triclinic => CrystalFamily::Triclinic,
        CrystalSystem::Monoclinic => CrystalFamily::Monoclinic,
        CrystalSystem::Orthorhombic => CrystalFamily::Orthorhombic,
        CrystalSystem::Tetragonal => CrystalFamily::Tetragonal,
        CrystalSystem::Trigonal | CrystalSystem::Hexagonal => CrystalFamily::Hexagonal,
        CrystalSystem::Cubic => CrystalFamily::Cubic,
    }
}

/// Lattice systems on which the point groups of `system` act (ITA § 1.3.4.4.2).
#[must_use]
#[allow(dead_code)]
pub(crate) const fn lattice_systems_of_system(system: CrystalSystem) -> &'static [LatticeSystem] {
    match system {
        CrystalSystem::Triclinic => &[LatticeSystem::Triclinic],
        CrystalSystem::Monoclinic => &[LatticeSystem::Monoclinic],
        CrystalSystem::Orthorhombic => &[LatticeSystem::Orthorhombic],
        CrystalSystem::Tetragonal => &[LatticeSystem::Tetragonal],
        CrystalSystem::Trigonal => &[LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral],
        CrystalSystem::Hexagonal => &[LatticeSystem::Hexagonal],
        CrystalSystem::Cubic => &[LatticeSystem::Cubic],
    }
}

/// Crystal families whose cell angles are fixed, so their lattice basis is fixed up to edge lengths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub(crate) enum FixedAngleFamily {
    Orthorhombic,
    Tetragonal,
    Hexagonal,
    Cubic,
}

const HEXAGONAL_BASIS: Mat3 = [
    [1.0, -0.5, 0.0],
    [0.0, 0.866_025_403_784_438_6, 0.0],
    [0.0, 0.0, 1.0],
];

/// Conventional basis vectors `a, b, c` as the **columns** of a Cartesian matrix with unit edge
/// lengths (`x || a`, `z || c`, `y = z × x`).
#[must_use]
#[allow(dead_code)]
pub(crate) const fn family_basis(family: FixedAngleFamily) -> Mat3 {
    match family {
        FixedAngleFamily::Hexagonal => HEXAGONAL_BASIS,
        FixedAngleFamily::Orthorhombic | FixedAngleFamily::Tetragonal | FixedAngleFamily::Cubic => {
            IDENTITY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigonal_maps_to_hexagonal_family_and_both_lattice_systems() {
        assert_eq!(
            crystal_family(CrystalSystem::Trigonal),
            CrystalFamily::Hexagonal
        );
        assert_eq!(
            lattice_systems_of_system(CrystalSystem::Trigonal),
            &[LatticeSystem::Hexagonal, LatticeSystem::Rhombohedral]
        );
    }
}

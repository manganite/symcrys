//! Vocabulary of the 47 crystal form types (ITA Table 3.2.1.3).

use std::fmt;
use std::str::FromStr;

use crate::error::{ErrorKind, SymcrysError};

/// Key of one of the 47 crystallographic crystal form types (ITA Table 3.2.1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum CrystalFormTypeKey {
    /// Pedion or monohedron (`1` face, `∞m`).
    Pedion,
    /// Pinacoid or parallelohedron (`2` faces, `∞/mm`).
    Pinacoid,
    /// Sphenoid, dome, or dihedron (`2` faces, `mm2`).
    Sphenoid,
    /// Rhombic disphenoid or rhombic tetrahedron (`4` faces, `222`).
    RhombicDisphenoid,
    /// Rhombic pyramid (`4` faces, `mm2`).
    RhombicPyramid,
    /// Rhombic prism (`4` faces, `mmm`).
    RhombicPrism,
    /// Rhombic dipyramid (`8` faces, `mmm`).
    RhombicDipyramid,
    /// Tetragonal pyramid (`4` faces, `4mm`).
    TetragonalPyramid,
    /// Tetragonal disphenoid or tetragonal tetrahedron (`4` faces, `-42m`).
    TetragonalDisphenoid,
    /// Tetragonal prism (`4` faces, `4/mmm`).
    TetragonalPrism,
    /// Tetragonal trapezohedron (`8` faces, `422`).
    TetragonalTrapezohedron,
    /// Ditetragonal pyramid (`8` faces, `4mm`).
    DitetragonalPyramid,
    /// Tetragonal scalenohedron (`8` faces, `-42m`).
    TetragonalScalenohedron,
    /// Tetragonal dipyramid (`8` faces, `4/mmm`).
    TetragonalDipyramid,
    /// Ditetragonal prism (`8` faces, `4/mmm`).
    DitetragonalPrism,
    /// Ditetragonal dipyramid (`16` faces, `4/mmm`).
    DitetragonalDipyramid,
    /// Trigonal pyramid (`3` faces, `3m`).
    TrigonalPyramid,
    /// Trigonal prism (`3` faces, `-62m`).
    TrigonalPrism,
    /// Trigonal trapezohedron (`6` faces, `32`).
    TrigonalTrapezohedron,
    /// Ditrigonal pyramid (`6` faces, `3m`).
    DitrigonalPyramid,
    /// Rhombohedron (`6` faces, `-3m`).
    Rhombohedron,
    /// Ditrigonal prism (`6` faces, `-62m`).
    DitrigonalPrism,
    /// Hexagonal pyramid (`6` faces, `6mm`).
    HexagonalPyramid,
    /// Trigonal dipyramid (`6` faces, `-62m`).
    TrigonalDipyramid,
    /// Hexagonal prism (`6` faces, `6/mmm`).
    HexagonalPrism,
    /// Ditrigonal scalenohedron or hexagonal scalenohedron (`12` faces, `-3m`).
    DitrigonalScalenohedron,
    /// Hexagonal trapezohedron (`12` faces, `622`).
    HexagonalTrapezohedron,
    /// Dihexagonal pyramid (`12` faces, `6mm`).
    DihexagonalPyramid,
    /// Ditrigonal dipyramid (`12` faces, `-62m`).
    DitrigonalDipyramid,
    /// Dihexagonal prism (`12` faces, `6/mmm`).
    DihexagonalPrism,
    /// Hexagonal dipyramid (`12` faces, `6/mmm`).
    HexagonalDipyramid,
    /// Dihexagonal dipyramid (`24` faces, `6/mmm`).
    DihexagonalDipyramid,
    /// Tetrahedron (`4` faces, `-43m`).
    Tetrahedron,
    /// Cube or hexahedron (`6` faces, `m-3m`).
    Cube,
    /// Octahedron (`8` faces, `m-3m`).
    Octahedron,
    /// Pentagon-tritetrahedron or tetartoid (`12` faces, `23`).
    PentagonTritetrahedron,
    /// Pentagon-dodecahedron or pyritohedron (`12` faces, `m-3`).
    PentagonDodecahedron,
    /// Tetragon-tritetrahedron or deltoid-dodecahedron (`12` faces, `-43m`).
    TetragonTritetrahedron,
    /// Trigon-tritetrahedron or tristetrahedron (`12` faces, `-43m`).
    TrigonTritetrahedron,
    /// Rhomb-dodecahedron (`12` faces, `m-3m`).
    RhombDodecahedron,
    /// Didodecahedron or dyakisdodecahedron (`24` faces, `m-3`).
    Didodecahedron,
    /// Trigon-trioctahedron or trisoctahedron (`24` faces, `m-3m`).
    TrigonTrioctahedron,
    /// Tetragon-trioctahedron or deltoid-icositetrahedron (`24` faces, `m-3m`).
    TetragonTrioctahedron,
    /// Pentagon-trioctahedron or gyroid (`24` faces, `432`).
    PentagonTrioctahedron,
    /// Hexatetrahedron or hexakistetrahedron (`24` faces, `-43m`).
    Hexatetrahedron,
    /// Tetrahexahedron or tetrakishexahedron (`24` faces, `m-3m`).
    Tetrahexahedron,
    /// Hexaoctahedron or hexakisoctahedron (`48` faces, `m-3m`).
    Hexaoctahedron,
}

/// All 47 crystal form type keys in ITA Table 3.2.1.3 order.
pub const CRYSTAL_FORM_TYPE_KEYS: [CrystalFormTypeKey; 47] = [
    CrystalFormTypeKey::Pedion,
    CrystalFormTypeKey::Pinacoid,
    CrystalFormTypeKey::Sphenoid,
    CrystalFormTypeKey::RhombicDisphenoid,
    CrystalFormTypeKey::RhombicPyramid,
    CrystalFormTypeKey::RhombicPrism,
    CrystalFormTypeKey::RhombicDipyramid,
    CrystalFormTypeKey::TetragonalPyramid,
    CrystalFormTypeKey::TetragonalDisphenoid,
    CrystalFormTypeKey::TetragonalPrism,
    CrystalFormTypeKey::TetragonalTrapezohedron,
    CrystalFormTypeKey::DitetragonalPyramid,
    CrystalFormTypeKey::TetragonalScalenohedron,
    CrystalFormTypeKey::TetragonalDipyramid,
    CrystalFormTypeKey::DitetragonalPrism,
    CrystalFormTypeKey::DitetragonalDipyramid,
    CrystalFormTypeKey::TrigonalPyramid,
    CrystalFormTypeKey::TrigonalPrism,
    CrystalFormTypeKey::TrigonalTrapezohedron,
    CrystalFormTypeKey::DitrigonalPyramid,
    CrystalFormTypeKey::Rhombohedron,
    CrystalFormTypeKey::DitrigonalPrism,
    CrystalFormTypeKey::HexagonalPyramid,
    CrystalFormTypeKey::TrigonalDipyramid,
    CrystalFormTypeKey::HexagonalPrism,
    CrystalFormTypeKey::DitrigonalScalenohedron,
    CrystalFormTypeKey::HexagonalTrapezohedron,
    CrystalFormTypeKey::DihexagonalPyramid,
    CrystalFormTypeKey::DitrigonalDipyramid,
    CrystalFormTypeKey::DihexagonalPrism,
    CrystalFormTypeKey::HexagonalDipyramid,
    CrystalFormTypeKey::DihexagonalDipyramid,
    CrystalFormTypeKey::Tetrahedron,
    CrystalFormTypeKey::Cube,
    CrystalFormTypeKey::Octahedron,
    CrystalFormTypeKey::PentagonTritetrahedron,
    CrystalFormTypeKey::PentagonDodecahedron,
    CrystalFormTypeKey::TetragonTritetrahedron,
    CrystalFormTypeKey::TrigonTritetrahedron,
    CrystalFormTypeKey::RhombDodecahedron,
    CrystalFormTypeKey::Didodecahedron,
    CrystalFormTypeKey::TrigonTrioctahedron,
    CrystalFormTypeKey::TetragonTrioctahedron,
    CrystalFormTypeKey::PentagonTrioctahedron,
    CrystalFormTypeKey::Hexatetrahedron,
    CrystalFormTypeKey::Tetrahexahedron,
    CrystalFormTypeKey::Hexaoctahedron,
];

impl CrystalFormTypeKey {
    /// Canonical kebab-case key string (e.g. `"tetragonal-prism"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pedion => "pedion",
            Self::Pinacoid => "pinacoid",
            Self::Sphenoid => "sphenoid",
            Self::RhombicDisphenoid => "rhombic-disphenoid",
            Self::RhombicPyramid => "rhombic-pyramid",
            Self::RhombicPrism => "rhombic-prism",
            Self::RhombicDipyramid => "rhombic-dipyramid",
            Self::TetragonalPyramid => "tetragonal-pyramid",
            Self::TetragonalDisphenoid => "tetragonal-disphenoid",
            Self::TetragonalPrism => "tetragonal-prism",
            Self::TetragonalTrapezohedron => "tetragonal-trapezohedron",
            Self::DitetragonalPyramid => "ditetragonal-pyramid",
            Self::TetragonalScalenohedron => "tetragonal-scalenohedron",
            Self::TetragonalDipyramid => "tetragonal-dipyramid",
            Self::DitetragonalPrism => "ditetragonal-prism",
            Self::DitetragonalDipyramid => "ditetragonal-dipyramid",
            Self::TrigonalPyramid => "trigonal-pyramid",
            Self::TrigonalPrism => "trigonal-prism",
            Self::TrigonalTrapezohedron => "trigonal-trapezohedron",
            Self::DitrigonalPyramid => "ditrigonal-pyramid",
            Self::Rhombohedron => "rhombohedron",
            Self::DitrigonalPrism => "ditrigonal-prism",
            Self::HexagonalPyramid => "hexagonal-pyramid",
            Self::TrigonalDipyramid => "trigonal-dipyramid",
            Self::HexagonalPrism => "hexagonal-prism",
            Self::DitrigonalScalenohedron => "ditrigonal-scalenohedron",
            Self::HexagonalTrapezohedron => "hexagonal-trapezohedron",
            Self::DihexagonalPyramid => "dihexagonal-pyramid",
            Self::DitrigonalDipyramid => "ditrigonal-dipyramid",
            Self::DihexagonalPrism => "dihexagonal-prism",
            Self::HexagonalDipyramid => "hexagonal-dipyramid",
            Self::DihexagonalDipyramid => "dihexagonal-dipyramid",
            Self::Tetrahedron => "tetrahedron",
            Self::Cube => "cube",
            Self::Octahedron => "octahedron",
            Self::PentagonTritetrahedron => "pentagon-tritetrahedron",
            Self::PentagonDodecahedron => "pentagon-dodecahedron",
            Self::TetragonTritetrahedron => "tetragon-tritetrahedron",
            Self::TrigonTritetrahedron => "trigon-tritetrahedron",
            Self::RhombDodecahedron => "rhomb-dodecahedron",
            Self::Didodecahedron => "didodecahedron",
            Self::TrigonTrioctahedron => "trigon-trioctahedron",
            Self::TetragonTrioctahedron => "tetragon-trioctahedron",
            Self::PentagonTrioctahedron => "pentagon-trioctahedron",
            Self::Hexatetrahedron => "hexatetrahedron",
            Self::Tetrahexahedron => "tetrahexahedron",
            Self::Hexaoctahedron => "hexaoctahedron",
        }
    }

    /// 0-based index in [`CRYSTAL_FORM_TYPE_KEYS`] and [`CRYSTAL_FORM_TYPES`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        self as usize
    }
}

impl fmt::Display for CrystalFormTypeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CrystalFormTypeKey {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        CRYSTAL_FORM_TYPE_KEYS
            .iter()
            .copied()
            .find(|k| k.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!("Unknown crystal form type key: {s:?}"),
                )
            })
    }
}

/// Metadata of one kind of crystal form (ITA Table 3.2.1.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CrystalFormType {
    /// Usual English names of the form (e.g. `"Tetragonal prism"`).
    pub name: &'static str,
    /// Number of faces.
    pub faces: usize,
    /// Eigensymmetry symbol (e.g. `"4/mmm"`, `"∞m"`, `"∞/mm"`).
    pub eigensymmetry: &'static str,
}

/// All 47 crystal form types in ITA Table 3.2.1.3 order, indexed by [`CrystalFormTypeKey::ordinal`].
pub const CRYSTAL_FORM_TYPES: [CrystalFormType; 47] = [
    CrystalFormType {
        name: "Pedion or monohedron",
        faces: 1,
        eigensymmetry: "∞m",
    },
    CrystalFormType {
        name: "Pinacoid or parallelohedron",
        faces: 2,
        eigensymmetry: "∞/mm",
    },
    CrystalFormType {
        name: "Sphenoid, dome, or dihedron",
        faces: 2,
        eigensymmetry: "mm2",
    },
    CrystalFormType {
        name: "Rhombic disphenoid or rhombic tetrahedron",
        faces: 4,
        eigensymmetry: "222",
    },
    CrystalFormType {
        name: "Rhombic pyramid",
        faces: 4,
        eigensymmetry: "mm2",
    },
    CrystalFormType {
        name: "Rhombic prism",
        faces: 4,
        eigensymmetry: "mmm",
    },
    CrystalFormType {
        name: "Rhombic dipyramid",
        faces: 8,
        eigensymmetry: "mmm",
    },
    CrystalFormType {
        name: "Tetragonal pyramid",
        faces: 4,
        eigensymmetry: "4mm",
    },
    CrystalFormType {
        name: "Tetragonal disphenoid or tetragonal tetrahedron",
        faces: 4,
        eigensymmetry: "-42m",
    },
    CrystalFormType {
        name: "Tetragonal prism",
        faces: 4,
        eigensymmetry: "4/mmm",
    },
    CrystalFormType {
        name: "Tetragonal trapezohedron",
        faces: 8,
        eigensymmetry: "422",
    },
    CrystalFormType {
        name: "Ditetragonal pyramid",
        faces: 8,
        eigensymmetry: "4mm",
    },
    CrystalFormType {
        name: "Tetragonal scalenohedron",
        faces: 8,
        eigensymmetry: "-42m",
    },
    CrystalFormType {
        name: "Tetragonal dipyramid",
        faces: 8,
        eigensymmetry: "4/mmm",
    },
    CrystalFormType {
        name: "Ditetragonal prism",
        faces: 8,
        eigensymmetry: "4/mmm",
    },
    CrystalFormType {
        name: "Ditetragonal dipyramid",
        faces: 16,
        eigensymmetry: "4/mmm",
    },
    CrystalFormType {
        name: "Trigonal pyramid",
        faces: 3,
        eigensymmetry: "3m",
    },
    CrystalFormType {
        name: "Trigonal prism",
        faces: 3,
        eigensymmetry: "-62m",
    },
    CrystalFormType {
        name: "Trigonal trapezohedron",
        faces: 6,
        eigensymmetry: "32",
    },
    CrystalFormType {
        name: "Ditrigonal pyramid",
        faces: 6,
        eigensymmetry: "3m",
    },
    CrystalFormType {
        name: "Rhombohedron",
        faces: 6,
        eigensymmetry: "-3m",
    },
    CrystalFormType {
        name: "Ditrigonal prism",
        faces: 6,
        eigensymmetry: "-62m",
    },
    CrystalFormType {
        name: "Hexagonal pyramid",
        faces: 6,
        eigensymmetry: "6mm",
    },
    CrystalFormType {
        name: "Trigonal dipyramid",
        faces: 6,
        eigensymmetry: "-62m",
    },
    CrystalFormType {
        name: "Hexagonal prism",
        faces: 6,
        eigensymmetry: "6/mmm",
    },
    CrystalFormType {
        name: "Ditrigonal scalenohedron or hexagonal scalenohedron",
        faces: 12,
        eigensymmetry: "-3m",
    },
    CrystalFormType {
        name: "Hexagonal trapezohedron",
        faces: 12,
        eigensymmetry: "622",
    },
    CrystalFormType {
        name: "Dihexagonal pyramid",
        faces: 12,
        eigensymmetry: "6mm",
    },
    CrystalFormType {
        name: "Ditrigonal dipyramid",
        faces: 12,
        eigensymmetry: "-62m",
    },
    CrystalFormType {
        name: "Dihexagonal prism",
        faces: 12,
        eigensymmetry: "6/mmm",
    },
    CrystalFormType {
        name: "Hexagonal dipyramid",
        faces: 12,
        eigensymmetry: "6/mmm",
    },
    CrystalFormType {
        name: "Dihexagonal dipyramid",
        faces: 24,
        eigensymmetry: "6/mmm",
    },
    CrystalFormType {
        name: "Tetrahedron",
        faces: 4,
        eigensymmetry: "-43m",
    },
    CrystalFormType {
        name: "Cube or hexahedron",
        faces: 6,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Octahedron",
        faces: 8,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Pentagon-tritetrahedron or tetartoid or tetrahedral pentagon-dodecahedron",
        faces: 12,
        eigensymmetry: "23",
    },
    CrystalFormType {
        name: "Pentagon-dodecahedron or dihexahedron or pyritohedron",
        faces: 12,
        eigensymmetry: "m-3",
    },
    CrystalFormType {
        name: "Tetragon-tritetrahedron or deltohedron or deltoid-dodecahedron",
        faces: 12,
        eigensymmetry: "-43m",
    },
    CrystalFormType {
        name: "Trigon-tritetrahedron or tristetrahedron",
        faces: 12,
        eigensymmetry: "-43m",
    },
    CrystalFormType {
        name: "Rhomb-dodecahedron",
        faces: 12,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Didodecahedron or diploid or dyakisdodecahedron",
        faces: 24,
        eigensymmetry: "m-3",
    },
    CrystalFormType {
        name: "Trigon-trioctahedron or trisoctahedron",
        faces: 24,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Tetragon-trioctahedron or trapezohedron or deltoid-icositetrahedron",
        faces: 24,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Pentagon-trioctahedron or gyroid",
        faces: 24,
        eigensymmetry: "432",
    },
    CrystalFormType {
        name: "Hexatetrahedron or hexakistetrahedron",
        faces: 24,
        eigensymmetry: "-43m",
    },
    CrystalFormType {
        name: "Tetrahexahedron or tetrakishexahedron",
        faces: 24,
        eigensymmetry: "m-3m",
    },
    CrystalFormType {
        name: "Hexaoctahedron or hexakisoctahedron",
        faces: 48,
        eigensymmetry: "m-3m",
    },
];

/// Returns the [`CrystalFormType`] metadata for `key`.
#[must_use]
pub const fn crystal_form_type(key: CrystalFormTypeKey) -> CrystalFormType {
    CRYSTAL_FORM_TYPES[key.ordinal()]
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FormDistinction {
    pub mirror_axis: Option<usize>,
    pub condition: Option<&'static str>,
}

pub(crate) fn form_distinction(key: CrystalFormTypeKey) -> FormDistinction {
    match key {
        CrystalFormTypeKey::DitetragonalPrism | CrystalFormTypeKey::Tetrahexahedron => {
            FormDistinction {
                mirror_axis: Some(4),
                condition: None,
            }
        }
        CrystalFormTypeKey::TetragonalDipyramid | CrystalFormTypeKey::HexagonalDipyramid => {
            FormDistinction {
                mirror_axis: Some(2),
                condition: None,
            }
        }
        CrystalFormTypeKey::DitrigonalPrism => FormDistinction {
            mirror_axis: Some(3),
            condition: None,
        },
        CrystalFormTypeKey::TrigonalDipyramid => FormDistinction {
            mirror_axis: Some(1),
            condition: None,
        },
        CrystalFormTypeKey::DihexagonalPrism => FormDistinction {
            mirror_axis: Some(6),
            condition: None,
        },
        CrystalFormTypeKey::TrigonTrioctahedron => FormDistinction {
            mirror_axis: Some(2),
            condition: Some("|h|>|l|"),
        },
        CrystalFormTypeKey::TetragonTrioctahedron => FormDistinction {
            mirror_axis: Some(2),
            condition: Some("|h|<|l|"),
        },
        CrystalFormTypeKey::TrigonTritetrahedron => FormDistinction {
            mirror_axis: None,
            condition: Some("|h|<|l|"),
        },
        CrystalFormTypeKey::TetragonTritetrahedron => FormDistinction {
            mirror_axis: None,
            condition: Some("|h|>|l|"),
        },
        _ => FormDistinction {
            mirror_axis: None,
            condition: None,
        },
    }
}

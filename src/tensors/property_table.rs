//! Named tensor properties (4 time-even crystal-class properties and 4 time-odd magnetic
//! properties).

use std::fmt;
use std::str::FromStr;

use crate::error::{ErrorKind, SymcrysError};
use crate::tensors::tensor_form::{IntrinsicSymmetry, RawTensorSpec, TensorKind, TimeParity};

/// Named tensor property valid for the 32 crystal classes (time-even tensors only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TensorPropertyName {
    /// Spontaneous polarization (`rank 1`, polar, time-even).
    Pyroelectric,
    /// Ferroaxial order (`rank 1`, axial, time-even).
    Ferroaxial,
    /// Piezoelectric effect and second-harmonic generation (`rank 3`, polar, `symmetric-last-pair`).
    Piezoelectric,
    /// Optical activity / gyration (`rank 2`, axial, `symmetric-first-pair`).
    Gyrotropic,
}

/// All 4 crystallographic (time-even) tensor property names in canonical order.
pub const TENSOR_PROPERTY_NAMES: [TensorPropertyName; 4] = [
    TensorPropertyName::Pyroelectric,
    TensorPropertyName::Ferroaxial,
    TensorPropertyName::Piezoelectric,
    TensorPropertyName::Gyrotropic,
];

impl TensorPropertyName {
    /// Lowercase property name string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pyroelectric => "pyroelectric",
            Self::Ferroaxial => "ferroaxial",
            Self::Piezoelectric => "piezoelectric",
            Self::Gyrotropic => "gyrotropic",
        }
    }

    /// 0-based index in [`TENSOR_PROPERTY_NAMES`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        self as usize
    }
}

impl fmt::Display for TensorPropertyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TensorPropertyName {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        TENSOR_PROPERTY_NAMES
            .iter()
            .copied()
            .find(|p| p.as_str() == s)
            .ok_or_else(|| {
                if MagneticTensorPropertyName::from_str(s).is_ok() {
                    SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!("{s:?} is a time-odd magnetic property; use symcrys::magnetic"),
                    )
                } else {
                    SymcrysError::new(
                        ErrorKind::InvalidKey,
                        format!("Unknown tensor property: {s:?}"),
                    )
                }
            })
    }
}

/// Named tensor property valid for the 122 magnetic point groups (time-even and time-odd).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum MagneticTensorPropertyName {
    /// Spontaneous polarization (`rank 1`, polar, time-even).
    Pyroelectric,
    /// Ferroaxial order (`rank 1`, axial, time-even).
    Ferroaxial,
    /// Piezoelectric effect (`rank 3`, polar, `symmetric-last-pair`, time-even).
    Piezoelectric,
    /// Optical activity / gyration (`rank 2`, axial, `symmetric-first-pair`, time-even).
    Gyrotropic,
    /// Spontaneous magnetization (`rank 1`, axial, time-odd).
    Ferromagnetic,
    /// Spontaneous toroidal moment (`rank 1`, polar, time-odd).
    Ferrotoroidic,
    /// Linear magnetoelectric effect (`rank 2`, axial, time-odd).
    Magnetoelectric,
    /// Piezomagnetic effect (`rank 3`, axial, `symmetric-last-pair`, time-odd).
    Piezomagnetic,
}

/// All 8 magnetic tensor property names (4 time-even followed by 4 time-odd).
pub const MAGNETIC_TENSOR_PROPERTY_NAMES: [MagneticTensorPropertyName; 8] = [
    MagneticTensorPropertyName::Pyroelectric,
    MagneticTensorPropertyName::Ferroaxial,
    MagneticTensorPropertyName::Piezoelectric,
    MagneticTensorPropertyName::Gyrotropic,
    MagneticTensorPropertyName::Ferromagnetic,
    MagneticTensorPropertyName::Ferrotoroidic,
    MagneticTensorPropertyName::Magnetoelectric,
    MagneticTensorPropertyName::Piezomagnetic,
];

impl MagneticTensorPropertyName {
    /// Lowercase property name string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pyroelectric => "pyroelectric",
            Self::Ferroaxial => "ferroaxial",
            Self::Piezoelectric => "piezoelectric",
            Self::Gyrotropic => "gyrotropic",
            Self::Ferromagnetic => "ferromagnetic",
            Self::Ferrotoroidic => "ferrotoroidic",
            Self::Magnetoelectric => "magnetoelectric",
            Self::Piezomagnetic => "piezomagnetic",
        }
    }

    /// 0-based index in [`MAGNETIC_TENSOR_PROPERTY_NAMES`].
    #[must_use]
    pub const fn ordinal(self) -> usize {
        self as usize
    }

    pub(crate) const fn raw_spec(self) -> RawTensorSpec {
        match self {
            Self::Pyroelectric => RawTensorSpec {
                rank: 1,
                kind: TensorKind::Polar,
                time_parity: TimeParity::Even,
                intrinsic: IntrinsicSymmetry::None,
            },
            Self::Ferroaxial => RawTensorSpec {
                rank: 1,
                kind: TensorKind::Axial,
                time_parity: TimeParity::Even,
                intrinsic: IntrinsicSymmetry::None,
            },
            Self::Piezoelectric => RawTensorSpec {
                rank: 3,
                kind: TensorKind::Polar,
                time_parity: TimeParity::Even,
                intrinsic: IntrinsicSymmetry::SymmetricLastPair,
            },
            Self::Gyrotropic => RawTensorSpec {
                rank: 2,
                kind: TensorKind::Axial,
                time_parity: TimeParity::Even,
                intrinsic: IntrinsicSymmetry::SymmetricFirstPair,
            },
            Self::Ferromagnetic => RawTensorSpec {
                rank: 1,
                kind: TensorKind::Axial,
                time_parity: TimeParity::Odd,
                intrinsic: IntrinsicSymmetry::None,
            },
            Self::Ferrotoroidic => RawTensorSpec {
                rank: 1,
                kind: TensorKind::Polar,
                time_parity: TimeParity::Odd,
                intrinsic: IntrinsicSymmetry::None,
            },
            Self::Magnetoelectric => RawTensorSpec {
                rank: 2,
                kind: TensorKind::Axial,
                time_parity: TimeParity::Odd,
                intrinsic: IntrinsicSymmetry::None,
            },
            Self::Piezomagnetic => RawTensorSpec {
                rank: 3,
                kind: TensorKind::Axial,
                time_parity: TimeParity::Odd,
                intrinsic: IntrinsicSymmetry::SymmetricLastPair,
            },
        }
    }

    /// Description string from ITC Vol. D / literature for this named property.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Pyroelectric => {
                "Spontaneous electric polarization, which changes with temperature: a polar vector p_i."
            }
            Self::Ferroaxial => {
                "Ferroaxial (ferro-rotational) order, e.g. a net rotation of structural units about an axis: an axial vector A_i, the axial toroidal moment (Jahn symbol eV)."
            }
            Self::Piezoelectric => {
                "Electric polarization linear in stress, P_i = d_ijk T_jk: a polar tensor of rank 3, symmetric in j, k."
            }
            Self::Gyrotropic => {
                "Optical activity (optical rotation), G = g_ij α_i α_j: the symmetric part of the axial gyration tensor of rank 2."
            }
            Self::Ferromagnetic => {
                "Spontaneous magnetization M_s (ferromagnets, ferrimagnets, weak ferromagnets): an axial vector that changes sign under time reversal."
            }
            Self::Ferrotoroidic => {
                "Spontaneous toroidal moment T_i (ferrotoroidic order): a polar vector that changes sign under time reversal (Jahn symbol aV); allowed exactly where the magnetoelectric tensor need not be symmetric."
            }
            Self::Magnetoelectric => {
                "Linear magnetoelectric effect, P_i = α_ij H_j: an axial tensor of rank 2 that changes sign under time reversal."
            }
            Self::Piezomagnetic => {
                "Magnetization linear in stress, M_i = Λ_ijk T_jk: an axial tensor of rank 3, symmetric in j, k, that changes sign under time reversal."
            }
        }
    }
}

impl From<TensorPropertyName> for MagneticTensorPropertyName {
    fn from(p: TensorPropertyName) -> Self {
        match p {
            TensorPropertyName::Pyroelectric => Self::Pyroelectric,
            TensorPropertyName::Ferroaxial => Self::Ferroaxial,
            TensorPropertyName::Piezoelectric => Self::Piezoelectric,
            TensorPropertyName::Gyrotropic => Self::Gyrotropic,
        }
    }
}

impl fmt::Display for MagneticTensorPropertyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MagneticTensorPropertyName {
    type Err = SymcrysError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        MAGNETIC_TENSOR_PROPERTY_NAMES
            .iter()
            .copied()
            .find(|p| p.as_str() == s)
            .ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidKey,
                    format!("Unknown magnetic tensor property: {s:?}"),
                )
            })
    }
}

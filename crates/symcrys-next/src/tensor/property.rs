//! The named properties whose allowance is the question: one specification each.

use super::spec::{IntrinsicSymmetry, TensorKind, TensorRank, TensorSpec, TimeParity};

/// A property of a crystal that is the question whether a tensor of a specification is allowed
/// (symcrys `docs/conventions.md`, "Tensors", "Named properties").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorProperty {
    /// Spontaneous electric polarization: a polar vector.
    Pyroelectric,
    /// Ferroaxial order: an axial vector.
    Ferroaxial,
    /// Polarization linear in stress, `P_i = d_ijk T_jk`: polar, rank 3, symmetric in j, k.
    Piezoelectric,
    /// Optical activity: the symmetric part of the axial gyration tensor of rank 2.
    Gyrotropic,
    /// Spontaneous magnetization: a time-odd axial vector.
    Ferromagnetic,
    /// Spontaneous toroidal moment: a time-odd polar vector.
    Ferrotoroidic,
    /// The linear magnetoelectric effect, `P_i = α_ij H_j`: time-odd, axial, rank 2.
    Magnetoelectric,
    /// Magnetization linear in stress, `M_i = Λ_ijk T_jk`: time-odd, axial, rank 3, symmetric in
    /// j, k.
    Piezomagnetic,
}

impl TensorProperty {
    /// Every property, in the order of symcrys.
    pub const ALL: [Self; 8] = [
        Self::Pyroelectric,
        Self::Ferroaxial,
        Self::Piezoelectric,
        Self::Gyrotropic,
        Self::Ferromagnetic,
        Self::Ferrotoroidic,
        Self::Magnetoelectric,
        Self::Piezomagnetic,
    ];

    /// The specification of its tensor.
    ///
    /// # Panics
    ///
    /// Never: the index symmetry of each property applies at its rank.
    pub fn spec(self) -> TensorSpec {
        use IntrinsicSymmetry as I;
        use TensorKind::{Axial, Polar};
        use TensorRank::{One, Three, Two};
        use TimeParity::{Even, Odd};
        let (rank, kind, parity, intrinsic) = match self {
            Self::Pyroelectric => (One, Polar, Even, I::None),
            Self::Ferroaxial => (One, Axial, Even, I::None),
            Self::Piezoelectric => (Three, Polar, Even, I::SymmetricLastPair),
            Self::Gyrotropic => (Two, Axial, Even, I::SymmetricFirstPair),
            Self::Ferromagnetic => (One, Axial, Odd, I::None),
            Self::Ferrotoroidic => (One, Polar, Odd, I::None),
            Self::Magnetoelectric => (Two, Axial, Odd, I::None),
            Self::Piezomagnetic => (Three, Axial, Odd, I::SymmetricLastPair),
        };
        TensorSpec::new(rank, kind, parity, intrinsic).expect("the index symmetry applies")
    }
}

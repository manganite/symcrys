//! The named properties whose allowance is the question: one specification each.

use super::spec::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};
use super::voigt::VoigtFactor;

/// A property of a crystal class that is the question whether a time-even tensor is allowed
/// (`docs/conventions.md`, "Named properties"; the classes that allow them:
/// ITA 2016 Table 3.2.2.1, p. 738).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorProperty {
    /// Spontaneous electric polarization, which changes with temperature: a polar vector `p_i` (ITC
    /// Vol. D § 1.1.4.3, p. 11).
    Pyroelectric,
    /// Ferroaxial order, a net rotation of structural units about an axis: an axial vector, the
    /// axial toroidal moment (Jahn symbol `eV`; Gallego et al., _Acta Cryst._ A75, 438 (2019),
    /// p. 440).
    Ferroaxial,
    /// Optical activity, `G = g_ij α_i α_j`: the symmetric part of the axial gyration tensor of
    /// rank 2 (ITC Vol. D § 1.6.5.4, p. 167).
    Gyrotropic,
    /// Polarization linear in stress, `P_i = d_ijk T_jk`: polar, rank 3, symmetric in j, k (ITC
    /// Vol. D § 1.1.4.4.3, p. 12, and § 1.1.4.10.1, p. 24).
    Piezoelectric,
}

impl TensorProperty {
    /// Every property, ordered by its tensor (`docs/conventions.md`, "Named properties").
    pub const ALL: [Self; 4] = [
        Self::Pyroelectric,
        Self::Ferroaxial,
        Self::Gyrotropic,
        Self::Piezoelectric,
    ];

    /// The specification of its tensor.
    ///
    /// # Panics
    ///
    /// Never: the intrinsic symmetry of each property applies at its rank.
    pub fn spec(self) -> TensorSpec {
        use IntrinsicSymmetry as I;
        let (rank, kind, intrinsic) = match self {
            Self::Pyroelectric => (TensorRank::One, TensorKind::Polar, I::General),
            Self::Ferroaxial => (TensorRank::One, TensorKind::Axial, I::General),
            Self::Gyrotropic => (TensorRank::Two, TensorKind::Axial, I::SymmetricFirstPair),
            Self::Piezoelectric => (TensorRank::Three, TensorKind::Polar, I::SymmetricLastPair),
        };
        TensorSpec::new(rank, kind, intrinsic).expect("the intrinsic symmetry applies")
    }
}

/// A property of a magnetic point group: the four of the crystal classes, time-even, and four
/// time-odd ones (ITC Vol. D § 1.5, pp. 105–149).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum MagneticTensorProperty {
    /// [`TensorProperty::Pyroelectric`].
    Pyroelectric,
    /// [`TensorProperty::Ferroaxial`].
    Ferroaxial,
    /// [`TensorProperty::Gyrotropic`].
    Gyrotropic,
    /// [`TensorProperty::Piezoelectric`].
    Piezoelectric,
    /// Spontaneous toroidal moment: a time-odd polar vector (Jahn symbol `aV`), allowed exactly
    /// where the magnetoelectric tensor need not be symmetric (ITC Vol. D § 1.5.8.1, p. 139).
    Ferrotoroidic,
    /// Spontaneous magnetization of ferromagnets, ferrimagnets and weak ferromagnets: a time-odd
    /// axial vector (ITC Vol. D § 1.5.1.1, p. 107, and § 1.5.2, p. 110), the groups that allow it
    /// those of Table 1.5.2.4 (p. 113).
    Ferromagnetic,
    /// The linear magnetoelectric effect, `P_i = α_ij H_j`: time-odd, axial, rank 2 (ITC Vol. D
    /// § 1.5.8.1, Table 1.5.8.1, p. 139).
    Magnetoelectric,
    /// Magnetization linear in stress, `M_i = Λ_ijk T_jk`: time-odd, axial, rank 3, symmetric in
    /// j, k (ITC Vol. D § 1.5.7.1, Table 1.5.7.1, p. 134).
    Piezomagnetic,
}

impl MagneticTensorProperty {
    /// Every property, ordered by its tensor (`docs/conventions.md`, "Named properties").
    pub const ALL: [Self; 8] = [
        Self::Pyroelectric,
        Self::Ferroaxial,
        Self::Gyrotropic,
        Self::Piezoelectric,
        Self::Ferrotoroidic,
        Self::Ferromagnetic,
        Self::Magnetoelectric,
        Self::Piezomagnetic,
    ];

    /// The factors of Voigt's notation where ITC fixes them for the property: `[2]` for the
    /// piezomagnetic Λ (ITC Vol. D eq. (1.5.7.4), p. 134). None for the piezoelectric tensor,
    /// which serves both the piezoelectric d (`[2]`, § 1.1.4.10.3) and the susceptibility of
    /// second-harmonic generation (`[1]`, § 1.7.2.2.1.3), and for the properties without a
    /// contracted pair in ITC's notation.
    #[must_use]
    pub const fn voigt_factors(self) -> Option<&'static [VoigtFactor]> {
        match self {
            Self::Piezomagnetic => Some(&[VoigtFactor::Two]),
            _ => None,
        }
    }

    /// The specification of its tensor.
    ///
    /// # Panics
    ///
    /// Never: the intrinsic symmetry of each property applies at its rank.
    pub fn spec(self) -> MagneticTensorSpec {
        use IntrinsicSymmetry as I;
        let odd = |rank, kind, intrinsic| {
            MagneticTensorSpec::new(
                TensorSpec::new(rank, kind, intrinsic).expect("the intrinsic symmetry applies"),
                TimeParity::Odd,
            )
        };
        match self {
            Self::Pyroelectric => TensorProperty::Pyroelectric.spec().into(),
            Self::Ferroaxial => TensorProperty::Ferroaxial.spec().into(),
            Self::Gyrotropic => TensorProperty::Gyrotropic.spec().into(),
            Self::Piezoelectric => TensorProperty::Piezoelectric.spec().into(),
            Self::Ferrotoroidic => odd(TensorRank::One, TensorKind::Polar, I::General),
            Self::Ferromagnetic => odd(TensorRank::One, TensorKind::Axial, I::General),
            Self::Magnetoelectric => odd(TensorRank::Two, TensorKind::Axial, I::General),
            Self::Piezomagnetic => odd(TensorRank::Three, TensorKind::Axial, I::SymmetricLastPair),
        }
    }
}

impl From<TensorProperty> for MagneticTensorProperty {
    fn from(p: TensorProperty) -> Self {
        match p {
            TensorProperty::Pyroelectric => Self::Pyroelectric,
            TensorProperty::Ferroaxial => Self::Ferroaxial,
            TensorProperty::Gyrotropic => Self::Gyrotropic,
            TensorProperty::Piezoelectric => Self::Piezoelectric,
        }
    }
}

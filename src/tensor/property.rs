//! The named properties whose allowance is the question: one specification each.

use super::spec::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};
use super::voigt::VoigtFactor;

/// A physical property that a crystal class allows where the tensor that describes it does not
/// vanish under the class.
///
/// Whether a class allows it is asked with
/// [`CrystalClass::allows_property`](crate::crystal_classes::CrystalClass::allows_property). How
/// large the effect is, symmetry does not say. The tensors of all four are time-even.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.2.1 (p. 738), the classes that allow pyroelectricity, piezoelectricity and
/// optical activity.
// `docs/conventions.md`, "Named properties".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorProperty {
    /// A spontaneous electric polarization, which changes with the temperature: a polar vector.
    // ITC Vol. D § 1.1.4.3, p. 11.
    Pyroelectric,
    /// A net rotation of structural units about an axis, also called the axial toroidal moment: an
    /// axial vector.
    // Jahn symbol `eV`; Gallego et al., _Acta Cryst._ A75, 438 (2019), p. 440.
    Ferroaxial,
    /// Optical activity, the rotation of the plane of polarized light: the gyration tensor `g_ij`,
    /// axial, of rank 2 and symmetric.
    // `G = g_ij α_i α_j`, the symmetric part of the axial gyration tensor: ITC Vol. D § 1.6.5.4,
    // p. 167.
    Gyrotropic,
    /// A polarization linear in the stress, `P_i = d_ijk T_jk`: a polar tensor of rank 3, symmetric
    /// in j and k.
    ///
    /// The susceptibility of second-harmonic generation is a tensor of the same kind, so that the
    /// same classes allow it, with a tensor of the same form.
    // ITC Vol. D § 1.1.4.4.3, p. 12, and § 1.1.4.10.1, p. 24.
    Piezoelectric,
}

impl TensorProperty {
    /// The 4 properties, by the rank of their tensors.
    // `docs/conventions.md`, "Named properties", gives the rule of the order.
    pub const ALL: [Self; 4] = [
        Self::Pyroelectric,
        Self::Ferroaxial,
        Self::Gyrotropic,
        Self::Piezoelectric,
    ];

    /// The specification of the tensor that describes the property.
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

/// A physical property that a magnetic point group allows where the tensor that describes it does
/// not vanish under the group: the four time-even ones of a crystal class ([`TensorProperty`]) and
/// four time-odd ones.
///
/// A magnetic point group allows a time-even property exactly where its crystal class does. A grey
/// group, that of a crystal without magnetic order, allows no time-odd one.
///
/// # Printed source
///
/// ITC Vol. D, the groups that allow the time-odd properties: Table 1.5.2.4 (p. 113) for
/// ferromagnetism, Table 1.5.8.1 (p. 139) for the magnetoelectric effect, with footnote 3 (p. 140)
/// for the toroidal moment, and Table 1.5.7.1 (p. 135) for piezomagnetism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum MagneticTensorProperty {
    /// A spontaneous electric polarization, as [`TensorProperty::Pyroelectric`]; time-even.
    Pyroelectric,
    /// A net rotation of structural units about an axis, as [`TensorProperty::Ferroaxial`];
    /// time-even.
    Ferroaxial,
    /// Optical activity, as [`TensorProperty::Gyrotropic`]; time-even.
    Gyrotropic,
    /// A polarization linear in the stress, as [`TensorProperty::Piezoelectric`]; time-even.
    Piezoelectric,
    /// A spontaneous toroidal moment: a polar vector, time-odd. It is allowed exactly where the
    /// magnetoelectric tensor need not be symmetric.
    // Jahn symbol `aV`; ITC Vol. D § 1.5.8.1, p. 140 with footnote 3.
    Ferrotoroidic,
    /// A spontaneous magnetization, of a ferromagnet, a ferrimagnet or a weak ferromagnet: an axial
    /// vector, time-odd.
    // ITC Vol. D § 1.5.1.1, p. 107, and § 1.5.2, p. 110.
    Ferromagnetic,
    /// The linear magnetoelectric effect, a polarization linear in the magnetic field,
    /// `P_i = α_ij H_j`: an axial tensor of rank 2, time-odd.
    // ITC Vol. D § 1.5.8, eq. (1.5.8.3), p. 139.
    Magnetoelectric,
    /// A magnetization linear in the stress, `M_i = Λ_ijk T_jk`: an axial tensor of rank 3,
    /// symmetric in j and k, time-odd.
    // ITC Vol. D § 1.5.7.1, p. 134.
    Piezomagnetic,
}

impl MagneticTensorProperty {
    /// The 8 properties, the time-even ones first, each half by the rank of its tensors.
    // `docs/conventions.md`, "Named properties", gives the rule of the order.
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

    /// The factors with which the tensor of the property is written in Voigt's notation, one per
    /// pair of indices, where they are fixed: 2 for the piezomagnetic tensor, `Λ_i4 = 2Λ_i23`.
    ///
    /// `None` for every other property. The piezoelectric tensor has the factor 2 as the
    /// piezoelectric d and 1 as the susceptibility of second-harmonic generation, so that the
    /// caller chooses; the tensors of the others have rank 1 or 2 and are written with their own
    /// indices.
    // Λ: ITC Vol. D eq. (1.5.7.4), p. 134; d: § 1.1.4.10.3, p. 24; the susceptibility:
    // § 1.7.2.2.1.3, p. 185.
    #[must_use]
    pub const fn voigt_factors(self) -> Option<&'static [VoigtFactor]> {
        match self {
            Self::Piezomagnetic => Some(&[VoigtFactor::Two]),
            _ => None,
        }
    }

    /// The specification of the tensor that describes the property, with its time parity.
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

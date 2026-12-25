//! The named properties whose allowance is the question: one specification each.

use super::spec::{
    IntrinsicSymmetry, MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity,
};
use super::voigt::VoigtFactor;

/// A property that a crystal has only if its symmetry leaves the tensor of the property different
/// from zero: pyroelectricity, ferroaxial order, gyrotropy (optical activity) or piezoelectricity.
///
/// [`CrystalClass::allows_property`](crate::crystal_classes::CrystalClass::allows_property) answers
/// whether a crystal class has it; how large the effect is, symmetry does not say. The tensors of
/// all four are time-even.
///
/// # Printed source
///
/// ITA 2016 Table 3.2.2.1 (p. 738), the classes that allow pyroelectricity, piezoelectricity and
/// optical activity.
// `docs/process/conventions.md`, "Named properties".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorProperty {
    /// A spontaneous electric polarization, which changes with the temperature: a polar vector.
    Pyroelectric,
    /// Ferroaxial order, a net rotation of structural units about an axis, described by an axial
    /// vector, the axial toroidal moment.
    Ferroaxial,
    /// Optical activity, the rotation of the plane of polarized light: the gyration tensor `g_ij`,
    /// axial, of rank 2 and symmetric.
    Gyrotropic,
    /// A polarization linear in the stress, `P_i = d_ijk T_jk`: a polar tensor of rank 3, symmetric
    /// in j and k.
    ///
    /// The susceptibility of second-harmonic generation is a tensor of the same kind, so that the
    /// same classes allow it, with a tensor of the same form.
    Piezoelectric,
}

impl TensorProperty {
    /// The 4 properties, by the rank of their tensors.
    // `docs/process/conventions.md`, "Named properties", gives the rule of the order.
    pub const ALL: [Self; 4] = [
        Self::Pyroelectric,
        Self::Ferroaxial,
        Self::Gyrotropic,
        Self::Piezoelectric,
    ];

    /// What kind of tensor describes the property: a polar vector for pyroelectricity, an axial
    /// vector for ferroaxial order, an axial tensor of rank 2, symmetric, for gyrotropy, and a
    /// polar tensor of rank 3, symmetric in its last two indices, for piezoelectricity.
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

/// A property that a crystal has only if its magnetic symmetry leaves the tensor of the property
/// different from zero.
///
/// Four are those of a [`TensorProperty`], whose tensors time reversal leaves unchanged: a magnetic
/// point group has them exactly where its crystal class does. The tensors of the other four change
/// sign under time reversal: ferrotoroidic order, ferromagnetism, the linear magnetoelectric effect
/// and piezomagnetism; a grey group, that of a crystal without magnetic order, has none of them.
/// [`MagneticPointGroup::allows_property`](crate::magnetic_point_groups::MagneticPointGroup::allows_property)
/// answers whether a group has the property.
///
/// # Printed source
///
/// ITC Vol. D, 2nd ed. (2013), the groups that allow the time-odd properties: Table 1.5.2.4
/// (p. 113) for ferromagnetism, Table 1.5.8.1 (p. 139) for the magnetoelectric effect, with
/// footnote 3 (p. 140) for the toroidal moment, and Table 1.5.7.1 (p. 135) for piezomagnetism.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum MagneticTensorProperty {
    /// A spontaneous electric polarization, as [`TensorProperty::Pyroelectric`]; time-even.
    Pyroelectric,
    /// Ferroaxial order, as [`TensorProperty::Ferroaxial`]; time-even.
    Ferroaxial,
    /// Optical activity, as [`TensorProperty::Gyrotropic`]; time-even.
    Gyrotropic,
    /// A polarization linear in the stress, as [`TensorProperty::Piezoelectric`]; time-even.
    Piezoelectric,
    /// A spontaneous toroidal moment: a polar vector, time-odd. It is allowed exactly where the
    /// magnetoelectric tensor need not be symmetric.
    // ITC Vol. D § 1.5.8.1, p. 140, with its footnote 3.
    Ferrotoroidic,
    /// A spontaneous magnetization, of a ferromagnet, a ferrimagnet or a weak ferromagnet: an axial
    /// vector, time-odd.
    Ferromagnetic,
    /// The linear magnetoelectric effect, a polarization linear in the magnetic field,
    /// `P_i = α_ij H_j`: an axial tensor of rank 2, time-odd.
    Magnetoelectric,
    /// A magnetization linear in the stress, `M_i = Λ_ijk T_jk`: an axial tensor of rank 3,
    /// symmetric in j and k, time-odd.
    Piezomagnetic,
}

impl MagneticTensorProperty {
    /// The 8 properties, the time-even ones first, each half by the rank of its tensors.
    // `docs/process/conventions.md`, "Named properties", gives the rule of the order.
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

    /// The factors of Voigt's notation of the tensor, one for each contracted pair of indices,
    /// where they are settled: two for piezomagnetism, `Λ_i4 = 2Λ_i23`; `None` for the other
    /// properties.
    ///
    /// The piezoelectric tensor has the factor 2 as the piezoelectric d and 1 as the susceptibility
    /// of second-harmonic generation, so that the caller chooses; the tensors of the others have
    /// rank 1 or 2 and are written with their own indices.
    // The piezoelectric d: ITC Vol. D § 1.1.4.10.3, pp. 24–25; the susceptibility: § 1.7.2.2.1.3,
    // p. 185; Λ: eq. (1.5.7.4), p. 134 (`docs/process/conventions.md`, "Tensors").
    #[must_use]
    pub const fn voigt_factors(self) -> Option<&'static [VoigtFactor]> {
        match self {
            Self::Piezomagnetic => Some(&[VoigtFactor::Two]),
            _ => None,
        }
    }

    /// What kind of tensor describes the property, and whether time reversal changes its sign: a
    /// polar vector for ferrotoroidic order, an axial vector for ferromagnetism, an axial tensor of
    /// rank 2 for the magnetoelectric effect and an axial tensor of rank 3, symmetric in its last
    /// two indices, for piezomagnetism, all time-odd; those of a [`TensorProperty`] are time-even.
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

//! The kind of a tensor: rank, behaviour under improper operations and time reversal, and the
//! symmetry under permutation of its own indices.

use crate::error::{Error, Result};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "tensor specification";

/// The rank of a tensor, the number of its indices: 0 to 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum TensorRank {
    /// No index: a scalar.
    Zero,
    /// One index: a vector, such as the polarization.
    One,
    /// Two indices, such as the stress.
    Two,
    /// Three indices, such as the piezoelectric tensor.
    Three,
    /// Four indices, such as the elastic stiffnesses.
    Four,
}

impl TensorRank {
    /// The ranks, from 0 to 4.
    pub const ALL: [Self; 5] = [Self::Zero, Self::One, Self::Two, Self::Three, Self::Four];

    /// The number of indices, 0 to 4.
    #[must_use]
    pub const fn number(self) -> usize {
        self as usize
    }
}

impl TryFrom<usize> for TensorRank {
    type Error = Error;

    /// The rank of a number of indices.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a number above 4.
    fn try_from(indices: usize) -> Result<Self> {
        crate::error::named("TensorRank::try_from", || {
            Self::ALL.get(indices).copied().ok_or(Error::InvalidInput {
                operation: OPERATION,
                reason: "a tensor of the crate has 0 to 4 indices: pass a rank of 0 to 4",
            })
        })
    }
}

/// Whether a tensor is polar or axial: how it behaves under an improper operation, such as an
/// inversion or a reflection.
///
/// An operation turns a polar tensor by its matrix R; an axial one takes the factor det(R) as well,
/// −1 for an improper operation. Under a rotation the two behave alike.
// The sign of an axial tensor: ITC Vol. D § 1.1.4.5.3.3, p. 14. ITC calls the behaviour under the
// inversion parity, under which a polar vector is odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorKind {
    /// Transforms with R, such as the electric field, the polarization or the stress.
    Polar,
    /// Transforms with det(R)·R, such as the magnetic field or the magnetization.
    Axial,
}

impl TensorKind {
    /// The two kinds, polar and axial.
    ///
    /// ```
    /// use symcrys::TensorKind;
    ///
    /// assert_eq!(TensorKind::ALL.len(), 2);
    /// assert_eq!(TensorKind::ALL[0], TensorKind::Polar);
    /// ```
    pub const ALL: [Self; 2] = [Self::Polar, Self::Axial];
}

/// Whether time reversal leaves a tensor unchanged or changes its sign: time-even or time-odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TimeParity {
    /// Unchanged by time reversal, such as the electric polarization.
    Even,
    /// Changes sign under an operation with time reversal, such as the magnetization.
    Odd,
}

impl TimeParity {
    /// The two parities, even and odd.
    ///
    /// ```
    /// use symcrys::TimeParity;
    ///
    /// assert_eq!(TimeParity::ALL.len(), 2);
    /// assert_eq!(TimeParity::ALL[0], TimeParity::Even);
    /// ```
    pub const ALL: [Self; 2] = [Self::Even, Self::Odd];
}

/// The symmetry of a tensor under permutations of its own indices, which follows from what the
/// tensor describes and does not depend on the crystal.
///
/// Each applies at certain ranks only ([`applies_at`](Self::applies_at)). The formula with a V is
/// the Jahn symbol, by which tables name the kinds of tensors, here for the rank n.
// The extended Jahn symbols of Gallego et al., _Acta Cryst._ A75, 438 (2019), pp. 439–440, after
// Jahn (1949).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum IntrinsicSymmetry {
    /// No symmetry, `Vⁿ`; at every rank.
    General,
    /// The first two indices can be exchanged, `[V²]Vⁿ⁻²`: at rank 2 a symmetric tensor, such as
    /// the strain, at rank 3 `e_ijk = e_jik`; rank 2 or more.
    SymmetricFirstPair,
    /// The last two indices can be exchanged, `Vⁿ⁻²[V²]`, `d_ijk = d_ikj` at rank 3, as of the
    /// piezoelectric tensor and the susceptibility of second-harmonic generation; rank 2 or more,
    /// at rank 2 the same as the first pair.
    SymmetricLastPair,
    /// All indices can be exchanged, `[Vⁿ]`, as of the susceptibility of second-harmonic generation
    /// under Kleinman's condition; rank 2 or more.
    TotallySymmetric,
    /// The exchange of the two indices changes the sign, `{V²}`, `t_ij = −t_ji`; rank 2.
    Antisymmetric,
    /// The indices of the first pair can be exchanged and those of the last, but not the pairs,
    /// `[V²][V²]`, as of the photoelastic tensor; rank 4.
    SymmetricPairs,
    /// The indices of each pair can be exchanged and the pairs as well, `[[V²][V²]]`, as of the
    /// elastic stiffnesses, `c_ijkl = c_jikl = c_klij`; rank 4.
    SymmetricPairsExchangeable,
}

impl IntrinsicSymmetry {
    /// The 7 intrinsic symmetries, in the order in which they are listed here.
    // `docs/conventions.md`, "Tensors", gives the rule of the order.
    pub const ALL: [Self; 7] = [
        Self::General,
        Self::SymmetricFirstPair,
        Self::SymmetricLastPair,
        Self::TotallySymmetric,
        Self::Antisymmetric,
        Self::SymmetricPairs,
        Self::SymmetricPairsExchangeable,
    ];

    /// Whether the intrinsic symmetry applies at a rank: no symmetry at every rank, a symmetric
    /// pair and total symmetry from rank 2, antisymmetry at rank 2, the symmetric pairs at rank 4.
    #[must_use]
    pub fn applies_at(self, rank: TensorRank) -> bool {
        let n = rank.number();
        match self {
            Self::General => true,
            Self::SymmetricFirstPair | Self::SymmetricLastPair | Self::TotallySymmetric => n >= 2,
            Self::Antisymmetric => n == 2,
            Self::SymmetricPairs | Self::SymmetricPairsExchangeable => n == 4,
        }
    }

    /// The 0-based position of the intrinsic symmetry in [`ALL`](Self::ALL), for the caches.
    pub(crate) fn ordinal(self) -> usize {
        Self::ALL
            .iter()
            .position(|&i| i == self)
            .expect("every intrinsic symmetry is listed")
    }

    /// The signed permutations of the indices (`out[k] = in[perm[k]]`) that generate it.
    pub(crate) fn permutations(self, rank: TensorRank) -> Vec<(Vec<usize>, f64)> {
        let n = rank.number();
        let swap = |a: usize, b: usize, sign: f64| {
            let mut p: Vec<usize> = (0..n).collect();
            p.swap(a, b);
            (p, sign)
        };
        match self {
            Self::General => vec![],
            Self::SymmetricFirstPair => vec![swap(0, 1, 1.0)],
            Self::SymmetricLastPair => vec![swap(n - 2, n - 1, 1.0)],
            Self::TotallySymmetric => (0..n - 1).map(|k| swap(k, k + 1, 1.0)).collect(),
            Self::Antisymmetric => vec![swap(0, 1, -1.0)],
            Self::SymmetricPairs => vec![swap(0, 1, 1.0), swap(2, 3, 1.0)],
            Self::SymmetricPairsExchangeable => {
                vec![swap(0, 1, 1.0), swap(2, 3, 1.0), (vec![2, 3, 0, 1], 1.0)]
            }
        }
    }
}

/// The specification of a property tensor: its rank, whether it is polar or axial, and its
/// intrinsic symmetry.
///
/// The form of a tensor under a group is asked for with it
/// ([`Setting::tensor_form`](crate::Setting::tensor_form)). It says nothing about time reversal: a
/// crystal class takes it for a time-even tensor, and for a magnetic point group a
/// [`MagneticTensorSpec`] adds the time parity. A property with a name has its own
/// ([`TensorProperty::spec`](crate::TensorProperty::spec)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct TensorSpec {
    rank: TensorRank,
    kind: TensorKind,
    intrinsic_symmetry: IntrinsicSymmetry,
}

impl TensorSpec {
    /// The specification of a rank, polar or axial, with an intrinsic symmetry.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for an intrinsic symmetry that does not apply at the rank
    /// ([`IntrinsicSymmetry::applies_at`]).
    pub fn new(
        rank: TensorRank,
        kind: TensorKind,
        intrinsic_symmetry: IntrinsicSymmetry,
    ) -> Result<Self> {
        crate::error::named("TensorSpec::new", || {
            if !intrinsic_symmetry.applies_at(rank) {
                return Err(Error::InvalidInput {
                    operation: OPERATION,
                    reason: "the intrinsic symmetry does not apply at the rank: a symmetric pair or total \
                             symmetry needs rank 2 or more, symmetric pairs rank 4, antisymmetry \
                             rank 2; pass one that applies",
                });
            }
            Ok(Self {
                rank,
                kind,
                intrinsic_symmetry,
            })
        })
    }

    /// The rank.
    pub const fn rank(self) -> TensorRank {
        self.rank
    }

    /// Whether the tensor is polar or axial.
    pub const fn kind(self) -> TensorKind {
        self.kind
    }

    /// The symmetry under permutations of its own indices.
    pub const fn intrinsic_symmetry(self) -> IntrinsicSymmetry {
        self.intrinsic_symmetry
    }

    /// The number of kinds, polar and axial.
    const KINDS: usize = 2;

    /// The 0-based position of the specification among all, for the caches.
    pub(crate) fn ordinal(self) -> usize {
        (self.rank.number() * Self::KINDS + self.kind as usize) * IntrinsicSymmetry::ALL.len()
            + self.intrinsic_symmetry.ordinal()
    }

    /// The number of specifications.
    pub(crate) const COUNT: usize =
        TensorRank::ALL.len() * Self::KINDS * IntrinsicSymmetry::ALL.len();
}

/// The specification of a property tensor for a magnetic point group: a [`TensorSpec`] and whether
/// the tensor is time-even or time-odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct MagneticTensorSpec {
    spec: TensorSpec,
    time_parity: TimeParity,
}

impl MagneticTensorSpec {
    /// The specification with a time parity.
    pub const fn new(spec: TensorSpec, time_parity: TimeParity) -> Self {
        Self { spec, time_parity }
    }

    /// The specification without the time parity.
    pub const fn spec(self) -> TensorSpec {
        self.spec
    }

    /// Whether the tensor is time-even or time-odd.
    pub const fn time_parity(self) -> TimeParity {
        self.time_parity
    }

    /// The 0-based position of the specification among all, for the caches.
    pub(crate) fn ordinal(self) -> usize {
        self.spec.ordinal() * 2 + self.time_parity as usize
    }

    /// The number of specifications.
    pub(crate) const COUNT: usize = TensorSpec::COUNT * 2;
}

impl From<TensorSpec> for MagneticTensorSpec {
    /// The specification of the tensor as time-even.
    fn from(spec: TensorSpec) -> Self {
        Self::new(spec, TimeParity::Even)
    }
}

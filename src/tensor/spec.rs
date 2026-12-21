//! The kind of a tensor: rank, behaviour under improper operations and time reversal, and the
//! symmetry under permutation of its own indices.

use crate::error::{Error, Result};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "tensor specification";

/// The number of indices of a tensor, 0 to 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum TensorRank {
    /// A scalar.
    Zero,
    /// A vector.
    One,
    /// Rank 2.
    Two,
    /// Rank 3.
    Three,
    /// Rank 4.
    Four,
}

impl TensorRank {
    /// Every rank, ascending.
    pub const ALL: [Self; 5] = [Self::Zero, Self::One, Self::Two, Self::Three, Self::Four];

    /// The rank as a number, the number of indices: 0 to 4.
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
    /// [`Error::InvalidInput`] for more than 4.
    fn try_from(indices: usize) -> Result<Self> {
        crate::error::named("TensorRank::try_from", || {
            Self::ALL.get(indices).copied().ok_or(Error::InvalidInput {
                operation: OPERATION,
                reason: "a tensor of the crate has 0 to 4 indices: pass a rank of 0 to 4",
            })
        })
    }
}

/// How a tensor transforms under an improper operation: a polar one with R, an axial one with
/// det(R)·R. ITC calls the behaviour under the inversion parity, under which a polar vector is odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TensorKind {
    /// Transforms with R.
    Polar,
    /// Transforms with det(R)·R.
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

/// Whether time reversal changes the sign of a tensor (ITC Vol. D: time-even, time-odd).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum TimeParity {
    /// Unchanged by time reversal.
    Even,
    /// Changes sign under an operation with time reversal.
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

/// The symmetry of a tensor under permutation of its own indices, independent of the crystal,
/// named as the extended Jahn symbols of Gallego et al., _Acta Cryst._ A75, 438 (2019),
/// pp. 439–440, after Jahn (1949), describe it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum IntrinsicSymmetry {
    /// No intrinsic symmetry, `Vⁿ` (text form `general`).
    General,
    /// The first two indices exchangeable, `[V²]Vⁿ⁻²`; rank 2 or more.
    SymmetricFirstPair,
    /// The last two indices exchangeable, `Vⁿ⁻²[V²]` (piezoelectric, second-harmonic
    /// generation); rank 2 or more.
    SymmetricLastPair,
    /// Every index exchangeable, `[Vⁿ]` (second-harmonic generation under Kleinman's condition);
    /// rank 2 or more.
    TotallySymmetric,
    /// The two indices antisymmetric, `{V²}`; rank 2.
    Antisymmetric,
    /// Both pairs symmetric, not exchangeable, `[V²][V²]` (photoelasticity); rank 4.
    SymmetricPairs,
    /// Both pairs symmetric and exchangeable, `[[V²][V²]]` (elastic stiffness, Voigt's notation);
    /// rank 4.
    SymmetricPairsExchangeable,
}

impl IntrinsicSymmetry {
    /// Every intrinsic symmetry, in the order of kinds of tensors (`docs/conventions.md`,
    /// "Tensors").
    pub const ALL: [Self; 7] = [
        Self::General,
        Self::SymmetricFirstPair,
        Self::SymmetricLastPair,
        Self::TotallySymmetric,
        Self::Antisymmetric,
        Self::SymmetricPairs,
        Self::SymmetricPairsExchangeable,
    ];

    /// Whether the intrinsic symmetry applies at the rank.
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

/// The kind of a time-even property tensor, as the crystal classes take it: rank, behaviour under
/// improper operations and intrinsic symmetry. A time-odd tensor is a [`MagneticTensorSpec`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct TensorSpec {
    rank: TensorRank,
    kind: TensorKind,
    intrinsic_symmetry: IntrinsicSymmetry,
}

impl TensorSpec {
    /// A specification.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for an intrinsic symmetry that does not apply at the rank (a
    /// symmetric pair at rank 0 or 1, symmetric pairs at another rank than 4, antisymmetry at
    /// another rank than 2).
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

    /// Polar or axial.
    pub const fn kind(self) -> TensorKind {
        self.kind
    }

    /// The intrinsic symmetry.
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

/// The kind of a property tensor of a magnetic point group: a [`TensorSpec`] and whether time
/// reversal changes its sign.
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

    /// The specification without time parity.
    pub const fn spec(self) -> TensorSpec {
        self.spec
    }

    /// Even or odd under time reversal.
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
    /// The time-even specification.
    fn from(spec: TensorSpec) -> Self {
        Self::new(spec, TimeParity::Even)
    }
}

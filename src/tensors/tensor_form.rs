//! Property-tensor form reduction, invariant subspace check, and Cartesian frame rotation.

use std::collections::{HashMap, HashSet};

use crate::closure::ValidatedGroup;
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::linalg::{Mat3, clean_zero, det};
use crate::operations::{RawCartesianOperation, check_orthogonal_within};
use crate::point_groups::core::{SettingOptions, operations_raw};
use crate::point_groups::keys::MagneticPointGroupKey;
use crate::tensors::property_table::{MagneticTensorPropertyName, TensorPropertyName};
use crate::tensors::row_echelon::row_echelon_with_pivots;
use crate::tolerances::{
    EPSILON, MAX_PIVOT_THRESHOLD, PIVOT_EPSILON, SNAP_EPSILON, ToleranceKind, ToleranceOptions,
};

/// Behaviour of a tensor under improper orthogonal operations (`det R = -1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TensorKind {
    /// True (polar) tensor transforming by `R ⊗ ... ⊗ R`.
    Polar,
    /// Axial (pseudo-) tensor carrying an extra factor `det(R)`.
    Axial,
}

/// Behaviour of a tensor under time reversal `1'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum TimeParity {
    /// Time-even (`i`-tensor): unchanged by time reversal.
    Even,
    /// Time-odd (`c`-tensor): negated by time reversal.
    Odd,
}

/// Intrinsic index permutation symmetry of a tensor (extended Jahn notation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum IntrinsicSymmetry {
    /// No intrinsic index permutation symmetry (`V^n`).
    #[default]
    None,
    /// Symmetric in the first two indices (`[V^2]V...`, rank >= 2).
    SymmetricFirstPair,
    /// Symmetric in the last two indices (`V...[V^2]`, rank >= 2).
    SymmetricLastPair,
    /// Symmetric within each index pair of a rank-4 tensor (`[V^2][V^2]`).
    SymmetricPairs,
    /// Symmetric within each pair and under pair exchange (`[[V^2][V^2]]`, rank 4).
    SymmetricPairsExchangeable,
    /// Antisymmetric in the two indices of a rank-2 tensor (`{V^2}`).
    Antisymmetric,
    /// Totally symmetric under any index permutation (`[V^n]`, rank >= 2).
    TotallySymmetric,
}

/// Tensor specification without time reversal (for the 32 crystal classes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorSpec {
    /// Tensor rank (`0` to `4`).
    pub rank: u8,
    /// Transformation under improper operations (`Polar` or `Axial`).
    pub kind: TensorKind,
    /// Intrinsic index symmetry.
    pub intrinsic: IntrinsicSymmetry,
}

impl TensorSpec {
    /// Creates a [`TensorSpec`] with [`IntrinsicSymmetry::None`].
    #[must_use]
    pub const fn new(rank: u8, kind: TensorKind) -> Self {
        Self {
            rank,
            kind,
            intrinsic: IntrinsicSymmetry::None,
        }
    }

    /// Sets `intrinsic`.
    #[must_use]
    pub const fn with_intrinsic(mut self, intrinsic: IntrinsicSymmetry) -> Self {
        self.intrinsic = intrinsic;
        self
    }

    pub(crate) const fn to_raw(self) -> RawTensorSpec {
        RawTensorSpec {
            rank: self.rank,
            kind: self.kind,
            time_parity: TimeParity::Even,
            intrinsic: self.intrinsic,
        }
    }
}

/// Tensor specification including `time_parity` (for [`crate::magnetic`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MagneticTensorSpec {
    /// Tensor rank (`0` to `4`).
    pub rank: u8,
    /// Transformation under improper operations (`Polar` or `Axial`).
    pub kind: TensorKind,
    /// Behaviour under time reversal (`Even` or `Odd`).
    #[cfg_attr(feature = "serde", serde(rename = "timeParity"))]
    pub time_parity: TimeParity,
    /// Intrinsic index symmetry.
    pub intrinsic: IntrinsicSymmetry,
}

impl MagneticTensorSpec {
    /// Creates a [`MagneticTensorSpec`] with [`IntrinsicSymmetry::None`].
    #[must_use]
    pub const fn new(rank: u8, kind: TensorKind, time_parity: TimeParity) -> Self {
        Self {
            rank,
            kind,
            time_parity,
            intrinsic: IntrinsicSymmetry::None,
        }
    }

    /// Sets `intrinsic`.
    #[must_use]
    pub const fn with_intrinsic(mut self, intrinsic: IntrinsicSymmetry) -> Self {
        self.intrinsic = intrinsic;
        self
    }

    pub(crate) const fn to_raw(self) -> RawTensorSpec {
        RawTensorSpec {
            rank: self.rank,
            kind: self.kind,
            time_parity: self.time_parity,
            intrinsic: self.intrinsic,
        }
    }
}

impl From<TensorSpec> for MagneticTensorSpec {
    fn from(spec: TensorSpec) -> Self {
        Self {
            rank: spec.rank,
            kind: spec.kind,
            time_parity: TimeParity::Even,
            intrinsic: spec.intrinsic,
        }
    }
}

/// Input selecting a time-even tensor by specification or named property (crystallographic API).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum TensorInput {
    /// Explicit tensor specification (implicitly time-even).
    Spec(TensorSpec),
    /// Named time-even tensor property.
    Property(TensorPropertyName),
}

impl From<TensorSpec> for TensorInput {
    fn from(s: TensorSpec) -> Self {
        Self::Spec(s)
    }
}

impl From<TensorPropertyName> for TensorInput {
    fn from(p: TensorPropertyName) -> Self {
        Self::Property(p)
    }
}

impl TensorInput {
    pub(crate) const fn resolve(self) -> (RawTensorSpec, Option<MagneticTensorPropertyName>) {
        match self {
            Self::Spec(s) => (s.to_raw(), None),
            Self::Property(p) => {
                let mp = match p {
                    TensorPropertyName::Pyroelectric => MagneticTensorPropertyName::Pyroelectric,
                    TensorPropertyName::Ferroaxial => MagneticTensorPropertyName::Ferroaxial,
                    TensorPropertyName::Piezoelectric => MagneticTensorPropertyName::Piezoelectric,
                    TensorPropertyName::Gyrotropic => MagneticTensorPropertyName::Gyrotropic,
                };
                (mp.raw_spec(), Some(mp))
            }
        }
    }
}

/// Input selecting a tensor by specification or named property (magnetic API).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum MagneticTensorInput {
    /// Explicit magnetic tensor specification.
    Spec(MagneticTensorSpec),
    /// Named magnetic tensor property.
    Property(MagneticTensorPropertyName),
}

impl From<MagneticTensorSpec> for MagneticTensorInput {
    fn from(s: MagneticTensorSpec) -> Self {
        Self::Spec(s)
    }
}

impl From<TensorSpec> for MagneticTensorInput {
    fn from(s: TensorSpec) -> Self {
        Self::Spec(s.into())
    }
}

impl From<MagneticTensorPropertyName> for MagneticTensorInput {
    fn from(p: MagneticTensorPropertyName) -> Self {
        Self::Property(p)
    }
}

impl From<TensorPropertyName> for MagneticTensorInput {
    fn from(p: TensorPropertyName) -> Self {
        Self::Property(p.into())
    }
}

impl MagneticTensorInput {
    pub(crate) const fn resolve(self) -> (RawTensorSpec, Option<MagneticTensorPropertyName>) {
        match self {
            Self::Spec(s) => (s.to_raw(), None),
            Self::Property(p) => (p.raw_spec(), Some(p)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RawTensorSpec {
    pub rank: u8,
    pub kind: TensorKind,
    pub time_parity: TimeParity,
    pub intrinsic: IntrinsicSymmetry,
}

/// Symmetry-reduced form of a property tensor in C-order flat Cartesian components (`3^rank`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TensorForm {
    /// Tensor rank (`0` to `4`).
    pub rank: u8,
    /// Basis tensors of the invariant subspace in reduced row echelon form.
    pub basis: Vec<Vec<f64>>,
    /// Index tuples of the free parameters (one per basis tensor).
    pub parameters: Vec<Vec<usize>>,
    /// Linear constraints satisfied by every allowed tensor (`sum r * t = 0`).
    pub relations: Vec<Vec<f64>>,
    /// Largest absolute entry in `basis` (`0.0` when the tensor vanishes identically).
    #[cfg_attr(feature = "serde", serde(rename = "largestCoefficient"))]
    pub largest_coefficient: f64,
}

/// Rotation input for `rotate_tensors`: either one shared rotation or one rotation per tensor.
#[derive(Debug, Clone, PartialEq)]
pub enum RotationInput {
    /// One orthogonal 3×3 rotation applied to every tensor in the batch.
    Single(Mat3),
    /// Per-tensor orthogonal rotations (length must equal `tensors.len()`).
    List(Vec<Mat3>),
}

impl From<Mat3> for RotationInput {
    fn from(m: Mat3) -> Self {
        Self::Single(m)
    }
}

impl From<Vec<Mat3>> for RotationInput {
    fn from(v: Vec<Mat3>) -> Self {
        Self::List(v)
    }
}

impl From<&[Mat3]> for RotationInput {
    fn from(s: &[Mat3]) -> Self {
        Self::List(s.to_vec())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SignedPermutation {
    pub perm: Vec<usize>,
    pub sign: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum TensorRank {
    Zero,
    One,
    Two,
    Three,
    Four,
}

impl TensorRank {
    const fn as_u8(self) -> u8 {
        self as u8
    }

    pub(super) const fn as_usize(self) -> usize {
        self.as_u8() as usize
    }

    pub(super) const fn dimension(self) -> usize {
        3_usize.pow(self.as_u8() as u32)
    }
}

impl std::fmt::Display for TensorRank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_u8().fmt(f)
    }
}

pub(super) struct ValidatedTensorSpec {
    pub(super) rank: TensorRank,
    kind: TensorKind,
    time_parity: TimeParity,
    pub(super) intrinsic: IntrinsicSymmetry,
    permutations: Vec<SignedPermutation>,
}

impl ValidatedTensorSpec {
    pub(super) fn permutations(&self) -> &[SignedPermutation] {
        &self.permutations
    }
}

impl RawTensorSpec {
    pub(super) fn validate(self) -> Result<ValidatedTensorSpec> {
        let rank = match self.rank {
            0 => TensorRank::Zero,
            1 => TensorRank::One,
            2 => TensorRank::Two,
            3 => TensorRank::Three,
            4 => TensorRank::Four,
            _ => {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("Tensor rank must be 0 to 4, not {}", self.rank),
                ));
            }
        };
        Ok(ValidatedTensorSpec {
            rank,
            kind: self.kind,
            time_parity: self.time_parity,
            intrinsic: self.intrinsic,
            permutations: intrinsic_permutations(rank, self.intrinsic)?,
        })
    }
}

fn intrinsic_permutations(
    rank: TensorRank,
    intrinsic: IntrinsicSymmetry,
) -> Result<Vec<SignedPermutation>> {
    let rank = rank.as_usize();
    let swap = |a: usize, b: usize, sign: f64| -> SignedPermutation {
        let mut perm: Vec<usize> = (0..rank).collect();
        perm.swap(a, b);
        SignedPermutation { perm, sign }
    };
    let needs = |cond: bool, what: &str| -> Result<()> {
        if cond {
            Ok(())
        } else {
            Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("Intrinsic symmetry {intrinsic:?} needs {what}, not rank {rank}"),
            ))
        }
    };
    match intrinsic {
        IntrinsicSymmetry::None => Ok(Vec::new()),
        IntrinsicSymmetry::SymmetricFirstPair => {
            needs(rank >= 2, "rank 2 or more")?;
            Ok(vec![swap(0, 1, 1.0)])
        }
        IntrinsicSymmetry::SymmetricLastPair => {
            needs(rank >= 2, "rank 2 or more")?;
            Ok(vec![swap(rank - 2, rank - 1, 1.0)])
        }
        IntrinsicSymmetry::SymmetricPairs => {
            needs(rank == 4, "rank 4")?;
            Ok(vec![swap(0, 1, 1.0), swap(2, 3, 1.0)])
        }
        IntrinsicSymmetry::SymmetricPairsExchangeable => {
            needs(rank == 4, "rank 4")?;
            Ok(vec![
                swap(0, 1, 1.0),
                swap(2, 3, 1.0),
                SignedPermutation {
                    perm: vec![2, 3, 0, 1],
                    sign: 1.0,
                },
            ])
        }
        IntrinsicSymmetry::Antisymmetric => {
            needs(rank == 2, "rank 2")?;
            Ok(vec![swap(0, 1, -1.0)])
        }
        IntrinsicSymmetry::TotallySymmetric => {
            needs(rank >= 2, "rank 2 or more")?;
            Ok((0..(rank - 1)).map(|k| swap(k, k + 1, 1.0)).collect())
        }
    }
}

fn digits_table(rank: TensorRank) -> Vec<Vec<usize>> {
    let dim = rank.dimension();
    let rank = rank.as_usize();
    (0..dim)
        .map(|mut flat| {
            let mut d = vec![0_usize; rank];
            for k in (0..rank).rev() {
                d[k] = flat % 3;
                flat /= 3;
            }
            d
        })
        .collect()
}

fn perm_orbit(
    flat: usize,
    rank: usize,
    perms: &[SignedPermutation],
    digits: &[Vec<usize>],
) -> Option<Vec<(usize, f64)>> {
    let mut seen: HashMap<usize, f64> = HashMap::new();
    seen.insert(flat, 1.0);
    let mut stack = vec![flat];
    while let Some(cur) = stack.pop() {
        let cur_sign = seen[&cur];
        for p in perms {
            let mut next = 0_usize;
            for k in 0..rank {
                next = next * 3 + digits[cur][p.perm[k]];
            }
            let next_sign = cur_sign * p.sign;
            if let Some(&prev_sign) = seen.get(&next) {
                if (prev_sign - next_sign).abs() > 0.5 {
                    return None;
                }
            } else {
                seen.insert(next, next_sign);
                stack.push(next);
            }
        }
    }
    let mut out: Vec<(usize, f64)> = seen.into_iter().collect();
    out.sort_unstable_by_key(|&(f, _)| f);
    Some(out)
}

fn signed_operations(
    group: &[RawCartesianOperation],
    spec: &ValidatedTensorSpec,
) -> Vec<([f64; 9], f64)> {
    group
        .iter()
        .map(|op| {
            let m = [
                op.cartesian[0][0],
                op.cartesian[0][1],
                op.cartesian[0][2],
                op.cartesian[1][0],
                op.cartesian[1][1],
                op.cartesian[1][2],
                op.cartesian[2][0],
                op.cartesian[2][1],
                op.cartesian[2][2],
            ];
            let s_kind = if spec.kind == TensorKind::Axial {
                det(op.cartesian).signum()
            } else {
                1.0
            };
            let s_time = if spec.time_parity == TimeParity::Odd && op.time_reversal {
                -1.0
            } else {
                1.0
            };
            (m, s_kind * s_time)
        })
        .collect()
}

pub(super) fn allows_tensor(group: &[RawCartesianOperation], spec: &ValidatedTensorSpec) -> bool {
    let rank = spec.rank.as_usize();
    let dim = spec.rank.dimension();
    let digits = digits_table(spec.rank);
    let ops = signed_operations(group, spec);
    #[allow(clippy::cast_precision_loss)]
    let group_len = ops.len() as f64;
    let mut tr = 0.0_f64;

    for seed in 0..dim {
        let Some(members) = perm_orbit(seed, rank, spec.permutations(), &digits) else {
            continue;
        };
        if seed != members[0].0 {
            continue;
        }
        let mut diag = 0.0_f64;
        for &(m, sign) in &ops {
            for &(t_flat, t_sign) in &members {
                let o = &digits[t_flat];
                let mut acc = 0.0_f64;
                for &(s_flat, s_sign) in &members {
                    let i = &digits[s_flat];
                    let mut p = s_sign;
                    for r in 0..rank {
                        p *= m[o[r] * 3 + i[r]];
                    }
                    acc += p;
                }
                diag += t_sign * sign * acc;
            }
        }
        #[allow(clippy::cast_precision_loss)]
        {
            tr += diag / group_len / (members.len() as f64);
        }
        if tr >= 0.5 {
            return true;
        }
    }
    false
}

fn reduce_projections(
    spanning: &[Vec<f64>],
    dim: usize,
    deviation: f64,
    expected_rank: usize,
) -> Result<(Vec<Vec<f64>>, Vec<usize>)> {
    let start = (10.0 * deviation).max(PIVOT_EPSILON);
    let mut threshold = start;
    while threshold >= PIVOT_EPSILON * 0.999 {
        let (rows, pivots) = row_echelon_with_pivots(spanning, dim, Some(threshold));
        if pivots.len() == expected_rank {
            return Ok((rows, pivots));
        }
        threshold /= 10.0;
    }
    let mut threshold = start * 10.0;
    while threshold <= MAX_PIVOT_THRESHOLD {
        let (rows, pivots) = row_echelon_with_pivots(spanning, dim, Some(threshold));
        if pivots.len() == expected_rank {
            return Ok((rows, pivots));
        }
        threshold *= 10.0;
    }
    Err(SymcrysError::new(
        ErrorKind::InvalidGeometry,
        format!("Tensor form projections did not yield {expected_rank} independent components"),
    ))
}

fn snap_entry(x: f64) -> f64 {
    let r = (x * 12.0).round() / 12.0;
    if (x - r).abs() < SNAP_EPSILON {
        clean_zero(r)
    } else {
        clean_zero(x)
    }
}

fn project_tensor(
    group: &[RawCartesianOperation],
    spec: &ValidatedTensorSpec,
    deviation: f64,
) -> Result<TensorForm> {
    let rank = spec.rank.as_usize();
    let dim = spec.rank.dimension();
    let digits = digits_table(spec.rank);
    let ops = signed_operations(group, spec);
    #[allow(clippy::cast_precision_loss)]
    let inv_ops = 1.0 / (ops.len() as f64);

    let mut spanning = Vec::new();
    let mut tr = 0.0_f64;

    for seed in 0..dim {
        let Some(members) = perm_orbit(seed, rank, spec.permutations(), &digits) else {
            continue;
        };
        if seed != members[0].0 {
            continue;
        }
        let mut averaged = vec![0.0_f64; dim];
        for &(m, sign) in &ops {
            #[allow(clippy::needless_range_loop)]
            for out in 0..dim {
                let o = &digits[out];
                let mut acc = 0.0_f64;
                for &(s_flat, s_sign) in &members {
                    let i = &digits[s_flat];
                    let mut p = s_sign;
                    for r in 0..rank {
                        p *= m[o[r] * 3 + i[r]];
                    }
                    acc += p;
                }
                averaged[out] += sign * acc;
            }
        }
        for v in &mut averaged {
            *v *= inv_ops;
        }
        let diag: f64 = members.iter().map(|&(sf, ss)| ss * averaged[sf]).sum();
        #[allow(clippy::cast_precision_loss)]
        {
            tr += diag / (members.len() as f64);
        }
        if averaged.iter().any(|x| x.abs() >= EPSILON) {
            spanning.push(averaged);
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let expected_rank = tr.round().max(0.0) as usize;
    let (rows, pivots) = reduce_projections(&spanning, dim, deviation, expected_rank)?;
    let basis: Vec<Vec<f64>> = rows
        .into_iter()
        .map(|row| row.into_iter().map(snap_entry).collect())
        .collect();

    let pivot_set: HashSet<usize> = pivots.iter().copied().collect();
    let mut relations = Vec::new();
    for c in 0..dim {
        if pivot_set.contains(&c) {
            continue;
        }
        let mut rel = vec![0.0_f64; dim];
        rel[c] = 1.0;
        for (k, b) in basis.iter().enumerate() {
            if b[c] != 0.0 {
                rel[pivots[k]] = clean_zero(-b[c]);
            }
        }
        relations.push(rel);
    }

    let parameters = pivots.into_iter().map(|p| digits[p].clone()).collect();
    let largest_coefficient = basis
        .iter()
        .flat_map(|row| row.iter())
        .fold(0.0_f64, |acc, &x| acc.max(x.abs()));

    Ok(TensorForm {
        rank: spec.rank.as_u8(),
        basis,
        parameters,
        relations,
        largest_coefficient,
    })
}

pub(crate) fn caller_validated_group(
    operations: &[RawCartesianOperation],
    options: ToleranceOptions,
) -> Result<ValidatedGroup> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    ValidatedGroup::from_generators(operations, tolerance)
}

pub(crate) fn tensor_form_raw(
    key: MagneticPointGroupKey,
    spec: RawTensorSpec,
    options: &SettingOptions,
) -> Result<TensorForm> {
    let spec = spec.validate()?;
    let ops = operations_raw(key, options)?;
    let raw: Vec<RawCartesianOperation> = ops
        .iter()
        .map(|o| RawCartesianOperation::magnetic(o.cartesian, o.time_reversal))
        .collect();
    project_tensor(&raw, &spec, 0.0)
}

pub(crate) fn tensor_form_of_raw(
    operations: &[RawCartesianOperation],
    spec: RawTensorSpec,
    options: ToleranceOptions,
) -> Result<TensorForm> {
    let spec = spec.validate()?;
    let group = caller_validated_group(operations, options)?;
    project_tensor(group.operations(), &spec, group.deviation())
}

fn check_tensor_slice(tensor: &[f64], rank: TensorRank, who: &str) -> Result<()> {
    let dim = rank.dimension();
    if tensor.len() != dim {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "{who}: tensor of rank {rank} must have {dim} components, not {}",
                tensor.len()
            ),
        ));
    }
    if !tensor.iter().all(|x| x.is_finite()) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: tensor components must all be finite"),
        ));
    }
    Ok(())
}

fn rotate_one(
    tensor: &[f64],
    m: [f64; 9],
    factor: f64,
    rank: TensorRank,
    who: &str,
) -> Result<Vec<f64>> {
    let r = rank.as_u8();
    let dim = rank.dimension();
    let mut current: Vec<f64> = tensor.iter().map(|&x| clean_zero(x)).collect();
    for k in 0..r {
        let stride = 3_usize.pow(u32::from(r - 1 - k));
        let mut next = vec![0.0_f64; dim];
        for (flat, slot) in next.iter_mut().enumerate() {
            let a = (flat / stride) % 3;
            let base = flat - a * stride;
            *slot = m[a * 3] * current[base]
                + m[a * 3 + 1] * current[base + stride]
                + m[a * 3 + 2] * current[base + 2 * stride];
        }
        current = next;
    }
    for v in &mut current {
        let scaled = factor * *v;
        if !scaled.is_finite() {
            return Err(SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                format!("{who}: rotated tensor component overflows finite floating-point range"),
            ));
        }
        *v = clean_zero(scaled);
    }
    Ok(current)
}

pub(crate) fn rotate_tensor_raw(
    tensor: &[f64],
    rotation: Mat3,
    spec: RawTensorSpec,
    options: ToleranceOptions,
) -> Result<Vec<f64>> {
    let spec = spec.validate()?;
    let tol = options.resolve(ToleranceKind::Operations)?;
    check_orthogonal_within(rotation, "The rotation", tol)?;
    check_tensor_slice(tensor, spec.rank, "rotate_tensor")?;
    let factor = if spec.kind == TensorKind::Axial {
        det(rotation).signum()
    } else {
        1.0
    };
    let m = [
        rotation[0][0],
        rotation[0][1],
        rotation[0][2],
        rotation[1][0],
        rotation[1][1],
        rotation[1][2],
        rotation[2][0],
        rotation[2][1],
        rotation[2][2],
    ];
    rotate_one(tensor, m, factor, spec.rank, "rotate_tensor")
}

pub(crate) fn rotate_tensors_raw(
    tensors: &[Vec<f64>],
    rotation: &RotationInput,
    spec: RawTensorSpec,
    options: ToleranceOptions,
) -> Result<Vec<Vec<f64>>> {
    let spec = spec.validate()?;
    let tol = options.resolve(ToleranceKind::Operations)?;
    let prepared: Vec<([f64; 9], f64)> = match rotation {
        RotationInput::Single(r) => {
            check_orthogonal_within(*r, "The rotation", tol)?;
            let factor = if spec.kind == TensorKind::Axial {
                det(*r).signum()
            } else {
                1.0
            };
            vec![(
                [
                    r[0][0], r[0][1], r[0][2], r[1][0], r[1][1], r[1][2], r[2][0], r[2][1], r[2][2],
                ],
                factor,
            )]
        }
        RotationInput::List(list) => {
            if list.len() != tensors.len() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "{} tensors and {} rotations: pass one rotation for all, or one per tensor",
                        tensors.len(),
                        list.len()
                    ),
                ));
            }
            let mut out = Vec::with_capacity(list.len());
            for (i, &r) in list.iter().enumerate() {
                check_orthogonal_within(r, &format!("Rotation {i}"), tol)?;
                let factor = if spec.kind == TensorKind::Axial {
                    det(r).signum()
                } else {
                    1.0
                };
                out.push((
                    [
                        r[0][0], r[0][1], r[0][2], r[1][0], r[1][1], r[1][2], r[2][0], r[2][1],
                        r[2][2],
                    ],
                    factor,
                ));
            }
            out
        }
    };

    for t in tensors {
        check_tensor_slice(t, spec.rank, "rotate_tensors")?;
    }

    let per_tensor = matches!(rotation, RotationInput::List(_));
    tensors
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let (m, f) = prepared[if per_tensor { i } else { 0 }];
            rotate_one(t, m, f, spec.rank, "rotate_tensors")
        })
        .collect()
}

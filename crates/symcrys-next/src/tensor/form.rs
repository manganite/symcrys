//! The form of a tensor under a group: the group average of a unit tensor on each orbit of the
//! index symmetry projects it onto the invariant subspace, whose dimension is the trace of the
//! average; the reduced row echelon form of the projections is the basis, unique for the span.

use std::sync::OnceLock;

use super::property::TensorProperty;
use super::spec::{TensorKind, TensorRank, TensorSpec, TimeParity};
use crate::cartesian::CartesianOp;
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::error::{Error, Result};
use crate::op::TimeReversal;
use crate::tolerances::{
    ELIMINATION_EPSILON, EPSILON, FORM_DENOMINATOR, FORM_SNAP, MAX_PIVOT_THRESHOLD, PIVOT_EPSILON,
};

/// The form of a tensor under a group: which Cartesian components it may have and how they depend
/// on each other (symcrys `docs/conventions.md`, "Tensors"). A component is named by its flat
/// index, i₁·3ⁿ⁻¹ + … + iₙ with x, y, z = 0, 1, 2, the first index varying slowest.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct TensorForm {
    rank: TensorRank,
    basis: Box<[Box<[f64]>]>,
    parameters: Box<[Box<[u8]>]>,
    relations: Box<[Box<[f64]>]>,
    largest_coefficient: f64,
}

impl TensorForm {
    /// The rank.
    pub fn rank(&self) -> TensorRank {
        self.rank
    }

    /// The allowed tensors as the span of rows of 3ⁿ components in reduced row echelon form: one
    /// row per free parameter, 1 at its own component and 0 at the components of the others.
    /// Every allowed tensor is `Σₖ pₖ·basis[k]`, pₖ its component at `parameters[k]`. Empty if the
    /// tensor vanishes.
    #[must_use]
    pub fn basis(&self) -> &[Box<[f64]>] {
        &self.basis
    }

    /// The free parameters as index lists (`[0, 1, 1]` for xyy), one per row of the basis: each
    /// the lowest component independent of those before it.
    #[must_use]
    pub fn parameters(&self) -> &[Box<[u8]>] {
        &self.parameters
    }

    /// One row r per component c that is not a parameter, ascending, with Σ r·t = 0 for every
    /// allowed tensor t: `t_c − Σₖ basis[k][c]·t_{parameters[k]} = 0`; a row with a single 1 says the
    /// component vanishes.
    #[must_use]
    pub fn relations(&self) -> &[Box<[f64]>] {
        &self.relations
    }

    /// The largest magnitude of an entry of the basis, 0 if the tensor vanishes: how much the basis
    /// amplifies an error of the parameters; 1 or 2 for every point group in every setting.
    #[must_use]
    pub fn largest_coefficient(&self) -> f64 {
        self.largest_coefficient
    }
}

/// The indices of each flat index at a rank, the first index first.
fn digits(rank: usize) -> Vec<Vec<usize>> {
    let dim = 3_usize.pow(u32::try_from(rank).expect("rank 0 to 4"));
    (0..dim)
        .map(|flat| {
            (0..rank)
                .map(|k| flat / 3_usize.pow(u32::try_from(rank - 1 - k).expect("rank")) % 3)
                .collect()
        })
        .collect()
}

/// The flat indices reached from `flat` by the signed permutations, each with the product of the
/// signs on the way; none if one is reached with both signs (it vanishes).
fn orbit(flat: usize, d: &[Vec<usize>], perms: &[(Vec<usize>, f64)]) -> Option<Vec<(usize, f64)>> {
    let rank = d[0].len();
    let mut seen: Vec<(usize, f64)> = vec![(flat, 1.0)];
    let mut stack = vec![flat];
    while let Some(cur) = stack.pop() {
        let cur_sign = seen.iter().find(|s| s.0 == cur).expect("seen").1;
        for (perm, sign) in perms {
            let next = (0..rank).fold(0, |acc, k| acc * 3 + d[cur][perm[k]]);
            let next_sign = cur_sign * sign;
            match seen.iter().find(|s| s.0 == next) {
                None => {
                    seen.push((next, next_sign));
                    stack.push(next);
                }
                // The signs are ±1 exactly.
                Some(&(_, known)) if known.to_bits() != next_sign.to_bits() => return None,
                Some(_) => {}
            }
        }
    }
    Some(seen)
}

/// The flat matrices of a group with the sign each gives a tensor of the specification.
pub(crate) fn signed<T: TimeReversal>(
    group: &[CartesianOp<T>],
    spec: TensorSpec,
) -> Vec<([f64; 9], f64)> {
    group
        .iter()
        .map(|op| {
            let m = op.matrix().rows();
            let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
                - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
            let axial = if spec.kind() == TensorKind::Axial && det < 0.0 {
                -1.0
            } else {
                1.0
            };
            let odd = if spec.time_parity() == TimeParity::Odd && op.reverses_time() {
                -1.0
            } else {
                1.0
            };
            let flat: [f64; 9] = std::array::from_fn(|k| m[k / 3][k % 3]);
            (flat, axial * odd)
        })
        .collect()
}

/// The reduced row echelon form of the span of `vectors`, its pivots ascending: an entry below the
/// threshold is no pivot, one below [`ELIMINATION_EPSILON`] is not eliminated and set to zero.
fn row_echelon(vectors: &[Vec<f64>], dim: usize, threshold: f64) -> (Vec<Vec<f64>>, Vec<usize>) {
    let mut m: Vec<Vec<f64>> = vectors.to_vec();
    let mut pivots = Vec::new();
    let mut row = 0;
    for c in 0..dim {
        if row == m.len() {
            break;
        }
        let mut pivot = row;
        for r in row + 1..m.len() {
            if m[r][c].abs() > m[pivot][c].abs() {
                pivot = r;
            }
        }
        if m[pivot][c].abs() < threshold {
            continue;
        }
        m.swap(row, pivot);
        let p = m[row][c];
        for x in &mut m[row] {
            *x /= p;
        }
        let pivot_row = m[row].clone();
        for (r, other) in m.iter_mut().enumerate() {
            if r == row || other[c].abs() < ELIMINATION_EPSILON {
                continue;
            }
            let f = other[c];
            for (x, y) in other.iter_mut().zip(&pivot_row) {
                *x -= f * y;
            }
        }
        pivots.push(c);
        row += 1;
    }
    m.truncate(row);
    for (k, r) in m.iter_mut().enumerate() {
        for (j, x) in r.iter_mut().enumerate() {
            if j == pivots[k] {
                *x = 1.0;
            } else if pivots.contains(&j) || x.abs() < ELIMINATION_EPSILON {
                *x = 0.0;
            }
        }
    }
    (m, pivots)
}

/// An entry within [`FORM_SNAP`] of a multiple of 1/[`FORM_DENOMINATOR`] set to it.
fn snap(x: f64) -> f64 {
    let r = (x * FORM_DENOMINATOR).round() / FORM_DENOMINATOR;
    if (x - r).abs() < FORM_SNAP {
        r + 0.0
    } else {
        x
    }
}

/// The form of a tensor of the specification under a group given as all its elements, which lie
/// `deviation` from the operations they were made from (0 for a group of the catalogue).
///
/// # Panics
///
/// Where the projections give no basis of the dimension of the invariant subspace at any pivot
/// threshold, a fault of the crate.
pub(crate) fn form_of(ops: &[([f64; 9], f64)], spec: TensorSpec, deviation: f64) -> TensorForm {
    let rank = spec.rank().value();
    let d = digits(rank);
    let dim = d.len();
    let perms = spec.intrinsic().permutations(spec.rank());
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut spanning: Vec<Vec<f64>> = Vec::new();
    let mut trace = 0.0;
    for seed in 0..dim {
        let Some(members) = orbit(seed, &d, &perms) else {
            continue;
        };
        if members.iter().any(|m| m.0 < seed) {
            continue;
        }
        let mut averaged = vec![0.0; dim];
        for (m, sign) in ops {
            for (out, o) in d.iter().enumerate() {
                let mut acc = 0.0;
                for &(flat, s) in &members {
                    let i = &d[flat];
                    let mut p = s;
                    for r in 0..rank {
                        p *= m[o[r] * 3 + i[r]];
                    }
                    acc += p;
                }
                averaged[out] += sign * acc;
            }
        }
        for x in &mut averaged {
            *x /= order;
        }
        #[allow(clippy::cast_precision_loss)]
        let size = members.len() as f64;
        trace += members.iter().map(|&(f, s)| s * averaged[f]).sum::<f64>() / size;
        if averaged.iter().any(|x| x.abs() >= EPSILON) {
            spanning.push(averaged);
        }
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let dimension = trace.round().max(0.0) as usize;
    // The pivots at 10 × the deviation first, then tenfold lower, then higher, until they are as
    // many as the invariant subspace has dimensions.
    let start = (10.0 * deviation).max(PIVOT_EPSILON);
    let mut thresholds = Vec::new();
    let mut t = start;
    while t >= PIVOT_EPSILON * 0.999 {
        thresholds.push(t);
        t /= 10.0;
    }
    let mut t = start * 10.0;
    while t <= MAX_PIVOT_THRESHOLD {
        thresholds.push(t);
        t *= 10.0;
    }
    let (rows, pivots) = thresholds
        .into_iter()
        .map(|t| row_echelon(&spanning, dim, t))
        .find(|(_, p)| p.len() == dimension)
        .expect("the projections give a basis of the dimension of the invariant subspace");
    let basis: Vec<Vec<f64>> = rows
        .iter()
        .map(|r| r.iter().map(|&x| snap(x)).collect())
        .collect();
    let relations: Vec<Box<[f64]>> = (0..dim)
        .filter(|c| !pivots.contains(c))
        .map(|c| {
            let mut row = vec![0.0; dim];
            row[c] = 1.0;
            for (b, &p) in basis.iter().zip(&pivots) {
                if b[c] != 0.0 {
                    row[p] = -b[c];
                }
            }
            row.into()
        })
        .collect();
    let largest_coefficient = basis.iter().flatten().fold(0.0_f64, |m, x| m.max(x.abs()));
    TensorForm {
        rank: spec.rank(),
        parameters: pivots
            .iter()
            .map(|&p| {
                d[p].iter()
                    .map(|&x| u8::try_from(x).expect("an index is 0, 1 or 2"))
                    .collect()
            })
            .collect(),
        basis: basis.into_iter().map(Into::into).collect(),
        relations: relations.into(),
        largest_coefficient,
    }
}

/// Whether a group allows a non-zero tensor of the specification: the trace of the group average
/// on the tensors of the index symmetry, summed orbit by orbit, reaches 1/2.
pub(crate) fn allows(ops: &[([f64; 9], f64)], spec: TensorSpec) -> bool {
    let rank = spec.rank().value();
    let d = digits(rank);
    let perms = spec.intrinsic().permutations(spec.rank());
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut trace = 0.0;
    for seed in 0..d.len() {
        let Some(members) = orbit(seed, &d, &perms) else {
            continue;
        };
        if members.iter().any(|m| m.0 < seed) {
            continue;
        }
        let mut diagonal = 0.0;
        for (m, sign) in ops {
            for &(t_flat, t_sign) in &members {
                let o = &d[t_flat];
                let mut acc = 0.0;
                for &(s_flat, s_sign) in &members {
                    let i = &d[s_flat];
                    let mut p = s_sign;
                    for r in 0..rank {
                        p *= m[o[r] * 3 + i[r]];
                    }
                    acc += p;
                }
                diagonal += t_sign * sign * acc;
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let size = members.len() as f64;
        trace += diagonal / order / size;
        if trace >= 0.5 {
            return true;
        }
    }
    false
}

type Forms = Box<[Box<[OnceLock<TensorForm>]>]>;

static CLASSES: Cache<CrystalClass, Forms> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Forms> = Cache::new();

fn empty(settings: usize) -> Forms {
    (0..settings)
        .map(|_| (0..TensorSpec::COUNT).map(|_| OnceLock::new()).collect())
        .collect()
}

/// Refuses a time-odd tensor in a crystal class, which has no time reversal to tell it apart.
fn time_even(spec: TensorSpec) -> Result<()> {
    if spec.time_parity() == TimeParity::Odd {
        return Err(Error::InvalidInput {
            operation: "tensor form",
            reason: "a crystal class takes time-even tensors only; ask the magnetic point group \
                     (MagneticPointGroup) for a time-odd one",
        });
    }
    Ok(())
}

impl Setting<CrystalClass> {
    /// The form of a time-even tensor under the class in this setting, in the Cartesian frame of
    /// [`cartesian_operations`](Self::cartesian_operations); computed once.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a time-odd specification.
    pub fn tensor_form(self, spec: TensorSpec) -> Result<&'static TensorForm> {
        time_even(spec)?;
        let all = CLASSES.get(self.key(), |c| empty(c.settings().len()));
        Ok(all[self.index() - 1][spec.ordinal()]
            .get_or_init(|| form_of(&signed(self.cartesian_operations(), spec), spec, 0.0)))
    }

    /// Whether the class allows the property: a non-zero tensor of its specification.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a time-odd property, a question of the magnetic point groups.
    pub fn allows_property(self, property: TensorProperty) -> Result<bool> {
        let spec = property.spec();
        time_even(spec)?;
        Ok(allows(&signed(self.cartesian_operations(), spec), spec))
    }

    /// The time-even properties the class allows, in the order of [`TensorProperty::ALL`].
    #[must_use]
    pub fn allowed_properties(self) -> Vec<TensorProperty> {
        TensorProperty::ALL
            .into_iter()
            .filter(|p| self.allows_property(*p).unwrap_or(false))
            .collect()
    }
}

impl Setting<MagneticPointGroup> {
    /// The form of a tensor under the group in this setting; a time-odd tensor changes sign under
    /// an operation with time reversal. Computed once.
    pub fn tensor_form(self, spec: TensorSpec) -> &'static TensorForm {
        let all = MAGNETIC.get(self.key(), |g| empty(g.settings().len()));
        all[self.index() - 1][spec.ordinal()]
            .get_or_init(|| form_of(&signed(self.cartesian_operations(), spec), spec, 0.0))
    }

    /// Whether the group allows the property.
    #[must_use]
    pub fn allows_property(self, property: TensorProperty) -> bool {
        let spec = property.spec();
        allows(&signed(self.cartesian_operations(), spec), spec)
    }

    /// The properties the group allows, in the order of [`TensorProperty::ALL`].
    #[must_use]
    pub fn allowed_properties(self) -> Vec<TensorProperty> {
        TensorProperty::ALL
            .into_iter()
            .filter(|&p| self.allows_property(p))
            .collect()
    }
}

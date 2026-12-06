//! The form of a tensor under a group of N dimensions: the group average of a unit tensor on each
//! orbit of the index symmetry projects it onto the invariant subspace, whose dimension is the
//! trace of the average; the reduced row echelon form of the projections is the basis, unique for
//! the span.

use std::sync::OnceLock;

use super::property::{MagneticTensorProperty, TensorProperty};
use super::spec::{MagneticTensorSpec, TensorKind, TensorRank, TensorSpec, TimeParity};
use crate::cartesian::{CartesianGroup, CartesianOp, is_proper};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::op::{Magnetic, NonMagnetic, TimeReversal};
use crate::tolerances::{
    ELIMINATION_EPSILON, EPSILON, FORM_DENOMINATOR, FORM_SNAP, MAX_PIVOT_THRESHOLD, PIVOT_EPSILON,
};
use family::Tensors as _;

/// The form of a tensor under a group of N dimensions: which Cartesian components it may have and
/// how they depend on each other (`docs/conventions.md`, "Tensors"). A component is named by
/// its flat index in base N, i₁·Nⁿ⁻¹ + … + iₙ with the indices x, y, z = 0, 1, 2 (x = 0 in one
/// dimension, x, y = 0, 1 in two), the first index varying slowest; a form under a point group of
/// three dimensions has 3ⁿ components.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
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

    /// The allowed tensors as the span of rows of Nⁿ components in reduced row echelon form: one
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

/// The indices of each flat index in base N at a rank, the first index first.
fn digits<const N: usize>(rank: usize) -> Vec<Vec<usize>> {
    (0..component_count::<N>(rank))
        .map(|flat| index_digits::<N>(flat, rank))
        .collect()
}

/// The indices of the flat index `flat` in base N at a rank, the first index first.
pub(crate) fn index_digits<const N: usize>(flat: usize, rank: usize) -> Vec<usize> {
    (0..rank)
        .map(|k| flat / N.pow(u32::try_from(rank - 1 - k).expect("rank")) % N)
        .collect()
}

/// The flat index in base N of the indices `digits`, the first index the slowest.
#[cfg(test)]
pub(crate) fn index_flat<const N: usize>(digits: &[usize]) -> usize {
    digits.iter().fold(0, |acc, &d| acc * N + d)
}

/// The number of components of a tensor of rank `rank` in N dimensions, Nⁿ.
pub(crate) fn component_count<const N: usize>(rank: usize) -> usize {
    N.pow(u32::try_from(rank).expect("a rank of at most 4"))
}

/// The flat indices in base N reached from `flat` by the signed permutations of the index
/// symmetry, each with the product of the signs on the way, every pair of index and sign once,
/// depth first: the orbit of a component under the index symmetry. A component reached with both
/// signs vanishes.
///
/// It is not the engine of orbits of the symmetry groups (`group::action`), which takes a list of
/// all elements: the index symmetry is no symmetry group of the crystal but signed permutations of
/// the places of the tensor, given by generators.
pub(crate) fn signed_orbit<const N: usize>(
    flat: usize,
    rank: usize,
    perms: &[(Vec<usize>, f64)],
) -> Vec<(usize, f64)> {
    let mut seen: Vec<(usize, f64)> = vec![(flat, 1.0)];
    let mut stack = vec![(flat, 1.0)];
    while let Some((cur, cur_sign)) = stack.pop() {
        let d = index_digits::<N>(cur, rank);
        for (perm, sign) in perms {
            let next = (0..rank).fold(0, |acc, k| acc * N + d[perm[k]]);
            // The signs are ±1 exactly.
            let entry = (next, cur_sign * sign);
            if !seen
                .iter()
                .any(|e| e.0 == entry.0 && e.1.to_bits() == entry.1.to_bits())
            {
                seen.push(entry);
                stack.push(entry);
            }
        }
    }
    seen
}

/// The orbit of `flat` under the index symmetry ([`signed_orbit`]); none if a component is
/// reached with both signs (it vanishes).
fn orbit<const N: usize>(
    flat: usize,
    rank: usize,
    perms: &[(Vec<usize>, f64)],
) -> Option<Vec<(usize, f64)>> {
    let seen = signed_orbit::<N>(flat, rank, perms);
    let conflict = seen
        .iter()
        .enumerate()
        .any(|(i, a)| seen[..i].iter().any(|b| b.0 == a.0));
    (!conflict).then_some(seen)
}

/// The matrices of a group with the sign each gives a tensor of the specification: det R for an
/// axial tensor, −1 for an operation with time reversal where the tensor is time-odd.
pub(crate) fn signed<const N: usize, T: TimeReversal>(
    group: &[CartesianOp<N, T>],
    spec: TensorSpec,
    time_odd: bool,
) -> Vec<(Matrix<f64, N>, f64)> {
    group
        .iter()
        .map(|op| {
            let m = op.matrix();
            let axial = if spec.kind() == TensorKind::Axial && !is_proper(m) {
                -1.0
            } else {
                1.0
            };
            let odd = if time_odd && op.reverses_time() {
                -1.0
            } else {
                1.0
            };
            (*m, axial * odd)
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
/// # Errors
///
/// [`Error::FormUnresolved`] where the projections give no basis of the dimension of the
/// invariant tensors at any pivot threshold.
pub(crate) fn form_of<const N: usize>(
    ops: &[(Matrix<f64, N>, f64)],
    spec: TensorSpec,
    deviation: f64,
) -> Result<TensorForm> {
    let rank = spec.rank().value();
    let d = digits::<N>(rank);
    let dim = d.len();
    let perms = spec.intrinsic().permutations(spec.rank());
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut spanning: Vec<Vec<f64>> = Vec::new();
    let mut trace = 0.0;
    for seed in 0..dim {
        let Some(members) = orbit::<N>(seed, rank, &perms) else {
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
                        p *= m[(o[r], i[r])];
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
    // 0.999: the tenfold steps from a power of ten reach PIVOT_EPSILON itself despite rounding.
    while t >= PIVOT_EPSILON * 0.999 {
        thresholds.push(t);
        t /= 10.0;
    }
    let mut t = start * 10.0;
    while t <= MAX_PIVOT_THRESHOLD {
        thresholds.push(t);
        t *= 10.0;
    }
    let Some((rows, pivots)) = thresholds
        .iter()
        .map(|&t| row_echelon(&spanning, dim, t))
        .find(|(_, p)| p.len() == dimension)
    else {
        return Err(Error::FormUnresolved {
            dimension,
            pivots: row_echelon(&spanning, dim, start).1.len(),
        });
    };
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
    Ok(TensorForm {
        rank: spec.rank(),
        parameters: pivots
            .iter()
            .map(|&p| {
                d[p].iter()
                    .map(|&x| u8::try_from(x).expect("an index is below the dimension"))
                    .collect()
            })
            .collect(),
        basis: basis.into_iter().map(Into::into).collect(),
        relations: relations.into(),
        largest_coefficient,
    })
}

/// The properties of `all` that the operations allow, in the order of `all`: those of whose
/// specification they leave a non-zero tensor, `spec` giving the specification of a property and
/// whether it is time-odd.
fn allowed<const N: usize, T: TimeReversal, P: Copy, C: FromIterator<P>>(
    ops: &[CartesianOp<N, T>],
    all: impl IntoIterator<Item = P>,
    spec: impl Fn(P) -> (TensorSpec, bool),
) -> C {
    all.into_iter()
        .filter(|&p| {
            let (spec, odd) = spec(p);
            allows(&signed(ops, spec, odd), spec)
        })
        .collect()
}

/// Whether a group allows a non-zero tensor of the specification: the trace of the group average
/// on the tensors of the index symmetry, summed orbit by orbit, reaches 1/2.
pub(crate) fn allows<const N: usize>(ops: &[(Matrix<f64, N>, f64)], spec: TensorSpec) -> bool {
    let rank = spec.rank().value();
    let d = digits::<N>(rank);
    let perms = spec.intrinsic().permutations(spec.rank());
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut trace = 0.0;
    for seed in 0..d.len() {
        let Some(members) = orbit::<N>(seed, rank, &perms) else {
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
                        p *= m[(o[r], i[r])];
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

/// The forms of the tensors of the settings of a group, per setting and specification, each
/// computed on the first call.
pub(crate) type Forms = Box<[Box<[OnceLock<TensorForm>]>]>;

fn empty(settings: usize, specs: usize) -> Forms {
    (0..settings)
        .map(|_| (0..specs).map(|_| OnceLock::new()).collect())
        .collect()
}

/// What a family of point groups gives the tensor forms of its settings and the properties its
/// groups allow: implemented by the families of the catalogue whose settings have Cartesian
/// operations, with their caches (the module `tensors` of each family in the catalogue).
pub(crate) trait TensorFamily<T: family::Tensors>: PointGroupKey {
    /// The cache of the tensor forms of the settings of the family.
    fn forms() -> &'static Cache<Self, Forms>;

    /// The cache of the properties each group of the family allows.
    fn properties() -> &'static Cache<Self, Box<[T::Property]>>;
}

pub(crate) mod family {
    use super::{TensorFamily, TensorForm, allowed, empty, form_of, signed};
    use crate::cartesian::CartesianFamily;
    use crate::catalogue::{PointGroupKey, Setting};
    use crate::op::{Magnetic, NonMagnetic, TimeReversal};
    use crate::tensor::spec::TimeParity;
    use crate::tensor::{MagneticTensorProperty, MagneticTensorSpec, TensorProperty, TensorSpec};

    /// The properties of a family of groups, with the number of its tensor specifications.
    pub trait Property:
        Copy + Send + Sync + std::panic::RefUnwindSafe + std::panic::UnwindSafe + 'static
    {
        /// The number of tensor specifications of the family.
        const SPECIFICATIONS: usize;
    }

    impl Property for TensorProperty {
        const SPECIFICATIONS: usize = TensorSpec::COUNT;
    }

    impl Property for MagneticTensorProperty {
        const SPECIFICATIONS: usize = MagneticTensorSpec::COUNT;
    }

    /// The tensors asked of the groups with time reversal T: the specifications of their tensors
    /// and the properties they allow or not.
    pub trait Tensors: TimeReversal {
        /// The specification of a tensor: [`TensorSpec`] without time reversal,
        /// [`MagneticTensorSpec`] with it.
        type Spec: Copy;

        /// A property: [`TensorProperty`] without time reversal, [`MagneticTensorProperty`] with
        /// it.
        type Property: Property;

        /// Every property, in its order.
        const PROPERTIES: &'static [Self::Property];

        /// The tensor of a specification, whether it is time-odd, and the ordinal of the
        /// specification.
        fn resolve(spec: Self::Spec) -> (TensorSpec, bool, usize);

        /// The tensor of a property and whether it is time-odd.
        fn of_property(property: Self::Property) -> (TensorSpec, bool);
    }

    impl Tensors for NonMagnetic {
        type Spec = TensorSpec;
        type Property = TensorProperty;
        const PROPERTIES: &'static [TensorProperty] = &TensorProperty::ALL;

        fn resolve(spec: TensorSpec) -> (TensorSpec, bool, usize) {
            (spec, false, spec.ordinal())
        }

        fn of_property(property: TensorProperty) -> (TensorSpec, bool) {
            (property.spec(), false)
        }
    }

    impl Tensors for Magnetic {
        type Spec = MagneticTensorSpec;
        type Property = MagneticTensorProperty;
        const PROPERTIES: &'static [MagneticTensorProperty] = &MagneticTensorProperty::ALL;

        fn resolve(spec: MagneticTensorSpec) -> (TensorSpec, bool, usize) {
            let odd = spec.time_parity() == TimeParity::Odd;
            (spec.spec(), odd, spec.ordinal())
        }

        fn of_property(property: MagneticTensorProperty) -> (TensorSpec, bool) {
            let (spec, odd, _) = Self::resolve(property.spec());
            (spec, odd)
        }
    }

    /// The families of point groups whose settings have tensor forms in dimension N, with time
    /// reversal T: the crystal classes and the magnetic point groups.
    pub trait TensorForms<const N: usize, T: Tensors>: PointGroupKey {
        /// The form of a tensor under a setting.
        fn tensor_form_of(setting: Setting<Self>, spec: T::Spec) -> &'static TensorForm;

        /// The properties a group allows, in the order of the properties of the family.
        fn allowed_properties_of(key: Self) -> &'static [T::Property];
    }

    impl<K, const N: usize, T> TensorForms<N, T> for K
    where
        K: TensorFamily<T> + CartesianFamily<N, T>,
        T: Tensors,
    {
        fn tensor_form_of(setting: Setting<Self>, spec: T::Spec) -> &'static TensorForm {
            let all = K::forms().get(setting.key(), |key| {
                empty(K::settings_of(key).len(), T::Property::SPECIFICATIONS)
            });
            let (spec, odd, ordinal) = T::resolve(spec);
            all[setting.index() - 1][ordinal].get_or_init(|| {
                form_of(
                    &signed(K::cartesian_operations_of(setting), spec, odd),
                    spec,
                    0.0,
                )
                .expect("every form of the catalogue resolves")
            })
        }

        fn allowed_properties_of(key: Self) -> &'static [T::Property] {
            K::properties().get(key, |key| {
                let ops = K::cartesian_operations_of(K::settings_of(key)[0]);
                allowed(ops, T::PROPERTIES.iter().copied(), T::of_property)
            })
        }
    }
}

impl<K: PointGroupKey> Setting<K> {
    /// The form of a tensor under the group in this setting, in the Cartesian frame of
    /// [`cartesian_operations`](Self::cartesian_operations); computed once. A crystal class takes
    /// a [`TensorSpec`], time-even; a magnetic point group a [`MagneticTensorSpec`], whose
    /// time-odd tensor changes sign under an operation with time reversal. Asked of the families
    /// whose settings have Cartesian operations: the crystal classes and the magnetic point
    /// groups.
    ///
    /// # Panics
    ///
    /// Never: every form of the catalogue resolves, which the tests check for every specification
    /// in every setting.
    pub fn tensor_form<const N: usize, T: family::Tensors>(
        self,
        spec: T::Spec,
    ) -> &'static TensorForm
    where
        K: family::TensorForms<N, T>,
    {
        K::tensor_form_of(self, spec)
    }
}

/// The form kept with a caller's group, computed on the first call: the group keeps one form per
/// specification of its family.
fn kept_form<const N: usize, T: family::Tensors>(
    group: &CartesianGroup<N, T>,
    spec: TensorSpec,
    time_odd: bool,
    index: usize,
) -> Result<&TensorForm> {
    // One thread computes it; the others wait for its result, the refusal too.
    kept(group).forms[index]
        .get_or_init(|| {
            form_of(
                &signed(group.exact_operations(), spec, time_odd),
                spec,
                group.deviation(),
            )
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// What a caller's group keeps of its tensors: its form of each specification, or the refusal to
/// give one, and the properties it allows, each computed on the first call.
struct Kept<P> {
    forms: Box<[OnceLock<Result<TensorForm>>]>,
    properties: OnceLock<Box<[P]>>,
}

/// What the group keeps, made empty on the first call.
fn kept<const N: usize, T: family::Tensors>(group: &CartesianGroup<N, T>) -> &Kept<T::Property> {
    group.memo().get_or_init(|| Kept {
        forms: (0..<T::Property as family::Property>::SPECIFICATIONS)
            .map(|_| OnceLock::new())
            .collect(),
        properties: OnceLock::new(),
    })
}

impl<const N: usize> CartesianGroup<N, NonMagnetic> {
    /// The form of a time-even tensor under the group made exact, in the caller's frame, its
    /// components numbered in base N ([`TensorForm`]); computed once and kept with the group.
    /// Pivots of the size of the deviation of the caller's operations from the group made exact
    /// are not taken as independent: the pivot threshold
    /// starts at ten times the deviation (at least 10⁻⁷) and is lowered tenfold, then raised to
    /// 10⁻², until the pivots are as many as the invariant tensors have dimensions
    /// (`docs/conventions.md`, "Tensors").
    ///
    /// # Errors
    ///
    /// [`Error::FormUnresolved`] where no threshold gives that number of pivots; the refusal is
    /// kept with the group too.
    pub fn tensor_form(&self, spec: TensorSpec) -> Result<&TensorForm> {
        kept_form(self, spec, false, spec.ordinal())
    }
}

impl CartesianGroup<3, NonMagnetic> {
    /// Whether the group made exact allows the property: a non-zero tensor of its specification.
    #[must_use]
    pub fn allows_property(&self, property: TensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The properties the group allows, in the order of [`TensorProperty::ALL`]; computed once
    /// and kept with the group.
    #[must_use]
    pub fn allowed_properties(&self) -> &[TensorProperty] {
        kept(self).properties.get_or_init(|| {
            let ops = self.exact_operations();
            allowed(ops, TensorProperty::ALL, NonMagnetic::of_property)
        })
    }
}

impl<const N: usize> CartesianGroup<N, Magnetic> {
    /// The form of a tensor under the group made exact, in the caller's frame, its components
    /// numbered in base N; a time-odd tensor changes sign under an operation with time reversal.
    /// Computed once and kept with the group, with the pivot threshold of the tensor form of a
    /// group without time reversal.
    ///
    /// # Errors
    ///
    /// [`Error::FormUnresolved`] where no threshold gives as many pivots as the invariant tensors
    /// have dimensions; the refusal is kept with the group too.
    pub fn tensor_form(&self, spec: MagneticTensorSpec) -> Result<&TensorForm> {
        let odd = spec.time_parity() == TimeParity::Odd;
        kept_form(self, spec.spec(), odd, spec.ordinal())
    }
}

impl CartesianGroup<3, Magnetic> {
    /// Whether the group made exact allows the property.
    #[must_use]
    pub fn allows_property(&self, property: MagneticTensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The properties the group allows, in the order of [`MagneticTensorProperty::ALL`]; computed
    /// once and kept with the group.
    #[must_use]
    pub fn allowed_properties(&self) -> &[MagneticTensorProperty] {
        kept(self).properties.get_or_init(|| {
            let ops = self.exact_operations();
            allowed(ops, MagneticTensorProperty::ALL, Magnetic::of_property)
        })
    }
}

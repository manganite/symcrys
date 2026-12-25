//! The form of a tensor under a group of N dimensions: the group average of a unit tensor on each
//! orbit of the intrinsic symmetry projects it onto the invariant subspace, whose dimension is the
//! trace of the average; the reduced row echelon form of the projections is the basis, unique for
//! the span.

use std::sync::OnceLock;

use super::classes::{ComponentClass, Resolved, component_classes};
use super::orbits::PlaceOrbits;
use super::property::{MagneticTensorProperty, TensorProperty};
use super::spec::{MagneticTensorSpec, TensorKind, TensorRank, TensorSpec};
use crate::cartesian::{CartesianGroup, CartesianOp, is_proper};
use crate::catalogue::{Cache, PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::op::{Magnetic, NonMagnetic, TimeReversal};
use crate::tolerances::{
    EXACT_GROUP_RESIDUAL, FIT_PASSES, FORM_DENOMINATOR, FORM_SNAP, ROUNDED_ENTRY,
    form_pivot_threshold,
};

/// The operation of an error of a tensor form, which the public method that asks for it names
/// after itself.
const OPERATION: &str = "tensor form";

/// The form of a property tensor under a point group of space: which components vanish, which are
/// independent, and how the others follow from these.
///
/// The components belong to Cartesian axes x, y, z, those of the setting
/// ([`Setting::cartesian_operations`]) or of the matrices of a caller's group. A tensor of rank n
/// has 3ⁿ of them, listed with the last index varying fastest (xx, xy, xz, yx, … at rank 2). Given
/// by [`Setting::tensor_form`] and [`CartesianGroup::tensor_form`].
// A component is numbered by its flat index in base 3, i₁·3ⁿ⁻¹ + … + iₙ
// (`docs/process/conventions.md`, "Tensors").
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct TensorForm {
    rank: TensorRank,
    basis: Box<[Box<[f64]>]>,
    parameters: Box<[Box<[u8]>]>,
    relations: Box<[Box<[f64]>]>,
    component_classes: Box<[ComponentClass]>,
}

impl TensorForm {
    /// The rank of the tensor.
    pub fn rank(&self) -> TensorRank {
        self.rank
    }

    /// The allowed tensors as rows of components, one row per independent component: every allowed
    /// tensor is the sum of the rows, each times the value of its independent component.
    ///
    /// A row lists the 3ⁿ components of a tensor: 1 at its own independent component, 0 at the
    /// other independent ones, and at each dependent component the factor with which it follows.
    /// There is no row where the tensor vanishes. Under a setting each factor is 0, 1/3, ±1/2, ±1 or
    /// ±2, as the nearest `f64`; under a caller's group it carries the rounding of the matrices, and
    /// in a frame slightly tilted against that of a setting some factors are large, so that rounded
    /// values of the independent components lose the others: turn the basis of the setting there
    /// ([`Tensor::rotated`](crate::Tensor::rotated)).
    #[must_use]
    pub fn basis(&self) -> &[Box<[f64]>] {
        &self.basis
    }

    /// The independent components, one per row of [`basis`](Self::basis), each by its indices, 0,
    /// 1, 2 for x, y, z: `[0, 1, 1]` is xyy.
    ///
    /// They are the first components, in the order of the list, that do not follow from those
    /// before them. A printed table may take others for the same form. In a frame slightly tilted
    /// against that of a setting they are nearly dependent ([`basis`](Self::basis)).
    #[must_use]
    pub fn parameters(&self) -> &[Box<[u8]>] {
        &self.parameters
    }

    /// The equations that the dependent components satisfy, one row for each of them: a row holds
    /// coefficients c with Σ c·t = 0 over the components t of every allowed tensor.
    ///
    /// The rows are in the order of the components. The coefficient is 1 at the component itself; a
    /// row with this 1 alone says that the component vanishes.
    #[must_use]
    pub fn relations(&self) -> &[Box<[f64]>] {
        &self.relations
    }

    /// The components that do not vanish, in classes: those of a class are the same up to a factor
    /// in every allowed tensor, under a setting nearly always equal, or equal and opposite
    /// ([`ComponentClass::factors`]).
    ///
    /// This is what a scheme of the form shows, and a list of its relations: equal components in
    /// one class, a component in no class zero, and a class that is not independent the sum of
    /// others ([`ComponentClass::terms`]). The classes are in the order of their first components,
    /// and each of the [`parameters`](Self::parameters) is in one of its own.
    ///
    /// Under a caller's group components count as equal, or as zero, within the errors of the
    /// matrices given, and at least within about 10⁻⁸ of the length of a tensor, the root of the sum
    /// of the squares of its components: the bound by which the [`parameters`](Self::parameters) are
    /// told from dependent components. A difference below it is in [`basis`](Self::basis) and not in
    /// the classes.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::TensorProperty;
    ///
    /// let form = CrystalClass::_32.standard_setting().tensor_form(TensorProperty::Piezoelectric.spec());
    /// let name = |i: &[u8]| i.iter().map(|&i| ["x", "y", "z"][usize::from(i)]).collect::<String>();
    /// let classes = form.component_classes().iter().map(|class| {
    ///     let signed = class.components().iter().zip(class.factors());
    ///     signed.map(|(c, f)| format!("{f:+}·{}", name(c))).collect::<Vec<_>>().join(" ")
    /// });
    /// assert_eq!(
    ///     classes.collect::<Vec<_>>(),
    ///     ["+1·xxx -1·xyy -1·yxy -1·yyx", "+1·xyz +1·xzy -1·yxz -1·yzx"]
    /// );
    /// ```
    #[must_use]
    pub fn component_classes(&self) -> &[ComponentClass] {
        &self.component_classes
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
            let odd = if time_odd && op.has_time_reversal() {
                -1.0
            } else {
                1.0
            };
            (*m, axial * odd)
        })
        .collect()
}

/// The reduced row echelon form of the span of `rows` with the pivots `pivots`, ascending, one row
/// per pivot: each pivot the largest entry of its column among the rows not yet reduced. The
/// `rows` are those of every component that can be a pivot, not of the pivots alone: where another
/// component follows from a pivot by a large coefficient a, the row of the pivot holds about a⁻²
/// at the pivot, a difference of numbers near 1, and the row of the other component a⁻¹, so that
/// the error of a relative to a is about |a|·u, not a²·u (u = 2⁻⁵³). The rows left over are of the
/// span up to rounding and dropped. The number of pivots reduced where a column has no non-zero
/// entry left in those rows: the columns of the pivots, each outside the span of those before it
/// by more than the threshold, exclude it, so that it is a refusal only for rounding the threshold
/// does not foresee.
fn reduce(mut m: Vec<Vec<f64>>, pivots: &[usize]) -> std::result::Result<Vec<Vec<f64>>, usize> {
    for (row, &c) in pivots.iter().enumerate() {
        let mut pivot = row;
        for r in row + 1..m.len() {
            if m[r][c].abs() > m[pivot][c].abs() {
                pivot = r;
            }
        }
        if m[pivot][c] == 0.0 {
            return Err(row);
        }
        m.swap(row, pivot);
        let p = m[row][c];
        for x in &mut m[row] {
            *x /= p;
        }
        let pivot_row = m[row].clone();
        for (r, other) in m.iter_mut().enumerate() {
            let f = other[c];
            if r == row || f == 0.0 {
                continue;
            }
            for (x, y) in other.iter_mut().zip(&pivot_row) {
                *x -= f * y;
            }
        }
    }
    m.truncate(pivots.len());
    for (k, r) in m.iter_mut().enumerate() {
        // A zero divided by a negative pivot is −0, and adding +0 makes it +0.
        for x in r.iter_mut() {
            *x += 0.0;
        }
        for &p in pivots {
            r[p] = if p == pivots[k] { 1.0 } else { 0.0 };
        }
    }
    Ok(m)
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

/// The basis of a form as [`resolved_form`] computes it.
pub(crate) struct ResolvedForm {
    /// The rows of the basis, one per pivot.
    pub(crate) rows: Vec<Vec<f64>>,
    /// The pivots, by their flat indices, ascending.
    pub(crate) pivots: Vec<usize>,
    /// Each seed with its column `P·e_c` of the projection.
    columns: Vec<(usize, Vec<f64>)>,
}

/// The basis of the form of a tensor of the specification in reduced row echelon form, before
/// its entries are set to multiples of 1/[`FORM_DENOMINATOR`], with its pivots: the rows of the
/// projection P onto the invariant tensors, reduced; P is symmetric, so that its columns are its
/// rows. `P·e_c` of a component c is the group average of the unit tensor on its orbit under the
/// intrinsic symmetry, over the size of the orbit; the components of one orbit give it up to the
/// sign, so that only the lowest of each orbit, its seed, can be a pivot, and a component reached
/// with both signs vanishes. The dimension d of the invariant tensors is the trace of P, rounded.
///
/// The seeds are taken in their order. The remainder of a seed c is the length of the part of
/// `P·e_c` outside the span of the columns of the pivots before it, over the length of its relation
/// `e_c − Σ βₐ·e_a` to them, β the coefficients of the least-squares fit: |P·ρ|/|ρ| for the
/// relation ρ, 0 where every allowed tensor keeps it. Where c depends on the pivots, and P is
/// symmetric and idempotent, β are the entries of the basis at c. Where c depends on the pivots
/// under an exact group, the error E of P moves the remainder to at most |E| to first order, so
/// that a seed is a pivot where its remainder lies above [`form_pivot_threshold`], which bounds
/// |E| and the error of the fit for operations within `deviation` per entry of an exact group.
///
/// # Errors
///
/// [`Error::FormUnresolved`] where the pivots are not d.
pub(crate) fn resolved_form<const N: usize>(
    ops: &[(Matrix<f64, N>, f64)],
    spec: TensorSpec,
    deviation: f64,
) -> Result<ResolvedForm> {
    let (columns, trace) = projection(ops, spec);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let dimension = trace.round().max(0.0) as usize;
    let threshold = form_pivot_threshold(deviation, spec.rank().number(), N);
    let pivots = pivots_of(&columns, threshold);
    if pivots.len() != dimension {
        return Err(Error::FormUnresolved {
            operation: OPERATION,
            dimension,
            pivots: pivots.len(),
        });
    }
    let components: Vec<usize> = pivots.iter().map(|&i| columns[i].0).collect();
    let rows = columns.iter().map(|(_, column)| column.clone()).collect();
    let rows = reduce(rows, &components).map_err(|pivots| Error::FormUnresolved {
        operation: OPERATION,
        dimension,
        pivots,
    })?;
    Ok(ResolvedForm {
        rows,
        pivots: components,
        columns,
    })
}

/// Each seed of the specification, the lowest component of its orbit under the intrinsic symmetry,
/// with the column `P·e_c` of the projection onto the invariant tensors, and the trace of P.
pub(super) fn projection<const N: usize>(
    ops: &[(Matrix<f64, N>, f64)],
    spec: TensorSpec,
) -> (Vec<(usize, Vec<f64>)>, f64) {
    let rank = spec.rank().number();
    let d = digits::<N>(rank);
    let dim = d.len();
    let orbits = PlaceOrbits::of::<N>(spec);
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    // The rows of the entries other than zero in each column of each matrix. A product with a
    // factor zero is ±0, and adding ±0 leaves a sum unchanged that starts at +0 and is never −0:
    // only the outputs whose factors are all other than zero are visited, each sum taking the
    // same terms in the same order as over every output.
    let support: Vec<[Vec<usize>; N]> = ops
        .iter()
        .map(|(m, _)| std::array::from_fn(|j| (0..N).filter(|&o| m[(o, j)] != 0.0).collect()))
        .collect();
    let mut columns: Vec<(usize, Vec<f64>)> = Vec::new();
    let mut trace = 0.0;
    let mut sums = vec![0.0; dim];
    let mut reached: Vec<usize> = Vec::new();
    let mut is_reached = vec![false; dim];
    let mut stack: Vec<(usize, usize, f64)> = Vec::new();
    for &seed in orbits.seeds() {
        let orbit = orbits.orbit(seed);
        if orbit.vanishes() {
            continue;
        }
        let members = orbit.members();
        // The products, the sums over the orbit and over the operations, and the divisions in
        // this order are those the rounding term of `form_pivot_threshold` counts.
        let mut averaged = vec![0.0; dim];
        for ((m, sign), support) in ops.iter().zip(&support) {
            for &(flat, s) in members {
                let i = &d[flat];
                // Each output o with m[o_r, i_r] other than zero at every place r, its product
                // s·m[o₁, i₁]·…·m[oₙ, iₙ] in the order of the places.
                stack.push((0, 0, s));
                while let Some((r, out, p)) = stack.pop() {
                    if r == rank {
                        if !is_reached[out] {
                            is_reached[out] = true;
                            reached.push(out);
                        }
                        sums[out] += p;
                        continue;
                    }
                    for &o in &support[i[r]] {
                        stack.push((r + 1, out * N + o, p * m[(o, i[r])]));
                    }
                }
            }
            for out in reached.drain(..) {
                averaged[out] += sign * sums[out];
                sums[out] = 0.0;
                is_reached[out] = false;
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let size = members.len() as f64;
        for x in &mut averaged {
            *x = *x / order / size;
        }
        trace += members.iter().map(|&(f, s)| s * averaged[f]).sum::<f64>();
        columns.push((seed, averaged));
    }
    (columns, trace)
}

/// The pivots among the seeds of `columns`, as indices into it: each seed in order whose
/// remainder lies above `threshold`.
pub(super) fn pivots_of(columns: &[(usize, Vec<f64>)], threshold: f64) -> Vec<usize> {
    let mut span = Span::default();
    let mut pivots = Vec::new();
    for (i, (_, column)) in columns.iter().enumerate() {
        let fit = span.fit(column);
        if fit.remainder > threshold * fit.relation {
            span.extend(fit);
            pivots.push(i);
        }
    }
    pivots
}

/// The span of the columns of the pivots, by an orthonormal basis Q and the upper triangular R
/// with columns = Q·R.
#[derive(Default)]
pub(super) struct Span {
    /// The orthonormal basis, one vector per pivot.
    basis: Vec<Vec<f64>>,
    /// The columns of R, the k-th of length k + 1.
    triangle: Vec<Vec<f64>>,
}

/// A column fitted by the span of the columns before it: the part outside the span, its length,
/// the coefficients of the column in the orthonormal basis, and the length of the relation
/// `e_c − Σ βₐ·e_a` with the coefficients β of the fit by the columns themselves.
pub(super) struct Fit {
    outside: Vec<f64>,
    pub(super) remainder: f64,
    inside: Vec<f64>,
    pub(super) relation: f64,
}

impl Span {
    /// The column fitted by the span: projected out in [`FIT_PASSES`] passes of Gram–Schmidt, and
    /// its coefficients by the columns solved from R.
    pub(super) fn fit(&self, column: &[f64]) -> Fit {
        let mut outside = column.to_vec();
        let mut inside = vec![0.0; self.basis.len()];
        // The passes that the rounding term of the fit in `form_pivot_threshold` counts.
        for _ in 0..FIT_PASSES {
            for (h, q) in inside.iter_mut().zip(&self.basis) {
                let c: f64 = q.iter().zip(&outside).map(|(a, b)| a * b).sum();
                *h += c;
                for (x, y) in outside.iter_mut().zip(q) {
                    *x -= c * y;
                }
            }
        }
        let remainder = outside.iter().map(|x| x * x).sum::<f64>().sqrt();
        let mut coefficients = inside.clone();
        for j in (0..coefficients.len()).rev() {
            let later: f64 = (j + 1..coefficients.len())
                .map(|l| self.triangle[l][j] * coefficients[l])
                .sum();
            coefficients[j] = (coefficients[j] - later) / self.triangle[j][j];
        }
        let relation = (1.0 + coefficients.iter().map(|b| b * b).sum::<f64>()).sqrt();
        Fit {
            outside,
            remainder,
            inside,
            relation,
        }
    }

    /// The span with the fitted column, whose remainder is not zero.
    pub(super) fn extend(&mut self, fit: Fit) {
        let mut column = fit.inside;
        column.push(fit.remainder);
        self.basis
            .push(fit.outside.iter().map(|x| x / fit.remainder).collect());
        self.triangle.push(column);
    }
}

/// What becomes of the entries of a form as they are computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entries {
    /// Each within [`FORM_SNAP`] of a multiple of 1/[`FORM_DENOMINATOR`] set to it: the forms of
    /// the catalogue, whose entries are such multiples (`docs/process/conventions.md`, "Tensors").
    Exact,
    /// Kept as computed: the forms of a caller's group.
    Computed,
}

/// The form of a tensor of the specification under a group given as all its elements, which lie
/// within `deviation` per entry of an exact group ([`resolved_form`]), its entries as `entries`
/// says.
///
/// # Errors
///
/// [`Error::FormUnresolved`] where the pivots are not as many as the invariant tensors have
/// dimensions.
pub(crate) fn form_of<const N: usize>(
    ops: &[(Matrix<f64, N>, f64)],
    spec: TensorSpec,
    deviation: f64,
    entries: Entries,
) -> Result<TensorForm> {
    let ResolvedForm {
        rows,
        pivots,
        columns,
    } = resolved_form(ops, spec, deviation)?;
    let d = digits::<N>(spec.rank().number());
    let dim = d.len();
    let basis: Vec<Vec<f64>> = match entries {
        Entries::Exact => rows
            .iter()
            .map(|r| r.iter().map(|&x| snap(x)).collect())
            .collect(),
        Entries::Computed => rows,
    };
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
    let indices: Vec<Box<[u8]>> = d
        .iter()
        .map(|i| {
            i.iter()
                .map(|&x| u8::try_from(x).expect("an index is below the dimension"))
                .collect()
        })
        .collect();
    let resolved = Resolved {
        basis: &basis,
        pivots: &pivots,
        columns: &columns,
        orbits: PlaceOrbits::of::<N>(spec),
        threshold: form_pivot_threshold(deviation, spec.rank().number(), N),
    };
    let classes = component_classes(&resolved, &indices, |factor| match entries {
        Entries::Exact => snap(factor),
        Entries::Computed => factor,
    });
    Ok(TensorForm {
        rank: spec.rank(),
        parameters: pivots.iter().map(|&p| indices[p].clone()).collect(),
        component_classes: classes,
        basis: basis.into_iter().map(Into::into).collect(),
        relations: relations.into(),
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
/// on the tensors of the intrinsic symmetry, summed orbit by orbit, reaches 1/2.
pub(crate) fn allows<const N: usize>(ops: &[(Matrix<f64, N>, f64)], spec: TensorSpec) -> bool {
    let rank = spec.rank().number();
    let d = digits::<N>(rank);
    let orbits = PlaceOrbits::of::<N>(spec);
    #[allow(clippy::cast_precision_loss)]
    let order = ops.len() as f64;
    let mut trace = 0.0;
    for &seed in orbits.seeds() {
        let orbit = orbits.orbit(seed);
        if orbit.vanishes() {
            continue;
        }
        let members = orbit.members();
        let mut diagonal = 0.0;
        for (m, sign) in ops {
            for &(t_flat, t_sign) in members {
                let o = &d[t_flat];
                let mut acc = 0.0;
                for &(s_flat, s_sign) in members {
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
    use super::{
        Entries, ROUNDED_ENTRY, TensorFamily, TensorForm, allowed, empty, form_of, signed,
    };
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
            all[setting.number() - 1][ordinal].get_or_init(|| {
                form_of(
                    &signed(K::cartesian_operations_of(setting), spec, odd),
                    spec,
                    ROUNDED_ENTRY,
                    Entries::Exact,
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
    /// The form of a property tensor under a crystal class or a magnetic point group in this
    /// setting: which components vanish, which are equal or related, and which are independent.
    ///
    /// The components refer to the Cartesian frame of
    /// [`cartesian_operations`](Self::cartesian_operations). A crystal class takes a
    /// [`TensorSpec`], a magnetic point group a [`MagneticTensorSpec`], which tells whether the
    /// tensor is time-even or time-odd: a time-odd tensor changes sign under an operation with time
    /// reversal.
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
/// specification of its family. A component is a parameter where its remainder after the parameters
/// before it lies above one threshold, derived from the deviation of the caller's operations from
/// the group made exact, the precision of binary64, the rank and the dimension
/// (`docs/process/conventions.md`, "Tensors"); a refusal is kept too.
fn kept_form<const N: usize, T: family::Tensors>(
    group: &CartesianGroup<N, T>,
    spec: T::Spec,
) -> Result<&TensorForm> {
    let (spec, time_odd, ordinal) = T::resolve(spec);
    // One thread computes it; the others wait for its result, the refusal too.
    kept(group).forms[ordinal]
        .get_or_init(|| {
            form_of(
                &signed(group.exact_operations(), spec, time_odd),
                spec,
                caller_deviation(group),
                Entries::Computed,
            )
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// The properties kept with a caller's group that it allows, in the order of the properties of its
/// family, computed on the first call.
fn kept_properties<const N: usize, T: family::Tensors>(
    group: &CartesianGroup<N, T>,
) -> &[T::Property] {
    kept(group).properties.get_or_init(|| {
        let ops = group.exact_operations();
        allowed(ops, T::PROPERTIES.iter().copied(), T::of_property)
    })
}

/// The deviation per entry of the operations of a caller's group from an exact group that the
/// threshold of its tensor forms allows for: the deviation of the caller's operations from the
/// group made exact, as the exact group the caller means may lie that far from it, so that a
/// component independent of those before it by less than that is no parameter; and
/// [`EXACT_GROUP_RESIDUAL`], to which the group made exact is orthogonal and closed under products,
/// taken as its distance from an exact group.
pub(super) fn caller_deviation<const N: usize, T: TimeReversal>(
    group: &CartesianGroup<N, T>,
) -> f64 {
    group.max_deviation() + EXACT_GROUP_RESIDUAL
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

// A block for the groups without and one for those with time reversal, so that the reference of
// each names the types of its specifications and properties and says how the tensor behaves under
// its operations. What the two compute is the same code, `kept_form` and `kept_properties`.
impl CartesianGroup<3, NonMagnetic> {
    /// The form of a property tensor under the group, in the frame of its operations: which
    /// components vanish, and which depend on others.
    ///
    /// A group without time reversal takes a [`TensorSpec`], for a time-even tensor. A component
    /// counts as independent only where it is so by more than the errors of the matrices given
    /// ([`max_deviation`](Self::max_deviation)). For a crystal slightly tilted in the frame, turn the
    /// form of its setting instead ([`Tensor::rotated`](crate::Tensor::rotated)): the one given here
    /// has large factors ([`TensorForm::basis`]).
    ///
    /// # Errors
    ///
    /// [`Error::FormUnresolved`] where the operations deviate too much from the exact group to tell
    /// which components are independent; give the matrices to more digits. Matrices exact to
    /// rounding can be refused as well, at some small tilts against a setting: which ones depends on
    /// the class, the tensor and the axis of the tilt, from about 10⁻⁸ rad to some degrees. Turn the
    /// form of the setting there.
    pub fn tensor_form(&self, spec: TensorSpec) -> Result<&TensorForm> {
        crate::error::named("CartesianGroup::tensor_form", || kept_form(self, spec))
    }

    /// Whether the group allows a tensor property: a tensor of its kind that is not zero.
    #[must_use]
    pub fn allows_property(&self, property: TensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The tensor properties that the group allows, in the order of [`TensorProperty::ALL`].
    #[must_use]
    pub fn allowed_properties(&self) -> &[TensorProperty] {
        kept_properties(self)
    }
}

impl CartesianGroup<3, Magnetic> {
    /// The form of a property tensor under the group, in the frame of its operations: which
    /// components vanish, and which depend on others.
    ///
    /// A group with time reversal takes a [`MagneticTensorSpec`], whose time-odd tensor changes
    /// sign under an operation combined with time reversal. A component counts as independent only
    /// where it is so by more than the errors of the matrices given
    /// ([`max_deviation`](Self::max_deviation)). For a crystal slightly tilted in the frame, turn the
    /// form of its setting instead ([`Tensor::rotated`](crate::Tensor::rotated)): the one given here
    /// has large factors ([`TensorForm::basis`]).
    ///
    /// # Errors
    ///
    /// [`Error::FormUnresolved`] where the operations deviate too much from the exact group to tell
    /// which components are independent; give the matrices to more digits. Matrices exact to
    /// rounding can be refused as well, at some small tilts against a setting: which ones depends on
    /// the class, the tensor and the axis of the tilt, from about 10⁻⁸ rad to some degrees. Turn the
    /// form of the setting there.
    pub fn tensor_form(&self, spec: MagneticTensorSpec) -> Result<&TensorForm> {
        crate::error::named("CartesianGroup::tensor_form", || kept_form(self, spec))
    }

    /// Whether the group allows a tensor property: a tensor of its kind that is not zero.
    #[must_use]
    pub fn allows_property(&self, property: MagneticTensorProperty) -> bool {
        self.allowed_properties().contains(&property)
    }

    /// The tensor properties that the group allows, in the order of
    /// [`MagneticTensorProperty::ALL`].
    #[must_use]
    pub fn allowed_properties(&self) -> &[MagneticTensorProperty] {
        kept_properties(self)
    }
}

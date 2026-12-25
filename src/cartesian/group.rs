//! A caller's Cartesian operations as a group: checked, closed and made exact once, then
//! identified with a point group of the catalogue, its setting and its orientation.

use super::exact_group::{close, make_exact, same_within};
use super::operation::{
    CartesianOp, CartesianOperationDescription, basis_vector, check_crystallographic_order,
    check_orthogonal, describe, is_proper, normal_of, order_of, rotation_axis, turns_plus,
};
use std::any::Any;
use std::fmt;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::OnceLock;

use super::frame::cartesian_operations_of;
use super::sites::CartesianFamily;
use super::sites::family::CartesianFrame;
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::point_group::{signature_of_kinds, with_signature};
use crate::catalogue::sealed::Operations as _;
use crate::catalogue::{PointGroupKey, Setting};
use crate::error::{Error, Result};
use crate::math::{Matrix, Vector};
use crate::op::{NonMagnetic, TimeReversal};
use crate::tolerances::{EXACT_GROUP_MATCH, ORIENTATION_MATCH, Operations, Tolerance};

/// The point group of a list of Cartesian operations, with the orientation that turns its standard
/// setting onto them.
///
/// Given by [`CartesianGroup::point_group`] and, for the site symmetry of a Cartesian direction, by
/// [`SiteSymmetry::point_group`](crate::SiteSymmetry::point_group). `N` is the dimension.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct CartesianIdentified<K: PointGroupKey, const N: usize> {
    key: K,
    setting: Option<Setting<K>>,
    orientation: Matrix<f64, N>,
    correspondence: Box<[usize]>,
}

impl<K: PointGroupKey, const N: usize> CartesianIdentified<K, N> {
    /// The point group.
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose Cartesian operations ([`Setting::cartesian_operations`]) the group has,
    /// within the tolerance; `None` for a group in another orientation.
    ///
    /// It is the first setting with these operations: one on rhombohedral axes has the same Cartesian
    /// operations as one on hexagonal axes, which stands before it. A group that no rotation changes
    /// always has one: `1` and `-1`, also with time reversal, the rotations of the plane, and the
    /// groups of the line.
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting
    }

    /// The orientation of the group: a rotation R that turns the operations C of the standard
    /// setting ([`Setting::cartesian_operations`]) onto its operations, R·C·Rᵀ.
    ///
    /// R is not unique: for the class `4`, any rotation about the axis can be added. How the one
    /// given is chosen is stated in `docs/process/conventions.md`, "Groups of a list of
    /// operations". Its columns are the images of the axes of the frame of the standard setting.
    /// That of a symmetry axis gives the line of the axis, but its sign tells no polar direction of
    /// the crystal: a rotation by 180° that turns the axis of a polar class over does not change
    /// the group.
    #[must_use]
    pub fn orientation(&self) -> &Matrix<f64, N> {
        &self.orientation
    }

    /// For each operation from which the group was made, in its order, the index of the operation
    /// of the standard setting that the [`orientation`](Self::orientation) turns onto it.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

/// A value that a later layer computes for a group and keeps with it, of a type that layer knows
/// and the layers above it need not: the tensor layer keeps its forms (or the refusals to give
/// them) and the properties the group allows here. A clone starts empty.
pub(crate) struct Memo(OnceLock<Box<dyn Any + Send + Sync + UnwindSafe + RefUnwindSafe>>);

impl Memo {
    const fn new() -> Self {
        Self(OnceLock::new())
    }

    /// The value kept, made by `init` on the first call.
    ///
    /// # Panics
    ///
    /// Where the memo holds a value of another type: a fault of the crate, whose one caller keeps
    /// one type.
    pub(crate) fn get_or_init<V: Any + Send + Sync + UnwindSafe + RefUnwindSafe>(
        &self,
        init: impl FnOnce() -> V,
    ) -> &V {
        let kept: &(dyn Any + Send + Sync) = &**self.0.get_or_init(|| Box::new(init()));
        kept.downcast_ref::<V>()
            .expect("the memo of a group keeps one type")
    }
}

impl fmt::Debug for Memo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = if self.0.get().is_some() {
            "kept"
        } else {
            "empty"
        };
        write!(f, "Memo({state})")
    }
}

/// A point group made from Cartesian matrices of its operations, such as those found in a distorted
/// crystal, with rounding errors.
///
/// When it is made, the group is closed within a tolerance, and its operations are replaced by
/// those of the nearest exact group ([`exact_operations`](Self::exact_operations)), by which every
/// question is answered. It is a crystallographic point group in any orientation, or a group with
/// fivefold axes and no mirror plane normal to them, such as an icosahedral group. The operations
/// are all without or all with time reversal, `T`. The group of a setting is given by
/// [`Setting::cartesian_group`].
#[derive(Debug)]
#[must_use]
pub struct CartesianGroup<const N: usize, T: TimeReversal = NonMagnetic> {
    operations: Box<[CartesianOp<N, T>]>,
    exact: Box<[CartesianOp<N, T>]>,
    counterparts: Box<[usize]>,
    max_deviation: f64,
    operator_deviation: f64,
    tolerance: Tolerance<Operations>,
    memo: Memo,
}

impl<const N: usize, T: TimeReversal> Clone for CartesianGroup<N, T> {
    fn clone(&self) -> Self {
        Self {
            operations: self.operations.clone(),
            exact: self.exact.clone(),
            counterparts: self.counterparts.clone(),
            max_deviation: self.max_deviation,
            operator_deviation: self.operator_deviation,
            tolerance: self.tolerance,
            memo: Memo::new(),
        }
    }
}

impl<const N: usize, T: TimeReversal> CartesianGroup<N, T> {
    /// The Cartesian operations of a setting of the catalogue as their group: the whole group,
    /// each operation once, computed exactly and correctly rounded, so that they are their own
    /// group made exact, as [`new`](Self::new) makes it of them.
    pub(crate) fn of_setting<K: CartesianFamily<N, T>>(setting: Setting<K>) -> Self {
        let operations = cartesian_operations_of(setting);
        let counterparts = (0..operations.len()).collect();
        Self {
            exact: operations.clone(),
            operations,
            counterparts,
            max_deviation: 0.0,
            operator_deviation: 0.0,
            tolerance: Tolerance::default(),
            memo: Memo::new(),
        }
    }

    /// The index of the exact counterpart of each operation of the caller.
    #[cfg(test)]
    pub(crate) fn counterparts(&self) -> &[usize] {
        &self.counterparts
    }

    /// The group that the operations generate, within the tolerance [`EPSILON`](crate::EPSILON),
    /// 10⁻⁵, with which matrices written to six decimals pass in every orientation.
    ///
    /// How the group is made is stated at [`new_with`](Self::new_with).
    ///
    /// # Errors
    ///
    /// As [`new_with`](Self::new_with).
    pub fn new(operations: &[CartesianOp<N, T>]) -> Result<Self> {
        crate::error::named("CartesianGroup::new", || {
            Self::new_with(operations, Tolerance::default())
        })
    }

    /// The group that the operations generate, within a tolerance: from its generators, or from all
    /// of its operations.
    ///
    /// Two matrices are the same operation where no entry differs by the tolerance or more.
    /// Matrices written to three decimals need one of 10⁻². A tolerance below about 3·10⁻¹⁶ is too
    /// small for a hexagonal group, as the entry √3/2 is rounded.
    ///
    /// For the operations of a distorted crystal the tolerance lies above the largest entry of
    /// `|MᵀM − 1|` over the matrices M given. Six times the largest deviation of the conventional
    /// cell is enough, on hexagonal axes for a rhombohedral lattice and for a monoclinic angle of
    /// at most 135°: the relative difference of two edges that are equal in the ideal crystal, or
    /// the deviation of an angle from its ideal value, in radians.
    ///
    /// Where the list holds every operation of the group once, the elements
    /// ([`exact_operations`](Self::exact_operations)) keep its order, and so do the indices of a
    /// site symmetry or an orbit. Otherwise the identity comes first, then the operations of the
    /// list, each that is new followed by the products that it adds. An empty list gives the group
    /// `1`.
    ///
    /// # Errors
    ///
    /// [`Error::NotOrthogonal`] for a matrix that is not orthogonal within the tolerance;
    /// [`Error::NotCrystallographicOrder`] for an operation, given or generated, whose rotation
    /// part has an order other than 1 to 6: a rotation by 360°/7, the rotoinversion 8̄, or a
    /// fivefold rotation combined with the reflection in the plane normal to it;
    /// [`Error::OrderExceeded`] for a group of more than 240 elements, as matrices with errors too
    /// large for the tolerance or a rotation by a very small angle generate it;
    /// [`Error::NoGroupWithin`] where no exact group lies near the operations, which from a
    /// tolerance of about 0.01 on can also be the answer for a rotation of another order. The
    /// rotation part of an improper operation is its product with the inversion (a reflection of
    /// the plane counts as order 2).
    ///
    /// # Panics
    ///
    /// Where an operation of the caller is near no element of the group made exact, a fault of the
    /// crate: the group is checked to hold each of them within the tolerance when it is made.
    pub fn new_with(
        operations: &[CartesianOp<N, T>],
        tolerance: Tolerance<Operations>,
    ) -> Result<Self> {
        crate::error::named("CartesianGroup::new_with", || {
            // The trace sums N entries, each within the tolerance.
            #[allow(clippy::cast_precision_loss)]
            let dimension = N as f64;
            for (index, op) in operations.iter().enumerate() {
                check_orthogonal(op.matrix(), index, tolerance.value())?;
                check_crystallographic_order(
                    op.matrix(),
                    Some(index),
                    dimension * tolerance.value(),
                )?;
            }
            let closed = close(operations, tolerance.value())?;
            // The list is the whole group, each operation once, where its closure is no larger and
            // no two of its operations are equal within the tolerance.
            let complete = closed.len() == operations.len()
                && operations.iter().enumerate().all(|(i, a)| {
                    operations[i + 1..]
                        .iter()
                        .all(|b| !same_within(a, b, tolerance.value()))
                });
            let group = if complete { operations } else { &closed };
            let made = make_exact(operations, group, tolerance.value())?;
            // The exact counterpart of each operation of the caller: the element at its index
            // where the list is the whole group, else the nearest one of its time reversal.
            let counterparts: Box<[usize]> = operations
                .iter()
                .enumerate()
                .map(|(i, op)| {
                    if complete {
                        i
                    } else {
                        (0..made.operations.len())
                            .filter(|&j| made.operations[j].time_reversal() == op.time_reversal())
                            .min_by(|&a, &b| {
                                let d = |j: usize| {
                                    made.operations[j].matrix().max_deviation(op.matrix())
                                };
                                d(a).total_cmp(&d(b))
                            })
                            .expect("every operation is near an element of its time reversal")
                    }
                })
                .collect();
            // The group made exact is checked strictly, an element named by the first operation of
            // the caller it is the counterpart of.
            for (j, op) in made.operations.iter().enumerate() {
                check_crystallographic_order(op.matrix(), None, dimension * EXACT_GROUP_MATCH)
                    .map_err(|error| match error {
                        Error::NotCrystallographicOrder {
                            operation,
                            deviation,
                            ..
                        } => Error::NotCrystallographicOrder {
                            operation,
                            index: counterparts.iter().position(|&c| c == j),
                            deviation,
                        },
                        other => other,
                    })?;
            }
            // How far each operation of the caller moves a unit vector from where its exact
            // counterpart moves it.
            let operator_deviation = operations
                .iter()
                .zip(&counterparts)
                .map(|(op, &j)| {
                    op.matrix()
                        .rounded_sub(made.operations[j].matrix())
                        .operator_norm()
                })
                .fold(0.0, f64::max);
            Ok(Self {
                operations: operations.into(),
                exact: made.operations.into(),
                counterparts,
                max_deviation: made.deviation,
                operator_deviation,
                tolerance,
                memo: Memo::new(),
            })
        })
    }

    /// The results kept with the group.
    pub(crate) fn memo(&self) -> &Memo {
        &self.memo
    }

    /// The operations from which the group was made, as they were given.
    #[must_use]
    pub fn operations(&self) -> &[CartesianOp<N, T>] {
        &self.operations
    }

    /// The tolerance within which the group was made: the one given to
    /// [`new_with`](Self::new_with), and [`EPSILON`](crate::EPSILON), 10⁻⁵, for a group made by
    /// [`new`](Self::new) and for the group of a setting.
    ///
    /// Made again from its [`operations`](Self::operations) within it, the group is the same.
    ///
    /// ```
    /// use symcrys::{CartesianGroup, CartesianOp, EPSILON, NonMagnetic, Operations, Tolerance};
    ///
    /// // A threefold rotation about z, written to three decimals: not orthogonal within the
    /// // default tolerance, but within 10⁻³.
    /// let threefold = CartesianOp::new(
    ///     [[-0.5, -0.866, 0.0], [0.866, -0.5, 0.0], [0.0, 0.0, 1.0]],
    ///     NonMagnetic,
    /// )?;
    /// assert!(CartesianGroup::new(&[threefold]).is_err());
    /// let tolerance = Tolerance::<Operations>::new(1e-3)?;
    /// let group = CartesianGroup::new_with(&[threefold], tolerance)?;
    /// assert_eq!(group.tolerance(), tolerance);
    /// let again = CartesianGroup::new_with(group.operations(), group.tolerance())?;
    /// assert_eq!(again.exact_operations(), group.exact_operations());
    ///
    /// let exact = CartesianGroup::new(&[CartesianOp::new([[-1.0]], NonMagnetic)?])?;
    /// assert_eq!(exact.tolerance().value(), EPSILON);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    #[must_use]
    pub fn tolerance(&self) -> Tolerance<Operations> {
        self.tolerance
    }

    /// The operations of the exact group, to which the indices of a site symmetry or an orbit
    /// refer.
    ///
    /// They stand in the order of the list from which the group was made where that is the whole
    /// group, and otherwise as [`new_with`](Self::new_with) states.
    #[must_use]
    pub fn exact_operations(&self) -> &[CartesianOp<N, T>] {
        &self.exact
    }

    /// The largest difference between an entry of an operation as it was given and as it is in the
    /// exact group.
    ///
    /// Where the list does not hold the whole group, the products of its operations count as well.
    #[must_use]
    pub fn max_deviation(&self) -> f64 {
        self.max_deviation
    }

    /// The largest distance between the images of a unit vector under an operation as it was given
    /// and as it is in the exact group.
    ///
    /// It is the least tolerance for directions that the group accepts
    /// ([`site_symmetry_with`](Self::site_symmetry_with)).
    #[must_use]
    pub fn operator_deviation(&self) -> f64 {
        self.operator_deviation
    }

    /// What each operation from which the group was made is, in its order: the kind, the number n,
    /// the axis and the sense of its exact operation.
    ///
    /// The first component of an axis that reaches the tolerance of the group is positive.
    ///
    /// # Errors
    ///
    /// [`Error::NotCrystallographic`] for a fivefold rotation, or one combined with the inversion,
    /// among the operations given.
    pub fn describe_operations(&self) -> Result<Vec<CartesianOperationDescription<N>>> {
        crate::error::named("CartesianGroup::describe_operations", || {
            self.counterparts
                .iter()
                .enumerate()
                .map(|(i, &j)| describe(&self.exact[j], i, EXACT_GROUP_MATCH, self.tolerance))
                .collect()
        })
    }

    /// Whether the group contains the inversion without time reversal; the inversion of the plane
    /// is the rotation 2, that of a line the reflection.
    #[must_use]
    pub fn is_centrosymmetric(&self) -> bool {
        let inversion = -Matrix::<f64, N>::identity();
        self.exact.iter().any(|op| {
            !op.has_time_reversal() && op.matrix().max_deviation(&inversion) < EXACT_GROUP_MATCH
        })
    }

    /// Whether the group is polar: whether there is a direction that every operation leaves
    /// unchanged, along which a crystal can have a spontaneous electric polarization.
    ///
    /// Time reversal plays no role, as it changes no direction.
    ///
    /// # Panics
    ///
    /// Where the trace of an element of the group made exact is not finite, a fault of the crate:
    /// its entries are those of an orthogonal matrix.
    #[must_use]
    pub fn is_polar(&self) -> bool {
        // The polar groups: ITA 2016 Table 3.2.2.1, p. 738. The average of the elements of the
        // group made exact is the orthogonal projector onto the directions they leave unchanged,
        // whose trace is its rank, the dimension of that space, an integer (B. N. Parlett, _The
        // Symmetric Eigenvalue Problem_ (1998), Definition 1.4.1, p. 8, and Exercise 1.4.5,
        // p. 10): the group is polar where the sum of the traces exceeds half the order.
        let (traces, order) = self.exact.iter().fold((0.0, 0.0), |(sum, order), op| {
            let trace = op
                .matrix()
                .trace()
                .expect("an orthogonal matrix has a finite trace");
            (sum + trace, order + 1.0)
        });
        2.0 * traces > order
    }

    /// Whether the group contains rotations only, so that its crystals can occur in a right- and a
    /// left-handed form. Time reversal plays no role.
    #[must_use]
    pub fn is_enantiomorphic(&self) -> bool {
        // ITA 2016 § 3.2.2.1.3, p. 738.
        self.exact.iter().all(|op| is_proper(op.matrix()))
    }
}

impl<const N: usize, T: PointGroups<N>> CartesianGroup<N, T>
where
    T::Key: CartesianFrame<N, T>,
{
    /// The point group, with its setting and its orientation; `None` for a group with fivefold
    /// rotations.
    ///
    /// A group of operations without time reversal is a crystal class, a plane point group or a
    /// point group of the line. One with it is a magnetic point group, of space only, a white one
    /// where no operation is combined with time reversal.
    ///
    /// ```
    /// use symcrys::plane_point_groups::PlanePointGroup;
    /// use symcrys::{CartesianGroup, CartesianOp, NonMagnetic};
    ///
    /// // A fourfold rotation and a reflection across the line at 30° from x.
    /// let (c, s) = (60f64.to_radians().cos(), 60f64.to_radians().sin());
    /// let ops = [
    ///     CartesianOp::new([[0.0, -1.0], [1.0, 0.0]], NonMagnetic)?,
    ///     CartesianOp::new([[c, s], [s, -c]], NonMagnetic)?,
    /// ];
    /// let group = CartesianGroup::new(&ops)?;
    /// let found = group.point_group().expect("a crystallographic group");
    /// assert_eq!(found.key(), PlanePointGroup::_4Mm);
    /// // Not the orientation of a setting.
    /// assert_eq!(found.setting(), None);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Where the standard setting has no operation of the time reversal of an operation of the
    /// caller, a fault of the crate: the groups have the same signature.
    #[must_use]
    pub fn point_group(&self) -> Option<CartesianIdentified<T::Key, N>> {
        if self.exact.len() > T::ORDER {
            return None;
        }
        // The group made exact: the trace sums N entries, each exact to the bound.
        #[allow(clippy::cast_precision_loss)]
        let bound = N as f64 * EXACT_GROUP_MATCH;
        let mut kinds = Vec::with_capacity(self.exact.len());
        for op in &self.exact {
            let m = op.matrix();
            let tr = m.rounded_trace();
            if (tr - tr.round()).abs() > bound {
                return None;
            }
            #[allow(clippy::cast_possible_truncation)]
            let k = (
                m.rounded_det().round() as i64,
                tr.round() as i64,
                op.has_time_reversal(),
            );
            kinds.push(k);
        }
        let key: T::Key = with_signature(&signature_of_kinds(kinds))?;
        let standard = |k: T::Key| T::Key::settings_of(k)[0];
        let cartesian = |s: Setting<T::Key>| T::Key::cartesian_group_of(s).operations();
        let tolerance = self.tolerance.value();
        // The setting: each operation passed in is one of its operations, and the orders agree.
        let setting = T::Key::settings_of(key).iter().copied().find(|&s| {
            let ops = cartesian(s);
            ops.len() == self.exact.len()
                && self.operations.iter().all(|g| {
                    ops.iter().any(|c| {
                        c.time_reversal() == g.time_reversal()
                            && c.matrix().max_deviation(g.matrix()) < tolerance
                    })
                })
        });
        let catalogue = cartesian(standard(key));
        let orientation = orientation(catalogue, &self.exact)?;
        let turned: Vec<Matrix<f64, N>> = catalogue
            .iter()
            .map(|c| {
                orientation
                    .rounded_mul(c.matrix())
                    .rounded_mul(&orientation.transpose())
            })
            .collect();
        let correspondence = self
            .operations
            .iter()
            .map(|g| {
                (0..catalogue.len())
                    .filter(|&j| catalogue[j].time_reversal() == g.time_reversal())
                    .min_by(|&a, &b| {
                        turned[a]
                            .max_deviation(g.matrix())
                            .total_cmp(&turned[b].max_deviation(g.matrix()))
                    })
                    .expect("every operation is near an element of its time reversal")
            })
            .collect();
        Some(CartesianIdentified {
            key,
            setting,
            orientation,
            correspondence,
        })
    }
}

/// An axis of an operation with its order and whether it is proper.
pub(super) struct Axis<const N: usize> {
    proper: bool,
    n: u8,
    reversed: bool,
    pub(super) direction: Vector<f64, N>,
}

/// The axis of an operation W: the line that r = det(W)·W fixes where r has order 2 or more and
/// fixes a line, for order n ≥ 3 the direction about which r turns by +360°/n. In three
/// dimensions r is the rotation part of W and the line its axis, that of a reflection its normal;
/// in the plane the line is the normal of a reflection, and a rotation has none; on the line
/// nothing has an axis.
pub(super) fn axis_of<const N: usize, U: TimeReversal>(
    op: &CartesianOp<N, U>,
    order: usize,
) -> Option<Axis<N>> {
    let proper = is_proper(op.matrix());
    let r = if proper { *op.matrix() } else { -*op.matrix() };
    // r² = W² is an element of the group, so that the order of r divides twice its order.
    let n = u8::try_from(order_of(&r, 2 * order)?).ok()?;
    if n < 2 {
        return None;
    }
    let mut direction = rotation_axis(&r, n)?;
    if n >= 3 && !turns_plus(&r, Some(&direction)) {
        direction = -direction;
    }
    Some(Axis {
        proper,
        n,
        reversed: op.has_time_reversal(),
        direction,
    })
}

/// An orthonormal frame of rows, positively oriented: the first along `a`, then by Gram–Schmidt
/// from `b` and the basis vectors least along `a` first, up to N − 1 rows, and the last normal to
/// the others; none where `b` is parallel to `a`. In three dimensions the second row lies in the
/// plane of `a` and `b` (or, without `b`, of `a` and the basis vector least along it); in the
/// plane the second is `a` turned by +90°; on the line the one row is +1.
fn frame<const N: usize>(a: Vector<f64, N>, b: Option<Vector<f64, N>>) -> Option<Matrix<f64, N>> {
    let mut order: Vec<usize> = (0..N).collect();
    order.sort_by(|&i, &j| a[i].abs().total_cmp(&a[j].abs()));
    let mut candidates = b.into_iter().chain(order.into_iter().map(basis_vector));
    let mut rows = vec![a];
    while rows.len() < N - 1 {
        let v = candidates.next()?;
        let w = rows.iter().fold(v, |w, r| {
            let along = r.rounded_dot(&w);
            w.rounded_sub(&r.rounded_scale(along))
        });
        rows.push(w.normalised().ok()?);
    }
    rows.truncate(N - 1);
    rows.push(normal_of(&rows));
    Some(Matrix::new(std::array::from_fn(|i| *rows[i].components())))
}

/// The orthogonal matrix R of determinant 1 with R·C·Rᵀ an element of `exact` for every operation
/// C of `catalogue`: two operations of the catalogue with axes not parallel are matched with
/// operations of the same kind whose axes make the same angle, and R maps the one frame onto the
/// other; a rotation of order 2 has no sense, so both signs of its axis are tried. A group
/// without axes (1, −1, the rotations of the plane, the groups of one dimension) commutes with
/// every rotation, and R is the identity.
fn orientation<const N: usize, U: TimeReversal>(
    catalogue: &[CartesianOp<N, U>],
    exact: &[CartesianOp<N, U>],
) -> Option<Matrix<f64, N>> {
    let axes: Vec<Axis<N>> = catalogue
        .iter()
        .filter_map(|c| axis_of(c, catalogue.len()))
        .collect();
    let parallel =
        |a: &Vector<f64, N>, b: &Vector<f64, N>| a.rounded_dot(b).abs() > 1.0 - ORIENTATION_MATCH;
    let Some(first) = axes.iter().max_by_key(|a| a.n) else {
        return Some(Matrix::identity());
    };
    let second = axes
        .iter()
        .filter(|a| !parallel(&a.direction, &first.direction))
        .max_by_key(|a| a.n);
    let candidates: Vec<Axis<N>> = exact
        .iter()
        .filter_map(|g| axis_of(g, exact.len()))
        .collect();
    let matching = |c: &Axis<N>| -> Vec<Vector<f64, N>> {
        let mut out = Vec::new();
        for g in candidates
            .iter()
            .filter(|g| g.proper == c.proper && g.n == c.n && g.reversed == c.reversed)
        {
            out.push(g.direction);
            if g.n == 2 {
                out.push(-g.direction);
            }
        }
        out
    };
    let source = frame(first.direction, second.map(|s| s.direction))?;
    let fits = |r: &Matrix<f64, N>| {
        catalogue.iter().all(|c| {
            let turned = r.rounded_mul(c.matrix()).rounded_mul(&r.transpose());
            exact.iter().any(|g| {
                g.time_reversal() == c.time_reversal()
                    && turned.max_deviation(g.matrix()) < ORIENTATION_MATCH
            })
        })
    };
    for v1 in matching(first) {
        let targets: Vec<Option<Vector<f64, N>>> = match second {
            None => vec![None],
            Some(s) => matching(s)
                .into_iter()
                .filter(|v2| {
                    (v1.rounded_dot(v2) - first.direction.rounded_dot(&s.direction)).abs()
                        < ORIENTATION_MATCH
                })
                .map(Some)
                .collect(),
        };
        for v2 in targets {
            // R = Fᵀ·E for the frames as rows: R·eᵢ = fᵢ.
            let Some(target) = frame(v1, v2) else {
                continue;
            };
            let r = target.transpose().rounded_mul(&source);
            if is_proper(&r) && fits(&r) {
                return Some(r);
            }
        }
    }
    None
}

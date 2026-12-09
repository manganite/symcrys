//! The point group of a caller's operations in every dimension and their plane group
//! (`docs/conventions.md`, "Point group of a list of operations"): the point group from their
//! linear parts, the plane group from the point group, the centring and, per direction of mirror
//! lines, whether a reflection is among the operations or only glide reflections; and the change of
//! coordinates that carries the plane group of the catalogue onto the operations.

use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::point_group::{signature, with_signature};
use crate::catalogue::sealed::Operations;
use crate::catalogue::{AffineGroupKey, PointGroupKey};
use crate::catalogue::{PlaneGroup, PlanePointGroup, Setting};
use crate::error::{ConventionalDefect, Error, Result};
use crate::group::AffineGroup;
use crate::lattice::CoordinateChange;
use crate::math::exact::{self, BigFraction};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};

/// A group of the catalogue identified from a caller's operations in the basis of a lattice, with
/// the change of coordinates that carries the default setting onto them. `N` is the dimension.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct AffineIdentified<K: AffineGroupKey, const N: usize> {
    key: K,
    setting: Option<Setting<K>>,
    change: CoordinateChange<N>,
    correspondence: Box<[usize]>,
}

impl<K: AffineGroupKey, const N: usize> AffineIdentified<K, N> {
    /// The group.
    #[must_use]
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose operations the group's are modulo the lattice; none for the group with
    /// another origin or in another orientation.
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting
    }

    /// A change of coordinates (P, p) that carries the default setting onto the caller's
    /// operations: each element of the group is, modulo the lattice, an operation of the default
    /// setting changed by it ([`AffineOp::transformed`]). It is unique only up to an element of
    /// the affine normaliser of the group; the one given is fixed by a rule stated where it is
    /// computed.
    pub fn change(&self) -> &CoordinateChange<N> {
        &self.change
    }

    /// For each element of the group, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), the 0-based index of the
    /// operation of the default setting that [`change`](Self::change) carries onto it.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

/// A point group of the catalogue identified from the linear parts of a caller's operations in the
/// basis of a lattice, the operations of its [`PointGroupMap`](crate::PointGroupMap): the key, and
/// the setting whose matrices they are, with the correspondence of the operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct LinearIdentified<K: PointGroupKey> {
    key: K,
    setting: Option<(Setting<K>, Box<[usize]>)>,
}

impl<K: PointGroupKey> LinearIdentified<K> {
    /// The group.
    #[must_use]
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose matrices the linear parts are; none for linear parts that are those of
    /// the group in another basis of the lattice (a mirror along a diagonal of the cell).
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting.as_ref().map(|(s, _)| *s)
    }

    /// Where there is a [`setting`](Self::setting): for each operation of the point group, in the
    /// order of the operations of [`point_group_map`](AffineGroup::point_group_map), the 0-based
    /// index of the operation of the setting with its matrix. The element g of the group has the
    /// operation `correspondence[map.correspondence()[g]]` of the setting.
    #[must_use]
    pub fn correspondence(&self) -> Option<&[usize]> {
        self.setting.as_ref().map(|(_, c)| &c[..])
    }
}

const OPERATION: &str = "plane group of a caller's operations";

const DATA: &str = "the plane catalogue holds small exact operations";

/// The mirror whose line is along b, normal to a, and the one along a.
const MIRROR_NORMAL_A: [[i64; 2]; 2] = [[-1, 0], [0, 1]];
const MIRROR_NORMAL_B: [[i64; 2]; 2] = [[1, 0], [0, -1]];

/// A quarter turn, the change of basis (a′, b′) = (b, −a) that exchanges the two axes of a
/// rectangular cell and keeps its handedness.
const QUARTER_TURN: [[i64; 2]; 2] = [[0, -1], [1, 0]];

impl<const N: usize> AffineGroup<N>
where
    NonMagnetic: PointGroups<N>,
{
    /// The point group of the catalogue of the linear parts, the operations of the
    /// [`point_group_map`](Self::point_group_map) (`docs/conventions.md`, "Point group of a list
    /// of operations"): a point group of one dimension, a plane point group or a crystal class,
    /// named by how often each combination of determinant and trace occurs, with the setting
    /// whose matrices the linear parts are, in any basis of the lattice. Every finite group of
    /// integer matrices of one, two or three dimensions is one of these.
    ///
    /// ```
    /// use symcrys_next::crystal_classes::CrystalClass;
    /// use symcrys_next::{AffineGroup, AffineOp, Matrix, NonMagnetic, Vector};
    ///
    /// // A twofold rotation about c and a reflection across the plane normal to a.
    /// let ops = [[[-1, 0, 0], [0, -1, 0], [0, 0, 1]], [[-1, 0, 0], [0, 1, 0], [0, 0, 1]]]
    ///     .map(|w| AffineOp::new(Matrix::new(w), Vector::zero(), NonMagnetic))
    ///     .into_iter()
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.point_group();
    /// assert_eq!(found.key(), CrystalClass::Mm2);
    /// assert_eq!(found.setting(), Some(CrystalClass::Mm2.default_setting()));
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Panics
    ///
    /// Where the linear parts are no group of the family, or the setting found lacks one of them,
    /// a fault of the crate.
    pub fn point_group(&self) -> LinearIdentified<<NonMagnetic as PointGroups<N>>::Key> {
        let linear = self.point_group_map().operations();
        let key: <NonMagnetic as PointGroups<N>>::Key =
            with_signature(&signature(linear.iter().copied()))
                .expect("every finite group of integer matrices is a point group of its family");
        let setting = Operations::settings_of(key).iter().find_map(|&s| {
            let matrices: Vec<&Matrix<i64, N>> =
                s.operations().iter().map(PointOp::linear_part).collect();
            let same = matrices.len() == linear.len()
                && linear.iter().all(|w| matrices.contains(&w.linear_part()));
            same.then(|| {
                let correspondence = linear
                    .iter()
                    .map(|w| {
                        matrices
                            .iter()
                            .position(|m| *m == w.linear_part())
                            .expect("the setting holds every linear part")
                    })
                    .collect();
                (s, correspondence)
            })
        });
        LinearIdentified { key, setting }
    }
}

impl AffineGroup<2> {
    /// The plane group of the operations, given in a conventional cell of their lattice (ITA 2016
    /// Table 2.1.1.1, p. 143; `docs/conventions.md`, "Point group of a list of operations"): from
    /// the point group, the centring and, per direction of mirror lines, whether a reflection is
    /// among the operations or only glide reflections, independent of the origin. With it come the
    /// setting where the operations are those of the catalogue modulo ℤ², and a change (P, p) that
    /// carries the catalogue's onto them: P is the identity, or for a rectangular group whose axes
    /// are exchanged the quarter turn (a′, b′) = (b, −a), which keeps the handedness; p is the
    /// least origin in [0, 1)², by x, then by y, of those that P admits. So the change is the
    /// identity exactly where there is a setting.
    ///
    /// ```
    /// use symcrys_next::plane_groups::PlaneGroup;
    /// use symcrys_next::{AffineGroup, CoordinateChange, Matrix, Rational, Vector};
    ///
    /// // p2mg with its origin moved to (3/4, 0), on a mirror line.
    /// let shift = Vector::new([Rational::new(3, 4)?, Rational::ZERO]);
    /// let change = CoordinateChange::new(Matrix::identity(), shift)?;
    /// let ops = PlaneGroup::P2mg
    ///     .default_setting()
    ///     .operations()
    ///     .iter()
    ///     .map(|op| op.transformed(&change))
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.plane_group()?;
    /// assert_eq!(found.key(), PlaneGroup::P2mg);
    /// assert_eq!(found.setting(), None);
    /// // The translation (1/2, 0) maps p2mg onto itself, so the least origin is (1/4, 0).
    /// let least = Vector::new([Rational::new(1, 4)?, Rational::ZERO]);
    /// assert_eq!(found.change().origin_shift(), &least);
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotConventional`] for operations in no conventional cell: a translation besides
    /// ℤ² other than the centring (1/2, 1/2) of a rectangular lattice
    /// ([`ConventionalDefect::Translation`]), or linear parts that no conventional cell gives
    /// ([`ConventionalDefect::LinearParts`]); [`Error::Overflow`] where a value of the change does
    /// not fit. Every value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where no change carries the catalogue group onto the operations, a fault of the crate:
    /// every plane group in a conventional cell is the group of the catalogue with another origin,
    /// or with the axes of a rectangular cell exchanged.
    pub fn plane_group(&self) -> Result<AffineIdentified<PlaneGroup, 2>> {
        let elements = self.reduced_operations();
        let point = self.point_group();
        let rectangular = matches!(point.key(), PlanePointGroup::M | PlanePointGroup::_2Mm);
        let half = Rational::new(1, 2).expect(DATA);
        let pure: Vec<usize> = (0..elements.len())
            .filter(|&i| {
                *elements[i].linear_part() == Matrix::identity()
                    && *elements[i].translation_part() != Vector::zero()
            })
            .collect();
        let is_centring = |i: usize| *elements[i].translation_part() == Vector::new([half; 2]);
        let centred = rectangular && pure.len() == 1 && is_centring(pure[0]);
        if !pure.is_empty() && !centred {
            let index = pure
                .iter()
                .copied()
                .find(|&i| !(rectangular && is_centring(i)))
                .unwrap_or(pure[0]);
            return Err(Error::NotConventional(ConventionalDefect::Translation {
                index,
            }));
        }
        let oriented = point.setting().is_some()
            || matches!(point.key(), PlanePointGroup::_1 | PlanePointGroup::_2);
        if !oriented {
            return Err(Error::NotConventional(ConventionalDefect::LinearParts));
        }
        let key = plane_group_key(elements, point.key(), point.setting(), centred)?;
        let setting = key.default_setting();
        let mut turns = vec![Matrix::identity()];
        if rectangular {
            turns.push(Matrix::new(QUARTER_TURN));
        }
        for turn in turns {
            if let Some((change, correspondence)) = self.carried(setting, turn)? {
                let identity = change == CoordinateChange::identity();
                return Ok(AffineIdentified {
                    key,
                    setting: identity.then_some(setting),
                    change,
                    correspondence,
                });
            }
        }
        panic!(
            "every plane group in a conventional cell is the group of the catalogue with another \
             origin or with the axes of a rectangular cell exchanged"
        );
    }

    /// The change (P, p), P = `turn`, with the least origin p of those that carry the operations
    /// of `setting` onto the group, with the correspondence; none where P admits no origin.
    ///
    /// The origins are those that one operation (W, w) of the setting admits, a rotation of the
    /// highest order where there is one, else a reflection: P·w′ ≡ w + (W − I)p modulo ℤ² for the
    /// elements (W′, w′) with W′ = P⁻¹WP. For a rotation W − I is invertible, and
    /// p = (W − I)⁻¹(P·w′ − w + n) for n ∈ ℤ² modulo (W − I)ℤ², which m·ℤ² lies in for
    /// m = |det(W − I)|; for the reflection diag(−1, 1) the first row gives pₓ modulo 1/2 and the
    /// second is free, `p_y` = 0. Each origin is then checked on every operation.
    fn carried(
        &self,
        setting: Setting<PlaneGroup>,
        turn: Matrix<i64, 2>,
    ) -> Result<Option<(CoordinateChange<2>, Box<[usize]>)>> {
        let ops = setting.operations();
        let p_matrix = turn.to_rational().expect(DATA);
        let basis = CoordinateChange::of_basis(p_matrix).expect(DATA);
        let q = turn.unimodular_inverse().expect(DATA);
        let rotation = ops
            .iter()
            .filter(|op| op.linear_part().det() == Ok(1) && *op.linear_part() != Matrix::identity())
            .max_by_key(|op| op.linear_part().trace().expect(DATA));
        let reflection = ops.iter().find(|op| op.linear_part().det() == Ok(-1));
        let mut origins: Vec<[BigFraction; 2]> = Vec::new();
        match (rotation, reflection) {
            (Some(&op), _) | (None, Some(&op)) => {
                let w = op.linear_part();
                let image = q
                    .checked_mul(w)
                    .and_then(|m| m.checked_mul(&turn))
                    .expect(DATA);
                for element in self
                    .reduced_operations()
                    .iter()
                    .filter(|e| *e.linear_part() == image)
                {
                    // P·w′ − w, in exact fractions.
                    let p_rows = turn
                        .rows()
                        .map(|r| r.map(|x| BigFraction::of(Rational::integer(x).expect(DATA))));
                    let moved = exact::image(
                        &p_rows,
                        &exact::components(element.translation_part().components()),
                    );
                    let target: [BigFraction; 2] = std::array::from_fn(|i| {
                        moved[i].sub(&BigFraction::of(op.translation_part()[i]))
                    });
                    origins.extend(admitted(w, &target));
                }
            }
            (None, None) => origins.push([
                BigFraction::of(Rational::ZERO),
                BigFraction::of(Rational::ZERO),
            ]),
        }
        // The least first, by x, then by y; each is checked exactly, and only the one that carries
        // the operations onto the group is converted.
        origins.sort_by(|a, b| a[0].cmp_value(&b[0]).then_with(|| a[1].cmp_value(&b[1])));
        origins.dedup_by(|a, b| a[0].cmp_value(&b[0]).is_eq() && a[1].cmp_value(&b[1]).is_eq());
        for p in origins {
            if let Some(correspondence) = self.correspondence_under(ops, &turn, &q, &p)? {
                let p = Vector::new([p[0].to_rational(OPERATION)?, p[1].to_rational(OPERATION)?]);
                let change = CoordinateChange::new(*basis.linear_part(), p)?;
                return Ok(Some((change, correspondence)));
            }
        }
        Ok(None)
    }

    /// For each element, the index of the operation (W, w) of `ops` that the change (P, p) carries
    /// onto it modulo ℤ²: (P⁻¹WP, P⁻¹(w + (W − I)p)), computed in exact fractions; none where the
    /// changed operations are not the group. A changed translation that does not fit once reduced
    /// is no translation of an element.
    fn correspondence_under(
        &self,
        ops: &[AffineOp<2>],
        turn: &Matrix<i64, 2>,
        q: &Matrix<i64, 2>,
        p: &[BigFraction; 2],
    ) -> Result<Option<Box<[usize]>>> {
        let group = self.group();
        if ops.len() != group.order() {
            return Ok(None);
        }
        let int = |n: i64| BigFraction::of(Rational::integer(n).expect(DATA));
        let q_rows = q.rows().map(|r| r.map(int));
        let mut correspondence = vec![usize::MAX; group.order()];
        for (j, op) in ops.iter().enumerate() {
            let w = op.linear_part();
            let linear = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            let rows = w.rows();
            // w + (W − I)p.
            let moved: [BigFraction; 2] = std::array::from_fn(|i| {
                let wp = int(rows[i][0]).mul(&p[0]).add(&int(rows[i][1]).mul(&p[1]));
                BigFraction::of(op.translation_part()[i])
                    .add(&wp)
                    .sub(&p[i])
            });
            let changed = exact::image(&q_rows, &moved).map(|c| c.fract());
            let (Ok(t0), Ok(t1)) = (
                changed[0].to_rational(OPERATION),
                changed[1].to_rational(OPERATION),
            ) else {
                return Ok(None);
            };
            let element = AffineOp::new(linear, Vector::new([t0, t1]), NonMagnetic)?;
            let Some(i) = group.find(&element)? else {
                return Ok(None);
            };
            let i = usize::from(i);
            if correspondence[i] != usize::MAX {
                return Ok(None);
            }
            correspondence[i] = j;
        }
        Ok(Some(correspondence.into()))
    }
}

/// The origins p modulo ℤ², in [0, 1)², with (W − I)p ≡ `target` modulo ℤ²: for a rotation every
/// solution, for the reflection diag(−1, 1) those with `p_y` = 0; in exact fractions, reduced
/// modulo ℤ².
fn admitted(w: &Matrix<i64, 2>, target: &[BigFraction; 2]) -> Vec<[BigFraction; 2]> {
    let int = |n: i64| BigFraction::of(Rational::integer(n).expect(DATA));
    let [[a, b], [c, d]] = *w.rows();
    let m = [[a - 1, b], [c, d - 1]];
    let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    let mut out = Vec::new();
    if det == 0 {
        assert_eq!(
            *w.rows(),
            MIRROR_NORMAL_A,
            "the reflections of the catalogue's rectangular groups without a rotation are \
             diag(−1, 1)"
        );
        // −2pₓ = targetₓ + n, n ∈ {0, 1}.
        for n in 0..2 {
            let x = target[0]
                .add(&int(n))
                .div(&int(-2))
                .expect("−2 is not zero")
                .fract();
            out.push([x, BigFraction::of(Rational::ZERO)]);
        }
        return out;
    }
    for n0 in 0..det.abs() {
        for n1 in 0..det.abs() {
            let v = [target[0].add(&int(n0)), target[1].add(&int(n1))];
            // (W − I)⁻¹ = adj/det.
            let x = int(m[1][1]).mul(&v[0]).sub(&int(m[0][1]).mul(&v[1]));
            let y = int(m[0][0]).mul(&v[1]).sub(&int(m[1][0]).mul(&v[0]));
            let p = [x, y].map(|c| c.div(&int(det)).expect("det is not zero").fract());
            out.push(p);
        }
    }
    out
}

/// The plane group of elements in a conventional cell with the given point group: a reflection
/// with a glide vector (W·w + w)/2 in ℤ² is a mirror, otherwise the operation is a glide
/// reflection.
fn plane_group_key(
    elements: &[AffineOp<2>],
    point: PlanePointGroup,
    setting: Option<Setting<PlanePointGroup>>,
    centred: bool,
) -> Result<PlaneGroup> {
    let is_mirror = |op: &AffineOp<2>| -> Result<bool> {
        let w = op.translation_part();
        let image = op.linear_part().to_rational()?.checked_apply(w)?;
        let half = Rational::new(1, 2)?;
        let sum = image.checked_add(w)?;
        let mut integral = true;
        for g in sum.components() {
            integral &= g.checked_mul(half)?.denom() == 1;
        }
        Ok(integral)
    };
    let mirror_along = |m: [[i64; 2]; 2]| -> Result<bool> {
        for op in elements
            .iter()
            .filter(|op| *op.linear_part() == Matrix::new(m))
        {
            if is_mirror(op)? {
                return Ok(true);
            }
        }
        Ok(false)
    };
    Ok(match point {
        PlanePointGroup::_1 => PlaneGroup::P1,
        PlanePointGroup::_2 => PlaneGroup::P2,
        PlanePointGroup::M => {
            let mut mirror = false;
            for op in elements
                .iter()
                .filter(|op| op.linear_part().det() == Ok(-1))
            {
                mirror |= is_mirror(op)?;
            }
            if centred {
                PlaneGroup::Cm
            } else if mirror {
                PlaneGroup::Pm
            } else {
                PlaneGroup::Pg
            }
        }
        PlanePointGroup::_2Mm => {
            let (a, b) = (
                mirror_along(MIRROR_NORMAL_A)?,
                mirror_along(MIRROR_NORMAL_B)?,
            );
            if centred {
                PlaneGroup::C2mm
            } else if a && b {
                PlaneGroup::P2mm
            } else if a || b {
                PlaneGroup::P2mg
            } else {
                PlaneGroup::P2gg
            }
        }
        PlanePointGroup::_4 => PlaneGroup::P4,
        PlanePointGroup::_4Mm => {
            if mirror_along(MIRROR_NORMAL_A)? {
                PlaneGroup::P4mm
            } else {
                PlaneGroup::P4gm
            }
        }
        PlanePointGroup::_3 => PlaneGroup::P3,
        PlanePointGroup::_3M => {
            if setting.map(Setting::index) == Some(1) {
                PlaneGroup::P3m1
            } else {
                PlaneGroup::P31m
            }
        }
        PlanePointGroup::_6 => PlaneGroup::P6,
        PlanePointGroup::_6Mm => PlaneGroup::P6mm,
    })
}

#[cfg(test)]
mod tests;

//! The point group and the space group of a caller's operations in every dimension
//! (`docs/conventions.md`, "Groups of a list of operations"): the point group of a finite group of
//! integer matrices, each with its time reversal, from their signature: the linear parts of the
//! operations, the unitary subgroup of a magnetic group, or the linear parts of a site symmetry,
//! with their time reversal; the space group, the group of the catalogue with the lattice
//! of full rank, as the group of the point group whose operations a change of coordinates
//! carries onto them, with the change.

use crate::analysis::elements::fixed::{Flat, Order};
use crate::basis::CoordinateChange;
use crate::catalogue::affine_group::family::SpaceGroups;
use crate::catalogue::point_group::family::PointGroups;
use crate::catalogue::point_group::{setting_in, signature, with_signature};
use crate::catalogue::sealed::Operations;
use crate::catalogue::{AffineGroupKey, CatalogueKey, PointGroupKey, Setting};
use crate::error::{ConventionalDefect, Error, Result};
use crate::group::translations::TranslationLattice;
use crate::group::{AffineGroup, Group, PointLaw};
use crate::math::exact::{self, BigFraction};
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, NonMagnetic, PointOp};
use smallest_cell::smallest_cell;

/// A group of the catalogue identified from a caller's operations in the basis of a lattice, with
/// the change of coordinates that carries the standard setting onto them. `N` is the dimension.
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
    change_from_standard: CoordinateChange<N>,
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

    /// A change of coordinates (P, p) that carries the standard setting onto the caller's
    /// operations: each element of the group is, modulo the lattice, an operation of the standard
    /// setting changed by it ([`AffineOp::transformed`]). It is unique only up to an element of
    /// the affine normaliser of the group; the one given is fixed by a rule stated where it is
    /// computed.
    pub fn change_from_standard(&self) -> &CoordinateChange<N> {
        &self.change_from_standard
    }

    /// For each element of the group, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), the 0-based index of the
    /// operation of the standard setting that [`change_from_standard`](Self::change_from_standard)
    /// carries onto it.
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

/// A point group of the catalogue identified from point operations in the basis of a lattice,
/// each with its time reversal, with the change of basis that carries the standard setting onto
/// them: the linear parts of a caller's operations, the operations of their
/// [`PointGroupMap`](crate::PointGroupMap) ([`AffineGroup::point_group`]), the operations without
/// time reversal of a magnetic group, its unitary subgroup ([`Setting::unitary_subgroup`]), or the
/// linear parts of a site symmetry with their time reversal
/// ([`SiteSymmetry::point_group`](crate::SiteSymmetry::point_group)), a magnetic point group where
/// they carry time reversal. `N` is the dimension.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(bound(serialize = "K: serde::Serialize, Setting<K>: serde::Serialize"))
)]
#[must_use]
pub struct Identified<K: PointGroupKey, const N: usize> {
    key: K,
    setting: Option<Setting<K>>,
    change_from_standard: CoordinateChange<N>,
    correspondence: Box<[usize]>,
}

impl<K: PointGroupKey, const N: usize> Identified<K, N> {
    /// The group.
    #[must_use]
    pub fn key(&self) -> K {
        self.key
    }

    /// The setting whose operations the operations identified are, matrix and time reversal; none
    /// for operations that are those of the group in another basis of the lattice (a reflection
    /// that interchanges the two basis vectors of the plane).
    #[must_use]
    pub fn setting(&self) -> Option<Setting<K>> {
        self.setting
    }

    /// A change of basis (P, 0) that carries the standard setting onto the operations identified:
    /// each is P⁻¹WP for an operation W of the standard setting, with its time reversal
    /// ([`PointOp::transformed`]). The columns of P⁻¹ are the basis vectors of the standard
    /// setting in the basis of the operations (the caller's lattice, or the setting of the
    /// magnetic group or of the site). By the rule of `docs/conventions.md`, "Groups of a list of
    /// operations": where the operations are those of a [`setting`](Self::setting), its change
    /// from the standard setting ([`Setting::change_from_standard`]), the change ITA prints, the
    /// identity for the standard setting; else P of the smallest cell of the form of the standard
    /// setting whose basis vectors are lattice vectors, so that P⁻¹ is an integer matrix.
    pub fn change_from_standard(&self) -> &CoordinateChange<N> {
        &self.change_from_standard
    }

    /// For each operation identified, in its order, the 0-based index of the operation of the
    /// standard setting that [`change_from_standard`](Self::change_from_standard) carries onto it.
    /// For [`AffineGroup::point_group`] they are the operations of the
    /// [`point_group_map`](AffineGroup::point_group_map), and the element g of the group has the
    /// operation `correspondence[map.correspondence()[g]]` of the standard setting; for
    /// [`Setting::unitary_subgroup`] they are the operations of the setting without time
    /// reversal, in their order; for
    /// [`SiteSymmetry::point_group`](crate::SiteSymmetry::point_group) the operations of the site
    /// symmetry group, in the order of [`SiteSymmetry::group`](crate::SiteSymmetry::group).
    #[must_use]
    pub fn correspondence(&self) -> &[usize] {
        &self.correspondence
    }
}

const OPERATION: &str = "identification of a group with translations";

/// The operations of a group of the catalogue have small entries, and so have the changes of
/// basis that are tried.
const DATA: &str = "the catalogue and the changes of basis tried hold small exact values";

impl<const N: usize> AffineGroup<N>
where
    NonMagnetic: PointGroups<N>,
{
    /// The point group of the catalogue of the linear parts, the operations of the
    /// [`point_group_map`](Self::point_group_map) (`docs/conventions.md`, "Groups of a list of
    /// operations"): a point group of one dimension, a plane point group or a crystal class,
    /// named by how often each combination of determinant and trace occurs, with the change of
    /// basis that carries its standard setting onto the linear parts, in any basis of the lattice:
    /// the change of the setting whose matrices they are where there is one
    /// ([`Setting::change_from_standard`]), else that of the smallest cell of the form of the
    /// standard setting. Every finite group of integer matrices of one, two or three dimensions is
    /// one of these.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::{AffineGroup, AffineOp, Matrix, NonMagnetic, Rational, Vector};
    ///
    /// // m-3m in a primitive basis of the lattice F: the standard setting, in the cubic cell,
    /// // changed by P with the rows (0, 1/2, 1/2), (1/2, 0, 1/2), (1/2, 1/2, 0).
    /// let half = Rational::new(1, 2)?;
    /// let p = Matrix::new([
    ///     [Rational::ZERO, half, half],
    ///     [half, Rational::ZERO, half],
    ///     [half, half, Rational::ZERO],
    /// ]);
    /// let primitive = symcrys::CoordinateChange::from_linear(p)?;
    /// let ops = CrystalClass::MBar3M
    ///     .standard_setting()
    ///     .operations()
    ///     .iter()
    ///     .map(|op| AffineOp::new(*op.transformed(&primitive)?.linear_part(), Vector::zero(), NonMagnetic))
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.point_group()?;
    /// assert_eq!(found.key(), CrystalClass::MBar3M);
    /// assert_eq!(found.setting(), None);
    /// // The cubic cell holds four lattice points: det P = 1/4.
    /// assert_eq!(found.change_from_standard().linear_part().det()?, Rational::new(1, 4)?);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where an entry of the change or of its inverse does not fit. Every
    /// value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where the linear parts are no group of the family, a fault of the crate.
    pub fn point_group(&self) -> Result<Identified<<NonMagnetic as PointGroups<N>>::Key, N>> {
        crate::error::named("AffineGroup::point_group", || {
            identified(self.point_group_map().operations())
        })
    }

    /// The key of the point group of the linear parts, by its signature.
    fn point_group_key(&self) -> <NonMagnetic as PointGroups<N>>::Key {
        point_group_key(self.point_group_map().operations())
    }
}

/// The key of the point group of the family of dimension N with the time reversal T whose
/// operations are `linear`, by its signature: a magnetic point group where the operations carry
/// time reversal.
///
/// # Panics
///
/// Where `linear` is no finite group of integer matrices, each with its time reversal, of the
/// family, a fault of the crate.
pub(crate) fn point_group_key<const N: usize, T: PointGroups<N>>(
    linear: &[PointOp<N, T>],
) -> T::Key {
    with_signature(&signature(linear.iter().copied()))
        .expect("every finite group of integer matrices is a point group of its family")
}

/// The point group of the catalogue whose operations are `linear`, a finite group of integer
/// matrices, each with its time reversal, as [`AffineGroup::point_group`] describes it: its key
/// by its signature, the setting whose operations they are with its change from the standard
/// setting, or else the change of basis to the smallest cell of the form of its standard setting
/// whose basis vectors are lattice vectors.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the change or of its inverse does not fit.
///
/// # Panics
///
/// Where `linear` is no finite group of integer matrices of the family, a fault of the crate.
pub(crate) fn identified<const N: usize, T: PointGroups<N>>(
    linear: &[PointOp<N, T>],
) -> Result<Identified<T::Key, N>> {
    identified_with(linear, None)
}

/// The point group of the catalogue of the group `group`, as [`identified`] gives it of its
/// elements, with the group already built.
///
/// # Errors
///
/// [`Error::Overflow`] where an entry of the change or of its inverse does not fit.
///
/// # Panics
///
/// Where `group` is no group of the family, a fault of the crate.
pub(crate) fn identified_group<const N: usize, T: PointGroups<N>>(
    group: &Group<PointLaw<N, T>>,
) -> Result<Identified<T::Key, N>> {
    identified_with(group.elements(), Some(group))
}

/// [`identified`] of `linear`, with their group where it is built.
fn identified_with<const N: usize, T: PointGroups<N>>(
    linear: &[PointOp<N, T>],
    group: Option<&Group<PointLaw<N, T>>>,
) -> Result<Identified<T::Key, N>> {
    let key = point_group_key(linear);
    let standard = Operations::settings_of(key)[0];
    // A lookup over the settings of the catalogue (GUIDE.md §4, "No duplicates"; the rule of
    // `docs/conventions.md`, "Groups of a list of operations"): operations that are those of a
    // setting have the change of that setting from the standard setting, the basis from which the
    // crate builds it and which ITA prints, so that a setting and the identification of its
    // operations agree. The smallest cell of the standard setting would give them another change
    // of the same group, which differs from the printed one by an element of its normaliser. Every
    // other input takes the smallest cell of the standard setting.
    if let Some(setting) = setting_in(key, linear) {
        let change = *setting.change_from_standard();
        let carried = standard
            .operations()
            .iter()
            .map(|op| op.transformed(&change))
            .collect::<Result<Vec<_>>>()?;
        let correspondence = linear
            .iter()
            .map(|op| {
                carried
                    .iter()
                    .position(|w| w == op)
                    .expect("the change of a setting carries the standard setting onto it")
            })
            .collect();
        return Ok(Identified {
            key,
            setting: Some(setting),
            change_from_standard: change,
            correspondence,
        });
    }
    let (q, correspondence) = smallest_cell(
        standard.operations(),
        Operations::generators_of(standard),
        linear,
        group,
    )?;
    Ok(Identified {
        key,
        setting: None,
        change_from_standard: CoordinateChange::from_linear(q.inverse()?)?,
        correspondence,
    })
}

impl<const N: usize> AffineGroup<N>
where
    NonMagnetic: SpaceGroups<N>,
{
    /// The space group of the operations, the group of the catalogue with a lattice of full rank:
    /// a line group in one dimension, a plane group in two (`docs/conventions.md`, "Groups of a
    /// list of operations"). It is the group of the point group of the operations
    /// ([`point_group`](Self::point_group)) whose standard setting a change of coordinates (P, p)
    /// carries onto them modulo ℤᴺ. P is the identity, or else the first matrix of determinant 1
    /// with entries from {−1, 0, 1}, in reading order (−1 < 0 < 1), with which some origin carries
    /// the standard setting onto the operations; p is the least such origin in [0, 1)ᴺ, by its
    /// coordinates in order. Two groups of the catalogue differ by more than a change of
    /// determinant 1, so that one group at most is carried. So operations in a conventional cell
    /// of their lattice are found, and those in another basis that such a P reaches; the change
    /// is the identity exactly where there is a setting. In the plane the axes of a rectangular
    /// group exchanged are found by the quarter turn (a′, b′) = (b, −a), and `cm` with the basis
    /// (−a, −a − b) of its lattice by P with rows (−1, −1), (0, −1).
    ///
    /// ```
    /// use symcrys::plane_groups::PlaneGroup;
    /// use symcrys::{AffineGroup, CoordinateChange, Matrix, Rational, Vector};
    ///
    /// // p2mg with its origin moved to (3/4, 0), on a mirror line.
    /// let shift = Vector::new([Rational::new(3, 4)?, Rational::ZERO]);
    /// let change = CoordinateChange::new(Matrix::identity(), shift)?;
    /// let ops = PlaneGroup::P2mg
    ///     .standard_setting()
    ///     .operations()
    ///     .iter()
    ///     .map(|op| op.transformed(&change))
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let found = AffineGroup::new(&ops)?.space_group()?;
    /// assert_eq!(found.key(), PlaneGroup::P2mg);
    /// assert_eq!(found.setting(), None);
    /// // The translation (1/2, 0) maps p2mg onto itself, so the least origin is (1/4, 0).
    /// let least = Vector::new([Rational::new(1, 4)?, Rational::ZERO]);
    /// assert_eq!(found.change_from_standard().origin_shift(), &least);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotConventional`] for operations that no such change carries from a group of the
    /// catalogue: linear parts that it carries from no group of the point group
    /// ([`ConventionalDefect::LinearParts`]), or a translation besides ℤᴺ that it carries onto no
    /// centring translation ([`ConventionalDefect::Translation`]); [`Error::Overflow`] where a
    /// value of the change does not fit. Every value on the way is exact.
    ///
    /// # Panics
    ///
    /// Where a change of the list carries the linear parts and the centring translations of a
    /// group of the point group onto those of the operations but none carries a group with an
    /// origin, a fault of the crate. The two groups are then of one arithmetic class, and a
    /// change that carries the one group onto the other is X·P for X in the normaliser of the
    /// class. In one and two dimensions the groups of a class are symmorphic and differ by an
    /// origin only (X = I), except in the classes of the plane groups `pm`, `p2mm` and `p4mm`,
    /// whose normalisers have as matrices of determinant 1 only ±I and the quarter turns; the
    /// changes of the list are closed under these, multiplied from the left.
    pub fn space_group(&self) -> Result<AffineIdentified<<NonMagnetic as SpaceGroups<N>>::Key, N>> {
        crate::error::named("AffineGroup::space_group", || {
            let point = self.point_group_key();
            let linear: Vec<Matrix<i64, N>> = self
                .point_group_map()
                .operations()
                .iter()
                .map(|op| *op.linear_part())
                .collect();
            let pure: Vec<usize> = (0..self.reduced_operations().len())
                .filter(|&i| {
                    let e = &self.reduced_operations()[i];
                    *e.linear_part() == Matrix::identity()
                        && *e.translation_part() != Vector::zero()
                })
                .collect();
            let changes = changes_of_basis::<N>();
            // For each change that carries the linear parts of a group of the point group, the
            // first translation it carries onto no centring translation of the group; the latest of
            // these.
            let mut admitted = false;
            let mut latest: Option<usize> = None;
            let mut lattice = false;
            for &key in <<NonMagnetic as SpaceGroups<N>>::Key as CatalogueKey>::ALL {
                let setting = Operations::settings_of(key)[0];
                if setting.point_group().key() != point {
                    continue;
                }
                let own: Vec<Matrix<i64, N>> = setting
                    .point_group_map()
                    .operations()
                    .iter()
                    .map(|op| *op.linear_part())
                    .collect();
                for change in &changes {
                    if !carries_linear_parts(&own, change, &linear) {
                        continue;
                    }
                    admitted = true;
                    let carried = self.centring_carried(setting.centring(), &change.0, &pure)?;
                    if let Some(at) = carried.iter().position(|k| !k) {
                        latest = latest.max(Some(at));
                        continue;
                    }
                    if carried.len() != setting.centring().len() {
                        continue;
                    }
                    lattice = true;
                    if let Some((found, correspondence)) =
                        self.carried(setting.operations(), setting.generators(), change)?
                    {
                        let identity = found == CoordinateChange::identity();
                        return Ok(AffineIdentified {
                            key,
                            setting: identity.then_some(setting),
                            change_from_standard: found,
                            correspondence,
                        });
                    }
                }
            }
            if !admitted {
                return Err(Error::NotConventional {
                    operation: OPERATION,
                    conventional_defect: ConventionalDefect::LinearParts,
                });
            }
            if !lattice {
                let at = latest.expect(
                    "a group of each point group has no centring, so that it carries no \
                     translation besides the lattice",
                );
                return Err(Error::NotConventional {
                    operation: OPERATION,
                    conventional_defect: ConventionalDefect::Translation { index: pure[at] },
                });
            }
            panic!(
                "every group of the family in a conventional cell is a group of the catalogue with \
                 another origin or in another orientation of the cell"
            );
        })
    }
}

/// The change of coordinates onto a group, for every dimension.
impl<const N: usize> AffineGroup<N> {
    /// For each translation of the elements `pure`, whether the change of basis P carries it onto
    /// one of the centring translations of a setting: P·t modulo ℤᴺ among them.
    fn centring_carried(
        &self,
        centring: &[Vector<Rational, N>],
        turn: &Matrix<i64, N>,
        pure: &[usize],
    ) -> Result<Vec<bool>> {
        let p = turn.to_rational().expect(DATA);
        pure.iter()
            .map(|&i| {
                let t = p.checked_apply(self.reduced_operations()[i].translation_part())?;
                Ok(centring.contains(&t.fract()))
            })
            .collect()
    }

    /// The change (P, p), with `(turn, q)` the matrices P and P⁻¹, with the least origin p of those
    /// that carry the operations of a setting onto the group, with the correspondence; none where
    /// P admits no origin. The setting has the operations `operations`, generated by
    /// `generators`; its linear parts and centring translations are carried onto the group's by
    /// P.
    ///
    /// An operation (W, w) of the setting is carried onto an element (P⁻¹WP, w′) of the group
    /// where w + (W − I)p ≡ P·w′ modulo ℤᴺ, that is where (W, w − P·w′) fixes p modulo ℤᴺ. So the
    /// origins are the points that each generator (W, w) fixes in this way for one of the
    /// elements (P⁻¹WP, w′), centring translations included: the flats of the fixed sets
    /// ([`Flat::fixed_by`]) met generator by generator, in exact fractions, each written as its
    /// least translate with its coordinates compared from the first on. Their constants are
    /// checked from the least on.
    fn carried(
        &self,
        operations: &[AffineOp<N>],
        generators: &[AffineOp<N>],
        (turn, q): &(Matrix<i64, N>, Matrix<i64, N>),
    ) -> Result<Option<(CoordinateChange<N>, Box<[usize]>)>> {
        let lattice = TranslationLattice::full();
        let int = |n: i64| BigFraction::of(Rational::try_from(n).expect(DATA));
        let p_rows = turn.rows().map(|r| r.map(int));
        let mut flats = vec![Flat::whole(Order::Forwards)];
        for op in generators {
            let w = op.linear_part();
            if *w == Matrix::identity() {
                continue;
            }
            let image = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            let mut met: Vec<Flat<N>> = Vec::new();
            for element in self
                .reduced_operations()
                .iter()
                .filter(|e| *e.linear_part() == image)
            {
                // w − P·w′.
                let moved = exact::image(
                    &p_rows,
                    &exact::components(element.translation_part().components()),
                );
                let translation: [BigFraction; N] = std::array::from_fn(|i| {
                    BigFraction::of(op.translation_part()[i]).sub(&moved[i])
                });
                for f in &flats {
                    for g in f.fixed_by(w, &translation, &lattice)? {
                        if !met.contains(&g) {
                            met.push(g);
                        }
                    }
                }
            }
            flats = met;
        }
        let mut candidates: Vec<&[BigFraction; N]> = flats.iter().map(Flat::constant).collect();
        candidates.sort_by(|a, b| {
            a.iter()
                .zip(b.iter())
                .map(|(x, y)| x.cmp_value(y))
                .find(|o| o.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for p in candidates {
            if let Some(correspondence) = self.correspondence_under(operations, turn, q, p)? {
                let mut shift = [Rational::ZERO; N];
                for (s, x) in shift.iter_mut().zip(p) {
                    *s = x.to_rational(OPERATION)?;
                }
                let basis = turn.to_rational().expect(DATA);
                let change = CoordinateChange::new(basis, Vector::new(shift))?;
                return Ok(Some((change, correspondence)));
            }
        }
        Ok(None)
    }

    /// For each element, the index of the operation (W, w) of `ops` that the change (P, p) carries
    /// onto it modulo ℤᴺ: (P⁻¹WP, P⁻¹(w + (W − I)p)), computed in exact fractions; none where the
    /// changed operations are not the group. A changed translation that does not fit once reduced
    /// is no translation of an element.
    ///
    /// The change is written out here rather than made by [`AffineOp::transformed`]: p is a
    /// candidate origin, the constant of a flat in exact fractions of any length, and the changed
    /// translation is reduced modulo ℤᴺ before it must fit, where it refuses this candidate;
    /// `transformed` takes p as a [`CoordinateChange`] in rationals and refuses with an overflow a
    /// translation that does not fit before its reduction.
    fn correspondence_under(
        &self,
        ops: &[AffineOp<N>],
        turn: &Matrix<i64, N>,
        q: &Matrix<i64, N>,
        p: &[BigFraction; N],
    ) -> Result<Option<Box<[usize]>>> {
        let group = self.group();
        if ops.len() != group.order() {
            return Ok(None);
        }
        let int = |n: i64| BigFraction::of(Rational::try_from(n).expect(DATA));
        let q_rows = q.rows().map(|r| r.map(int));
        let mut correspondence = vec![usize::MAX; group.order()];
        for (j, op) in ops.iter().enumerate() {
            let w = op.linear_part();
            let linear = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            // w + (W − I)p.
            let wp = exact::image(&w.rows().map(|r| r.map(int)), p);
            let moved: [BigFraction; N] = std::array::from_fn(|i| {
                BigFraction::of(op.translation_part()[i])
                    .add(&wp[i])
                    .sub(&p[i])
            });
            let changed = exact::image(&q_rows, &moved).map(|c| c.fract());
            let mut translation = [Rational::ZERO; N];
            for (t, c) in translation.iter_mut().zip(&changed) {
                let Ok(r) = c.to_rational(OPERATION) else {
                    return Ok(None);
                };
                *t = r;
            }
            let element = AffineOp::new(linear, Vector::new(translation), NonMagnetic)?;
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

/// The changes of basis P that are tried, in their order, each with P⁻¹: the identity, then the
/// matrices of determinant 1 with entries from {−1, 0, 1} in reading order, −1 < 0 < 1.
fn changes_of_basis<const N: usize>() -> Vec<(Matrix<i64, N>, Matrix<i64, N>)> {
    let mut changes = vec![(Matrix::identity(), Matrix::identity())];
    let count = 3_usize.pow(u32::try_from(N * N).expect(DATA));
    for k in 0..count {
        // The entries in reading order, the first the most significant digit in base 3.
        let mut digits = k;
        let mut entries = [[0_i64; N]; N];
        for index in (0..N * N).rev() {
            entries[index / N][index % N] = i64::try_from(digits % 3).expect(DATA) - 1;
            digits /= 3;
        }
        let m = Matrix::new(entries);
        if m.det() == Ok(1) && m != Matrix::identity() {
            changes.push((m, m.unimodular_inverse().expect(DATA)));
        }
    }
    changes
}

/// Whether P⁻¹WP for the linear parts W of a setting, `own`, are the linear parts of the group,
/// with P and P⁻¹ the pair `turn`. P is one of the unimodular [`changes_of_basis`], whose inverse
/// is an integer matrix, so that P⁻¹WP is the product of integer matrices, without the rational
/// conjugation and the decision whether it is an integer matrix that [`PointOp::transformed`]
/// makes for any P.
fn carries_linear_parts<const N: usize>(
    own: &[Matrix<i64, N>],
    (turn, q): &(Matrix<i64, N>, Matrix<i64, N>),
    linear: &[Matrix<i64, N>],
) -> bool {
    own.len() == linear.len()
        && own.iter().all(|w| {
            let image = q
                .checked_mul(w)
                .and_then(|m| m.checked_mul(turn))
                .expect(DATA);
            linear.contains(&image)
        })
}

mod smallest_cell;

#[cfg(test)]
mod tests;

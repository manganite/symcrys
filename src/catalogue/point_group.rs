//! What the families of point groups share, in every dimension: the generators and the group of a
//! setting, generated from ITA's selected generators by ITA's rule of order, and the properties a
//! group of point operations decides by itself (its crystal system by the rules of its dimension,
//! whether it holds −I, whether every operation is a rotation, whether it fixes a vector, its Laue
//! class).

use std::fmt::Debug;
use std::sync::OnceLock;

use super::{CatalogueKey, Setting, sealed};
use crate::analysis::classification::classify;
use crate::analysis::descriptions::Sense;
use crate::basis::{CellRestrictions, CoordinateChange, restrictions_of};
use crate::group::magnetic::{self, Member};
use crate::group::{Group, PointLaw};
use crate::math::{Matrix, Rational};
use crate::op::{Magnetic, NonMagnetic, PointOp, TimeReversal};

/// The key of a family of point groups: the crystal classes, the magnetic point groups and the
/// plane point groups. Each family has its dimension, which its operations carry: the operations
/// of a [`CrystalClass`](crate::crystal_classes::CrystalClass) are
/// [`PointOp<3>`](crate::PointOp), those of a
/// [`MagneticPointGroup`](crate::magnetic_point_groups::MagneticPointGroup)
/// `PointOp<3, Magnetic>` and those of a
/// [`PlanePointGroup`](crate::plane_point_groups::PlanePointGroup) `PointOp<2>`.
///
/// The trait is sealed: the families are those of the crate.
pub trait PointGroupKey: CatalogueKey + sealed::Operations {}

impl<K: PointGroupKey> Setting<K> {
    /// The restrictions on the parameters of the conventional cell of the setting (ITA 2016 Table
    /// 2.1.1.1, p. 143): which edges and angles are equal, which angles are fixed, which
    /// parameters are left to be determined and which angle is conventionally taken non-acute.
    /// They are those of the conventional coordinate system of the setting, with the unique axis
    /// of a monoclinic setting (`docs/conventions.md`, "Classifications"); a magnetic point group
    /// has those of its family group. They are computed from the metric tensors that the
    /// operations keep.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::lattices::{CellAngle, CellParameter};
    /// use symcrys::plane_point_groups::PlanePointGroup;
    /// use CellParameter::{A, Alpha, B, Beta, C, Gamma};
    ///
    /// let restrictions = CrystalClass::Bar3M.standard_setting().cell_restrictions(); // -3m1
    /// assert_eq!(restrictions.parameters, [A, C]);
    /// assert_eq!(restrictions.equal_parameters, [vec![A, B]]);
    /// assert_eq!(
    ///     restrictions.fixed_angles,
    ///     [(CellAngle::Alpha, 90.0), (CellAngle::Beta, 90.0), (CellAngle::Gamma, 120.0)]
    /// );
    ///
    /// let restrictions = CrystalClass::Bar3M.setting(3)?.cell_restrictions(); // rhombohedral axes
    /// assert_eq!(restrictions.parameters, [A, Alpha]);
    /// assert_eq!(restrictions.equal_parameters, [vec![A, B, C], vec![Alpha, Beta, Gamma]]);
    /// assert!(restrictions.fixed_angles.is_empty());
    ///
    /// let oblique = PlanePointGroup::_2.standard_setting().cell_restrictions();
    /// assert_eq!(oblique.parameters, [A, B, Gamma]);
    /// assert_eq!(oblique.non_acute_angles, [CellAngle::Gamma]);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    pub fn cell_restrictions<const N: usize, T: TimeReversal>(self) -> CellRestrictions
    where
        K: sealed::Operations<Operation = PointOp<N, T>>,
    {
        restrictions_of(self.operations().iter().map(PointOp::linear_part))
    }
}

/// A setting of a point group as data: its selected generators, as matrices W, and its basis in
/// the standard setting, the columns of P with (a′, b′) = (a, b)·P; none for the standard setting.
/// The basis is convention data (`docs/conventions.md`, "Settings"). The plane point groups hold
/// their settings so; the crystal classes name their bases by cells of a lattice
/// (`LatticeCell`), which the crate has for space only.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SettingData<const N: usize> {
    pub(crate) generators: &'static [Matrix<i64, N>],
    pub(crate) basis: Option<Matrix<i64, N>>,
}

impl<const N: usize> SettingData<N> {
    /// The setting of the generators `generators` in the basis of the standard setting.
    pub(crate) const fn standard(generators: &'static [Matrix<i64, N>]) -> Self {
        Self {
            generators,
            basis: None,
        }
    }

    /// The setting in the basis `basis` of the standard setting.
    pub(crate) const fn in_basis(self, basis: Matrix<i64, N>) -> Self {
        Self {
            generators: self.generators,
            basis: Some(basis),
        }
    }

    /// The change of coordinates from the standard setting to the setting.
    ///
    /// # Panics
    ///
    /// Where the basis is singular, a fault of the crate's data.
    pub(crate) fn change(self) -> CoordinateChange<N> {
        self.basis.map_or_else(CoordinateChange::identity, |basis| {
            CoordinateChange::from_linear(basis.to_rational().expect(SMALL))
                .expect("the basis of a setting is invertible")
        })
    }
}

/// The bases of the settings have small entries.
const SMALL: &str = "the basis of a setting has small entries";

/// The generators of a setting of a point group, the group they generate, and, computed on first
/// use, the change of coordinates from the standard setting of the group to the setting.
pub(crate) struct PointSetting<const N: usize, T: TimeReversal> {
    pub(crate) generators: Box<[PointOp<N, T>]>,
    pub(crate) group: Group<PointLaw<N, T>>,
    /// Boxed, so that the settings the catalogue holds side by side stay small.
    change: OnceLock<Box<CoordinateChange<N>>>,
}

impl<const N: usize, T: TimeReversal> PointSetting<N, T> {
    /// The group of `generators`, in ITA's order of the general position, of at most `bound`
    /// operations.
    ///
    /// # Panics
    ///
    /// Where the generators generate no point group of that bound, a fault of the crate's data.
    pub(crate) fn generated(generators: Box<[PointOp<N, T>]>, bound: usize) -> Self {
        let group = Group::from_generators(PointLaw::default(), &generators, bound)
            .expect("ITA's selected generators generate a crystallographic point group");
        Self {
            generators,
            group,
            change: OnceLock::new(),
        }
    }

    /// The change of coordinates from the standard setting of the group to the setting, computed
    /// by `init` on first use.
    pub(crate) fn change(
        &self,
        init: impl FnOnce() -> CoordinateChange<N>,
    ) -> &CoordinateChange<N> {
        self.change.get_or_init(|| Box::new(init()))
    }

    /// The setting with its change of coordinates from the standard setting given.
    pub(crate) fn with_change(self, change: CoordinateChange<N>) -> Self {
        // A new setting has no change yet.
        let _ = self.change.set(Box::new(change));
        self
    }

    /// The matrices W of the operations, in their order.
    pub(crate) fn matrices(&self) -> impl Iterator<Item = Matrix<i64, N>> + '_ {
        self.group.elements().iter().map(|op| *op.linear_part())
    }
}

impl<const N: usize> PointSetting<N, Magnetic> {
    /// The group `member` of the magnetic superfamily of the group of `setting`, generated from
    /// the generators of the setting with their time reversal ([`magnetic::generators`]), so that
    /// operation k of a white or black-and-white group is operation k of the setting with its time
    /// reversal (`docs/conventions.md`, "Operations and their order").
    ///
    /// # Panics
    ///
    /// Where the time-reversal assignment of a black-and-white group does not have one entry per
    /// generator, where the group exceeds `bound`, and where it does not have the order of
    /// `member`, |F| or 2|F|, which only a black-and-white group can miss: its assignment then
    /// defines no homomorphism onto {1, 1′}. Each is a fault of the crate's data.
    pub(crate) fn magnetic<K>(setting: Setting<K>, member: Member<'_>, bound: usize) -> Self
    where
        K: PointGroupKey<Operation = PointOp<N>>,
    {
        let point = Self::generated(magnetic::generators(setting.generators(), member), bound);
        assert_eq!(
            point.group.elements().len(),
            member.order(setting.operations().len()),
            "the time-reversal assignment of a black-and-white group reverses time on the \
             operations outside a subgroup of index 2"
        );
        point
    }
}

/// The operations in the basis whose vectors are the columns of `basis` in the current one, each
/// with its time reversal.
///
/// # Panics
///
/// Where `basis` is singular or carries an operation onto no integer matrix, a fault of the
/// crate's data: the basis of a setting keeps the lattice of the group.
pub(crate) fn carried<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    basis: Matrix<Rational, N>,
) -> Vec<PointOp<N, T>> {
    carried_by(
        operations,
        &CoordinateChange::from_linear(basis).expect("the basis of a setting is invertible"),
    )
}

/// The operations changed by `change`, each with its time reversal, as [`carried`] gives them.
fn carried_by<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    change: &CoordinateChange<N>,
) -> Vec<PointOp<N, T>> {
    operations
        .iter()
        .map(|op| {
            op.transformed(change)
                .expect("the basis of a setting keeps the lattice of the group")
        })
        .collect()
}

/// The setting of `key` whose operations are `operations` without their time reversal, and the
/// time reversal of each of its generators among them; `None` where no setting has them, as for
/// a grey group, which holds each matrix twice.
pub(crate) fn assignment_in<const N: usize, K>(
    key: K,
    operations: &[PointOp<N, Magnetic>],
) -> Option<(Setting<K>, Box<[bool]>)>
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let distinct = linear_parts(operations.iter().map(|op| *op.linear_part()));
    if distinct.len() != operations.len() {
        return None;
    }
    let unitary: Vec<PointOp<N>> = operations
        .iter()
        .map(|op| op.with_time_reversal(NonMagnetic))
        .collect();
    let setting = setting_in(key, &unitary)?;
    let reversed = setting
        .generators()
        .iter()
        .map(|g| {
            operations
                .iter()
                .find(|op| op.linear_part() == g.linear_part())
                .expect("every operation of the setting is among the operations")
                .has_time_reversal()
        })
        .collect();
    Some((setting, reversed))
}

/// The settings of the black-and-white group of the group of `standard` whose generators carry
/// the time reversal `reversed`: `standard` with `reversed`, then the setting with the time
/// reversal of its generators that the operations of that group are in each of `bases`, the
/// columns of each the vectors of the basis in the current one, each setting once, in the order
/// of the bases, each with the change from the first: the identity, then the first basis that
/// leads to it.
///
/// # Panics
///
/// Where `reversed` defines no homomorphism onto {1, 1′}, the group exceeds `bound`, or the
/// operations in a basis are no setting of the group, a fault of the crate's data: the bases are
/// those of settings of the group.
pub(crate) fn settings_in_bases<const N: usize, K>(
    standard: Setting<K>,
    reversed: &[bool],
    bases: &[Matrix<Rational, N>],
    bound: usize,
) -> Vec<(Setting<K>, Box<[bool]>, CoordinateChange<N>)>
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let operations = PointSetting::magnetic(standard, Member::BlackWhite(reversed), bound)
        .group
        .elements()
        .to_vec();
    let mut settings = vec![(standard, reversed.into(), CoordinateChange::identity())];
    for &basis in bases {
        let change =
            CoordinateChange::from_linear(basis).expect("the basis of a setting is invertible");
        let (setting, time_reversal) =
            assignment_in(standard.key(), &carried_by(&operations, &change)).expect(
                "a black-and-white group in the basis of a setting is a setting of its group",
            );
        if !settings
            .iter()
            .any(|(s, t, _)| *s == setting && *t == time_reversal)
        {
            settings.push((setting, time_reversal, change));
        }
    }
    settings
}

/// The properties a point group decides by its operations alone: its crystal system by the rules
/// of its dimension, whether it holds −I, whether a vector is fixed by every operation, whether
/// every operation is a rotation.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Properties<S> {
    pub(crate) system: S,
    pub(crate) centrosymmetric: bool,
    pub(crate) polar: bool,
    pub(crate) enantiomorphic: bool,
}

impl<S: Copy> Properties<S> {
    /// The properties of the group of a setting, its crystal system by `rules`.
    pub(crate) fn of<const N: usize>(
        point: &PointSetting<N, NonMagnetic>,
        rules: &[(Requirement, S)],
    ) -> Self {
        Self {
            system: crystal_system(point.matrices(), rules),
            centrosymmetric: holds_minus_identity(point.matrices()),
            polar: fixes_a_vector(point.matrices()),
            enantiomorphic: all_rotations(point.matrices()),
        }
    }
}

/// A condition a group of point operations meets, to be of a crystal system.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Requirement {
    /// More than `more_than` distinct operations of order `order` as [`classify`] gives it, an
    /// operation being given by its order, axis and sense; every operation counts but a
    /// reflection of even dimension. In three dimensions the order is that of the rotation −W of
    /// an operation with det W = −1, so that a rotoinversion counts as its rotation and a
    /// reflection as the twofold rotation about its normal; in one dimension the reflection has
    /// the order 2.
    Rotations { order: u8, more_than: usize },
    /// A reflection of even dimension, which is the product of no rotation with −I.
    Reflection,
    /// No condition: every group meets it.
    Always,
}

/// The crystal system of a group of point operations given by their matrices: the system of the
/// first rule whose requirement the group meets. The rules of a dimension state the minimum
/// symmetry of its crystal systems, so that each picks out the point groups ITA lists for it (ITA
/// 2016 Table 2.1.1.1, p. 143).
///
/// # Panics
///
/// Where a matrix is no crystallographic point operation, or no rule applies, a fault of the
/// crate's data.
pub(crate) fn crystal_system<const N: usize, S: Copy>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
    rules: &[(Requirement, S)],
) -> S {
    let mut rotations: Vec<(u8, Option<[i64; N]>, Option<Sense>)> = Vec::new();
    let mut reflection = false;
    for w in linear {
        let c = classify(&w).expect("an operation of a point group is crystallographic");
        if c.has_rotation_part() {
            let rotation = (c.n, c.axis, c.sense(c.axis.as_ref()));
            if !rotations.contains(&rotation) {
                rotations.push(rotation);
            }
        } else {
            reflection = true;
        }
    }
    let meets = |requirement: Requirement| match requirement {
        Requirement::Rotations { order, more_than } => {
            rotations.iter().filter(|r| r.0 == order).count() > more_than
        }
        Requirement::Reflection => reflection,
        Requirement::Always => true,
    };
    rules
        .iter()
        .find(|(requirement, _)| meets(*requirement))
        .map(|&(_, system)| system)
        .expect("the last rule of a dimension has no requirement")
}

/// Whether −I is among the matrices: the inversion in odd dimension, the twofold rotation in the
/// plane.
///
/// # Panics
///
/// Where −I does not fit, which no matrix of the crate's dimensions meets.
pub(crate) fn holds_minus_identity<const N: usize>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
) -> bool {
    let minus = Matrix::<i64, N>::identity().checked_neg().expect("−I fits");
    linear.into_iter().any(|w| w == minus)
}

/// Whether every matrix is a rotation, det W = 1.
pub(crate) fn all_rotations<const N: usize>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
) -> bool {
    linear.into_iter().all(|w| w.det() == Ok(1))
}

/// Whether a vector is fixed by every matrix of a group: whether their sum, |G| times the
/// projection onto the vectors every operation fixes, is not zero.
///
/// # Panics
///
/// Where a sum does not fit, which the small matrices of a point group never meet.
pub(crate) fn fixes_a_vector<const N: usize>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
) -> bool {
    let mut sum = [[0_i64; N]; N];
    for w in linear {
        for (i, row) in w.rows().iter().enumerate() {
            for (j, x) in row.iter().enumerate() {
                sum[i][j] = sum[i][j]
                    .checked_add(*x)
                    .expect("the sum of the matrices of a point group is small");
            }
        }
    }
    sum.iter().flatten().any(|&x| x != 0)
}

/// The Laue class of a point group: the group of the family one of whose settings has the
/// operations of the standard setting of `key` together with their products with −I (ITA 2016
/// § 3.2.1.1, p. 720). The matrices are a group of one type, so that one group of the family has
/// a setting of them; the search begins at `key`, which is its own Laue class where it holds −I,
/// so that the groups before it are built only where it needs them. This search is a fast path
/// of the kind `GUIDE.md` §4 ("No duplicates") calls a lookup: its input is itself of the
/// catalogue, a key; it answers from the settings of the catalogue what the general algorithm
/// computes, the key by the signature of the operations and [`setting_in`] of that key; and a test
/// over that whole domain, `the_search_over_the_settings_and_the_signature_find_the_same_setting`,
/// holds the two equal for every key of each family of point groups without time reversal, the
/// families that ask it.
///
/// # Panics
///
/// Where the family lacks that group, a fault of the crate's data.
pub(crate) fn laue_class<const N: usize, K>(key: K) -> K
where
    K: PointGroupKey<Operation = PointOp<N>>,
{
    let standard = K::settings_of(key)[0];
    let laue: Vec<PointOp<N>> = with_centre(&linear_parts(
        K::operations_of(standard)
            .iter()
            .map(|op| *op.linear_part()),
    ))
    .into_iter()
    .map(|w| PointOp::new(w, (), NonMagnetic).expect("−W of a point operation W is one"))
    .collect();
    let start = K::ALL
        .iter()
        .position(|&k| k == key)
        .expect("a key is among the keys of its family");
    K::ALL[start..]
        .iter()
        .chain(&K::ALL[..start])
        .find_map(|&k| setting_in(k, &laue))
        .expect("a family holds the Laue class of each of its groups")
        .key()
}

/// A family of point groups without time reversal, whose groups act on the lattices of the
/// lattice systems of their dimension: the crystal classes, the plane point groups and the point
/// groups of one dimension.
pub(crate) trait Holohedries: PointGroupKey {
    /// The type that names the lattice systems of the family, four in the plane and seven in
    /// space (ITA 2016 § 1.3.4.4.2, p. 39): in three dimensions
    /// [`LatticeSystem`](crate::lattices::LatticeSystem); in the plane
    /// [`PlaneLatticeSystem`](crate::lattices::PlaneLatticeSystem); on the line `()`,
    /// as one dimension has one crystal family, one crystal system and one Bravais lattice, which
    /// need no name (ITA 2016 § 2.1.3.16, p. 172), and so one lattice system.
    type System: Copy + PartialEq + Debug + 'static;

    /// The lattice systems on whose lattices the group acts, those of its crystal system.
    fn lattice_systems_of(key: Self) -> &'static [Self::System];

    /// The holohedry of the group, that of the lattice systems on whose lattices it acts
    /// ([`holohedry`]): for a trigonal class the hexagonal holohedry `6/mmm`.
    fn holohedry_of(key: Self) -> Self {
        holohedry(Self::lattice_systems_of(key))
    }
}

/// The holohedry of lattice systems: of the groups of the family that act on the lattices of one of
/// `systems`, the one of the highest order. The holohedry of a lattice is the point symmetry of the
/// lattice, the geometric crystal class of its Bravais group (ITA 2016 § 1.3.4.3, p. 37; § 3.1.1.4,
/// p. 698), which holds every point group that acts on the lattice. For one lattice system it is
/// the holohedry of the system, one for each system (ITA 2016 § 1.3.4.4.2 and Table 1.3.4.1,
/// p. 39); for the lattice systems on whose lattices a group acts it is the holohedry of the group:
/// that of the one lattice system, and for a trigonal class, which acts on hexagonal and on
/// rhombohedral lattices, the hexagonal holohedry `6/mmm`, the holohedry on whose symmetry elements
/// the limiting forms lie ("for the trigonal point groups, the hexagonal holohedry", ITA 2016
/// § 3.2.1.2.2, p. 723).
///
/// # Panics
///
/// Where no group or more than one of the highest order acts on the lattices of the systems, a
/// fault of the crate's data.
pub(crate) fn holohedry<K: Holohedries>(systems: &[K::System]) -> K {
    let order = |k: K| K::operations_of(K::settings_of(k)[0]).len();
    let acting: Vec<K> = K::ALL
        .iter()
        .copied()
        .filter(|&k| K::lattice_systems_of(k).iter().any(|l| systems.contains(l)))
        .collect();
    let highest = acting
        .iter()
        .map(|&k| order(k))
        .max()
        .expect("groups of the family act on the lattices of every lattice system");
    match acting
        .iter()
        .filter(|&&k| order(k) == highest)
        .collect::<Vec<_>>()[..]
    {
        [&k] => k,
        _ => unreachable!("one group of the highest order acts on the lattices of {systems:?}"),
    }
}

/// The setting of a group of the family whose operations are `operations`, each with its time
/// reversal, distinct and in any order; `None` where no setting has them. The search over the
/// settings of the family is a fast path of the kind `GUIDE.md` §4 ("No duplicates") calls a
/// lookup: its input is itself of the catalogue, the linear parts of a setting of a group with
/// translations (`Setting::point_group`, its one caller); it answers from the settings of the
/// catalogue what the general algorithm computes, the key by the signature of the operations and
/// [`setting_in`] of that key; and a test over that whole domain,
/// `the_search_over_the_settings_and_the_signature_find_the_same_setting`, holds the two equal for
/// the point groups of every setting of every family of groups with translations, and for every
/// setting of every family of point groups.
pub(crate) fn setting_of_operations<const N: usize, T, K>(
    operations: &[PointOp<N, T>],
) -> Option<Setting<K>>
where
    T: TimeReversal,
    K: PointGroupKey<Operation = PointOp<N, T>>,
{
    K::ALL.iter().find_map(|&key| setting_in(key, operations))
}

/// The setting of `key` whose operations are `operations`, each with its time reversal (its
/// matrix alone without time reversal), distinct and in any order; `None` where no setting of
/// `key` has them.
pub(crate) fn setting_in<const N: usize, T, K>(
    key: K,
    operations: &[PointOp<N, T>],
) -> Option<Setting<K>>
where
    T: TimeReversal,
    K: PointGroupKey<Operation = PointOp<N, T>>,
{
    K::settings_of(key).iter().copied().find(|&s| {
        let own = K::operations_of(s);
        own.len() == operations.len() && operations.iter().all(|op| own.contains(op))
    })
}

/// The distinct matrices of a list, in the order of their first occurrence.
pub(crate) fn linear_parts<const N: usize>(
    matrices: impl Iterator<Item = Matrix<i64, N>>,
) -> Vec<Matrix<i64, N>> {
    let mut distinct = Vec::new();
    for w in matrices {
        if !distinct.contains(&w) {
            distinct.push(w);
        }
    }
    distinct
}

/// The matrices of a list without repetitions together with their products with −I, without
/// repetitions.
///
/// # Panics
///
/// Where a negation does not fit, which the matrices of a point group never meet.
pub(crate) fn with_centre<const N: usize>(matrices: &[Matrix<i64, N>]) -> Vec<Matrix<i64, N>> {
    linear_parts(matrices.iter().copied().chain(matrices.iter().map(|w| {
        w.checked_neg()
            .expect("the matrices of a point group have small entries")
    })))
}

/// Whether the distinct matrices of a list are those of `set`, a list without repetitions.
pub(crate) fn same_set<'a, const N: usize>(
    matrices: impl Iterator<Item = &'a Matrix<i64, N>>,
    set: &[Matrix<i64, N>],
) -> bool {
    let distinct = linear_parts(matrices.copied());
    distinct.len() == set.len() && distinct.iter().all(|w| set.contains(w))
}

/// The axis of the first operation that has one (a rotation of order 2 or more, a rotoinversion,
/// a reflection), as [`classify`] gives it.
///
/// # Panics
///
/// Where a matrix is no crystallographic point operation, a fault of the crate's data.
pub(crate) fn first_axis<const N: usize>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
) -> Option<[i64; N]> {
    linear.into_iter().find_map(|w| {
        classify(&w)
            .expect("an operation of a point group is crystallographic")
            .axis
    })
}

/// The axes of the operations whose rotation has the order `n`, as [`classify`] gives them.
///
/// # Panics
///
/// Where a matrix is no crystallographic point operation, a fault of the crate's data.
pub(crate) fn axes_of_order<const N: usize>(
    linear: impl IntoIterator<Item = Matrix<i64, N>>,
    n: u8,
) -> Vec<Option<[i64; N]>> {
    linear
        .into_iter()
        .map(|w| classify(&w).expect("an operation of a point group is crystallographic"))
        .filter(|c| c.n == n)
        .map(|c| c.axis)
        .collect()
}

/// The index of the basis vector `v` is, where it is one.
pub(crate) fn basis_vector<const N: usize>(v: &[i64; N]) -> Option<usize> {
    let i = v.iter().position(|&x| x != 0)?;
    (v[i] == 1 && v.iter().filter(|&&x| x != 0).count() == 1).then_some(i)
}

#[cfg(test)]
mod tests;

/// The kinds of the operations of a point group, (det W, tr W, time reversal), sorted: how often
/// each combination occurs, which differs for every group of a family (`docs/conventions.md`,
/// "Groups of a list of operations").
pub(crate) fn signature<const N: usize, T: TimeReversal>(
    operations: impl IntoIterator<Item = PointOp<N, T>>,
) -> Vec<(i64, i64, bool)> {
    signature_of_kinds(operations.into_iter().map(|op| {
        let w = op.linear_part();
        (
            w.det().expect("a point operation has determinant ±1"),
            w.trace().expect("a point operation has a small trace"),
            op.has_time_reversal(),
        )
    }))
}

/// The [`signature`] of a group given by the kinds (det W, tr W, time reversal) of its
/// operations, in any basis: the kinds sorted.
pub(crate) fn signature_of_kinds(
    kinds: impl IntoIterator<Item = (i64, i64, bool)>,
) -> Vec<(i64, i64, bool)> {
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_unstable();
    kinds
}

/// The group of a family whose standard setting has the [`signature`], none where no group has
/// it.
pub(crate) fn with_signature<K, const N: usize, T>(kinds: &[(i64, i64, bool)]) -> Option<K>
where
    K: PointGroupKey<Operation = PointOp<N, T>>,
    T: TimeReversal,
{
    K::ALL.iter().copied().find(|&k| {
        let operations = K::operations_of(K::settings_of(k)[0]);
        operations.len() == kinds.len() && signature(operations.iter().copied()) == kinds
    })
}

pub(crate) mod family {
    use super::PointGroupKey;
    use crate::op::{PointOp, TimeReversal};

    /// The family of point groups of the catalogue in N dimensions whose operations carry the
    /// time reversal `Self`: the crystal classes and the magnetic point groups in three
    /// dimensions, the plane point groups in two and the point groups of one dimension in one.
    pub trait PointGroups<const N: usize>: TimeReversal {
        /// The key of the family.
        type Key: PointGroupKey<Operation = PointOp<N, Self>>;

        /// The largest order of a group of the family, a bound of `tolerances`.
        const ORDER: usize;
    }
}

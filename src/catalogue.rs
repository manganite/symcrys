//! The groups ITC tabulates, held as their generators per setting and computed from them on first
//! use: point groups, magnetic point groups, plane groups, plane point groups, frieze groups and
//! the point groups and line groups of one dimension;
//! besides, as convention data, what symmetry does not decide, such as the asymmetric units of the
//! plane groups.
//!
//! Each family has a key type ([`CatalogueKey`]) whose values are its groups. What the catalogue
//! derives from the data of a key (operations, properties) is computed once, on the first question
//! about that key, and handed out by reference from then on.

pub(crate) mod affine_group;
mod directions;
pub(crate) mod forms;
pub(crate) mod frieze;
pub(crate) mod line;
pub(crate) mod magnetic;
pub(crate) mod magnetic_point;
pub(crate) mod plane;
pub(crate) mod point;
pub(crate) mod point_group;

pub use affine_group::AffineGroupKey;
pub(crate) use directions::SymmetryDirections;
pub use forms::{
    CrystalFormType, CrystalFormTypes, Eigensymmetry, FormTypes, HhlCondition, LineCrystalFormType,
    PlaneCrystalFormType,
};
pub use frieze::FriezeGroup;
pub use line::{LineGroup, LinePointGroup};
pub use magnetic::{FamilyGroupMap, MagneticGroupKey};
pub use magnetic_point::{BlackWhitePointGroup, MagneticPointGroup};
pub use plane::{
    PlaneCrystalFamily, PlaneCrystalSystem, PlaneGroup, PlaneLatticeSystem, PlanePointGroup,
};
pub use point::{
    AxesChoice, AxialSystem, CrystalClass, CrystalFamily, CrystalSystem, LatticeSystem,
};
pub use point_group::PointGroupKey;

use crate::basis::{CoordinateChange, Uvw};
use crate::error::{Error, Result};
use crate::notation::reading::ReadingFamily;
use sealed::Choice as _;
use std::fmt::Debug;
use std::hash::Hash;
use std::marker::PhantomData;
use std::sync::OnceLock;

/// The operation of an error of the selection of a setting, which the public method that selects
/// it names after itself.
const OPERATION: &str = "selection of a setting";

pub(crate) mod sealed {
    use super::Setting;
    use crate::notation::names::{normal, writes};

    pub trait Key {}

    /// The operations of the settings of a family, held by the family.
    pub trait Operations: Sized {
        /// The operations of the family: point operations of its dimension, with time reversal
        /// where the family is magnetic, or affine operations of its dimension.
        type Operation: Copy + PartialEq + std::fmt::Debug + Changes + 'static;

        /// The operations of a setting.
        fn operations_of(setting: Setting<Self>) -> &'static [Self::Operation];

        /// The selected generators of a setting.
        fn generators_of(setting: Setting<Self>) -> &'static [Self::Operation];

        /// The settings of a group.
        fn settings_of(key: Self) -> &'static [Setting<Self>];

        /// The change of coordinates from the standard setting of the group to a setting
        /// ([`Setting::change_from_standard`]).
        fn change_from_standard_of(
            setting: Setting<Self>,
        ) -> &'static <Self::Operation as Changes>::Change;
    }

    /// What an operation brings along for the settings of its family: the change of coordinates of
    /// its dimension.
    pub trait Changes {
        /// The change of coordinates of the dimension of the operation.
        type Change: 'static;
    }

    impl<const N: usize, T: crate::op::TimeReversal> Changes for crate::op::PointOp<N, T> {
        type Change = crate::basis::CoordinateChange<N>;
    }

    impl<const N: usize> Changes for crate::op::AffineOp<N> {
        type Change = crate::basis::CoordinateChange<N>;
    }

    /// The choices of a setting of the family `K` beyond its symbol, the criteria of a
    /// [`SettingQuery`](super::SettingQuery): `()` for a family whose settings their symbols tell
    /// apart.
    pub trait Choice<K>: Copy + Default + std::fmt::Debug + Eq + std::hash::Hash + 'static {
        /// Why no setting of `key` meets the choice, where one of its criteria does not apply to
        /// the group.
        fn refusal(self, key: K) -> Option<&'static str>;

        /// Whether `setting` meets every criterion of the choice.
        fn meets(self, setting: Setting<K>) -> bool;

        /// The choice that `setting` meets with every criterion the family has and the setting
        /// answers.
        fn of(setting: Setting<K>) -> Self;

        /// The qualifier of a choice with one criterion, written by its `Display`.
        type Qualifier: std::fmt::Display;

        /// The choices that a qualifier names, those with one criterion, in the order in which
        /// the message of an error lists their qualifiers; none for a family whose settings their
        /// symbols tell apart.
        fn qualified() -> impl Iterator<Item = Self>;

        /// The qualifier that names the choice, where it has one criterion: the axes by the text
        /// of their [`AxialSystem`](super::AxialSystem) (`rhombohedral axes`), the unique axis by
        /// `unique axis` and the text of its [`UniqueAxis`](crate::lattices::UniqueAxis)
        /// (`unique axis c`).
        fn qualifier(self) -> Option<Self::Qualifier>;

        /// The choice a qualifier names, read as every name of the vocabulary is
        /// ([`names`](crate::notation::names)): the one of [`qualified`](Self::qualified) whose
        /// [`qualifier`](Self::qualifier) it is.
        fn read(qualifier: &str) -> Option<Self> {
            let normal = normal(qualifier);
            Self::qualified().find(|c| c.qualifier().is_some_and(|q| writes(q, &normal)))
        }
    }

    /// The maps of the settings of a magnetic family onto their family groups and their unitary
    /// subgroups, held by the family.
    pub trait MagneticMaps: Sized {
        /// The family of the groups F whose magnetic superfamilies the family holds: the crystal
        /// classes for the magnetic point groups.
        type FamilyGroup: super::CatalogueKey;

        /// The identification of a unitary subgroup in the family of F:
        /// [`Identified`](crate::Identified) for the magnetic point groups.
        type Identified: 'static;

        /// The family group of a setting and the map onto it.
        fn family_group_map_of(
            setting: Setting<Self>,
        ) -> &'static super::FamilyGroupMap<Self::FamilyGroup>;

        /// The unitary subgroup of a setting.
        fn unitary_subgroup_of(setting: Setting<Self>) -> &'static Self::Identified;
    }

    /// The families whose settings a [`SettingQuery`](super::SettingQuery) selects.
    pub trait Choices: Sized {
        /// The choices of a setting of the family beyond its symbol.
        type Choice: Choice<Self>;
    }

    impl<K> Choice<K> for () {
        type Qualifier = std::convert::Infallible;

        fn qualified() -> impl Iterator<Item = Self> {
            std::iter::empty()
        }

        fn refusal(self, _: K) -> Option<&'static str> {
            None
        }

        fn meets(self, _: Setting<K>) -> bool {
            true
        }

        fn of(_: Setting<K>) -> Self {}

        fn qualifier(self) -> Option<Self::Qualifier> {
            None
        }
    }
}

/// The key of a group: one value for each group of a family, such as the 32 crystal classes or the
/// 17 plane groups.
///
/// Implemented by the key types [`CrystalClass`], [`MagneticPointGroup`], [`PlanePointGroup`],
/// [`PlaneGroup`], [`FriezeGroup`], [`LinePointGroup`], [`LineGroup`] and [`BlackWhitePointGroup`].
/// The trait is sealed: these types alone have it.
pub trait CatalogueKey: sealed::Key + Copy + Eq + Hash + Debug + 'static {
    /// Every key of the family, in the order in which `Ord` compares them: the point groups from
    /// triclinic to cubic, in the plane from oblique to hexagonal, on the line `1` before `m`; the
    /// magnetic ones white, grey, black-and-white; the groups with translations by their number.
    // A slice, where the `ALL` of an enumeration of its own is an array `[Self; N]`: a constant of
    // a trait has one type for every implementor, and the number of keys differs by family.
    const ALL: &'static [Self];

    /// The position of the group in [`ALL`](Self::ALL), counted from 0.
    fn ordinal(self) -> usize;
}

/// A setting of a group: the group described on one choice of axes and, where it has translations,
/// of the origin.
///
/// All that depends on the axes is asked of a setting: the operations, the symbols, site symmetry
/// and orbits, Wyckoff positions, symmetry elements, crystal forms and the forms of tensors. Most
/// groups have one setting. The monoclinic groups have three, with unique axis b, c or a; groups
/// whose symbol tells their orientation have one for each, such as `321` and `312` or `mm2`, `2mm`
/// and `m2m`; and the trigonal groups have settings on hexagonal and on rhombohedral axes. The
/// settings of a group are numbered from 1, and setting 1 is the standard one. Another cell of the
/// same lattice is no setting, but a change of coordinates
/// ([`LatticeCell::change_to`](crate::lattices::LatticeCell::change_to)).
///
/// Given by the key of the group (`standard_setting`, `setting`, `setting_with`, `settings`), or
/// read from its text, `"3 2, rhombohedral axes".parse()`.
///
/// # Printed source
///
/// ITA 2016 Tables 3.2.3.1 and 3.2.3.2 (pp. 742–769) for the point groups and
/// Chapter 2.2 (pp. 176–192) for the plane groups, ITC Vol. E (2010) Part 2 (pp. 32–38) for the
/// frieze groups. They give the operations in the order used here, the tables of the plane and
/// frieze groups with numbers from 1. The settings with unique axis a, `2mm` and `m2m` of `mm2` and
/// `11m` of the plane point group `m` stand in no table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Setting<K> {
    key: K,
    number: u8,
}

impl<K: CatalogueKey> Setting<K> {
    /// The group that the setting describes.
    pub fn key(self) -> K {
        self.key
    }

    /// The number of the setting among those of its group, counted from 1.
    #[must_use]
    pub fn number(self) -> usize {
        usize::from(self.number)
    }

    /// Whether this is the standard setting of the group, setting 1.
    #[must_use]
    pub fn is_standard(self) -> bool {
        self.number == 1
    }
}

impl<K: CatalogueKey + sealed::Operations> Setting<K> {
    /// The operations of the group, in the basis of the setting, the identity first.
    ///
    /// - **A point group:** its matrices W. A white or black-and-white magnetic point group has
    ///   them in the order of its family group, each with or without time reversal; a grey one
    ///   lists the operations of its family group, then the same ones combined with time reversal.
    /// - **A group with translations:** its operations (W, w), one for each coset of the lattice
    ///   translations, with the components of w along the lattice in [0, 1). A centred group lists
    ///   them once without and then once with the centring translation.
    ///
    /// The indices of operations in other results, such as
    /// [`SiteSymmetry::operations`](crate::SiteSymmetry::operations), count in this order, from 0.
    ///
    /// ```
    /// use symcrys::frieze_groups::FriezeGroup;
    ///
    /// let p2mg = FriezeGroup::P2mg.standard_setting();
    /// let ops = p2mg.operations();
    /// // −x+1/2, y and x+1/2, −y: the reflection in x = 1/4 and the glide reflection in y = 0.
    /// assert_eq!(ops[3].translation_part().components()[0].to_string(), "1/2");
    /// assert_eq!(ops.len(), 4);
    /// ```
    #[must_use]
    pub fn operations(self) -> &'static [K::Operation] {
        K::operations_of(self)
    }

    /// Operations that generate the group: the others are products of them.
    ///
    /// Each enlarges the group of those before it, and [`operations`](Self::operations) lists the
    /// elements as they arise. A centring translation stands first here but is applied last: the
    /// operations with it are the second half of the list. The identity and the lattice
    /// translations are left out. A magnetic point group has the generators of its family group,
    /// each with or without time reversal, and a grey one time reversal itself, 1′, as the last.
    #[must_use]
    pub fn generators(self) -> &'static [K::Operation] {
        K::generators_of(self)
    }

    /// The change of coordinates from the standard setting of the group to this one, exact.
    ///
    /// The columns of its matrix P are the basis vectors of this setting in the basis of the
    /// standard one, (a′, b′, c′) = (a, b, c)·P; the origin stays where it is. For the standard
    /// setting it is the identity. The operations of the standard setting changed by it
    /// ([`PointOp::transformed`](crate::PointOp::transformed)) are those of this setting, for some
    /// settings in another order.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::{CoordinateChange, Matrix, Rational};
    ///
    /// // 312, setting 2 of 32: a′ = a − b, b′ = a + 2b, c′ = c, the triple hexagonal cell H₁.
    /// let p312 = CrystalClass::_32.setting(2)?;
    /// let change = p312.change_from_standard();
    /// let h1 = Matrix::new([[1, 1, 0], [-1, 2, 0], [0, 0, 1]]).to_rational()?;
    /// assert_eq!(change.linear_part(), &h1);
    /// for op in CrystalClass::_32.standard_setting().operations() {
    ///     assert!(p312.operations().contains(&op.transformed(change)?));
    /// }
    ///
    /// let standard = CrystalClass::_32.standard_setting();
    /// assert_eq!(standard.change_from_standard(), &CoordinateChange::identity());
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    pub fn change_from_standard<const N: usize>(self) -> &'static CoordinateChange<N>
    where
        K::Operation: sealed::Changes<Change = CoordinateChange<N>>,
    {
        K::change_from_standard_of(self)
    }
}

/// A family whose settings each describe a group in a conventional coordinate system: a family of
/// point groups, and a family with translations through its point group (in `affine_group`). A
/// conventional coordinate system is of one kind for each crystal family, but for two kinds,
/// hexagonal and rhombohedral axes, in the hexagonal crystal family of space (ITA 2016 § 2.1.1.2
/// and Table 2.1.1.1, pp. 143–144; `docs/process/conventions.md`, "Classifications"). Its kind
/// fixes the symmetry directions of the symbols, the Cartesian basis of the setting and its indices
/// of faces, and, with the unique axis of a monoclinic setting, the restrictions on its cell.
pub(crate) trait CoordinateSystems: CatalogueKey {
    /// The kinds of conventional coordinate system of the family:
    /// [`CoordinateSystem`](point::CoordinateSystem) in space,
    /// [`PlaneCoordinateSystem`](plane::PlaneCoordinateSystem) in the plane and
    /// [`LineCoordinateSystem`](line::LineCoordinateSystem) on the line, each with its
    /// [`SymmetryDirections`].
    type CoordinateSystem: Copy + PartialEq + Debug + 'static;

    /// The conventional coordinate system of a setting.
    fn coordinate_system_of(setting: Setting<Self>) -> Self::CoordinateSystem;
}

/// A family of N dimensions whose settings are oriented along the symmetry directions of their
/// conventional coordinate systems ([`SymmetryDirections`]): every family of the catalogue in its
/// dimension.
pub(crate) trait OrientedFamily<const N: usize>:
    CoordinateSystems<CoordinateSystem: SymmetryDirections<N>>
{
}

impl<K, const N: usize> OrientedFamily<N> for K where
    K: CoordinateSystems<CoordinateSystem: SymmetryDirections<N>>
{
}

impl<K: CatalogueKey> Setting<K> {
    /// The kind of conventional coordinate system of the setting
    /// ([`CoordinateSystems::coordinate_system_of`]).
    pub(crate) fn coordinate_system(self) -> K::CoordinateSystem
    where
        K: CoordinateSystems,
    {
        K::coordinate_system_of(self)
    }

    /// The symmetry directions of the conventional coordinate system of the setting, by position
    /// of its full symbol ([`SymmetryDirections::symmetry_directions`]).
    pub(crate) fn symmetry_directions<const N: usize>(self) -> &'static [&'static [Uvw<N>]]
    where
        K: OrientedFamily<N>,
    {
        self.coordinate_system().symmetry_directions()
    }
}

/// The setting numbered `number` among `settings`, those of one group in their order.
pub(crate) fn select<K: CatalogueKey>(
    settings: &[Setting<K>],
    number: usize,
) -> Result<Setting<K>> {
    number
        .checked_sub(1)
        .and_then(|i| settings.get(i))
        .copied()
        .ok_or(Error::UnknownSetting {
            operation: OPERATION,
            number,
            count: settings.len(),
        })
}

/// The criteria that select a setting of a group, each optional: a symbol, the axes of a trigonal
/// or hexagonal group, the unique axis of a monoclinic one.
///
/// Where several settings meet them, it is the standard setting, as it is without criteria. The
/// axes and the unique axis are criteria of the crystal classes and the magnetic point groups; the
/// other families have the symbol alone. Taken by `setting_with` of each key, such as
/// [`CrystalClass::setting_with`].
///
/// A criterion that the family does not have does not compile:
///
/// ```compile_fail
/// use symcrys::SettingQuery;
/// use symcrys::lattices::AxialSystem;
/// use symcrys::plane_point_groups::PlanePointGroup;
///
/// let query = SettingQuery::<PlanePointGroup>::new().axes(AxialSystem::Hexagonal);
/// ```
///
/// ```
/// use symcrys::SettingQuery;
/// use symcrys::crystal_classes::CrystalClass;
/// use symcrys::lattices::AxialSystem;
///
/// let m = CrystalClass::Bar3M;
/// assert!(m.setting_with(SettingQuery::new().symbol("-3m"))?.is_standard());
/// let query = SettingQuery::new().symbol("−3m").axes(AxialSystem::Rhombohedral);
/// let rhombohedral = m.setting_with(query)?;
/// assert_eq!(rhombohedral.axes(), Some(AxialSystem::Rhombohedral));
/// // Its full symbol names it alone, so that its text needs no qualifier.
/// assert_eq!(rhombohedral.to_string(), "-3 2/m");
/// # Ok::<(), symcrys::Error>(())
/// ```
// The criteria are those the headings of ITA 2016 Table 3.2.3.2 (pp. 745–769) name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SettingQuery<'a, K: sealed::Choices> {
    symbol: Option<&'a str>,
    choice: K::Choice,
}

impl<K: sealed::Choices> Default for SettingQuery<'_, K> {
    fn default() -> Self {
        Self {
            symbol: None,
            choice: K::Choice::default(),
        }
    }
}

impl<'a, K: sealed::Choices> SettingQuery<'a, K> {
    /// The query without criteria, which selects the standard setting.
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks for a setting with the symbol `symbol`, that of the group or of one of its settings,
    /// short or full.
    ///
    /// It is given without a qualifier such as `, rhombohedral axes`: the axes are a criterion of
    /// their own here, and the text of a setting with its qualifier is read by [`str::parse`].
    pub fn symbol(self, symbol: &'a str) -> Self {
        Self {
            symbol: Some(symbol),
            ..self
        }
    }
}

/// The setting of `key` that `query` selects.
///
/// # Errors
///
/// [`Error::InvalidInput`] for a choice that does not apply to the group or that no setting of it
/// meets; [`Error::Parse`] and [`Error::Ambiguous`] as [`chosen`] for the settings the symbol
/// names (all settings, as the key names them, without a symbol), and [`Error::Parse`] for a
/// symbol of no setting of the group.
pub(crate) fn setting_with<K: ReadingFamily>(
    key: K,
    query: SettingQuery<'_, K>,
) -> Result<Setting<K>> {
    let choice = query.choice;
    if let Some(reason) = choice.refusal(key) {
        return Err(Error::InvalidInput {
            operation: OPERATION,
            reason,
        });
    }
    let settings = K::settings_of(key);
    // A choice no setting of the group meets is refused as such, not as the symbol.
    if !settings.iter().any(|&s| choice.meets(s)) {
        return Err(Error::InvalidInput {
            operation: OPERATION,
            reason: "no setting of the group meets the choice: pass the axes or the unique \
                     axis of one of its settings, which the list of its settings gives",
        });
    }
    if let Some(symbol) = query.symbol {
        chosen(
            key,
            symbol,
            &crate::notation::settings_named(symbol, key)?,
            choice,
        )
    } else {
        // Without a symbol, the query chooses among all settings, as the key names them.
        let all: Vec<usize> = settings.iter().map(|s| s.number()).collect();
        chosen(key, &key.to_string(), &all, choice)
    }
}

/// The setting of `group` among `named` (the indices of the settings that `text` names) that meets
/// `choice`: the only one, or the standard setting where several meet it.
///
/// # Errors
///
/// [`Error::Parse`] where none meets it; [`Error::Ambiguous`] where several meet it without the
/// standard setting, each listed with its number and full symbol (no symbol of the catalogue names
/// such settings).
pub(crate) fn chosen<K: ReadingFamily>(
    group: K,
    text: &str,
    named: &[usize],
    choice: K::Choice,
) -> Result<Setting<K>> {
    let met: Vec<Setting<K>> = K::settings_of(group)
        .iter()
        .copied()
        .filter(|s| named.contains(&s.number()) && choice.meets(*s))
        .collect();
    match met[..] {
        [s] => Ok(s),
        [] => Err(Error::Parse {
            operation: OPERATION,
            input: text.to_string(),
            expected: match choice.qualifier() {
                Some(criterion) => format!("the symbol of a setting of {group} with {criterion}"),
                None => format!("the symbol of a setting of {group}"),
            }
            .into(),
        }),
        _ => met
            .iter()
            .copied()
            .find(|s| s.is_standard())
            .ok_or_else(|| Error::Ambiguous {
                operation: OPERATION,
                input: text.to_string(),
                candidates: met
                    .iter()
                    .map(|s| format!("{group} setting {} ({})", s.number(), s.full_symbol()))
                    .collect(),
            }),
    }
}

/// The cache of one derived quantity of a family: one slot per key, filled on the first question
/// about that key.
pub(crate) struct Cache<K, V> {
    slots: OnceLock<Box<[OnceLock<V>]>>,
    key: PhantomData<fn() -> K>,
}

impl<K: CatalogueKey, V> Cache<K, V> {
    /// An empty cache, for a `static`.
    pub(crate) const fn new() -> Self {
        Self {
            slots: OnceLock::new(),
            key: PhantomData,
        }
    }

    /// The value of `key`, computed by `init` on first use.
    pub(crate) fn get(&self, key: K, init: impl FnOnce(K) -> V) -> &V {
        let slots = self
            .slots
            .get_or_init(|| K::ALL.iter().map(|_| OnceLock::new()).collect());
        slots[key.ordinal()].get_or_init(|| init(key))
    }
}

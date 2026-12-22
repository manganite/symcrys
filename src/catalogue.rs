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

        /// The choice a qualifier names, its words separated by any white space, in any case: the
        /// one of [`qualified`](Self::qualified) whose [`qualifier`](Self::qualifier) it is.
        fn read(qualifier: &str) -> Option<Self> {
            let normal = super::normal(qualifier);
            Self::qualified().find(|c| c.qualifier().is_some_and(|q| super::writes(q, &normal)))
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

/// The key of a group of a catalogue family: one value per group, in the order of the family.
///
/// The trait is sealed: the families are those of the crate.
pub trait CatalogueKey: sealed::Key + Copy + Eq + Hash + Debug + 'static {
    /// Every key of the family, in its order.
    ///
    /// A slice, where the `ALL` of an enumeration of its own is an array `[Self; N]`: a constant
    /// of a trait has one type for every implementor, and the number of keys differs by family.
    const ALL: &'static [Self];

    /// The 0-based position of the key in [`ALL`](Self::ALL).
    fn ordinal(self) -> usize;
}

/// A setting of a group of a catalogue: the group placed in a coordinate system, one of those ITC
/// prints, or for a grey group one of its class (ITC Vol. D eq. (1.5.2.1), p. 110). Settings are
/// numbered from 1; setting 1 is the ITC standard setting.
///
/// A setting is a handle: what it gives is computed once per group and handed out by reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Setting<K> {
    key: K,
    number: u8,
}

impl<K: CatalogueKey> Setting<K> {
    /// The group.
    pub fn key(self) -> K {
        self.key
    }

    /// The number of the setting, counted from 1.
    #[must_use]
    pub fn number(self) -> usize {
        usize::from(self.number)
    }

    /// Whether this is the ITC standard setting, setting 1.
    #[must_use]
    pub fn is_standard(self) -> bool {
        self.number == 1
    }
}

impl<K: CatalogueKey + sealed::Operations> Setting<K> {
    /// The operations, in the basis of the conventional coordinate system of the setting. Asked of
    /// the settings of a point group ([`PointGroupKey`]) and of a group with translations
    /// ([`AffineGroupKey`]).
    ///
    /// - **A point group** ([`PointGroupKey`]): matrices W, magnetic ones with their time reversal.
    ///   A crystal class or a plane point group generates them from its
    ///   [`generators`](Self::generators) coset by coset (ITA 2016 § 1.4.3, p. 60): ITA's order of
    ///   the general position (ITA 2016 Tables 3.2.3.1 and 3.2.3.2) for a setting ITA prints, the
    ///   order of the setting it is derived from for the others. Operation k of a white or
    ///   black-and-white group is operation k of the setting of its class
    ///   ([`family_group_map`](Setting::family_group_map)) with its time reversal; a grey group
    ///   lists the operations of the class, then the same ones combined with time reversal.
    /// - **A group with translations** ([`AffineGroupKey`]): operations (W, w), one per coset of
    ///   the translations of the lattice, their translations reduced modulo the lattice into
    ///   [0, 1): the general position, then for a centred group the same sequence with each
    ///   centring translation added, as ITA prints the sets "t +" (for the plane groups ITA 2016
    ///   Chapter 2.2, pp. 176–192; for the frieze groups ITC Vol. E, 2nd ed., 2010, Part 2,
    ///   pp. 32–38). The order of the general position is that of ITA's rule (ITA 2016 § 1.4.3,
    ///   p. 60): from the identity, each selected generator g extends the group H built so far by
    ///   the cosets gH, g²H, … until a power of g lies in H.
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

    /// The generators, in their order. Asked of the settings of a point group
    /// ([`PointGroupKey`]) and of a group with translations ([`AffineGroupKey`]).
    ///
    /// - **A point group:** for a crystal class ITA's selected generators of the symmorphic space
    ///   group of the setting, as matrices W, or those of the setting it is derived from, in its
    ///   basis; for a plane point group those of the symmorphic plane group with a primitive
    ///   lattice of the setting (`p3m1` for `3m1`, `p31m` for `31m`), for `11m` that of the
    ///   frieze group `p11m`; for a magnetic point group those of the setting of its class, each
    ///   with the time reversal it has in the group, for a grey group followed by time reversal
    ///   `1'`.
    /// - **A group with translations:** ITA's selected generators (for the frieze groups those of
    ///   Vol. E), without the identity and the translations of the lattice; for a centred group
    ///   the centring translations first.
    #[must_use]
    pub fn generators(self) -> &'static [K::Operation] {
        K::generators_of(self)
    }

    /// The change of coordinates (P, p) from the standard setting of the group to this setting,
    /// exact: the basis from which the crate builds the setting, the change ITA prints (ITA 2016
    /// Table 1.5.1.1, pp. 77–80; `docs/conventions.md`, "Settings"). The columns of P are the basis
    /// vectors of this setting in the basis of the standard one, (a′, b′, c′) = (a, b, c)·P, and p
    /// is its origin in the coordinates of the standard one (ITA 2016 § 1.5.1.3, p. 83;
    /// [`CoordinateChange`]), so that the operations of the standard setting changed by it
    /// ([`PointOp::transformed`](crate::PointOp::transformed),
    /// [`AffineOp::transformed`](crate::AffineOp::transformed)) are the operations of this
    /// setting. The identity for the standard setting.
    ///
    /// - **A crystal class:** unique axis b → c and b → a (ITA 2016 Table 1.5.1.1, rows 4 and 5),
    ///   the orientations `cab` and `bca` of `mm2` (rows 10 and 12, against the arrow), the
    ///   tetragonal setting turned by 45° in the cell C₁ (a′ = a − b, b′ = a + b; row 14), a
    ///   trigonal or hexagonal setting turned by 30° in the triple hexagonal cell H₁ (a′ = a − b,
    ///   b′ = a + 2b; row 25), and rhombohedral axes, the obverse cell (row 16, against the
    ///   arrow).
    /// - **A plane point group:** `31m` in the cell H₁ of the plane, a′ = a − b, b′ = a + 2b; `11m`
    ///   in the basis turned by a quarter turn, a′ = b, b′ = −a.
    /// - **A magnetic point group:** a white or grey group the change of the setting of its class;
    ///   a black-and-white group the basis that turns its standard setting into the setting
    ///   (`docs/conventions.md`, "Settings").
    /// - **A point group of one dimension and a group with translations:** one setting, the
    ///   standard, whose change is the identity.
    ///
    /// The identification of the operations of a point-group setting gives this change
    /// ([`Identified::change_from_standard`](crate::Identified::change_from_standard)), and so
    /// does that of a group with translations, whose one setting has the identity
    /// ([`AffineIdentified::change_from_standard`](crate::AffineIdentified::change_from_standard)).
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
/// and Table 2.1.1.1, pp. 143–144; `docs/conventions.md`, "Classifications"). Its kind fixes the
/// symmetry directions of the symbols, the Cartesian basis of the setting and its indices of
/// faces, and, with the unique axis of a monoclinic setting, the restrictions on its cell.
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

/// What selects a setting of a group (`setting_with` of each family): a symbol of the setting and
/// the choices of the family beyond it, each optional. Of the settings the symbol names (every
/// setting of the group where there is none), the query selects the only one that meets the
/// choices, or the standard setting where several do; without a symbol and choices, the standard
/// setting.
///
/// The choices are those of the family: the crystal classes and the magnetic point groups choose
/// the axes and the unique axis, as the headings of ITA 2016 Table 3.2.3.2 (pp. 745–769) name them
/// (`axes`, `unique_axis`); the other families have none. A criterion the family does not know
/// cannot be written:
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

/// `text` as a qualifier is compared: its words separated by one space, in lower case. Where it is
/// so already, as every qualifier the crate writes is, it is `text` without the white space around
/// it, and no string is made.
fn normal(text: &str) -> std::borrow::Cow<'_, str> {
    let trimmed = text.trim();
    // ASCII without upper case, a space the only white space and never two in a row.
    let mut after_space = false;
    let is_normal = trimmed.bytes().all(|b| {
        let space = b == b' ';
        let kept = b.is_ascii()
            && !b.is_ascii_uppercase()
            && (space || !char::from(b).is_whitespace())
            && !(space && after_space);
        after_space = space;
        kept
    });
    if is_normal {
        std::borrow::Cow::Borrowed(trimmed)
    } else {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        std::borrow::Cow::Owned(words.join(" "))
    }
}

/// Whether `written` writes `text`, its ASCII letters in any case: compared piece by piece as it is
/// written, without making a string. A text in its normal form, which is in lower case, is so
/// compared with a text written in upper case (`C1`).
fn writes(written: impl std::fmt::Display, text: &str) -> bool {
    /// The text that remains to be written.
    struct Rest<'a>(&'a str);

    impl std::fmt::Write for Rest<'_> {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            let (head, rest) = self.0.split_at_checked(s.len()).ok_or(std::fmt::Error)?;
            if !head.eq_ignore_ascii_case(s) {
                return Err(std::fmt::Error);
            }
            self.0 = rest;
            Ok(())
        }
    }

    let mut rest = Rest(text);
    std::fmt::write(&mut rest, format_args!("{written}")).is_ok() && rest.0.is_empty()
}

/// `text` with each subscript digit (`₁`) as its digit (`1`), as print writes the indices of the
/// cells of ITA 2016 Table 1.5.1.1 (C₁, F₂, R₃); no string is made where it has none.
fn without_subscripts(text: &str) -> std::borrow::Cow<'_, str> {
    let digit = |c: char| match c {
        '₀'..='₉' => char::from_u32(u32::from(c) - u32::from('₀') + u32::from('0')),
        _ => None,
    };
    if text.chars().any(|c| digit(c).is_some()) {
        std::borrow::Cow::Owned(text.chars().map(|c| digit(c).unwrap_or(c)).collect())
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

/// The member of `all` that `text` names, read as a qualifier of a setting is read (its words
/// separated by any white space, in any case) and with the subscript digits of print as digits
/// (`C₁`): the one whose `Display` writes the name, or the one of a name of `others`, another name
/// that print gives the member (`anorthic` beside `triclinic`, `mirror plane` beside `mirror`),
/// written in lower case. No string is made where the text is in its normal form.
///
/// # Errors
///
/// [`Error::Parse`] for any other text, which expects `what` and the names that `Display` writes.
pub(crate) fn read_name<T: Copy + std::fmt::Display>(
    text: &str,
    all: &[T],
    others: &[(&str, T)],
    what: &str,
) -> Result<T> {
    /// The operation of the error, which the public method that reads the name names after
    /// itself.
    const OPERATION: &str = "reading of a name";
    let ascii = without_subscripts(text);
    let normal = normal(&ascii);
    all.iter()
        .copied()
        .find(|&member| writes(member, &normal))
        .or_else(|| {
            others
                .iter()
                .find(|&&(name, _)| name == normal)
                .map(|&(_, member)| member)
        })
        .ok_or_else(|| Error::Parse {
            operation: OPERATION,
            input: text.to_string(),
            expected: crate::error::one_of(what, all).into(),
        })
}

impl<'a, K: sealed::Choices> SettingQuery<'a, K> {
    /// The query without a symbol and choices, which selects the standard setting.
    pub fn new() -> Self {
        Self::default()
    }

    /// The query for the settings `symbol` names: the key, the short or the full symbol of a
    /// setting, without a qualifier, as [`Setting`] reads it; the qualifier of the text of a
    /// setting (`rhombohedral axes`) is a choice of the query, and the whole text is read by
    /// [`str::parse`].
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

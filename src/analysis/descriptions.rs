//! The descriptions of the operations of a group, as ITA names them (ITA 2016 Table 2.1.2.1,
//! p. 145, and § 1.4.2, pp. 50–53), and the symmetry elements along the symmetry directions of a
//! point group; exact, in the basis of a setting. A point operation is described by the data of
//! its Seitz symbol; an operation with a translation besides by the location of its symmetry
//! element and its glide part, as ITA's block "Symmetry operations" gives them.

use std::sync::OnceLock;

use super::classification::classify;
use super::elements::{Element, direction, elements};
use super::symmetry_elements::SymmetryElement;
use crate::basis::Uvw;
use crate::catalogue::{Cache, CatalogueKey, OrientedFamily, PointGroupKey, Setting};
use crate::math::Matrix;
use crate::notation::names::read_name;
use crate::notation::symbols::SymbolFamily;
use crate::op::{PointOp, TimeReversal};

mod affine;

pub(crate) use affine::describe_parts;
pub use affine::{AffineOperationDescription, AffineOperationKind};

/// The kind of a point operation: the identity, the inversion, a rotation, a rotoinversion or a
/// reflection.
///
/// The inversion of the plane is a rotation, by 180°, that of the line a reflection. Given by
/// [`OperationDescription::kind`]; made from its name, `"reflection".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum OperationKind {
    /// The identity 1.
    Identity,
    /// The inversion 1̄, −x, −y, −z.
    Inversion,
    /// A rotation n, n = 2, 3, 4 or 6.
    Rotation,
    /// A rotoinversion n̄, the rotation n followed by the inversion, n = 3, 4 or 6.
    Rotoinversion,
    /// A reflection m, the rotoinversion 2̄: in a plane of space, a line of the plane or a point of
    /// the line.
    Reflection,
}

impl OperationKind {
    /// The five kinds: identity, inversion, rotation, rotoinversion, reflection.
    ///
    /// ```
    /// use symcrys::OperationKind;
    ///
    /// assert_eq!(OperationKind::ALL.len(), 5);
    /// assert_eq!(OperationKind::ALL[0], OperationKind::Identity);
    /// ```
    pub const ALL: [Self; 5] = [
        Self::Identity,
        Self::Inversion,
        Self::Rotation,
        Self::Rotoinversion,
        Self::Reflection,
    ];
}

impl std::fmt::Display for OperationKind {
    /// Writes the name in lower case: `identity`, `inversion`, `rotation`, `rotoinversion` or
    /// `reflection`.
    ///
    /// ```
    /// use symcrys::OperationKind;
    ///
    /// assert_eq!(OperationKind::Rotoinversion.to_string(), "rotoinversion");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Identity => "identity",
            Self::Inversion => "inversion",
            Self::Rotation => "rotation",
            Self::Rotoinversion => "rotoinversion",
            Self::Reflection => "reflection",
        })
    }
}

impl std::str::FromStr for OperationKind {
    type Err = crate::error::Error;

    /// Reads the name, such as `rotation`, and the longer names `identity operation` and
    /// `reflection through a plane`, in any case, with white space around it and with white space
    /// or `-` between its words.
    ///
    /// ```
    /// use symcrys::OperationKind;
    ///
    /// assert_eq!("Reflection".parse::<OperationKind>()?, OperationKind::Reflection);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for any other text.
    fn from_str(text: &str) -> crate::error::Result<Self> {
        crate::error::named("OperationKind::from_str", || {
            read_name(
                text,
                &Self::ALL,
                &[
                    ("identity operation", Self::Identity),
                    ("reflection through a plane", Self::Reflection),
                ],
                "a kind of point operation",
            )
        })
    }
}

/// The sense of a rotation n or a rotoinversion n̄ with n = 3, 4 or 6 about its axis: `+` or `-`.
///
/// `+` is counter-clockwise, seen from the tip of the axis towards the origin; for a rotoinversion
/// it is the sense of its rotation. In the plane `+` turns a towards b, in Cartesian coordinates x
/// towards y. Given by [`OperationDescription::sense`]; made from its name, `"positive".parse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum Sense {
    /// Positive, counter-clockwise, the `+` of `3+`.
    Plus,
    /// Negative, clockwise, the `-` of `3-`.
    Minus,
}

impl Sense {
    /// The two senses: positive, negative.
    ///
    /// ```
    /// use symcrys::Sense;
    ///
    /// assert_eq!(Sense::ALL.len(), 2);
    /// assert_eq!(Sense::ALL[0], Sense::Plus);
    /// ```
    pub const ALL: [Self; 2] = [Self::Plus, Self::Minus];
}

impl std::fmt::Display for Sense {
    /// Writes the name, `positive` or `negative`. In a Seitz symbol the sense is `+` or `-`, as in
    /// `3+_111`.
    ///
    /// ```
    /// use symcrys::Sense;
    ///
    /// assert_eq!(Sense::Plus.to_string(), "positive");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Plus => "positive",
            Self::Minus => "negative",
        })
    }
}

impl std::str::FromStr for Sense {
    type Err = crate::error::Error;

    /// Reads the name, `positive` or `negative`, in any case and with white space around it.
    ///
    /// ```
    /// use symcrys::Sense;
    ///
    /// assert_eq!("Negative".parse::<Sense>()?, Sense::Minus);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for any other text, `+` and `-` among them.
    fn from_str(text: &str) -> crate::error::Result<Self> {
        crate::error::named("Sense::from_str", || {
            read_name(text, &Self::ALL, &[], "a sense of rotation")
        })
    }
}

/// What a point operation is, by the data of its Seitz symbol: its kind, its number n, its axis and
/// its sense.
///
/// It is written and read as the Seitz symbol, `3+_111` or `m_1-10` in space, `4+` or `m_10` in the
/// plane, `m_1` on a line, with a prime for time reversal, `2'_001`. Given by
/// [`Setting::describe_operations`], or made from its symbol, `"3+_111".parse()`. `N` is the
/// dimension.
///
/// # Printed source
///
/// ITA 2016 Tables 1.4.2.1–1.4.2.5 (pp. 52–53), the Seitz symbols with the coordinates of their
/// operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct OperationDescription<const N: usize> {
    /// The kind of the operation.
    pub kind: OperationKind,
    /// The n of a rotation n or a rotoinversion n̄; 2 for a reflection, which is the rotoinversion
    /// 2̄, and 1 for the identity and the inversion.
    pub n: u8,
    /// The axis of a rotation or a rotoinversion, or the normal of a reflection, as a lattice
    /// direction; `None` for the identity and the inversion.
    ///
    /// For an operation of a setting it is the symmetry direction along it, with the sign it has in
    /// the printed Seitz symbol, so that at least one index is positive: `3+_-11-1` in the crystal
    /// class `m-3m`. An operation described by itself
    /// ([`AffineOp::describe`](crate::AffineOp::describe)) belongs to no setting; its axis is the
    /// shortest lattice vector along it whose first non-zero index is positive. In space this is at
    /// times the opposite axis, about which the sense is the opposite too: the same operation,
    /// `z,-x,-y`, is then `3-_1-11`.
    ///
    /// In the plane a rotation has a point and no axis. The normal of a reflection is a lattice
    /// vector perpendicular to its line, in hexagonal axes `[12]` for the line along `[10]`.
    pub axis: Option<Uvw<N>>,
    /// The sense of a rotation or a rotoinversion with n = 3, 4 or 6, which refers to the sign of
    /// [`axis`](Self::axis); `None` for the others.
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal; `false` for an operation of a group
    /// without time reversal.
    pub has_time_reversal: bool,
}

/// The description of an operation of a setting whose symmetry directions are `directions`: its
/// axis the printed direction along it, reversed where none of its components is positive, and
/// its sense about that axis.
fn describe<const N: usize>(
    element: &Element<N>,
    directions: &[&[Uvw<N>]],
) -> OperationDescription<N> {
    let class = &element.class;
    let axis = element.axis().map(|a| {
        let printed = directions
            .iter()
            .flat_map(|set| set.iter())
            .find(|d| direction(d.0) == a)
            .expect("every axis of a point group lies along one of its symmetry directions");
        if printed.0.iter().any(|&x| x > 0) {
            *printed
        } else {
            Uvw(printed.0.map(|x| -x))
        }
    });
    OperationDescription {
        kind: class.kind,
        n: class.n,
        axis,
        sense: class.sense(axis.as_ref().map(|a| &a.0)),
        has_time_reversal: element.reversed,
    }
}

/// The description of the point operation W without symmetry directions: kind, n, the axis or
/// normal of [`classify`], its first non-zero component positive, and the sense about it. In the
/// plane the normal is the subscript of the printed Seitz symbol (ITA 2016 Tables 1.4.2.4 and
/// 1.4.2.5, p. 53). In space the printed axis is the symmetry direction along it with a positive
/// component, which may be the opposite vector (z, −x, −y is 3⁺ about [-11-1] in ITA 2016 Table
/// 1.4.2.1, p. 52, and here 3⁻ about [1-11]): a setting describes its operations along its
/// symmetry directions (`describe`).
///
/// # Errors
///
/// [`Error::InvalidInput`](crate::Error::InvalidInput) where W is no operation of a
/// crystallographic point group; [`Error::Overflow`](crate::Error::Overflow) only where a
/// component of the normal does not fit.
pub(crate) fn describe_point<const N: usize>(
    w: &Matrix<i64, N>,
) -> crate::error::Result<OperationDescription<N>> {
    let class = classify(w)?;
    Ok(OperationDescription {
        kind: class.kind,
        n: class.n,
        axis: class.axis.map(Uvw),
        sense: class.sense(class.axis.as_ref()),
        has_time_reversal: false,
    })
}

/// The symmetry elements along one symmetry direction of a point group: whether a mirror is normal
/// to it and, in space, the highest rotation and the highest rotoinversion about it.
///
/// In the plane a rotation has a point and not an axis, so that only a mirror line is asked for; on
/// a line the mirror is the point of the reflection. Given by [`Setting::symbol_positions`]. With
/// the feature `serde`, serialized with the keys `direction`, `rotation` and `rotoinversion` (each
/// only where it has a value) and `has_mirror`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct DirectionElements<const N: usize> {
    direction: Uvw<N>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    rotation: Option<u8>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    rotoinversion: Option<u8>,
    has_mirror: bool,
}

impl<const N: usize> DirectionElements<N> {
    /// The symmetry direction, such as `[001]`. Its sign has no meaning: the elements along
    /// `[-1-10]` are those along `[110]`.
    pub fn direction(&self) -> Uvw<N> {
        self.direction
    }

    /// Whether a mirror is normal to the direction: a mirror plane, in the plane a mirror line, on
    /// a line the point of the reflection.
    #[must_use]
    pub fn has_mirror(&self) -> bool {
        self.has_mirror
    }
}

impl DirectionElements<3> {
    /// The highest n of a rotation about the direction, 2, 3, 4 or 6; `None` where there is none.
    #[must_use]
    pub fn rotation(&self) -> Option<u8> {
        self.rotation
    }

    /// The highest n of a rotoinversion n̄ about the direction, 3, 4 or 6; `None` where there is
    /// none. The rotoinversion 2̄ is the mirror normal to it ([`has_mirror`](Self::has_mirror)).
    #[must_use]
    pub fn rotoinversion(&self) -> Option<u8> {
        self.rotoinversion
    }
}

/// One position of the Hermann–Mauguin symbol of a point group: its entry, and the symmetry
/// directions to which it refers, each with the elements along it.
///
/// The full symbol `4/m 2/m 2/m` has the positions of `[001]`, of `[100]` and `[010]`, and of
/// `[1-10]` and `[110]`. Given by [`Setting::symbol_positions`].
///
/// # Printed source
///
/// ITA 2016 Table 2.1.3.1 (p. 151), the symmetry directions of every position.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct SymbolPosition<const N: usize> {
    /// The number of the position, from 1; in the plane it counts the positions after the rotation
    /// point.
    pub position: usize,
    /// The entry of the full symbol at the position, such as `4/m`, `-3` or `1`, with the primes of
    /// time reversal, `4'/m`; `None` where the symbol ends before it, as at the positions 2 and 3
    /// of the class `4`.
    ///
    /// An entry `1` says that the group has no symmetry along the directions, as the last one of
    /// `3 2 1`.
    pub symbol: Option<&'static str>,
    /// The symmetry directions of the position, each with the elements along it: `[100]`, `[010]`
    /// and `[001]` for the first position of a cubic class.
    pub directions: Vec<DirectionElements<N>>,
}

/// The elements along each direction of each set of symmetry directions of a setting.
fn direction_elements<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    directions: &[&[Uvw<N>]],
) -> Vec<Vec<DirectionElements<N>>> {
    let elements = elements(operations);
    directions
        .iter()
        .map(|set| {
            set.iter()
                .map(|&d| {
                    let a = direction(d.0);
                    let along = |proper: bool| {
                        elements
                            .iter()
                            .filter(move |e| e.proper() == proper && e.axis() == Some(a))
                            .map(Element::order)
                    };
                    DirectionElements {
                        direction: d,
                        rotation: along(true).max(),
                        rotoinversion: along(false).filter(|&n| n >= 3).max(),
                        has_mirror: along(false).any(|n| n == 2),
                    }
                })
                .collect()
        })
        .collect()
}

/// The descriptions of `operations`, in their order, along the symmetry directions of their
/// setting.
fn descriptions<const N: usize, T: TimeReversal>(
    operations: &[PointOp<N, T>],
    directions: &[&[Uvw<N>]],
) -> Box<[OperationDescription<N>]> {
    elements(operations)
        .iter()
        .map(|e| describe(e, directions))
        .collect()
}

/// What a family of point groups gives the descriptions of the operations of its settings:
/// implemented by the families of the catalogue (the module `descriptions` of each family in the
/// catalogue), whose settings are described along the symmetry directions of their conventional
/// coordinate systems.
pub(crate) trait DescriptionFamily<const N: usize>:
    PointGroupKey + OrientedFamily<N>
{
    /// The cache of the descriptions of the settings of the family.
    fn descriptions() -> &'static Cache<Self, Box<[SettingDescriptions<N>]>>;
}

/// What is described of a setting of a point group: its operations, its symmetry directions by
/// position with the elements along each, and, once asked, its symmetry elements, each through
/// the origin.
pub(crate) struct SettingDescriptions<const N: usize> {
    operations: Box<[OperationDescription<N>]>,
    positions: Box<[SymbolPosition<N>]>,
    elements: OnceLock<Box<[SymmetryElement<N>]>>,
}

/// The descriptions of the settings of a group, in their order.
fn setting_descriptions<K, const N: usize, T>(group: K) -> Box<[SettingDescriptions<N>]>
where
    K: DescriptionFamily<N> + SymbolFamily + PointGroupKey<Operation = PointOp<N, T>>,
    T: TimeReversal,
{
    let symbols = K::symbols(group);
    K::settings_of(group)
        .iter()
        .zip(symbols.settings.iter())
        .map(|(&s, symbols)| {
            let directions = s.symmetry_directions();
            let positions = direction_elements(s.operations(), directions)
                .into_iter()
                .zip(symbols.entries.iter())
                .enumerate()
                .map(|(i, (directions, entry))| SymbolPosition {
                    position: i + 1,
                    symbol: entry.as_deref(),
                    directions,
                })
                .collect();
            SettingDescriptions {
                operations: descriptions(s.operations(), directions),
                positions,
                elements: OnceLock::new(),
            }
        })
        .collect()
}

pub(crate) mod family {
    use std::sync::OnceLock;

    use super::SymmetryElement;
    use super::{DescriptionFamily, OperationDescription, SymbolPosition, setting_descriptions};
    use crate::catalogue::{PointGroupKey, Setting};
    use crate::notation::symbols::SymbolFamily;
    use crate::op::{PointOp, TimeReversal};

    /// The operations whose settings are described, and how: a point operation by the data of its
    /// Seitz symbol along the symmetry directions of its point group, an affine operation by the
    /// general procedure of ITA. The family `K` is that of the setting.
    pub trait Describe<K>: Sized {
        /// The description of one operation.
        type Description: 'static;

        /// The descriptions of the operations of a setting.
        fn descriptions(setting: Setting<K>) -> &'static [Self::Description];
    }

    impl<K, const N: usize, T> Describe<K> for PointOp<N, T>
    where
        K: Described<N> + PointGroupKey<Operation = Self>,
        T: TimeReversal,
    {
        type Description = OperationDescription<N>;

        fn descriptions(setting: Setting<K>) -> &'static [OperationDescription<N>] {
            K::descriptions_of(setting)
        }
    }

    /// The families of point groups whose operations are described along their symmetry
    /// directions in dimension N: the crystal classes, the magnetic point groups, the plane point
    /// groups and the point groups of the line. What is described of a setting is kept with it:
    /// the descriptions of its operations, its symmetry directions and its symmetry elements.
    pub trait Described<const N: usize>: PointGroupKey {
        /// The descriptions of the operations of a setting.
        fn descriptions_of(setting: Setting<Self>) -> &'static [OperationDescription<N>];

        /// The symmetry directions of a setting by position, with the elements along each.
        fn symbol_positions_of(setting: Setting<Self>) -> &'static [SymbolPosition<N>];

        /// The place of the symmetry elements of a setting, filled by
        /// [`Setting::symmetry_elements`] once they are asked for.
        fn symmetry_elements_cell_of(
            setting: Setting<Self>,
        ) -> &'static OnceLock<Box<[SymmetryElement<N>]>>;
    }

    impl<K, const N: usize, T> Described<N> for K
    where
        K: DescriptionFamily<N> + SymbolFamily + PointGroupKey<Operation = PointOp<N, T>>,
        T: TimeReversal,
    {
        fn descriptions_of(setting: Setting<Self>) -> &'static [OperationDescription<N>] {
            let all = K::descriptions().get(setting.key(), setting_descriptions);
            &all[setting.number() - 1].operations
        }

        fn symbol_positions_of(setting: Setting<Self>) -> &'static [SymbolPosition<N>] {
            let all = K::descriptions().get(setting.key(), setting_descriptions);
            &all[setting.number() - 1].positions
        }

        fn symmetry_elements_cell_of(
            setting: Setting<Self>,
        ) -> &'static OnceLock<Box<[SymmetryElement<N>]>> {
            let all = K::descriptions().get(setting.key(), setting_descriptions);
            &all[setting.number() - 1].elements
        }
    }
}

impl<K: CatalogueKey + crate::catalogue::sealed::Operations> Setting<K> {
    /// What each operation of the setting is, in the order of [`operations`](Self::operations).
    ///
    /// - An operation of a **point group** is described by the data of its Seitz symbol, an
    ///   [`OperationDescription`]: kind, n, axis and sense.
    /// - An operation of a **group with translations** is described by an
    ///   [`AffineOperationDescription`], which gives besides the location of its symmetry element
    ///   and its glide vector.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::frieze_groups::FriezeGroup;
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// let m3m = CrystalClass::MBar3M.standard_setting().describe_operations();
    /// assert_eq!(m3m[4].to_string(), "3+_111");
    /// let p4mm = PlanePointGroup::_4Mm.standard_setting().describe_operations();
    /// assert_eq!(p4mm[2].to_string(), "4+");
    /// let p2mg = FriezeGroup::P2mg.standard_setting().describe_operations();
    /// assert_eq!(p2mg[2].location.unwrap().to_string(), "1/4,y");
    /// assert_eq!(p2mg[3].location.unwrap().to_string(), "x,0");
    /// ```
    #[must_use]
    pub fn describe_operations(
        self,
    ) -> &'static [<K::Operation as family::Describe<K>>::Description]
    where
        K::Operation: family::Describe<K>,
    {
        <K::Operation as family::Describe<K>>::descriptions(self)
    }
}

impl<K: PointGroupKey> Setting<K> {
    /// The positions of the Hermann–Mauguin symbol of a point group in this setting, each with its
    /// symmetry directions and the elements along them.
    ///
    /// A triclinic class, and in the plane the groups `1` and `2`, have no positions. In the plane
    /// the positions are those after the rotation point; a point group of the line has one, the
    /// direction `[1]` of the line. In a magnetic point group the entries carry the primes of time
    /// reversal, `4'/m`, and a grey group has the entries of its class, without its `1'`; the
    /// elements are those of the operations with and without time reversal alike.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::plane_point_groups::PlanePointGroup;
    ///
    /// let positions = CrystalClass::_4OverMmm.standard_setting().symbol_positions();
    /// assert_eq!(positions[0].symbol, Some("4/m"));
    /// assert_eq!(positions[0].directions[0].rotation(), Some(4));
    /// let positions = PlanePointGroup::_3M.standard_setting().symbol_positions();
    /// assert_eq!(positions[0].symbol, Some("m"));
    /// assert!(positions[0].directions[0].has_mirror());
    /// ```
    ///
    /// The positions are those of the axes of the setting: the twofold axes of `321` lie along the
    /// second set of hexagonal axes, those of `312` along the third.
    ///
    /// ```
    /// use symcrys::crystal_classes::CrystalClass;
    /// use symcrys::Uvw;
    ///
    /// let entries = |number| -> Vec<_> {
    ///     let setting = CrystalClass::_32.setting(number).unwrap();
    ///     setting.symbol_positions().iter().map(|p| p.symbol).collect()
    /// };
    /// assert_eq!(entries(1), [Some("3"), Some("2"), Some("1")]); // 321
    /// assert_eq!(entries(2), [Some("3"), Some("1"), Some("2")]); // 312
    /// let positions = CrystalClass::_32.setting(2)?.symbol_positions();
    /// assert_eq!(positions[2].directions[0].direction(), Uvw([1, -1, 0]));
    /// assert_eq!(positions[2].directions[0].rotation(), Some(2));
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    #[must_use]
    pub fn symbol_positions<const N: usize>(self) -> &'static [SymbolPosition<N>]
    where
        K: family::Described<N>,
    {
        K::symbol_positions_of(self)
    }
}

#[cfg(test)]
mod tests;

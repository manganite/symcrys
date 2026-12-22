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

/// The kind of a point operation (ITA 2016 Table 2.1.2.1, p. 145). In the plane an operation is
/// the identity, a rotation or a reflection in a line: the inversion of the plane is the
/// rotation 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum OperationKind {
    /// The identity 1.
    Identity,
    /// The inversion 1̄.
    Inversion,
    /// A rotation n, n = 2, 3, 4, 6.
    Rotation,
    /// A rotoinversion n̄, the inversion after a rotation n, n = 3, 4, 6.
    Rotoinversion,
    /// A reflection m, the rotoinversion 2̄.
    Reflection,
}

impl OperationKind {
    /// The five kinds, in the order of the variants.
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
    /// Writes the name that ITA 2016 § 1.2.1 (pp. 12–13) gives the type of isometry, in lower
    /// case: `identity` (the "identity operation", printed `Identity` in Table 2.1.2.1, p. 145),
    /// `inversion`, `rotation`, `rotoinversion` or `reflection`.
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

    /// Reads the name as [`Display`](std::fmt::Display) writes it, and every other name that
    /// ITA 2016 § 1.2.1 (pp. 12–13) prints for the type: `identity operation` and `reflection
    /// through a plane`; its words separated by any white space or `-` and in any case.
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

/// The sense of a rotation or rotoinversion of order 3, 4 or 6 (ITA 2016 § 1.4.2.1, p. 50): `+`
/// for a rotation by +360°/n, counter-clockwise seen from the tip of the axis towards the origin;
/// for a rotoinversion that of its rotation. In the plane `+` is the sense that turns a towards b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub enum Sense {
    /// `+`, counter-clockwise.
    Plus,
    /// `-`, clockwise.
    Minus,
}

impl Sense {
    /// The two senses, `+` and `-`.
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
    /// Writes `positive` or `negative`, as ITA 2016 § 1.2.1 (p. 12) names the senses of rotation
    /// ("positive (negative) sense of rotation"); a symbol writes them as the superscripts `+`
    /// and `-` (`3+`).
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

    /// Reads the name as [`Display`](std::fmt::Display) writes it, in any case and with white
    /// space around it.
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
    /// [`Error::Parse`](crate::Error::Parse) for any other text.
    fn from_str(text: &str) -> crate::error::Result<Self> {
        crate::error::named("Sense::from_str", || {
            read_name(text, &Self::ALL, &[], "a sense of rotation")
        })
    }
}

/// A point operation described as ITA names it: kind, order, axis and sense, the data of its Seitz
/// symbol (ITA 2016 § 1.4.2.2, pp. 51–53), whose text form `Display` writes (`3+_111`, `m_1-10`,
/// `2'_001`; in the plane `4+`, `m_10`; on a line `m_1`). `N` is the dimension: 3 for the point
/// groups, 2 for the plane point groups and the linear parts of the plane and frieze groups, 1 on a
/// line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct OperationDescription<const N: usize> {
    /// The kind.
    pub kind: OperationKind,
    /// The n of n or n̄: 1 for the identity and the inversion, 2 for a reflection (m = 2̄).
    pub n: u8,
    /// The axis of a rotation or rotoinversion, the normal of a reflection: the symmetry direction
    /// along it (ITA 2016 Table 2.1.3.1, p. 151; for a monoclinic setting a, b or c, as
    /// [`Setting::symbol_positions`] gives them), reversed where none of its components is
    /// positive, which gives the subscript of every printed Seitz symbol (Tables
    /// 1.4.2.1–1.4.2.3, p. 52); none for the identity and the inversion. An operation described
    /// without a setting ([`AffineOp::describe`](crate::AffineOp::describe)) has no symmetry
    /// directions: its axis is the shortest integer vector along it with its first non-zero
    /// component positive, in space at times the opposite of the printed one (`z,-x,-y` is
    /// `3-_1-11`, printed `3+_-11-1`).
    ///
    /// In the plane only a reflection has one: the normal of its line, the symmetry direction
    /// along it as above, which is the shortest lattice vector along the image of W − I with its
    /// first non-zero component positive, the axis of an operation described without a setting
    /// ([`AffineOp::describe`](crate::AffineOp::describe)), and the subscript of every printed
    /// Seitz symbol of the plane (`m_10`, `m_12`, `m_1-1`; Tables 1.4.2.4 and 1.4.2.5, p. 53). Without a metric it is not the perpendicular of the line: in hexagonal axes
    /// the line along `[10]` has the normal `[12]`. The axis of a rotation of the plane is normal
    /// to the plane, so its Seitz symbol has no subscript.
    pub axis: Option<Uvw<N>>,
    /// The sense, for n = 3, 4, 6; it refers to the sign of [`axis`](Self::axis).
    pub sense: Option<Sense>,
    /// Whether the operation is combined with time reversal; `false` in a crystal class.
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

/// The elements along one symmetry direction. In every dimension: the direction and
/// whether a mirror is normal to it. In space besides the rotation and the rotoinversion about it
/// ([`rotation`](DirectionElements::rotation), [`rotoinversion`](DirectionElements::rotoinversion)),
/// as an axis of rotation is a direction only in space: in the plane a rotation has a point, and
/// the line has none. With the feature `serde`, serialized with the keys `direction`, `rotation`
/// and `rotoinversion` (each only where it has a value) and `has_mirror`.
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
    /// The direction, in printed order and with printed sign.
    pub fn direction(&self) -> Uvw<N> {
        self.direction
    }

    /// Whether a mirror (in the plane a mirror line, on the line the reflection) is normal to it.
    #[must_use]
    pub fn has_mirror(&self) -> bool {
        self.has_mirror
    }
}

impl DirectionElements<3> {
    /// The highest order n of a rotation about the direction (n = 2, 3, 4, 6); none where no
    /// rotation has it as its axis.
    #[must_use]
    pub fn rotation(&self) -> Option<u8> {
        self.rotation
    }

    /// The highest n of a rotoinversion n̄ about the direction (n = 3, 4, 6); none where there is
    /// none. The rotoinversion 2̄ is the mirror normal to it ([`has_mirror`](Self::has_mirror)).
    #[must_use]
    pub fn rotoinversion(&self) -> Option<u8> {
        self.rotoinversion
    }
}

/// One position of the full Hermann–Mauguin symbol of a setting along its symmetry directions,
/// with the elements along each.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct SymbolPosition<const N: usize> {
    /// The 1-based position among the sets of symmetry directions; in the plane the position after
    /// the rotation point.
    pub position: usize,
    /// The entry of the Hermann–Mauguin symbol at the position, with the primes of time reversal
    /// (`4'/m`), as the full symbol writes it in space and as the symbol along every set of
    /// directions writes it in the plane, the `1`s that fix the orientation included (`m`, `1` of
    /// the plane point group m, whose symbol is `1m1` along them); none where the symbol leaves the
    /// position out (positions 2 and 3 of the class 4, position 3 of 23, whose full symbol is
    /// `2 3`; both positions of the plane point group 4).
    pub symbol: Option<&'static str>,
    /// The directions of the position (ITA 2016 Table 2.1.3.1, p. 151; for rhombohedral axes
    /// `[111]` and `[1-10]`, `[01-1]`, `[-101]`), in printed order and with printed signs.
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
    /// The description of each operation, in the order of [`operations`](Self::operations).
    ///
    /// - **A point group** ([`PointGroupKey`]): an [`OperationDescription`], kind, n, axis and
    ///   sense, the data of its Seitz symbol, with its time reversal in a magnetic point group. The
    ///   axis is the symmetry direction of the setting along it (ITA 2016 Table 2.1.3.1, p. 151),
    ///   reversed where none of its components is positive; in the plane only a reflection has
    ///   one, the normal of its line (ITA 2016 Tables 1.4.2.4 and 1.4.2.5, p. 53).
    /// - **A group with translations** ([`AffineGroupKey`](crate::AffineGroupKey)): an
    ///   [`AffineOperationDescription`], what the operation is, the data of the Seitz symbol of its
    ///   linear part, its intrinsic translation and the location of its symmetry element, as ITA's
    ///   block "Symmetry operations" gives them (for the plane groups ITA 2016 Chapter 2.2,
    ///   pp. 176–192, for a centred group both sets; for the frieze groups ITC Vol. E, Part 2,
    ///   pp. 32–38: `2 0,0`, `m 1/4,y`, `g x,0`; for the line groups D. B. Litvin, _Magnetic
    ///   Space Groups_ (2007), Table 3-1D: `m 0`).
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
    /// Every position of the Hermann–Mauguin symbol of the setting along its symmetry directions
    /// (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the full symbol at it and the elements
    /// along each of its directions: whether a mirror is normal to it and, in space, the highest
    /// rotation n and the highest rotoinversion n̄ (n = 3, 4, 6) about it ([`DirectionElements`]).
    /// A triclinic class and an oblique plane point group have none. The entry of a magnetic point
    /// group carries the primes of time reversal (`4'/m`), and a grey group has the entries of its
    /// class, without its `1'`, which is no position; the elements count the operations with and
    /// without time reversal alike. In the plane the positions are those after the rotation point.
    /// On the line both groups have the one position, the direction `[1]` of the line (a rule of
    /// the crate, as print names none): `1` with no element, `m` with its reflection. Asked of the
    /// point groups of the catalogue: the crystal classes, the magnetic point groups, the plane
    /// point groups and the point groups of one dimension.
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
    /// The positions are those of the conventional coordinate system of the setting
    /// (`docs/conventions.md`, "Classifications"): the twofold axes of `321` lie along the second
    /// set of hexagonal axes, those of `312` along the third.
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

//! `Setting`, a setting of a group of the catalogue, as one class of the package generic over the
//! key of its family (`crates/MAPPING.md`, rule G and decision 3): it holds the crate's setting,
//! the key and the number, and asks the crate each question, of every family with settings; a
//! method that the crate gives some families only is refused for the others with a `TypeError`.
//! `FamilyGroupMap`, the map of a magnetic group onto its family group, is a result of a setting.

use std::any::Any;

use pyo3::basic::CompareOp;
use pyo3::prelude::{Bound, Py, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::{
    CatalogueKey, FamilyGroupMap as CrateFamilyGroupMap, Magnetic, NonMagnetic, Rational,
    Setting as CrateSetting, Tolerance, Vector, WyckoffDistanceOptions,
};

use crate::boundary::{
    Keyword, Kind, Of, Place, Refusal, Result, Takes, VectorInput, article, instance, is_number,
    is_sequence, list, object, quoted, reduced, remedy_of_argument, text, tolerance_of, type_name,
};
use crate::cartesian::{CartesianGroup, CartesianOp};
use crate::change::CoordinateChange;
use crate::descriptions::{Described, SymbolPosition};
use crate::elements::{AsymmetricUnit, SymmetryElement};
use crate::families::every_family;
use crate::forms::CrystalForm;
use crate::groups::PointGroupMap;
use crate::indices::{Hkl, Uvw};
use crate::keys::Key;
use crate::lattice::{CellRestrictions, LatticeBasis};
use crate::operations::SymOp;
use crate::positions::{PositionObject, WyckoffDistance};
use crate::sites::{Identified, OrbitEntry, SiteSymmetry, equal_or_not};
use crate::tensors::{TakesSpec, TensorForm};
use crate::vocabulary::Member;

/// The enum of the settings of the crate of every family with settings of the list
/// ([`every_family!`]), [`From`] of the settings of each family, and the name of the family of a
/// setting.
macro_rules! any_setting {
    ([$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        /// A setting of the crate of every family with settings.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum AnySetting {
            $($name(CrateSetting<symcrys::$module::$name>),)+
        }

        $(impl From<CrateSetting<symcrys::$module::$name>> for AnySetting {
            fn from(setting: CrateSetting<symcrys::$module::$name>) -> Self {
                Self::$name(setting)
            }
        })+

        impl AnySetting {
            /// The name of the class of the family of the setting.
            const fn family(&self) -> &'static str {
                match self {
                    $(Self::$name(_) => stringify!($name)),+
                }
            }
        }
    };
}
pub(crate) use any_setting;

every_family!(families::settled, settings::any_setting);

/// The setting of the family of the class `$family` that the crate reads in `$text`, for the
/// families of the list: of a family with settings the crate's reading, with the families in
/// which the crate reads the text where it reads it in others; of a subset, which has no
/// settings, a `TypeError` that names the family of which it is a subset, whose keys it names; of
/// any other value a `TypeError` that names the families with settings.
macro_rules! read_in {
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $family:expr, $text:expr, $operation:expr
    ) => {{
        let (family, text, operation): (&Bound<'_, PyAny>, &str, &'static str) =
            ($family, $text, $operation);
        let py = family.py();
        $(if family.is(&<symcrys::$module::$name as Key>::class(py)?) {
            return $crate::families::served!(every, $kind $(of $whole)?, $n, $query, {
                text.parse::<CrateSetting<symcrys::$module::$name>>()
                    .of(operation)
                    .map(AnySetting::from)
                    .map_err(|refusal| {
                        refusal.remedied(|| {
                            let reading = every_family!(families::families_where, every, |K| text
                                .parse::<CrateSetting<K>>()
                                .is_ok());
                            let reading: Vec<String> =
                                reading.into_iter().map(str::to_owned).collect();
                            remedy_of_argument("the family", &reading)
                        })
                    })
            }, Err(Refusal::Type(format!(
                "{operation}: {} has no settings: pass {}, whose keys it names",
                stringify!($name),
                concat!($(stringify!($whole))?)
            ))));
        })+
        // A class is named by its name, any other value by itself and its type.
        let given = match family.cast::<pyo3::types::PyType>() {
            Ok(class) => format!(
                "the class {}",
                pyo3::types::PyTypeMethods::qualname(class)?
            ),
            Err(_) => format!(
                "{}, a value of {}",
                family.repr()?,
                crate::boundary::type_name(family)
            ),
        };
        Err(Refusal::Type(format!(
            "{operation}: family must be the class of a family with settings ({}), not {given}",
            listed(&every_family!(families::families_where, every)),
        )))
    }};
}
pub(crate) use read_in;

/// The setting of the family of the class `family` that the crate reads in `text`, with the
/// families in which the crate reads it where it reads it in others ([`read_in!`]).
fn read(family: &Bound<'_, PyAny>, text: &str, operation: &'static str) -> Result<AnySetting> {
    every_family!(settings::read_in, family, text, operation)
}

/// Names, as a refusal lists them (`A, B and C`).
fn listed(names: &[&str]) -> String {
    match names {
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    }
}

/// Runs `$body` with `$s` the crate's setting of `$setting` and `$K` its key type, for every
/// family with settings of the list ([`every_family!`]); the match has no wildcard, so that it
/// names every variant of [`AnySetting`].
macro_rules! every_setting {
    ($setting:expr, |$s:ident, $K:ident| $body:expr) => {
        every_family!(
            families::settled,
            settings::each_setting,
            $setting,
            |$s, $K| $body
        )
    };
}

/// [`every_setting!`] over the list.
macro_rules! each_setting {
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $setting:expr, |$s:ident, $K:ident| $body:expr
    ) => {
        match $setting {
            $(AnySetting::$name($s) => {
                #[allow(dead_code)]
                type $K = symcrys::$module::$name;
                $body
            })+
        }
    };
}
pub(crate) use each_setting;

/// Runs `$body` with `$s` the crate's setting of `$setting`, `$K` its key type and `$N` its
/// dimension, for the families with settings of the list that the method `$method` serves
/// (`$families`, [`served!`](crate::families::served)); for another family a `TypeError` that
/// names them (decision 3), or the refusal `$refusal` of the setting `$other` of that family.
macro_rules! on_setting {
    (
        $setting:expr, $method:literal, $families:ident,
        |$s:ident, $K:ident, $N:ident| $body:expr
    ) => {
        on_setting!(
            $setting,
            else |other| not_of_family(
                *other,
                $method,
                &every_family!(families::families_where, $families)
            ),
            $families,
            |$s, $K, $N| $body
        )
    };
    (
        $setting:expr, else |$other:ident| $refusal:expr, $families:ident,
        |$s:ident, $K:ident, $N:ident| $body:expr
    ) => {
        every_family!(
            families::settled,
            settings::by_setting,
            $setting,
            |$other| $refusal,
            $families,
            |$s, $K, $N| $body
        )
    };
}

/// [`on_setting!`] over the list.
macro_rules! by_setting {
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $setting:expr, |$other:ident| $refusal:expr, $families:ident,
        |$s:ident, $K:ident, $N:ident| $body:expr
    ) => {{
        let setting: &AnySetting = $setting;
        match setting {
            $(#[allow(unused_variables)]
            AnySetting::$name($s) => $crate::families::served!($families, $kind $(of $whole)?, $n, $query, {
                #[allow(dead_code)]
                type $K = symcrys::$module::$name;
                #[allow(dead_code)]
                const $N: usize = $n;
                $body
            }, {
                let $other = setting;
                Err($refusal)
            }),)+
        }
    }};
}
pub(crate) use by_setting;

/// The time reversal of the operations of the point groups of a family, by which the crate gives
/// their Cartesian operations and their tensor forms: none of the families without time reversal,
/// a time-reversal part of the magnetic point groups.
pub(crate) trait Reverses {
    /// The time reversal.
    type Reversal: TakesSpec;
}

/// [`Reverses`] of the point groups of the list, by their kind: `point` without time reversal,
/// `magnetic` with it.
macro_rules! reversals {
    ([$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $($crate::settings::reversal!($kind $(of $whole)?, symcrys::$module::$name);)+
    };
}
pub(crate) use reversals;

/// [`Reverses`] of the key type `$T` of a family of the kind `$kind`: none of a family without
/// time reversal of its point group (a group with translations, a subset).
macro_rules! reversal {
    (point, $T:ty) => {
        impl Reverses for $T {
            type Reversal = NonMagnetic;
        }
    };
    (magnetic, $T:ty) => {
        impl Reverses for $T {
            type Reversal = Magnetic;
        }
    };
    ($kind:ident $(of $whole:ident)?, $T:ty) => {};
}
pub(crate) use reversal;

every_family!(settings::reversals);

/// The refusal of the method `method` for the setting `setting` of a family for which the package
/// does not answer it: a `TypeError` that names the families for which it does.
fn not_of_family(setting: AnySetting, method: &str, families: &[&str]) -> Refusal {
    let names = listed(families);
    Refusal::Type(format!(
        "Setting.{method}: symcrys answers it for the settings of {names}, not of {}",
        setting.family()
    ))
}

/// The refusal of the method `method` asked of a lattice direction or a face, an object of the
/// class `class`, for the setting `setting` of a group with translations: a `TypeError` that names
/// the families for which symcrys answers it.
fn direction_not_of_family(setting: AnySetting, method: &str, class: &str) -> Refusal {
    Refusal::Type(format!(
        "Setting.{method}: symcrys answers it of {} {class} for the settings of {}, not of {}",
        article(class),
        listed(&every_family!(families::families_where, point)),
        setting.family()
    ))
}

/// The refusal of a tolerance given to `operation` with a site that the crate decides exactly,
/// `what`: a `TypeError`, as the crate takes a tolerance with a point in floating point only
/// (rule S).
fn decided_exactly(operation: &str, what: &str) -> Refusal {
    Refusal::Type(format!(
        "{operation}: {what} is decided exactly: pass a tolerance with a point in floating point \
         only"
    ))
}

/// A setting of a group: the group described on one choice of axes and, where it has translations,
/// of the origin.
///
/// All that depends on the axes is asked of a setting: the operations, the symbols, site symmetry
/// and orbits, Wyckoff positions, symmetry elements, crystal forms and the forms of tensors. Most
/// groups have one setting. The monoclinic groups have three, with unique axis b, c or a; groups
/// whose symbol tells their orientation have one for each, such as ``321`` and ``312`` or ``mm2``,
/// ``2mm`` and ``m2m``; and the trigonal groups have settings on hexagonal and on rhombohedral
/// axes. The settings of a group are numbered from 1, and setting 1 is the standard one. Another
/// cell of the same lattice is no setting, but a change of coordinates (`LatticeCell.change_to`).
///
/// Given by the key of the group (`CrystalClass.standard_setting`, `CrystalClass.setting_with` and
/// so on), or made from the `family`, the class of its keys, and the `text` of the setting: a short
/// or full Hermann–Mauguin symbol, ``312`` or ``3 1 2``, followed after a comma, where the symbol
/// alone does not tell the setting, by its axes or its unique axis, as in
/// ``3 2, rhombohedral axes`` and ``2, unique axis c``. A symbol that several settings share is
/// read as the standard setting. ``str()`` writes the text, which is read back as the same setting.
/// A method that does not apply to a family, such as `asymmetric_unit` to a point group, raises
/// `TypeError`.
///
/// Printed source: ITA 2016 Tables 3.2.3.1 and 3.2.3.2 (pp. 742–769) for the point groups and
/// Chapter 2.2 (pp. 176–192) for the plane groups, ITC Vol. E (2010) Part 2 (pp. 32–38) for the
/// frieze groups. They give the operations in the order used here, the tables of the plane and
/// frieze groups with numbers from 1. The settings with unique axis a, ``2mm`` and ``m2m`` of
/// ``mm2`` and ``11m`` of the plane point group ``m`` stand in no table.
///
/// Raises `ParseError` for a text that names no setting of the family; the message names the
/// families in which it is read, if any. Raises `TypeError` for a family that is not the class of a
/// family with settings, or a text that is no `str`.
///
/// Guide: <https://manganite.github.io/symcrys/settings.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = Setting(CrystalClass, "-3 2/m 1")
/// >>> setting.key(), setting.number()
/// (<CrystalClass.Bar3M: '-3m'>, 1)
/// >>> str(CrystalClass.Two.setting(2))
/// '1 1 2'
/// >>> from symcrys.plane_point_groups import PlanePointGroup
/// >>> Setting(PlanePointGroup, "31m").number()
/// 2
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> Setting(PlaneGroup, "p 2 m g").symbol()
/// 'p2mg'
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, eq, hash, generic)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Setting(pub(crate) AnySetting);

// PyO3 passes the receiver of a method by reference.
#[allow(clippy::trivially_copy_pass_by_ref)]
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl Setting {
    /// The constructor, which the docstring of the class describes: Python shows none of its own.
    #[new]
    fn new(family: &Bound<'_, PyAny>, text: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Setting";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        read(family, &text, OPERATION).map(Self)
    }

    /// The group that the setting describes, a member of the class of its family.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().key()
    /// <CrystalClass.MBar3M: 'm-3m'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| s.key().object(py))
    }

    /// The number of the setting among those of its group, counted from 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).number()
    /// 3
    fn number(&self) -> usize {
        every_setting!(&self.0, |s, K| s.number())
    }

    /// Whether this is the standard setting of the group, setting 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().is_standard()
    /// True
    fn is_standard(&self) -> bool {
        every_setting!(&self.0, |s, K| s.is_standard())
    }

    /// The short Hermann–Mauguin symbol of the setting, such as ``-3m1``, ``-31m`` or ``pm``.
    ///
    /// It tells the orientation of ``-3m1`` and ``-31m``, but not the unique axis of a monoclinic
    /// setting, ``2`` in all three; the full symbol does (`full_symbol`). Neither symbol always
    /// tells hexagonal from rhombohedral axes, ``3`` on both; the text of the setting does
    /// (``str()``).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.standard_setting().symbol()
    /// '-3m1'
    fn symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.symbol())
    }

    /// The full Hermann–Mauguin symbol of the setting, its entries separated by spaces, such as
    /// ``-3 2/m 1``, ``1 1 2`` or ``p 1 m 1``.
    ///
    /// A ``1`` stands for directions along which there is no symmetry.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.standard_setting().full_symbol()
    /// '-3 2/m 1'
    fn full_symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.full_symbol())
    }

    /// The operations of the group, in the basis of the setting, the identity first.
    ///
    /// - **A point group:** its matrices W. A white or black-and-white magnetic point group has
    ///   them in the order of its family group, each with or without time reversal; a grey one
    ///   lists the operations of its family group, then the same ones combined with time reversal.
    /// - **A group with translations:** its operations (W, w), one for each coset of the lattice
    ///   translations, with the components of w along the lattice in [0, 1). A centred group lists
    ///   them once without and then once with the centring translation.
    ///
    /// The indices of operations in other results, such as `SiteSymmetry.operations`, count in this
    /// order, from 0.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [str(op) for op in CrystalClass.Two22.standard_setting().operations()]
    /// ['x,y,z', '-x,-y,z', '-x,y,-z', 'x,-y,-z']
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(op) for op in PlaneGroup.P2mg.standard_setting().operations()]
    /// ['x,y', '-x,-y', '-x+1/2,y', 'x+1/2,-y']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.operations()))
    }

    /// Operations that generate the group: the others are products of them.
    ///
    /// Each enlarges the group of those before it, and `operations` lists the elements as they
    /// arise. A centring translation stands first here but is applied last: the operations with it
    /// are the second half of the list. The identity and the lattice translations are left out. A
    /// magnetic point group has the generators of its family group, each with or without time
    /// reversal, and a grey one time reversal itself, 1′, as the last.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [str(op) for op in CrystalClass.FourOverMmm.standard_setting().generators()]
    /// ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(op) for op in PlaneGroup.C2mm.standard_setting().generators()]
    /// ['x+1/2,y+1/2', '-x,-y', '-x,y']
    fn generators<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.generators()))
    }

    /// The change of coordinates from the standard setting of the group to this one, exact.
    ///
    /// The columns of its matrix P are the basis vectors of this setting in the basis of the
    /// standard one, (a′, b′, c′) = (a, b, c)·P; the origin stays where it is. For the standard
    /// setting it is the identity. The operations of the standard setting changed by it
    /// (`SymOp.transformed`) are those of this setting, for some settings in another order.
    ///
    /// Guide: <https://manganite.github.io/symcrys/settings.html#the-change-from-the-standard-setting>.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> # 312: a′ = a − b, b′ = a + 2b, c′ = c, the triple hexagonal cell H₁.
    /// >>> CrystalClass.Three2.setting(2).change_from_standard().linear_part()
    /// array([[Fraction(1, 1), Fraction(1, 1), Fraction(0, 1)],
    ///        [Fraction(-1, 1), Fraction(2, 1), Fraction(0, 1)],
    ///        [Fraction(0, 1), Fraction(0, 1), Fraction(1, 1)]], dtype=object)
    /// >>> CrystalClass.Mmm.standard_setting().change_from_standard() == CoordinateChange.identity(3)
    /// True
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "change_from_standard", every, |s, K, N| {
            CoordinateChange::result(py, *s.change_from_standard::<N>())
        })
    }

    /// What each operation of the setting is, in the order of `operations`.
    ///
    /// - An operation of a **point group** is described by the data of its Seitz symbol, an
    ///   `OperationDescription`: kind, n, axis and sense.
    /// - An operation of a **group with translations** is described by an
    ///   `AffineOperationDescription`, which gives besides the location of its symmetry element and
    ///   its glide vector.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> str(CrystalClass.MBar3M.standard_setting().describe_operations()[4])
    /// '3+_111'
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> str(FriezeGroup.P2mg.standard_setting().describe_operations()[2].location)
    /// '1/4,y'
    fn describe_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "describe_operations", every, |s, K, N| list(
            py,
            s.describe_operations().iter().copied(),
            |d| d.described(py)
        ))
    }

    /// The positions of the Hermann–Mauguin symbol of a point group in this setting, each with its
    /// symmetry directions and the elements along them.
    ///
    /// A triclinic class, and in the plane the groups ``1`` and ``2``, have no positions. In the
    /// plane the positions are those after the rotation point; a point group of the line has one,
    /// the direction ``[1]`` of the line. In a magnetic point group the entries carry the primes of
    /// time reversal, ``4'/m``, and a grey group has the entries of its class, without its ``1'``;
    /// the elements are those of the operations with and without time reversal alike.
    ///
    /// The positions are those of the axes of the setting: the twofold axes of ``321`` lie along
    /// the second set of hexagonal axes, those of ``312`` along the third.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> positions = CrystalClass.FourOverMmm.standard_setting().symbol_positions()
    /// >>> positions[0].symbol, positions[0].directions[0].rotation()
    /// ('4/m', 4)
    fn symbol_positions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "symbol_positions", point, |s, K, N| list(
            py,
            s.symbol_positions().iter(),
            |p| SymbolPosition::result(py, p)
        ))
    }

    /// The site symmetry of a direction, a face or a point: the operations of the group that leave
    /// it unchanged.
    ///
    /// - **A lattice direction or a face,** `Uvw` or `Hkl` (an edge in the plane), is asked of a
    ///   point group; for a group with translations, `PointGroupMap` answers it. A direction counts
    ///   with its sense: the reflection normal to ``[001]`` maps it onto ``[00-1]``, and does not
    ///   belong to its site symmetry.
    /// - **A point** is given by its coordinates in the basis of the setting. In a group with
    ///   translations an operation belongs to its site symmetry where it maps the point onto itself
    ///   or onto a lattice translate; in a frieze group these are the translates along a. Exact
    ///   coordinates, `int` and `Fraction`, are decided exactly.
    ///
    /// A point in floating point is first moved onto the most special position within a tolerance:
    /// a rotation point rather than a mirror line through it, and of equally special positions the
    /// nearest. The `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given, bounds the difference of
    /// each coordinate. A coordinate rounded to four places, 0.3333 for 1/3, needs a tolerance of
    /// 10⁻⁴.
    ///
    /// Time reversal moves neither a direction nor a point, so that an operation of a magnetic
    /// point group counts with or without it.
    ///
    /// Raises `ZeroVectorError` for a direction that is the zero vector, `InvalidToleranceError`
    /// for a tolerance that is not above 0 and below 1/2
    /// (`symcrys.tolerances.POINTS_TOLERANCE_BOUND`), `NotFiniteError` for a coordinate that is not
    /// finite, `OutOfRangeError` where a coordinate of the point moved onto its position is beyond
    /// the range of a `float`, `OverflowError` for an index or a fraction with a part of magnitude
    /// 2⁶³ or more, `ValueError` for a site of another dimension, and `TypeError` for a site of
    /// another type, a point that mixes `Fraction` and `float`, a direction or a face asked of a
    /// group with translations, or a tolerance with a site that is decided exactly.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.FourMm.standard_setting().site_symmetry(Uvw(0, 0, 1))
    /// >>> site.multiplicity, site.operations
    /// (1, [0, 1, 2, 3, 4, 5, 6, 7])
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> site = PlaneGroup.P4mm.standard_setting().site_symmetry([Fraction(1, 3), Fraction(2, 3)])
    /// >>> site.operations, site.translations[1], site.multiplicity
    /// ([0, 7], array([1, 1]), 4)
    #[pyo3(signature = (x, *, tolerance = Keyword::default()))]
    fn site_symmetry<'py>(
        &self,
        py: Python<'py>,
        x: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.site_symmetry";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let place = Place::argument(OPERATION, "x");
        match site(x, place)? {
            SiteInput::Uvw => {
                exact_only(tolerance, OPERATION, "a Uvw")?;
                on_setting!(
                    &self.0,
                    else |other| direction_not_of_family(*other, "site_symmetry", "Uvw"),
                    point,
                    |s, K, N| {
                        let uvw = Uvw::of_dimension::<N>(x, place, THE_SETTING)?;
                        SiteSymmetry::result(py, s.site_symmetry(uvw).of(OPERATION)?)
                    }
                )
            }
            SiteInput::Hkl => {
                exact_only(tolerance, OPERATION, "an Hkl")?;
                on_setting!(
                    &self.0,
                    else |other| direction_not_of_family(*other, "site_symmetry", "Hkl"),
                    point,
                    |s, K, N| {
                        let hkl = Hkl::of_dimension::<N>(x, place, THE_SETTING)?;
                        SiteSymmetry::result(py, s.site_symmetry(hkl).of(OPERATION)?)
                    }
                )
            }
            SiteInput::Point(input) => {
                on_setting!(&self.0, "site_symmetry", every, |s, K, N| {
                    match PointOf::<N>::read(input, tolerance, OPERATION, THE_SETTING)? {
                        PointOf::Exact(v) => {
                            SiteSymmetry::result(py, s.site_symmetry(v).of(OPERATION)?)
                        }
                        PointOf::Float(v, None) => {
                            SiteSymmetry::result(py, s.site_symmetry(v).of(OPERATION)?)
                        }
                        PointOf::Float(v, Some(t)) => SiteSymmetry::result(
                            py,
                            Tolerance::try_from(t)
                                .and_then(|t| s.site_symmetry_with(v, t))
                                .of(OPERATION)?,
                        ),
                    }
                })
            }
        }
    }

    /// The orbit of a direction, a face or a point: all that the group makes of it, each once.
    ///
    /// The given one comes first, the others in the order in which `operations` reach them; each
    /// entry holds the operations that map the given one onto it. The faces of a crystal form are
    /// the orbit of one of them. The number of entries is the `SiteSymmetry.multiplicity` of the
    /// site symmetry. In a group with translations the orbit of a point holds its images in one
    /// cell, with coordinates along the lattice in [0, 1).
    ///
    /// `x` and `tolerance` are passed as to `site_symmetry`, and a point in floating point is first
    /// moved as there.
    ///
    /// Raises the errors of `site_symmetry`, and `OverflowError` or, in floating point,
    /// `OutOfRangeError` for an image that does not fit.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> orbit = CrystalClass.FourMm.standard_setting().orbit(Hkl(1, 0, 0))
    /// >>> [str(entry.image) for entry in orbit]
    /// ['(100)', '(-100)', '(010)', '(0-10)']
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> [entry.image.tolist() for entry in LineGroup.Pm.standard_setting().orbit([0.25])]
    /// [[0.25], [0.75]]
    #[pyo3(signature = (x, *, tolerance = Keyword::default()))]
    fn orbit<'py>(
        &self,
        py: Python<'py>,
        x: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.orbit";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let place = Place::argument(OPERATION, "x");
        match site(x, place)? {
            SiteInput::Uvw => {
                exact_only(tolerance, OPERATION, "a Uvw")?;
                on_setting!(
                    &self.0,
                    else |other| direction_not_of_family(*other, "orbit", "Uvw"),
                    point,
                    |s, K, N| {
                        let uvw = Uvw::of_dimension::<N>(x, place, THE_SETTING)?;
                        OrbitEntry::list(py, s.orbit(uvw).of(OPERATION)?)
                    }
                )
            }
            SiteInput::Hkl => {
                exact_only(tolerance, OPERATION, "an Hkl")?;
                on_setting!(
                    &self.0,
                    else |other| direction_not_of_family(*other, "orbit", "Hkl"),
                    point,
                    |s, K, N| {
                        let hkl = Hkl::of_dimension::<N>(x, place, THE_SETTING)?;
                        OrbitEntry::list(py, s.orbit(hkl).of(OPERATION)?)
                    }
                )
            }
            SiteInput::Point(input) => {
                on_setting!(&self.0, "orbit", every, |s, K, N| {
                    match PointOf::<N>::read(input, tolerance, OPERATION, THE_SETTING)? {
                        PointOf::Exact(v) => OrbitEntry::list(py, s.orbit(v).of(OPERATION)?),
                        PointOf::Float(v, None) => OrbitEntry::list(py, s.orbit(v).of(OPERATION)?),
                        PointOf::Float(v, Some(t)) => OrbitEntry::list(
                            py,
                            Tolerance::try_from(t)
                                .and_then(|t| s.orbit_with(v, t))
                                .of(OPERATION)?,
                        ),
                    }
                })
            }
        }
    }

    /// The Wyckoff position to which a point belongs.
    ///
    /// The point is passed as to `site_symmetry`: exact, or in floating point, then the most
    /// special position within `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given. Of a magnetic
    /// point group it is a `MagneticWyckoffPosition`. The position of a face is that of its crystal
    /// form (`crystal_forms`).
    ///
    /// Raises the errors of `site_symmetry` for a point, and `TypeError` for a direction or a face.
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> b = LineGroup.Pm.standard_setting().wyckoff_position([Fraction(1, 2)])
    /// >>> b.letter(), b.site_symmetry_symbol()
    /// ('b', 'm')
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().wyckoff_position([1.0, 1.0, 1e-6]).letter()
    /// 'c'
    #[pyo3(signature = (x, *, tolerance = Keyword::default()))]
    fn wyckoff_position<'py>(
        &self,
        py: Python<'py>,
        x: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.wyckoff_position";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let input = point(x, Place::argument(OPERATION, "x"))?;
        on_setting!(&self.0, "wyckoff_position", every, |s, K, N| {
            match PointOf::<N>::read(input, tolerance, OPERATION, THE_SETTING)? {
                PointOf::Exact(v) => s.wyckoff_position(v).of(OPERATION)?.object(py),
                PointOf::Float(v, None) => s.wyckoff_position(v).of(OPERATION)?.object(py),
                PointOf::Float(v, Some(t)) => Tolerance::try_from(t)
                    .and_then(|t| s.wyckoff_position_with(v, t))
                    .of(OPERATION)?
                    .object(py),
            }
        })
    }

    /// The Wyckoff positions of the group: the general position first, then the special ones by
    /// descending letter.
    ///
    /// A point group has positions too, such as the points on its axes and mirror planes. The
    /// origin is a position of its own, the last, with the letter ``o``, where it is the only point
    /// that every operation leaves unchanged; in a polar group such as ``4mm`` it lies on the axis,
    /// the position ``a``. A magnetic point group has the positions of its family group, each a
    /// `MagneticWyckoffPosition` with the magnetic site symmetry and the magnetic moment allowed
    /// there.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [p.letter() for p in PlaneGroup.P2mg.standard_setting().wyckoff_positions()]
    /// ['d', 'c', 'b', 'a']
    fn wyckoff_positions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "wyckoff_positions", every, |s, K, N| list(
            py,
            s.wyckoff_positions().iter(),
            |p| p.object(py)
        ))
    }

    /// How far a point lies from every Wyckoff position, each with the point of the position
    /// nearest to it, in the order of `wyckoff_positions`.
    ///
    /// The distance is the largest amount by which a coordinate has to change, a fraction of the
    /// edges of the cell, with coordinates along lattice translations taken modulo 1. That of an
    /// exact point is exact, and that to the general position is 0. With a `lattice_basis`, for a
    /// point in floating point, the distance is the Euclidean one in the unit of the basis, to the
    /// point that is nearest there. The cell must have the symmetry of the group, a ⟂ b for a group
    /// with a mirror line along a: for each operation R in Cartesian coordinates the entries of
    /// ``|RᵀR − 1|`` must be below the `tolerance`, 10⁻⁵ (`EPSILON`) where it is not given. Not
    /// asked of a magnetic point group: time reversal moves no point, and the distances are those
    /// of its family group.
    ///
    /// Raises `MetricNotKeptError` for a basis whose cell does not have the symmetry of the group,
    /// `InvalidInputError` for a tolerance without a `lattice_basis`, `InvalidToleranceError` for
    /// one that is not above 0 and below 1 (`symcrys.tolerances.METRIC_TENSORS_TOLERANCE_BOUND`),
    /// `NotFiniteError` for a coordinate that is not finite, `OutOfRangeError` for a distance or a
    /// coordinate beyond the range of a `float`, or a distance that is not zero and rounds to zero,
    /// `OverflowError` for an exact value that does not fit, `ValueError` for a point or a basis of
    /// another dimension, and `TypeError` for a setting of a magnetic point group, a point that is
    /// no array-like or mixes `Fraction` and `float`, a basis that is no `LatticeBasis`, or an
    /// exact point with a basis or a tolerance.
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> p2mg = FriezeGroup.P2mg.standard_setting()
    /// >>> [d.distance for d in p2mg.wyckoff_distances([Fraction(1, 10), Fraction(7, 3)])]
    /// [Fraction(0, 1), Fraction(3, 20), Fraction(7, 3)]
    /// >>> from symcrys.lattices import LatticeBasis
    /// >>> basis = LatticeBasis([[2.0, 0.0], [0.0, 3.0]])
    /// >>> distances = FriezeGroup.P2mm.standard_setting().wyckoff_distances([0.2, 0.5], lattice_basis=basis)
    /// >>> by_letter = {d.position.letter(): d.distance for d in distances}
    /// >>> by_letter["d"], by_letter["c"]
    /// (0.4, 1.5)
    #[pyo3(signature = (point, *, lattice_basis = None, tolerance = Keyword::default()))]
    fn wyckoff_distances<'py>(
        &self,
        py: Python<'py>,
        point: &Bound<'_, PyAny>,
        lattice_basis: Option<&Bound<'_, PyAny>>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.wyckoff_distances";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let basis_place = Place::argument(OPERATION, "lattice_basis");
        let lattice_basis = lattice_basis.filter(|b| !b.is_none());
        if let Some(b) = lattice_basis {
            instance::<LatticeBasis>(b, basis_place, "LatticeBasis")?;
        }
        let input = self::point(point, Place::argument(OPERATION, "point"))?;
        on_setting!(&self.0, "wyckoff_distances", plain, |s, K, N| {
            match PointOf::<N>::read(input, tolerance, OPERATION, THE_SETTING)? {
                PointOf::Exact(v) => {
                    if lattice_basis.is_some() {
                        return Err(Refusal::Type(format!(
                            "{OPERATION}: the distances of an exact point are measured per \
                             coordinate: pass a lattice basis with a point in floating point only"
                        )));
                    }
                    WyckoffDistance::list(py, s.wyckoff_distances(v).of(OPERATION)?)
                }
                PointOf::Float(v, None) if lattice_basis.is_none() => {
                    WyckoffDistance::list(py, s.wyckoff_distances(v).of(OPERATION)?)
                }
                PointOf::Float(v, tolerance) => {
                    let mut options = WyckoffDistanceOptions::default();
                    if let Some(b) = lattice_basis {
                        options = options.lattice_basis(LatticeBasis::of_dimension::<N>(
                            b,
                            basis_place,
                            THE_SETTING,
                        )?);
                    }
                    if let Some(t) = tolerance {
                        options = options.tolerance(Tolerance::try_from(t).of(OPERATION)?);
                    }
                    WyckoffDistance::list(py, s.wyckoff_distances_with(v, options).of(OPERATION)?)
                }
            }
        })
    }

    /// The symmetry elements of the group: the points, lines and planes about which its operations
    /// rotate, invert or reflect.
    ///
    /// In a group with translations each stands once for all its translates by the lattice and the
    /// centring, given as the one with its constants in [0, 1) along the lattice;
    /// `symmetry_elements_in` gives every one that meets a box. In a point group all pass through
    /// the origin. A magnetic point group has the elements of its family group, each with or
    /// without time reversal; a grey one has each twice, first without and then with it.
    ///
    /// Points come before lines and lines before planes, and among those of one dimension the axes
    /// and points of higher order first.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(e.location) for e in PlaneGroup.Cm.standard_setting().symmetry_elements()]
    /// ['0,y', '1/4,y']
    fn symmetry_elements<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "symmetry_elements", every, |s, K, N| {
            SymmetryElement::list(py, s.symmetry_elements())
        })
    }

    /// The symmetry elements of a group with translations that meet a box, such as all those of the
    /// unit cell from 0,0 to 1,1.
    ///
    /// The box is given by its corners `lower` and `upper`, exact coordinates in the basis of the
    /// setting, no coordinate of `lower` above that of `upper`; its boundary belongs to it. Every
    /// translate is an element of its own here. A line that crosses or touches the box is given as
    /// a line, not cut off at the boundary. The order is that of `symmetry_elements`.
    ///
    /// Raises `InvalidInputError` where a coordinate of ``lower`` is above that of ``upper``,
    /// `SymmetryElementsExceededError` where the box meets more than 10⁶ elements
    /// (`symcrys.tolerances.SYMMETRY_ELEMENT_COUNT`), `OverflowError` where a coordinate does not
    /// fit, `ValueError` for a corner of another dimension, and `TypeError` for a setting of a
    /// point group or a corner that is no array-like of `int` and `Fraction`.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> cell = PlaneGroup.P4.standard_setting().symmetry_elements_in([0, 0], [1, 1])
    /// >>> len([e for e in cell if e.n == 4]), len([e for e in cell if e.n == 2])
    /// (5, 4)
    fn symmetry_elements_in<'py>(
        &self,
        py: Python<'py>,
        lower: &Bound<'_, PyAny>,
        upper: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.symmetry_elements_in";
        on_setting!(&self.0, "symmetry_elements_in", affine, |s, K, N| {
            let corner = |value: &Bound<'_, PyAny>, name| -> Result<Vector<Rational, N>> {
                VectorInput::read(value, Place::argument(OPERATION, name), Takes::Exact)?
                    .vector::<Rational, N>(THE_SETTING)
            };
            let (lower, upper) = (corner(lower, "lower")?, corner(upper, "upper")?);
            let elements = s.symmetry_elements_in(lower, upper).of(OPERATION)?;
            SymmetryElement::list(py, &elements)
        })
    }

    /// The asymmetric unit of a group with translations: a region that holds a point of every
    /// orbit, and two points of one orbit only on its boundary.
    ///
    /// It is given by inequalities in the coordinates of the conventional cell, and by its
    /// vertices, edges and unbounded directions: that of ``p2mm`` as a plane group is a rectangle,
    /// 0 ≤ x ≤ 1/2, 0 ≤ y ≤ 1/2, as a frieze group the half-strip 0 ≤ x ≤ 1/2, 0 ≤ y.
    ///
    /// Raises `TypeError` for a setting of a point group.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> FriezeGroup.P2mm.standard_setting().asymmetric_unit().directions()
    /// [array([0, 1])]
    fn asymmetric_unit<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "asymmetric_unit", affine, |s, K, N| {
            AsymmetricUnit::result(py, s.asymmetric_unit())
        })
    }

    /// The point group of a group with translations, in the setting whose operations are the linear
    /// parts of its `operations`, in their order.
    ///
    /// ``p4gm`` has the point group ``4mm``; ``p31m`` has ``3m`` in its setting 2, ``31m``; the
    /// frieze group ``p1m1`` has ``m`` with the reflection −x, y, and ``p11m`` and ``p11g`` have it
    /// in the setting ``11m``, with the reflection x, −y. A group made of a caller's operations
    /// gives its point group with a change of basis instead (`AffineGroup.point_group`).
    ///
    /// Raises `TypeError` for a setting of a point group.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> FriezeGroup.P11m.standard_setting().point_group().symbol()
    /// '11m'
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "point_group", affine, |s, K, N| {
            Setting::result(py, s.point_group())
        })
    }

    /// The crystal forms of a point group: for each kind of face the form that the group makes of
    /// it, with its type and its face symmetry; in the plane of edges, on the line of points.
    ///
    /// They follow the letters of the Wyckoff positions, from the general one on. For each position
    /// come its basic form, for faces with general indices, then its limiting forms, the special
    /// shapes it takes at certain indices: for ``4mm`` the ditetragonal pyramid (hkl), then the
    /// ditetragonal prism (hk0). In a cubic class the faces (hhl) give two forms, one for
    /// ``|h| < |l|``, then one for ``|h| > |l|``: both are basic forms in ``-43m`` and ``m-3m``,
    /// limiting forms in the other classes.
    ///
    /// Raises `TypeError` for a setting of a magnetic point group or of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> forms = CrystalClass.FourMm.standard_setting().crystal_forms()
    /// >>> forms[0].form_type(), str(forms[0].miller_indices())
    /// (<CrystalFormType.DitetragonalPyramid: 'ditetragonal pyramid'>, 'h,k,l')
    fn crystal_forms<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "crystal_forms", plain_point, |s, K, N| list(
            py,
            s.crystal_forms().iter(),
            |f| CrystalForm::result(py, f)
        ))
    }

    /// The unique axis of a setting of a monoclinic group, the one along the twofold axis or normal
    /// to the mirror plane; `None` for every other group.
    ///
    /// Raises `TypeError` for a setting of another family than the crystal classes and the magnetic
    /// point groups.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Two.setting(2).unique_axis()
    /// <UniqueAxis.C: 'c'>
    fn unique_axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(&self.0, "unique_axis", axes_query, |s, K, N| s
            .unique_axis()
            .map(|a| a.object(py))
            .transpose())
    }

    /// The axes of a setting of a trigonal or hexagonal group, hexagonal or rhombohedral; `None`
    /// for every other group.
    ///
    /// Raises `TypeError` for a setting of another family than the crystal classes and the magnetic
    /// point groups.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).axes()
    /// <AxialSystem.Rhombohedral: 'rhombohedral axes'>
    /// >>> CrystalClass.SixOverMmm.standard_setting().axes()
    /// <AxialSystem.Hexagonal: 'hexagonal axes'>
    fn axes<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(&self.0, "axes", axes_query, |s, K, N| s
            .axes()
            .map(|a| a.object(py))
            .transpose())
    }

    /// The basis vectors of the setting in the frame of its `cartesian_operations`, the columns of
    /// a matrix B, so that R = B·W·B⁻¹ for the matrix W of an operation.
    ///
    /// Their lengths are 1, for rhombohedral axes those of the obverse cell of a hexagonal cell
    /// with edges 1: (2a + b + c)/3, (−a + b + c)/3 and (−a − 2b + c)/3. It is not the cell of a
    /// crystal, which `CellParameters.lattice_basis` gives.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.FourMm.standard_setting().lattice_basis().basis()
    /// array([[1., 0.],
    ///        [0., 1.]])
    fn lattice_basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "lattice_basis", point, |s, K, N| {
            LatticeBasis::result(py, s.lattice_basis())
        })
    }

    /// What the point group in this setting fixes of the parameters of its conventional cell, and
    /// what is left to be determined.
    ///
    /// A magnetic point group has the restrictions of its family group.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).cell_restrictions().parameters
    /// [<CellParameter.A: 'a'>, <CellParameter.Alpha: 'α'>]
    fn cell_restrictions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cell_restrictions", point, |s, K, N| Ok(
            Bound::new(py, CellRestrictions(s.cell_restrictions()))?.into_any()
        ))
    }

    /// The operations of the setting as orthogonal matrices in Cartesian coordinates, in the order
    /// of `operations`, with their time reversal.
    ///
    /// The axes of the frame are x ∥ a, y ∥ b and z ∥ c; for hexagonal axes b lies at 120° from a
    /// in the plane of x and y, and for rhombohedral axes the frame is that of the obverse
    /// hexagonal cell, with the threefold axis along z. For a monoclinic or triclinic class, whose
    /// operations are the same whatever its free angles are, a, b and c are taken along x, y and z.
    /// Settings of point groups have Cartesian operations.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// Guide: <https://manganite.github.io/symcrys/operations.html#the-cartesian-frame-of-a-setting>.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> PlanePointGroup.Three.standard_setting().cartesian_operations()[1].matrix()
    /// array([[-0.5      , -0.8660254],
    ///        [ 0.8660254, -0.5      ]])
    fn cartesian_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cartesian_operations", point, |s, K, N| {
            CartesianOp::list(py, s.cartesian_operations::<N, <K as Reverses>::Reversal>())
        })
    }

    /// The generators of the setting as orthogonal matrices in Cartesian coordinates, in the order
    /// of `generators`, with their time reversal.
    ///
    /// The frame is that of `cartesian_operations`, of which each is one.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [op.matrix().tolist() for op in CrystalClass.Two.standard_setting().cartesian_generators()]
    /// [[[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]]]
    fn cartesian_generators<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cartesian_generators", point, |s, K, N| {
            CartesianOp::list(py, s.cartesian_generators::<N, <K as Reverses>::Reversal>())
        })
    }

    /// The Cartesian group of the setting: its operations as orthogonal matrices, in the order of
    /// `operations`, as a group to be asked about directions in Cartesian coordinates.
    ///
    /// It gives the site symmetry and the orbit of such a direction within a tolerance
    /// (`CartesianGroup.site_symmetry`), with the indices of the operations of the setting; as
    /// these are exact, every tolerance is accepted. The axes of the setting lie in the Cartesian
    /// frame as `cartesian_operations` states. Settings of point groups have it.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> group = CrystalClass.Mmm.standard_setting().cartesian_group()
    /// >>> site = group.site_symmetry([1e-6, 0.0, 1.0])
    /// >>> len(site.operations), site.multiplicity
    /// (4, 2)
    fn cartesian_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cartesian_group", point, |s, K, N| {
            CartesianGroup::of_setting(py, s.cartesian_group::<N, <K as Reverses>::Reversal>())
        })
    }

    /// The map of the operations onto the point group, (W, w) ↦ W: the operations of the point
    /// group, and which of them each of the `operations` has as its linear part.
    ///
    /// Raises `TypeError` for a setting of a point group.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup.P2mg.standard_setting().point_group_map().correspondence()
    /// [0, 1, 2, 3]
    fn point_group_map<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "point_group_map", affine, |s, K, N| {
            PointGroupMap::of_setting(py, s.point_group_map::<N>())
        })
    }

    /// The family group F of the magnetic group, time reversal dropped from its operations, and
    /// which of its operations each operation of the magnetic group becomes.
    ///
    /// Raises `TypeError` for a setting of a group without time reversal.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> grey = MagneticPointGroup("41'").standard_setting().family_group_map()
    /// >>> str(grey.setting()), grey.correspondence()
    /// ('4', [0, 1, 2, 3, 0, 1, 2, 3])
    fn family_group_map<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "family_group_map", magnetic, |s, K, N| {
            Ok(Bound::new(py, FamilyGroupMap(Box::new(s.family_group_map())))?.into_any())
        })
    }

    /// The subgroup of the operations without time reversal, identified: its group, and the change
    /// of basis from the standard setting of that group to the axes of this setting.
    ///
    /// Of a white or a grey group it is the crystal class, of a black-and-white group a subgroup
    /// with half of the operations, on axes that need not be those of one of its settings.
    ///
    /// Raises `TypeError` for a setting of a group without time reversal.
    ///
    /// Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup>.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> MagneticPointGroup("4'/mmm'").standard_setting().unitary_subgroup().key()
    /// <CrystalClass.Mmm: 'mmm'>
    fn unitary_subgroup<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "unitary_subgroup", magnetic, |s, K, N| {
            Identified::result(py, s.unitary_subgroup().clone())
        })
    }

    /// The form of a property tensor under a crystal class or a magnetic point group in this
    /// setting: which components vanish, which are equal or related, and which are independent.
    ///
    /// The components refer to the Cartesian frame of `cartesian_operations`. A crystal class takes
    /// a `TensorSpec`, a magnetic point group a `MagneticTensorSpec`, which tells whether the
    /// tensor is time-even or time-odd: a time-odd tensor changes sign under an operation with time
    /// reversal.
    ///
    /// Raises `TypeError` for a setting of a group of the plane, of the line or with translations,
    /// or for a specification of the other kind.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.FourMm.standard_setting().tensor_form(TensorProperty.Pyroelectric.spec()).parameters()
    /// [[2]]
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4/mm'm'").standard_setting()
    /// >>> setting.tensor_form(MagneticTensorProperty.Ferromagnetic.spec()).parameters()
    /// [[2]]
    fn tensor_form<'py>(
        &self,
        py: Python<'py>,
        spec: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.tensor_form";
        on_setting!(&self.0, "tensor_form", space, |s, K, N| {
            type T = <K as Reverses>::Reversal;
            let spec = T::spec_of(spec, Place::argument(OPERATION, "spec"))?;
            TensorForm::of_catalogue(py, s.tensor_form::<N, T>(spec))
        })
    }

    fn __str__(&self) -> String {
        every_setting!(&self.0, |s, K| s.to_string())
    }

    /// The class of the family and the text, as the constructor takes them.
    fn __repr__(&self) -> String {
        format!("Setting({}, {})", self.0.family(), quoted(&self.__str__()))
    }

    /// The constructor, the class of the family and the text, by which `pickle` and `copy` make
    /// the setting again.
    fn __reduce__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let this = slf.get();
        let family = every_setting!(&this.0, |_s, K| <K as Key>::class(py))?;
        reduced(
            &slf.get_type(),
            vec![family, object(py, this.__str__())?],
            &[],
        )
    }
}

impl Setting {
    /// The object of a setting of a result.
    pub(crate) fn result(
        py: Python<'_>,
        setting: impl Into<AnySetting>,
    ) -> Result<Bound<'_, PyAny>> {
        Ok(Bound::new(py, Self(setting.into()))?.into_any())
    }
}

/// What a refusal of the dimension of an argument names as of the dimension of the setting.
const THE_SETTING: &str = "the setting";

/// Refuses a tolerance given to `operation` with `what`, a site that the crate decides exactly.
pub(crate) fn exact_only(tolerance: Option<f64>, operation: &str, what: &str) -> Result<()> {
    match tolerance {
        Some(_) => Err(decided_exactly(operation, what)),
        None => Ok(()),
    }
}

/// The kind of a site that a caller passes: a lattice direction, a face, or a point.
enum SiteInput<'a> {
    Uvw,
    Hkl,
    Point(VectorInput<'a>),
}

/// The kind of the site `x` at `place`: a `Uvw`, an `Hkl`, or a point, an array-like read as its
/// entries give it; any other value a `TypeError`.
fn site<'a>(x: &Bound<'_, PyAny>, place: Place<'a>) -> Result<SiteInput<'a>> {
    if x.cast::<Uvw>().is_ok() {
        return Ok(SiteInput::Uvw);
    }
    if x.cast::<Hkl>().is_ok() {
        return Ok(SiteInput::Hkl);
    }
    if !(is_sequence(x)? || is_number(x)?) {
        return Err(Refusal::Type(format!(
            "{}: {place} must be a Uvw, an Hkl or a point, a sequence or an array, not {}",
            place.operation,
            type_name(x)
        )));
    }
    Ok(SiteInput::Point(VectorInput::read(
        x,
        place,
        Takes::Number,
    )?))
}

/// The point `x` at `place`, an array-like read as its entries give it.
pub(crate) fn point<'a>(x: &Bound<'_, PyAny>, place: Place<'a>) -> Result<VectorInput<'a>> {
    VectorInput::read(x, place, Takes::Number)
}

/// A point of the dimension `N` that a caller passes: exact, or in floating point with the
/// tolerance it passes, if any.
pub(crate) enum PointOf<const N: usize> {
    Exact(Vector<Rational, N>),
    Float(Vector<f64, N>, Option<f64>),
}

impl<const N: usize> PointOf<N> {
    /// The point of `input` of the dimension `N`, of the kind its entries give it, with the
    /// `tolerance` that `operation` takes with a point in floating point only; a point of another
    /// dimension is refused as one of another dimension than `what`.
    pub(crate) fn read(
        input: VectorInput<'_>,
        tolerance: Option<f64>,
        operation: &str,
        what: &str,
    ) -> Result<Self> {
        match input.kind()? {
            Kind::Exact => {
                exact_only(tolerance, operation, "an exact point")?;
                Ok(Self::Exact(input.vector::<Rational, N>(what)?))
            }
            Kind::Float => Ok(Self::Float(input.vector::<f64, N>(what)?, tolerance)),
        }
    }
}

/// The map of a magnetic group onto its family group of the crate, of whichever family.
pub(crate) trait FamilyMapData: Send + Sync + 'static {
    fn setting<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>>;
    fn correspondence(&self) -> Vec<usize>;
    fn as_any(&self) -> &dyn Any;
    /// Whether `other` is a map of the same type of the crate, equal to this one.
    fn equals(&self, other: &dyn FamilyMapData) -> bool;
}

impl<F> FamilyMapData for &'static CrateFamilyGroupMap<F>
where
    F: CatalogueKey + Send + Sync,
    CrateSetting<F>: Into<AnySetting>,
{
    fn setting<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        Setting::result(py, (*self).setting())
    }
    fn correspondence(&self) -> Vec<usize> {
        (*self).correspondence().to_vec()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn equals(&self, other: &dyn FamilyMapData) -> bool {
        other.as_any().downcast_ref::<Self>() == Some(self)
    }
}

/// The family group F of a magnetic group, time reversal dropped from its operations, and for each
/// operation of the magnetic group the operation of F that it becomes.
///
/// That of a magnetic point group is its crystal class: ``4/mmm`` of ``4'/mmm'``, ``4`` of the grey
/// group ``41'``. Given by `Setting.family_group_map`.
///
/// Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup>.
///
/// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
/// >>> map = MagneticPointGroup("4'").standard_setting().family_group_map()
/// >>> map.setting().key(), map.correspondence()
/// (<CrystalClass.Four: '4'>, [0, 1, 2, 3])
// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pyclass(module = "symcrys", frozen, generic)]
pub(crate) struct FamilyGroupMap(Box<dyn FamilyMapData>);

// A docstring of Python, whose brackets (`[uvw]`, `positions[0]`, a list) link nothing.
#[allow(rustdoc::broken_intra_doc_links, clippy::doc_link_with_quotes)]
#[pymethods]
impl FamilyGroupMap {
    /// The setting of the family group on the axes of the magnetic group.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> str(MagneticPointGroup("m'm2'").standard_setting().family_group_map().setting())
    /// '2 m m'
    fn setting<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.setting(py)
    }

    /// For each operation of the magnetic group, in its order, the index of the operation of
    /// `setting` that it becomes, counted from 0.
    ///
    /// In a white or black-and-white group, operation k becomes operation k. A grey group lists the
    /// operations without time reversal first and then the same ones with it, so that two of its
    /// operations become one.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> MagneticPointGroup("-11'").standard_setting().family_group_map().correspondence()
    /// [0, 1, 0, 1]
    fn correspondence(&self) -> Vec<usize> {
        self.0.correspondence()
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: CompareOp) -> PyResult<Py<PyAny>> {
        let equal = other
            .cast::<Self>()
            .ok()
            .map(|o| self.0.equals(&*o.get().0));
        equal_or_not(other.py(), equal, op)
    }

    /// The value itself, which is immutable, for `copy.copy`.
    fn __copy__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    /// The value itself, which is immutable, for `copy.deepcopy`.
    fn __deepcopy__(slf: Py<Self>, _memo: &Bound<'_, PyAny>) -> Py<Self> {
        slf
    }

    /// The fields, as the crate holds them.
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "FamilyGroupMap(setting={}, correspondence={:?})",
            self.setting(py)?.repr()?,
            self.correspondence()
        ))
    }
}

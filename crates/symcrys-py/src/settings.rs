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
use crate::indices::{Hkl, SymbolicDirection, Uvw};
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
/// and orbits, Wyckoff positions, symmetry elements, crystal forms and the forms of tensors.
///
/// Most groups have one setting. The monoclinic groups have three, with unique axis b, c or a;
/// groups whose symbol tells their orientation have one for each, such as ``321`` and ``312`` or
/// ``mm2``, ``2mm`` and ``m2m``; and the trigonal groups have settings on hexagonal and on
/// rhombohedral axes. The settings of a group are numbered from 1, and setting 1 is the standard
/// one.
///
/// A setting is given by the key of the group (`CrystalClass.standard_setting`,
/// `CrystalClass.setting_with` and so on), or made from the class of the keys and a text.
///
/// Parameters
/// ----------
/// family : type
///     The class of the keys of the family: `CrystalClass`, `MagneticPointGroup`,
///     `PlanePointGroup`, `LinePointGroup`, `PlaneGroup`, `FriezeGroup` or `LineGroup`.
/// text : str
///     A short or full Hermann–Mauguin symbol, ``312`` or ``3 1 2``. Where the symbol alone does
///     not tell the setting, its axes or its unique axis follow after a comma, as in
///     ``3 2, rhombohedral axes`` and ``2, unique axis c``. A symbol that several settings share is
///     read as the standard setting.
///
/// Raises
/// ------
/// ParseError
///     For a text that names no setting of the family; the message names the families in which it
///     is read, if any.
/// TypeError
///     For a family that is not the class of a family with settings, or a text that is no `str`.
///
/// See Also
/// --------
/// symcrys.crystal_classes.CrystalClass.settings : The settings of a group, in their order.
/// symcrys.crystal_classes.CrystalClass.setting_with : The setting on given axes.
///
/// Notes
/// -----
/// ``str()`` writes the text of the setting, which is read back as the same setting.
///
/// A method that does not apply to a family, such as `asymmetric_unit` to a point group, raises
/// `TypeError`.
///
/// Another cell of the same lattice is no setting, but a change of coordinates
/// (`LatticeCell.change_to`).
///
/// The operations of the crystal classes, the plane point groups and the plane and frieze groups
/// stand in the order of the International Tables, whose numbers, where they print them, count from
/// 1. For the settings with unique axis a, ``2mm`` and ``m2m`` of ``mm2`` and ``11m`` of the
/// plane point group ``m`` they list no operations; symcrys derives these from those of the listed
/// settings by a change of axes.
///
/// Guide: <https://manganite.github.io/symcrys/settings.html>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#settings>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#operations>.
///
/// Examples
/// --------
/// The standard setting of the crystal class of quartz, from its key, and its operations:
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = CrystalClass("32").standard_setting()
/// >>> setting.symbol()
/// '321'
/// >>> [str(op) for op in setting.operations()]
/// ['x,y,z', '-y,x-y,z', '-x+y,-x,z', 'y,x,-z', 'x-y,-y,-z', '-x,-x+y,-z']
///
/// All settings of this class. In ``321`` the twofold axes lie along a, in ``312`` between a and
/// −b, and the third setting has rhombohedral axes:
///
/// >>> for setting in CrystalClass("32").settings():
/// ...     print(setting.number(), setting.symbol(), setting.axes())
/// 1 321 hexagonal axes
/// 2 312 hexagonal axes
/// 3 32 rhombohedral axes
///
/// A setting made from its symbol:
///
/// >>> from symcrys import Setting
/// >>> Setting(CrystalClass, "312").number()
/// 2
///
/// The unique axis of a monoclinic setting stands after the symbol; the full symbol tells it too:
///
/// >>> setting = Setting(CrystalClass, "2, unique axis c")
/// >>> setting.full_symbol()
/// '1 1 2'
/// >>> setting == Setting(CrystalClass, "1 1 2")
/// True
///
/// The family decides how a symbol is read. ``p2mg`` names a plane group and a frieze group, which
/// has no translation along y and one Wyckoff position less:
///
/// >>> from symcrys.frieze_groups import FriezeGroup
/// >>> from symcrys.plane_groups import PlaneGroup
/// >>> for family in (PlaneGroup, FriezeGroup):
/// ...     setting = Setting(family, "p2mg")
/// ...     print(repr(setting.key()), len(setting.wyckoff_positions()))
/// <PlaneGroup.P2mg: 'p2mg'> 4
/// <FriezeGroup.P2mg: 'p2mg'> 3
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
    /// Returns
    /// -------
    /// CrystalClass, PlaneGroup or the class of the keys of another family
    ///     The key, of which all is asked that does not depend on the axes, such as the crystal
    ///     system, and all settings of the group.
    ///
    /// Examples
    /// --------
    /// The settings ``321`` and ``312`` describe the same group, the crystal class ``32``:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> Setting(CrystalClass, "321").key()
    /// <CrystalClass.Three2: '32'>
    /// >>> Setting(CrystalClass, "312").key()
    /// <CrystalClass.Three2: '32'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| s.key().object(py))
    }

    /// The number of the setting among those of its group, counted from 1.
    ///
    /// Returns
    /// -------
    /// int
    ///     The number, which `CrystalClass.setting` and the method of that name of the other keys
    ///     take.
    ///
    /// Examples
    /// --------
    /// The third setting of ``-3m`` is the one on rhombohedral axes:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = Setting(CrystalClass, "-3m, rhombohedral axes")
    /// >>> setting.number()
    /// 3
    /// >>> CrystalClass("-3m").setting(3) == setting
    /// True
    fn number(&self) -> usize {
        every_setting!(&self.0, |s, K| s.number())
    }

    /// Whether this is the standard setting of the group, setting 1.
    ///
    /// Returns
    /// -------
    /// bool
    ///     `True` for setting 1.
    ///
    /// Examples
    /// --------
    /// Of the three settings of the class ``2/m`` the first, with unique axis b, is the standard
    /// one:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for setting in CrystalClass("2/m").settings():
    /// ...     print(setting.full_symbol(), setting.is_standard())
    /// 1 2/m 1 True
    /// 1 1 2/m False
    /// 2/m 1 1 False
    fn is_standard(&self) -> bool {
        every_setting!(&self.0, |s, K| s.is_standard())
    }

    /// The short Hermann–Mauguin symbol of the setting, such as ``-3m1``, ``-31m`` or ``pm``.
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol, without spaces.
    ///
    /// See Also
    /// --------
    /// Setting.full_symbol : The symbol with an entry for each set of symmetry directions.
    /// Setting.symbol_positions : The entries of the symbol with their directions.
    ///
    /// Notes
    /// -----
    /// The symbol tells the orientation of ``-3m1`` and ``-31m``, but not the unique axis of a
    /// monoclinic setting, ``2`` in all three; the full symbol does. Neither symbol always tells
    /// hexagonal from rhombohedral axes, ``3`` on both; the text of the setting does (``str()``).
    ///
    /// Examples
    /// --------
    /// The class ``-3m`` has two orientations on hexagonal axes, and the symbols of its settings
    /// tell them apart:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [setting.symbol() for setting in CrystalClass("-3m").settings()]
    /// ['-3m1', '-31m', '-3m']
    ///
    /// The two settings of the class ``3`` share the symbol. Their text names the axes:
    ///
    /// >>> for setting in CrystalClass("3").settings():
    /// ...     print(setting.symbol(), "|", setting)
    /// 3 | 3
    /// 3 | 3, rhombohedral axes
    fn symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.symbol())
    }

    /// The full Hermann–Mauguin symbol of the setting, its entries separated by spaces, such as
    /// ``-3 2/m 1``, ``1 1 2`` or ``p 1 m 1``.
    ///
    /// Returns
    /// -------
    /// str
    ///     The symbol. A ``1`` stands for directions along which there is no symmetry.
    ///
    /// See Also
    /// --------
    /// Setting.symbol : The short symbol.
    /// Setting.symbol_positions : The entries of the symbol with their directions.
    ///
    /// Examples
    /// --------
    /// The full symbols of the class ``-3m`` in its two orientations on hexagonal axes:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass("-3m").setting(1).full_symbol()
    /// '-3 2/m 1'
    /// >>> CrystalClass("-3m").setting(2).full_symbol()
    /// '-3 1 2/m'
    ///
    /// The full symbol of a plane group:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup("pm").standard_setting().full_symbol()
    /// 'p 1 m 1'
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
    /// Returns
    /// -------
    /// list of SymOp
    ///     The operations. ``str()`` writes one as the coordinates of the image of a point x, y, z,
    ///     and `SymOp.linear_part` gives its matrix.
    ///
    /// See Also
    /// --------
    /// Setting.generators : A few operations that generate the group.
    /// Setting.describe_operations : What each operation is.
    /// Setting.cartesian_operations : The operations of a point group in Cartesian coordinates.
    ///
    /// Notes
    /// -----
    /// The indices of operations in other results, such as `SiteSymmetry.operations`, count in this
    /// order, from 0.
    ///
    /// Examples
    /// --------
    /// The four operations of the crystal class ``222``, the identity and three twofold rotations:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> operations = CrystalClass("222").standard_setting().operations()
    /// >>> [str(op) for op in operations]
    /// ['x,y,z', '-x,-y,z', '-x,y,-z', 'x,-y,-z']
    ///
    /// The matrix W of the second one, the rotation about c:
    ///
    /// >>> operations[1].linear_part()
    /// array([[-1,  0,  0],
    ///        [ 0, -1,  0],
    ///        [ 0,  0,  1]])
    ///
    /// The operations of the plane group ``p2mg``. The translation part 1/2 of the last two belongs
    /// to a mirror line at x = 1/4 and to a glide line:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(op) for op in PlaneGroup("p2mg").standard_setting().operations()]
    /// ['x,y', '-x,-y', '-x+1/2,y', 'x+1/2,-y']
    ///
    /// The magnetic point group ``4'``: the fourfold rotations are combined with time reversal. The
    /// magnetic moment u, v, w follows the coordinates:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> for op in MagneticPointGroup("4'").standard_setting().operations():
    /// ...     print(op, op.has_time_reversal())
    /// x,y,z [u,v,w] False
    /// -x,-y,z [-u,-v,w] False
    /// -y,x,z [v,-u,-w] True
    /// y,-x,z [-v,u,-w] True
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.operations()))
    }

    /// Operations that generate the group: the others are products of them.
    ///
    /// Returns
    /// -------
    /// list of SymOp
    ///     The generators, in a centred group with the centring translation. The identity and the
    ///     translations along the basis vectors are left out.
    ///
    /// See Also
    /// --------
    /// Setting.operations : All operations of the group.
    /// Setting.cartesian_generators : The generators of a point group in Cartesian coordinates.
    ///
    /// Notes
    /// -----
    /// Each enlarges the group of those before it, and `operations` lists the elements as they
    /// arise. A centring translation stands first here but is applied last: the operations with it
    /// are the second half of the list. A magnetic point group has the generators of its family
    /// group, each with or without time reversal, and a grey one time reversal itself, 1′, as the
    /// last.
    ///
    /// Examples
    /// --------
    /// Four operations generate the 16 of the class ``4/mmm``: a twofold and a fourfold rotation
    /// about c, a twofold rotation about b and the inversion:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4/mmm").standard_setting()
    /// >>> [str(op) for op in setting.generators()]
    /// ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
    /// >>> len(setting.operations())
    /// 16
    ///
    /// The centring translation of the plane group ``c2mm`` stands first:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(op) for op in PlaneGroup("c2mm").standard_setting().generators()]
    /// ['x+1/2,y+1/2', '-x,-y', '-x,y']
    fn generators<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.generators()))
    }

    /// The change of coordinates from the standard setting of the group to this one, exact.
    ///
    /// Returns
    /// -------
    /// CoordinateChange
    ///     The change (P, p). The columns of its matrix P are the basis vectors of this setting in
    ///     the basis of the standard one, (a′, b′, c′) = (a, b, c)·P; the origin stays where it is.
    ///     For the standard setting it is the identity.
    ///
    /// See Also
    /// --------
    /// SymOp.transformed : An operation in the coordinates after a change.
    ///
    /// Notes
    /// -----
    /// The operations of the standard setting changed by it (`SymOp.transformed`) are those of this
    /// setting, for some settings in another order.
    ///
    /// Guide: <https://manganite.github.io/symcrys/settings.html#the-change-from-the-standard-setting>.
    ///
    /// Examples
    /// --------
    /// The setting ``312`` of the class ``32`` has the axes a′ = a − b, b′ = a + 2b and c′ = c,
    /// those of the triple hexagonal cell H₁:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> change = CrystalClass("32").setting(2).change_from_standard()
    /// >>> str(change)
    /// 'a-b,a+2b,c;0,0,0'
    ///
    /// The matrix P, whose columns are the new basis vectors, holds fractions, here all integers:
    ///
    /// >>> print(change.linear_part().astype(int))
    /// [[ 1  1  0]
    ///  [-1  2  0]
    ///  [ 0  0  1]]
    ///
    /// The change to the standard setting is the identity:
    ///
    /// >>> str(CrystalClass("mmm").standard_setting().change_from_standard())
    /// 'a,b,c;0,0,0'
    fn change_from_standard<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "change_from_standard", every, |s, K, N| {
            CoordinateChange::result(py, *s.change_from_standard::<N>())
        })
    }

    /// What each operation of the setting is, in the order of `operations`.
    ///
    /// - An operation of a **point group** is described by the data of its Seitz symbol: kind, n,
    ///   axis and sense.
    /// - An operation of a **group with translations** is described by the same data and by the
    ///   location of its symmetry element and its glide vector.
    ///
    /// Returns
    /// -------
    /// list of OperationDescription or list of AffineOperationDescription
    ///     The descriptions, of the first type for a point group and of the second for a group with
    ///     translations. ``str()`` of an `OperationDescription` writes the Seitz symbol.
    ///
    /// See Also
    /// --------
    /// Setting.symmetry_elements : The points, lines and planes of these operations.
    ///
    /// Examples
    /// --------
    /// The operations of the class ``32``: the identity, two threefold rotations about c and three
    /// twofold rotations about axes normal to it:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("32").standard_setting()
    /// >>> descriptions = setting.describe_operations()
    /// >>> for op, description in zip(setting.operations(), descriptions):
    /// ...     print(op, "is", description)
    /// x,y,z is 1
    /// -y,x-y,z is 3+_001
    /// -x+y,-x,z is 3-_001
    /// y,x,-z is 2_110
    /// x-y,-y,-z is 2_100
    /// -x,-x+y,-z is 2_010
    ///
    /// The operations of the plane group ``p2mg`` after the identity, each with the location of its
    /// symmetry element:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p2mg = PlaneGroup("p2mg").standard_setting()
    /// >>> for description in p2mg.describe_operations()[1:]:
    /// ...     print(description.kind, "at", description.location)
    /// rotation at 0,0
    /// reflection at 1/4,y
    /// glide reflection at x,0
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
    /// The positions are those of the axes of the setting: the twofold axes of ``321`` lie along
    /// the second set of hexagonal axes, those of ``312`` along the third.
    ///
    /// Returns
    /// -------
    /// list of SymbolPosition
    ///     Each with its number, counted from 1, its entry of the symbol, or `None` where there is
    ///     no symmetry, and its directions. A triclinic class, and in the plane the groups ``1``
    ///     and ``2``, have no positions.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.full_symbol : The symbol itself.
    ///
    /// Notes
    /// -----
    /// In the plane the positions are those after the rotation point; a point group of the line has
    /// one, the direction ``[1]`` of the line. In a magnetic point group the entries carry the
    /// primes of time reversal, ``4'/m``, and a grey group has the entries of its class, without
    /// its ``1'``; the elements are those of the operations with and without time reversal alike.
    ///
    /// Examples
    /// --------
    /// The positions of ``4/m 2/m 2/m``, each with its symmetry directions:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> positions = CrystalClass("4/mmm").standard_setting().symbol_positions()
    /// >>> for p in positions:
    /// ...     directions = [str(d.direction()) for d in p.directions]
    /// ...     print(p.position, p.symbol, directions)
    /// 1 4/m ['[001]']
    /// 2 2/m ['[100]', '[010]']
    /// 3 2/m ['[1-10]', '[110]']
    ///
    /// The elements along [001], the direction of the first position, are a fourfold axis and a
    /// mirror plane normal to it:
    ///
    /// >>> along_c = positions[0].directions[0]
    /// >>> along_c.rotation(), along_c.has_mirror()
    /// (4, True)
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
    /// A direction counts with its sense: the reflection normal to ``[001]`` maps it onto
    /// ``[00-1]``, and does not belong to its site symmetry. In a group with translations an
    /// operation belongs to the site symmetry of a point where it maps the point onto itself or
    /// onto a lattice translate; in a frieze group these are the translates along a.
    ///
    /// Parameters
    /// ----------
    /// x : Uvw, Hkl or array_like
    ///     A lattice direction or a face (an edge in the plane), of a point group only, or a point,
    ///     given by its coordinates in the basis of the setting. A point in exact coordinates,
    ///     `int` and `Fraction`, is decided exactly; one in floating point is first moved onto the
    ///     most special position within the tolerance.
    /// tolerance : float, optional
    ///     For a point in floating point only: the largest difference of a coordinate by which the
    ///     point is moved, above 0 and below 1/2 (`symcrys.tolerances.POINTS_TOLERANCE_BOUND`);
    ///     10⁻⁵ (`EPSILON`) where it is not given. A coordinate rounded to four places, 0.3333 for
    ///     1/3, needs a tolerance of 10⁻⁴.
    ///
    /// Returns
    /// -------
    /// SiteSymmetry
    ///     The site, the operations that leave it unchanged by their indices in `operations`, the
    ///     group they form, and the multiplicity.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For a direction that is the zero vector.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1/2.
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     Where a coordinate of the point moved onto its position is beyond the range of a
    ///     `float`.
    /// OverflowError
    ///     For an index, an integer or a part of a fraction of magnitude 2⁶³ or more, or, beside a
    ///     `float`, for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a site of another dimension or shape.
    /// TypeError
    ///     For a site of another type, a point that mixes `Fraction` and `float`, a direction or a
    ///     face asked of a group with translations, a tolerance that is no number, or one with a
    ///     site that is decided exactly.
    ///
    /// See Also
    /// --------
    /// Setting.orbit : The equivalent directions, faces or points.
    /// Setting.wyckoff_position : The Wyckoff position to which a point belongs.
    /// PointGroupMap.site_symmetry : The question of a direction or a face for a group with
    ///     translations.
    ///
    /// Notes
    /// -----
    /// A point in floating point is moved onto a rotation point rather than a mirror line through
    /// it, and of equally special positions onto the nearest.
    ///
    /// Time reversal moves neither a direction nor a point, so that an operation of a magnetic
    /// point group counts with or without it.
    ///
    /// Examples
    /// --------
    /// The cube face (100) of the class ``m-3m`` has the face symmetry ``4mm`` and is one of six
    /// equivalent faces:
    ///
    /// >>> from symcrys import Hkl, Uvw
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> cubic = CrystalClass("m-3m").standard_setting()
    /// >>> site = cubic.site_symmetry(Hkl(1, 0, 0))
    /// >>> str(site.point_group().key()), site.multiplicity
    /// ('4mm', 6)
    ///
    /// The direction [001] of the class ``4/mmm``. Half of its 16 operations reverse the direction;
    /// the others leave it unchanged and form the group ``4mm``. It is one of two equivalent
    /// directions:
    ///
    /// >>> tetragonal = CrystalClass("4/mmm").standard_setting()
    /// >>> site = tetragonal.site_symmetry(Uvw(0, 0, 1))
    /// >>> str(site.point_group().key()), len(site.operations), site.multiplicity
    /// ('4mm', 8, 2)
    ///
    /// An exact point: 1/2,0 of the plane group ``p4gm`` has the site symmetry ``2.mm`` and is one
    /// of two equivalent points in the cell, those of the Wyckoff position 2b. The site-symmetry
    /// group holds each operation with the lattice translation that brings the point back onto
    /// itself:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4gm = PlaneGroup("p4gm").standard_setting()
    /// >>> site = p4gm.site_symmetry([Fraction(1, 2), 0])
    /// >>> [str(op) for op in site.group]
    /// ['x,y', '-x+1,-y', 'y+1/2,x-1/2', '-y+1/2,-x+1/2']
    /// >>> site.multiplicity
    /// 2
    ///
    /// A point in floating point: the threefold rotation point 1/3,2/3 of ``p6mm``, rounded to four
    /// places. Within 10⁻⁵, where no tolerance is given, it lies on a mirror line only and is one
    /// of six equivalent points. Within 10⁻⁴ it is moved onto the rotation point, one of two:
    ///
    /// >>> p6mm = PlaneGroup("p6mm").standard_setting()
    /// >>> p6mm.site_symmetry([0.3333, 0.6667]).multiplicity
    /// 6
    /// >>> site = p6mm.site_symmetry([0.3333, 0.6667], tolerance=1e-4)
    /// >>> site.multiplicity, site.site
    /// (2, array([0.33333333, 0.66666667]))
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
    /// The faces of a crystal form are the orbit of one of them. In a group with translations the
    /// orbit of a point holds its images in one cell, with coordinates along the lattice in [0, 1).
    ///
    /// Parameters
    /// ----------
    /// x : Uvw, Hkl or array_like
    ///     A lattice direction or a face (an edge in the plane), of a point group only, or a point,
    ///     exact or in floating point, as `site_symmetry` takes it.
    /// tolerance : float, optional
    ///     For a point in floating point only: the largest difference of a coordinate by which the
    ///     point is first moved onto the most special position, above 0 and below 1/2, as in
    ///     `site_symmetry`; 10⁻⁵ (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// list of OrbitEntry
    ///     The given one first, the others in the order in which `operations` reach them, each with
    ///     the operations that map the given one onto it. Their number is the
    ///     `SiteSymmetry.multiplicity` of the site symmetry.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For a direction that is the zero vector.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1/2.
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     Where a coordinate of the point moved onto its position, or of an image in floating
    ///     point, is beyond the range of a `float`.
    /// OverflowError
    ///     For an index, an integer or a part of a fraction of magnitude 2⁶³ or more, given or in
    ///     an exact image, or, beside a `float`, for an `int` that no `float` holds exactly, such
    ///     as ``2**53 + 1``.
    /// ValueError
    ///     For a site of another dimension or shape.
    /// TypeError
    ///     For a site of another type, a point that mixes `Fraction` and `float`, a direction or a
    ///     face asked of a group with translations, a tolerance that is no number, or one with a
    ///     site that is decided exactly.
    ///
    /// See Also
    /// --------
    /// Setting.site_symmetry : The operations that leave the site unchanged.
    /// Setting.crystal_forms : The forms that the faces of each kind make.
    /// PointGroupMap.orbit : The orbit of a direction or a face for a group with translations.
    ///
    /// Examples
    /// --------
    /// The face (111) of the class ``m-3m`` is one of eight equivalent faces, those of the
    /// octahedron:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> orbit = CrystalClass("m-3m").standard_setting().orbit(Hkl(1, 1, 1))
    /// >>> print(*[str(entry.image) for entry in orbit])
    /// (111) (-1-11) (-11-1) (1-1-1) (11-1) (-1-1-1) (1-11) (-111)
    ///
    /// The faces of the tetragonal prism {100} of the class ``4mm``, each with the two operations
    /// that map (100) onto it:
    ///
    /// >>> setting = CrystalClass("4mm").standard_setting()
    /// >>> operations = setting.operations()
    /// >>> for entry in setting.orbit(Hkl(1, 0, 0)):
    /// ...     onto_it = [str(operations[k]) for k in entry.operations]
    /// ...     print(entry.image, "by", onto_it)
    /// (100) by ['x,y,z', 'x,-y,z']
    /// (-100) by ['-x,-y,z', '-x,y,z']
    /// (010) by ['-y,x,z', 'y,x,z']
    /// (0-10) by ['y,-x,z', '-y,-x,z']
    ///
    /// The point 1/4,3/4 of the plane group ``p4gm``, on a mirror line, is one of four equivalent
    /// points, those of the Wyckoff position 4c:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4gm = PlaneGroup("p4gm").standard_setting()
    /// >>> for entry in p4gm.orbit([Fraction(1, 4), Fraction(3, 4)]):
    /// ...     print(*entry.image)
    /// 1/4 3/4
    /// 3/4 1/4
    /// 1/4 1/4
    /// 3/4 3/4
    ///
    /// The orbit of a point in floating point, here on a line with a mirror point:
    ///
    /// >>> from symcrys.line_groups import LineGroup
    /// >>> pm = LineGroup("pm").standard_setting()
    /// >>> [entry.image.tolist() for entry in pm.orbit([0.2])]
    /// [[0.2], [0.8]]
    ///
    /// The threefold rotation point 1/3,2/3 of ``p6mm``, rounded to three places. Within 10⁻⁵,
    /// where no tolerance is given, it lies on a mirror line only and is one of six equivalent
    /// points; within 10⁻³ it is one of the two threefold rotation points:
    ///
    /// >>> p6mm = PlaneGroup("p6mm").standard_setting()
    /// >>> len(p6mm.orbit([0.333, 0.667]))
    /// 6
    /// >>> len(p6mm.orbit([0.333, 0.667], tolerance=1e-3))
    /// 2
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
    /// Parameters
    /// ----------
    /// x : array_like
    ///     The coordinates of the point in the basis of the setting: exact, `int` and `Fraction`,
    ///     or in floating point, as `site_symmetry` takes them. In floating point the position is
    ///     the most special one within the tolerance.
    /// tolerance : float, optional
    ///     For a point in floating point only: the largest difference of a coordinate from the
    ///     position, above 0 and below 1/2, as in `site_symmetry`; 10⁻⁵ (`EPSILON`) where it is not
    ///     given.
    ///
    /// Returns
    /// -------
    /// WyckoffPosition or MagneticWyckoffPosition
    ///     The position, of the second type for a magnetic point group.
    ///
    /// Raises
    /// ------
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1/2.
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     Where a coordinate of the point moved onto its position is beyond the range of a
    ///     `float`.
    /// OverflowError
    ///     For an integer or a part of a fraction of magnitude 2⁶³ or more, or, beside a `float`,
    ///     for an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a point of another dimension or shape.
    /// TypeError
    ///     For a direction or a face, a point of another type or one that mixes `Fraction` and
    ///     `float`, a tolerance that is no number, or one with an exact point.
    ///
    /// See Also
    /// --------
    /// Setting.wyckoff_positions : All positions of the group.
    /// Setting.wyckoff_distances : How far a point lies from every position.
    /// Setting.crystal_form : The position of a face is that of its crystal form.
    ///
    /// Examples
    /// --------
    /// The point 1/4,3/4 of the plane group ``p4gm`` lies on a mirror line, position 4c:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4gm = PlaneGroup("p4gm").standard_setting()
    /// >>> c = p4gm.wyckoff_position([Fraction(1, 4), Fraction(3, 4)])
    /// >>> c.multiplicity(), c.letter(), c.site_symmetry_symbol()
    /// (4, 'c', '..m')
    ///
    /// The point 0.25,0.751 in floating point, close to this line, is in the general position.
    /// Within a tolerance of 0.01 it belongs to the line:
    ///
    /// >>> p4gm.wyckoff_position([0.25, 0.751]).letter()
    /// 'd'
    /// >>> p4gm.wyckoff_position([0.25, 0.751], tolerance=0.01).letter()
    /// 'c'
    ///
    /// A point group has positions too. In ``m-3m`` the point x,x,0 lies on a twofold axis:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> cubic = CrystalClass("m-3m").standard_setting()
    /// >>> position = cubic.wyckoff_position([1, 1, 0])
    /// >>> position.letter(), position.site_symmetry_symbol()
    /// ('c', 'm.m2')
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
    /// A point group has positions too, such as the points on its axes and mirror planes.
    ///
    /// Returns
    /// -------
    /// list of WyckoffPosition or list of MagneticWyckoffPosition
    ///     Each with its letter, its multiplicity, its site symmetry and its coordinates. A
    ///     magnetic point group has the positions of its family group, each a
    ///     `MagneticWyckoffPosition` with the magnetic site symmetry and the magnetic moment
    ///     allowed there.
    ///
    /// See Also
    /// --------
    /// Setting.wyckoff_position : The position to which a given point belongs.
    /// Setting.wyckoff_distances : How far a point lies from every position.
    /// Setting.crystal_forms : The forms of the faces of a point group, by these positions.
    ///
    /// Notes
    /// -----
    /// The letters of the crystal classes, the plane point groups and the plane and frieze groups
    /// are those of the International Tables.
    ///
    /// In a point group the origin is a position of its own, the last, with the letter ``o``, where
    /// it is the only point that every operation leaves unchanged; in a polar group such as ``4mm``
    /// it lies on the axis, the position ``a``.
    ///
    /// Examples
    /// --------
    /// The Wyckoff positions of the plane group ``p4gm``, each with its site symmetry and its first
    /// point:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> for p in PlaneGroup("p4gm").standard_setting().wyckoff_positions():
    /// ...     name = f"{p.multiplicity()}{p.letter()}"
    /// ...     print(name, p.site_symmetry_symbol(), p.coordinates()[0])
    /// 8d 1 x,y
    /// 4c ..m x,x+1/2
    /// 2b 2.mm 1/2,0
    /// 2a 4.. 0,0
    ///
    /// The positions of the crystal class ``2/m``: any point, a point on the mirror plane, a point
    /// on the twofold axis, and the origin:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for p in CrystalClass("2/m").standard_setting().wyckoff_positions():
    /// ...     name = f"{p.multiplicity()}{p.letter()}"
    /// ...     print(name, p.site_symmetry_symbol(), p.coordinates()[0])
    /// 4c 1 x,y,z
    /// 2b m x,0,z
    /// 2a 2 0,y,0
    /// 1o 2/m 0,0,0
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
    /// edges of the cell, with coordinates along lattice translations taken modulo 1. With a basis
    /// of the lattice it is the Euclidean distance in the unit of the basis, to the point that is
    /// nearest there.
    ///
    /// Parameters
    /// ----------
    /// point : array_like
    ///     The coordinates of the point in the basis of the setting: exact, `int` and `Fraction`,
    ///     or in floating point.
    /// lattice_basis : LatticeBasis, optional
    ///     For a point in floating point only: the basis of the lattice, for the Euclidean
    ///     distance. The cell must have the symmetry of the group, a ⟂ b for a group with a mirror
    ///     line along a. The distance is measured per coordinate where it is not given.
    /// tolerance : float, optional
    ///     With a `lattice_basis` only: how closely the cell must have the symmetry of the group.
    ///     For each operation R in Cartesian coordinates the entries of ``|RᵀR − 1|`` must be below
    ///     it. Above 0 and below 1 (`symcrys.tolerances.METRIC_TENSORS_TOLERANCE_BOUND`); 10⁻⁵
    ///     (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// list of WyckoffDistance
    ///     One for each position: the position, its nearest point and the distance. The distance of
    ///     an exact point is exact, and that to the general position is 0.
    ///
    /// Raises
    /// ------
    /// MetricNotKeptError
    ///     For a basis whose cell does not have the symmetry of the group.
    /// InvalidInputError
    ///     For a tolerance without a `lattice_basis`.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// NotFiniteError
    ///     For a coordinate that is not finite.
    /// OutOfRangeError
    ///     For a distance or a coordinate beyond the range of a `float`, or a distance that is not
    ///     zero and rounds to zero.
    /// OverflowError
    ///     For an exact value that does not fit, or, beside a `float`, for an `int` that no `float`
    ///     holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a point of another dimension or shape, or a basis of another dimension.
    /// TypeError
    ///     For a setting of a magnetic point group, a point that is no array-like or mixes
    ///     `Fraction` and `float`, a basis that is no `LatticeBasis`, a tolerance that is no
    ///     number, or an exact point with a basis or a tolerance.
    ///
    /// See Also
    /// --------
    /// Setting.wyckoff_position : The position to which a point belongs.
    /// symcrys.lattices.CellParameters.lattice_basis : The basis of the cell of a crystal.
    ///
    /// Notes
    /// -----
    /// It is not asked of a magnetic point group: time reversal moves no point, and the distances
    /// are those of its family group.
    ///
    /// Examples
    /// --------
    /// The point 1/10,1/3 of the plane group ``p4gm`` misses the mirror line, position c, by 1/30
    /// in each coordinate:
    ///
    /// >>> from fractions import Fraction
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4gm = PlaneGroup("p4gm").standard_setting()
    /// >>> for d in p4gm.wyckoff_distances([Fraction(1, 10), Fraction(1, 3)]):
    /// ...     print(d.position.letter(), d.distance, "to", *d.point)
    /// d 0 to 1/10 1/3
    /// c 1/30 to 2/15 11/30
    /// b 1/6 to 0 1/2
    /// a 1/3 to 0 0
    ///
    /// The same point in floating point, in a square cell with an edge of 5 Å. The distances are
    /// now Euclidean, in Å:
    ///
    /// >>> from symcrys.lattices import LatticeBasis
    /// >>> basis = LatticeBasis([[5.0, 0.0], [0.0, 5.0]])
    /// >>> point = [0.1, 1 / 3]
    /// >>> for d in p4gm.wyckoff_distances(point, lattice_basis=basis):
    /// ...     print(d.position.letter(), round(d.distance, 3))
    /// d 0.0
    /// c 0.236
    /// b 0.972
    /// a 1.74
    ///
    /// A measured cell whose edges differ in the third decimal is square within a tolerance of
    /// 10⁻³. Without the tolerance it is refused with a `MetricNotKeptError`:
    ///
    /// >>> measured = LatticeBasis([[5.0, 0.0], [0.0, 5.001]])
    /// >>> distances = p4gm.wyckoff_distances(
    /// ...     point, lattice_basis=measured, tolerance=1e-3
    /// ... )
    /// >>> round(distances[1].distance, 3)
    /// 0.236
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
    /// centring, given as the one with its constants in [0, 1) along the lattice. In a point group
    /// all pass through the origin.
    ///
    /// Returns
    /// -------
    /// list of SymmetryElement
    ///     Points before lines and lines before planes, and among those of one dimension the axes
    ///     and points of higher order first. A magnetic point group has the elements of its family
    ///     group, each with or without time reversal; a grey one has each twice, first without and
    ///     then with it.
    ///
    /// See Also
    /// --------
    /// Setting.symmetry_elements_in : Every element that meets a box, such as the unit cell.
    /// Setting.describe_operations : What each operation is.
    ///
    /// Examples
    /// --------
    /// The elements of the crystal class ``2/m``: an inversion centre, a twofold axis along b and a
    /// mirror plane normal to it:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for e in CrystalClass("2/m").standard_setting().symmetry_elements():
    /// ...     print(e.kind, e.location)
    /// inversion centre 0,0,0
    /// rotation 0,y,0
    /// mirror x,0,z
    ///
    /// The plane group ``cm`` has mirror lines, and glide lines halfway between them:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> for e in PlaneGroup("cm").standard_setting().symmetry_elements():
    /// ...     print(e.kind, e.location)
    /// mirror 0,y
    /// glide 1/4,y
    fn symmetry_elements<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "symmetry_elements", every, |s, K, N| {
            SymmetryElement::list(py, s.symmetry_elements())
        })
    }

    /// The symmetry elements of a group with translations that meet a box, such as all those of the
    /// unit cell from 0,0 to 1,1.
    ///
    /// Every translate is an element of its own here. A line that crosses or touches the box is
    /// given as a line, not cut off at the boundary.
    ///
    /// Parameters
    /// ----------
    /// lower, upper : array_like of int and Fraction
    ///     The corners of the box, exact coordinates in the basis of the setting, no coordinate of
    ///     `lower` above that of `upper`. The boundary belongs to the box.
    ///
    /// Returns
    /// -------
    /// list of SymmetryElement
    ///     The elements in the order of `symmetry_elements`.
    ///
    /// Raises
    /// ------
    /// InvalidInputError
    ///     Where a coordinate of `lower` is above that of `upper`.
    /// SymmetryElementsExceededError
    ///     Where the box meets more than 10⁶ elements
    ///     (`symcrys.tolerances.SYMMETRY_ELEMENT_COUNT`).
    /// OverflowError
    ///     Where a coordinate does not fit.
    /// ValueError
    ///     For a corner of another dimension or shape.
    /// TypeError
    ///     For a setting of a point group, or a corner that is no array-like of `int` and
    ///     `Fraction`.
    ///
    /// See Also
    /// --------
    /// Setting.symmetry_elements : The elements of the group, once for all translates.
    ///
    /// Examples
    /// --------
    /// The rotation points of the plane group ``p4`` in the unit cell, its boundary included:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> p4 = PlaneGroup("p4").standard_setting()
    /// >>> for e in p4.symmetry_elements_in([0, 0], [1, 1]):
    /// ...     print(e.n, "at", e.location)
    /// 4 at 0,0
    /// 4 at 1,0
    /// 4 at 1/2,1/2
    /// 4 at 0,1
    /// 4 at 1,1
    /// 2 at 1/2,0
    /// 2 at 0,1/2
    /// 2 at 1,1/2
    /// 2 at 1/2,1
    ///
    /// The box need not be a cell. Around the origin, up to 1/4 in each direction, there is one:
    ///
    /// >>> from fractions import Fraction
    /// >>> quarter = Fraction(1, 4)
    /// >>> len(p4.symmetry_elements_in([-quarter, -quarter], [quarter, quarter]))
    /// 1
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
    /// Returns
    /// -------
    /// AsymmetricUnit
    ///     The region, given by inequalities in the coordinates of the conventional cell, and by
    ///     its vertices, edges and unbounded directions.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a point group.
    ///
    /// Examples
    /// --------
    /// The asymmetric unit of the plane group ``p2mm`` is a rectangle, 0 ≤ x ≤ 1/2, 0 ≤ y ≤ 1/2:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> unit = PlaneGroup("p2mm").standard_setting().asymmetric_unit()
    /// >>> for vertex in unit.vertices():
    /// ...     print(*vertex)
    /// 0 0
    /// 1/2 0
    /// 1/2 1/2
    /// 0 1/2
    ///
    /// That of the frieze group ``p2mm``, which has no translation along y, is the half-strip 0 ≤ x
    /// ≤ 1/2, 0 ≤ y, unbounded in the direction [01]:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> strip = FriezeGroup("p2mm").standard_setting().asymmetric_unit()
    /// >>> [direction.tolist() for direction in strip.directions()]
    /// [[0, 1]]
    fn asymmetric_unit<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "asymmetric_unit", affine, |s, K, N| {
            AsymmetricUnit::result(py, s.asymmetric_unit())
        })
    }

    /// The point group of a group with translations, in the setting whose operations are the linear
    /// parts of its `operations`, in their order.
    ///
    /// Returns
    /// -------
    /// Setting
    ///     A setting of a `PlanePointGroup`, or of a `LinePointGroup` for a line group.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a point group.
    ///
    /// See Also
    /// --------
    /// Setting.point_group_map : Which operation of the point group each operation has as its
    ///     linear part.
    /// AffineGroup.point_group : The point group of a caller's operations, with a change of basis.
    ///
    /// Examples
    /// --------
    /// The plane group ``p4gm`` has the point group ``4mm``, and ``p31m`` has ``3m`` in its setting
    /// 2, ``31m``:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> PlaneGroup("p4gm").standard_setting().point_group().symbol()
    /// '4mm'
    /// >>> PlaneGroup("p31m").standard_setting().point_group().symbol()
    /// '31m'
    ///
    /// The frieze group ``p1m1`` has ``m`` with the reflection −x, y; ``p11m`` and ``p11g`` have it
    /// in the setting ``11m``, with the reflection x, −y:
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> for symbol in ["p1m1", "p11m", "p11g"]:
    /// ...     m = FriezeGroup(symbol).standard_setting().point_group()
    /// ...     print(symbol, "has", m.symbol(), "with", m.operations()[1])
    /// p1m1 has m with -x,y
    /// p11m has 11m with x,-y
    /// p11g has 11m with x,-y
    fn point_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "point_group", affine, |s, K, N| {
            Setting::result(py, s.point_group())
        })
    }

    /// The crystal forms of a point group: for each kind of face the form that the group makes of
    /// it, with its type and its face symmetry; in the plane of edges, on the line of points.
    ///
    /// Returns
    /// -------
    /// list of CrystalForm
    ///     The forms by the letters of the Wyckoff positions, from the general one on. For each
    ///     position come its basic form, for faces with general indices, then its limiting forms,
    ///     the special shapes it takes at certain indices.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a magnetic point group or of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.crystal_form : The form that a given face makes.
    /// Setting.orbit : The faces of the form that a given face makes.
    /// Setting.wyckoff_positions : The positions whose letters the forms have.
    ///
    /// Notes
    /// -----
    /// In a cubic class the faces (hhl) give two forms, one for ``|h| < |l|``, then one for
    /// ``|h| > |l|``: both are basic forms in ``-43m`` and ``m-3m``, limiting forms in the other
    /// classes.
    ///
    /// Examples
    /// --------
    /// The forms of the class ``4mm``. The general faces (hkl) make a ditetragonal pyramid, those
    /// parallel to the fourfold axis, (hk0), its limiting form, a ditetragonal prism:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for form in CrystalClass("4mm").standard_setting().crystal_forms():
    /// ...     kind = "basic" if form.is_basic() else "limiting"
    /// ...     name = f"{form.multiplicity()}{form.letter()}"
    /// ...     print(name, f"({form.miller_indices()})", form.form_type(), kind)
    /// 8d (h,k,l) ditetragonal pyramid basic
    /// 8d (h,k,0) ditetragonal prism limiting
    /// 4c (h,0,l) tetragonal pyramid basic
    /// 4c (1,0,0) tetragonal prism limiting
    /// 4b (h,h,l) tetragonal pyramid basic
    /// 4b (1,1,0) tetragonal prism limiting
    /// 1a (0,0,1) pedion basic
    fn crystal_forms<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "crystal_forms", plain_point, |s, K, N| list(
            py,
            s.crystal_forms().iter(),
            |f| CrystalForm::result(py, f)
        ))
    }

    /// The crystal form that a face makes: the one of ``crystal_forms()`` whose faces are those
    /// equivalent to it; in the plane of an edge, on the line of a point.
    ///
    /// Parameters
    /// ----------
    /// face : Hkl
    ///     The face, in the plane the edge, on the line the point, by its Miller indices. They need
    ///     not be coprime.
    ///
    /// Returns
    /// -------
    /// CrystalForm
    ///     The form of these very indices, a limiting form where the face makes one.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For another argument than an ``Hkl``, and for a setting of a magnetic point group or of a
    ///     group with translations.
    /// ValueError
    ///     For a face of another dimension.
    /// ZeroVectorError
    ///     For a face whose indices are all zero.
    /// OverflowError
    ///     For an index of −2⁶³.
    ///
    /// See Also
    /// --------
    /// Setting.crystal_forms : All forms of the group.
    /// Setting.orbit : The faces of the form.
    /// Setting.site_symmetry : The operations that leave the face itself unchanged.
    ///
    /// Notes
    /// -----
    /// The face need not be the one that ``miller_indices()`` of the form writes, only equivalent to
    /// it for some values of the letters. ``face_symmetry_operations()`` of the form are those of the
    /// written face; ``site_symmetry(face)`` gives those of the face asked. The form gives the letter
    /// of the Wyckoff position of the face as well.
    ///
    /// Examples
    /// --------
    /// In the class ``4mm`` the face (321) makes a ditetragonal pyramid, the face (210), parallel to
    /// the fourfold axis, a ditetragonal prism, a limiting form of the same position:
    ///
    /// >>> from symcrys import Hkl
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4mm").standard_setting()
    /// >>> for face in (Hkl(3, 2, 1), Hkl(2, 1, 0)):
    /// ...     form = setting.crystal_form(face)
    /// ...     print(face, form.letter(), form.form_type(), form.is_basic())
    /// (321) d ditetragonal pyramid True
    /// (210) d ditetragonal prism False
    #[pyo3(signature = (face))]
    fn crystal_form<'py>(
        &self,
        py: Python<'py>,
        face: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.crystal_form";
        on_setting!(&self.0, "crystal_form", plain_point, |s, K, N| {
            let hkl =
                Hkl::of_dimension::<N>(face, Place::argument(OPERATION, "face"), THE_SETTING)?;
            CrystalForm::result(py, s.crystal_form(hkl).of(OPERATION)?)
        })
    }

    /// The polar axes of a point group in this setting: the axes of its rotations whose two senses
    /// are not equivalent.
    ///
    /// Returns
    /// -------
    /// list of Uvw
    ///     The axes, equivalent to each other, each in the sense that an operation carries the first
    ///     one onto. The list is empty for a group without a polar axis, and in the plane and on a
    ///     line, where no rotation has an axis.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.nonpolar_directions : The directions whose two senses are equivalent.
    ///
    /// Notes
    /// -----
    /// A direction can be polar without being an axis: every direction is that is not among the
    /// nonpolar ones, so that the classes ``1`` and ``m`` have polar directions but no polar axis.
    /// A magnetic point group has the polar axes of its crystal class: the two senses are compared
    /// as directions, which time reversal leaves as they are.
    ///
    /// Examples
    /// --------
    /// The twofold axes of quartz, class ``32``, are polar, its threefold axis is not:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> [str(axis) for axis in quartz.polar_axes()]
    /// ['[100]', '[010]', '[-1-10]']
    fn polar_axes<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "polar_axes", point, |s, K, N| list(
            py,
            s.polar_axes(),
            |axis| Uvw::result(py, axis)
        ))
    }

    /// The nonpolar directions of a point group in this setting: those that an operation carries
    /// onto their opposites.
    ///
    /// Returns
    /// -------
    /// list of list of SymbolicDirection
    ///     The sets of nonpolar directions, equivalent ones in one list, in the order of the symmetry
    ///     directions to which they belong. A set is a plane of directions, such as those normal to
    ///     a twofold axis, or one direction, the normal of a mirror plane or the axis of a
    ///     rotoinversion that lies in no such plane. There is no set where every direction is
    ///     polar.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.polar_axes : The axes whose two senses are not equivalent.
    ///
    /// Notes
    /// -----
    /// Every other direction is polar. Where the group holds the inversion every direction is
    /// nonpolar, ``[u,v,w]``. A magnetic point group has the nonpolar directions of its crystal
    /// class.
    ///
    /// Examples
    /// --------
    /// In quartz the directions normal to a twofold axis are nonpolar, and so is [001], which lies in
    /// each of the three planes:
    ///
    /// >>> from symcrys import Uvw
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> [planes] = quartz.nonpolar_directions()
    /// >>> [str(plane) for plane in planes]
    /// ['[u,2u,w]', '[2u,u,w]', '[u,-u,w]']
    /// >>> all(plane.contains(Uvw(0, 0, 1)) for plane in planes)
    /// True
    fn nonpolar_directions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "nonpolar_directions", point, |s, K, N| list(
            py,
            s.nonpolar_directions(),
            |sets| list(py, sets, |set| SymbolicDirection::result(py, set))
        ))
    }

    /// The unique axis of a setting of a monoclinic group, the one along the twofold axis or normal
    /// to the mirror plane; `None` for every other group.
    ///
    /// Returns
    /// -------
    /// UniqueAxis or None
    ///     The axis a, b or c, or `None` for a group that is not monoclinic.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of another family than the crystal classes and the magnetic point groups.
    ///
    /// See Also
    /// --------
    /// Setting.axes : The axes of a trigonal or hexagonal setting.
    ///
    /// Examples
    /// --------
    /// The three settings of the class ``2``, the first with unique axis b, the standard one:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for setting in CrystalClass("2").settings():
    /// ...     print(setting.full_symbol(), "has the axis", setting.unique_axis())
    /// 1 2 1 has the axis b
    /// 1 1 2 has the axis c
    /// 2 1 1 has the axis a
    fn unique_axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(&self.0, "unique_axis", axes_query, |s, K, N| s
            .unique_axis()
            .map(|a| a.object(py))
            .transpose())
    }

    /// The axes of a setting of a trigonal or hexagonal group, hexagonal or rhombohedral; `None`
    /// for every other group.
    ///
    /// Returns
    /// -------
    /// AxialSystem or None
    ///     The axes, or `None` for a group that is neither trigonal nor hexagonal.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of another family than the crystal classes and the magnetic point groups.
    ///
    /// See Also
    /// --------
    /// Setting.unique_axis : The unique axis of a monoclinic setting.
    ///
    /// Examples
    /// --------
    /// The settings of the trigonal class ``-3m``, two on hexagonal axes and one on rhombohedral
    /// axes:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for setting in CrystalClass("-3m").settings():
    /// ...     print(setting.symbol(), "on", setting.axes())
    /// -3m1 on hexagonal axes
    /// -31m on hexagonal axes
    /// -3m on rhombohedral axes
    ///
    /// A cubic group has neither:
    ///
    /// >>> print(CrystalClass("m-3m").standard_setting().axes())
    /// None
    fn axes<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(&self.0, "axes", axes_query, |s, K, N| s
            .axes()
            .map(|a| a.object(py))
            .transpose())
    }

    /// The basis vectors of the setting in the frame of its `cartesian_operations`, the columns of
    /// a matrix B, so that R = B·W·B⁻¹ for the matrix W of an operation.
    ///
    /// Returns
    /// -------
    /// LatticeBasis
    ///     The basis, `LatticeBasis.basis` its matrix B. The vectors have the length 1. Those of
    ///     rhombohedral axes have the length 2/3: they are the edges of the obverse cell of a
    ///     hexagonal cell with edges 1, (2a + b + c)/3, (−a + b + c)/3 and (−a − 2b + c)/3.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// symcrys.lattices.CellParameters.lattice_basis : The basis of the cell of a crystal.
    /// Setting.cartesian_operations : The operations in this frame, and how the axes lie in it.
    ///
    /// Notes
    /// -----
    /// It is not the cell of a crystal, which `CellParameters.lattice_basis` gives.
    ///
    /// Examples
    /// --------
    /// The hexagonal axes of the class ``32``. The columns are a, b and c: a lies along x, and b at
    /// 120° from it:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("32").standard_setting()
    /// >>> b = setting.lattice_basis().basis()
    /// >>> print(b.round(3))
    /// [[ 1.    -0.5    0.   ]
    ///  [ 0.     0.866  0.   ]
    ///  [ 0.     0.     1.   ]]
    ///
    /// The matrix R = B·W·B⁻¹ of the threefold rotation is the one that `cartesian_operations`
    /// gives:
    ///
    /// >>> import numpy as np
    /// >>> w = setting.operations()[1].linear_part()
    /// >>> r = setting.cartesian_operations()[1].matrix()
    /// >>> np.allclose(b @ w @ np.linalg.inv(b), r)
    /// True
    fn lattice_basis<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "lattice_basis", point, |s, K, N| {
            LatticeBasis::result(py, s.lattice_basis())
        })
    }

    /// What the point group in this setting fixes of the parameters of its conventional cell, and
    /// what is left to be determined.
    ///
    /// Returns
    /// -------
    /// CellRestrictions
    ///     The parameters to be determined, the equal ones and the fixed angles. A magnetic point
    ///     group has the restrictions of its family group.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// Examples
    /// --------
    /// A tetragonal crystal has two parameters to be determined, a and c; b is equal to a, and the
    /// angles are fixed:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> setting = CrystalClass("4mm").standard_setting()
    /// >>> restrictions = setting.cell_restrictions()
    /// >>> [str(p) for p in restrictions.parameters]
    /// ['a', 'c']
    /// >>> [[str(p) for p in equal] for equal in restrictions.equal_parameters]
    /// [['a', 'b']]
    /// >>> [(str(angle), degrees) for angle, degrees in restrictions.fixed_angles]
    /// [('α', 90.0), ('β', 90.0), ('γ', 90.0)]
    ///
    /// The class ``-3m`` on rhombohedral axes leaves the edge a and the angle α:
    ///
    /// >>> restrictions = CrystalClass("-3m").setting(3).cell_restrictions()
    /// >>> [str(p) for p in restrictions.parameters]
    /// ['a', 'α']
    fn cell_restrictions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cell_restrictions", point, |s, K, N| Ok(
            Bound::new(py, CellRestrictions(s.cell_restrictions()))?.into_any()
        ))
    }

    /// The operations of the setting as orthogonal matrices in Cartesian coordinates, in the order
    /// of `operations`, with their time reversal.
    ///
    /// Returns
    /// -------
    /// list of CartesianOp
    ///     The operations, `CartesianOp.matrix` the matrix of one.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.operations : The operations in the basis of the setting.
    /// Setting.lattice_basis : The basis of the setting in this frame.
    /// Setting.cartesian_group : The same operations as a group to be asked.
    ///
    /// Notes
    /// -----
    /// The axes of the frame are x ∥ a, y ∥ b and z ∥ c; for hexagonal axes b lies at 120° from a
    /// in the plane of x and y, and for rhombohedral axes the frame is that of the obverse
    /// hexagonal cell, with the threefold axis along z. For a monoclinic or triclinic class, whose
    /// operations are the same whatever its free angles are, a, b and c are taken along x, y and z.
    ///
    /// Guide: <https://manganite.github.io/symcrys/operations.html#the-cartesian-frame-of-a-setting>.
    ///
    /// Examples
    /// --------
    /// The threefold rotation of the plane point group ``3``. On its hexagonal axes the matrix
    /// holds integers, in Cartesian coordinates it is the rotation by 120°:
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> setting = PlanePointGroup("3").standard_setting()
    /// >>> setting.operations()[1].linear_part()
    /// array([[ 0, -1],
    ///        [ 1, -1]])
    /// >>> setting.cartesian_operations()[1].matrix()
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
    /// Returns
    /// -------
    /// list of CartesianOp
    ///     The generators, each one of the `cartesian_operations`, in the frame of these.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.generators : The generators in the basis of the setting.
    /// Setting.cartesian_operations : All operations in Cartesian coordinates, and their frame.
    ///
    /// Examples
    /// --------
    /// The class ``2`` has one generator, the twofold rotation about b, the y axis of the frame:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> for op in CrystalClass("2").standard_setting().cartesian_generators():
    /// ...     print(op.matrix())
    /// [[-1.  0.  0.]
    ///  [ 0.  1.  0.]
    ///  [ 0.  0. -1.]]
    fn cartesian_generators<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cartesian_generators", point, |s, K, N| {
            CartesianOp::list(py, s.cartesian_generators::<N, <K as Reverses>::Reversal>())
        })
    }

    /// The Cartesian group of the setting: its operations as orthogonal matrices, in the order of
    /// `operations`, as a group to be asked about directions in Cartesian coordinates.
    ///
    /// Returns
    /// -------
    /// CartesianGroup
    ///     The group. It gives the site symmetry and the orbit of a Cartesian direction within a
    ///     tolerance (`CartesianGroup.site_symmetry`), with the indices of the operations of the
    ///     setting. As these are exact, every tolerance of a direction, above 0 and below 1, is
    ///     accepted.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group with translations.
    ///
    /// See Also
    /// --------
    /// Setting.cartesian_operations : How the axes of the setting lie in the Cartesian frame.
    /// Setting.site_symmetry : The site symmetry of a lattice direction, exact.
    ///
    /// Examples
    /// --------
    /// A direction measured in the laboratory, almost along c of a crystal of the class ``mmm``.
    /// Within 10⁻⁵, the tolerance where none is given, it lies on the twofold axis and is one of
    /// two equivalent directions, the other its opposite:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> group = CrystalClass("mmm").standard_setting().cartesian_group()
    /// >>> site = group.site_symmetry([1e-6, 0.0, 1.0])
    /// >>> str(site.point_group().key()), site.multiplicity
    /// ('mm2', 2)
    ///
    /// A less exact one is in the general position. With a wider tolerance it lies on the axis too:
    ///
    /// >>> group.site_symmetry([0.001, 0.002, 1.0]).multiplicity
    /// 8
    /// >>> group.site_symmetry([0.001, 0.002, 1.0], tolerance=0.01).multiplicity
    /// 2
    fn cartesian_group<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cartesian_group", point, |s, K, N| {
            CartesianGroup::of_setting(py, s.cartesian_group::<N, <K as Reverses>::Reversal>())
        })
    }

    /// The Wyckoff position of a direction in Cartesian coordinates, such as the normal of a
    /// surface: that of the points on the direction, seen from the origin.
    ///
    /// Parameters
    /// ----------
    /// direction : array_like of float or int
    ///     The direction in the frame of `cartesian_operations`, any vector but zero.
    /// tolerance : float, optional
    ///     The distance of the unit vector from an axis or a mirror plane within which it is set
    ///     onto it, above 0 and below 1; 10⁻⁵ (`EPSILON`) where it is not given.
    ///
    /// Returns
    /// -------
    /// WyckoffPosition or MagneticWyckoffPosition
    ///     The position, of the second type for a magnetic point group. The position ``o``, the
    ///     origin where it is a position of its own, is that of no direction.
    ///
    /// Raises
    /// ------
    /// ZeroVectorError
    ///     For the zero vector.
    /// InvalidToleranceError
    ///     For a tolerance that is not above 0 and below 1.
    /// NotFiniteError
    ///     For a component that is not finite.
    /// OverflowError
    ///     For an `int` that no `float` holds exactly, such as ``2**53 + 1``.
    /// ValueError
    ///     For a direction of another dimension or shape.
    /// TypeError
    ///     For a setting of a group with translations, a direction that is no array-like of `float`
    ///     and `int`, or a tolerance that is no number.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.site_symmetry : The site symmetry and the direction set onto its element.
    /// Setting.wyckoff_position : The position of a point by its coordinates in the basis.
    ///
    /// Notes
    /// -----
    /// The direction is set onto an axis or a plane as `CartesianGroup.site_symmetry` of the
    /// `cartesian_group` sets it, so that the two always agree. `wyckoff_position` compares each
    /// coordinate in the basis instead, so that near the tolerance its answer can be another for the
    /// same direction.
    ///
    /// Examples
    /// --------
    /// The normal of a polished surface of a cubic crystal, measured to about a tenth of a degree.
    /// Within 0.002 it lies in a mirror plane, and the faces equivalent to it are 24:
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> cubic = CrystalClass("m-3m").standard_setting()
    /// >>> normal = [0.3905, 0.6502, 0.6517]
    /// >>> cubic.cartesian_wyckoff_position(normal).site_symmetry_symbol()
    /// '1'
    /// >>> position = cubic.cartesian_wyckoff_position(normal, tolerance=0.002)
    /// >>> position.site_symmetry_symbol(), position.multiplicity()
    /// ('..m', 24)
    #[pyo3(signature = (direction, *, tolerance = Keyword::default()))]
    fn cartesian_wyckoff_position<'py>(
        &self,
        py: Python<'py>,
        direction: &Bound<'_, PyAny>,
        tolerance: Keyword<'_>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.cartesian_wyckoff_position";
        let tolerance = tolerance_of(tolerance, OPERATION)?;
        let place = Place::argument(OPERATION, "direction");
        let direction = VectorInput::read(direction, place, Takes::Real)?;
        on_setting!(&self.0, "cartesian_wyckoff_position", point, |s, K, N| {
            let v = direction.vector::<f64, N>(THE_SETTING)?;
            match tolerance {
                None => s.cartesian_wyckoff_position::<N, <K as Reverses>::Reversal>(v),
                Some(t) => Tolerance::try_from(t).and_then(|t| {
                    s.cartesian_wyckoff_position_with::<N, <K as Reverses>::Reversal>(v, t)
                }),
            }
            .of(OPERATION)?
            .object(py)
        })
    }

    /// The map of the operations onto the point group, (W, w) ↦ W: the operations of the point
    /// group, and which of them each of the `operations` has as its linear part.
    ///
    /// Returns
    /// -------
    /// PointGroupMap
    ///     The map. It also answers for the group with translations what is asked of directions and
    ///     faces.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a point group.
    ///
    /// See Also
    /// --------
    /// Setting.point_group : The point group as a setting.
    ///
    /// Examples
    /// --------
    /// In the centred plane group ``c2mm`` two operations, which differ by the centring
    /// translation, have the same linear part:
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> c2mm = PlaneGroup("c2mm").standard_setting()
    /// >>> point_group = c2mm.point_group_map()
    /// >>> for op, k in zip(c2mm.operations(), point_group.correspondence()):
    /// ...     print(op, "onto", point_group.operations()[k])
    /// x,y onto x,y
    /// -x,-y onto -x,-y
    /// -x,y onto -x,y
    /// x,-y onto x,-y
    /// x+1/2,y+1/2 onto x,y
    /// -x+1/2,-y+1/2 onto -x,-y
    /// -x+1/2,y+1/2 onto -x,y
    /// x+1/2,-y+1/2 onto x,-y
    ///
    /// The map asked of a face, in the plane an edge: (10) is one of two equivalent edges:
    ///
    /// >>> from symcrys import Hkl
    /// >>> [str(entry.image) for entry in point_group.orbit(Hkl(1, 0))]
    /// ['(10)', '(-10)']
    fn point_group_map<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "point_group_map", affine, |s, K, N| {
            PointGroupMap::of_setting(py, s.point_group_map::<N>())
        })
    }

    /// The family group F of the magnetic group, time reversal dropped from its operations, and
    /// which of its operations each operation of the magnetic group becomes.
    ///
    /// Returns
    /// -------
    /// FamilyGroupMap
    ///     The setting of the family group and the correspondence of the operations.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group without time reversal.
    ///
    /// See Also
    /// --------
    /// Setting.unitary_subgroup : The subgroup of the operations without time reversal.
    ///
    /// Examples
    /// --------
    /// The family group of the magnetic point group ``4'/mmm'``, in which half of the operations
    /// are combined with time reversal, is the crystal class ``4/mmm``:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> setting = MagneticPointGroup("4'/mmm'").standard_setting()
    /// >>> setting.family_group_map().setting().symbol()
    /// '4/mmm'
    ///
    /// In the grey group ``41'`` two operations, without and with time reversal, become the same
    /// one of ``4``:
    ///
    /// >>> grey = MagneticPointGroup("41'").standard_setting().family_group_map()
    /// >>> grey.setting().symbol(), grey.correspondence()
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
    /// Returns
    /// -------
    /// Identified
    ///     The `CrystalClass` of the subgroup, its setting on these axes, if there is one, and the
    ///     change of basis.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group without time reversal.
    ///
    /// See Also
    /// --------
    /// Setting.family_group_map : The group with time reversal dropped from all operations.
    ///
    /// Notes
    /// -----
    /// Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup>.
    ///
    /// Examples
    /// --------
    /// Antiferromagnetic Cr₂O₃ has the magnetic point group ``-3'm'``. The operations without time
    /// reversal form the crystal class ``32``:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> cr2o3 = MagneticPointGroup("-3'm'").standard_setting()
    /// >>> subgroup = cr2o3.unitary_subgroup()
    /// >>> str(subgroup.key())
    /// '32'
    ///
    /// The subgroup of ``m'm'm``, the group of a ferromagnet with its moment along c, is ``2/m``
    /// with the twofold axis along c. The change leads from the standard axes of ``2/m``, with
    /// unique axis b, to these axes, whose c is that b:
    ///
    /// >>> from symcrys import Setting
    /// >>> subgroup = Setting(MagneticPointGroup, "m'm'm").unitary_subgroup()
    /// >>> str(subgroup.key()), str(subgroup.change_from_standard())
    /// ('2/m', 'c,a,b;0,0,0')
    fn unitary_subgroup<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "unitary_subgroup", magnetic, |s, K, N| {
            Identified::result(py, s.unitary_subgroup().clone())
        })
    }

    /// The form of a property tensor under a crystal class or a magnetic point group in this
    /// setting: which components vanish, which are equal or related, and which are independent.
    ///
    /// The components refer to the Cartesian frame of `cartesian_operations`.
    ///
    /// Parameters
    /// ----------
    /// spec : TensorSpec or MagneticTensorSpec
    ///     The kind of the tensor: a `TensorSpec` for a crystal class, a `MagneticTensorSpec` for a
    ///     magnetic point group, which tells whether the tensor is time-even or time-odd. A named
    ///     property gives its own, `TensorProperty.spec` and `MagneticTensorProperty.spec`.
    ///
    /// Returns
    /// -------
    /// TensorForm
    ///     The independent components and how the others follow from them.
    ///
    /// Raises
    /// ------
    /// TypeError
    ///     For a setting of a group of the plane, of the line or with translations, for a
    ///     specification of the other kind, or for a value that is none.
    ///
    /// See Also
    /// --------
    /// CartesianGroup.tensor_form : The form under a group of Cartesian operations.
    /// symcrys.crystal_classes.CrystalClass.allowed_properties : The properties that a class
    ///     allows.
    ///
    /// Notes
    /// -----
    /// A time-odd tensor changes sign under an operation with time reversal.
    ///
    /// Examples
    /// --------
    /// The piezoelectric tensor of quartz, class ``32``, has two independent components, d_xxx and
    /// d_xyz. In Voigt's notation they are d₁₁ = d_xxx and d₁₄ = 2 d_xyz:
    ///
    /// >>> from symcrys import TensorProperty
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> quartz = CrystalClass("32").standard_setting()
    /// >>> form = quartz.tensor_form(TensorProperty.Piezoelectric.spec())
    /// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
    /// ['xxx', 'xyz']
    ///
    /// The spontaneous polarization of a crystal of the class ``4mm``, such as tetragonal BaTiO₃,
    /// lies along z, the fourfold axis. The basis holds a row for each independent component, here
    /// the one:
    ///
    /// >>> batio3 = CrystalClass("4mm").standard_setting()
    /// >>> batio3.tensor_form(TensorProperty.Pyroelectric.spec()).basis()
    /// array([[0., 0., 1.]])
    ///
    /// A tensor by its rank, kind and intrinsic symmetry: a symmetric tensor of rank 2, such as the
    /// permittivity, has two independent components in this class:
    ///
    /// >>> from symcrys import IntrinsicSymmetry, TensorSpec
    /// >>> from symcrys import TensorKind, TensorRank
    /// >>> symmetric = IntrinsicSymmetry.SymmetricFirstPair
    /// >>> permittivity = TensorSpec(TensorRank.Two, TensorKind.Polar, symmetric)
    /// >>> form = batio3.tensor_form(permittivity)
    /// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
    /// ['xx', 'zz']
    ///
    /// A magnetic point group: the linear magnetoelectric effect of antiferromagnetic Cr₂O₃, group
    /// ``-3'm'``, has the independent components α_xx and α_zz:
    ///
    /// >>> from symcrys import MagneticTensorProperty
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> cr2o3 = MagneticPointGroup("-3'm'").standard_setting()
    /// >>> form = cr2o3.tensor_form(MagneticTensorProperty.Magnetoelectric.spec())
    /// >>> ["".join("xyz"[i] for i in indices) for indices in form.parameters()]
    /// ['xx', 'zz']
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
/// See Also
/// --------
/// Setting.unitary_subgroup : The subgroup of the operations without time reversal.
/// symcrys.magnetic_point_groups.MagneticPointGroup.crystal_class : The key of the family group
///     alone.
///
/// Notes
/// -----
/// For annotations the class is generic over the class of the keys of the family group:
/// ``FamilyGroupMap[CrystalClass]``.
///
/// Guide: <https://manganite.github.io/symcrys/magnetic-point-groups.html#the-family-group-and-the-unitary-subgroup>.
/// Conventions: <https://manganite.github.io/symcrys/conventions.html#magnetic-groups>.
///
/// Examples
/// --------
/// The family group of ``4'`` is ``4``. Each operation, here the identity, the twofold and the two
/// fourfold rotations, becomes the same one without time reversal:
///
/// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
/// >>> setting = MagneticPointGroup("4'").standard_setting()
/// >>> family = setting.family_group_map()
/// >>> family.setting().symbol()
/// '4'
/// >>> without = family.setting().operations()
/// >>> for op, k in zip(setting.operations(), family.correspondence()):
/// ...     print(op, "becomes", without[k])
/// x,y,z [u,v,w] becomes x,y,z
/// -x,-y,z [-u,-v,w] becomes -x,-y,z
/// -y,x,z [v,-u,-w] becomes -y,x,z
/// y,-x,z [-v,u,-w] becomes y,-x,z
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
    /// Returns
    /// -------
    /// Setting
    ///     The setting of a `CrystalClass`, not always the standard one.
    ///
    /// Examples
    /// --------
    /// The magnetic point group ``m'm2'`` has its twofold axis along c, and so has its family group, in
    /// the standard setting of ``mm2``. In the setting ``2'm'm`` the axis lies along a:
    ///
    /// >>> from symcrys import Setting
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> for symbol in ("m'm2'", "2'm'm"):
    /// ...     setting = Setting(MagneticPointGroup, symbol)
    /// ...     print(symbol, "has", setting.family_group_map().setting().symbol())
    /// m'm2' has mm2
    /// 2'm'm has 2mm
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
    /// Returns
    /// -------
    /// list of int
    ///     The indices in the list `Setting.operations` of the family group.
    ///
    /// Examples
    /// --------
    /// The grey group ``-11'`` holds the identity and the inversion, then both with time reversal:
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> grey = MagneticPointGroup("-11'").standard_setting()
    /// >>> grey.family_group_map().correspondence()
    /// [0, 1, 0, 1]
    ///
    /// In the black-and-white group ``-1'`` the inversion is combined with time reversal. Its two
    /// operations become the two different ones of ``-1``, the identity and the inversion:
    ///
    /// >>> black_white = MagneticPointGroup("-1'").standard_setting()
    /// >>> black_white.family_group_map().correspondence()
    /// [0, 1]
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

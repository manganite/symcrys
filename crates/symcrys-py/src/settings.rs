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
        "Setting.{method}: the package answers it for the settings of {names}, not of {}",
        setting.family()
    ))
}

/// The refusal of the method `method` asked of a lattice direction or a face, an object of the
/// class `class`, for the setting `setting` of a group with translations: a `TypeError` that names
/// the families for which the package answers it.
fn direction_not_of_family(setting: AnySetting, method: &str, class: &str) -> Refusal {
    Refusal::Type(format!(
        "Setting.{method}: the package answers it of {} {class} for the settings of {}, not of {}",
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

/// A setting of a group of the catalogue: the group placed in a coordinate system, one of those
/// ITC prints, or for a grey group one of its class (ITC Vol. D eq. (1.5.2.1), p. 110), numbered
/// from 1, setting 1 the ITC standard setting. One class for every family, generic over its key: a
/// ``Setting[CrystalClass]`` is a setting of a crystal class. Made of the class of the family and
/// the crate's text of the setting, which ``str()`` writes; a method that the crate gives some
/// families only is typed on its receiver and raises `TypeError` for another. The crate's
/// ``Setting``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.Setting.html>.
///
/// The constructor gives the setting of the family `family`, the class of its keys (`CrystalClass`,
/// `PlaneGroup`, …), that the crate reads in the text `text`: the key, the short or the full symbol
/// of a setting, followed by a qualifier where the symbol names several (``2 (unique axis c)``,
/// ``-3m (rhombohedral axes)``); a symbol that several settings share, without a qualifier, is the
/// standard setting.
///
/// Raises `ParseError` for a text that is no setting of the family, followed by the families
/// in which the crate reads it where it reads it in others, `AmbiguousError` for a text that
/// names several settings none of which is the standard setting, and `TypeError` for a family
/// that is no class of a family with settings or a text that is no `str`.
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

    /// The key of the group, a member of the class of its family.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.standard_setting().key()
    /// <CrystalClass.MBar3M: 'm-3m'>
    fn key<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| s.key().object(py))
    }

    /// The number of the setting, counted from 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).number()
    /// 3
    fn number(&self) -> usize {
        every_setting!(&self.0, |s, K| s.number())
    }

    /// Whether this is the ITC standard setting, setting 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.standard_setting().is_standard()
    /// True
    fn is_standard(&self) -> bool {
        every_setting!(&self.0, |s, K| s.is_standard())
    }

    /// The short Hermann–Mauguin symbol of the setting, along the symmetry directions of its
    /// coordinate system (ITA 2016 § 2.1.3.4, pp. 151–152): ``-3m1``, ``31m``, ``pm``.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.standard_setting().symbol()
    /// '-3m1'
    fn symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.symbol())
    }

    /// The full Hermann–Mauguin symbol of the setting, its positions separated by single spaces
    /// (ITA 2016 § 2.1.3.4, pp. 151–152): ``-3 2/m 1``, ``1 2 1``, ``p 1 m 1``.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.standard_setting().full_symbol()
    /// '-3 2/m 1'
    fn full_symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.full_symbol())
    }

    /// The operations, in the basis of the conventional coordinate system of the setting: of a
    /// point group the matrices W in ITA's order of the general position (ITA 2016 Tables 3.2.3.1
    /// and 3.2.3.2), of a magnetic point group each with its time reversal, those of a grey group
    /// first without and then with it; of a group with translations the operations (W, w) of its
    /// general position, w in [0, 1), those of the centring after those of the (0,…,0)+ set (ITA
    /// 2016 Chapter 2.2, pp. 176–192; ITC Vol. E Part 2, pp. 32–38).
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

    /// The generators, in their order: of a point group ITA's selected generators of the
    /// symmorphic group with a primitive lattice of the setting; of a group with translations
    /// those it selects, the centring translation first.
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

    /// The change of coordinates (P, p) from the standard setting of the group to this setting, a
    /// `CoordinateChange`, exact: the basis from which the crate builds the setting, the change
    /// ITA prints (ITA 2016 Table 1.5.1.1, pp. 77–80). The columns of P are the basis vectors of
    /// this setting in the basis of the standard one and p is its origin, so that the operations
    /// of the standard setting changed by it (`SymOp.transformed`) are the operations of this
    /// setting; the identity for the standard setting. The point group of the operations of a
    /// setting (`AffineGroup.point_group`, `SiteSymmetry.point_group`) has this change.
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

    /// The descriptions of the operations, in their order: of a point group an
    /// `OperationDescription` of each, the kind, the order n, the axis and the sense, which its
    /// Seitz symbol writes (ITA 2016 § 1.4.2, p. 50), along the symmetry directions of the
    /// setting; of a group with translations an `AffineOperationDescription` of each, as ITA's
    /// block "Symmetry operations" gives them (ITA 2016 Chapter 2.2, pp. 176–192, both sets of a
    /// centred group; ITC Vol. E Part 2, pp. 32–38).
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

    /// Every position of the Hermann–Mauguin symbol of the setting along its symmetry directions
    /// (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the full symbol at it and the elements
    /// along each of its directions. A triclinic class and an oblique plane point group have none.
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

    /// The site symmetry of `x` (ITA 2016 § 1.1.7, p. 9): of a lattice direction or a face, a
    /// `Uvw` or an `Hkl` of the dimension of the setting of a point group, the operations of the
    /// point group that fix it (ITA 2016 Table 3.2.3.2, the site symmetries of the faces and
    /// directions); of a point, exact for an array-like of `int` and `Fraction` and in floating
    /// point for one with a `float`, the operations that fix it, of a group with translations
    /// modulo the lattice, each with the lattice translation that brings its image back. A point
    /// in floating point is first set onto the most special Wyckoff position within `tolerance`,
    /// a tolerance of points, `EPSILON` where it is not given, which an exact point and a
    /// direction do not take.
    ///
    /// Raises `TypeError` for a site of another type, a direction asked of a setting of a group
    /// with translations or a tolerance with a site decided exactly, `ValueError` for one of
    /// another dimension, `ZeroVectorError` for the zero vector, `NotFiniteError` for a coordinate
    /// that is not finite, `InvalidToleranceError` for a tolerance that cannot hold,
    /// `OutOfRangeError` where a coordinate of the point set onto its symmetry element lies beyond
    /// the range of floating point, and `OverflowError` for an index or a coordinate that the crate
    /// does not take.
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

    /// The orbit of `x`, a lattice direction or a face of a point group, or a point, as
    /// `site_symmetry` takes them: one entry per left coset of its site symmetry, in the order of
    /// the operations, the given site first, each with the operations that map it onto the
    /// entry; the images of a point of a group with translations modulo the lattice. A point in
    /// floating point is first set onto its Wyckoff position within `tolerance`, as
    /// `site_symmetry` sets it.
    ///
    /// Raises as `site_symmetry`, `OverflowError` where an image does not fit and
    /// `OutOfRangeError` where a coordinate of an image in floating point exceeds its range.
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

    /// The Wyckoff position of the point `x`, exact for an array-like of `int` and `Fraction`,
    /// decided exactly, or in floating point for one with a `float`, the position it lies on
    /// within `tolerance`, a tolerance of points, `EPSILON` where it is not given, as
    /// `site_symmetry` decides it.
    ///
    /// Of a magnetic point group a `MagneticWyckoffPosition`, with the magnetic moments.
    ///
    /// Raises `TypeError` for a point that is no array-like or an exact point with a tolerance,
    /// `ValueError` for a point of another dimension, `NotFiniteError` for a coordinate that is not
    /// finite, `InvalidToleranceError` for a tolerance that cannot hold, `OutOfRangeError` where a
    /// coordinate of the point set onto its symmetry element lies beyond the range of floating
    /// point, and `OverflowError` for a coordinate that the crate does not take.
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

    /// The Wyckoff positions of points, the general position first, then by descending letter,
    /// each with its multiplicity, its oriented site-symmetry symbol, its coordinates and the
    /// operations that fix its first coordinates: of a point group as ITA 2016 Tables 3.2.3.1
    /// and 3.2.3.2 print them, the origin last as the position ``o`` where it is the only fixed
    /// point; of a plane group as ITA 2016 Chapter 2.2 (pp. 176–192) prints them, of a frieze
    /// group as ITC Vol. E Part 2 (pp. 32–38) prints them; of a magnetic point group those of its
    /// family group, each a `MagneticWyckoffPosition` with the magnetic moments.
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

    /// The distance of the point `point` to every Wyckoff position, in the order of
    /// `wyckoff_positions`, each with the point of the position nearest to it. Of an exact point,
    /// an array-like of `int` and `Fraction`: exact distances and nearest points, measured per
    /// coordinate modulo the lattice as the site symmetry measures it. Of a point in floating
    /// point, an array-like with a `float`: in floating point, per coordinate, or with a
    /// `lattice_basis`, the Cartesian vectors of the cell of the setting, Euclidean in its
    /// metric, the nearest point the Euclidean nearest one; the basis must keep the metric under
    /// every operation of the group within `tolerance`, a tolerance of metric tensors, `EPSILON`
    /// where it is not given, as `LatticeBasis.operations_in_bravais_group` decides it (for a
    /// group with a point group other than 1 and -1 only a basis of its conventional cell).
    ///
    /// Raises `MetricNotKeptError` for a basis whose metric an operation of the group does not
    /// keep, `NotFiniteError` for a coordinate that is not finite, `OutOfRangeError` for a
    /// distance or a coordinate in floating point beyond its range or a distance that is not zero
    /// and rounds to zero, `InvalidToleranceError` for a tolerance that cannot hold,
    /// `TypeError` for a point that is no array-like, a basis that is no `LatticeBasis`, or an
    /// exact point with a basis or a tolerance, `ValueError` for a point or a basis of another
    /// dimension, and `OverflowError` where an exact distance or point does not fit, or, with a
    /// basis, an image of a lattice vector under the normals of a position. Raises `TypeError` as
    /// well for a setting of a magnetic point group, of which the crate has no distances.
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

    /// The symmetry elements of the setting (ITA 2016 § 1.2.3, Table 1.2.3.1, pp. 20–21), one
    /// for each element of a group with translations within the conventional cell modulo the
    /// lattice, each with its location as ITA writes the location of an operation; sorted by the
    /// dimension of the location, then by kind and location.
    ///
    /// >>> from symcrys.plane_groups import PlaneGroup
    /// >>> [str(e.location) for e in PlaneGroup.Cm.standard_setting().symmetry_elements()]
    /// ['0,y', '1/4,y']
    fn symmetry_elements<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "symmetry_elements", every, |s, K, N| {
            SymmetryElement::list(py, s.symmetry_elements())
        })
    }

    /// Every translate of the symmetry elements of a group with translations by the translations
    /// of its lattice and its centring that meets the box with the corners `lower` and `upper`,
    /// exact array-likes of `int` and `Fraction` of the dimension of the setting (lower ≤ upper in
    /// each coordinate), boundary included, written and sorted as `symmetry_elements` writes and
    /// sorts them.
    ///
    /// Raises `TypeError` for a setting of a point group or a corner that is no exact array-like,
    /// `ValueError` for a corner of another dimension, `InvalidInputError` where a coordinate of
    /// `lower` exceeds that of `upper`, `SymmetryElementsExceededError` where the box meets more
    /// elements than the crate lists, and `OverflowError` where a coordinate does not fit.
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

    /// The asymmetric unit of a group with translations as its family prints it (ITA 2016
    /// § 2.1.3.8, pp. 159–160; ITC Vol. E § 1.2.8.1, p. 15): its inequalities and the convex
    /// region they bound, in the basis of the conventional cell.
    ///
    /// Raises `TypeError` for a setting of a point group, whose asymmetric unit would be an
    /// unbounded cone, which no print gives.
    ///
    /// >>> from symcrys.frieze_groups import FriezeGroup
    /// >>> FriezeGroup.P2mm.standard_setting().asymmetric_unit().directions()
    /// [array([0, 1])]
    fn asymmetric_unit<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "asymmetric_unit", affine, |s, K, N| {
            AsymmetricUnit::result(py, s.asymmetric_unit())
        })
    }

    /// The point group of a group with translations, the image of the map (W, w) ↦ W (ITA 2016
    /// § 1.3.3, pp. 28–30), as the setting of a point group of the catalogue whose operations are
    /// the linear parts: of a plane or a frieze group a setting of a plane point group, of a line
    /// group one of a point group of the line.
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

    /// The crystal forms of the setting by Wyckoff position of the faces, in ITA's order, each
    /// position with its basic form, two for the cubic faces (hhl), and then its limiting forms
    /// (ITA 2016 Tables 3.2.3.1 and 3.2.3.2): the face forms of a crystal class, the edge forms of
    /// a plane point group, the forms of the line.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> forms = CrystalClass.FourMm.standard_setting().crystal_forms()
    /// >>> forms[0].form_type(), str(forms[0].miller_indices())
    /// (<CrystalFormType.DitetragonalPyramid: 'ditetragonal-pyramid'>, 'h,k,l')
    fn crystal_forms<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "crystal_forms", plain_point, |s, K, N| list(
            py,
            s.crystal_forms().iter(),
            |f| CrystalForm::result(py, f)
        ))
    }

    /// The unique axis of a monoclinic setting, a member of `UniqueAxis`; `None` for a setting of
    /// another system.
    ///
    /// Raises `TypeError` for a setting of a family other than the crystal classes and the
    /// magnetic point groups.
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

    /// The axes of a setting of a trigonal or hexagonal group, a member of `AxialSystem`:
    /// hexagonal, as in every setting of a hexagonal group, or rhombohedral; `None` for a setting
    /// of another group.
    ///
    /// Raises `TypeError` for a setting of a family other than the crystal classes and the
    /// magnetic point groups.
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

    /// The lattice basis of the setting in the Cartesian frame of the crate, a `LatticeBasis`:
    /// the matrix B whose columns are the basis vectors, so that R = B·W·B⁻¹ for every operation.
    /// It is the identity, but for hexagonal axes the hexagonal basis, whose first two columns
    /// are (1, 0) and (−1/2, √3/2) in the plane of x and y, of the cell of edges 1, and for
    /// rhombohedral axes the obverse basis of that hexagonal cell (ITA 2016 Table 1.5.1.1,
    /// p. 78). For the monoclinic and triclinic classes it is the basis in which their operations
    /// are taken; the basis of a crystal's own cell is `CellParameters.lattice_basis`.
    ///
    /// Raises `TypeError` for a setting of a family other than the point groups.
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

    /// The restrictions on the parameters of the conventional cell of the setting (ITA 2016 Table
    /// 2.1.1.1, p. 143), a `CellRestrictions`: which edges and angles are equal, which angles are
    /// fixed, which parameters are left to be determined and which angle is conventionally taken
    /// non-acute; those of the conventional coordinate system of the setting, with the unique
    /// axis of a monoclinic setting, computed from the metric tensors that the operations keep.
    ///
    /// Raises `TypeError` for a setting of a family other than the point groups.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).cell_restrictions().parameters
    /// [<CellParameter.A: 'a'>, <CellParameter.Alpha: 'α'>]
    fn cell_restrictions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "cell_restrictions", point, |s, K, N| Ok(
            Bound::new(py, CellRestrictions(s.cell_restrictions()))?.into_any()
        ))
    }

    /// The operations as Cartesian matrices R = B·W·B⁻¹ in the Cartesian frame of the crate, in
    /// the order of `operations`, each a `CartesianOp`: x ∥ a, y ∥ b, z ∥ c, but for hexagonal
    /// axes b at 120° from a in the plane of x and y, and rhombohedral axes the obverse ones of
    /// that hexagonal cell, whose Cartesian operations they share.
    ///
    /// Raises `TypeError` for a setting of a group with translations.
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

    /// The generators (`generators`) as Cartesian matrices in the Cartesian frame of the crate, in
    /// their order, each the Cartesian operation of `cartesian_operations` at the index of its
    /// generator in `operations`, so that they generate the Cartesian operations as the
    /// generators generate the operations (ITA 2016 § 1.4.3, p. 60).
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

    /// The Cartesian operations of the setting as a `CartesianGroup`, in the order of
    /// `operations`, so that its indices are those of the setting: the questions of a Cartesian
    /// direction are asked of it. The group of the catalogue, static data of the crate.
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

    /// The map of the group with translations onto its point group, a `PointGroupMap`: its
    /// operations are those of the setting of the point group (`point_group`), in their order.
    /// Static data of the crate.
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

    /// The family group F of a magnetic point group and the map of its operations onto those of
    /// F, (W, θ) ↦ W (ITA 2016 § 3.6.2.1, p. 852): the setting of F with the operations of this
    /// one, time reversal dropped, and the operation of F of each.
    ///
    /// Raises `TypeError` for a setting of a family without time reversal.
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

    /// The unitary subgroup D of a magnetic point group, its operations without time reversal,
    /// identified as a crystal class, an `Identified` with the change of basis from its standard
    /// setting (ITA 2016 § 3.6.2.1, p. 852): D of a white or a grey group is its class, D of a
    /// black-and-white group a subgroup of index 2.
    ///
    /// Raises `TypeError` for a setting of a family without time reversal.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> MagneticPointGroup("4'/mmm'").standard_setting().unitary_subgroup().key()
    /// <CrystalClass.Mmm: 'mmm'>
    fn unitary_subgroup<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(&self.0, "unitary_subgroup", magnetic, |s, K, N| {
            Identified::result(py, s.unitary_subgroup().clone())
        })
    }

    /// The form of a property tensor under the group in this setting, in the Cartesian frame of
    /// `cartesian_operations`, a `TensorForm`: of a crystal class of the specification `spec`, a
    /// `TensorSpec`; of a magnetic point group of a `MagneticTensorSpec`, whose time-odd tensor
    /// changes sign under an operation with time reversal. Computed once.
    ///
    /// Raises `TypeError` for a specification of the other kind, a value that is no
    /// specification, or a setting of a family without property tensors.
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

/// The family group F of a magnetic group and the map onto it, (W, w, θ) ↦ (W, w) (ITA 2016
/// § 3.6.2.1, p. 852): the setting of F with the operations of the magnetic group, time reversal
/// dropped, and for each operation of the magnetic group the index of the operation of F it is
/// mapped onto. Generic over the key `F` of the family of F. A result that only the crate makes.
/// The crate's ``FamilyGroupMap``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.FamilyGroupMap.html>.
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
    /// The setting of the family group F in the frame of the magnetic group: the one with its
    /// operations, time reversal dropped.
    ///
    /// >>> from symcrys.magnetic_point_groups import MagneticPointGroup
    /// >>> str(MagneticPointGroup("m'm2'").standard_setting().family_group_map().setting())
    /// '2 m m'
    fn setting<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        self.0.setting(py)
    }

    /// For each operation of the magnetic group, in its order, the 0-based index of the operation
    /// of `setting` it is mapped onto: operation k itself of a white or black-and-white group,
    /// and of a grey group, which lists the operations of F and then the same with time reversal,
    /// both onto the one of F.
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

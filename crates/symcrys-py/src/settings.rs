//! `Setting`, a setting of a group of the catalogue, as one class of the package generic over the
//! key of its family (`crates/MAPPING.md`, rule G and decision 3): it holds the crate's setting,
//! the key and the number, and asks the crate each question. The package binds the settings of
//! the point groups without time reversal; a method that the crate gives some of their families
//! only is refused for the others with a `TypeError`.

use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyclass, pymethods};
use symcrys::Setting as CrateSetting;
use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;

use crate::boundary::{
    Of, Place, Refusal, Result, list, object, quoted, reduced, remedy_of_argument, text,
};
use crate::descriptions::{OperationDescription, SymbolPosition};
use crate::forms::CrystalForm;
use crate::indices::{Hkl, Uvw};
use crate::keys::Key;
use crate::operations::SymOp;
use crate::sites::{OrbitEntry, SiteSymmetry};
use crate::vocabulary::Member;

/// The enum of the settings of the crate of every family with settings, [`From`] of the settings
/// of each family, the name of the family of a setting, and the reading of a setting in the family
/// of a class of the layer; the families with settings are listed here once. `every_setting!`
/// matches the variants without a wildcard, so that the compiler holds it to this list.
macro_rules! families {
    ($($key:ident),* $(,)?) => {
        /// A setting of the crate of every family with settings.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum AnySetting {
            $($key(CrateSetting<$key>),)*
        }

        $(impl From<CrateSetting<$key>> for AnySetting {
            fn from(setting: CrateSetting<$key>) -> Self {
                Self::$key(setting)
            }
        })*

        impl AnySetting {
            /// The name of the class of the family of the setting.
            const fn family(&self) -> &'static str {
                match self {
                    $(Self::$key(_) => stringify!($key)),*
                }
            }
        }

        /// The families in which the crate reads `text` as a setting, each asked of the crate.
        fn families_reading(text: &str) -> Vec<String> {
            let mut read = Vec::new();
            $(if text.parse::<CrateSetting<$key>>().is_ok() {
                read.push(stringify!($key).to_owned());
            })*
            read
        }

        /// The setting of the family of the class `family` that the crate reads in `text`, with
        /// the families in which the crate reads it where it reads it in others.
        fn read(
            family: &Bound<'_, PyAny>,
            text: &str,
            operation: &'static str,
        ) -> Result<AnySetting> {
            let py = family.py();
            $(if family.is(&<$key as Key>::class(py)?) {
                return text
                    .parse::<CrateSetting<$key>>()
                    .of(operation)
                    .map(AnySetting::from)
                    .map_err(|refusal| {
                        refusal.remedied(|| {
                            remedy_of_argument("the family", &families_reading(text))
                        })
                    });
            })*
            if family.is(&<BlackWhitePointGroup as Key>::class(py)?) {
                return Err(Refusal::Type(format!(
                    "{operation}: BlackWhitePointGroup has no settings: pass MagneticPointGroup, \
                     whose keys it names"
                )));
            }
            // The other families with settings, whose settings the package does not bind yet.
            let bound = [$(stringify!($key)),*];
            for (unbound, name) in [
                (<MagneticPointGroup as Key>::class(py)?, <MagneticPointGroup as Key>::CLASS),
                (<PlaneGroup as Key>::class(py)?, <PlaneGroup as Key>::CLASS),
                (<FriezeGroup as Key>::class(py)?, <FriezeGroup as Key>::CLASS),
                (<LineGroup as Key>::class(py)?, <LineGroup as Key>::CLASS),
            ] {
                if family.is(&unbound) {
                    return Err(Refusal::Type(format!(
                        "{operation}: the package binds the settings of {}, not those of {name}",
                        listed(&bound),
                    )));
                }
            }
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
                listed(&bound),
            )))
        }
    };
}
// The families whose settings the package binds: the point groups without time reversal.
families!(CrystalClass, PlanePointGroup, LinePointGroup);

/// Names, as a refusal lists them (`A, B and C`).
fn listed(names: &[&str]) -> String {
    match names {
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    }
}

/// Runs `$body` with `$s` the crate's setting of `$setting` and `$K` its key type, for every
/// family; the match has no wildcard, so that it names every variant of [`AnySetting`].
macro_rules! every_setting {
    ($setting:expr, |$s:ident, $K:ident| $body:expr) => {
        every_setting!(@ $setting, $s, $K, $body, [CrystalClass, PlanePointGroup, LinePointGroup])
    };
    (@ $setting:expr, $s:ident, $K:ident, $body:expr, [$($key:ident),*]) => {
        match $setting {
            $(AnySetting::$key($s) => {
                #[allow(dead_code)]
                type $K = $key;
                $body
            })*
        }
    };
}

/// Runs `$body` with `$s` the crate's setting of `$setting`, `$K` its key type and `$N` its
/// dimension, for the families `[$($key: $n),+]` for which the package answers the method
/// `$method`; for another family a `TypeError` that names them (decision 3).
macro_rules! on_setting {
    (
        $setting:expr, $method:literal, [$($key:ident: $n:literal),+ $(,)?],
        |$s:ident, $K:ident, $N:ident| $body:expr
    ) => {
        match $setting {
            $(AnySetting::$key($s) => {
                #[allow(dead_code)]
                type $K = $key;
                #[allow(dead_code)]
                const $N: usize = $n;
                $body
            })+
            #[allow(unreachable_patterns)]
            other => Err(not_of_family(*other, $method, &[$(stringify!($key)),+])),
        }
    };
}

/// The refusal of the method `method` for the setting `setting` of a family for which the package
/// does not answer it: a `TypeError` that names the families for which it does.
fn not_of_family(setting: AnySetting, method: &str, families: &[&str]) -> Refusal {
    let names = listed(families);
    Refusal::Type(format!(
        "Setting.{method}: the package answers it for the settings of {names}, not of {}",
        setting.family()
    ))
}

/// A setting of a group of the catalogue: the group placed in a coordinate system, one of those
/// ITC prints, or for a grey group one of its class (ITC Vol. D eq. (1.5.2.1), p. 110), numbered
/// from 1, setting 1 the ITC default. One class for every family, generic over its key: a
/// `Setting[CrystalClass]` is a setting of a crystal class. Made of the class of the family and
/// the crate's text of the setting, which ``str()`` writes; a method that the crate gives some
/// families only is typed on its receiver and raises `TypeError` for another. The crate's
/// ``Setting``, with its print sources:
/// <https://docs.rs/symcrys/latest/symcrys/struct.Setting.html>.
///
/// >>> from symcrys.crystal_classes import CrystalClass
/// >>> setting = Setting(CrystalClass, "-3 2/m 1")
/// >>> setting.key(), setting.number()
/// (<CrystalClass.Bar3M: '-3m'>, 1)
/// >>> str(CrystalClass.Two.setting(2))
/// '1 1 2'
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
    /// The setting of the family `family`, the class of its keys (`CrystalClass`, …), that the
    /// crate reads in the text `text`: the key, the short or the full symbol of a setting,
    /// followed by a qualifier where the symbol names several (``2 (unique axis c)``,
    /// ``-3m (rhombohedral axes)``); a symbol that several settings share, without a qualifier,
    /// is the default setting.
    ///
    /// Raises `ParseError` for a text that is no setting of the family, followed by the families
    /// in which the crate reads it where it reads it in others, `AmbiguousError` for a text that
    /// names several settings none of which is the default, and `TypeError` for a family that is
    /// no class of a family whose settings the package binds (the point groups without time
    /// reversal) or a text that is no `str`.
    ///
    /// >>> from symcrys.plane_point_groups import PlanePointGroup
    /// >>> Setting(PlanePointGroup, "31m").number()
    /// 2
    #[new]
    fn new(family: &Bound<'_, PyAny>, text: &Bound<'_, PyAny>) -> Result<Self> {
        const OPERATION: &str = "Setting";
        let text = self::text(text, Place::argument(OPERATION, "text"))?;
        read(family, &text, OPERATION).map(Self)
    }

    /// The key of the group, a member of the class of its family.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.MBar3M.default_setting().key()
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

    /// Whether this is the ITC default, setting 1.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Mmm.default_setting().is_default()
    /// True
    fn is_default(&self) -> bool {
        every_setting!(&self.0, |s, K| s.is_default())
    }

    /// The short Hermann–Mauguin symbol of the setting, along the symmetry directions of its
    /// coordinate system (ITA 2016 § 2.1.3.4, pp. 151–152): ``-3m1``, ``31m``, ``pm``.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.default_setting().symbol()
    /// '-3m1'
    fn symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.symbol())
    }

    /// The full Hermann–Mauguin symbol of the setting, its positions separated by single spaces
    /// (ITA 2016 § 2.1.3.4, pp. 151–152): ``-3 2/m 1``, ``1 2 1``, ``p 1 m 1``.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.default_setting().full_symbol()
    /// '-3 2/m 1'
    fn full_symbol(&self) -> &'static str {
        every_setting!(&self.0, |s, K| s.full_symbol())
    }

    /// The operations, in the basis of the conventional coordinate system of the setting: the
    /// matrices W in ITA's order of the general position (ITA 2016 Tables 3.2.3.1 and 3.2.3.2).
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [str(op) for op in CrystalClass.Two22.default_setting().operations()]
    /// ['x,y,z', '-x,-y,z', '-x,y,-z', 'x,-y,-z']
    fn operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.operations()))
    }

    /// The generators, in their order: ITA's selected generators of the symmorphic group with a
    /// primitive lattice of the setting.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> [str(op) for op in CrystalClass.FourOverMmm.default_setting().generators()]
    /// ['-x,-y,z', '-y,x,z', '-x,y,-z', '-x,-y,-z']
    fn generators<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        every_setting!(&self.0, |s, K| SymOp::list(py, s.generators()))
    }

    /// The descriptions of the operations, in their order: the kind, the order n, the axis and
    /// the sense of each, which its Seitz symbol writes (ITA 2016 § 1.4.2, p. 50), along the
    /// symmetry directions of the setting.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> str(CrystalClass.MBar3M.default_setting().describe_operations()[4])
    /// '3+_111'
    fn describe_operations<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(
            &self.0,
            "describe_operations",
            [CrystalClass: 3, PlanePointGroup: 2, LinePointGroup: 1],
            |s, K, N| list(py, s.describe_operations().iter().copied(), |d| {
                OperationDescription::result(py, d)
            })
        )
    }

    /// Every position of the Hermann–Mauguin symbol of the setting along its symmetry directions
    /// (ITA 2016 Table 2.1.3.1, p. 151), with the entry of the full symbol at it and the elements
    /// along each of its directions. A triclinic class and an oblique plane point group have none.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> positions = CrystalClass.FourOverMmm.default_setting().symbol_positions()
    /// >>> positions[0].symbol, positions[0].directions[0].rotation()
    /// ('4/m', 4)
    fn symbol_positions<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(
            &self.0,
            "symbol_positions",
            [CrystalClass: 3, PlanePointGroup: 2, LinePointGroup: 1],
            |s, K, N| list(py, s.symbol_positions().iter(), |p| SymbolPosition::result(py, p))
        )
    }

    /// The site symmetry of the lattice direction or the face `x`, a `Uvw` or an `Hkl` of the
    /// dimension of the setting: the operations of the point group that fix it, its multiplicity
    /// and whether it is general (ITA 2016 Table 3.2.3.2, the site symmetries of the faces and
    /// directions).
    ///
    /// Raises `TypeError` for a site of another type, `ValueError` for one of another dimension,
    /// `ZeroVectorError` for the zero vector and `OverflowError` for an index that the crate does
    /// not take.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> site = CrystalClass.FourMm.default_setting().site_symmetry(Uvw(0, 0, 1))
    /// >>> site.multiplicity, site.operations
    /// (1, [0, 1, 2, 3, 4, 5, 6, 7])
    fn site_symmetry<'py>(
        &self,
        py: Python<'py>,
        x: &Bound<'_, PyAny>,
    ) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.site_symmetry";
        on_setting!(
            &self.0,
            "site_symmetry",
            [CrystalClass: 3, PlanePointGroup: 2, LinePointGroup: 1],
            |s, K, N| {
                let place = Place::argument(OPERATION, "x");
                match direction(x, place)? {
                    Direction::Uvw => {
                        let uvw = Uvw::of_dimension::<N>(x, place, THE_SETTING)?;
                        SiteSymmetry::result(py, s.site_symmetry(uvw).of(OPERATION)?)
                    }
                    Direction::Hkl => {
                        let hkl = Hkl::of_dimension::<N>(x, place, THE_SETTING)?;
                        SiteSymmetry::result(py, s.site_symmetry(hkl).of(OPERATION)?)
                    }
                }
            }
        )
    }

    /// The orbit of the lattice direction or the face `x`, a `Uvw` or an `Hkl` of the dimension
    /// of the setting: one entry per left coset of its site symmetry, in the order of the
    /// operations, the given direction first, each with the operations that map it onto the
    /// entry.
    ///
    /// Raises as `site_symmetry`, and `OverflowError` where an image does not fit.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> orbit = CrystalClass.FourMm.default_setting().orbit(Hkl(1, 0, 0))
    /// >>> [str(entry.image) for entry in orbit]
    /// ['(100)', '(-100)', '(010)', '(0-10)']
    fn orbit<'py>(&self, py: Python<'py>, x: &Bound<'_, PyAny>) -> Result<Bound<'py, PyAny>> {
        const OPERATION: &str = "Setting.orbit";
        on_setting!(
            &self.0,
            "orbit",
            [CrystalClass: 3, PlanePointGroup: 2, LinePointGroup: 1],
            |s, K, N| {
                let place = Place::argument(OPERATION, "x");
                match direction(x, place)? {
                    Direction::Uvw => {
                        let uvw = Uvw::of_dimension::<N>(x, place, THE_SETTING)?;
                        OrbitEntry::list(py, s.orbit(uvw).of(OPERATION)?)
                    }
                    Direction::Hkl => {
                        let hkl = Hkl::of_dimension::<N>(x, place, THE_SETTING)?;
                        OrbitEntry::list(py, s.orbit(hkl).of(OPERATION)?)
                    }
                }
            }
        )
    }

    /// The crystal forms of the setting by Wyckoff position of the faces, in ITA's order, each
    /// position with its basic form, two for the cubic faces (hhl), and then its limiting forms
    /// (ITA 2016 Tables 3.2.3.1 and 3.2.3.2): the face forms of a crystal class, the edge forms of
    /// a plane point group, the forms of the line.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> forms = CrystalClass.FourMm.default_setting().crystal_forms()
    /// >>> forms[0].form_type(), str(forms[0].miller_indices())
    /// (<CrystalFormType.DitetragonalPyramid: 'ditetragonal-pyramid'>, 'h,k,l')
    fn crystal_forms<'py>(&self, py: Python<'py>) -> Result<Bound<'py, PyAny>> {
        on_setting!(
            &self.0,
            "crystal_forms",
            [CrystalClass: 3, PlanePointGroup: 2, LinePointGroup: 1],
            |s, K, N| list(py, s.crystal_forms().iter(), |f| CrystalForm::result(py, f))
        )
    }

    /// The unique axis of a monoclinic setting, a member of `UniqueAxis`; `None` for a setting of
    /// another system.
    ///
    /// Raises `TypeError` for a setting of a family other than the crystal classes.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Two.setting(2).unique_axis()
    /// <UniqueAxis.C: 'c'>
    fn unique_axis<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(
            &self.0,
            "unique_axis",
            [CrystalClass: 3],
            |s, K, N| s.unique_axis().map(|a| a.object(py)).transpose()
        )
    }

    /// The axes of a trigonal setting, hexagonal or rhombohedral, a member of `AxialSystem`;
    /// `None` for a setting of another system.
    ///
    /// Raises `TypeError` for a setting of a family other than the crystal classes.
    ///
    /// >>> from symcrys.crystal_classes import CrystalClass
    /// >>> CrystalClass.Bar3M.setting(3).axes()
    /// <AxialSystem.Rhombohedral: 'Rhombohedral'>
    fn axes<'py>(&self, py: Python<'py>) -> Result<Option<Bound<'py, PyAny>>> {
        on_setting!(
            &self.0,
            "axes",
            [CrystalClass: 3],
            |s, K, N| s.axes().map(|a| a.object(py)).transpose()
        )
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

/// The kind of a direction that a caller passes.
enum Direction {
    Uvw,
    Hkl,
}

/// The kind of the direction `x` at `place`, a `Uvw` or an `Hkl`, else a `TypeError` (the points
/// of the groups with translations are not bound yet).
fn direction(x: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Direction> {
    if x.cast::<Uvw>().is_ok() {
        Ok(Direction::Uvw)
    } else if x.cast::<Hkl>().is_ok() {
        Ok(Direction::Hkl)
    } else {
        Err(Refusal::Type(format!(
            "{}: {place} must be a Uvw or an Hkl, not {}",
            place.operation,
            crate::boundary::type_name(x)
        )))
    }
}

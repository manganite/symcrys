//! The keys of the families (`crates/MAPPING.md`, rule K): each an `enum.Enum` of the layer in
//! Python, whose members are generated from `crates/members.txt` in the order of `ALL`, with the
//! symbols that the crate writes as their values. A key crosses the boundary as its position in
//! `ALL` (decision 23): the layer passes the position of a member, which the native module takes
//! as the key at that position, and reads a position that the native module gives as the member
//! at it. The methods of the keys are functions of this module, which the classes of the layer
//! call with the name of the class and the position of the member.

use std::cmp::Ordering;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyfunction};
use pyo3::types::{PyString, PyStringMethods};
use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, MagneticTensorProperty, SettingQuery, TensorProperty};

use crate::boundary::{Of, Place, Refusal, Result, count, list, text, type_name, vector_result};
use crate::settings::Setting;
use crate::vocabulary::{Member, members};

/// A key of a family, the member of the class `CLASS` of the module `MODULE` of the package at
/// its position in `ALL`.
pub(crate) trait Key: CatalogueKey {
    /// The module of the package that exports the class of the family.
    const MODULE: &'static str;
    /// The name of the class of the family, which is that of the key type.
    const CLASS: &'static str;

    /// The class of the family in the layer.
    fn class(py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
        py.import(Self::MODULE)?.getattr(Self::CLASS)
    }

    /// The member of the class of the layer at the position of the key (decision 23).
    fn object(self, py: Python<'_>) -> Result<Bound<'_, PyAny>> {
        Ok(Self::class(py)?.call_method1("_at", (self.ordinal(),))?)
    }

    /// The key of a member that a caller passes at `place`: a member of the class of the family,
    /// else a `TypeError`.
    fn from_py(value: &Bound<'_, PyAny>, place: Place<'_>) -> Result<Self> {
        if value.get_type().is(&Self::class(value.py())?) {
            let position: usize = value.call_method0("_position")?.extract()?;
            if let Some(&key) = Self::ALL.get(position) {
                return Ok(key);
            }
        }
        Err(Refusal::Type(format!(
            "{}: {place} must be a member of {}, not {}",
            place.operation,
            Self::CLASS,
            type_name(value)
        )))
    }
}

/// [`Key`] of each family, with the module of its class.
macro_rules! keys {
    ($($key:ident: $module:literal),* $(,)?) => {$(
        impl Key for $key {
            const MODULE: &'static str = $module;
            const CLASS: &'static str = stringify!($key);
        }
    )*};
}
keys!(
    CrystalClass: "symcrys.crystal_classes",
    MagneticPointGroup: "symcrys.magnetic_point_groups",
    BlackWhitePointGroup: "symcrys.magnetic_point_groups",
    PlanePointGroup: "symcrys.plane_point_groups",
    PlaneGroup: "symcrys.plane_groups",
    FriezeGroup: "symcrys.frieze_groups",
    LinePointGroup: "symcrys.line_point_groups",
    LineGroup: "symcrys.line_groups",
);

/// Runs `$body` with `$K` the key type of the family named `$family`, the name of its class in
/// Python, among the families `[$($key),+]` that have the method `$method`, and `$OPERATION` the
/// method as the caller called it (`CrystalClass.order`); the layer calls a method only for the
/// families whose classes have it.
macro_rules! on_family {
    (
        $family:expr, $method:literal, [$($key:ident),+ $(,)?],
        |$K:ident, $OPERATION:ident| $body:expr
    ) => {
        match $family {
            $(stringify!($key) => {
                type $K = $key;
                #[allow(dead_code)]
                const $OPERATION: &str = concat!(stringify!($key), ".", $method);
                $body
            })+
            other => Err(PyTypeError::new_err(format!(
                "no family of the package with the method {}: {other}",
                $method
            ))),
        }
    };
}

/// The families of the package, for the methods of every key.
macro_rules! every_family {
    ($family:expr, $method:literal, |$K:ident, $OPERATION:ident| $body:expr) => {
        on_family!(
            $family,
            $method,
            [
                CrystalClass,
                MagneticPointGroup,
                BlackWhitePointGroup,
                PlanePointGroup,
                PlaneGroup,
                FriezeGroup,
                LinePointGroup,
                LineGroup
            ],
            |$K, $OPERATION| $body
        )
    };
}

/// The point groups of every family, of which the package binds the methods of the keys.
macro_rules! point_groups {
    ($family:expr, $method:literal, |$K:ident, $OPERATION:ident| $body:expr) => {
        on_family!(
            $family,
            $method,
            [
                CrystalClass,
                MagneticPointGroup,
                PlanePointGroup,
                LinePointGroup
            ],
            |$K, $OPERATION| $body
        )
    };
}

/// The groups with translations, of which the package binds the methods of the keys.
macro_rules! affine_groups {
    ($family:expr, $method:literal, |$K:ident, $OPERATION:ident| $body:expr) => {
        on_family!(
            $family,
            $method,
            [PlaneGroup, FriezeGroup, LineGroup],
            |$K, $OPERATION| $body
        )
    };
}

/// The families with settings, the point groups and the groups with translations, of which the
/// package binds the settings and the methods of the keys that every family with settings has.
macro_rules! with_settings {
    ($family:expr, $method:literal, |$K:ident, $OPERATION:ident| $body:expr) => {
        on_family!(
            $family,
            $method,
            [
                CrystalClass,
                MagneticPointGroup,
                PlanePointGroup,
                LinePointGroup,
                PlaneGroup,
                FriezeGroup,
                LineGroup
            ],
            |$K, $OPERATION| $body
        )
    };
}

/// The key of the family `K` at the position `position` in `ALL`, which the layer passes; another
/// position is no member's, which no caller passes.
fn at<K: CatalogueKey>(position: usize) -> PyResult<K> {
    K::ALL
        .get(position)
        .copied()
        .ok_or_else(|| PyValueError::new_err(format!("no key at the position {position}")))
}

/// The position in `ALL` of the key of the family `family` (the name of its class: `CrystalClass`,
/// `PlaneGroup`, …) that the crate reads in `text`: the member that the constructor of the class
/// gives for `text` (`CrystalClass("4/m 2/m 2/m")`), refused as the crate refuses the text, the
/// operation named as the class (a constructor, rule X).
#[pyfunction]
pub(crate) fn read_key(family: &str, text: &Bound<'_, PyAny>) -> PyResult<usize> {
    let Ok(text) = text.cast::<PyString>() else {
        return Err(PyTypeError::new_err(format!(
            "{family}: text must be a str, not {}",
            type_name(text)
        )));
    };
    let text = text.to_str()?;
    every_family!(family, "read", |K, _OPERATION| {
        Ok(text.parse::<K>().of(<K as Key>::CLASS)?.ordinal())
    })
}

/// The crate's order of the keys of the family `family` at the positions `a` and `b`: -1, 0 or 1
/// (`<`, `<=`, `>`, `>=` of the class).
#[pyfunction]
pub(crate) fn key_compare(family: &str, a: usize, b: usize) -> PyResult<i32> {
    every_family!(family, "compare", |K, _OPERATION| {
        Ok(match at::<K>(a)?.cmp(&at::<K>(b)?) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    })
}

/// `ordinal()` of a key: its position in `ALL`, as the crate gives it.
#[pyfunction]
pub(crate) fn key_ordinal(family: &str, position: usize) -> PyResult<usize> {
    every_family!(family, "ordinal", |K, _OPERATION| Ok(
        at::<K>(position)?.ordinal()
    ))
}

/// `symbol()` of a key: the symbol the crate writes.
#[pyfunction]
pub(crate) fn key_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    every_family!(family, "symbol", |K, _OPERATION| Ok(
        at::<K>(position)?.symbol()
    ))
}

/// `schoenflies_symbol()` of a key.
#[pyfunction]
pub(crate) fn key_schoenflies_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    on_family!(
        family,
        "schoenflies_symbol",
        [CrystalClass, MagneticPointGroup],
        |K, _OPERATION| Ok(at::<K>(position)?.schoenflies_symbol())
    )
}

/// `shubnikov_symbol()` of a key.
#[pyfunction]
pub(crate) fn key_shubnikov_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    on_family!(
        family,
        "shubnikov_symbol",
        [CrystalClass, MagneticPointGroup],
        |K, _OPERATION| Ok(at::<K>(position)?.shubnikov_symbol())
    )
}

/// The tensor properties of the keys of a family: those of the crystal classes, time-even, and
/// those of the magnetic point groups, of either time parity.
trait Properties: Copy {
    /// The enumeration of the properties.
    type Property: Member;
    /// Whether the group allows the property.
    fn allows(self, property: Self::Property) -> bool;
    /// The properties the group allows.
    fn allowed(self) -> &'static [Self::Property];
}

impl Properties for CrystalClass {
    type Property = TensorProperty;
    fn allows(self, property: TensorProperty) -> bool {
        self.allows_property(property)
    }
    fn allowed(self) -> &'static [TensorProperty] {
        self.allowed_properties()
    }
}

impl Properties for MagneticPointGroup {
    type Property = MagneticTensorProperty;
    fn allows(self, property: MagneticTensorProperty) -> bool {
        self.allows_property(property)
    }
    fn allowed(self) -> &'static [MagneticTensorProperty] {
        self.allowed_properties()
    }
}

/// `allows_property(property)` of a key: whether the group allows the tensor property, a member
/// of `TensorProperty` for a crystal class and of `MagneticTensorProperty` for a magnetic point
/// group.
#[pyfunction]
pub(crate) fn key_allows_property(
    family: &str,
    position: usize,
    property: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    on_family!(
        family,
        "allows_property",
        [CrystalClass, MagneticPointGroup],
        |K, OPERATION| {
            let place = Place::argument(OPERATION, "property");
            let property = <K as Properties>::Property::from_py(property, place)?;
            Ok(at::<K>(position)?.allows(property))
        }
    )
}

/// `allowed_properties()` of a key: the tensor properties the group allows.
#[pyfunction]
pub(crate) fn key_allowed_properties<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(
        family,
        "allowed_properties",
        [CrystalClass, MagneticPointGroup],
        |K, _OPERATION| Ok(members(py, at::<K>(position)?.allowed())?)
    )
}

/// `settings()` of a key: its settings, in their order.
#[pyfunction]
pub(crate) fn key_settings<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    with_settings!(family, "settings", |K, _OPERATION| {
        Ok(list(
            py,
            at::<K>(position)?.settings().iter().copied(),
            |s| Setting::result(py, s),
        )?)
    })
}

/// `default_setting()` of a key: the ITC default, setting 1.
#[pyfunction]
pub(crate) fn key_default_setting<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    with_settings!(family, "default_setting", |K, _OPERATION| {
        Ok(Setting::result(py, at::<K>(position)?.default_setting())?)
    })
}

/// `setting(number)` of a key: the setting numbered `number`, from 1.
#[pyfunction]
pub(crate) fn key_setting<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
    number: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    with_settings!(family, "setting", |K, OPERATION| {
        let number = count(number, Place::argument(OPERATION, "number"))?;
        Ok(Setting::result(
            py,
            at::<K>(position)?.setting(number).of(OPERATION)?,
        )?)
    })
}

/// The symbol of the query of `setting_with` that a caller passes, a `str`, at `place`; `None`
/// where it passes none.
fn query_symbol(value: Option<&Bound<'_, PyAny>>, place: Place<'_>) -> Result<Option<String>> {
    value
        .filter(|v| !v.is_none())
        .map(|v| text(v, place))
        .transpose()
}

/// `setting_with(*, symbol, axes, unique_axis)` of a key: the setting that the query of the
/// criteria given selects, each optional, the criteria of the family only (rule K): the axes and
/// the unique axis of the crystal classes and of the magnetic point groups, members of
/// `AxialSystem` and `UniqueAxis`.
#[pyfunction]
#[pyo3(signature = (family, position, symbol = None, axes = None, unique_axis = None))]
pub(crate) fn key_setting_with<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
    symbol: Option<&Bound<'_, PyAny>>,
    axes: Option<&Bound<'_, PyAny>>,
    unique_axis: Option<&Bound<'_, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    match family {
        "CrystalClass" | "MagneticPointGroup" => on_family!(
            family,
            "setting_with",
            [CrystalClass, MagneticPointGroup],
            |K, OPERATION| {
                let symbol = query_symbol(symbol, Place::argument(OPERATION, "symbol"))?;
                let mut query = SettingQuery::<K>::new();
                if let Some(s) = symbol.as_deref() {
                    query = query.symbol(s);
                }
                if let Some(axes) = axes.filter(|v| !v.is_none()) {
                    query = query.axes(AxialSystem::from_py(
                        axes,
                        Place::argument(OPERATION, "axes"),
                    )?);
                }
                if let Some(axis) = unique_axis.filter(|v| !v.is_none()) {
                    let place = Place::argument(OPERATION, "unique_axis");
                    query = query.unique_axis(UniqueAxis::from_py(axis, place)?);
                }
                let key = at::<K>(position)?;
                Ok(Setting::result(py, key.setting_with(query).of(OPERATION)?)?)
            }
        ),
        _ => on_family!(
            family,
            "setting_with",
            [
                PlanePointGroup,
                LinePointGroup,
                PlaneGroup,
                FriezeGroup,
                LineGroup
            ],
            |K, OPERATION| {
                let symbol = query_symbol(symbol, Place::argument(OPERATION, "symbol"))?;
                let mut query = SettingQuery::<K>::new();
                if let Some(s) = symbol.as_deref() {
                    query = query.symbol(s);
                }
                let key = at::<K>(position)?;
                Ok(Setting::result(py, key.setting_with(query).of(OPERATION)?)?)
            }
        ),
    }
}

/// `order()` of a key: the number of the operations of the group.
#[pyfunction]
pub(crate) fn key_order(family: &str, position: usize) -> PyResult<usize> {
    point_groups!(family, "order", |K, _OPERATION| Ok(
        at::<K>(position)?.order()
    ))
}

/// `is_centrosymmetric()` of a key.
#[pyfunction]
pub(crate) fn key_is_centrosymmetric(family: &str, position: usize) -> PyResult<bool> {
    point_groups!(family, "is_centrosymmetric", |K, _OPERATION| {
        Ok(at::<K>(position)?.is_centrosymmetric())
    })
}

/// `is_polar()` of a key.
#[pyfunction]
pub(crate) fn key_is_polar(family: &str, position: usize) -> PyResult<bool> {
    point_groups!(family, "is_polar", |K, _OPERATION| Ok(
        at::<K>(position)?.is_polar()
    ))
}

/// `is_enantiomorphic()` of a key.
#[pyfunction]
pub(crate) fn key_is_enantiomorphic(family: &str, position: usize) -> PyResult<bool> {
    point_groups!(family, "is_enantiomorphic", |K, _OPERATION| {
        Ok(at::<K>(position)?.is_enantiomorphic())
    })
}

/// `laue_class()` of a key: the key of its Laue class, a member of the class of its family.
#[pyfunction]
pub(crate) fn key_laue_class<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    point_groups!(family, "laue_class", |K, _OPERATION| {
        Ok(at::<K>(position)?.laue_class().object(py)?)
    })
}

/// `crystal_system()` of a key: a member of the crystal systems of its dimension.
#[pyfunction]
pub(crate) fn key_crystal_system<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(
        family,
        "crystal_system",
        [
            CrystalClass,
            MagneticPointGroup,
            PlanePointGroup,
            PlaneGroup,
            FriezeGroup
        ],
        |K, _OPERATION| Ok(at::<K>(position)?.crystal_system().object(py)?)
    )
}

/// `lattice_systems()` of a key: the lattice systems of its dimension that its settings meet.
#[pyfunction]
pub(crate) fn key_lattice_systems<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(
        family,
        "lattice_systems",
        [CrystalClass, MagneticPointGroup, PlanePointGroup],
        |K, _OPERATION| Ok(members(py, at::<K>(position)?.lattice_systems())?)
    )
}

/// `number()` of a key of a group with translations: its number in the tables of its family.
#[pyfunction]
pub(crate) fn key_number(family: &str, position: usize) -> PyResult<u8> {
    affine_groups!(family, "number", |K, _OPERATION| Ok(
        at::<K>(position)?.number()
    ))
}

/// `patterson_symmetry()` of a key of a group with translations: the key of its Patterson
/// symmetry, a member of the class of its family.
#[pyfunction]
pub(crate) fn key_patterson_symmetry<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    affine_groups!(family, "patterson_symmetry", |K, _OPERATION| {
        Ok(at::<K>(position)?.patterson_symmetry().object(py)?)
    })
}

/// `bravais_lattice()` of a key: its Bravais lattice, a member of `PlaneBravaisLattice`.
#[pyfunction]
pub(crate) fn key_bravais_lattice<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(family, "bravais_lattice", [PlaneGroup], |K, _OPERATION| {
        Ok(at::<K>(position)?.bravais_lattice().object(py)?)
    })
}

/// `centring_translations()` of a key: the centring translations of its lattice, exact vectors.
#[pyfunction]
pub(crate) fn key_centring_translations<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(
        family,
        "centring_translations",
        [PlaneGroup],
        |K, _OPERATION| {
            Ok(list(
                py,
                at::<K>(position)?.centring_translations().iter(),
                |t| vector_result(py, t),
            )?)
        }
    )
}

/// `crystal_class()` of a key: the crystal class of a magnetic point group or of a
/// black-and-white point group, its operations without time reversal.
#[pyfunction]
pub(crate) fn key_crystal_class<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    on_family!(
        family,
        "crystal_class",
        [MagneticPointGroup, BlackWhitePointGroup],
        |K, _OPERATION| Ok(at::<K>(position)?.crystal_class().object(py)?)
    )
}

/// `black_white_point_group()` of a magnetic point group: the key of a black-and-white group,
/// `None` for a white or a grey one.
#[pyfunction]
pub(crate) fn key_black_white_point_group(
    py: Python<'_>,
    position: usize,
) -> PyResult<Option<Bound<'_, PyAny>>> {
    let group = at::<MagneticPointGroup>(position)?;
    Ok(group
        .black_white_point_group()
        .map(|g| g.object(py))
        .transpose()?)
}

/// The attribute `kind` of a magnetic point group: the name of its variant, `White`, `Grey` or
/// `BlackWhite` (decision 5).
#[pyfunction]
pub(crate) fn magnetic_point_group_kind(position: usize) -> PyResult<&'static str> {
    Ok(match at::<MagneticPointGroup>(position)? {
        MagneticPointGroup::White(_) => "White",
        MagneticPointGroup::Grey(_) => "Grey",
        MagneticPointGroup::BlackWhite(_) => "BlackWhite",
    })
}

/// `MagneticPointGroup.white(crystal_class)`: the white group of a crystal class, the variant
/// `White` of the crate, which is also its conversion of a crystal class.
#[pyfunction]
pub(crate) fn magnetic_point_group_white<'py>(
    py: Python<'py>,
    crystal_class: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let place = Place::argument("MagneticPointGroup.white", "crystal_class");
    let class = CrystalClass::from_py(crystal_class, place)?;
    Ok(MagneticPointGroup::White(class).object(py)?)
}

/// `MagneticPointGroup.grey(crystal_class)`: the grey group of a crystal class, the variant
/// `Grey` of the crate.
#[pyfunction]
pub(crate) fn magnetic_point_group_grey<'py>(
    py: Python<'py>,
    crystal_class: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let place = Place::argument("MagneticPointGroup.grey", "crystal_class");
    let class = CrystalClass::from_py(crystal_class, place)?;
    Ok(MagneticPointGroup::Grey(class).object(py)?)
}

/// `MagneticPointGroup.black_white(group)`: the magnetic point group of a black-and-white point
/// group, the variant `BlackWhite` of the crate, which is also its conversion of the key.
#[pyfunction]
pub(crate) fn magnetic_point_group_black_white<'py>(
    py: Python<'py>,
    group: &Bound<'_, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let place = Place::argument("MagneticPointGroup.black_white", "group");
    let group = BlackWhitePointGroup::from_py(group, place)?;
    Ok(MagneticPointGroup::BlackWhite(group).object(py)?)
}

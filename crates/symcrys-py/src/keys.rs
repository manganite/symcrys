//! The keys of the families (`crates/MAPPING.md`, rule K): each an `enum.Enum` of the layer in
//! Python, whose members are generated from `crates/members.txt` in the order of `ALL`, with the
//! symbols that the crate writes as their values. A key crosses the boundary as its position in
//! `ALL` (decision 23): the layer passes the position of a member, which the native module takes
//! as the key at that position, and reads a position that the native module gives as the member
//! at it. The methods of the keys are functions of this module, which the classes of the layer
//! call with the position of the member, and with the name of the class where the method is of
//! several families, which the function dispatches by the list of the families
//! ([`every_family!`]).

use std::cmp::Ordering;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::{Bound, PyAny, PyAnyMethods, PyResult, Python, pyfunction};
use pyo3::types::{PyString, PyStringMethods};
use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{
    CatalogueKey, MagneticTensorProperty, Setting as CrateSetting, SettingQuery, TensorProperty,
};

use crate::boundary::{Of, Place, Refusal, Result, count, list, text, type_name, vector_result};
use crate::families::{by_key, every_family};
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

/// [`Key`] of each family of the list, its class in the module of the package of the same name as
/// the module of the crate (decision 1).
macro_rules! keys {
    ([$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {$(
        impl Key for symcrys::$module::$name {
            const MODULE: &'static str = concat!("symcrys.", stringify!($module));
            const CLASS: &'static str = stringify!($name);
        }
    )+};
}
pub(crate) use keys;

every_family!(keys::keys);

/// `setting_with` of a key type with settings, with the query of the criteria of its family only
/// (rule K): the symbol, and for the point groups of space the axes and the unique axis, members
/// of `AxialSystem` and `UniqueAxis`, each `None` where the caller passes none.
trait Query: CatalogueKey {
    /// The setting of the key that the query of the symbol `symbol` and of the criteria `axes`
    /// and `unique_axis`, which a caller passes to `operation`, selects; a family whose query is
    /// the symbol only reads no other criterion.
    fn select(
        self,
        symbol: Option<&str>,
        axes: Option<&Bound<'_, PyAny>>,
        unique_axis: Option<&Bound<'_, PyAny>>,
        operation: &'static str,
    ) -> Result<CrateSetting<Self>>;
}

/// [`Query`] of the key type `$T` of a family whose query is `$query` (`axes`, `symbol`; none of
/// the families without settings).
macro_rules! query {
    (axes, $T:ty) => {
        impl Query for $T {
            fn select(
                self,
                symbol: Option<&str>,
                axes: Option<&Bound<'_, PyAny>>,
                unique_axis: Option<&Bound<'_, PyAny>>,
                operation: &'static str,
            ) -> Result<CrateSetting<Self>> {
                let mut query = SettingQuery::new();
                if let Some(s) = symbol {
                    query = query.symbol(s);
                }
                if let Some(axes) = axes.filter(|v| !v.is_none()) {
                    let place = Place::argument(operation, "axes");
                    query = query.axes(AxialSystem::from_py(axes, place)?);
                }
                if let Some(axis) = unique_axis.filter(|v| !v.is_none()) {
                    let place = Place::argument(operation, "unique_axis");
                    query = query.unique_axis(UniqueAxis::from_py(axis, place)?);
                }
                self.setting_with(query).of(operation)
            }
        }
    };
    (symbol, $T:ty) => {
        impl Query for $T {
            fn select(
                self,
                symbol: Option<&str>,
                _axes: Option<&Bound<'_, PyAny>>,
                _unique_axis: Option<&Bound<'_, PyAny>>,
                operation: &'static str,
            ) -> Result<CrateSetting<Self>> {
                let mut query = SettingQuery::new();
                if let Some(s) = symbol {
                    query = query.symbol(s);
                }
                self.setting_with(query).of(operation)
            }
        }
    };
    (none, $T:ty) => {};
}
pub(crate) use query;

/// [`Query`] of each family of the list.
macro_rules! queries {
    ([$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $($crate::keys::query!($query, symcrys::$module::$name);)+
    };
}
pub(crate) use queries;

every_family!(keys::queries);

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
    by_key!(family, "read", keys, |K, _OPERATION| {
        Ok(text.parse::<K>().of(<K as Key>::CLASS)?.ordinal())
    })
}

/// The crate's order of the keys of the family `family` at the positions `a` and `b`: -1, 0 or 1
/// (`<`, `<=`, `>`, `>=` of the class).
#[pyfunction]
pub(crate) fn key_compare(family: &str, a: usize, b: usize) -> PyResult<i32> {
    by_key!(family, "compare", keys, |K, _OPERATION| {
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
    by_key!(family, "ordinal", keys, |K, _OPERATION| {
        Ok(at::<K>(position)?.ordinal())
    })
}

/// `symbol()` of a key: the symbol the crate writes.
#[pyfunction]
pub(crate) fn key_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    by_key!(family, "symbol", keys, |K, _OPERATION| {
        Ok(at::<K>(position)?.symbol())
    })
}

/// `schoenflies_symbol()` of a key.
#[pyfunction]
pub(crate) fn key_schoenflies_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    by_key!(family, "schoenflies_symbol", space, |K, _OPERATION| {
        Ok(at::<K>(position)?.schoenflies_symbol())
    })
}

/// `shubnikov_symbol()` of a key.
#[pyfunction]
pub(crate) fn key_shubnikov_symbol(family: &str, position: usize) -> PyResult<&'static str> {
    by_key!(family, "shubnikov_symbol", space, |K, _OPERATION| {
        Ok(at::<K>(position)?.shubnikov_symbol())
    })
}

/// The tensor properties of the keys of a family of the point groups of space: those of the
/// families without time reversal, time-even, and those of the magnetic point groups, of either
/// time parity.
trait Properties: Copy {
    /// The enumeration of the properties.
    type Property: Member;
    /// Whether the group allows the property.
    fn allows(self, property: Self::Property) -> bool;
    /// The properties the group allows.
    fn allowed(self) -> &'static [Self::Property];
}

/// [`Properties`] of the point groups of space of the list, by their kind.
macro_rules! properties {
    ([$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $($crate::keys::property!($kind $(of $whole)?, $n, symcrys::$module::$name);)+
    };
}
pub(crate) use properties;

/// [`Properties`] of the key type `$T` of a family of the kind `$kind` and the dimension `$n`:
/// [`TensorProperty`] of the point groups of space without time reversal,
/// [`MagneticTensorProperty`] of the magnetic ones, none of another family.
macro_rules! property {
    (point, 3, $T:ty) => {
        $crate::keys::property!(@ TensorProperty, $T);
    };
    (magnetic, 3, $T:ty) => {
        $crate::keys::property!(@ MagneticTensorProperty, $T);
    };
    (@ $P:ty, $T:ty) => {
        impl Properties for $T {
            type Property = $P;
            fn allows(self, property: $P) -> bool {
                self.allows_property(property)
            }
            fn allowed(self) -> &'static [$P] {
                self.allowed_properties()
            }
        }
    };
    ($kind:ident $(of $whole:ident)?, $n:tt, $T:ty) => {};
}
pub(crate) use property;

every_family!(keys::properties);

/// `allows_property(property)` of a key: whether the group allows the tensor property, a member
/// of `TensorProperty` for a crystal class and of `MagneticTensorProperty` for a magnetic point
/// group.
#[pyfunction]
pub(crate) fn key_allows_property(
    family: &str,
    position: usize,
    property: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    by_key!(family, "allows_property", space, |K, OPERATION| {
        let place = Place::argument(OPERATION, "property");
        let property = <K as Properties>::Property::from_py(property, place)?;
        Ok(at::<K>(position)?.allows(property))
    })
}

/// `allowed_properties()` of a key: the tensor properties the group allows.
#[pyfunction]
pub(crate) fn key_allowed_properties<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(family, "allowed_properties", space, |K, _OPERATION| {
        Ok(members(py, at::<K>(position)?.allowed())?)
    })
}

/// `settings()` of a key: its settings, in their order.
#[pyfunction]
pub(crate) fn key_settings<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(family, "settings", every, |K, _OPERATION| {
        Ok(list(
            py,
            at::<K>(position)?.settings().iter().copied(),
            |s| Setting::result(py, s),
        )?)
    })
}

/// `standard_setting()` of a key: the ITC standard setting, setting 1.
#[pyfunction]
pub(crate) fn key_standard_setting<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(family, "standard_setting", every, |K, _OPERATION| {
        Ok(Setting::result(py, at::<K>(position)?.standard_setting())?)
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
    by_key!(family, "setting", every, |K, OPERATION| {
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
    by_key!(family, "setting_with", every, |K, OPERATION| {
        let symbol = query_symbol(symbol, Place::argument(OPERATION, "symbol"))?;
        let setting = at::<K>(position)?.select(symbol.as_deref(), axes, unique_axis, OPERATION)?;
        Ok(Setting::result(py, setting)?)
    })
}

/// `order()` of a key: the number of the operations of the group.
#[pyfunction]
pub(crate) fn key_order(family: &str, position: usize) -> PyResult<usize> {
    by_key!(family, "order", point, |K, _OPERATION| {
        Ok(at::<K>(position)?.order())
    })
}

/// `is_centrosymmetric()` of a key.
#[pyfunction]
pub(crate) fn key_is_centrosymmetric(family: &str, position: usize) -> PyResult<bool> {
    by_key!(family, "is_centrosymmetric", point, |K, _OPERATION| {
        Ok(at::<K>(position)?.is_centrosymmetric())
    })
}

/// `is_polar()` of a key.
#[pyfunction]
pub(crate) fn key_is_polar(family: &str, position: usize) -> PyResult<bool> {
    by_key!(family, "is_polar", point, |K, _OPERATION| {
        Ok(at::<K>(position)?.is_polar())
    })
}

/// `is_enantiomorphic()` of a key.
#[pyfunction]
pub(crate) fn key_is_enantiomorphic(family: &str, position: usize) -> PyResult<bool> {
    by_key!(family, "is_enantiomorphic", point, |K, _OPERATION| {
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
    by_key!(family, "laue_class", point, |K, _OPERATION| {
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
    by_key!(family, "crystal_system", plane_or_space, |K, _OPERATION| {
        Ok(at::<K>(position)?.crystal_system().object(py)?)
    })
}

/// `lattice_systems()` of a key: the lattice systems of its dimension that its settings meet.
#[pyfunction]
pub(crate) fn key_lattice_systems<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(
        family,
        "lattice_systems",
        point_plane_or_space,
        |K, _OPERATION| {
            let systems = at::<K>(position)?.lattice_systems();
            Ok(members(py, systems)?)
        }
    )
}

/// `number()` of a key of a group with translations: its number in the tables of its family.
#[pyfunction]
pub(crate) fn key_number(family: &str, position: usize) -> PyResult<u8> {
    by_key!(family, "number", affine, |K, _OPERATION| {
        Ok(at::<K>(position)?.number())
    })
}

/// `patterson_symmetry()` of a key of a group with translations: the key of its Patterson
/// symmetry, a member of the class of its family.
#[pyfunction]
pub(crate) fn key_patterson_symmetry<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(family, "patterson_symmetry", affine, |K, _OPERATION| {
        Ok(at::<K>(position)?.patterson_symmetry().object(py)?)
    })
}

/// `bravais_lattice()` of a plane group: its Bravais lattice, a member of `PlaneBravaisLattice`.
#[pyfunction]
pub(crate) fn plane_group_bravais_lattice(
    py: Python<'_>,
    position: usize,
) -> PyResult<Bound<'_, PyAny>> {
    Ok(at::<PlaneGroup>(position)?.bravais_lattice().object(py)?)
}

/// `centring_translations()` of a plane group: the centring translations of its lattice, exact
/// vectors.
#[pyfunction]
pub(crate) fn plane_group_centring_translations(
    py: Python<'_>,
    position: usize,
) -> PyResult<Bound<'_, PyAny>> {
    Ok(list(
        py,
        at::<PlaneGroup>(position)?.centring_translations().iter(),
        |t| vector_result(py, t),
    )?)
}

/// `crystal_class()` of a key: the crystal class of a magnetic point group or of a
/// black-and-white point group, its operations without time reversal.
#[pyfunction]
pub(crate) fn key_crystal_class<'py>(
    py: Python<'py>,
    family: &str,
    position: usize,
) -> PyResult<Bound<'py, PyAny>> {
    by_key!(family, "crystal_class", magnetic_keys, |K, _OPERATION| {
        Ok(at::<K>(position)?.crystal_class().object(py)?)
    })
}

/// `black_white_point_group()` of a magnetic point group: the key of a black-and-white group,
/// `None` for a white or a grey one.
#[pyfunction]
pub(crate) fn magnetic_point_group_black_white_point_group(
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
    // The key type is that of the variant, the crystal classes.
    let class = Key::from_py(crystal_class, place)?;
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
    // The key type is that of the variant, the crystal classes.
    let class = Key::from_py(crystal_class, place)?;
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
    // The key type is that of the variant, the black-and-white point groups.
    let group = Key::from_py(group, place)?;
    Ok(MagneticPointGroup::BlackWhite(group).object(py)?)
}

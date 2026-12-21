//! The keys of the families of the catalogue for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, rule K): `CrystalClass`, `MagneticPointGroup` (and the key of its subset
//! `BlackWhitePointGroup`), `PlanePointGroup` and `LinePointGroup`, and of the groups with
//! translations `PlaneGroup`, `FriezeGroup` and `LineGroup`. The key of an
//! instance and a key in a result cross the boundary as its ordinal, its 0-based position in `ALL`
//! (decision 23): the layer makes the singletons of the symbols that `crates/members.txt` holds,
//! in the order of `ALL`, and gives each the questions of the crate. The crate reads and writes
//! the symbols (`FromStr`, `Display`); a key within a value of fields that a caller passes (the
//! crystal class of an `Eigensymmetry`) is its symbol, read back exactly ([`key_of_symbol`]).
//! Every answer is the crate's.

use symcrys::lattices::{AxialSystem, UniqueAxis};
use symcrys::magnetic_point_groups::MagneticPointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::{CatalogueKey, Setting, SettingQuery};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::rationals_result;
use crate::boundary::{
    Refusal, count_result, index_of, number, order, remedy_of_argument, text, type_of,
};
use crate::conversion::js_number;
use crate::flat::Flat;
use crate::names::{Named, member};
use crate::settings::every_family;

/// Calls `$body` as [`by_family!`](crate::settings::by_family) with the key type `$K` of a family
/// that the call serves (`$families`, [`served!`](crate::settings::served)), `$op` the operation
/// of the class of that key, `Class.method`.
macro_rules! by_key {
    ($family:expr, $method:literal, $families:ident, |$K:ident, $op:ident| $body:expr) => {
        $crate::settings::every_family!(
            settings::by_family,
            key,
            $method,
            $families,
            $family,
            |$K, _N, $op| $body
        )
    };
}

/// A family that the call does not serve: the layer passes the family of the key it holds and
/// refuses a method that the family lacks before it calls (decision 23), so that this is a
/// mismatch, which no caller causes.
pub(crate) fn not_of(family: &str, operation: &str) -> Refusal {
    Refusal::mismatch(
        operation,
        format!("the crate asks this of no group of the family {family}"),
    )
}

/// The key whose ordinal, its 0-based position in `ALL`, an instance passes as `name`: the layer
/// passes the position of a singleton it holds, made in the order of `ALL`, so that a value that
/// is no position in `ALL` is a mismatch, which no caller causes.
pub(crate) fn key<K: CatalogueKey>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<K, Refusal> {
    let Some(x) = value.as_f64() else {
        return Err(Refusal::mismatch(
            operation,
            format!(
                "the position of {name} must be a number, not {}",
                type_of(value)
            ),
        ));
    };
    index_of(x, name, operation)
        .ok()
        .and_then(|position| K::ALL.get(position).copied())
        .ok_or_else(|| {
            Refusal::mismatch(
                operation,
                format!(
                    "the position of {name} is {}, and the family has {} keys",
                    js_number(x),
                    K::ALL.len()
                ),
            )
        })
}

/// The key whose symbol, as the crate writes it, a caller passes as `name` in a value of fields
/// (the crystal class of an `Eigensymmetry`, written as its symbol in its JSON form): a
/// `TypeError` for any other text.
pub(crate) fn key_of_symbol<K: CatalogueKey + std::fmt::Display>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<K, Refusal> {
    let symbol = text(value, name, operation)?;
    K::ALL
        .iter()
        .copied()
        .find(|k| k.to_string() == symbol)
        .ok_or_else(|| {
            Refusal::Type(format!(
                "{operation}: {name} is '{symbol}', no symbol of a key as the crate writes it"
            ))
        })
}

/// A key of a result of `operation` as its ordinal, its 0-based position in `ALL`, which the layer
/// reads as the singleton at that position.
pub(crate) fn key_result<K: CatalogueKey>(k: K, operation: &'static str) -> Result<f64, Refusal> {
    count_result(k.ordinal(), operation)
}

/// The number of a setting, counted from 1, which an instance of `Setting` passes.
pub(crate) fn number_given(value: &JsValue, operation: &'static str) -> Result<usize, Refusal> {
    index_of(
        number(value, "the number of the setting", operation)?,
        "the number of the setting",
        operation,
    )
}

/// The number of a setting, counted from 1, as a `number`.
pub(crate) fn number_result<K: CatalogueKey>(
    setting: Setting<K>,
    operation: &'static str,
) -> Result<f64, Refusal> {
    count_result(setting.number(), operation)
}

/// `K.of(symbol)`: the ordinal of the key that the crate reads.
///
/// # Errors
///
/// A `TypeError` for a text that is no string; the crate's refusal of the text.
#[wasm_bindgen]
pub fn key_of(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] symbol: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "of", keys, |K, OPERATION| {
        let read: K = text(symbol, "the symbol", OPERATION)?
            .parse()
            .map_err(Refusal::of(OPERATION))?;
        Ok(key_result(read, OPERATION)?)
    })
}

/// `K.compare(a, b)`: -1, 0 or 1 by the crate's order of the keys.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
pub fn key_compare(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
) -> Result<i32, JsValue> {
    by_key!(family, "compare", keys, |K, OPERATION| {
        let a: K = key(a, "a", OPERATION)?;
        let b: K = key(b, "b", OPERATION)?;
        Ok(order(&a, &b))
    })
}

/// `ordinal()`: the 0-based position of the key in the order of its family.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_ordinal(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "ordinal", keys, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(count_result(k.ordinal(), OPERATION)?)
    })
}

/// `order()`: the order of the group.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_order(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "order", point, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(count_result(k.order(), OPERATION)?)
    })
}

/// The predicate `$method` of the key, `$name` in TypeScript.
macro_rules! predicate {
    ($f:ident, $method:ident, $name:literal) => {
        #[doc = concat!("`", $name, "()` of a key.")]
        ///
        /// # Errors
        ///
        /// An `Error` for an ordinal of no key, which the layer never passes.
        #[wasm_bindgen]
        pub fn $f(
            #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
        ) -> Result<bool, JsValue> {
            by_key!(family, $name, point, |K, OPERATION| {
                let k: K = key(ordinal, "the key", OPERATION)?;
                Ok(k.$method())
            })
        }
    };
}

predicate!(
    key_is_centrosymmetric,
    is_centrosymmetric,
    "isCentrosymmetric"
);
predicate!(key_is_polar, is_polar, "isPolar");
predicate!(key_is_enantiomorphic, is_enantiomorphic, "isEnantiomorphic");

/// `laueClass()`: the ordinal of the Laue class.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_laue_class(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "laueClass", point, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(key_result(k.laue_class(), OPERATION)?)
    })
}

/// `settings()`: the 1-based indices of the settings of the group, in their order.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_settings(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_key!(family, "settings", every, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        let indices = k
            .settings()
            .iter()
            .map(|s| number_result(*s, OPERATION))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Flat::of(&indices, OPERATION)?)
    })
}

/// `standardSetting()`: the number of the standard setting, 1.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_standard_setting(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "standardSetting", every, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(number_result(k.standard_setting(), OPERATION)?)
    })
}

/// `setting(number)`: the number of the setting with the number given, which the crate checks.
///
/// # Errors
///
/// A `TypeError` for a number that is no integer; a `RangeError` for a negative number; the
/// crate's refusal of a number of no setting; an `Error` for an ordinal of no key, which the
/// layer never passes.
#[wasm_bindgen]
pub fn key_setting(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "setting", every, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        let n = number_given(number, OPERATION)?;
        let setting = k.setting(n).map_err(Refusal::of(OPERATION))?;
        Ok(number_result(setting, OPERATION)?)
    })
}

/// The symbol `value` of the options of `settingWith`, as the layer passes it: `None` for
/// `undefined`, a `TypeError` for a value that is no string.
fn symbol_option(value: &JsValue, operation: &'static str) -> Result<Option<String>, Refusal> {
    if value.is_undefined() {
        return Ok(None);
    }
    text(value, "the option symbol", operation).map(Some)
}

/// The member `value`, the option `name` of `settingWith`, as the layer passes it: `None` for
/// `undefined`, a `TypeError` for a value that is no name of a member.
fn member_option<T: Named>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Option<T>, Refusal> {
    if value.is_undefined() {
        return Ok(None);
    }
    member(value, &format!("the option {name}"), operation).map(Some)
}

/// `settingWith({ symbol, axes, uniqueAxis })` of a crystal class or a magnetic point group: the
/// number of the setting the crate selects. The layer reads the options object (`options()` of
/// `ts/arguments.ts`) and passes each option.
///
/// # Errors
///
/// A `TypeError` for an option of the wrong type; the crate's refusals of the selection; an
/// `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_setting_with_axes(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] symbol: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] axes: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] unique_axis: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "settingWith", axes_query, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        let mut selection = SettingQuery::new();
        let symbol = symbol_option(symbol, OPERATION)?;
        if let Some(symbol) = symbol.as_deref() {
            selection = selection.symbol(symbol);
        }
        if let Some(axes) = member_option::<AxialSystem>(axes, "axes", OPERATION)? {
            selection = selection.axes(axes);
        }
        if let Some(axis) = member_option::<UniqueAxis>(unique_axis, "uniqueAxis", OPERATION)? {
            selection = selection.unique_axis(axis);
        }
        let setting = k.setting_with(selection).map_err(Refusal::of(OPERATION))?;
        Ok(number_result(setting, OPERATION)?)
    })
}

/// `settingWith({ symbol })` of a key whose only option is the symbol (every family but those of
/// space, [`key_setting_with_axes`]): the number of the setting the crate selects.
/// The layer reads the options object and passes the symbol.
///
/// # Errors
///
/// A `TypeError` for a symbol that is no string; the crate's refusals of the selection; an
/// `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_setting_with(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string | undefined")] symbol: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "settingWith", symbol_query, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        let mut selection = SettingQuery::new();
        let symbol = symbol_option(symbol, OPERATION)?;
        if let Some(symbol) = symbol.as_deref() {
            selection = selection.symbol(symbol);
        }
        let setting = k.setting_with(selection).map_err(Refusal::of(OPERATION))?;
        Ok(number_result(setting, OPERATION)?)
    })
}

/// The tensor properties of the groups of a family of space, of the type of its time reversal:
/// [`TensorProperty`](symcrys::TensorProperty) of the crystal classes,
/// [`MagneticTensorProperty`](symcrys::MagneticTensorProperty) of the magnetic point groups.
trait Properties: Copy {
    /// The property.
    type Property: Named;
    /// Whether the group allows the property.
    fn allows(self, property: Self::Property) -> bool;
    /// The properties the group allows.
    fn allowed(self) -> &'static [Self::Property];
}

/// [`Properties`] of the point groups of space of the list, by their kind.
macro_rules! properties {
    ([$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $($crate::keys::property!($kind $(of $whole)?, $n, $T);)+
    };
}
pub(crate) use properties;

/// [`Properties`] of the key type `$T` of a family of the kind `$kind` and the dimension `$n`:
/// [`TensorProperty`](symcrys::TensorProperty) of the point groups of space without time
/// reversal, [`MagneticTensorProperty`](symcrys::MagneticTensorProperty) of the magnetic ones,
/// none of another family.
macro_rules! property {
    (point, 3, $T:ty) => {
        $crate::keys::property!(@ symcrys::TensorProperty, $T);
    };
    (magnetic, 3, $T:ty) => {
        $crate::keys::property!(@ symcrys::MagneticTensorProperty, $T);
    };
    (@ $P:ty, $T:ty) => {
        impl Properties for $T {
            type Property = $P;
            fn allows(self, property: Self::Property) -> bool {
                self.allows_property(property)
            }
            fn allowed(self) -> &'static [Self::Property] {
                self.allowed_properties()
            }
        }
    };
    ($kind:ident $(of $whole:ident)?, $n:tt, $T:ty) => {};
}
pub(crate) use property;

every_family!(keys::properties);

/// `schoenfliesSymbol()` of a crystal class or a magnetic point group.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_schoenflies_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    by_key!(family, "schoenfliesSymbol", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.schoenflies_symbol().to_owned())
    })
}

/// `shubnikovSymbol()` of a crystal class or a magnetic point group.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_shubnikov_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    by_key!(family, "shubnikovSymbol", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.shubnikov_symbol().to_owned())
    })
}

/// `allowsProperty(property)` of a crystal class or a magnetic point group, of a property of the
/// type of the family.
///
/// # Errors
///
/// A `TypeError` for a property of no member of the type of the family; an `Error` for an
/// ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_allows_property(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] property: &JsValue,
) -> Result<bool, JsValue> {
    by_key!(family, "allowsProperty", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.allows(member(property, "property", OPERATION)?))
    })
}

/// `allowedProperties()` of a crystal class or a magnetic point group, by the names of the
/// variants.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_allowed_properties(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<String>, JsValue> {
    by_key!(family, "allowedProperties", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.allowed().iter().map(|p| p.name().to_owned()).collect())
    })
}

/// `crystalSystem()` of a crystal class or a magnetic point group, by the name of its variant.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_crystal_system(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    by_key!(family, "crystalSystem", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.crystal_system().name().to_owned())
    })
}

/// `latticeSystems()` of a crystal class or a magnetic point group, by the names of the variants.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn space_lattice_systems(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<String>, JsValue> {
    by_key!(family, "latticeSystems", space, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.lattice_systems()
            .iter()
            .map(|s| s.name().to_owned())
            .collect())
    })
}

/// `crystalClass()` of a magnetic point group or a black-and-white point group: the ordinal of
/// its crystal class, the group with time reversal dropped.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_crystal_class(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "crystalClass", magnetic_keys, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(key_result(k.crystal_class(), OPERATION)?)
    })
}

/// `kind` of a magnetic point group: the name of its variant, `White`, `Grey` or `BlackWhite`.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn magnetic_point_group_kind(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    let k: MagneticPointGroup = key(ordinal, "the key", "MagneticPointGroup.kind")?;
    Ok(match k {
        MagneticPointGroup::White(_) => "White",
        MagneticPointGroup::Grey(_) => "Grey",
        MagneticPointGroup::BlackWhite(_) => "BlackWhite",
    }
    .to_owned())
}

/// `MagneticPointGroup.white(crystalClass)` and `MagneticPointGroup.grey(crystalClass)`
/// (`grey`): the ordinal of the white or the grey group of a crystal class, the variants of the
/// crate.
///
/// # Errors
///
/// An `Error` for an ordinal of no crystal class, which the layer never passes.
#[wasm_bindgen]
pub fn magnetic_point_group_of_class(
    #[wasm_bindgen(unchecked_param_type = "number")] crystal_class: &JsValue,
    grey: bool,
) -> Result<f64, JsValue> {
    let operation = if grey {
        "MagneticPointGroup.grey"
    } else {
        "MagneticPointGroup.white"
    };
    // The key type is that of the variant, the crystal classes.
    let class = key(crystal_class, "the crystal class", operation)?;
    let group = if grey {
        MagneticPointGroup::Grey(class)
    } else {
        MagneticPointGroup::White(class)
    };
    Ok(key_result(group, operation)?)
}

/// `MagneticPointGroup.blackWhite(group)`: the ordinal of the black-and-white group, the variant
/// of the crate.
///
/// # Errors
///
/// An `Error` for an ordinal of no black-and-white group, which the layer never passes.
#[wasm_bindgen]
pub fn magnetic_point_group_black_white(
    #[wasm_bindgen(unchecked_param_type = "number")] group: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "MagneticPointGroup.blackWhite";
    // The key type is that of the variant, the black-and-white point groups.
    let group = MagneticPointGroup::BlackWhite(key(group, "the black-and-white group", OPERATION)?);
    Ok(key_result(group, OPERATION)?)
}

/// `blackWhitePointGroup()` of a magnetic point group: the ordinal of the black-and-white point
/// group the group is, an option, none for a white or a grey group.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn magnetic_point_group_black_white_point_group(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "MagneticPointGroup.blackWhitePointGroup";
    let k: MagneticPointGroup = key(ordinal, "the key", OPERATION)?;
    let group = k
        .black_white_point_group()
        .map(|g| key_result(g, OPERATION))
        .transpose()?;
    Ok(Flat::of(&group, OPERATION)?)
}

/// `K.fromJSON(json)`: the ordinal of the key that the crate reads from the JSON form, the symbol.
///
/// # Errors
///
/// A `TypeError` for a JSON form that is no string; the crate's refusal of the text.
#[wasm_bindgen]
pub fn key_from_json(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "fromJSON", keys, |K, OPERATION| {
        let read: K = text(json, "the JSON form, the symbol,", OPERATION)?
            .parse()
            .map_err(Refusal::of(OPERATION))?;
        Ok(key_result(read, OPERATION)?)
    })
}

/// The ordinal of the key of the JSON form of a result that a reader of the family the caller
/// names reads (`Identified.fromJSON(K, json)` and its kin, whose errors name the outer reader):
/// the crate's refusal of the symbol, with the families in which the crate reads it where it reads
/// it in others.
///
/// # Errors
///
/// A `TypeError` for a JSON form that is no string; the crate's refusal of the text.
#[wasm_bindgen]
pub fn key_of_result_from_json(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "fromJSON", every, |K, OPERATION| {
        let input = text(json, "the JSON form, the symbol,", OPERATION)?;
        let read: K = input.parse().map_err(|e| {
            Refusal::of(OPERATION)(e).remedied(|| {
                remedy_of_argument(
                    "the family",
                    &every_family!(settings::families_where, every, |F| input
                        .parse::<F>()
                        .is_ok()),
                )
            })
        })?;
        Ok(key_result(read, OPERATION)?)
    })
}

/// `crystalSystem()` of a plane point group, a plane group or a frieze group, by the name of its
/// variant.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn plane_crystal_system(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    by_key!(family, "crystalSystem", plane, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.crystal_system().name().to_owned())
    })
}

/// `latticeSystems()` of a plane point group, by the names of the variants.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn plane_lattice_systems(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<String>, JsValue> {
    by_key!(family, "latticeSystems", plane_point, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.lattice_systems()
            .iter()
            .map(|s| s.name().to_owned())
            .collect())
    })
}

/// `number()` of a group with translations: its number in its family.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_number(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<u8, JsValue> {
    by_key!(family, "number", affine, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(k.number())
    })
}

/// `pattersonSymmetry()` of a group with translations: the ordinal of its Patterson symmetry.
///
/// # Errors
///
/// An `Error` for an ordinal of no key, which the layer never passes.
#[wasm_bindgen]
pub fn key_patterson_symmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(family, "pattersonSymmetry", affine, |K, OPERATION| {
        let k: K = key(ordinal, "the key", OPERATION)?;
        Ok(key_result(k.patterson_symmetry(), OPERATION)?)
    })
}

/// `bravaisLattice()` of a plane group, by the name of its variant.
///
/// # Errors
///
/// An `Error` for an ordinal of no plane group, which the layer never passes.
#[wasm_bindgen]
pub fn plane_group_bravais_lattice(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    let k: PlaneGroup = key(ordinal, "the key", "PlaneGroup.bravaisLattice")?;
    Ok(k.bravais_lattice().name().to_owned())
}

/// `centringTranslations()` of a plane group: the parts of the rationals of each translation.
///
/// # Errors
///
/// An `Error` for an ordinal of no plane group, which the layer never passes.
#[wasm_bindgen]
pub fn plane_group_centring_translations(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "PlaneGroup.centringTranslations";
    let k: PlaneGroup = key(ordinal, "the key", OPERATION)?;
    let translations = k
        .centring_translations()
        .iter()
        .map(|t| rationals_result(*t.components(), OPERATION))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Flat::of(&translations, OPERATION)?)
}

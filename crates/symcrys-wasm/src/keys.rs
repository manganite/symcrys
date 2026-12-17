//! The keys of the families of the catalogue for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, rule K): `CrystalClass`, `PlanePointGroup` and `LinePointGroup`, and of
//! the groups with translations `PlaneGroup`, `FriezeGroup` and `LineGroup`. The key of an
//! instance and a key in a result cross the boundary as its ordinal, its 0-based position in `ALL`
//! (decision 23): the layer makes the singletons of the symbols that `crates/members.txt` holds,
//! in the order of `ALL`, and gives each the questions of the crate. The crate reads and writes
//! the symbols (`FromStr`, `Display`); a key within a value of fields that a caller passes (the
//! crystal class of an `Eigensymmetry`) is its symbol, read back exactly ([`key_of_symbol`]).
//! Every answer is the crate's.

use std::collections::BTreeMap;
use symcrys::crystal_classes::{CrystalClass, LatticeAxes, UniqueAxis};
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CatalogueKey, Setting, SettingQuery};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{Item, rationals_result};
use crate::boundary::{
    Refusal, count_result, index_of, number, order, serde_reason, text, type_of,
};
use crate::flat::Flat;
use crate::names::{Named, member};

/// Calls `$body` with the key type `$K` of the family that `$family` names, one of `[$name, …]`,
/// and `$op` the operation of the class of that key, `Class.method`; a family not among them is
/// a `TypeError`.
macro_rules! by_key {
    ($family:expr, $method:literal, [$($name:ident),+ $(,)?], |$K:ident, $op:ident| $body:expr) => {{
        let family = $crate::boundary::text($family, "the family", concat!("key.", $method))?;
        match family.as_str() {
            $(stringify!($name) => {
                type $K = $name;
                const $op: &str = concat!(stringify!($name), ".", $method);
                $body
            })+
            other => Err($crate::keys::not_of(other, concat!("key.", $method)).into()),
        }
    }};
}

/// A family that the call does not serve: the layer passes the family of the key it holds, so
/// that this names a key of a family whose question the crate does not ask.
pub(crate) fn not_of(family: &str, operation: &str) -> Refusal {
    Refusal::Type(format!(
        "{operation}: the crate asks this of no group of the family {family}"
    ))
}

/// The key whose ordinal, its 0-based position in `ALL`, an instance passes as `name`: the layer
/// passes the position of a singleton it holds, made in the order of `ALL`. A `TypeError` for a
/// value that is no integer, a `RangeError` for a position beyond `ALL`.
pub(crate) fn key<K: CatalogueKey>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<K, Refusal> {
    let position = index_of(number(value, name, operation)?, name, operation)?;
    K::ALL.get(position).copied().ok_or_else(|| {
        Refusal::Range(format!(
            "{operation}: {name} is {position}, the position of no key of the family, which has {}",
            K::ALL.len()
        ))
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

/// The setting of `key` with the 1-based `index`, which an instance of `Setting` passes.
pub(crate) fn index_given(value: &JsValue, operation: &'static str) -> Result<usize, Refusal> {
    index_of(
        number(value, "the index", operation)?,
        "the index",
        operation,
    )
}

/// The 1-based index of a setting as a `number`.
pub(crate) fn index_result<K: CatalogueKey>(
    setting: Setting<K>,
    operation: &'static str,
) -> Result<f64, Refusal> {
    count_result(setting.index(), operation)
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
    by_key!(
        family,
        "of",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let read: K = text(symbol, "the symbol", OPERATION)?
                .parse()
                .map_err(Refusal::of(OPERATION))?;
            Ok(key_result(read, OPERATION)?)
        }
    )
}

/// `K.compare(a, b)`: -1, 0 or 1 by the crate's order of the keys.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
pub fn key_compare(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
) -> Result<i32, JsValue> {
    by_key!(
        family,
        "compare",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let a: K = key(a, "a", OPERATION)?;
            let b: K = key(b, "b", OPERATION)?;
            Ok(order(&a, &b))
        }
    )
}

/// `ordinal()`: the 0-based position of the key in the order of its family.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_ordinal(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "ordinal",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(count_result(k.ordinal(), OPERATION)?)
        }
    )
}

/// `order()`: the order of the group.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_order(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "order",
        [CrystalClass, PlanePointGroup, LinePointGroup],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(count_result(k.order(), OPERATION)?)
        }
    )
}

/// The predicate `$method` of the key, `$name` in TypeScript.
macro_rules! predicate {
    ($f:ident, $method:ident, $name:literal) => {
        #[doc = concat!("`", $name, "()` of a key.")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
        #[wasm_bindgen]
        pub fn $f(
            #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
        ) -> Result<bool, JsValue> {
            by_key!(
                family,
                $name,
                [CrystalClass, PlanePointGroup, LinePointGroup],
                |K, OPERATION| {
                    let k: K = key(ordinal, "the key", OPERATION)?;
                    Ok(k.$method())
                }
            )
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
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_laue_class(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "laueClass",
        [CrystalClass, PlanePointGroup, LinePointGroup],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(key_result(k.laue_class(), OPERATION)?)
        }
    )
}

/// `settings()`: the 1-based indices of the settings of the group, in their order.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_settings(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_key!(
        family,
        "settings",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            let indices = k
                .settings()
                .iter()
                .map(|s| index_result(*s, OPERATION))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Flat::of(&indices, OPERATION)?)
        }
    )
}

/// `defaultSetting()`: the index of the default setting, 1.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_default_setting(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "defaultSetting",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(index_result(k.default_setting(), OPERATION)?)
        }
    )
}

/// `setting(index)`: the index of the setting with the 1-based index given, which the crate
/// checks.
///
/// # Errors
///
/// A `TypeError` for an ordinal or an index that is no integer; a `RangeError` for an ordinal of
/// no key or a negative index; the crate's refusal of an index of no setting.
#[wasm_bindgen]
pub fn key_setting(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "setting",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            let index = index_given(index, OPERATION)?;
            let setting = k.setting(index).map_err(Refusal::of(OPERATION))?;
            Ok(index_result(setting, OPERATION)?)
        }
    )
}

/// The criteria of a query of a setting, as the options object of `settingWith` names them.
#[derive(Default)]
struct Criteria {
    symbol: Option<String>,
    axes: Option<LatticeAxes>,
    unique_axis: Option<UniqueAxis>,
}

/// The criteria of the query `value` of `operation`, of those named `known` (the criteria of the
/// family): none where the caller passes none (`undefined`), a criterion `undefined` as none; a
/// `TypeError` for a value that is no object, a criterion the family does not know and a value of
/// a criterion of the wrong type.
fn criteria(value: &JsValue, known: &[&str], operation: &'static str) -> Result<Criteria, Refusal> {
    let mut found = Criteria::default();
    if value.is_undefined() {
        return Ok(found);
    }
    if !value.is_object() || value.is_array() {
        return Err(Refusal::Type(format!(
            "{operation}: the query must be an object, not {}",
            type_of(value)
        )));
    }
    let entries: BTreeMap<String, Item> = serde_wasm_bindgen::from_value(value.clone())
        .map_err(|e| Refusal::Type(format!("{operation}: the query: {}", serde_reason(&e))))?;
    for (name, item) in &entries {
        if !known.contains(&name.as_str()) {
            return Err(Refusal::Type(format!(
                "{operation}: the query has no criterion {name}: the criteria of the family are {}",
                known.join(", ")
            )));
        }
        if item.0.is_undefined() {
            continue;
        }
        match name.as_str() {
            "symbol" => found.symbol = Some(text(&item.0, "the symbol of the query", operation)?),
            "axes" => found.axes = Some(member(&item.0, "the axes of the query", operation)?),
            _ => {
                found.unique_axis =
                    Some(member(&item.0, "the unique axis of the query", operation)?);
            }
        }
    }
    Ok(found)
}

/// `settingWith(query)` of a crystal class: the index of the setting the crate selects.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer or a query that is no object of the criteria
/// `symbol`, `axes` and `uniqueAxis`; a `RangeError` for an ordinal of no key; the crate's
/// refusals of the query.
#[wasm_bindgen]
pub fn crystal_class_setting_with(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] query: &JsValue,
) -> Result<f64, JsValue> {
    const OPERATION: &str = "CrystalClass.settingWith";
    let k: CrystalClass = key(ordinal, "the key", OPERATION)?;
    let q = criteria(query, &["symbol", "axes", "uniqueAxis"], OPERATION)?;
    let mut selection = SettingQuery::new();
    if let Some(symbol) = q.symbol.as_deref() {
        selection = selection.symbol(symbol);
    }
    if let Some(axes) = q.axes {
        selection = selection.axes(axes);
    }
    if let Some(axis) = q.unique_axis {
        selection = selection.unique_axis(axis);
    }
    let setting = k.setting_with(selection).map_err(Refusal::of(OPERATION))?;
    Ok(index_result(setting, OPERATION)?)
}

/// `settingWith(query)` of a key whose only criterion is the symbol (every family but the crystal
/// classes): the index of the setting the crate selects.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer or a query that is no object of the criterion
/// `symbol`; a `RangeError` for an ordinal of no key; the crate's refusals of the query.
#[wasm_bindgen]
pub fn key_setting_with(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] query: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "settingWith",
        [
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            let q = criteria(query, &["symbol"], OPERATION)?;
            let mut selection = SettingQuery::new();
            if let Some(symbol) = q.symbol.as_deref() {
                selection = selection.symbol(symbol);
            }
            let setting = k.setting_with(selection).map_err(Refusal::of(OPERATION))?;
            Ok(index_result(setting, OPERATION)?)
        }
    )
}

/// `schoenflies()` of a crystal class.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_schoenflies(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    let k: CrystalClass = key(ordinal, "the key", "CrystalClass.schoenflies")?;
    Ok(k.schoenflies().to_owned())
}

/// `shubnikov()` of a crystal class.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_shubnikov(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    let k: CrystalClass = key(ordinal, "the key", "CrystalClass.shubnikov")?;
    Ok(k.shubnikov().to_owned())
}

/// `allowsProperty(property)` of a crystal class.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer or a property that is no `TensorProperty`; a
/// `RangeError` for an ordinal of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_allows_property(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] property: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "CrystalClass.allowsProperty";
    let k: CrystalClass = key(ordinal, "the key", OPERATION)?;
    let property = member(property, "the property", OPERATION)?;
    Ok(k.allows_property(property))
}

/// `allowedProperties()` of a crystal class, by the names of the variants.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_allowed_properties(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<String>, JsValue> {
    let k: CrystalClass = key(ordinal, "the key", "CrystalClass.allowedProperties")?;
    Ok(k.allowed_properties()
        .iter()
        .map(|p| p.name().to_owned())
        .collect())
}

/// `crystalSystem()` of a crystal class, by the name of its variant.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_crystal_system(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    let k: CrystalClass = key(ordinal, "the key", "CrystalClass.crystalSystem")?;
    Ok(k.crystal_system().name().to_owned())
}

/// `latticeSystems()` of a crystal class, by the names of the variants.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no crystal class.
#[wasm_bindgen]
pub fn crystal_class_lattice_systems(
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<Vec<String>, JsValue> {
    let k: CrystalClass = key(ordinal, "the key", "CrystalClass.latticeSystems")?;
    Ok(k.lattice_systems()
        .iter()
        .map(|s| s.name().to_owned())
        .collect())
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
    by_key!(
        family,
        "fromJSON",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| {
            let read: K = text(json, "the JSON form, the symbol,", OPERATION)?
                .parse()
                .map_err(Refusal::of(OPERATION))?;
            Ok(key_result(read, OPERATION)?)
        }
    )
}

/// `crystalSystem()` of a plane point group, a plane group or a frieze group, by the name of its
/// variant.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn plane_crystal_system(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<String, JsValue> {
    by_key!(
        family,
        "crystalSystem",
        [PlanePointGroup, PlaneGroup, FriezeGroup],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(k.crystal_system().name().to_owned())
        }
    )
}

/// `number()` of a group with translations: its number in its family.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_number(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<u8, JsValue> {
    by_key!(
        family,
        "number",
        [PlaneGroup, FriezeGroup, LineGroup],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(k.number())
        }
    )
}

/// `pattersonSymmetry()` of a group with translations: the ordinal of its Patterson symmetry.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no key.
#[wasm_bindgen]
pub fn key_patterson_symmetry(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] ordinal: &JsValue,
) -> Result<f64, JsValue> {
    by_key!(
        family,
        "pattersonSymmetry",
        [PlaneGroup, FriezeGroup, LineGroup],
        |K, OPERATION| {
            let k: K = key(ordinal, "the key", OPERATION)?;
            Ok(key_result(k.patterson_symmetry(), OPERATION)?)
        }
    )
}

/// `bravaisLattice()` of a plane group, by the name of its variant.
///
/// # Errors
///
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no plane group.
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
/// A `TypeError` for an ordinal that is no integer, a `RangeError` for one of no plane group.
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

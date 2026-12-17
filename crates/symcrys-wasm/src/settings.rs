//! The settings of the families of the catalogue for the class `Setting` of the layer in TypeScript
//! (`crates/MAPPING.md`, "Keys and settings", rule K, decision 3): a setting holds its key and its
//! 1-based index, which pass the boundary with each question and by which the native module asks
//! the crate for the setting (`setting(index)` of the key); every answer is the crate's.

use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;
use symcrys::{CellAngle, CellParameter, CellRestrictions, Matrix, Setting};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, count_result, remedy_of_argument, text};
use crate::flat::{Flat, encode_fields};
use crate::names::{Member, Named};
use crate::operations;

/// Calls `$body` with the key type `$K` of the family that `$family` names, one of `[$name, …]`,
/// and `$op` the operation `Setting.method`; a family not among them is a `TypeError`.
macro_rules! by_setting {
    ($family:expr, $method:literal, [$($name:ident),+ $(,)?], |$K:ident, $op:ident| $body:expr) => {{
        const $op: &str = concat!("Setting.", $method);
        let family = $crate::boundary::text($family, "the family", $op)?;
        match family.as_str() {
            $(stringify!($name) => {
                type $K = $name;
                $body
            })+
            other => Err($crate::keys::not_of(other, $op).into()),
        }
    }};
}

/// Calls `$body` with the key type `$K` of the family that `$family` names, one of those listed as
/// `"Name" => Type, dimension`, `$N` the dimension of its groups and `$op` the operation
/// `Setting.method`; another family is a `TypeError`.
macro_rules! by_family {
    ($family:expr, $method:literal, [$($name:literal => $T:ty, $n:literal);+ $(;)?],
     |$K:ident, $N:ident, $op:ident| $body:expr) => {{
        const $op: &str = concat!("Setting.", $method);
        let family = $crate::boundary::text($family, "the family", $op)?;
        match family.as_str() {
            $($name => {
                type $K = $T;
                const $N: usize = $n;
                $body
            })+
            other => Err($crate::keys::not_of(other, $op).into()),
        }
    }};
}
pub(crate) use by_family;

/// Calls `$body` as [`by_family!`] for the families of the point groups: the crystal classes, the
/// plane point groups and the point groups of the line.
macro_rules! by_point_setting {
    ($family:expr, $method:literal, |$K:ident, $N:ident, $op:ident| $body:expr) => {
        $crate::settings::by_family!($family, $method, [
            "CrystalClass" => symcrys::crystal_classes::CrystalClass, 3;
            "PlanePointGroup" => symcrys::plane_point_groups::PlanePointGroup, 2;
            "LinePointGroup" => symcrys::line_point_groups::LinePointGroup, 1;
        ], |$K, $N, $op| $body)
    };
}
pub(crate) use by_point_setting;

/// Calls `$body` as [`by_family!`] for the families of the groups with translations: the plane
/// groups, the frieze groups and the line groups.
macro_rules! by_affine_setting {
    ($family:expr, $method:literal, |$K:ident, $N:ident, $op:ident| $body:expr) => {
        $crate::settings::by_family!($family, $method, [
            "PlaneGroup" => symcrys::plane_groups::PlaneGroup, 2;
            "FriezeGroup" => symcrys::frieze_groups::FriezeGroup, 2;
            "LineGroup" => symcrys::line_groups::LineGroup, 1;
        ], |$K, $N, $op| $body)
    };
}
pub(crate) use by_affine_setting;

/// The families the package binds, each as `"Name" => Type, dimension`: the one list of them,
/// passed as the first argument to the macro `$m` of this module, before `$args`.
macro_rules! every_family {
    ($m:ident, $($args:tt)*) => {
        $crate::settings::$m!([
            "CrystalClass" => symcrys::crystal_classes::CrystalClass, 3;
            "PlanePointGroup" => symcrys::plane_point_groups::PlanePointGroup, 2;
            "LinePointGroup" => symcrys::line_point_groups::LinePointGroup, 1;
            "PlaneGroup" => symcrys::plane_groups::PlaneGroup, 2;
            "FriezeGroup" => symcrys::frieze_groups::FriezeGroup, 2;
            "LineGroup" => symcrys::line_groups::LineGroup, 1;
        ], $($args)*)
    };
}
pub(crate) use every_family;

/// [`by_family!`] with the list of families first, for [`every_family!`].
macro_rules! by_family_in {
    ([$($list:tt)*], $family:expr, $method:literal, |$K:ident, $N:ident, $op:ident| $body:expr) => {
        $crate::settings::by_family!($family, $method, [$($list)*], |$K, $N, $op| $body)
    };
}
pub(crate) use by_family_in;

/// The names of the families of the list in which `$reads` holds of their key type `$K`: for the
/// sentence on the argument `family` of a refusal, each asked of the crate.
macro_rules! families_where {
    ([$($name:literal => $T:ty, $n:literal);+ $(;)?], |$K:ident| $reads:expr) => {{
        let mut found: Vec<String> = Vec::new();
        $({
            type $K = $T;
            if $reads {
                found.push($name.to_owned());
            }
        })+
        found
    }};
}
pub(crate) use families_where;

/// Calls `$body` as [`by_family!`] for every family the package binds ([`every_family!`]).
macro_rules! by_any_setting {
    ($family:expr, $method:literal, |$K:ident, $N:ident, $op:ident| $body:expr) => {
        $crate::settings::every_family!(by_family_in, $family, $method, |$K, $N, $op| $body)
    };
}
pub(crate) use by_any_setting;

/// The setting of the key `$key` of the type `$K` with the index `$index`, which an instance of
/// `Setting` passes to `$op`.
macro_rules! setting_of {
    ($K:ty, $key:expr, $index:expr, $op:expr) => {{
        let k: $K = $crate::keys::key($key, "the key", $op)?;
        let index = $crate::keys::index_given($index, $op)?;
        k.setting(index)
            .map_err($crate::boundary::Refusal::of($op))?
    }};
}
pub(crate) use setting_of;

/// A setting as the fields of a flat result, in their order.
pub(crate) struct SettingParts {
    key: f64,
    index: f64,
}

encode_fields!(SettingParts { key, index });

impl SettingParts {
    /// The parts of `setting`, a result of `operation`.
    pub(crate) fn of<K: symbol::Symbol>(
        setting: Setting<K>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            key: crate::keys::key_result(setting.key(), operation)?,
            index: count_result(setting.index(), operation)?,
        })
    }
}

/// The keys whose settings pass the boundary.
pub(crate) mod symbol {
    use std::fmt::Display;

    use symcrys::CatalogueKey;

    /// A key written by its symbol.
    pub(crate) trait Symbol: CatalogueKey + Display {}

    impl<K: CatalogueKey + Display> Symbol for K {}
}

/// `Setting.parse(K, text)` and `Setting.fromJSON(K, json)`: the parts of the setting the crate
/// reads.
fn read<K: symbol::Symbol>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal>
where
    Setting<K>: std::str::FromStr<Err = symcrys::Error>,
{
    let setting: Setting<K> = text.parse().map_err(Refusal::of(operation))?;
    Flat::of(&SettingParts::of(setting, operation)?, operation)
}

/// `Setting.parse(K, text)`: the key and the index of the setting the crate reads from its text.
///
/// # Errors
///
/// A `TypeError` for a text that is no string; the crate's refusal of the text, with the
/// families in which the crate reads it where it reads it in others.
#[wasm_bindgen]
pub fn setting_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "parse", |K, _N, OPERATION| {
        let input = text(input, "the text", OPERATION)?;
        Ok(read_in_family::<K>(&input, OPERATION)?)
    })
}

/// The setting the crate reads from `text` in the family `K` that the caller names, with the
/// families in which the crate reads it where it reads it in others (`Setting.parse` and
/// `Setting.fromJSON`).
fn read_in_family<K: symbol::Symbol>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal>
where
    Setting<K>: std::str::FromStr<Err = symcrys::Error>,
{
    read::<K>(text, operation).map_err(|refusal| {
        refusal.remedied(|| {
            remedy_of_argument(
                "the family",
                &every_family!(families_where, |F| text.parse::<Setting<F>>().is_ok()),
            )
        })
    })
}

/// `Setting.fromJSON(K, json)`: the key and the index of the setting the crate reads from the
/// JSON form, its text.
///
/// # Errors
///
/// A `TypeError` for a JSON form that is no string; the crate's refusal of the text, with the
/// families in which the crate reads it where it reads it in others.
#[wasm_bindgen]
pub fn setting_from_json(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "fromJSON", |K, _N, OPERATION| {
        let input = text(json, "the JSON form, the text of a setting,", OPERATION)?;
        Ok(read_in_family::<K>(&input, OPERATION)?)
    })
}

/// `toString()` of `Setting`: the crate's text of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_to_string(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(
        family,
        "toString",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(setting_of!(K, key, index, OPERATION).to_string())
    )
}

/// `isDefault()` of `Setting`.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_is_default(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<bool, JsValue> {
    by_setting!(
        family,
        "isDefault",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(setting_of!(K, key, index, OPERATION).is_default())
    )
}

/// `symbol()` of `Setting`: the symbol of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(
        family,
        "symbol",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(setting_of!(K, key, index, OPERATION).symbol().to_owned())
    )
}

/// `fullSymbol()` of `Setting`: the full symbol of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_full_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(
        family,
        "fullSymbol",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(setting_of!(K, key, index, OPERATION)
            .full_symbol()
            .to_owned())
    )
}

/// `operations()` of `Setting`: the parts of the operations of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(
        family,
        "operations",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(operations::list(
            setting_of!(K, key, index, OPERATION).operations(),
            OPERATION
        )?)
    )
}

/// `generators()` of `Setting`: the parts of the generators of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_generators(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(
        family,
        "generators",
        [
            CrystalClass,
            PlanePointGroup,
            LinePointGroup,
            PlaneGroup,
            FriezeGroup,
            LineGroup
        ],
        |K, OPERATION| Ok(operations::list(
            setting_of!(K, key, index, OPERATION).generators(),
            OPERATION
        )?)
    )
}

/// `pointGroup()` of a setting of a group with translations: the key and the index of the setting
/// of its point group.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_point_group(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_affine_setting!(family, "pointGroup", |K, _N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        Ok(Flat::of(
            &SettingParts::of(setting.point_group(), OPERATION)?,
            OPERATION,
        )?)
    })
}

/// The rows of a matrix in floating point.
pub(crate) fn float_rows<const N: usize>(m: &Matrix<f64, N>) -> Vec<Vec<f64>> {
    m.rows().iter().map(|row| row.to_vec()).collect()
}

/// `latticeBasis()` of `Setting`: the Cartesian basis of the conventional cell, its vectors as
/// columns.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_lattice_basis(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(
        family,
        "latticeBasis",
        [CrystalClass, PlanePointGroup, LinePointGroup],
        |K, OPERATION| Ok(Flat::of(
            &float_rows(&setting_of!(K, key, index, OPERATION).lattice_basis()),
            OPERATION
        )?)
    )
}

/// [`CellRestrictions`] at the boundary, its parameters and angles by the names of their
/// variants (`CellRestrictions` in TypeScript).
struct Restrictions {
    parameters: Vec<Member<CellParameter>>,
    equal: Vec<Vec<Member<CellParameter>>>,
    fixed_angles: Vec<(Member<CellAngle>, f64)>,
    non_acute: Vec<Member<CellAngle>>,
}

encode_fields!(Restrictions {
    parameters,
    equal,
    fixed_angles,
    non_acute
});

impl From<CellRestrictions> for Restrictions {
    fn from(r: CellRestrictions) -> Self {
        Self {
            parameters: r.parameters.into_iter().map(Member).collect(),
            equal: r
                .equal
                .into_iter()
                .map(|set| set.into_iter().map(Member).collect())
                .collect(),
            fixed_angles: r
                .fixed_angles
                .into_iter()
                .map(|(angle, value)| (Member(angle), value))
                .collect(),
            non_acute: r.non_acute.into_iter().map(Member).collect(),
        }
    }
}

/// `cellRestrictions()` of `Setting`: the restrictions on the parameters of the conventional
/// cell.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_cell_restrictions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(
        family,
        "cellRestrictions",
        [CrystalClass, PlanePointGroup, LinePointGroup],
        |K, OPERATION| Ok(Flat::of(
            &Restrictions::from(setting_of!(K, key, index, OPERATION).cell_restrictions()),
            OPERATION
        )?)
    )
}

/// `axes()` of a setting of a crystal class, by the name of the variant; none outside the
/// trigonal and hexagonal classes.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_axes(
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Option<String>, JsValue> {
    const OPERATION: &str = "Setting.axes";
    let setting = setting_of!(CrystalClass, key, index, OPERATION);
    Ok(setting.axes().map(|a| a.name().to_owned()))
}

/// `uniqueAxis()` of a setting of a crystal class, by the name of the variant; none outside the
/// monoclinic classes.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_unique_axis(
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Option<String>, JsValue> {
    const OPERATION: &str = "Setting.uniqueAxis";
    let setting = setting_of!(CrystalClass, key, index, OPERATION);
    Ok(setting.unique_axis().map(|a| a.name().to_owned()))
}

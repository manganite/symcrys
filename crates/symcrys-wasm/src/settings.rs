//! The settings of the families of the catalogue for the class `Setting` of the layer in TypeScript
//! (`crates/MAPPING.md`, "Keys and settings", rule K, decision 3): a setting holds its key and its
//! number, which pass the boundary with each question and by which the native module asks
//! the crate for the setting (`setting(number)` of the key); every answer is the crate's.

use symcrys::lattices::{CellParameter, CellRestrictions};
use symcrys::{FamilyGroupMap, Matrix, Setting};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::boundary::{Refusal, count_result, remedy_of_argument, text};
use crate::flat::{Encode, Flat, encode_fields};
use crate::names::{Member, Named};
use crate::operations;

/// The families the package binds, each as `Name => Type, dimension, kind, query`: the kind
/// `point` for the point groups without time reversal, `magnetic` for the magnetic point groups
/// and `affine` for the groups with translations, the query the criteria of the selection of a
/// setting (`SettingQuery`), the `symbol` only or the symbol, the `axes` and the unique axis of
/// the groups of space; and the key of the black-and-white point groups, the kind `subset of` the
/// family whose keys it names, a subset of the magnetic point groups that ITC names, with a key
/// type of its own that converts into the family's (GUIDE.md §4, "No duplicates") and no
/// settings, the query `none`. The one list of them, of which every dispatch over the families of
/// the native module and every list of them is made, passed as the first argument to the macro
/// `$m` of this crate, named by its path in the crate, before `$args`.
macro_rules! every_family {
    ($($m:ident)::+ $(, $($args:tt)*)?) => {
        $crate::$($m)::+! {[
            CrystalClass => symcrys::crystal_classes::CrystalClass, 3, point, axes;
            MagneticPointGroup => symcrys::magnetic_point_groups::MagneticPointGroup, 3, magnetic, axes;
            PlanePointGroup => symcrys::plane_point_groups::PlanePointGroup, 2, point, symbol;
            LinePointGroup => symcrys::line_point_groups::LinePointGroup, 1, point, symbol;
            PlaneGroup => symcrys::plane_groups::PlaneGroup, 2, affine, symbol;
            FriezeGroup => symcrys::frieze_groups::FriezeGroup, 2, affine, symbol;
            LineGroup => symcrys::line_groups::LineGroup, 1, affine, symbol;
            BlackWhitePointGroup => symcrys::magnetic_point_groups::BlackWhitePointGroup, 3,
                subset of MagneticPointGroup, none;
        ] $(, $($args)*)?}
    };
}
pub(crate) use every_family;

/// Defines [`family_served!`] of the list, `$d` the token `$` of the macro it defines.
macro_rules! families_served {
    (
        [$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $d:tt
    ) => {
        /// [`served!`] of the family of the list named `$name`, by its kind, its dimension and its
        /// query: whether the families `$families` serve it.
        macro_rules! family_served {
            $(($name, $d families:ident, $d yes:expr, $d no:expr) => {
                $crate::settings::served!(
                    $d families, $kind $(of $whole)?, $n, $query, $d yes, $d no
                )
            };)+
        }
        pub(crate) use family_served;
    };
}
pub(crate) use families_served;

every_family!(settings::families_served, $);

/// The name of the family of a key type, as the layer names the class of its keys.
pub(crate) trait Family {
    /// The name of the family.
    const NAME: &'static str;
}

/// [`Family`] for the key type of each family of the list.
macro_rules! family_names {
    ([$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+]) => {
        $(impl Family for $T {
            const NAME: &'static str = stringify!($name);
        })+
    };
}
pub(crate) use family_names;

every_family!(settings::family_names);

/// `$yes` where a family of the kind `$kind`, the dimension `$n` and the query `$query` is among
/// the families that a call serves, `$families`, else `$no`: the `keys` of every entry of the
/// list; `every` family with settings; the `point` groups, magnetic or not, or those without time
/// reversal (`plain_point`); the families without time reversal (`plain`); the `magnetic` point
/// groups, or the keys of the magnetic point groups (`magnetic_keys`): those of the magnetic
/// families and of their subsets; the `affine`
/// groups (with translations); the families of the `plane`, or its point groups (`plane_point`);
/// the point groups of `space`; those whose query is the symbol only (`symbol_query`) or the axes
/// (`axes_query`).
macro_rules! served {
    (keys, $kind:ident $(of $whole:ident)?, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain_point, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic_keys, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic_keys, subset of $whole:ident, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $crate::settings::family_served!($whole, magnetic_keys, $yes, $no)
    };
    (affine, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane, point, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane, affine, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_point, point, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (space, point, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (space, magnetic, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (symbol_query, $kind:ident $(of $whole:ident)?, $n:tt, symbol, $yes:expr, $no:expr) => {
        $yes
    };
    (axes_query, $kind:ident $(of $whole:ident)?, $n:tt, axes, $yes:expr, $no:expr) => {
        $yes
    };
    ($families:ident, $kind:ident $(of $whole:ident)?, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $no
    };
}
pub(crate) use served;

/// The operation of the call `$method` of a family: `Setting.method` of a `setting`, and
/// `Class.method` of the class of a `key`, `key.method` where the family is `any`.
macro_rules! operation {
    (setting, $name:ident, $method:literal) => {
        concat!("Setting.", $method)
    };
    (key, any, $method:literal) => {
        concat!("key.", $method)
    };
    (key, $name:ident, $method:literal) => {
        concat!(stringify!($name), ".", $method)
    };
}
pub(crate) use operation;

/// Calls `$body` with the key type `$K` of the family that `$family` names, `$N` the dimension of
/// its groups and `$op` the operation of the call `$method` of a `setting` or a `key` (`$of`,
/// [`operation!`]), for the families of the list that the call serves (`$families`,
/// [`served!`]); another family, which the layer never passes, is a mismatch
/// ([`not_of`](crate::keys::not_of)).
macro_rules! by_family {
    ([$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+], $of:ident, $method:literal,
     $families:ident, $family:expr, |$K:ident, $N:ident, $op:ident| $body:expr) => {{
        let any: &'static str = $crate::settings::operation!($of, any, $method);
        let family = $crate::boundary::layer_text($family, "the family", any)?;
        match family.as_str() {
            $(stringify!($name) => $crate::settings::served!($families, $kind $(of $whole)?, $n, $query, {
                type $K = $T;
                const $N: usize = $n;
                const $op: &str = $crate::settings::operation!($of, $name, $method);
                $body
            }, Err($crate::keys::not_of(stringify!($name), any).into())),)+
            other => Err($crate::keys::not_of(other, any).into()),
        }
    }};
}
pub(crate) use by_family;

/// Calls `$body` as [`by_family!`] with the setting of a family that the call serves
/// (`$families`, [`served!`]), `$op` the operation `Setting.method`.
macro_rules! by_setting {
    ($family:expr, $method:literal, $families:ident, |$K:ident, $N:ident, $op:ident| $body:expr) => {
        $crate::settings::every_family!(
            settings::by_family,
            setting,
            $method,
            $families,
            $family,
            |$K, $N, $op| $body
        )
    };
}
pub(crate) use by_setting;

/// The names of the families of the list that `$families` serves ([`served!`]) in which `$reads`
/// holds of their key type `$K`: for the sentence on the argument `family` of a refusal, each
/// asked of the crate.
macro_rules! families_where {
    ([$($name:ident => $T:ty, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+], $families:ident,
     |$K:ident| $reads:expr) => {{
        let mut found: Vec<String> = Vec::new();
        $($crate::settings::served!($families, $kind $(of $whole)?, $n, $query, {
            type $K = $T;
            if $reads {
                found.push(stringify!($name).to_owned());
            }
        }, ());)+
        found
    }};
}
pub(crate) use families_where;

/// The setting of the key `$key` of the type `$K` with the number `$number`, which an instance of
/// `Setting` passes to `$op`.
macro_rules! setting_of {
    ($K:ty, $key:expr, $number:expr, $op:expr) => {{
        let k: $K = $crate::keys::key($key, "the key", $op)?;
        let number = $crate::keys::number_given($number, $op)?;
        k.setting(number)
            .map_err($crate::boundary::Refusal::of($op))?
    }};
}
pub(crate) use setting_of;

/// A setting as the fields of a flat result, in their order: the family of its key, as every
/// result that holds a key gives it, the ordinal of the key and the number of the setting.
pub(crate) struct SettingParts {
    family: &'static str,
    key: f64,
    number: f64,
}

encode_fields!(SettingParts {
    family,
    key,
    number
});

impl SettingParts {
    /// The parts of `setting`, a result of `operation`.
    pub(crate) fn of<K: symbol::Symbol + Family>(
        setting: Setting<K>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            family: K::NAME,
            key: crate::keys::key_result(setting.key(), operation)?,
            number: count_result(setting.number(), operation)?,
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
fn read<K: symbol::Symbol + Family>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal>
where
    Setting<K>: std::str::FromStr<Err = symcrys::Error>,
{
    let setting: Setting<K> = text.parse().map_err(Refusal::of(operation))?;
    Flat::of(&SettingParts::of(setting, operation)?, operation)
}

/// `Setting.parse(K, text)`: the key and the number of the setting the crate reads from its text.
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
    by_setting!(family, "parse", every, |K, _N, OPERATION| {
        let input = text(input, "the text", OPERATION)?;
        Ok(read_in_family::<K>(&input, OPERATION)?)
    })
}

/// The setting the crate reads from `text` in the family `K` that the caller names, with the
/// families in which the crate reads it where it reads it in others (`Setting.parse` and
/// `Setting.fromJSON`).
fn read_in_family<K: symbol::Symbol + Family>(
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
                &every_family!(settings::families_where, every, |F| text
                    .parse::<Setting<F>>()
                    .is_ok()),
            )
        })
    })
}

/// `Setting.fromJSON(K, json)`: the key and the number of the setting the crate reads from the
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
    by_setting!(family, "fromJSON", every, |K, _N, OPERATION| {
        let input = text(json, "the JSON form, the text of a setting,", OPERATION)?;
        Ok(read_in_family::<K>(&input, OPERATION)?)
    })
}

/// `toString()` of `Setting`: the crate's text of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_to_string(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(family, "toString", every, |K, _N, OPERATION| Ok(
        setting_of!(K, key, number, OPERATION).to_string()
    ))
}

/// `isStandard()` of `Setting`.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_is_standard(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<bool, JsValue> {
    by_setting!(family, "isStandard", every, |K, _N, OPERATION| Ok(
        setting_of!(K, key, number, OPERATION).is_standard()
    ))
}

/// `symbol()` of `Setting`: the symbol of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(family, "symbol", every, |K, _N, OPERATION| Ok(setting_of!(
        K, key, number, OPERATION
    )
    .symbol()
    .to_owned()))
}

/// `fullSymbol()` of `Setting`: the full symbol of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_full_symbol(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<String, JsValue> {
    by_setting!(family, "fullSymbol", every, |K, _N, OPERATION| Ok(
        setting_of!(K, key, number, OPERATION)
            .full_symbol()
            .to_owned()
    ))
}

/// `operations()` of `Setting`: the parts of the operations of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_operations(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "operations", every, |K, _N, OPERATION| Ok(
        operations::list(
            setting_of!(K, key, number, OPERATION).operations(),
            OPERATION
        )?
    ))
}

/// `generators()` of `Setting`: the parts of the generators of the setting.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_generators(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "generators", every, |K, _N, OPERATION| Ok(
        operations::list(
            setting_of!(K, key, number, OPERATION).generators(),
            OPERATION
        )?
    ))
}

/// `changeFromStandard()` of `Setting`: the change of coordinates from the standard setting of the
/// group, the rows of P and the components of p.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_change_from_standard(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "changeFromStandard", every, |K, N, OPERATION| {
        let change = setting_of!(K, key, number, OPERATION).change_from_standard::<N>();
        Ok(Flat::of(change, OPERATION)?)
    })
}

/// `pointGroup()` of a setting of a group with translations: the key and the number of the setting
/// of its point group.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_point_group(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "pointGroup", affine, |K, _N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(Flat::of(
            &SettingParts::of(setting.point_group(), OPERATION)?,
            OPERATION,
        )?)
    })
}

/// The rows of a matrix in floating point, for a field of a result that holds them in no
/// dimension (`CartesianIdentified`); a matrix of a result alone is written as it is (`Flat::of`).
pub(crate) fn float_rows<const N: usize>(m: &Matrix<f64, N>) -> Vec<Vec<f64>> {
    m.rows().iter().map(|row| row.to_vec()).collect()
}

/// `latticeBasis()` of `Setting`: the lattice basis of the setting in the Cartesian frame of the
/// crate, its vectors as columns.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_lattice_basis(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "latticeBasis", point, |K, _N, OPERATION| Ok(
        Flat::of(
            setting_of!(K, key, number, OPERATION)
                .lattice_basis()
                .basis(),
            OPERATION
        )?
    ))
}

/// [`CellRestrictions`] as a result, its parameters and angles by the names of their variants
/// (`CellRestrictions` in TypeScript): its fields in their order.
impl Encode for CellRestrictions {
    fn encode(&self, out: &mut Flat) {
        let members = |list: &[CellParameter]| list.iter().map(|&p| Member(p)).collect::<Vec<_>>();
        members(&self.parameters).encode(out);
        self.equal_parameters
            .iter()
            .map(|set| members(set))
            .collect::<Vec<_>>()
            .encode(out);
        self.fixed_angles
            .iter()
            .map(|&(angle, value)| (Member(angle), value))
            .collect::<Vec<_>>()
            .encode(out);
        self.non_acute_angles
            .iter()
            .map(|&angle| Member(angle))
            .collect::<Vec<_>>()
            .encode(out);
    }
}

/// `cellRestrictions()` of `Setting`: the restrictions on the parameters of the conventional
/// cell.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_cell_restrictions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "cellRestrictions", point, |K, _N, OPERATION| Ok(
        Flat::of(
            &setting_of!(K, key, number, OPERATION).cell_restrictions(),
            OPERATION
        )?
    ))
}

/// `axes()` of a setting of a crystal class or a magnetic point group, by the name of the
/// variant; none outside the trigonal and hexagonal groups.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_axes(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Option<String>, JsValue> {
    by_setting!(family, "axes", axes_query, |K, _N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(setting.axes().map(|a| a.name().to_owned()))
    })
}

/// `uniqueAxis()` of a setting of a crystal class or a magnetic point group, by the name of the
/// variant; none outside the monoclinic groups.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_unique_axis(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Option<String>, JsValue> {
    by_setting!(family, "uniqueAxis", axes_query, |K, _N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(setting.unique_axis().map(|a| a.name().to_owned()))
    })
}

/// `familyGroupMap()` of a setting of a magnetic point group: the family of its family group F, the
/// key and the number of the setting of F and the correspondence of the operations.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_family_group_map(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "familyGroupMap", magnetic, |K, _N, OPERATION| {
        let map = setting_of!(K, key, number, OPERATION).family_group_map();
        Ok(Flat::of(&FamilyGroupParts::of(map, OPERATION)?, OPERATION)?)
    })
}

/// [`FamilyGroupMap`] as the fields of a flat result, in their order: the setting of F, with
/// its family, and the correspondence.
struct FamilyGroupParts {
    setting: SettingParts,
    correspondence: Vec<f64>,
}

encode_fields!(FamilyGroupParts {
    setting,
    correspondence
});

impl FamilyGroupParts {
    /// The parts of `map`, a result of `operation`.
    fn of<F: symbol::Symbol + Family>(
        map: &FamilyGroupMap<F>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            setting: SettingParts::of(map.setting(), operation)?,
            correspondence: crate::analyses::indices_result(map.correspondence(), operation)?,
        })
    }
}

/// `unitarySubgroup()` of a setting of a magnetic point group: its unitary subgroup D identified
/// as a group of the family of F.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_unitary_subgroup(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "unitarySubgroup", magnetic, |K, _N, OPERATION| {
        let d = setting_of!(K, key, number, OPERATION).unitary_subgroup();
        Ok(Flat::of(
            &crate::analyses::IdentifiedParts::of(d, OPERATION)?,
            OPERATION,
        )?)
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    /// The names of the families of [`every_family!`].
    fn families() -> Vec<String> {
        every_family!(settings::families_where, keys, |F| {
            !std::any::type_name::<F>().is_empty()
        })
    }

    /// The text of `source` without its comments.
    fn code(source: &str) -> String {
        source
            .lines()
            .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The items of the module `code` at its top level, each up to its `;` or `}`.
    fn items(code: &str) -> Vec<&str> {
        let (mut found, mut start, mut depth) = (Vec::new(), 0, 0_i32);
        for (i, c) in code.char_indices() {
            match c {
                '{' | '(' | '[' => depth += 1,
                '}' | ')' | ']' => depth -= 1,
                _ => {}
            }
            if depth == 0 && (c == ';' || c == '}') {
                found.push(&code[start..=i]);
                start = i + 1;
            }
        }
        found
    }

    /// Whether `word` occurs in `text` as a word of its own.
    fn names(text: &str, word: &str) -> bool {
        text.match_indices(word).any(|(i, _)| {
            let before = text[..i].chars().next_back();
            let after = text[i + word.len()..].chars().next();
            !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
    }

    #[test]
    fn the_families_are_listed_once_in_the_native_module() {
        let families = families();
        assert_eq!(families.len(), 8, "the key types the package binds");
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut lists = Vec::new();
        for entry in fs::read_dir(&directory).expect("the sources of the native module") {
            let path = entry.expect("a file of the sources").path();
            let source = fs::read_to_string(&path).expect("a source file in UTF-8");
            for item in items(&code(&source)) {
                if families.iter().filter(|f| names(item, f)).count() > 1 {
                    let head = item.trim().lines().next().unwrap_or_default().to_owned();
                    lists.push(format!("{}: {head}", path.display()));
                }
            }
        }
        assert_eq!(
            lists.len(),
            1,
            "the items that name several families: {lists:#?}"
        );
        assert!(
            lists[0].ends_with("macro_rules! every_family {"),
            "the one list of the families is every_family!: {lists:#?}"
        );
    }
}

//! The objects a caller passes that a union of TypeScript tells apart by `kind` (rule D): the
//! own properties of the object, read by name, the variant from `kind` first and then its fields.
//! One reader serves every union, so that no union has a deserialiser of its own; the reasons of
//! its refusals are worded as those of `serde`: a missing field, an unknown variant, a value of
//! an invalid type.

use std::collections::BTreeMap;

use wasm_bindgen::JsValue;

use crate::arrays::Item;
use crate::boundary::{serde_reason, type_of};
use crate::names::{Named, expected, index_of_name};

/// The own properties of an object of JavaScript, by name.
pub(crate) struct Object(BTreeMap<String, Item>);

impl Object {
    /// The object `value`; the reason of the refusal of any other value.
    pub(crate) fn read(value: &JsValue) -> Result<Self, String> {
        if !value.is_object() || value.is_array() {
            return Err(format!(
                "invalid type: {}, expected an object",
                type_of(value)
            ));
        }
        serde_wasm_bindgen::from_value(value.clone())
            .map(Self)
            .map_err(|e| serde_reason(&e))
    }

    /// The value of the property `name`, which is to be present and not `undefined`.
    pub(crate) fn field(&self, name: &str) -> Result<&JsValue, String> {
        self.0
            .get(name)
            .map(|item| &item.0)
            .filter(|value| !value.is_undefined())
            .ok_or_else(|| format!("missing field `{name}`"))
    }

    /// The name of the variant that `kind` names, one of `variants`.
    pub(crate) fn kind<'a>(&self, variants: &[&'a str]) -> Result<&'a str, String> {
        let value = self.field("kind")?;
        let given = value.as_string().ok_or_else(|| {
            format!(
                "invalid type: {}, expected the name of a variant",
                type_of(value)
            )
        })?;
        index_of_name(&given, variants)
            .map(|i| variants[i])
            .ok_or_else(|| {
                let names: Vec<String> = variants.iter().map(|v| format!("`{v}`")).collect();
                format!(
                    "unknown variant `{given}`, expected one of {}",
                    names.join(", ")
                )
            })
    }

    /// The number of the property `name`.
    pub(crate) fn number(&self, name: &str) -> Result<f64, String> {
        let value = self.field(name)?;
        value
            .as_f64()
            .ok_or_else(|| format!("invalid type: {}, expected a number", type_of(value)))
    }

    /// The member of the enumeration `T` that the property `name` names by its variant.
    pub(crate) fn member<T: Named>(&self, name: &str) -> Result<T, String> {
        let value = self.field(name)?;
        let Some(given) = value.as_string() else {
            return Err(format!(
                "invalid type: {}, expected {}",
                type_of(value),
                expected(T::TYPE, T::NAMES)
            ));
        };
        index_of_name(&given, T::NAMES)
            .map(|i| T::VALUES[i])
            .ok_or_else(|| {
                format!(
                    "invalid value: string \"{given}\", expected {}",
                    expected(T::TYPE, T::NAMES)
                )
            })
    }
}

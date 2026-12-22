//! The objects a caller passes that a union of TypeScript tells apart by `kind` (rule D): the
//! own properties of the object, read by name, the variant from `kind` first and then its fields.
//! One reader serves every union, so that no union has a deserialiser of its own; a property is
//! refused as every value of a caller is (`crate::boundary`, `crate::names`), named with the object
//! it is a property of.

use std::collections::BTreeMap;

use wasm_bindgen::JsValue;

use crate::arrays::Item;
use crate::boundary::{Refusal, number, serde_reason, text, type_of};
use crate::names::{Named, index_of_name, member};

/// The own properties of an object of JavaScript, by name, the object an argument of an operation
/// or a property of one.
pub(crate) struct Object {
    properties: BTreeMap<String, Item>,
    /// The object after the name of a property: ` of x`, ` of monoclinicCell of x`; nothing for a
    /// JSON form, whose properties are its fields.
    of: String,
    operation: &'static str,
}

impl Object {
    /// The object `value`, the argument `name` of `operation`: a `TypeError` for any other value.
    pub(crate) fn read(
        value: &JsValue,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        if !value.is_object() || value.is_array() {
            return Err(Refusal::Type(format!(
                "{operation}: {name} must be an object, not {}",
                type_of(value)
            )));
        }
        let properties = serde_wasm_bindgen::from_value(value.clone()).map_err(|e| {
            Refusal::Type(format!(
                "{operation}: {name} is an object that is not read: {}",
                serde_reason(&e)
            ))
        })?;
        Ok(Self {
            properties,
            of: format!(" of {name}"),
            operation,
        })
    }

    /// The object as the JSON form that the operation reads, whose fields are named without it.
    pub(crate) fn into_form(self) -> Self {
        Self {
            of: String::new(),
            ..self
        }
    }

    /// The name of the property `name`: `kind of x`.
    pub(crate) fn name_of(&self, name: &str) -> String {
        format!("{name}{}", self.of)
    }

    /// The value of the property `name`, `undefined` where the object has none, for the reader
    /// of the value to refuse.
    pub(crate) fn field(&self, name: &str) -> &JsValue {
        const NONE: &JsValue = &JsValue::UNDEFINED;
        self.properties.get(name).map_or(NONE, |item| &item.0)
    }

    /// The object of the property `name`.
    pub(crate) fn object(&self, name: &str) -> Result<Self, Refusal> {
        Self::read(self.field(name), &self.name_of(name), self.operation)
    }

    /// The name of the variant that `kind` names, one of `variants`.
    pub(crate) fn kind<'a>(&self, variants: &[&'a str]) -> Result<&'a str, Refusal> {
        let name = self.name_of("kind");
        let given = text(self.field("kind"), &name, self.operation)?;
        index_of_name(&given, variants)
            .map(|i| variants[i])
            .ok_or_else(|| {
                Refusal::Type(format!(
                    "{}: {name} must be one of {}, not '{given}'",
                    self.operation,
                    variants.join(", ")
                ))
            })
    }

    /// The number of the property `name`.
    pub(crate) fn number(&self, name: &str) -> Result<f64, Refusal> {
        number(self.field(name), &self.name_of(name), self.operation)
    }

    /// The member of the enumeration `T` that the property `name` names by its variant.
    pub(crate) fn member<T: Named>(&self, name: &str) -> Result<T, Refusal> {
        member(self.field(name), &self.name_of(name), self.operation)
    }
}

//! The members of the enumerations of the crate by the names of their variants, the string
//! literals of their unions in TypeScript (`crates/MAPPING.md`, rule E). The names are those of
//! the variants of the crate, written once by [`named!`], whose `match` over the variants fails to
//! compile where the crate has a variant it does not name.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use wasm_bindgen::JsValue;

use crate::boundary::{Refusal, text};

/// An enumeration of the crate whose members a caller names by the names of its variants.
pub(crate) trait Named: Sized + Copy + 'static {
    /// The name of the type.
    const TYPE: &'static str;
    /// The names of the variants.
    const NAMES: &'static [&'static str];
    /// The variants, in the order of [`NAMES`](Self::NAMES).
    const VALUES: &'static [Self];
    /// The name of the variant.
    fn name(self) -> &'static str;
    /// The variant of a name.
    fn from_name(name: &str) -> Option<Self>;
}

/// Names the variants of an enumeration of the crate by their identifiers.
macro_rules! named {
    ($ty:ident { $($variant:ident),+ $(,)? }) => {
        impl $crate::names::Named for $ty {
            const TYPE: &'static str = stringify!($ty);
            const NAMES: &'static [&'static str] = &[$(stringify!($variant)),+];
            const VALUES: &'static [Self] = &[$($ty::$variant),+];
            fn name(self) -> &'static str {
                match self {
                    $($ty::$variant => stringify!($variant)),+
                }
            }
            fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($variant) => Some($ty::$variant),)+
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use named;

/// What a refusal of a name that is no member of the type `type_name`, of the variants `names`,
/// says the member must be.
pub(crate) fn expected(type_name: &str, names: &[&str]) -> String {
    format!("a member of {type_name}, one of {}", names.join(", "))
}

/// The position of `given` among `names`.
pub(crate) fn index_of_name(given: &str, names: &[&str]) -> Option<usize> {
    names.iter().position(|&n| n == given)
}

/// The position among `names`, the variants of `type_name`, of the member that the caller names
/// as the argument `name` of `operation`: a `TypeError` where it is no string or names no
/// member. One function for every enumeration, which [`member`] calls with the names of each.
fn member_index(
    value: &JsValue,
    name: &str,
    operation: &'static str,
    type_name: &str,
    names: &[&str],
) -> Result<usize, Refusal> {
    let given = text(value, name, operation)?;
    index_named(&given, name, operation, type_name, names)
}

/// The index of the member named `given` among `names`, the members of `type_name`: a
/// `TypeError` for a name of no member.
fn index_named(
    given: &str,
    name: &str,
    operation: &'static str,
    type_name: &str,
    names: &[&str],
) -> Result<usize, Refusal> {
    index_of_name(given, names).ok_or_else(|| {
        Refusal::Type(format!(
            "{operation}: {name} must be {}, not '{given}'",
            expected(type_name, names)
        ))
    })
}

/// The member that the caller names as the argument `name` of `operation`: a `TypeError` where it
/// is no string or names no member.
pub(crate) fn member<T: Named>(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<T, Refusal> {
    member_index(value, name, operation, T::TYPE, T::NAMES).map(|i| T::VALUES[i])
}

/// The member of `T` named `given`, a text of an input that the layer wrote (`flat::Input`), the
/// argument `name` of `operation`: a `TypeError` for a name of no member.
pub(crate) fn member_named<T: Named>(
    given: &str,
    name: &str,
    operation: &'static str,
) -> Result<T, Refusal> {
    index_named(given, name, operation, T::TYPE, T::NAMES).map(|i| T::VALUES[i])
}

/// A member in the plain data of the boundary, written and read as the name of its variant.
#[derive(Clone, Copy)]
pub(crate) struct Member<T>(pub(crate) T);

impl<T: Named> Serialize for Member<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0.name())
    }
}

impl<'de, T: Named> Deserialize<'de> for Member<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Name<T>(PhantomData<T>);
        impl<T: Named> Visitor<'_> for Name<T> {
            type Value = Member<T>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&expected(T::TYPE, T::NAMES))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                T::from_name(v)
                    .map(Member)
                    .ok_or_else(|| E::invalid_value(de::Unexpected::Str(v), &self))
            }
        }
        deserializer.deserialize_str(Name(PhantomData))
    }
}

/// `X.format(x)` of an enumeration with a text form: the crate's text of the member (`Display`).
macro_rules! format_function {
    ($f:ident, $ty:ident, $operation:literal) => {
        #[doc = concat!("`", $operation, "(x)`: the crate's text of the member (`Display`).")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for a value that is no member.
        #[wasm_bindgen]
        pub fn $f(
            #[wasm_bindgen(unchecked_param_type = "string")] x: &JsValue,
        ) -> Result<String, JsValue> {
            Ok($crate::names::member::<$ty>(x, "x", $operation)?.to_string())
        }
    };
}
pub(crate) use format_function;

/// `X.parse(text)` of an enumeration with a text form: the member the crate reads (`FromStr`).
macro_rules! parse_function {
    ($f:ident, $ty:ident, $operation:literal) => {
        #[doc = concat!("`", $operation, "(text)`: the member the crate reads (`FromStr`), by its name.")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for a value that is no string; the crate's refusal of the text.
        #[wasm_bindgen]
        pub fn $f(
            #[wasm_bindgen(unchecked_param_type = "string")] text: &JsValue,
        ) -> Result<String, JsValue> {
            let member: $ty = $crate::boundary::text(text, "the text", $operation)?
                .parse()
                .map_err($crate::boundary::Refusal::of($operation))?;
            Ok($crate::names::Named::name(member).to_owned())
        }
    };
}
pub(crate) use parse_function;

/// `X.compare(a, b)` of an ordered enumeration: -1, 0 or 1 by the crate's order (`Ord`).
macro_rules! compare_function {
    ($f:ident, $ty:ident, $operation:literal) => {
        #[doc = concat!("`", $operation, "(a, b)`: -1, 0 or 1 by the crate's order (`Ord`).")]
        ///
        /// # Errors
        ///
        /// A `TypeError` for a value that is no member.
        #[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
        pub fn $f(
            #[wasm_bindgen(unchecked_param_type = "string")] a: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "string")] b: &JsValue,
        ) -> Result<i32, JsValue> {
            let a = $crate::names::member::<$ty>(a, "a", $operation)?;
            let b = $crate::names::member::<$ty>(b, "b", $operation)?;
            Ok($crate::boundary::order(&a, &b))
        }
    };
}
pub(crate) use compare_function;

/// `X.default()` of an enumeration without data: the name of the crate's `Default`.
macro_rules! default_function {
    ($f:ident, $ty:ident) => {
        #[doc = concat!("`", stringify!($ty), ".default()`: the crate's default member.")]
        #[wasm_bindgen]
        #[must_use]
        pub fn $f() -> String {
            $crate::names::Named::name(<$ty as Default>::default()).to_owned()
        }
    };
}
pub(crate) use default_function;

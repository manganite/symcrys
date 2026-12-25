//! The indices and coordinates of the crate for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Crystal forms and indices", `Coordinates`): [`Hkl`], [`Uvw`], [`Hkil`],
//! [`Uvtw`], [`SymbolicIndex`], [`SymbolicIndices`] and [`Coordinates`]. Each class holds the data
//! of its value as plain values, which pass the boundary with each question and which the crate
//! reads again; every value is made, read, written, compared and answered by the crate.

use std::fmt::Display;
use std::str::FromStr;

use symcrys::{Coordinates, Error, Hkil, Hkl, Rational, SymbolicIndex, SymbolicIndices, Uvtw, Uvw};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    array, by_dimension, dimension_field, dimension_given, dimensions_reading, entries_in,
    integer_rows, integers, integers_result, of_value, only_of, other_dimension, square, vector,
};
use crate::boundary::{Refusal, integer, order, remedy_of_argument, text};
use crate::flat::{Encode, Flat, Input, encode_fields};
use crate::vectors::{Coefficients, Fixed, Image};

/// The indices of a direction or a face of the crate, in the dimension `N`.
trait Indices<const N: usize>: Copy + Ord + Display + FromStr<Err = Error> {
    /// The value of the indices.
    fn of(indices: [i64; N]) -> Self;
    /// The indices.
    fn indices(self) -> [i64; N];
    /// The value divided by the greatest common divisor of its indices.
    fn reduced(self) -> symcrys::Result<Self>;
}

impl<const N: usize> Indices<N> for Hkl<N> {
    fn of(indices: [i64; N]) -> Self {
        Self(indices)
    }
    fn indices(self) -> [i64; N] {
        self.0
    }
    fn reduced(self) -> symcrys::Result<Self> {
        Self::reduced(self)
    }
}

impl<const N: usize> Indices<N> for Uvw<N> {
    fn of(indices: [i64; N]) -> Self {
        Self(indices)
    }
    fn indices(self) -> [i64; N] {
        self.0
    }
    fn reduced(self) -> symcrys::Result<Self> {
        Self::reduced(self)
    }
}

/// The indices of a result of `operation` as `number`s.
fn indices_result<I: Indices<N>, const N: usize>(
    value: I,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(&integers_result(value.indices(), operation)?, operation)
}

/// The value of the indices `v`, the argument `name` of `operation`.
fn value<I: Indices<N>, const N: usize>(
    v: Vec<i64>,
    name: &str,
    operation: &'static str,
) -> Result<I, Refusal> {
    Ok(I::of(of_value(v, name, operation)?))
}

/// The constructor and `fromJSON`: the value of the indices, which it names `name`.
fn made<I: Indices<N>, const N: usize>(
    v: Vec<i64>,
    name: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    indices_result(value::<I, N>(v, name, operation)?, operation)
}

/// `parse(text, dimension)`: the value the crate reads.
fn parsed<I: Indices<N>, const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let value: I = text.parse().map_err(Refusal::of(operation))?;
    indices_result(value, operation)
}

/// `toString()`: the crate's text of the value.
fn written<I: Indices<N>, const N: usize>(
    v: Vec<i64>,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(value::<I, N>(v, "the indices", operation)?.to_string())
}

/// `equals(other)`: values of different dimensions are values of different types, never equal.
fn equal<I: Indices<N>, const N: usize>(
    v: Vec<i64>,
    other: Vec<i64>,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let this = value::<I, N>(v, "the indices", operation)?;
    if other.len() != N {
        return Ok(false);
    }
    Ok(this == value::<I, N>(other, "the other indices", operation)?)
}

/// `compare(a, b)`: the crate's order, of values of one dimension.
fn ordered<I: Indices<N>, const N: usize>(
    a: Vec<i64>,
    b: Vec<i64>,
    operation: &'static str,
) -> Result<i32, Refusal> {
    let a = value::<I, N>(a, "a", operation)?;
    let b = value::<I, N>(b, "b", operation)?;
    Ok(order(&a, &b))
}

/// `reduced()`.
fn reduced<I: Indices<N>, const N: usize>(
    v: Vec<i64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let reduced = value::<I, N>(v, "the indices", operation)?
        .reduced()
        .map_err(Refusal::of(operation))?;
    indices_result(reduced, operation)
}

/// The functions of the native module for the class of `Hkl` or `Uvw`, `$t`.
macro_rules! indices_functions {
    (
        $t:ident, $class:literal,
        $new:ident, $from_json:ident, $parse:ident, $to_string:ident, $equals:ident,
        $compare:ident, $reduced:ident
    ) => {
        #[doc = concat!("`new ", $class, "(...indices)`: the value of the indices.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary for the indices and their number.
        #[wasm_bindgen]
        pub fn $new(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = $class;
            let v = integers(indices, OPERATION)?;
            Ok(by_dimension!(v.len(), "the indices", OPERATION, made<$t>(v, "the indices", OPERATION))?)
        }

        #[doc = concat!("`", $class, ".fromJSON(json)`: the value of the indices of the JSON form.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary for the indices and their number.
        #[wasm_bindgen]
        pub fn $from_json(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = concat!($class, ".fromJSON");
            let v = integers(indices, OPERATION)?;
            Ok(by_dimension!(v.len(), "indices", OPERATION, made<$t>(v, "indices", OPERATION))?)
        }

        #[doc = concat!("`", $class, ".parse(text, dimension)`: the value the crate reads.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in
        /// which the crate reads the text where it reads it in others.
        #[wasm_bindgen]
        pub fn $parse(
            #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = concat!($class, ".parse");
            let input = text(input, "the text", OPERATION)?;
            let n = dimension_given(dimension, OPERATION)?;
            Ok(
                by_dimension!(n, "the dimension", OPERATION, parsed<$t>(&input, OPERATION))
                    .map_err(|refusal| {
                        refusal.remedied(|| {
                            remedy_of_argument(
                                "the dimension",
                                &dimensions_reading!(n, $t, &input),
                            )
                        })
                    })?,
            )
        }

        #[doc = concat!("`toString()` of `", $class, "`: the crate's text.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary for the indices of an instance that is none.
        #[wasm_bindgen]
        pub fn $to_string(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<String, JsValue> {
            const OPERATION: &str = concat!($class, ".toString");
            let v = integers(indices, OPERATION)?;
            Ok(by_dimension!(v.len(), "the indices", OPERATION, written<$t>(v, OPERATION))?)
        }

        #[doc = concat!("`equals(other)` of `", $class, "` (`Eq` of the crate).")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary for the indices of an instance that is none.
        #[wasm_bindgen]
        pub fn $equals(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
        ) -> Result<bool, JsValue> {
            const OPERATION: &str = concat!($class, ".equals");
            let v = integers(indices, OPERATION)?;
            let other = integers(other, OPERATION)?;
            Ok(by_dimension!(v.len(), "the indices", OPERATION, equal<$t>(v, other, OPERATION))?)
        }

        #[doc = concat!("`", $class, ".compare(a, b)`: -1, 0 or 1 by the crate's order (`Ord`).")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary, and a `RangeError` for values of different dimensions.
        #[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
        pub fn $compare(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] a: &[f64],
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] b: &[f64],
        ) -> Result<i32, JsValue> {
            const OPERATION: &str = concat!($class, ".compare");
            let a = integers(a, OPERATION)?;
            let b = integers(b, OPERATION)?;
            Ok(by_dimension!(a.len(), "a", OPERATION, ordered<$t>(a, b, OPERATION))?)
        }

        #[doc = concat!("`reduced()` of `", $class, "`: the indices divided by their greatest common divisor.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `reduced`.
        #[wasm_bindgen]
        pub fn $reduced(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = concat!($class, ".reduced");
            let v = integers(indices, OPERATION)?;
            Ok(by_dimension!(v.len(), "the indices", OPERATION, reduced<$t>(v, OPERATION))?)
        }
    };
}

indices_functions!(
    Hkl,
    "Hkl",
    hkl_new,
    hkl_from_json,
    hkl_parse,
    hkl_to_string,
    hkl_equals,
    hkl_compare,
    hkl_reduced
);
indices_functions!(
    Uvw,
    "Uvw",
    uvw_new,
    uvw_from_json,
    uvw_parse,
    uvw_to_string,
    uvw_equals,
    uvw_compare,
    uvw_reduced
);

/// The indices of space of a method of `operation` that the crate has for space only: a
/// `RangeError` for another dimension (decision 17).
fn of_space(value: &[f64], operation: &'static str) -> Result<[i64; 3], Refusal> {
    let v = integers(value, operation)?;
    let n = v.len();
    v.try_into()
        .map_err(|_| only_of("indices of dimension 3", n, operation))
}

/// `toHkil()` of `Hkl`: the face (hkl) of hexagonal axes as (hkil).
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for indices not of space, and the refusals of
/// [`Hkl::to_hkil`].
#[wasm_bindgen]
pub fn hkl_to_hkil(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Hkl.toHkil";
    let hkil = Hkl(of_space(indices, OPERATION)?)
        .to_hkil()
        .map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(
        &integers_result(hkil.indices(), OPERATION)?,
        OPERATION,
    )?)
}

/// `zoneAxis(other)` of `Hkl`: the zone axis of two faces, `undefined` for parallel faces.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for indices not of space, and the refusals of
/// [`Hkl::zone_axis`].
#[wasm_bindgen]
pub fn hkl_zone_axis(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Hkl.zoneAxis";
    let this = Hkl(of_space(indices, OPERATION)?);
    let other = integers(other, OPERATION)?;
    let n = other.len();
    let other = Hkl(<[i64; 3]>::try_from(other)
        .map_err(|_| other_dimension("the other face", n, 3, OPERATION))?);
    let axis = this.zone_axis(other).map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(
        &axis.map(|a| integers_result(a.0, OPERATION)).transpose()?,
        OPERATION,
    )?)
}

/// `toUvtw()` of `Uvw`: the direction `[uvw]` of hexagonal axes as `[uvtw]`, reduced.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for indices not of space, and the refusals of
/// [`Uvw::to_uvtw`].
#[wasm_bindgen]
pub fn uvw_to_uvtw(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Uvw.toUvtw";
    let uvtw = Uvw(of_space(indices, OPERATION)?)
        .to_uvtw()
        .map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(
        &integers_result(uvtw.indices(), OPERATION)?,
        OPERATION,
    )?)
}

/// The four Bravais–Miller indices a caller passes, separately or as an array.
fn four(
    values: [&JsValue; 4],
    names: [&str; 4],
    operation: &'static str,
) -> Result<[i64; 4], Refusal> {
    let [a, b, c, d] = values;
    let [p, q, r, s] = names;
    Ok([
        integer(a, p, operation)?,
        integer(b, q, operation)?,
        integer(c, r, operation)?,
        integer(d, s, operation)?,
    ])
}

/// The four indices of the array `name`.
fn four_of(value: &[f64], name: &str, operation: &'static str) -> Result<[i64; 4], Refusal> {
    let v = integers(value, operation)?;
    let n = v.len();
    v.try_into().map_err(|_| {
        Refusal::Range(format!(
            "{operation}: {}, and Bravais–Miller indices are four: pass 4 entries",
            entries_in(n, name)
        ))
    })
}

/// The functions of the native module for the class of `Hkil` or `Uvtw`, `$t`.
macro_rules! four_index_functions {
    (
        $t:ident, $class:literal, $names:expr,
        $new:ident, $from_json:ident, $parse:ident, $to_string:ident, $equals:ident,
        $compare:ident
    ) => {
        #[doc = concat!("`new ", $class, "(…)`: the four indices, checked by the crate.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `new`.
        #[wasm_bindgen]
        pub fn $new(
            #[wasm_bindgen(unchecked_param_type = "unknown")] first: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "unknown")] second: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "unknown")] third: &JsValue,
            #[wasm_bindgen(unchecked_param_type = "unknown")] fourth: &JsValue,
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = $class;
            let value = $t::new(four([first, second, third, fourth], $names, OPERATION)?)
                .map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(
                &integers_result(value.indices(), OPERATION)?,
                OPERATION,
            )?)
        }

        #[doc = concat!("`", $class, ".fromJSON(json)`: the four indices of the JSON form.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `new`.
        #[wasm_bindgen]
        pub fn $from_json(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = concat!($class, ".fromJSON");
            let value =
                $t::new(four_of(indices, "indices", OPERATION)?).map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(
                &integers_result(value.indices(), OPERATION)?,
                OPERATION,
            )?)
        }

        #[doc = concat!("`", $class, ".parse(text)`: the value the crate reads.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `FromStr`.
        #[wasm_bindgen]
        pub fn $parse(
            #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
        ) -> Result<Vec<f64>, JsValue> {
            const OPERATION: &str = concat!($class, ".parse");
            let value: $t = text(input, "the text", OPERATION)?
                .parse()
                .map_err(Refusal::of(OPERATION))?;
            Ok(Flat::of(
                &integers_result(value.indices(), OPERATION)?,
                OPERATION,
            )?)
        }

        #[doc = concat!("`toString()` of `", $class, "`: the crate's text.")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `new` for an instance that is none.
        #[wasm_bindgen]
        pub fn $to_string(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
        ) -> Result<String, JsValue> {
            const OPERATION: &str = concat!($class, ".toString");
            let value = $t::new(four_of(indices, "the indices", OPERATION)?)
                .map_err(Refusal::of(OPERATION))?;
            Ok(value.to_string())
        }

        #[doc = concat!("`equals(other)` of `", $class, "` (`Eq` of the crate).")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `new` for an instance that is none.
        #[wasm_bindgen]
        pub fn $equals(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
        ) -> Result<bool, JsValue> {
            const OPERATION: &str = concat!($class, ".equals");
            let a = $t::new(four_of(indices, "the indices", OPERATION)?)
                .map_err(Refusal::of(OPERATION))?;
            let b = $t::new(four_of(other, "the other indices", OPERATION)?)
                .map_err(Refusal::of(OPERATION))?;
            Ok(a == b)
        }

        #[doc = concat!("`", $class, ".compare(a, b)`: -1, 0 or 1 by the crate's order (`Ord`).")]
        ///
        /// # Errors
        ///
        /// The refusals of the boundary and of the crate's `new` for an instance that is none.
        #[wasm_bindgen(unchecked_return_type = "-1 | 0 | 1")]
        pub fn $compare(
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] a: &[f64],
            #[wasm_bindgen(unchecked_param_type = "Float64Array")] b: &[f64],
        ) -> Result<i32, JsValue> {
            const OPERATION: &str = concat!($class, ".compare");
            let a = $t::new(four_of(a, "a", OPERATION)?).map_err(Refusal::of(OPERATION))?;
            let b = $t::new(four_of(b, "b", OPERATION)?).map_err(Refusal::of(OPERATION))?;
            Ok(order(&a, &b))
        }
    };
}

four_index_functions!(
    Hkil,
    "Hkil",
    ["h", "k", "i", "l"],
    hkil_new,
    hkil_from_json,
    hkil_parse,
    hkil_to_string,
    hkil_equals,
    hkil_compare
);
four_index_functions!(
    Uvtw,
    "Uvtw",
    ["u", "v", "t", "w"],
    uvtw_new,
    uvtw_from_json,
    uvtw_parse,
    uvtw_to_string,
    uvtw_equals,
    uvtw_compare
);

/// `toHkl()` of `Hkil`: the face as (hkl), i left out.
///
/// # Errors
///
/// The refusals of the boundary and of [`Hkil::new`] for an instance that is none.
#[wasm_bindgen]
pub fn hkil_to_hkl(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Hkil.toHkl";
    let hkil =
        Hkil::new(four_of(indices, "the indices", OPERATION)?).map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(
        &integers_result(hkil.to_hkl().0, OPERATION)?,
        OPERATION,
    )?)
}

/// `toUvw()` of `Uvtw`: the direction as `[uvw]`, reduced.
///
/// # Errors
///
/// The refusals of the boundary and of [`Uvtw::new`] and [`Uvtw::to_uvw`].
#[wasm_bindgen]
pub fn uvtw_to_uvw(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] indices: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Uvtw.toUvw";
    let uvtw =
        Uvtw::new(four_of(indices, "the indices", OPERATION)?).map_err(Refusal::of(OPERATION))?;
    let uvw = uvtw.to_uvw().map_err(Refusal::of(OPERATION))?;
    Ok(Flat::of(&integers_result(uvw.0, OPERATION)?, OPERATION)?)
}

/// A form as a result: the list of its coefficients and its constant.
impl<const N: usize> Encode for SymbolicIndex<N> {
    fn encode(&self, out: &mut Flat) {
        self.coefficients().encode(out);
        self.constant().encode(out);
    }
}

/// The coefficients and the constant of a form as a caller or an instance passes them.
struct GivenForm {
    coefficients: Vec<i64>,
    constant: i64,
}

impl GivenForm {
    /// The form that the layer wrote (`formInput` of `ts/indices.ts`), the input `data` of
    /// `operation`: the list of the coefficients and the constant.
    fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, |r| {
            Ok(Self {
                coefficients: r.integers(),
                constant: r.integer(),
            })
        })
    }

    /// The form in the dimension `N`, the number of its coefficients.
    fn form<const N: usize>(self, operation: &'static str) -> Result<SymbolicIndex<N>, Refusal> {
        let coefficients = array::<i64, N>(self.coefficients, "the coefficients", operation)?;
        SymbolicIndex::new(coefficients, self.constant).map_err(Refusal::of(operation))
    }
}

/// The constructor and `fromJSON` of `SymbolicIndex`.
fn form_made<const N: usize>(
    given: GivenForm,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(&given.form::<N>(operation)?, operation)
}

/// `new SymbolicIndex(coefficients, constant)`: the form of the coefficients of h, k, l and the
/// constant.
///
/// # Errors
///
/// The refusals of the boundary and of [`SymbolicIndex::new`].
#[wasm_bindgen]
pub fn symbolic_index_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] form: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndex";
    let given = GivenForm::read(form, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "the coefficients",
        OPERATION,
        form_made(given, OPERATION)
    )?)
}

/// `SymbolicIndex.fromJSON(json)`: the form of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of [`SymbolicIndex::new`].
#[wasm_bindgen]
pub fn symbolic_index_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] form: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndex.fromJSON";
    let given = GivenForm::read(form, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "coefficients",
        OPERATION,
        form_made(given, OPERATION)
    )?)
}

/// `SymbolicIndex.parse(text, dimension)`.
fn form_parsed<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    let form: SymbolicIndex<N> = text.parse().map_err(Refusal::of(operation))?;
    Flat::of(&form, operation)
}

/// `SymbolicIndex.parse(text, dimension)`: the form the crate reads in the dimension given.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in which the
/// crate reads the text where it reads it in others.
#[wasm_bindgen]
pub fn symbolic_index_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndex.parse";
    let input = text(input, "the text", OPERATION)?;
    let n = dimension_given(dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        form_parsed(&input, OPERATION)
    )
    .map_err(|refusal| {
        refusal.remedied(|| {
            remedy_of_argument(
                "the dimension",
                &dimensions_reading!(n, SymbolicIndex, &input),
            )
        })
    })?)
}

/// `SymbolicIndex.default(dimension)`.
fn form_default<const N: usize>(operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(&SymbolicIndex::<N>::default(), operation)
}

/// `SymbolicIndex.default(dimension)`: the crate's default form of the dimension, 0.
///
/// # Errors
///
/// The refusals of the boundary for the dimension.
#[wasm_bindgen]
pub fn symbolic_index_default(
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndex.default";
    let n = dimension_given(dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        form_default(OPERATION)
    )?)
}

/// `toString()` of `SymbolicIndex`.
fn form_written<const N: usize>(
    given: GivenForm,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(given.form::<N>(operation)?.to_string())
}

/// `toString()` of `SymbolicIndex`: the crate's text.
///
/// # Errors
///
/// The refusals of the boundary for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_index_to_string(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] form: &[f64],
) -> Result<String, JsValue> {
    const OPERATION: &str = "SymbolicIndex.toString";
    let given = GivenForm::read(form, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "the coefficients",
        OPERATION,
        form_written(given, OPERATION)
    )?)
}

/// `equals(other)` of `SymbolicIndex`: forms of different dimensions are values of different types,
/// never equal.
fn form_equal<const N: usize>(
    given: GivenForm,
    other: GivenForm,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let this = given.form::<N>(operation)?;
    if other.coefficients.len() != N {
        return Ok(false);
    }
    Ok(this == other.form::<N>(operation)?)
}

/// `equals(other)` of `SymbolicIndex` (`Eq` of the crate).
///
/// # Errors
///
/// The refusals of the boundary for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_index_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] form: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymbolicIndex.equals";
    let given = GivenForm::read(form, OPERATION)?;
    let other = GivenForm::read(other, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "the coefficients",
        OPERATION,
        form_equal(given, other, OPERATION)
    )?)
}

/// `value(values)` of `SymbolicIndex`.
fn form_value<const N: usize>(
    given: GivenForm,
    values: Vec<i64>,
    operation: &'static str,
) -> Result<f64, Refusal> {
    let form = given.form::<N>(operation)?;
    let values = Hkl(of_value::<i64, N>(
        values,
        "the face of the values",
        operation,
    )?);
    let v = form.value(values).map_err(Refusal::of(operation))?;
    crate::boundary::integer_result(v, operation)
}

/// `value(values)` of `SymbolicIndex`: the value of the form for the values h, k, l of an `Hkl` of
/// its dimension.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for values of another dimension, and the
/// refusals of [`SymbolicIndex::value`].
#[wasm_bindgen]
pub fn symbolic_index_value(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] form: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] values: &[f64],
) -> Result<f64, JsValue> {
    const OPERATION: &str = "SymbolicIndex.value";
    let given = GivenForm::read(form, OPERATION)?;
    let values = integers(values, OPERATION)?;
    Ok(by_dimension!(
        given.coefficients.len(),
        "the coefficients",
        OPERATION,
        form_value(given, values, OPERATION)
    )?)
}

/// The text and the dimension of symbolic Miller indices as the fields of a flat result.
pub(crate) struct SymbolicParts {
    text: String,
    dimension: f64,
}

encode_fields!(SymbolicParts { text, dimension });

impl SymbolicParts {
    /// The text and the dimension of `indices`.
    pub(crate) fn of<const N: usize>(indices: &SymbolicIndices<N>) -> Self {
        // N is 1, 2 or 3.
        #[allow(clippy::cast_precision_loss)]
        let dimension = N as f64;
        Self {
            text: indices.to_string(),
            dimension,
        }
    }
}

/// The symbolic indices of the text in the dimension `N`.
fn symbolic<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<SymbolicIndices<N>, Refusal> {
    text.parse().map_err(Refusal::of(operation))
}

/// `SymbolicIndices.parse(text, dimension)` and `fromJSON`.
fn symbolic_made<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    let indices = symbolic::<N>(text, operation)?;
    Flat::of(&SymbolicParts::of(&indices), operation)
}

/// The text and the dimension of symbolic indices that a caller or an instance passes.
fn symbolic_given(
    input: &JsValue,
    dimension: &JsValue,
    operation: &'static str,
) -> Result<(String, usize), Refusal> {
    Ok((
        text(input, "the text", operation)?,
        dimension_given(dimension, operation)?,
    ))
}

/// `SymbolicIndices.parse(text, dimension)`: the symbolic indices the crate reads.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`, with the dimensions in which the
/// crate reads the text where it reads it in others.
#[wasm_bindgen]
pub fn symbolic_indices_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndices.parse";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_made(&input, OPERATION)
    )
    .map_err(|refusal| {
        refusal.remedied(|| {
            remedy_of_argument(
                "the dimension",
                &dimensions_reading!(n, SymbolicIndices, &input),
            )
        })
    })?)
}

/// `SymbolicIndices.fromJSON(json)`: the symbolic indices of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr`.
#[wasm_bindgen]
pub fn symbolic_indices_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndices.fromJSON";
    let (input, n) = (
        text(input, "text", OPERATION)?,
        dimension_field(dimension, OPERATION)?,
    );
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_made(&input, OPERATION)
    )?)
}

/// `toString()` of `SymbolicIndices`.
fn symbolic_written<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(symbolic::<N>(text, operation)?.to_string())
}

/// `toString()` of `SymbolicIndices`: the crate's text.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_indices_to_string(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "SymbolicIndices.toString";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_written(&input, OPERATION)
    )?)
}

/// `indices()` of `SymbolicIndices`.
fn symbolic_indices_of<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(symbolic::<N>(text, operation)?.indices(), operation)
}

/// `indices()` of `SymbolicIndices`: the indices h, k, l.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_indices_indices(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndices.indices";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_indices_of(&input, OPERATION)
    )?)
}

/// `hasI()` of `SymbolicIndices`.
fn symbolic_has_i<const N: usize>(text: &str, operation: &'static str) -> Result<bool, Refusal> {
    Ok(symbolic::<N>(text, operation)?.has_i())
}

/// `hasI()` of `SymbolicIndices`: whether the indices have i of hexagonal axes.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_indices_has_i(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymbolicIndices.hasI";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_has_i(&input, OPERATION)
    )?)
}

/// `i()` of `SymbolicIndices`.
fn symbolic_i<const N: usize>(text: &str, operation: &'static str) -> Result<Vec<f64>, Refusal> {
    Flat::of(&symbolic::<N>(text, operation)?.i(), operation)
}

/// `i()` of `SymbolicIndices`: the index i of hexagonal axes, `undefined` without it.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_indices_i(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndices.i";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_i(&input, OPERATION)
    )?)
}

/// `substitute(values)` of `SymbolicIndices`.
fn symbolic_substitute<const N: usize>(
    text: &str,
    values: Vec<i64>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let indices = symbolic::<N>(text, operation)?;
    let values = Hkl(of_value::<i64, N>(
        values,
        "the face of the values",
        operation,
    )?);
    let hkl = indices.substitute(values).map_err(Refusal::of(operation))?;
    Flat::of(&integers_result(hkl.0, operation)?, operation)
}

/// `substitute(values)` of `SymbolicIndices`: the face for the values h, k, l of an `Hkl`.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for values of another dimension, and the
/// refusals of [`SymbolicIndices::substitute`].
#[wasm_bindgen]
pub fn symbolic_indices_substitute(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] values: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymbolicIndices.substitute";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    let values = integers(values, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_substitute(&input, values, OPERATION)
    )?)
}

/// `equals(other)` of `SymbolicIndices`.
fn symbolic_equal<const N: usize>(
    text: &str,
    other: &(String, usize),
    operation: &'static str,
) -> Result<bool, Refusal> {
    let this = symbolic::<N>(text, operation)?;
    if other.1 != N {
        return Ok(false);
    }
    Ok(this == symbolic::<N>(&other.0, operation)?)
}

/// `equals(other)` of `SymbolicIndices` (`Eq` of the crate); indices of different dimensions are
/// values of different types, never equal.
///
/// # Errors
///
/// The refusals of the boundary and of the crate's `FromStr` for an instance that is none.
#[wasm_bindgen]
pub fn symbolic_indices_equals(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] dimension: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "string")] other_input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] other_dimension: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymbolicIndices.equals";
    let (input, n) = symbolic_given(input, dimension, OPERATION)?;
    let other = symbolic_given(other_input, other_dimension, OPERATION)?;
    Ok(by_dimension!(
        n,
        "the dimension",
        OPERATION,
        symbolic_equal(&input, &other, OPERATION)
    )?)
}

/// Coordinates as a result: the rows of the linear part and the constant terms.
impl<const N: usize> Encode for Coordinates<N> {
    fn encode(&self, out: &mut Flat) {
        self.linear.encode(out);
        self.constant.encode(out);
    }
}

/// The parts of `coordinates`, a result of `operation`.
fn coordinates_result<const N: usize>(
    coordinates: &Coordinates<N>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(coordinates, operation)
}

/// The linear part and the constant terms of coordinates as a caller or an instance passes them.
pub(crate) struct GivenCoordinates {
    linear: Vec<Vec<i64>>,
    constant: Vec<Rational>,
}

impl GivenCoordinates {
    /// The coordinates that the layer wrote (`writeCoordinates` of `ts/coordinates.ts`): the
    /// rows of the integer linear part and the rational constant terms.
    pub(crate) fn read_from(r: &mut Input) -> Result<Self, Refusal> {
        Ok(Self {
            linear: r.list(|r| Ok(r.integers()))?,
            constant: r.rationals()?,
        })
    }

    /// The coordinates of the input `data` of `operation`.
    pub(crate) fn read(data: &[f64], operation: &'static str) -> Result<Self, Refusal> {
        Input::read(data, operation, Self::read_from)
    }

    /// The coordinates in the dimension `N`, its parts named as the fields that a caller passes
    /// to the constructor and in the JSON form, `linear` and `constant`.
    pub(crate) fn coordinates<const N: usize>(
        self,
        operation: &'static str,
    ) -> Result<Coordinates<N>, Refusal> {
        Ok(Coordinates {
            linear: square::<i64, N>(self.linear, "linear", operation)?,
            constant: vector::<Rational, N>(self.constant, "constant", operation)?,
        })
    }
}

/// The constructor and `fromJSON` of `Coordinates`.
fn coordinates_made<const N: usize>(
    given: GivenCoordinates,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    coordinates_result(&given.coordinates::<N>(operation)?, operation)
}

/// `new Coordinates(linear, constant)`: the coordinates M·(x, y, z) + c.
///
/// # Errors
///
/// The refusals of the boundary for the parts and their shapes.
#[wasm_bindgen]
pub fn coordinates_new(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] coordinates: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Coordinates";
    let given = GivenCoordinates::read(coordinates, OPERATION)?;
    Ok(by_dimension!(
        given.linear.len(),
        "linear",
        OPERATION,
        coordinates_made(given, OPERATION)
    )?)
}

/// `Coordinates.fromJSON(json)`: the coordinates of the fields of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary for the parts and their shapes.
#[wasm_bindgen]
pub fn coordinates_from_json(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] coordinates: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Coordinates.fromJSON";
    let given = GivenCoordinates::read(coordinates, OPERATION)?;
    Ok(by_dimension!(
        given.linear.len(),
        "linear",
        OPERATION,
        coordinates_made(given, OPERATION)
    )?)
}

/// `Coordinates.fromLinear(linear)`.
fn coordinates_from_linear_n<const N: usize>(
    linear: Vec<Vec<i64>>,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let linear = square::<i64, N>(linear, "linear", operation)?;
    coordinates_result(&Coordinates::from_linear(linear), operation)
}

/// `Coordinates.fromLinear(linear)`: the coordinates M·(x, y, z) without constant terms.
///
/// # Errors
///
/// The refusals of the boundary for the matrix and its shape.
#[wasm_bindgen]
pub fn coordinates_from_linear(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] linear: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Coordinates.fromLinear";
    let linear = integer_rows(linear, OPERATION)?;
    Ok(by_dimension!(
        linear.len(),
        "linear",
        OPERATION,
        coordinates_from_linear_n(linear, OPERATION)
    )?)
}

/// `Coordinates.parse(text)`.
fn coordinates_parsed<const N: usize>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let coordinates: Coordinates<N> = text.parse().map_err(Refusal::of(operation))?;
    coordinates_result(&coordinates, operation)
}

/// `Coordinates.parse(text)`: the coordinates the crate reads, in the first of the dimensions 1,
/// 2 and 3 in which it reads the text, as `SymOp.parse` reads an operation (no text is read in
/// two; `crates/MAPPING.md`, decision 4).
///
/// # Errors
///
/// The refusals of the boundary; for a text read in no dimension, the crate's refusal of it in
/// the dimension of the number of coordinates it separates by commas, 1 to 3, and of any other
/// number in three dimensions (decision 4).
#[wasm_bindgen]
pub fn coordinates_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Coordinates.parse";
    let input = text(input, "the text", OPERATION)?;
    let read = [
        coordinates_parsed::<1>,
        coordinates_parsed::<2>,
        coordinates_parsed::<3>,
    ];
    if let Some(coordinates) = read.iter().find_map(|f| f(&input, OPERATION).ok()) {
        return Ok(coordinates);
    }
    // The dimension of the refusal, by the count of `crates/MAPPING.md`, decision 4; it decides
    // nothing that the crate reads.
    let n = match input.split(',').count() {
        n @ 1..=3 => n,
        _ => 3,
    };
    Ok(read[n - 1](&input, OPERATION)?)
}

/// `toString()` of `Coordinates`.
fn coordinates_written<const N: usize>(
    given: GivenCoordinates,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(given.coordinates::<N>(operation)?.to_string())
}

/// `toString()` of `Coordinates`: the crate's text.
///
/// # Errors
///
/// The refusals of the boundary for an instance that is none.
#[wasm_bindgen]
pub fn coordinates_to_string(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] coordinates: &[f64],
) -> Result<String, JsValue> {
    const OPERATION: &str = "Coordinates.toString";
    let given = GivenCoordinates::read(coordinates, OPERATION)?;
    Ok(by_dimension!(
        given.linear.len(),
        "the linear part",
        OPERATION,
        coordinates_written(given, OPERATION)
    )?)
}

/// `substitute(values)` of `Coordinates`.
fn coordinates_substituted<const N: usize>(
    this: GivenCoordinates,
    values: Coefficients,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let this = this.coordinates::<N>(operation)?;
    let point: Image<N> = match values.fixed::<N>("the vector of values", operation)? {
        Fixed::Exact(x) => this.substitute(x).map(Image::from),
        Fixed::Float(x) => this.substitute(x).map(Image::from),
        Fixed::Indices(_) => return Err(Coefficients::point_as_indices(operation)),
    }
    .map_err(Refusal::of(operation))?;
    point.flat(operation)
}

/// `substitute(values)` of `Coordinates`: the point M·(x, y, z) + c, exact or in floating point.
///
/// # Errors
///
/// The refusals of the boundary, a `RangeError` for values of another number, and the refusals of
/// [`Coordinates::substitute`].
#[wasm_bindgen]
pub fn coordinates_substitute(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] coordinates: &[f64],
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] values: &[f64],
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "Coordinates.substitute";
    let this = GivenCoordinates::read(coordinates, OPERATION)?;
    let values = Coefficients::read(kind, values, "the vector of values", OPERATION)?;
    Ok(by_dimension!(
        this.linear.len(),
        "the linear part",
        OPERATION,
        coordinates_substituted(this, values, OPERATION)
    )?)
}

/// `equals(other)` of `Coordinates`.
fn coordinates_equal<const N: usize>(
    this: GivenCoordinates,
    that: GivenCoordinates,
    operation: &'static str,
) -> Result<bool, Refusal> {
    let this = this.coordinates::<N>(operation)?;
    if that.linear.len() != N {
        return Ok(false);
    }
    Ok(this == that.coordinates::<N>(operation)?)
}

/// `equals(other)` of `Coordinates` (`Eq` of the crate); coordinates of different dimensions are
/// values of different types, never equal.
///
/// # Errors
///
/// The refusals of the boundary for an instance that is none.
#[wasm_bindgen]
pub fn coordinates_equals(
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] coordinates: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] other: &[f64],
) -> Result<bool, JsValue> {
    const OPERATION: &str = "Coordinates.equals";
    let this = GivenCoordinates::read(coordinates, OPERATION)?;
    let that = GivenCoordinates::read(other, OPERATION)?;
    Ok(by_dimension!(
        this.linear.len(),
        "the linear part",
        OPERATION,
        coordinates_equal(this, that, OPERATION)
    )?)
}

//! [`SymOp`] for the class `SymOp` of the layer in TypeScript (`crates/MAPPING.md`,
//! "Operations", decision 4): an operation holds its linear part, its translation part (an affine
//! operation) and its time reversal (an operation of a magnetic group) as plain values, which pass
//! the boundary with each question and which the crate reads again as an operation of the type
//! they give: the dimension by the number of rows, `PointOp` or `AffineOp` by the translation part,
//! `NonMagnetic` or `Magnetic` by the time reversal. Every value is made, read, written, compared
//! and answered by the crate.

use serde::Deserialize;
use symcrys::{
    CoordinateChange, Hkl, Magnetic, NonMagnetic, Rational, SymOp, TimeReversal, TranslationPart,
    Uvw, Vector,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::arrays::{
    Item, array, dimension, dimension_given, integers, integers_result, rationals, rows, square,
    vector,
};
use crate::boundary::{Refusal, flag, index_of, number, remedy, serde_reason, text, type_of};
use crate::change::change_given;
use crate::flat::{Encode, Flat};
use crate::vectors::{Coefficients, Fixed, Image};

/// An operation as a result: the rows of its linear part W, the translation part w of an affine
/// operation (an option), the time reversal of an operation of a magnetic group (an option).
impl<const N: usize, T: Reversal, W: Translation<N>> Encode for SymOp<N, T, W> {
    fn encode(&self, out: &mut Flat) {
        self.linear_part().encode(out);
        self.translation_part().encode_part(out);
        self.time_reversal().given().encode(out);
    }
}

/// The time-reversal part of an operation as the boundary gives it: none, or whether the
/// operation reverses time.
pub(crate) trait Reversal: TimeReversal + Copy {
    /// The part of the time reversal given, which the kind of the operation has chosen.
    fn of(given: Option<bool>) -> Self;
    /// The time reversal as the boundary gives it.
    fn given(self) -> Option<bool>;
}

impl Reversal for NonMagnetic {
    fn of(_: Option<bool>) -> Self {
        Self
    }
    fn given(self) -> Option<bool> {
        None
    }
}

impl Reversal for Magnetic {
    fn of(given: Option<bool>) -> Self {
        Self(given.unwrap_or(false))
    }
    fn given(self) -> Option<bool> {
        Some(self.0)
    }
}

/// The translation part of an operation as the boundary gives it: none for a point operation,
/// the rationals of an affine one.
pub(crate) trait Translation<const N: usize>: TranslationPart<N> + Copy {
    /// The part of the rationals given, which the kind of the operation has chosen.
    fn of(
        given: Option<Vec<Rational>>,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal>;
    /// Writes the part as a result gives it: none, or the rationals.
    fn encode_part(&self, out: &mut Flat);
    /// The operation in the coordinates of `change` (`transformed`).
    fn transformed<T: TimeReversal>(
        op: &SymOp<N, T, Self>,
        change: &CoordinateChange<N>,
    ) -> symcrys::Result<SymOp<N, T, Self>>;
}

impl<const N: usize> Translation<N> for () {
    fn of(_: Option<Vec<Rational>>, _: &str, _: &'static str) -> Result<Self, Refusal> {
        Ok(())
    }
    fn encode_part(&self, out: &mut Flat) {
        // None.
        out.number(0.0);
    }
    fn transformed<T: TimeReversal>(
        op: &SymOp<N, T, Self>,
        change: &CoordinateChange<N>,
    ) -> symcrys::Result<SymOp<N, T, Self>> {
        op.transformed(change)
    }
}

impl<const N: usize> Translation<N> for Vector<Rational, N> {
    fn of(
        given: Option<Vec<Rational>>,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        vector(
            given.unwrap_or_default(),
            &format!("the translation part of {name}"),
            operation,
        )
    }
    fn encode_part(&self, out: &mut Flat) {
        Some(self).encode(out);
    }
    fn transformed<T: TimeReversal>(
        op: &SymOp<N, T, Self>,
        change: &CoordinateChange<N>,
    ) -> symcrys::Result<SymOp<N, T, Self>> {
        op.transformed(change)
    }
}

/// The operations of a list, a result of `operation`.
pub(crate) fn list<const N: usize, T: Reversal, W: Translation<N>>(
    ops: &[SymOp<N, T, W>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(ops, operation)
}

/// The fields of an operation that a caller or an instance passes: those of a `SymOp` of the
/// package or of its JSON form.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fields {
    linear: Item,
    #[serde(default)]
    translation: Option<Item>,
    #[serde(default)]
    time_reversal: Option<Item>,
}

/// An operation as a caller or an instance passes it, of any dimension and kind.
pub(crate) struct Given {
    linear: Vec<Vec<i64>>,
    translation: Option<Vec<Rational>>,
    time_reversal: Option<bool>,
}

impl Given {
    /// The parts `linear`, `translation` and `time_reversal`, the arguments of `operation` named
    /// `name`, each `undefined` where it is absent.
    fn read_parts(
        linear: &JsValue,
        translation: &JsValue,
        time_reversal: &JsValue,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        let linear = rows(
            linear,
            &format!("the linear part of {name}"),
            operation,
            integers,
        )?;
        let translation = if translation.is_undefined() {
            None
        } else {
            Some(rationals(
                translation,
                &format!("the translation part of {name}"),
                operation,
            )?)
        };
        let time_reversal = flag(
            time_reversal,
            &format!("the time reversal of {name}"),
            operation,
        )?;
        Ok(Self {
            linear,
            translation,
            time_reversal,
        })
    }

    /// The operation `value`, an object of its parts, the argument `name` of `operation`.
    pub(crate) fn read(
        value: &JsValue,
        name: &str,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        let refused = |reason: String| {
            Refusal::Type(format!(
                "{operation}: {name} must be an operation, an object of its linear part, its \
                 translation part and its time reversal: {reason}"
            ))
        };
        if !value.is_object() || value.is_array() {
            return Err(refused(type_of(value)));
        }
        let fields: Fields =
            serde_wasm_bindgen::from_value(value.clone()).map_err(|e| refused(serde_reason(&e)))?;
        let absent = JsValue::UNDEFINED;
        Self::read_parts(
            &fields.linear.0,
            fields.translation.as_ref().map_or(&absent, |t| &t.0),
            fields.time_reversal.as_ref().map_or(&absent, |t| &t.0),
            name,
            operation,
        )
    }

    /// The number of rows of the linear part, the dimension.
    pub(crate) fn dimension(&self) -> usize {
        self.linear.len()
    }

    /// Whether it carries a time reversal and a translation part: its kind.
    pub(crate) fn kind(&self) -> (bool, bool) {
        (self.time_reversal.is_some(), self.translation.is_some())
    }

    /// The operation of the crate of the type `SymOp<N, T, W>` that its kind gives.
    pub(crate) fn typed<const N: usize, T: Reversal, W: Translation<N>>(
        self,
        name: &str,
        operation: &'static str,
    ) -> Result<SymOp<N, T, W>, Refusal> {
        let linear = square::<i64, N>(
            self.linear,
            &format!("the linear part of {name}"),
            operation,
        )?;
        let translation = W::of(self.translation, name, operation)?;
        SymOp::new(linear, translation, T::of(self.time_reversal)).map_err(Refusal::of(operation))
    }
}

/// Calls `$f::<N, T, W>($args)` for the operation type of the dimension `$n` and the kind
/// `($magnetic, $affine)`: `T` `Magnetic` where it carries time reversal, `W` a vector of
/// rationals where it has a translation part.
macro_rules! by_kind {
    ($n:expr, $kind:expr, $f:ident($($arg:expr),* $(,)?)) => {
        match ($n, $kind) {
            (1, (false, false)) => $f::<1, NonMagnetic, ()>($($arg),*),
            (1, (false, true)) => $f::<1, NonMagnetic, Vector<Rational, 1>>($($arg),*),
            (1, (true, false)) => $f::<1, Magnetic, ()>($($arg),*),
            (1, (true, true)) => $f::<1, Magnetic, Vector<Rational, 1>>($($arg),*),
            (2, (false, false)) => $f::<2, NonMagnetic, ()>($($arg),*),
            (2, (false, true)) => $f::<2, NonMagnetic, Vector<Rational, 2>>($($arg),*),
            (2, (true, false)) => $f::<2, Magnetic, ()>($($arg),*),
            (2, (true, true)) => $f::<2, Magnetic, Vector<Rational, 2>>($($arg),*),
            (_, (false, false)) => $f::<3, NonMagnetic, ()>($($arg),*),
            (_, (false, true)) => $f::<3, NonMagnetic, Vector<Rational, 3>>($($arg),*),
            (_, (true, false)) => $f::<3, Magnetic, ()>($($arg),*),
            (_, (true, true)) => $f::<3, Magnetic, Vector<Rational, 3>>($($arg),*),
        }
    };
}

/// The operation `value` that an instance passes to `operation`, read in the type its kind gives,
/// and the dimension, checked.
fn this(value: &JsValue, operation: &'static str) -> Result<(Given, usize), Refusal> {
    let given = Given::read(value, "the operation", operation)?;
    let n = dimension(given.dimension(), "the linear part", operation)?;
    Ok((given, n))
}

/// The constructor and `fromJSON`: the parts of the operation the crate makes.
fn made<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(
        &given.typed::<N, T, W>("the operation", operation)?,
        operation,
    )
}

/// `new SymOp(linear, translation, { timeReversal })`: the parts of the operation (W, w) the
/// crate makes, a point operation without `translation`, an operation of a magnetic group with
/// `timeReversal`.
///
/// # Errors
///
/// The refusals of the boundary and of `SymOp::new`.
#[wasm_bindgen]
pub fn sym_op_new(
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] translation: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] time_reversal: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp";
    let given = Given::read_parts(
        linear,
        translation,
        time_reversal,
        "the operation",
        OPERATION,
    )?;
    let n = dimension(given.dimension(), "the linear part", OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, made(given, OPERATION))?)
}

/// `SymOp.fromJSON(json)`: the parts of the operation of the JSON form.
///
/// # Errors
///
/// The refusals of the boundary and of `SymOp::new`.
#[wasm_bindgen]
pub fn sym_op_from_json(
    #[wasm_bindgen(unchecked_param_type = "unknown")] json: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.fromJSON";
    let given = Given::read(json, "the JSON form", OPERATION)?;
    let n = dimension(given.dimension(), "the linear part", OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, made(given, OPERATION))?)
}

/// `SymOp.identity(dimension, options)`.
fn identity<const N: usize, T: Reversal, W: Translation<N>>(
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    Flat::of(&SymOp::<N, T, W>::identity(), operation)
}

/// `SymOp.identity(dimension, { translation, magnetic })`: the identity of the type the options
/// state (`GUIDE.md` §5, "Kinds of a generic type"), affine with `translation`, of a magnetic group
/// with `magnetic`, where it does not reverse time.
///
/// # Errors
///
/// A `TypeError` for a dimension that is no integer or options that are no booleans; a
/// `RangeError` for a dimension other than 1, 2 or 3.
#[wasm_bindgen]
pub fn sym_op_identity(
    #[wasm_bindgen(unchecked_param_type = "number")] n: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean | undefined")] translation: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean | undefined")] magnetic: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.identity";
    let n = dimension_given(
        index_of(
            number(n, "the dimension", OPERATION)?,
            "the dimension",
            OPERATION,
        )?,
        OPERATION,
    )?;
    let affine = flag(translation, "the option translation", OPERATION)?.unwrap_or(false);
    let magnetic = flag(magnetic, "the option magnetic", OPERATION)?.unwrap_or(false);
    Ok(by_kind!(n, (magnetic, affine), identity(OPERATION))?)
}

/// The operation of the type `SymOp<N, T, W>` that the crate reads from `text`.
fn parsed<const N: usize, T: Reversal, W: Translation<N>>(
    text: &str,
) -> symcrys::Result<SymOp<N, T, W>> {
    text.parse()
}

/// The operation of the text read as `SymOp<N, T, W>`, as a result, `None` where the crate does
/// not read it so.
fn read_as<const N: usize, T: Reversal, W: Translation<N>>(
    text: &str,
    operation: &'static str,
) -> Result<Option<Vec<f64>>, Refusal> {
    match parsed::<N, T, W>(text) {
        Ok(op) => Flat::of(&op, operation).map(Some),
        Err(_) => Ok(None),
    }
}

/// The refusal of a text that is no operation of the kind: the crate's error of reading it as
/// `SymOp<N, T, W>`, `N` the dimension of its coordinates ([`coordinates_of`]).
fn unread<const N: usize, T: Reversal, W: Translation<N>>(
    text: &str,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    match parsed::<N, T, W>(text) {
        Ok(op) => Flat::of(&op, operation),
        Err(e) => Err(Refusal::of(operation)(e)),
    }
}

/// The spellings of a last entry +1 or −1, without white space, that the crate reads as a time
/// reversal (`docs/conventions.md`, "Text form of operations").
const REVERSALS: [&str; 5] = ["+1", "-1", "\u{2212}1", "\u{2010}1", "\u{2011}1"];

/// The dimension in which the crate is asked for its refusal of a text that it reads in none:
/// the number of the entries separated by commas before a `[`, but for a last entry ±1 without a
/// moment, which the crate reads as a time reversal in either kind (an operation without time
/// reversal is refused for it); three where that number is not 1, 2 or 3. It decides only the
/// dimension of the error, nothing that the crate reads (decision 4).
fn coordinates_of(text: &str) -> usize {
    let (coordinates, moment) = match text.split_once('[') {
        Some((coordinates, _)) => (coordinates, true),
        None => (text, false),
    };
    let entries: Vec<String> = coordinates
        .split(',')
        .map(|entry| entry.chars().filter(|c| !c.is_whitespace()).collect())
        .collect();
    let reversal = !moment
        && entries.len() > 1
        && entries
            .last()
            .is_some_and(|last| REVERSALS.contains(&last.as_str()));
    match entries.len() - usize::from(reversal) {
        n @ 1..=3 => n,
        _ => 3,
    }
}

/// `SymOp.parse(text, { translation, magnetic })`: the parts of the operation the crate reads as
/// the type the options state (`GUIDE.md` §5, "Kinds of a generic type"), affine with
/// `translation`, of a magnetic group with `magnetic`, of the dimension the text gives: the first
/// of the dimensions 1, 2 and 3 in which the crate reads it as that type.
///
/// # Errors
///
/// A `TypeError` for a text that is no string or an option that is no boolean; the crate's
/// refusal of the text as the type of the options, in the dimension of its coordinates, with the
/// options under which the crate reads it where it reads it as an operation of another kind.
#[wasm_bindgen]
pub fn sym_op_parse(
    #[wasm_bindgen(unchecked_param_type = "string")] input: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean | undefined")] translation: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "boolean | undefined")] magnetic: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.parse";
    let input = text(input, "the text", OPERATION)?;
    let affine = flag(translation, "the option translation", OPERATION)?.unwrap_or(false);
    let magnetic = flag(magnetic, "the option magnetic", OPERATION)?.unwrap_or(false);
    for n in 1..=3 {
        if let Some(op) = by_kind!(n, (magnetic, affine), read_as(&input, OPERATION))? {
            return Ok(op);
        }
    }
    let n = coordinates_of(&input);
    Ok(by_kind!(n, (magnetic, affine), unread(&input, OPERATION))
        .map_err(|refusal| refusal.remedied(|| kind_remedy(&input, magnetic, affine)))?)
}

/// Whether the crate reads `text` as `SymOp<N, T, W>`.
fn reads<const N: usize, T: Reversal, W: Translation<N>>(text: &str) -> bool {
    parsed::<N, T, W>(text).is_ok()
}

/// The sentence on the options of a text that the crate refuses as an operation of the kind
/// `(magnetic, affine)` and reads, in a dimension of 1, 2 or 3, as one of another kind: the first
/// of the other time reversal, the translation part where the kind has none, and both, with the
/// options that state it. `None` where the crate reads it in no other kind.
fn kind_remedy(text: &str, magnetic: bool, affine: bool) -> Option<String> {
    let mut kinds = vec![(!magnetic, affine)];
    if !affine {
        kinds.extend([(magnetic, true), (!magnetic, true)]);
    }
    let (m, a) = kinds
        .into_iter()
        .find(|&(m, a)| (1..=3).any(|n| by_kind!(n, (m, a), reads(text))))?;
    let options: Vec<String> = [("translation", a, affine), ("magnetic", m, magnetic)]
        .into_iter()
        .filter(|&(_, read, stated)| read != stated)
        .map(|(name, read, _)| format!("{name}: {read}"))
        .collect();
    let kind = format!(
        "as {} operation {}",
        if a { "an affine" } else { "a point" },
        if m {
            "of a magnetic group"
        } else {
            "without time reversal"
        }
    );
    Some(remedy(&kind, &format!("{{ {} }}", options.join(", "))))
}

/// `toString()`: the crate's text of the operation.
fn written<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    operation: &'static str,
) -> Result<String, Refusal> {
    Ok(given
        .typed::<N, T, W>("the operation", operation)?
        .to_string())
}

/// `toString()` of `SymOp`: the crate's text, `x,-y,z+1/2`, with the moment of an operation of a
/// magnetic group, `-x,y,-z [u,-v,w]`.
///
/// # Errors
///
/// The refusals of the boundary for the parts of an instance that is none.
#[wasm_bindgen]
pub fn sym_op_to_string(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
) -> Result<String, JsValue> {
    const OPERATION: &str = "SymOp.toString";
    let (given, n) = this(op, OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, written(given, OPERATION))?)
}

/// `hasTimeReversal()`.
fn reverses<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    operation: &'static str,
) -> Result<bool, Refusal> {
    Ok(given
        .typed::<N, T, W>("the operation", operation)?
        .has_time_reversal())
}

/// `hasTimeReversal()` of `SymOp`: whether the operation is combined with time reversal.
///
/// # Errors
///
/// The refusals of the boundary for the parts of an instance that is none.
#[wasm_bindgen]
pub fn sym_op_has_time_reversal(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymOp.hasTimeReversal";
    let (given, n) = this(op, OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, reverses(given, OPERATION))?)
}

/// `equals(other)`: operations of different dimensions or kinds are values of different types,
/// never equal.
fn equal<const N: usize, T: Reversal, W: Translation<N>>(
    a: Given,
    b: Given,
    operation: &'static str,
) -> Result<bool, Refusal> {
    if b.dimension() != N || b.kind() != a.kind() {
        return Ok(false);
    }
    let a = a.typed::<N, T, W>("the operation", operation)?;
    let b = b.typed::<N, T, W>("the other operation", operation)?;
    Ok(a == b)
}

/// `equals(other)` of `SymOp`: whether the crate's operations are equal.
///
/// # Errors
///
/// The refusals of the boundary for the parts of an instance that is none.
#[wasm_bindgen]
pub fn sym_op_equals(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
) -> Result<bool, JsValue> {
    const OPERATION: &str = "SymOp.equals";
    let (a, n) = this(a, OPERATION)?;
    let b = Given::read(b, "the other operation", OPERATION)?;
    let kind = a.kind();
    Ok(by_kind!(n, kind, equal(a, b, OPERATION))?)
}

/// `compose(other)`: the product of two operations of one type.
fn composed<const N: usize, T: Reversal, W: Translation<N>>(
    a: Given,
    b: Given,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    if b.kind() != a.kind() {
        return Err(Refusal::Type(format!(
            "{operation}: the other operation is of another kind: both are point operations or \
             both affine, both with time reversal or both without"
        )));
    }
    let a = a.typed::<N, T, W>("the operation", operation)?;
    let b = b.typed::<N, T, W>("the other operation", operation)?;
    let product = a.compose(&b).map_err(Refusal::of(operation))?;
    Flat::of(&product, operation)
}

/// `compose(other)` of `SymOp`: the parts of the operation `this` after `other`.
///
/// # Errors
///
/// A `TypeError` for an operation of another kind, a `RangeError` for one of another dimension;
/// the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_compose(
    #[wasm_bindgen(unchecked_param_type = "unknown")] a: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] b: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.compose";
    let (a, n) = this(a, OPERATION)?;
    let b = Given::read(b, "the other operation", OPERATION)?;
    let kind = a.kind();
    Ok(by_kind!(n, kind, composed(a, b, OPERATION))?)
}

/// `inverse()`.
fn inverted<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, T, W>("the operation", operation)?;
    let inverse = op.inverse().map_err(Refusal::of(operation))?;
    Flat::of(&inverse, operation)
}

/// `inverse()` of `SymOp`: the parts of the inverse operation.
///
/// # Errors
///
/// The crate's refusals.
#[wasm_bindgen]
pub fn sym_op_inverse(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.inverse";
    let (given, n) = this(op, OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, inverted(given, OPERATION))?)
}

/// `point(x)`.
fn image_of_point<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    x: Coefficients,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, T, W>("the operation", operation)?;
    let image = match x.fixed::<N>("the point", operation)? {
        Fixed::Exact(v) => Image::Exact(op.point(v).map_err(Refusal::of(operation))?),
        Fixed::Float(v) => Image::Float(op.point(v).map_err(Refusal::of(operation))?),
        Fixed::Indices(_) => {
            return Err(Refusal::Type(format!(
                "{operation}: the point is an array of coordinates, not indices"
            )));
        }
    };
    image.flat(operation)
}

/// `point(x)` of `SymOp`: the image Wx + w of a point, exact or in floating point as its
/// coordinates are (`kind`).
///
/// # Errors
///
/// The refusals of the boundary for the point and its length; the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_point(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.point";
    let (given, n) = this(op, OPERATION)?;
    let x = Coefficients::read(kind, x, "the point", OPERATION)?;
    let op_kind = given.kind();
    Ok(by_kind!(n, op_kind, image_of_point(given, x, OPERATION))?)
}

/// `direction(uvw)` and `face(hkl)`.
fn image_of_indices<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    indices: Vec<i64>,
    face: bool,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, T, W>("the operation", operation)?;
    let name = if face { "the face" } else { "the direction" };
    let indices = array::<i64, N>(indices, name, operation)?;
    let image = if face {
        op.face(Hkl(indices)).map_err(Refusal::of(operation))?.0
    } else {
        op.direction(Uvw(indices))
            .map_err(Refusal::of(operation))?
            .0
    };
    Flat::of(&integers_result(image, operation)?, operation)
}

/// `direction(uvw)` of `SymOp`: the indices of the image W·`[uvw]` of a lattice direction.
///
/// # Errors
///
/// The refusals of the boundary for the indices and their number; the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_direction(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly number[]")] indices: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.direction";
    let (given, n) = this(op, OPERATION)?;
    let indices = integers(indices, "the indices of the direction", OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(
        n,
        kind,
        image_of_indices(given, indices, false, OPERATION)
    )?)
}

/// `face(hkl)` of `SymOp`: the Miller indices of the image of a face.
///
/// # Errors
///
/// The refusals of the boundary for the indices and their number; the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_face(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "readonly number[]")] indices: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.face";
    let (given, n) = this(op, OPERATION)?;
    let indices = integers(indices, "the indices of the face", OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(
        n,
        kind,
        image_of_indices(given, indices, true, OPERATION)
    )?)
}

/// `transformed(change)`.
fn changed<const N: usize, T: Reversal, W: Translation<N>>(
    given: Given,
    linear: &JsValue,
    shift: &JsValue,
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let op = given.typed::<N, T, W>("the operation", operation)?;
    let change = change_given::<N>(linear, shift, operation)?;
    let transformed = W::transformed(&op, &change).map_err(Refusal::of(operation))?;
    Flat::of(&transformed, operation)
}

/// `transformed(change)` of `SymOp`: the parts of the operation in the coordinates of the change
/// (P, p) that a `CoordinateChange` holds.
///
/// # Errors
///
/// A `RangeError` for a change of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn sym_op_transformed(
    #[wasm_bindgen(unchecked_param_type = "unknown")] op: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] linear: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] shift: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    const OPERATION: &str = "SymOp.transformed";
    let (given, n) = this(op, OPERATION)?;
    let kind = given.kind();
    Ok(by_kind!(n, kind, changed(given, linear, shift, OPERATION))?)
}

/// The operations of a list that a caller passes as `name`, each read as `Given`.
pub(crate) fn given_list(
    value: &JsValue,
    name: &str,
    operation: &'static str,
) -> Result<Vec<Given>, Refusal> {
    crate::arrays::entries(value, name, operation)?
        .iter()
        .enumerate()
        .map(|(i, op)| Given::read(op, &format!("operation {i} of {name}"), operation))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use symcrys::{Magnetic, SymOp};

    use super::coordinates_of;

    /// The spellings of a last entry ±1 that `coordinates_of` counts as a time reversal are those
    /// the crate reads so: over every character `c`, the crate reads `x,c1` as an operation of a
    /// magnetic group of one dimension exactly where `coordinates_of` counts one coordinate.
    #[test]
    fn a_last_entry_is_a_time_reversal_where_the_crate_reads_it_so() {
        for c in (0..=u32::from(char::MAX)).filter_map(char::from_u32) {
            let text = format!("x,{c}1");
            let read = SymOp::<1, Magnetic, ()>::from_str(&text).is_ok();
            assert_eq!(read, coordinates_of(&text) == 1, "{text:?}");
        }
        assert_eq!(coordinates_of("x,\u{2010}1"), 1);
        assert_eq!(coordinates_of("x,\u{2011}1"), 1);
        assert_eq!(coordinates_of("x , - 1"), 1);
        assert_eq!(coordinates_of("x,y,z,-1"), 3);
        assert_eq!(coordinates_of("x,y [u,v]"), 2);
        // A lone ±1 is a coordinate, not a time reversal after one.
        assert_eq!(coordinates_of("-1"), 1);
        assert_eq!(coordinates_of("+1"), 1);
    }
}

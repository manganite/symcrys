//! The conversions of the boundary that need no JavaScript, tested on the host: the error of the
//! crate as its variant and fields, named as in TypeScript (`crates/MAPPING.md`, rule X), with the
//! operation named as the caller called it; integers as `number`s, refused beyond ±(2⁵³ − 1)
//! (rule N); and numbers written as JavaScript writes them.

use std::borrow::Cow;
use std::fmt::Debug;

use serde::Serialize;
use symcrys::{ConventionalDefect, Error, GroupDefect, Rational, ToleranceDefect};

/// The largest integer that a `number` of JavaScript holds exactly, and every integer below it:
/// 2⁵³ − 1 (`Number.MAX_SAFE_INTEGER`). An integer of larger magnitude is refused as an overflow,
/// in the input, in a result and in the fields of an error (rule N).
pub(crate) const LARGEST_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// An integer beyond ±(2⁵³ − 1), which no `number` holds exactly.
#[derive(Debug, PartialEq)]
pub(crate) struct Unsafe;

/// The error with `operation` as the name of its operation: the public function of the package as
/// the caller called it (rule X).
pub(crate) fn named(error: Error, operation: &'static str) -> Error {
    let mut error = error;
    match &mut error {
        Error::Overflow { operation: named }
        | Error::Singular { operation: named }
        | Error::NotFinite { operation: named }
        | Error::OutOfRange { operation: named }
        | Error::ZeroVector { operation: named }
        | Error::InvalidInput {
            operation: named, ..
        }
        | Error::NotUnimodular {
            operation: named, ..
        }
        | Error::NotRational {
            operation: named, ..
        }
        | Error::NotInteger {
            operation: named, ..
        }
        | Error::NotChangeOfBasis { operation: named }
        | Error::NotWrittenFraction {
            operation: named, ..
        }
        | Error::InvalidTolerance {
            operation: named, ..
        }
        | Error::DivisionByZero { operation: named }
        | Error::Parse {
            operation: named, ..
        }
        | Error::NotGroup {
            operation: named, ..
        }
        | Error::OrderExceeded {
            operation: named, ..
        }
        | Error::MetricNotKept {
            operation: named, ..
        }
        | Error::SymmetryElementsExceeded {
            operation: named, ..
        }
        | Error::Ambiguous {
            operation: named, ..
        }
        | Error::UnknownSetting {
            operation: named, ..
        }
        | Error::NotOrthogonal {
            operation: named, ..
        }
        | Error::NotCrystallographic {
            operation: named, ..
        }
        | Error::NotCrystallographicOrder {
            operation: named, ..
        }
        | Error::NoGroupWithin {
            operation: named, ..
        }
        | Error::ToleranceBelowDeviation {
            operation: named, ..
        }
        | Error::NotConventional {
            operation: named, ..
        }
        | Error::NotClosed {
            operation: named, ..
        }
        | Error::FormUnresolved {
            operation: named, ..
        }
        | Error::NotIntrinsicallySymmetric {
            operation: named, ..
        } => *named = operation,
        // A variant that the crate adds later (`Error` is `#[non_exhaustive]`) keeps the crate's
        // name of the operation until it has its arm here.
        _ => {}
    }
    error
}

/// The fields of a variant of [`Error`], named as in TypeScript (`camelCase`), each number a
/// `number`; `data` of a `SymcrysError`.
#[derive(Debug, Serialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub(crate) enum Data {
    Operation {
        operation: &'static str,
    },
    InvalidInput {
        operation: &'static str,
        reason: &'static str,
    },
    NotUnimodular {
        operation: &'static str,
        determinant: String,
    },
    NotRational {
        operation: &'static str,
        entry: f64,
        tolerance: f64,
        largest_denominator: f64,
    },
    NotInteger {
        operation: &'static str,
        row: f64,
        column: f64,
        entry: Parts,
    },
    NotWrittenFraction {
        operation: &'static str,
        component: f64,
        value: f64,
    },
    InvalidTolerance {
        operation: &'static str,
        value: f64,
        kind: &'static str,
        bound: f64,
    },
    Parse {
        operation: &'static str,
        input: String,
        expected: String,
    },
    NotGroup {
        operation: &'static str,
        group_defect: Defect,
    },
    OrderExceeded {
        operation: &'static str,
        bound: f64,
    },
    Deviation {
        operation: &'static str,
        index: f64,
        deviation: f64,
    },
    SymmetryElementsExceeded {
        operation: &'static str,
        count: f64,
        bound: f64,
    },
    Ambiguous {
        operation: &'static str,
        input: String,
        candidates: Vec<String>,
    },
    UnknownSetting {
        operation: &'static str,
        number: f64,
        count: f64,
    },
    NotCrystallographicOrder {
        operation: &'static str,
        index: Option<f64>,
        deviation: f64,
    },
    NoGroupWithin {
        operation: &'static str,
        tolerance_defect: Defect,
    },
    ToleranceBelowDeviation {
        operation: &'static str,
        tolerance: f64,
        operator_deviation: f64,
    },
    NotConventional {
        operation: &'static str,
        conventional_defect: Defect,
    },
    NotClosed {
        operation: &'static str,
        left: f64,
        right: f64,
        product: f64,
    },
    FormUnresolved {
        operation: &'static str,
        dimension: f64,
        pivots: f64,
    },
    NotIntrinsicallySymmetric {
        operation: &'static str,
        component: f64,
        partner: f64,
        deviation: f64,
    },
    /// A variant without fields.
    None {},
}

/// A variant of [`GroupDefect`], [`ToleranceDefect`] or [`ConventionalDefect`] as TypeScript reads
/// it: an object told apart by `kind`, the name of the variant, with its fields.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum Defect {
    Pair {
        kind: Cow<'static, str>,
        first: f64,
        second: f64,
    },
    Product {
        kind: Cow<'static, str>,
        left: f64,
        right: f64,
    },
    Residual {
        kind: Cow<'static, str>,
        orthogonality: f64,
        closure: f64,
    },
    FarFrom {
        kind: Cow<'static, str>,
        index: f64,
        deviation: f64,
    },
    Element {
        kind: Cow<'static, str>,
        index: f64,
    },
    Unit {
        kind: Cow<'static, str>,
    },
}

/// The numerator and the denominator of a [`Rational`], `RationalParts` in TypeScript.
#[derive(Debug, Serialize)]
pub(crate) struct Parts {
    pub(crate) numerator: f64,
    pub(crate) denominator: f64,
}

impl Parts {
    /// The parts of `r`.
    pub(crate) fn of(r: Rational) -> Result<Self, Unsafe> {
        Ok(Self {
            numerator: exact(r.numer())?,
            denominator: exact(r.denom())?,
        })
    }
}

/// The `number` that holds `n` exactly.
pub(crate) fn exact(n: i64) -> Result<f64, Unsafe> {
    if n.unsigned_abs() > LARGEST_SAFE_INTEGER {
        return Err(Unsafe);
    }
    // Exact: the magnitude is at most 2⁵³ − 1.
    #[allow(clippy::cast_precision_loss)]
    Ok(n as f64)
}

/// A count or an index of the crate as a `number`.
fn count(n: usize) -> Result<f64, Unsafe> {
    i64::try_from(n).map_err(|_| Unsafe).and_then(exact)
}

/// A count of the crate as a `number`.
fn count_u64(n: u64) -> Result<f64, Unsafe> {
    i64::try_from(n).map_err(|_| Unsafe).and_then(exact)
}

/// The variant of an error and its fields; `Ok(None)` for a variant that the crate adds
/// (`Error` is `#[non_exhaustive]`) before it has its row in the mapping and its arm here, which
/// the coverage test and the tests below then ask for.
// One arm per variant: the match grows with the variants.
#[allow(clippy::too_many_lines)]
pub(crate) fn fields(error: &Error) -> Result<Option<(&'static str, Data)>, Unsafe> {
    Ok(Some(match error {
        Error::Overflow { operation } => ("Overflow", Data::Operation { operation }),
        Error::Singular { operation } => ("Singular", Data::Operation { operation }),
        Error::NotFinite { operation } => ("NotFinite", Data::Operation { operation }),
        Error::OutOfRange { operation } => ("OutOfRange", Data::Operation { operation }),
        Error::ZeroVector { operation } => ("ZeroVector", Data::Operation { operation }),
        Error::DivisionByZero { operation } => ("DivisionByZero", Data::Operation { operation }),
        Error::InvalidInput { operation, reason } => {
            ("InvalidInput", Data::InvalidInput { operation, reason })
        }
        Error::NotUnimodular {
            operation,
            determinant,
        } => (
            "NotUnimodular",
            Data::NotUnimodular {
                operation,
                determinant: determinant.clone(),
            },
        ),
        Error::NotRational {
            operation,
            entry,
            tolerance,
            largest_denominator,
        } => (
            "NotRational",
            Data::NotRational {
                operation,
                entry: *entry,
                tolerance: *tolerance,
                largest_denominator: exact(*largest_denominator)?,
            },
        ),
        Error::NotInteger {
            operation,
            row,
            column,
            entry,
        } => (
            "NotInteger",
            Data::NotInteger {
                operation,
                row: count(*row)?,
                column: count(*column)?,
                entry: Parts::of(*entry)?,
            },
        ),
        Error::NotChangeOfBasis { operation } => {
            ("NotChangeOfBasis", Data::Operation { operation })
        }
        Error::NotWrittenFraction {
            operation,
            component,
            value,
        } => (
            "NotWrittenFraction",
            Data::NotWrittenFraction {
                operation,
                component: count(*component)?,
                value: *value,
            },
        ),
        Error::InvalidTolerance {
            operation,
            value,
            kind,
            bound,
        } => (
            "InvalidTolerance",
            Data::InvalidTolerance {
                operation,
                value: *value,
                kind,
                bound: *bound,
            },
        ),
        Error::Parse {
            operation,
            input,
            expected,
        } => (
            "Parse",
            Data::Parse {
                operation,
                input: input.clone(),
                expected: expected.to_string(),
            },
        ),
        Error::NotGroup {
            operation,
            group_defect: defect,
        } => (
            "NotGroup",
            Data::NotGroup {
                operation,
                group_defect: Defect::of_group(*defect)?,
            },
        ),
        Error::OrderExceeded { operation, bound } => (
            "OrderExceeded",
            Data::OrderExceeded {
                operation,
                bound: count(*bound)?,
            },
        ),
        Error::MetricNotKept {
            operation,
            index,
            deviation,
        } => (
            "MetricNotKept",
            Data::Deviation {
                operation,
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::SymmetryElementsExceeded {
            operation,
            count: n,
            bound,
        } => (
            "SymmetryElementsExceeded",
            Data::SymmetryElementsExceeded {
                operation,
                count: count_u64(*n)?,
                bound: count(*bound)?,
            },
        ),
        Error::Ambiguous {
            operation,
            input,
            candidates,
        } => (
            "Ambiguous",
            Data::Ambiguous {
                operation,
                input: input.clone(),
                candidates: candidates.clone(),
            },
        ),
        Error::UnknownSetting {
            operation,
            number,
            count: n,
        } => (
            "UnknownSetting",
            Data::UnknownSetting {
                operation,
                number: count(*number)?,
                count: count(*n)?,
            },
        ),
        Error::NotOrthogonal {
            operation,
            index,
            deviation,
        } => (
            "NotOrthogonal",
            Data::Deviation {
                operation,
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::NotCrystallographic {
            operation,
            index,
            deviation,
        } => (
            "NotCrystallographic",
            Data::Deviation {
                operation,
                index: count(*index)?,
                deviation: *deviation,
            },
        ),
        Error::NotCrystallographicOrder {
            operation,
            index,
            deviation,
        } => (
            "NotCrystallographicOrder",
            Data::NotCrystallographicOrder {
                operation,
                index: index.map(count).transpose()?,
                deviation: *deviation,
            },
        ),
        Error::NoGroupWithin {
            operation,
            tolerance_defect: defect,
        } => (
            "NoGroupWithin",
            Data::NoGroupWithin {
                operation,
                tolerance_defect: Defect::of_tolerance(*defect)?,
            },
        ),
        Error::ToleranceBelowDeviation {
            operation,
            tolerance,
            operator_deviation,
        } => (
            "ToleranceBelowDeviation",
            Data::ToleranceBelowDeviation {
                operation,
                tolerance: *tolerance,
                operator_deviation: *operator_deviation,
            },
        ),
        Error::NotConventional {
            operation,
            conventional_defect: defect,
        } => (
            "NotConventional",
            Data::NotConventional {
                operation,
                conventional_defect: Defect::of_conventional(*defect)?,
            },
        ),
        Error::NotClosed {
            operation,
            left,
            right,
            product,
        } => (
            "NotClosed",
            Data::NotClosed {
                operation,
                left: count(*left)?,
                right: count(*right)?,
                product: count(*product)?,
            },
        ),
        Error::FormUnresolved {
            operation,
            dimension,
            pivots,
        } => (
            "FormUnresolved",
            Data::FormUnresolved {
                operation,
                dimension: count(*dimension)?,
                pivots: count(*pivots)?,
            },
        ),
        Error::NotIntrinsicallySymmetric {
            operation,
            component,
            partner,
            deviation,
        } => (
            "NotIntrinsicallySymmetric",
            Data::NotIntrinsicallySymmetric {
                operation,
                component: count(*component)?,
                partner: count(*partner)?,
                deviation: *deviation,
            },
        ),
        _ => return Ok(None),
    }))
}

impl Defect {
    /// A variant of [`GroupDefect`]; one the crate adds later by its name, without fields.
    pub(crate) fn of_group(defect: GroupDefect) -> Result<Self, Unsafe> {
        Ok(match defect {
            GroupDefect::IdentityMissing => Self::Unit {
                kind: "IdentityMissing".into(),
            },
            GroupDefect::Duplicate { first, second } => Self::Pair {
                kind: "Duplicate".into(),
                first: count(first)?,
                second: count(second)?,
            },
            GroupDefect::ProductMissing { left, right } => Self::Product {
                kind: "ProductMissing".into(),
                left: count(left)?,
                right: count(right)?,
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }

    /// A variant of [`ToleranceDefect`]; one the crate adds later by its name, without fields.
    pub(crate) fn of_tolerance(defect: ToleranceDefect) -> Result<Self, Unsafe> {
        Ok(match defect {
            ToleranceDefect::NearCopies { first, second } => Self::Pair {
                kind: "NearCopies".into(),
                first: count(first)?,
                second: count(second)?,
            },
            ToleranceDefect::Unsettled => Self::Unit {
                kind: "Unsettled".into(),
            },
            ToleranceDefect::Residual {
                orthogonality,
                closure,
            } => Self::Residual {
                kind: "Residual".into(),
                orthogonality,
                closure,
            },
            ToleranceDefect::FarFrom { index, deviation } => Self::FarFrom {
                kind: "FarFrom".into(),
                index: count(index)?,
                deviation,
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }

    /// A variant of [`ConventionalDefect`]; one the crate adds later by its name, without fields.
    pub(crate) fn of_conventional(defect: ConventionalDefect) -> Result<Self, Unsafe> {
        Ok(match defect {
            ConventionalDefect::Translation { index } => Self::Element {
                kind: "Translation".into(),
                index: count(index)?,
            },
            ConventionalDefect::LinearParts => Self::Unit {
                kind: "LinearParts".into(),
            },
            other => Self::Unit {
                kind: variant(&other).into(),
            },
        })
    }
}

/// The name of the variant of an enum of the crate, the first word of its `Debug` form: for a
/// variant that the crate adds later (its enums of errors are `#[non_exhaustive]`).
pub(crate) fn variant<T: Debug>(value: &T) -> String {
    format!("{value:?}")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// A `number` as JavaScript writes it (`Number.prototype.toString`, ECMA-262 § 6.1.6.1.20): the
/// shortest digits that read back as the number, in positional notation for decimal exponents from
/// −7 to 20 and in exponential notation (`1e+21`, `1.5e-7`) beyond; `NaN`, `Infinity`,
/// `-Infinity`; `0` for both zeros.
pub(crate) fn js_number(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_owned();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if x == 0.0 {
        return "0".to_owned();
    }
    // The shortest digits that read back as the number, d.ddd e k (Rust's `LowerExp`).
    let scientific = format!("{:e}", x.abs());
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("`LowerExp` writes an exponent");
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent
        .parse()
        .expect("`LowerExp` writes an integer exponent");
    // ECMA-262: the number is 0.digits × 10ⁿ, with k digits.
    let n = exponent + 1;
    let k = i32::try_from(digits.len()).expect("at most 17 digits");
    let sign = if x < 0.0 { "-" } else { "" };
    let zeros = |count: i32| "0".repeat(usize::try_from(count).unwrap_or(0));
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", zeros(n - k))
    } else if 0 < n && n <= 21 {
        let (int, frac) = digits.split_at(usize::try_from(n).unwrap_or(0));
        format!("{int}.{frac}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", zeros(-n))
    } else {
        let (first, rest) = digits.split_at(1);
        let point = if rest.is_empty() { "" } else { "." };
        let e = n - 1;
        let e_sign = if e >= 0 { "+" } else { "-" };
        format!("{first}{point}{rest}e{e_sign}{}", e.unsigned_abs())
    };
    format!("{sign}{body}")
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use serde_json::{Value, json};
    use symcrys::tolerances::LARGEST_EXACT_COUNT;

    use super::*;

    /// The rows of the mapping (`crates/MAPPING.md`) whose path begins with `prefix`: the name of
    /// the variant and the fields its cell in the column TypeScript names, `kind` aside.
    fn rows(prefix: &str) -> BTreeMap<String, BTreeSet<String>> {
        let mapping = include_str!("../../MAPPING.md");
        let mut found = BTreeMap::new();
        for line in mapping.lines() {
            let Some(rest) = line.strip_prefix(&format!("| `{prefix}")) else {
                continue;
            };
            let (name, rest) = rest.split_once('`').expect("a path in backticks");
            // The cells, `\|` inside a cell not being a separator.
            let cells: Vec<String> = rest
                .replace("\\|", "\u{0}")
                .split('|')
                .map(|c| c.trim().replace('\u{0}', "|"))
                .collect();
            let typescript = cells[2].trim_matches('`');
            // An error names its fields in `data: { … }`, a defect beside its `kind`.
            let (body, beside_kind) = match typescript.split_once("data: {") {
                Some((_, data)) => (data.trim_end_matches('}'), false),
                None => (
                    typescript.trim_start_matches('{').trim_end_matches('}'),
                    true,
                ),
            };
            let fields = body
                .split(';')
                .filter_map(|f| f.split_once(':').map(|(n, _)| n.trim().to_owned()))
                .filter(|n| !(beside_kind && n == "kind"))
                .collect();
            found.insert(name.to_owned(), fields);
        }
        assert!(!found.is_empty(), "rows of `{prefix}` in the mapping");
        found
    }

    /// The fields of a serialised value, as JSON (`None` of an option is `null` there and
    /// `undefined` in JavaScript).
    fn json_of<T: Serialize>(value: &T) -> Value {
        serde_json::to_value(value).expect("the data serialise")
    }

    /// A value of every variant of `Error`, with the data it is to have in TypeScript.
    // One sample per variant: the list grows with the variants.
    #[allow(clippy::too_many_lines)]
    fn samples() -> Vec<(Error, Value)> {
        let half = Rational::new(-1, 2).expect("a rational");
        vec![
            (
                Error::Overflow { operation: "a" },
                json!({ "operation": "a" }),
            ),
            (
                Error::Singular { operation: "b" },
                json!({ "operation": "b" }),
            ),
            (
                Error::NotFinite { operation: "c" },
                json!({ "operation": "c" }),
            ),
            (
                Error::OutOfRange { operation: "d" },
                json!({ "operation": "d" }),
            ),
            (
                Error::ZeroVector { operation: "e" },
                json!({ "operation": "e" }),
            ),
            (
                Error::InvalidInput {
                    operation: "f",
                    reason: "why",
                },
                json!({ "operation": "f", "reason": "why" }),
            ),
            (
                Error::NotUnimodular {
                    operation: "h",
                    determinant: "-9223372036854775808".into(),
                },
                json!({ "operation": "h", "determinant": "-9223372036854775808" }),
            ),
            (
                Error::NotRational {
                    operation: "i",
                    entry: 0.7363,
                    tolerance: 1e-5,
                    largest_denominator: 46,
                },
                json!({ "operation": "i", "entry": 0.7363, "tolerance": 1e-5, "largestDenominator": 46.0 }),
            ),
            (
                Error::NotInteger {
                    operation: "j",
                    row: 1,
                    column: 2,
                    entry: half,
                },
                json!({ "operation": "j", "row": 1.0, "column": 2.0,
                        "entry": { "numerator": -1.0, "denominator": 2.0 } }),
            ),
            (
                Error::NotChangeOfBasis { operation: "NCB" },
                json!({ "operation": "NCB" }),
            ),
            (
                Error::NotWrittenFraction {
                    operation: "k",
                    component: 1,
                    value: 0.414,
                },
                json!({ "operation": "k", "component": 1.0, "value": 0.414 }),
            ),
            (
                Error::InvalidTolerance {
                    operation: "l",
                    value: -1.0,
                    kind: "metric tensors",
                    bound: 1.0,
                },
                json!({ "operation": "l", "value": -1.0, "kind": "metric tensors", "bound": 1.0 }),
            ),
            (
                Error::DivisionByZero { operation: "g" },
                json!({ "operation": "g" }),
            ),
            (
                Error::Parse {
                    operation: "m",
                    input: "1/x".into(),
                    expected: "a fraction".into(),
                },
                json!({ "operation": "m", "input": "1/x", "expected": "a fraction" }),
            ),
            (
                Error::NotGroup {
                    operation: "NG",
                    group_defect: GroupDefect::Duplicate {
                        first: 1,
                        second: 3,
                    },
                },
                json!({ "operation": "NG", "groupDefect": { "kind": "Duplicate", "first": 1.0, "second": 3.0 } }),
            ),
            (
                Error::OrderExceeded {
                    operation: "n",
                    bound: 240,
                },
                json!({ "operation": "n", "bound": 240.0 }),
            ),
            (
                Error::MetricNotKept {
                    operation: "o",
                    index: 3,
                    deviation: 0.02,
                },
                json!({ "operation": "o", "index": 3.0, "deviation": 0.02 }),
            ),
            (
                Error::SymmetryElementsExceeded {
                    operation: "p",
                    count: LARGEST_EXACT_COUNT,
                    bound: 1_000_000,
                },
                json!({ "operation": "p", "count": 9_007_199_254_740_991.0, "bound": 1_000_000.0 }),
            ),
            (
                Error::Ambiguous {
                    operation: "q",
                    input: "2".into(),
                    candidates: vec!["2 setting 1".into(), "2 setting 2".into()],
                },
                json!({ "operation": "q", "input": "2", "candidates": ["2 setting 1", "2 setting 2"] }),
            ),
            (
                Error::UnknownSetting {
                    operation: "r",
                    number: 4,
                    count: 3,
                },
                json!({ "operation": "r", "number": 4.0, "count": 3.0 }),
            ),
            (
                Error::NotOrthogonal {
                    operation: "s",
                    index: 5,
                    deviation: 0.5,
                },
                json!({ "operation": "s", "index": 5.0, "deviation": 0.5 }),
            ),
            (
                Error::NotCrystallographic {
                    operation: "t",
                    index: 2,
                    deviation: 0.125,
                },
                json!({ "operation": "t", "index": 2.0, "deviation": 0.125 }),
            ),
            (
                Error::NotCrystallographicOrder {
                    operation: "u",
                    index: None,
                    deviation: 0.25,
                },
                json!({ "operation": "u", "index": null, "deviation": 0.25 }),
            ),
            (
                Error::NoGroupWithin {
                    operation: "NGW",
                    tolerance_defect: ToleranceDefect::Residual {
                        orthogonality: 3e-8,
                        closure: 5e-9,
                    },
                },
                json!({ "operation": "NGW", "toleranceDefect":
                        { "kind": "Residual", "orthogonality": 3e-8, "closure": 5e-9 } }),
            ),
            (
                Error::ToleranceBelowDeviation {
                    operation: "v",
                    tolerance: 1e-7,
                    operator_deviation: 2e-6,
                },
                json!({ "operation": "v", "tolerance": 1e-7, "operatorDeviation": 2e-6 }),
            ),
            (
                Error::NotConventional {
                    operation: "NC",
                    conventional_defect: ConventionalDefect::Translation { index: 2 },
                },
                json!({ "operation": "NC", "conventionalDefect": { "kind": "Translation", "index": 2.0 } }),
            ),
            (
                Error::NotClosed {
                    operation: "w",
                    left: 1,
                    right: 2,
                    product: 6,
                },
                json!({ "operation": "w", "left": 1.0, "right": 2.0, "product": 6.0 }),
            ),
            (
                Error::FormUnresolved {
                    operation: "x",
                    dimension: 2,
                    pivots: 3,
                },
                json!({ "operation": "x", "dimension": 2.0, "pivots": 3.0 }),
            ),
            (
                Error::NotIntrinsicallySymmetric {
                    operation: "y",
                    component: 5,
                    partner: 7,
                    deviation: 0.25,
                },
                json!({ "operation": "y", "component": 5.0, "partner": 7.0, "deviation": 0.25 }),
            ),
        ]
    }

    /// The keys of a JSON object.
    fn keys(value: &Value) -> BTreeSet<String> {
        value
            .as_object()
            .expect("an object")
            .keys()
            .cloned()
            .collect()
    }

    #[test]
    fn every_variant_of_the_mapping_has_its_kind_and_the_fields_of_its_row() {
        let rows = rows("Error::");
        let mut converted = BTreeSet::new();
        for (error, expected) in samples() {
            let (kind, data) = fields(&error)
                .expect("the fields are numbers of JavaScript")
                .unwrap_or_else(|| panic!("{error:?} has no arm"));
            let data = json_of(&data);
            assert_eq!(data, expected, "{kind}");
            assert_eq!(kind, variant(&error), "{error:?}");
            let row = rows
                .get(kind)
                .unwrap_or_else(|| panic!("`Error::{kind}` has no row in the mapping"));
            assert_eq!(&keys(&data), row, "the fields of `Error::{kind}`");
            converted.insert(kind.to_owned());
        }
        let listed: BTreeSet<_> = rows.keys().cloned().collect();
        assert_eq!(
            converted, listed,
            "a sample and an arm for every row of `Error`"
        );
    }

    #[test]
    fn every_defect_of_the_mapping_has_its_kind_and_the_fields_of_its_row() {
        let cases = [
            (
                "GroupDefect::",
                vec![
                    Defect::of_group(GroupDefect::IdentityMissing),
                    Defect::of_group(GroupDefect::Duplicate {
                        first: 1,
                        second: 3,
                    }),
                    Defect::of_group(GroupDefect::ProductMissing { left: 2, right: 5 }),
                ],
            ),
            (
                "ToleranceDefect::",
                vec![
                    Defect::of_tolerance(ToleranceDefect::NearCopies {
                        first: 4,
                        second: 9,
                    }),
                    Defect::of_tolerance(ToleranceDefect::Unsettled),
                    Defect::of_tolerance(ToleranceDefect::Residual {
                        orthogonality: 3e-8,
                        closure: 5e-9,
                    }),
                    Defect::of_tolerance(ToleranceDefect::FarFrom {
                        index: 1,
                        deviation: 0.001,
                    }),
                ],
            ),
            (
                "ConventionalDefect::",
                vec![
                    Defect::of_conventional(ConventionalDefect::Translation { index: 2 }),
                    Defect::of_conventional(ConventionalDefect::LinearParts),
                ],
            ),
        ];
        let expected = [
            json!({ "kind": "IdentityMissing" }),
            json!({ "kind": "Duplicate", "first": 1.0, "second": 3.0 }),
            json!({ "kind": "ProductMissing", "left": 2.0, "right": 5.0 }),
            json!({ "kind": "NearCopies", "first": 4.0, "second": 9.0 }),
            json!({ "kind": "Unsettled" }),
            json!({ "kind": "Residual", "orthogonality": 3e-8, "closure": 5e-9 }),
            json!({ "kind": "FarFrom", "index": 1.0, "deviation": 0.001 }),
            json!({ "kind": "Translation", "index": 2.0 }),
            json!({ "kind": "LinearParts" }),
        ];
        let mut expected = expected.iter();
        for (prefix, defects) in cases {
            let rows = rows(prefix);
            let mut converted = BTreeSet::new();
            for defect in defects {
                let data = json_of(&defect.expect("indices that a number holds"));
                assert_eq!(Some(&data), expected.next());
                let kind = data["kind"].as_str().expect("a kind").to_owned();
                let mut names = keys(&data);
                names.remove("kind");
                assert_eq!(
                    Some(&names),
                    rows.get(&kind),
                    "the fields of `{prefix}{kind}`"
                );
                converted.insert(kind);
            }
            let listed: BTreeSet<_> = rows.keys().cloned().collect();
            assert_eq!(converted, listed, "a sample for every row of `{prefix}`");
        }
    }

    #[test]
    fn every_error_names_the_operation_of_the_caller() {
        let rows = rows("Error::");
        for (error, _) in samples() {
            let kind = variant(&error);
            assert!(rows[&kind].contains("operation"), "{kind}");
            let renamed = named(error, "Caller.method");
            let (_, data) = fields(&renamed).expect("numbers").expect("an arm");
            assert_eq!(json_of(&data)["operation"], "Caller.method", "{kind}");
            assert!(
                renamed.to_string().starts_with("Caller.method: "),
                "{renamed}"
            );
        }
    }

    #[test]
    fn an_integer_of_the_data_beyond_two_to_the_53_is_refused() {
        let largest = i64::try_from(LARGEST_SAFE_INTEGER).expect("below 2⁶³");
        let not_rational = |largest_denominator| Error::NotRational {
            operation: "a",
            entry: 0.5,
            tolerance: 1e-60,
            largest_denominator,
        };
        assert!(fields(&not_rational(largest)).is_ok());
        assert_eq!(fields(&not_rational(largest + 1)).err(), Some(Unsafe));
        let entry = Rational::new(1, 1 << 60).expect("a rational");
        let not_integer = Error::NotInteger {
            operation: "a",
            row: 0,
            column: 0,
            entry,
        };
        assert_eq!(fields(&not_integer).err(), Some(Unsafe));
        assert_eq!(
            fields(&Error::OrderExceeded {
                operation: "a",
                bound: 1 << 53
            })
            .err(),
            Some(Unsafe)
        );
        assert_eq!(exact(-largest), Ok(-9_007_199_254_740_991.0));
        assert_eq!(exact(i64::MIN), Err(Unsafe));
    }

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        for (x, text) in [
            (1.5, "1.5"),
            (-0.5, "-0.5"),
            (0.1, "0.1"),
            (1e-7, "1e-7"),
            (1.5e-7, "1.5e-7"),
            (0.000_001_5, "0.0000015"),
            (123_456.789, "123456.789"),
            (1e21, "1e+21"),
            (1.234_5e21, "1.2345e+21"),
            (1e20, "100000000000000000000"),
            (9_007_199_254_740_992.0, "9007199254740992"),
            (-0.0, "0"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
        ] {
            assert_eq!(js_number(x), text, "{x:e}");
        }
    }
}

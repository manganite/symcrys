//! The Seitz symbols of point operations as text.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use crate::analysis::descriptions::{OperationDescription, OperationKind, Sense, describe_point};
use crate::basis::Uvw;
use crate::basis::indices::read_bracketed;
use crate::error::{Error, Result};
use crate::math::Matrix;
use crate::math::matrix::assert_small;
use crate::tolerances::LARGEST_DIMENSION;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a Seitz symbol";

impl<const N: usize> fmt::Display for OperationDescription<N> {
    /// The Seitz symbol (ITA 2016 § 1.4.2.2, pp. 51–53) written plainly: the symbol, the sense as
    /// `+` or `-`, a prime for time reversal, the axis after `_` with a minus sign for the overbar:
    /// `1`, `-1'`, `2_001`, `m_1-10`, `3+_111`, `-4-_001`, `2'_110`; in the plane `2`, `4+`,
    /// `m_10`, `m_1-1`. Rendering (superscripts, subscripts, overbars) is left to the applications.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.n;
        match self.kind {
            OperationKind::Identity => f.write_str("1")?,
            OperationKind::Inversion => f.write_str("-1")?,
            OperationKind::Rotation => write!(f, "{n}")?,
            OperationKind::Rotoinversion => write!(f, "-{n}")?,
            OperationKind::Reflection => f.write_str("m")?,
        }
        match self.sense {
            Some(Sense::Plus) => f.write_str("+")?,
            Some(Sense::Minus) => f.write_str("-")?,
            None => {}
        }
        if self.has_time_reversal {
            f.write_str("'")?;
        }
        if let Some(axis) = self.axis {
            let text = axis.to_string();
            write!(f, "_{}", &text[1..text.len() - 1])?;
        }
        Ok(())
    }
}

/// The parts of a Seitz symbol as [`Display`](fmt::Display) writes it: kind, n, sense, time
/// reversal and axis, checked only for their spelling; a text that is not `expected` refused, an
/// axis that is no indices with what is wrong with it.
fn seitz_parts<const N: usize>(
    text: &str,
    expected: &impl Fn() -> String,
) -> Result<OperationDescription<N>> {
    let error = || Error::Parse {
        operation: OPERATION,
        input: text.to_string(),
        expected: expected().into(),
    };
    let (head, axis) = match text.split_once('_') {
        Some((head, axis)) => (
            head,
            Some(Uvw(read_bracketed::<N>(&format!("[{axis}]"), '[', ']')
                .map_err(|refusal| {
                    refusal.into_error(OPERATION, text, expected)
                })?)),
        ),
        None => (text, None),
    };
    let (head, has_time_reversal) = match head.strip_suffix('\'') {
        Some(h) => (h, true),
        None => (head, false),
    };
    let (head, sense) = if head.len() > 1 && head.ends_with('+') {
        (&head[..head.len() - 1], Some(Sense::Plus))
    } else if head.len() > 1 && head.ends_with('-') {
        (&head[..head.len() - 1], Some(Sense::Minus))
    } else {
        (head, None)
    };
    let (kind, n) = match head {
        "1" => (OperationKind::Identity, 1),
        "-1" => (OperationKind::Inversion, 1),
        "m" => (OperationKind::Reflection, 2),
        "2" | "3" | "4" | "6" => (OperationKind::Rotation, head.parse().map_err(|_| error())?),
        "-3" | "-4" | "-6" => (
            OperationKind::Rotoinversion,
            head[1..].parse().map_err(|_| error())?,
        ),
        _ => return Err(error()),
    };
    Ok(OperationDescription {
        kind,
        n,
        axis,
        sense,
        has_time_reversal,
    })
}

/// What a description says of the kind of its operation: kind, n, whether it has an axis and
/// whether it has a sense.
type Signature = (OperationKind, u8, bool, bool);

/// The signatures of the descriptions of the point operations of each dimension, computed once.
static SIGNATURES: [OnceLock<Box<[Signature]>>; LARGEST_DIMENSION] =
    [const { OnceLock::new() }; LARGEST_DIMENSION];

/// The signatures of the descriptions of the crystallographic point operations of dimension N:
/// those of the integer matrices with entries −1, 0 and 1 of finite order, among which every kind,
/// order and sense of a crystallographic point operation of the dimension occurs.
fn signatures<const N: usize>() -> &'static [Signature] {
    assert_small::<N>();
    SIGNATURES[N - 1].get_or_init(|| {
        let mut found: Vec<Signature> = Vec::new();
        let count = 3_usize.pow(u32::try_from(N * N).expect("a dimension of the crate is small"));
        for code in 0..count {
            let mut rest = code;
            let rows: [[i64; N]; N] = std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    let entry = i64::try_from(rest % 3).expect("a digit of base 3") - 1;
                    rest /= 3;
                    entry
                })
            });
            if let Ok(d) = describe_point(&Matrix::new(rows)) {
                let signature = (d.kind, d.n, d.axis.is_some(), d.sense.is_some());
                if !found.contains(&signature) {
                    found.push(signature);
                }
            }
        }
        found.into()
    })
}

impl<const N: usize> FromStr for OperationDescription<N> {
    type Err = Error;

    /// Reads a Seitz symbol as [`Display`](fmt::Display) writes it, spaces around it allowed,
    /// where it describes a point operation of dimension N: its kind, n, axis and sense those of
    /// an operation of the dimension (in space an axis for every operation but 1 and −1; in the
    /// plane no −1, no rotoinversion and an axis for a reflection only, the normal of its line;
    /// ITA 2016 Tables 1.4.2.1–1.4.2.5, pp. 52–53; on a line 1 and the reflection `m_1`, which is
    /// −1, `docs/conventions.md`), the axis with coprime indices and a positive one, and a prime
    /// for time reversal.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text: a symbol of no point operation of the dimension (a
    /// sense for n = 2, no axis for a rotation in space, `-1` or an axis of a rotation in the
    /// plane, `-1` on a line), or an axis in another form (`2_002`, `4+_00-1` for `4-_001`,
    /// `m_20`, `m_-1`); with what is wrong, an axis with an index 0 with a sign (`m_1-0`) and on
    /// a line an axis of several digits that begins with 0 (`m_001`, the axis `[001]` of space).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("OperationDescription::from_str", || {
            let text = text.trim();
            let expected = || {
                format!(
                    "a Seitz symbol of a point operation of dimension {N}, such as 1, 1' or m_1{}",
                    "0".repeat(N.saturating_sub(1))
                )
            };
            let error = || Error::Parse {
                operation: OPERATION,
                input: text.to_string(),
                expected: expected().into(),
            };
            let d: Self = seitz_parts(text, &expected)?;
            let positive = |a: Uvw<N>| {
                a.0.iter().any(|&x| x > 0)
                    && crate::basis::indices::reduce_indices(a.0).is_ok_and(|r| r == a.0)
            };
            let signature = (d.kind, d.n, d.axis.is_some(), d.sense.is_some());
            if !signatures::<N>().contains(&signature) || !d.axis.is_none_or(positive) {
                return Err(error());
            }
            Ok(d)
        })
    }
}

#[cfg(test)]
mod tests;

//! The text form of an operation (`docs/conventions.md`, "Text form of operations"): the
//! coordinates of the image of the point x, y, z, as ITA writes a general position (`-x,y,-z+1/2`),
//! and for an operation of a magnetic group after them, in brackets, the image of the magnetic
//! moment `[u,v,w]`, as ITA 2016 Table 3.6.3.2 (p. 862) prints the general positions of a magnetic
//! space group (`-x,y,-z [u,-v,w]`).

use std::fmt;
use std::str::FromStr;

use super::{SymOp, TimeReversal, TranslationPart, sealed};
use crate::basis::Coordinates;
use crate::basis::linear_forms::{
    FormLetters, FormRefusal, MOMENT_LETTERS, POINT_LETTERS, read_forms, write_forms,
};
use crate::error::{Error, Result};
use crate::math::{Matrix, Rational, Vector};
use crate::notation::reading::{is_minus, is_overbar_after};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of an operation";

/// The image of the moment `[u,v,w]` under a matrix, written as the coordinates are, in brackets.
struct Moment<'a, const N: usize>(&'a Matrix<i64, N>);

impl<const N: usize> fmt::Display for Moment<'_, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        write_forms(f, self.0, &Vector::zero(), MOMENT_LETTERS)?;
        f.write_str("]")
    }
}

impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> fmt::Display for SymOp<N, T, W> {
    /// The coordinates of the image of the point x, y, z (in the plane x, y; on the line x) as
    /// [`Coordinates`] writes them, a translation as their constant terms: `-x,y,-z+1/2`. An
    /// operation of a magnetic group ([`Magnetic`](super::Magnetic)), with time reversal or
    /// without, adds after a space the image of the magnetic moment `[u,v,w]` (in the plane
    /// `[u,v]`, on the line `[u]`) in brackets, θ·det(W)·W with θ = −1 where it reverses time:
    /// `-x,y,-z [u,-v,w]` for 2′ along b (ITA 2016 Table 3.6.3.2, p. 862). The prime shows only
    /// in the signs of the moment.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let coordinates = Coordinates {
            linear: self.linear,
            constant: self.translation_vector(),
        };
        fmt::Display::fmt(&coordinates, f)?;
        if <T as sealed::TimeReversalPart>::MAGNETIC {
            let moment = self.moment_matrix();
            write!(f, " {}", Moment(&moment))?;
        }
        Ok(())
    }
}

/// An overbar over the term that ends `out`, a letter of a parameter or of the moment with its
/// coefficient: the term negated, `-` put before it where it has no sign, a `+` before it turned
/// into `-`. `None` where the overbar stands over no such term or over a term with a minus sign.
fn negate_last_term(out: &mut String) -> Option<()> {
    let letter = out
        .chars()
        .last()
        .filter(|&c| POINT_LETTERS.contains(c) || MOMENT_LETTERS.contains(c))?;
    let coefficient = &out[..out.len() - letter.len_utf8()];
    let start = coefficient
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .len();
    match out[..start].chars().last() {
        None | Some(',' | '[') => out.insert(start, '-'),
        Some('+') => out.replace_range(start - 1..start, "-"),
        Some(_) => return None,
    }
    Some(())
}

/// The text in the spelling of the crate, read from the spellings of print and typesetting
/// (`docs/conventions.md`, "Text form of operations"): white space dropped, a minus sign or hyphen
/// as `-`, an overbar over a letter (`x̄`, a mark after the letter or a letter with a macron, `ȳ`
/// and `ū`) as a minus sign before its term. `None` where white space stands between a digit and a
/// digit or a letter, which it would join into one number or one term (`1 2`, `1 y`), or before an
/// overbar, which would mark the character before the space; and where an overbar stands where it
/// negates no term.
fn normalised(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        if c.is_whitespace() {
            let before = out.chars().last();
            let after = chars[i + 1..].iter().find(|c| !c.is_whitespace());
            let joins = before.is_some_and(|b| b.is_ascii_digit())
                && after.is_some_and(char::is_ascii_alphanumeric);
            if joins || after.is_some_and(|&a| is_overbar_after(a)) {
                return None;
            }
        } else if is_minus(c) {
            out.push('-');
        } else if is_overbar_after(c) {
            negate_last_term(&mut out)?;
        } else if let Some(letter) = match c {
            // The letters with a macron, canonically equivalent to the letter followed by the
            // combining macron U+0304.
            '\u{233}' => Some('y'),
            '\u{16b}' => Some('u'),
            _ => None,
        } {
            out.push(letter);
            negate_last_term(&mut out)?;
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// An operation of the kind of `SymOp<N, T, W>` to show in the text of an error: the reflection
/// −x, y, −z (in the plane −x, y; on the line −x), with the translation 1/2 along the last axis
/// where the operations carry one, with time reversal or without.
fn example<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    reverses: bool,
) -> SymOp<N, T, W> {
    let mut linear = Matrix::<i64, N>::identity();
    let mut translation = Vector::<Rational, N>::zero();
    for i in (0..N).step_by(2) {
        linear[(i, i)] = -1;
    }
    if <W as sealed::TranslationPart<N>>::AFFINE {
        translation[N - 1] = Rational::new(1, 2).expect("1/2 is a fraction");
    }
    SymOp {
        linear,
        translation: <W as sealed::TranslationPart<N>>::from_vector(translation)
            .expect("an operation with translations carries every translation"),
        time_reversal: <T as sealed::TimeReversalPart>::from_reverses(reverses)
            .expect("the example reverses time only where the operations can"),
    }
}

/// What the text of an operation of the kind of `SymOp<N, T, W>` is, with examples.
fn expected<const N: usize, T: TimeReversal, W: TranslationPart<N>>() -> String {
    let parameters = POINT_LETTERS[..N]
        .chars()
        .map(String::from)
        .collect::<Vec<_>>()
        .join(", ");
    let plain = example::<N, T, W>(false);
    let coordinates = Coordinates {
        linear: plain.linear,
        constant: plain.translation_vector(),
    };
    let kind = if <W as sealed::TranslationPart<N>>::AFFINE {
        "the coordinates of the image of the point"
    } else {
        "the coordinates, without constant terms, of the image of the point"
    };
    if <T as sealed::TimeReversalPart>::MAGNETIC {
        let moments = MOMENT_LETTERS[..N]
            .chars()
            .map(String::from)
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "an operation of a magnetic group: {kind} {parameters}, separated by commas where \
             there are several, then in brackets the image of the magnetic moment {moments}, \
             such as {plain} or {}; or the coordinates followed by a last entry +1 or -1 for \
             time reversal, such as {coordinates},-1",
            example::<N, T, W>(true),
        )
    } else {
        format!(
            "an operation: {kind} {parameters}, separated by commas where there are several, \
             such as {plain}"
        )
    }
}

impl<const N: usize, T: TimeReversal, W: TranslationPart<N>> FromStr for SymOp<N, T, W> {
    type Err = Error;

    /// Reads an operation as [`Display`](fmt::Display) writes it, the image of the moment of a
    /// magnetic operation after the coordinates with or without a space, and tolerantly, as a
    /// pure normalisation of the spelling (`docs/conventions.md`, "Text form of operations"):
    /// white space anywhere but between a digit and a digit or a letter and before an overbar;
    /// a minus sign `−` or a hyphen `‐`, `‑` for `-`; an overbar over a letter for a minus sign
    /// before its term, as print writes it (`x̄+1/2,ȳ,z [ū,v̄,w]`): a combining overline or a
    /// combining macron (U+0305, U+0304) or a spacing macron (U+00AF) right after the letter, as an
    /// overbar comes out of a PDF, or a letter with a macron (`ȳ` U+0233, `ū` U+016B), canonically
    /// equivalent to the letter followed by U+0304; and for a magnetic operation its time reversal
    /// as a last entry `+1` or `-1` in place of the moment (`-x,y,-z,-1`).
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text; for a point operation whose coordinates have a
    /// constant term; for an operation without time reversal with a moment or a last entry
    /// `+1` or `-1`; for an operation of a magnetic group with neither; and where the moment is
    /// not the image of `[u,v,w]` under det(W)·W or −det(W)·W, which the text of the error gives.
    /// [`Error::NotUnimodular`] where the linear part does not have determinant 1 or −1.
    /// The coordinates and the moment are read as [`Coordinates`] reads coordinates, with its
    /// refusals: terms in any order (`1/2-x` as `-x+1/2`), each letter and the constant once, no
    /// term zero, each number read as the value it denotes; [`Error::Overflow`] where a written
    /// coefficient or a coefficient does not fit an `i64`, or a constant a [`Rational`].
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("SymOp::from_str", || read(text))
    }
}

/// The operation of the text, for [`SymOp::from_str`].
fn read<const N: usize, T: TimeReversal, W: TranslationPart<N>>(
    text: &str,
) -> Result<SymOp<N, T, W>> {
    let refused = |expected: String| Error::Parse {
        operation: OPERATION,
        input: text.to_string(),
        expected: expected.into(),
    };
    let malformed = || refused(expected::<N, T, W>());
    let unread = |refusal: FormRefusal| refusal.into_error(OPERATION, text, expected::<N, T, W>);
    let normal = normalised(text).ok_or_else(malformed)?;
    // The moment in brackets, or the time reversal as a last entry ±1, or neither.
    let (coordinates, moment, entry) = if let Some((coordinates, rest)) = normal.split_once('[') {
        let moment = rest.strip_suffix(']').ok_or_else(malformed)?;
        (coordinates, Some(moment), None)
    } else {
        match normal.rsplit_once(',') {
            Some((coordinates, last @ ("+1" | "-1"))) if normal.matches(',').count() == N => {
                (coordinates, None, Some(last == "-1"))
            }
            _ => (normal.as_str(), None, None),
        }
    };
    let magnetic = <T as sealed::TimeReversalPart>::MAGNETIC;
    if !magnetic && (moment.is_some() || entry.is_some()) {
        return Err(refused(format!(
            "an operation of a group without time reversal, which has no magnetic moment and no \
             entry for time reversal: the coordinates alone, such as {}",
            example::<N, T, W>(false)
        )));
    }
    if magnetic && moment.is_none() && entry.is_none() {
        // The time reversal of a magnetic operation is not left out: the text of the error asks
        // for the moment or the last entry.
        return Err(malformed());
    }
    let (linear, constant) =
        read_forms::<N>(coordinates, &FormLetters::new(POINT_LETTERS, None)).map_err(unread)?;
    let translation =
        <W as sealed::TranslationPart<N>>::from_vector(constant).ok_or_else(|| {
            refused(format!(
                "a point operation, which has no translation: the coordinates without constant \
             terms, such as {}",
                example::<N, T, W>(false)
            ))
        })?;
    let mut op = SymOp::new(
        linear,
        translation,
        <T as sealed::TimeReversalPart>::identity(),
    )?;
    let reverses = match (moment, entry) {
        (Some(moment), _) => {
            let (image, constant) =
                read_forms::<N>(moment, &FormLetters::new(MOMENT_LETTERS, None)).map_err(unread)?;
            if !constant.is_zero() {
                return Err(malformed());
            }
            // The operation read so far has no time reversal: its moment matrix is det(W)·W, that
            // with time reversal its negative.
            let kept = op.moment_matrix();
            let reversed = kept
                .checked_neg()
                .expect("the linear part of an operation has no entry i64::MIN");
            if image == kept {
                false
            } else if image == reversed {
                true
            } else {
                let coordinates = Coordinates {
                    linear,
                    constant: op.translation_vector(),
                };
                return Err(refused(format!(
                    "an operation whose magnetic moment, an axial time-odd vector, is carried by \
                     W times its determinant without time reversal and by minus that with it: \
                     after {coordinates} the moment is {} or {}",
                    Moment(&kept),
                    Moment(&reversed)
                )));
            }
        }
        (None, Some(reverses)) => reverses,
        (None, None) => false,
    };
    op.time_reversal = <T as sealed::TimeReversalPart>::from_reverses(reverses)
        .expect("only a magnetic operation reverses time here");
    Ok(op)
}

#[cfg(test)]
mod tests;

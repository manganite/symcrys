//! Reading the names of the vocabulary, the names by which the members of a classification are
//! written (`trigonal`, `screw rotation`, `tetragonal prism`, `totally symmetric`): one reader with
//! one tolerance for every type (`docs/process/conventions.md`, "Names of the vocabulary").

use std::borrow::Cow;
use std::fmt;

use crate::error::{Error, Result, one_of};

/// The operation of an error made in this module, which the public method that reads the name
/// names after itself.
const OPERATION: &str = "reading of a name";

/// `text` as a name is compared: its words separated by one space, in lower case. Where it is so
/// already, as nearly every name the crate writes is, it is `text` without the white space around
/// it, and no string is made. A `-` is kept, which [`writes`] compares.
pub(crate) fn normal(text: &str) -> Cow<'_, str> {
    let trimmed = text.trim();
    // ASCII without upper case, a space the only white space and never two in a row.
    let mut after_space = false;
    let is_normal = trimmed.bytes().all(|b| {
        let space = b == b' ';
        let kept = b.is_ascii()
            && !b.is_ascii_uppercase()
            && (space || !char::from(b).is_whitespace())
            && !(space && after_space);
        after_space = space;
        kept
    });
    if is_normal {
        Cow::Borrowed(trimmed)
    } else {
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        Cow::Owned(words.join(" "))
    }
}

/// Whether `written` writes `text`, a text in its [`normal`] form: its ASCII letters in any case (a
/// cell is written in upper case, `C1`), and a `-` and a space alike, each for the other in its
/// place, so that a `-` that joins no two words of the name (`-a`, `cubic-`) is not passed over.
/// Compared piece by piece as it is written, without making a string.
pub(crate) fn writes(written: impl fmt::Display, text: &str) -> bool {
    /// The text that remains to be written.
    struct Rest<'a>(&'a str);

    impl fmt::Write for Rest<'_> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let (head, rest) = self.0.split_at_checked(s.len()).ok_or(fmt::Error)?;
            let joins = |b: u8| matches!(b, b'-' | b' ');
            let same = |(a, b): (u8, u8)| a.eq_ignore_ascii_case(&b) || (joins(a) && joins(b));
            if !head.bytes().zip(s.bytes()).all(same) {
                return Err(fmt::Error);
            }
            self.0 = rest;
            Ok(())
        }
    }

    let mut rest = Rest(text);
    fmt::write(&mut rest, format_args!("{written}")).is_ok() && rest.0.is_empty()
}

/// `text` with each subscript digit (`₁`) as its digit (`1`), as print writes the indices of the
/// cells of ITA 2016 Table 1.5.1.1 (C₁, F₂, R₃); no string is made where it has none.
fn without_subscripts(text: &str) -> Cow<'_, str> {
    let digit = |c: char| match c {
        '₀'..='₉' => char::from_u32(u32::from(c) - u32::from('₀') + u32::from('0')),
        _ => None,
    };
    if text.chars().any(|c| digit(c).is_some()) {
        Cow::Owned(text.chars().map(|c| digit(c).unwrap_or(c)).collect())
    } else {
        Cow::Borrowed(text)
    }
}

/// The member of `all` that `text` names, in any case, its words separated by any white space or
/// joined by `-`, with any white space around it and with the subscript digits of print as digits
/// (`C₁`): the one whose `Display` writes the name, or the one of a name of `others`, another name
/// that print gives the member (`anorthic` beside `triclinic`, `mirror plane` beside `mirror`),
/// written in lower case; `None` for any other text. No string is made where the text is in its
/// normal form.
pub(crate) fn find_name<'a, T: Copy + fmt::Display>(
    text: &str,
    all: &[T],
    others: impl IntoIterator<Item = (&'a str, T)>,
) -> Option<T> {
    let ascii = without_subscripts(text);
    let normal = normal(&ascii);
    all.iter()
        .copied()
        .find(|&member| writes(member, &normal))
        .or_else(|| {
            others
                .into_iter()
                .find(|&(name, _)| writes(name, &normal))
                .map(|(_, member)| member)
        })
}

/// The member of `all` that `text` names, as [`find_name`] reads it.
///
/// # Errors
///
/// [`Error::Parse`] for any other text, which expects `what` and the names that `Display` writes.
pub(crate) fn read_name<T: Copy + fmt::Display>(
    text: &str,
    all: &[T],
    others: &[(&str, T)],
    what: &str,
) -> Result<T> {
    find_name(text, all, others.iter().copied()).ok_or_else(|| not_read(text, one_of(what, all)))
}

/// The error of a `text` that names nothing of what was `expected`.
pub(crate) fn not_read(text: &str, expected: String) -> Error {
    Error::Parse {
        operation: OPERATION,
        input: text.to_string(),
        expected: expected.into(),
    }
}

#[cfg(test)]
mod tests;

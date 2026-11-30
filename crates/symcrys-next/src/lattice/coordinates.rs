//! Coordinate triplets of points through the origin: `x,-x,z`, `-x+y,-x,0`.

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};
use crate::math::Matrix;

/// A coordinate triplet of ITA such as `x,-x,z` or `-x+y,-x,0`: each coordinate a linear form in
/// the parameters x, y, z with integer coefficients, the rows of the matrix M with point M·(x, y,
/// z); no constant term, as for the positions of a point group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct CoordinateTriplet(pub Matrix<i64, 3>);

impl fmt::Display for CoordinateTriplet {
    /// As ITA writes it: the terms of each coordinate in the order x, y, z, a coefficient other
    /// than ±1 before its letter, `0` for a coordinate without terms: `-x+y,-x,z`, `x,2x,0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.0.rows().iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            let mut empty = true;
            for (c, letter) in row.iter().zip(['x', 'y', 'z']) {
                match *c {
                    0 => continue,
                    1 if empty => write!(f, "{letter}")?,
                    1 => write!(f, "+{letter}")?,
                    -1 => write!(f, "-{letter}")?,
                    c if c > 0 && !empty => write!(f, "+{c}{letter}")?,
                    c => write!(f, "{c}{letter}")?,
                }
                empty = false;
            }
            if empty {
                f.write_str("0")?;
            }
        }
        Ok(())
    }
}

impl FromStr for CoordinateTriplet {
    type Err = Error;

    /// Reads a triplet as [`Display`](fmt::Display) writes it, spaces allowed: three linear forms
    /// in x, y, z separated by commas, each a sum of terms such as `x`, `-2y`, or `0`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        let error = || Error::Parse {
            input: text.to_string(),
            expected: "a coordinate triplet such as x,-x,z or -x+y,-x,0".into(),
        };
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let parts: Vec<&str> = compact.split(',').collect();
        if parts.len() != 3 {
            return Err(error());
        }
        let mut rows = [[0_i64; 3]; 3];
        for (row, part) in rows.iter_mut().zip(parts) {
            if part == "0" {
                continue;
            }
            let mut rest = part;
            if rest.is_empty() {
                return Err(error());
            }
            while !rest.is_empty() {
                let (sign, after) = match rest.as_bytes()[0] {
                    b'-' => (-1, &rest[1..]),
                    b'+' if !std::ptr::eq(rest, part) => (1, &rest[1..]),
                    _ if std::ptr::eq(rest, part) => (1, rest),
                    _ => return Err(error()),
                };
                let digits = after.bytes().take_while(u8::is_ascii_digit).count();
                let coefficient: i64 = if digits == 0 {
                    1
                } else {
                    after[..digits].parse().map_err(|_| error())?
                };
                let letter = after[digits..].chars().next().ok_or_else(error)?;
                let column = match letter {
                    'x' => 0,
                    'y' => 1,
                    'z' => 2,
                    _ => return Err(error()),
                };
                if coefficient == 0 || row[column] != 0 {
                    return Err(error());
                }
                row[column] = sign * coefficient;
                rest = &after[digits + 1..];
            }
        }
        Ok(Self(Matrix::new(rows)))
    }
}

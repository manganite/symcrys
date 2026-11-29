//! Miller and Miller–Bravais indices, the zone law, and symbolic Miller indices.
//!
//! Planes (hkl) and directions `[uvw]` are integer triples; for hexagonal axes a plane has the four
//! indices (hkil) with i = −(h + k) and a direction the four `[UVTW]` with U = (2u − v)/3,
//! V = (2v − u)/3, T = −(U + V), W = w, scaled to the smallest integers (Frank, _Acta Cryst._ **18**,
//! 862 (1965), Eqs. (19)–(22), p. 864). Every value is computed exactly; one that does not fit in
//! an `i64` of magnitude below 2⁶³ is [`Error::Overflow`].

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// An `i128` as an `i64` of magnitude below 2⁶³.
fn fit(v: i128, operation: &'static str) -> Result<i64> {
    i64::try_from(v)
        .ok()
        .filter(|&x| x != i64::MIN)
        .ok_or(Error::Overflow { operation })
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The indices divided by their greatest common divisor, signs kept.
///
/// # Errors
///
/// [`Error::ZeroVector`] for all zeros; [`Error::Overflow`] for a reduced index of magnitude 2⁶³
/// (`i64::MIN` with a divisor 1).
pub fn reduce<const N: usize>(indices: [i64; N]) -> Result<[i64; N]> {
    let operation = "index reduction";
    let g = indices.iter().fold(0, |g, x| gcd(g, x.unsigned_abs()));
    if g == 0 {
        return Err(Error::ZeroVector { operation });
    }
    let mut out = [0; N];
    for (o, &x) in out.iter_mut().zip(&indices) {
        *o = fit(i128::from(x) / i128::from(g), operation)?;
    }
    Ok(out)
}

fn nonzero<const N: usize>(v: &[i64; N], operation: &'static str) -> Result<()> {
    if v.iter().all(|&x| x == 0) {
        Err(Error::ZeroVector { operation })
    } else {
        Ok(())
    }
}

/// The plane (hkl) of hexagonal axes as (hkil) with i = −(h + k) (Frank, Eq. (22)).
///
/// # Errors
///
/// [`Error::ZeroVector`] for (000); [`Error::Overflow`] where i does not fit.
pub fn plane_to_four_indices(hkl: [i64; 3]) -> Result<[i64; 4]> {
    let operation = "plane to four indices";
    nonzero(&hkl, operation)?;
    let [h, k, l] = hkl;
    let i = fit(-(i128::from(h) + i128::from(k)), operation)?;
    Ok([h, k, i, l])
}

/// The plane (hkil) as (hkl) (Frank, Eq. (21)).
///
/// # Errors
///
/// [`Error::ZeroVector`] for (0000); [`Error::InvalidInput`] unless i = −(h + k).
pub fn plane_from_four_indices(hkil: [i64; 4]) -> Result<[i64; 3]> {
    let operation = "plane from four indices";
    nonzero(&hkil, operation)?;
    let [h, k, i, l] = hkil;
    if i128::from(i) != -(i128::from(h) + i128::from(k)) {
        return Err(Error::InvalidInput {
            operation,
            reason: "i must be −(h + k)",
        });
    }
    Ok([h, k, l])
}

/// The direction `[uvw]` of hexagonal axes as `[UVTW]`, reduced: `[2u − v, 2v − u, −(u + v), 3w]`
/// divided by its greatest common divisor (Frank, Eq. (20)).
///
/// # Errors
///
/// [`Error::ZeroVector`] for `[000]`; [`Error::Overflow`] where an index does not fit.
pub fn direction_to_four_indices(uvw: [i64; 3]) -> Result<[i64; 4]> {
    let operation = "direction to four indices";
    nonzero(&uvw, operation)?;
    let [u, v, w] = uvw.map(i128::from);
    reduce_wide([2 * u - v, 2 * v - u, -(u + v), 3 * w], operation)
}

/// The direction `[UVTW]` as `[uvw]`, reduced: `[U − T, V − T, W]` divided by its greatest common divisor
/// (Frank, Eq. (19)).
///
/// # Errors
///
/// [`Error::ZeroVector`] for `[0000]`; [`Error::InvalidInput`] unless T = −(U + V);
/// [`Error::Overflow`] where an index does not fit.
pub fn direction_from_four_indices(uvtw: [i64; 4]) -> Result<[i64; 3]> {
    let operation = "direction from four indices";
    nonzero(&uvtw, operation)?;
    let [u, v, t, w] = uvtw.map(i128::from);
    if t != -(u + v) {
        return Err(Error::InvalidInput {
            operation,
            reason: "T must be −(U + V)",
        });
    }
    reduce_wide([u - t, v - t, w], operation)
}

/// Integers of `i128` divided by their greatest common divisor, as `i64`.
fn reduce_wide<const N: usize>(values: [i128; N], operation: &'static str) -> Result<[i64; N]> {
    let g = values.iter().fold(0_u128, |g, x| {
        let (mut a, mut b) = (g, x.unsigned_abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    if g == 0 {
        return Err(Error::ZeroVector { operation });
    }
    let g = i128::try_from(g).map_err(|_| Error::Overflow { operation })?;
    let mut out = [0; N];
    for (o, &x) in out.iter_mut().zip(&values) {
        *o = fit(x / g, operation)?;
    }
    Ok(out)
}

/// The zone axis `[uvw]` of two planes, the solution of the zone law hu + kv + lw = 0: the cross
/// product h₁ × h₂ reduced, so that its sign follows the order of the planes; `None` for parallel
/// planes.
///
/// # Errors
///
/// [`Error::ZeroVector`] for a plane (000); [`Error::Overflow`] where an index does not fit.
pub fn zone_axis(h1: [i64; 3], h2: [i64; 3]) -> Result<Option<[i64; 3]>> {
    let operation = "zone axis";
    nonzero(&h1, operation)?;
    nonzero(&h2, operation)?;
    let [a0, a1, a2] = h1.map(i128::from);
    let [b0, b1, b2] = h2.map(i128::from);
    // Each component is a difference of two products of 64-bit integers: below 2¹²⁷.
    let c = [a1 * b2 - a2 * b1, a2 * b0 - a0 * b2, a0 * b1 - a1 * b0];
    if c.iter().all(|&x| x == 0) {
        return Ok(None);
    }
    reduce_wide(c, operation).map(Some)
}

/// One symbolic Miller index: the linear form `h·H + k·K + l·L + constant` of the values H, K, L.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct IndexForm {
    /// The coefficient of h.
    pub h: i64,
    /// The coefficient of k.
    pub k: i64,
    /// The coefficient of l.
    pub l: i64,
    /// The constant.
    pub constant: i64,
}

/// The values of h, k, l substituted into symbolic Miller indices; only the letters the indices use
/// are needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MillerValues {
    /// The value of h.
    pub h: Option<i64>,
    /// The value of k.
    pub k: Option<i64>,
    /// The value of l.
    pub l: Option<i64>,
}

/// Symbolic Miller indices of a face, as `wyckoff_positions` and `crystal_forms` give them: three
/// linear forms (hkl), or four (hkil) for hexagonal axes, whose third is i = −(h + k).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolicIndices {
    forms: [IndexForm; 3],
    /// The third of four indices, as written.
    i: Option<IndexForm>,
}

impl IndexForm {
    fn add(self, other: Self, operation: &'static str) -> Result<Self> {
        let add = |a: i64, b: i64| fit(i128::from(a) + i128::from(b), operation);
        Ok(Self {
            h: add(self.h, other.h)?,
            k: add(self.k, other.k)?,
            l: add(self.l, other.l)?,
            constant: add(self.constant, other.constant)?,
        })
    }

    fn scale(self, factor: i64, operation: &'static str) -> Result<Self> {
        let mul = |a: i64| fit(i128::from(a) * i128::from(factor), operation);
        Ok(Self {
            h: mul(self.h)?,
            k: mul(self.k)?,
            l: mul(self.l)?,
            constant: mul(self.constant)?,
        })
    }

    /// The value for the given h, k, l.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a value the form needs and `values` lacks; [`Error::Overflow`]
    /// where the value does not fit.
    pub fn value(&self, values: MillerValues) -> Result<i64> {
        let operation = "symbolic Miller index";
        let term = |coefficient: i64, value: Option<i64>, reason: &'static str| -> Result<i128> {
            if coefficient == 0 {
                return Ok(0);
            }
            let v = value.ok_or(Error::InvalidInput { operation, reason })?;
            Ok(i128::from(coefficient) * i128::from(v))
        };
        // Each term is below 2¹²⁶ in magnitude, so the sum of four is exact in i128.
        let sum = term(self.h, values.h, "a value of h is needed")?
            + term(self.k, values.k, "a value of k is needed")?
            + term(self.l, values.l, "a value of l is needed")?
            + i128::from(self.constant);
        fit(sum, operation)
    }
}

impl fmt::Display for IndexForm {
    /// The terms in the order h, k, l, constant: `h`, `-2h`, `2k-h` as `-h+2k`, `0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for (c, letter) in [
            (self.h, "h"),
            (self.k, "k"),
            (self.l, "l"),
            (self.constant, ""),
        ] {
            if c == 0 {
                continue;
            }
            let sign = if c < 0 {
                "-"
            } else if first {
                ""
            } else {
                "+"
            };
            let magnitude = c.unsigned_abs();
            if letter.is_empty() || magnitude != 1 {
                write!(f, "{sign}{magnitude}{letter}")?;
            } else {
                write!(f, "{sign}{letter}")?;
            }
            first = false;
        }
        if first {
            f.write_str("0")?;
        }
        Ok(())
    }
}

impl FromStr for IndexForm {
    type Err = Error;

    /// Reads one index: a term (`h`, `-2h`, `0`, `1`) or a sum of terms (`-h-k`, `2k-h`); `i` is
    /// −(h + k). Terms after the first begin with their sign, so that run-together terms (`hk`,
    /// `h2`) are refused; no spaces.
    fn from_str(s: &str) -> Result<Self> {
        let parse_error = || Error::Parse {
            input: s.to_string(),
            expected: "a Miller index such as h, -2h, 0 or 2k-h",
        };
        let operation = "symbolic Miller index";
        let bytes = s.as_bytes();
        let mut pos = 0;
        let mut form = Self::default();
        while pos < bytes.len() {
            let negative = match bytes[pos] {
                b'-' => {
                    pos += 1;
                    true
                }
                b'+' if pos > 0 => {
                    pos += 1;
                    false
                }
                _ if pos > 0 => return Err(parse_error()),
                _ => false,
            };
            let digits_start = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            let digits = &s[digits_start..pos];
            let letter = bytes.get(pos).copied().filter(|b| b"hkil".contains(b));
            if letter.is_some() {
                pos += 1;
            }
            if digits.is_empty() && letter.is_none() {
                return Err(parse_error());
            }
            let factor: i64 = if digits.is_empty() {
                1
            } else {
                digits.parse().map_err(|_| Error::Overflow { operation })?
            };
            let factor = if negative { -factor } else { factor };
            let unit = match letter {
                Some(b'h') => Self {
                    h: 1,
                    ..Self::default()
                },
                Some(b'k') => Self {
                    k: 1,
                    ..Self::default()
                },
                Some(b'l') => Self {
                    l: 1,
                    ..Self::default()
                },
                Some(_) => Self {
                    h: -1,
                    k: -1,
                    ..Self::default()
                },
                None => Self {
                    constant: 1,
                    ..Self::default()
                },
            };
            form = form.add(unit.scale(factor, operation)?, operation)?;
        }
        if bytes.is_empty() {
            return Err(parse_error());
        }
        Ok(form)
    }
}

impl SymbolicIndices {
    /// The three forms (hkl); for four indices, those of h, k and l.
    #[must_use]
    pub const fn forms(&self) -> &[IndexForm; 3] {
        &self.forms
    }

    /// The face (hkl) for the given h, k, l. The face is not reduced; whether the values keep it in
    /// its position (a general face with h = k lies on a special one) is the caller's choice.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for a value the indices need and `values` lacks, for four indices
    /// whose i is not −(h + k) with these values, and for the face (000); [`Error::Overflow`]
    /// where an index does not fit.
    pub fn substitute(&self, values: MillerValues) -> Result<[i64; 3]> {
        let operation = "symbolic Miller indices";
        let mut hkl = [0; 3];
        for (o, form) in hkl.iter_mut().zip(&self.forms) {
            *o = form.value(values)?;
        }
        if let Some(i) = self.i
            && i128::from(i.value(values)?) != -(i128::from(hkl[0]) + i128::from(hkl[1]))
        {
            return Err(Error::InvalidInput {
                operation,
                reason: "the third of four indices must be −(h + k)",
            });
        }
        if hkl.iter().all(|&x| x == 0) {
            return Err(Error::InvalidInput {
                operation,
                reason: "the values give the face (000)",
            });
        }
        Ok(hkl)
    }
}

impl fmt::Display for SymbolicIndices {
    /// The indices separated by commas, four where they were read as four.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [h, k, l] = &self.forms;
        match &self.i {
            Some(i) => write!(f, "{h},{k},{i},{l}"),
            None => write!(f, "{h},{k},{l}"),
        }
    }
}

impl FromStr for SymbolicIndices {
    type Err = Error;

    /// Reads three indices (hkl), or four (hkil) of hexagonal axes, separated by commas with optional
    /// spaces around them: `h,0,l`, `h, h, -2h, l`. `i` stands only among four.
    fn from_str(s: &str) -> Result<Self> {
        let parse_error = || Error::Parse {
            input: s.to_string(),
            expected: "three or four Miller indices separated by commas, such as h,h,-2h,l",
        };
        let parts: Vec<&str> = s.split(',').map(str::trim).collect();
        let forms: Vec<IndexForm> = parts
            .iter()
            .map(|p| p.parse::<IndexForm>())
            .collect::<Result<_>>()
            .map_err(|e| match e {
                Error::Parse { .. } => parse_error(),
                other => other,
            })?;
        match forms.as_slice() {
            [h, k, l] if !parts.iter().any(|p| p.contains('i')) => Ok(Self {
                forms: [*h, *k, *l],
                i: None,
            }),
            [h, k, i, l] => Ok(Self {
                forms: [*h, *k, *l],
                i: Some(*i),
            }),
            _ => Err(parse_error()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_convert_as_frank_gives_them() {
        assert_eq!(reduce([2, 4, 6]), Ok([1, 2, 3]));
        assert_eq!(reduce([0, -4, 6]), Ok([0, -2, 3]));
        assert!(matches!(reduce([0, 0]), Err(Error::ZeroVector { .. })));
        assert!(matches!(reduce([i64::MIN, 1]), Err(Error::Overflow { .. })));
        assert_eq!(reduce([i64::MIN, 2]), Ok([-(1 << 62), 1]));
        assert_eq!(plane_to_four_indices([1, 0, 0]), Ok([1, 0, -1, 0]));
        assert_eq!(plane_from_four_indices([1, 0, -1, 0]), Ok([1, 0, 0]));
        assert!(plane_from_four_indices([1, 0, 0, 0]).is_err());
        assert_eq!(direction_to_four_indices([1, 0, 0]), Ok([2, -1, -1, 0]));
        assert_eq!(direction_to_four_indices([0, 0, 1]), Ok([0, 0, 0, 1]));
        assert_eq!(direction_from_four_indices([2, -1, -1, 0]), Ok([1, 0, 0]));
        assert_eq!(zone_axis([1, 0, 0], [0, 1, 0]), Ok(Some([0, 0, 1])));
        assert_eq!(zone_axis([1, 1, 0], [2, 2, 0]), Ok(None));
        let big = i64::MAX;
        assert!(matches!(
            plane_to_four_indices([big, big, 0]),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(direction_to_four_indices([big, big, 0]), Ok([1, 1, -2, 0]));
    }

    #[test]
    fn symbolic_indices_read_write_and_substitute() {
        let s: SymbolicIndices = "h,h,-2h,l".parse().unwrap();
        let values = MillerValues {
            h: Some(3),
            k: None,
            l: Some(1),
        };
        assert_eq!(s.substitute(values), Ok([3, 3, 1]));
        assert_eq!(s.to_string(), "h,h,-2h,l");
        let r: SymbolicIndices = "2k-h, -h-k , 0".parse().unwrap();
        assert_eq!(r.to_string(), "-h+2k,-h-k,0");
        assert_eq!(r.to_string().parse(), Ok(r));
        let i: SymbolicIndices = "h,k,i,l".parse().unwrap();
        let all = MillerValues {
            h: Some(1),
            k: Some(2),
            l: Some(3),
        };
        assert_eq!(i.substitute(all), Ok([1, 2, 3]));
        assert!(matches!(
            "h,k".parse::<SymbolicIndices>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "h,i,l".parse::<SymbolicIndices>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "hk,0,l".parse::<SymbolicIndices>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "h 2,0,l".parse::<SymbolicIndices>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "h,0,l"
                .parse::<SymbolicIndices>()
                .unwrap()
                .substitute(MillerValues::default()),
            Err(Error::InvalidInput { .. })
        ));
        let zero = MillerValues {
            h: Some(0),
            k: None,
            l: Some(0),
        };
        assert!(matches!(
            "h,0,l".parse::<SymbolicIndices>().unwrap().substitute(zero),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            "h,k,h,l"
                .parse::<SymbolicIndices>()
                .unwrap()
                .substitute(all),
            Err(Error::InvalidInput { .. })
        ));
    }
}

//! Miller and Bravais–Miller indices, index reduction, and the zone law.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::{checked_add, checked_i64, checked_neg, primitive_slice, primitive_vec3};
use crate::linalg::IntVec3;

/// Four indices `(hkil)` for planes or `[UVTW]` for directions in hexagonal axes (Bravais–Miller).
pub type FourIndices = [i64; 4];

/// Values substituted into symbolic Miller indices by [`miller_indices`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MillerValues {
    /// Value of `h`.
    pub h: Option<i64>,
    /// Value of `k`.
    pub k: Option<i64>,
    /// Value of `l`.
    pub l: Option<i64>,
}

impl MillerValues {
    /// Creates empty [`MillerValues`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            h: None,
            k: None,
            l: None,
        }
    }

    /// Sets `h`.
    #[must_use]
    pub const fn with_h(mut self, h: i64) -> Self {
        self.h = Some(h);
        self
    }

    /// Sets `k`.
    #[must_use]
    pub const fn with_k(mut self, k: i64) -> Self {
        self.k = Some(k);
        self
    }

    /// Sets `l`.
    #[must_use]
    pub const fn with_l(mut self, l: i64) -> Self {
        self.l = Some(l);
        self
    }
}

/// Divides `indices` by the greatest common divisor of its entries, preserving signs.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if `indices` is empty or all zeros.
pub fn reduce_indices(indices: &[i64]) -> Result<Vec<i64>> {
    if indices.is_empty() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "reduce_indices: non-empty slice of integers expected",
        ));
    }
    if indices.iter().all(|&x| x == 0) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "reduce_indices: all indices are zero",
        ));
    }
    Ok(primitive_slice(indices))
}

/// Converts a plane `(hkl)` in hexagonal axes to 4-index Bravais–Miller notation `(hkil)` with
/// `i = -(h + k)`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] for `(0, 0, 0)` or [`ErrorKind::ArithmeticOverflow`] if
/// `-(h + k)` overflows `i64`.
pub fn plane_to_four_indices(hkl: IntVec3) -> Result<FourIndices> {
    if hkl == [0, 0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "plane_to_four_indices: zero vector",
        ));
    }
    let sum = checked_add(hkl[0], hkl[1], "plane_to_four_indices", "h + k")?;
    let i = checked_neg(sum, "plane_to_four_indices", "-(h + k)")?;
    Ok([hkl[0], hkl[1], i, hkl[2]])
}

/// Converts a 4-index plane `(hkil)` to `(hkl)`, dropping `i`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] unless `i == -(h + k)`.
pub fn plane_from_four_indices(hkil: FourIndices) -> Result<IntVec3> {
    let expected_i = i128::from(hkil[0])
        .checked_add(i128::from(hkil[1]))
        .and_then(i128::checked_neg);
    if expected_i != Some(i128::from(hkil[2])) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("plane_from_four_indices: i must be -(h + k) in {hkil:?}"),
        ));
    }
    Ok([hkil[0], hkil[1], hkil[3]])
}

fn gcd_i128_slice(vals: &[i128]) -> Result<i128> {
    let g = vals.iter().fold(0_u128, |acc, &x| {
        crate::integers::gcd_u128(acc, x.unsigned_abs())
    });
    i128::try_from(g).map_err(|_| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            "GCD exceeds signed 128-bit integer bounds",
        )
    })
}

/// Converts a direction `[uvw]` in hexagonal axes to reduced 4-index Bravais–Miller notation
/// `[UVTW]` (`U = (2u - v)/3`, `V = (2v - u)/3`, `T = -(U + V)`, `W = w`, scaled to smallest
/// integers).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] for `[0, 0, 0]` or [`ErrorKind::ArithmeticOverflow`] if
/// the reduced indices overflow `i64`.
pub fn direction_to_four_indices(uvw: IntVec3) -> Result<FourIndices> {
    if uvw == [0, 0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "direction_to_four_indices: zero vector",
        ));
    }
    let u = i128::from(uvw[0]);
    let v = i128::from(uvw[1]);
    let w = i128::from(uvw[2]);
    let raw = [2 * u - v, 2 * v - u, -(u + v), 3 * w];
    let g_i128 = gcd_i128_slice(&raw)?;
    Ok([
        checked_i64(raw[0] / g_i128, "direction_to_four_indices", "U")?,
        checked_i64(raw[1] / g_i128, "direction_to_four_indices", "V")?,
        checked_i64(raw[2] / g_i128, "direction_to_four_indices", "T")?,
        checked_i64(raw[3] / g_i128, "direction_to_four_indices", "W")?,
    ])
}

/// Converts a 4-index direction `[UVTW]` to reduced `[uvw]` (`u = U - T`, `v = V - T`, `w = W`).
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] for `[0, 0, 0, 0]` or if `T != -(U + V)`, or
/// [`ErrorKind::ArithmeticOverflow`] if the reduced components overflow `i64`.
pub fn direction_from_four_indices(uvtw: FourIndices) -> Result<IntVec3> {
    if uvtw == [0, 0, 0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "direction_from_four_indices: zero vector",
        ));
    }
    let [big_u, big_v, big_t, big_w] = uvtw;
    let sum = i128::from(big_u) + i128::from(big_v);
    if i128::from(big_t) != -sum {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("direction_from_four_indices: T must be -(U + V) in {uvtw:?}"),
        ));
    }
    let raw = [
        i128::from(big_u) - i128::from(big_t),
        i128::from(big_v) - i128::from(big_t),
        i128::from(big_w),
    ];
    let g_i128 = gcd_i128_slice(&raw)?;
    Ok([
        checked_i64(raw[0] / g_i128, "direction_from_four_indices", "u")?,
        checked_i64(raw[1] / g_i128, "direction_from_four_indices", "v")?,
        checked_i64(raw[2] / g_i128, "direction_from_four_indices", "w")?,
    ])
}

/// Zone axis `[uvw]` of two planes `h1` and `h2`: the reduced cross product `h1 × h2`, or `None`
/// when the planes are parallel.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if either plane is `(0, 0, 0)`, or
/// [`ErrorKind::ArithmeticOverflow`] if the reduced zone axis overflows `i64`.
pub fn zone_axis(h1: IntVec3, h2: IntVec3) -> Result<Option<IntVec3>> {
    if h1 == [0, 0, 0] || h2 == [0, 0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            "zone_axis: zero vector",
        ));
    }
    let a = [i128::from(h1[0]), i128::from(h1[1]), i128::from(h1[2])];
    let b = [i128::from(h2[0]), i128::from(h2[1]), i128::from(h2[2])];
    let cross = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    if cross == [0, 0, 0] {
        return Ok(None);
    }
    let g_i128 = gcd_i128_slice(&cross)?;
    let vec = [
        checked_i64(cross[0] / g_i128, "zone_axis", "u")?,
        checked_i64(cross[1] / g_i128, "zone_axis", "v")?,
        checked_i64(cross[2] / g_i128, "zone_axis", "w")?,
    ];
    Ok(Some(primitive_vec3(vec)))
}

fn eval_term_letter(
    letter: Option<u8>,
    sign_factor: i128,
    component: &str,
    values: MillerValues,
    who: &str,
) -> Result<i128> {
    let val_of = |ch: u8| -> Result<i128> {
        let (name, opt) = match ch {
            b'h' => ('h', values.h),
            b'k' => ('k', values.k),
            b'l' => ('l', values.l),
            _ => unreachable!(),
        };
        opt.map(i128::from).ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{who}: The Miller index {component} needs a value of {name}"),
            )
        })
    };

    let product = match letter {
        None => Some(sign_factor),
        Some(b'i') => {
            let h = val_of(b'h')?;
            let k = val_of(b'k')?;
            h.checked_add(k).and_then(|s| sign_factor.checked_mul(-s))
        }
        Some(ch) => val_of(ch)?.checked_mul(sign_factor),
    };
    product.ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: The Miller index {component} overflows integer bounds"),
        )
    })
}

fn parse_symbolic_component(component: &str, values: MillerValues, who: &str) -> Result<i64> {
    let bytes = component.as_bytes();
    if bytes.is_empty() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: Unreadable Miller index: {component}"),
        ));
    }

    let mut idx = 0;
    let mut sum: i128 = 0;

    while idx < bytes.len() {
        let sign: i128 = match bytes[idx] {
            b'+' if idx > 0 => {
                idx += 1;
                1
            }
            b'-' => {
                idx += 1;
                -1
            }
            _ if idx == 0 => 1,
            _ => {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("{who}: Unreadable Miller index: {component}"),
                ));
            }
        };

        let digit_start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        let digits = &component[digit_start..idx];

        let letter = if idx < bytes.len() && matches!(bytes[idx], b'h' | b'k' | b'i' | b'l') {
            let ch = bytes[idx];
            idx += 1;
            Some(ch)
        } else {
            None
        };

        if (digits.is_empty() && letter.is_none())
            || (idx < bytes.len() && !matches!(bytes[idx], b'+' | b'-'))
        {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{who}: Unreadable Miller index: {component}"),
            ));
        }

        let factor: i128 = if digits.is_empty() {
            1
        } else {
            digits.parse::<i128>().map_err(|_| {
                SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    format!("{who}: The factor in {component} exceeds integer bounds"),
                )
            })?
        };

        let sign_factor = sign.checked_mul(factor).ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                format!("{who}: The Miller index {component} overflows integer bounds"),
            )
        })?;
        let term_val = eval_term_letter(letter, sign_factor, component, values, who)?;
        sum = sum.checked_add(term_val).ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::ArithmeticOverflow,
                format!("{who}: The Miller index {component} overflows integer bounds"),
            )
        })?;
    }

    checked_i64(sum, who, &format!("Miller index {component}"))
}

/// Evaluates symbolic Miller indices (three or four comma-separated terms, e.g. `"h,h,-2h,l"`,
/// `"h,k,2k-h"`) by substituting `values` (`h, k, l`).
///
/// For four-index hexagonal notation, `i` is checked to equal `-(h + k)` and dropped, returning
/// `(h, k, l)` unreduced.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] for unreadable syntax, missing required values, `i` in a
/// three-index string, `i != -(h + k)` in a four-index string, or the zero face `(0, 0, 0)`; or
/// [`ErrorKind::ArithmeticOverflow`] if intermediate/final values overflow `i64`.
pub fn miller_indices(indices: &str, values: MillerValues) -> Result<IntVec3> {
    let who = "miller_indices";
    let components: Vec<&str> = indices.split(',').map(str::trim).collect();
    if components.len() != 3 && components.len() != 4 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: Unreadable Miller indices: {indices}"),
        ));
    }
    if components.len() == 3 && components.iter().any(|c| c.contains('i')) {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: Unreadable Miller indices: {indices} (i among three indices)"),
        ));
    }

    let mut parts = Vec::with_capacity(components.len());
    for comp in &components {
        parts.push(parse_symbolic_component(comp, values, who)?);
    }

    let hkl = if parts.len() == 3 {
        [parts[0], parts[1], parts[2]]
    } else {
        let sum = i128::from(parts[0]) + i128::from(parts[1]);
        if i128::from(parts[2]) != -sum {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{who}: Unreadable Miller indices: {indices}"),
            ));
        }
        [parts[0], parts[1], parts[3]]
    };

    if hkl == [0, 0, 0] {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: {indices} gives the face (000)"),
        ));
    }
    Ok(hkl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_indices_and_zone_law_round_trips() {
        assert_eq!(plane_to_four_indices([1, 1, 2]).unwrap(), [1, 1, -2, 2]);
        assert_eq!(plane_from_four_indices([1, 1, -2, 2]).unwrap(), [1, 1, 2]);
        assert!(plane_from_four_indices([1, 1, 2, 0]).is_err());

        for u in -3..=3 {
            for v in -3..=3 {
                for w in -3..=3 {
                    if u == 0 && v == 0 && w == 0 {
                        continue;
                    }
                    let four = direction_to_four_indices([u, v, w]).unwrap();
                    assert_eq!(four[0] + four[1] + four[2], 0);
                    assert_eq!(
                        direction_from_four_indices(four).unwrap(),
                        primitive_vec3([u, v, w])
                    );
                }
            }
        }

        assert_eq!(zone_axis([1, 0, 0], [0, 1, 0]).unwrap(), Some([0, 0, 1]));
        assert_eq!(zone_axis([1, 1, 0], [2, 2, 0]).unwrap(), None);
    }

    #[test]
    fn miller_indices_substitutes_and_validates() {
        assert_eq!(
            miller_indices("h,h,-2h,l", MillerValues::new().with_h(3).with_l(1)).unwrap(),
            [3, 3, 1]
        );
        assert_eq!(
            miller_indices("h,k,2k-h", MillerValues::new().with_h(5).with_k(2)).unwrap(),
            [5, 2, -1]
        );
        assert!(miller_indices("h,0,0", MillerValues::new().with_h(0)).is_err());
        assert!(
            miller_indices("i,k,l", MillerValues::new().with_h(1).with_k(2).with_l(3)).is_err()
        );
    }
}

//! Exact 2D affine operations `(W, w)` in the lattice basis (`x -> W x + w`).

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::{checked_add, checked_neg};
use crate::rational::Rational;

/// A 2×2 floating-point matrix (row-major).
pub type Mat2 = [[f64; 2]; 2];
/// A 2-component floating-point vector.
pub type Vec2 = [f64; 2];
/// A 2×2 integer matrix (row-major).
pub type IntMat2 = [[i64; 2]; 2];
/// A 2-component integer vector.
pub type IntVec2 = [i64; 2];

/// Maximum cosets allowed when closing plane group operations modulo the lattice.
pub(crate) const MAX_PLANE_COSETS: usize = 192;
/// Maximum denominator accepted when snapping floating-point translations to rationals.
pub(crate) const MAX_TRANSLATION_DENOMINATOR: i64 = 12;

pub(crate) const IDENTITY_MAT2: IntMat2 = [[1, 0], [0, 1]];

/// An affine operation `(W, w)` in the 2D lattice basis: `x' = W x + w`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PlaneOperation {
    /// Linear part `W`, a 2×2 integer matrix (rows first).
    pub matrix: IntMat2,
    /// Translation part `w`; in `[0, 1)` for a plane group, zero for a point group.
    pub translation: Vec2,
}

impl PlaneOperation {
    /// Constructs a [`PlaneOperation`].
    #[must_use]
    pub const fn new(matrix: IntMat2, translation: Vec2) -> Self {
        Self {
            matrix,
            translation,
        }
    }
}

/// Internal exact 2D affine operation with exact rational translations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ExactOperation2 {
    pub matrix: IntMat2,
    pub translation: [Rational; 2],
}

impl ExactOperation2 {
    pub const IDENTITY: Self = Self {
        matrix: IDENTITY_MAT2,
        translation: [Rational::ZERO, Rational::ZERO],
    };

    pub const fn translation_only(translation: [Rational; 2]) -> Self {
        Self {
            matrix: IDENTITY_MAT2,
            translation,
        }
    }

    pub fn to_plain(self) -> PlaneOperation {
        PlaneOperation {
            matrix: self.matrix,
            translation: [self.translation[0].to_f64(), self.translation[1].to_f64()],
        }
    }
}

#[inline]
pub(crate) fn checked_mul2(a: i64, b: i64, who: &str) -> Result<i64> {
    a.checked_mul(b).ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::ArithmeticOverflow,
            format!("{who}: integer product exceeds 64-bit signed integer bounds"),
        )
    })
}

#[inline]
pub(crate) fn det2_int(m: IntMat2) -> Result<i64> {
    let p0 = checked_mul2(m[0][0], m[1][1], "det2")?;
    let p1 = checked_mul2(m[0][1], m[1][0], "det2")?;
    checked_add(p0, checked_neg(p1, "det2", "term")?, "det2", "determinant")
}

#[inline]
pub(crate) fn trace2_int(m: IntMat2) -> Result<i64> {
    checked_add(m[0][0], m[1][1], "trace2", "trace")
}

#[inline]
#[must_use]
pub(crate) const fn rotation_order2(twice_cosine: i64) -> Option<u8> {
    match twice_cosine {
        2 => Some(1),
        1 => Some(6),
        0 => Some(4),
        -1 => Some(3),
        -2 => Some(2),
        _ => None,
    }
}

pub(crate) fn mat2_mul_int(a: IntMat2, b: IntMat2) -> Result<IntMat2> {
    let mut out = [[0_i64; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            let p0 = checked_mul2(a[i][0], b[0][j], "multiply_matrices")?;
            let p1 = checked_mul2(a[i][1], b[1][j], "multiply_matrices")?;
            out[i][j] = checked_add(p0, p1, "multiply_matrices", "matrix entry")?;
        }
    }
    Ok(out)
}

pub(crate) fn apply_int_mat2_to_rational(m: IntMat2, v: [Rational; 2]) -> Result<[Rational; 2]> {
    let r0 = Rational::from_int(m[0][0])
        .checked_mul(v[0])?
        .checked_add(Rational::from_int(m[0][1]).checked_mul(v[1])?)?;
    let r1 = Rational::from_int(m[1][0])
        .checked_mul(v[0])?
        .checked_add(Rational::from_int(m[1][1]).checked_mul(v[1])?)?;
    Ok([r0, r1])
}

pub(crate) fn apply_to_point2(op: ExactOperation2, p: [Rational; 2]) -> Result<[Rational; 2]> {
    let wp = apply_int_mat2_to_rational(op.matrix, p)?;
    Ok([
        wp[0].checked_add(op.translation[0])?,
        wp[1].checked_add(op.translation[1])?,
    ])
}

pub(crate) fn compose2(a: ExactOperation2, b: ExactOperation2) -> Result<ExactOperation2> {
    let matrix = mat2_mul_int(a.matrix, b.matrix)?;
    let awb = apply_int_mat2_to_rational(a.matrix, b.translation)?;
    Ok(ExactOperation2 {
        matrix,
        translation: [
            awb[0].checked_add(a.translation[0])?,
            awb[1].checked_add(a.translation[1])?,
        ],
    })
}

pub(crate) fn mod1_rat(a: Rational) -> Rational {
    let rem = a.num().rem_euclid(a.den());
    Rational::new(rem, a.den()).expect("reduced rational with rem < den")
}

pub(crate) fn reduce_mod_lattice2(op: ExactOperation2) -> ExactOperation2 {
    ExactOperation2 {
        matrix: op.matrix,
        translation: [mod1_rat(op.translation[0]), mod1_rat(op.translation[1])],
    }
}

pub(crate) fn equal_mod_lattice2(a: ExactOperation2, b: ExactOperation2) -> Result<bool> {
    if a.matrix != b.matrix {
        return Ok(false);
    }
    Ok(a.translation[0].checked_sub(b.translation[0])?.is_integer()
        && a.translation[1].checked_sub(b.translation[1])?.is_integer())
}

pub(crate) fn check_unimodular2(m: IntMat2, who: &str) -> Result<i64> {
    let d = det2_int(m)?;
    if d != 1 && d != -1 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("{who}: determinant {d} is not ±1: {m:?}"),
        ));
    }
    Ok(d)
}

/// Parses an ITC rational token such as `"0"`, `"1/2"`, `"-2/3"`.
pub(crate) fn parse_rational_str(text: &str) -> Result<Rational> {
    let s = text.trim();
    let (num_str, den_str) = match s.split_once('/') {
        Some((n, d)) => (n, Some(d)),
        None => (s, None),
    };
    let num: i64 = num_str.parse().map_err(|_| {
        SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Not a rational number: {text}"),
        )
    })?;
    let den: i64 = match den_str {
        Some(d) => {
            if !d.chars().all(|c| c.is_ascii_digit()) || d.is_empty() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("Not a rational number: {text}"),
                ));
            }
            d.parse().map_err(|_| {
                SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("Not a rational number: {text}"),
                )
            })?
        }
        None => 1,
    };
    Rational::new(num, den)
}

/// Formats `a` modulo 1 into `[0, 1)` or directly as ITA writes it.
pub(crate) fn format_rational(a: Rational) -> String {
    if a.den() == 1 {
        a.num().to_string()
    } else {
        format!("{}/{}", a.num(), a.den())
    }
}

fn parse_row2(text: &str, whole: &str) -> Result<(IntVec2, Rational)> {
    let s: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Empty coordinate in \"{whole}\""),
        ));
    }
    let bytes = s.as_bytes();
    let mut idx = 0_usize;
    let mut coeffs = [0_i64; 2];
    let mut constant = Rational::ZERO;
    let mut first = true;

    while idx < bytes.len() {
        let sign = match bytes[idx] {
            b'+' => {
                idx += 1;
                1_i64
            }
            b'-' => {
                idx += 1;
                -1_i64
            }
            _ => {
                if !first {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!("Cannot read \"{}\" in \"{whole}\"", &s[idx..]),
                    ));
                }
                1_i64
            }
        };
        first = false;

        let num_start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        let num_part = &s[num_start..idx];

        if idx < bytes.len() && matches!(bytes[idx], b'x' | b'y') {
            let axis = usize::from(bytes[idx] == b'y');
            idx += 1;
            let coeff = if num_part.is_empty() {
                1_i64
            } else {
                num_part.parse::<i64>().map_err(|_| {
                    SymcrysError::new(
                        ErrorKind::ArithmeticOverflow,
                        format!("Coefficient out of range in \"{whole}\""),
                    )
                })?
            };
            coeffs[axis] = checked_add(coeffs[axis], sign * coeff, "parse_operation", "coeff")?;
        } else {
            if num_part.is_empty() {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("Cannot read \"{}\" in \"{whole}\"", &s[num_start..]),
                ));
            }
            let frac_str = if idx < bytes.len() && bytes[idx] == b'/' {
                idx += 1;
                let den_start = idx;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    idx += 1;
                }
                if idx == den_start {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!("Cannot read \"{whole}\""),
                    ));
                }
                &s[num_start..idx]
            } else {
                num_part
            };
            let term = parse_rational_str(frac_str)?;
            constant = constant.checked_add(Rational::from_int(sign).checked_mul(term)?)?;
        }
    }

    Ok((coeffs, constant))
}

/// Parses a 2D coordinate doublet (e.g. `"-x+1/2,y"` or `"2x,x"`).
pub(crate) fn parse_operation2(text: &str) -> Result<ExactOperation2> {
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != 2 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Not a 2D coordinate doublet: \"{text}\""),
        ));
    }
    let (r0, c0) = parse_row2(parts[0], text)?;
    let (r1, c1) = parse_row2(parts[1], text)?;
    Ok(ExactOperation2 {
        matrix: [r0, r1],
        translation: [c0, c1],
    })
}

/// Formats an [`ExactOperation2`] as ITA prints its coordinate doublet (`"-x+1/2,y"`).
#[must_use]
pub(crate) fn format_operation2(op: ExactOperation2) -> String {
    let names = ['x', 'y'];
    let rows: [String; 2] = std::array::from_fn(|i| {
        let mut s = String::new();
        for (j, name) in names.iter().enumerate() {
            let c = op.matrix[i][j];
            if c == 0 {
                continue;
            }
            let mag = if c.abs() == 1 {
                name.to_string()
            } else {
                format!("{}{}", c.unsigned_abs(), name)
            };
            if c < 0 {
                s.push('-');
                s.push_str(&mag);
            } else {
                if !s.is_empty() {
                    s.push('+');
                }
                s.push_str(&mag);
            }
        }
        let t = op.translation[i];
        if !t.is_zero() {
            let f = format_rational(t);
            if t.num() > 0 && !s.is_empty() {
                s.push('+');
            }
            s.push_str(&f);
        }
        if s.is_empty() { "0".to_string() } else { s }
    });
    format!("{},{}", rows[0], rows[1])
}

/// Snaps `value` to a rational with denominator `<= 12` strictly within `tolerance`.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub(crate) fn nearest_fraction(value: f64, tolerance: f64, what: &str) -> Result<Rational> {
    if !value.is_finite() {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "Not within {tolerance} of a {what} with denominator <= {MAX_TRANSLATION_DENOMINATOR}: {value}"
            ),
        ));
    }
    let mut found: Vec<Rational> = Vec::new();
    for d in 1..=MAX_TRANSLATION_DENOMINATOR {
        let df = d as f64;
        let lo = (value * df).floor();
        let hi = (value * df).ceil();
        for nf in [lo, hi] {
            if !nf.is_finite() || nf.abs() > (i64::MAX as f64) {
                continue;
            }
            let n = nf as i64;
            if (value - (n as f64) / df).abs() >= tolerance {
                continue;
            }
            let r = Rational::new(n, d)?;
            if !found.contains(&r) {
                found.push(r);
            }
        }
    }
    match found.len() {
        1 => Ok(found[0]),
        2.. => {
            let choices = found
                .iter()
                .map(|f| format!("{}/{}", f.num(), f.den()))
                .collect::<Vec<_>>()
                .join(" and ");
            Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!(
                    "The {what} {value} lies within {tolerance} of {choices}: pass a smaller tolerance"
                ),
            ))
        }
        _ => Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!(
                "Not within {tolerance} of a {what} with a denominator of at most {MAX_TRANSLATION_DENOMINATOR}: {value}"
            ),
        )),
    }
}

/// Generates cosets in ITA Table 1.4.3.2 / § 2.1.3.11 (iv) order modulo the integer lattice.
pub(crate) fn cosets_by_generators2(
    generators: &[ExactOperation2],
    max_order: usize,
) -> Result<Vec<ExactOperation2>> {
    use std::collections::HashSet;

    let mut list = vec![ExactOperation2::IDENTITY];
    let mut met: HashSet<ExactOperation2> = HashSet::from([list[0]]);

    for &g in generators {
        let before = met.clone();
        let h = list.clone();
        let mut power = reduce_mod_lattice2(g);
        while !before.contains(&power) {
            for &x in &h {
                let op = reduce_mod_lattice2(compose2(power, x)?);
                if !met.insert(op) {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "Generators give no group coset by coset: {} arises twice",
                            format_operation2(op)
                        ),
                    ));
                }
                list.push(op);
                if list.len() > max_order {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!("Generators exceed {max_order} operations"),
                    ));
                }
            }
            power = reduce_mod_lattice2(compose2(power, g)?);
        }
    }

    for &g in generators {
        for &x in &list {
            let gx = reduce_mod_lattice2(compose2(g, x)?);
            if !met.contains(&gx) {
                return Err(SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "Generators give no group: {} missing",
                        format_operation2(gx)
                    ),
                ));
            }
        }
    }

    Ok(list)
}

/// Closes `generators` together with integer translations up to `max_cosets` cosets.
pub(crate) fn closure2(
    generators: &[ExactOperation2],
    max_cosets: usize,
) -> Result<Vec<ExactOperation2>> {
    use std::collections::HashSet;

    for g in generators {
        check_unimodular2(g.matrix, "closure")?;
    }
    let mut result = vec![ExactOperation2::IDENTITY];
    let mut seen = HashSet::from([ExactOperation2::IDENTITY]);
    let mut i = 0_usize;
    while i < result.len() {
        let cur = result[i];
        for &g in generators {
            let product = reduce_mod_lattice2(compose2(g, cur)?);
            if !seen.contains(&product) {
                if result.len() >= max_cosets {
                    return Err(SymcrysError::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "The closure exceeds {max_cosets} cosets: the generators form no crystallographic group"
                        ),
                    ));
                }
                seen.insert(product);
                result.push(product);
            }
        }
        i += 1;
    }
    Ok(result)
}

/// Normalizes an input `PlaneOperation` into an exact operation modulo checking integer matrix entries
/// and snapping translations to rationals with denominator `<= 12`.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
pub(crate) fn exact_operation_from_plain(
    op: &PlaneOperation,
    tolerance: f64,
    who: &str,
) -> Result<ExactOperation2> {
    let m = op.matrix;
    for row in m {
        for x in row {
            if !(-1_000_000..=1_000_000).contains(&x) && x.abs() > i64::MAX / 4 {
                return Err(SymcrysError::new(
                    ErrorKind::ArithmeticOverflow,
                    format!("{who}: integer matrix entry {x} out of range"),
                ));
            }
        }
    }
    let t0 = nearest_fraction(op.translation[0], tolerance, "translation")?;
    let t1 = nearest_fraction(op.translation[1], tolerance, "translation")?;
    Ok(ExactOperation2 {
        matrix: m,
        translation: [t0, t1],
    })
}

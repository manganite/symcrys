//! Hermann–Mauguin and Schoenflies symbols of the black-and-white magnetic point groups.

use crate::error::{ErrorKind, Result, SymcrysError};
use crate::lattice::{
    CrystalFamily, CrystalSystem, FixedAngleFamily, crystal_family, family_basis,
};
use crate::linalg::{IDENTITY, Mat3, Vec3, matrices_equal, rotation_about};
use crate::operations::RawCartesianOperation;
use crate::point_groups::class_symbols::ClassSymbols;
use crate::symmetry_directions::lattice_symmetry_directions;

/// Converts ITA's `C3i` Schoenflies spelling into ITC Vol. D's `S6` spelling.
#[must_use]
pub(crate) fn magnetic_schoenflies(s: &str) -> String {
    s.replace("C3i", "S6")
}

#[allow(clippy::cast_precision_loss)]
fn position_directions(family: CrystalFamily) -> Vec<Vec3> {
    let b: Mat3 = match family {
        CrystalFamily::Triclinic | CrystalFamily::Monoclinic => IDENTITY,
        CrystalFamily::Orthorhombic => family_basis(FixedAngleFamily::Orthorhombic),
        CrystalFamily::Tetragonal => family_basis(FixedAngleFamily::Tetragonal),
        CrystalFamily::Hexagonal => family_basis(FixedAngleFamily::Hexagonal),
        CrystalFamily::Cubic => family_basis(FixedAngleFamily::Cubic),
    };
    lattice_symmetry_directions(family)
        .iter()
        .map(|dirs| {
            let uvw = dirs[0];
            [
                b[0][0] * (uvw[0] as f64) + b[0][1] * (uvw[1] as f64) + b[0][2] * (uvw[2] as f64),
                b[1][0] * (uvw[0] as f64) + b[1][1] * (uvw[1] as f64) + b[1][2] * (uvw[2] as f64),
                b[2][0] * (uvw[0] as f64) + b[2][1] * (uvw[1] as f64) + b[2][2] * (uvw[2] as f64),
            ]
        })
        .collect()
}

fn rotation_mat(u: Vec3, n: u8, sign: f64) -> Mat3 {
    let m = rotation_about(u, (2.0 * std::f64::consts::PI) / f64::from(n));
    [
        [sign * m[0][0], sign * m[0][1], sign * m[0][2]],
        [sign * m[1][0], sign * m[1][1], sign * m[1][2]],
        [sign * m[2][0], sign * m[2][1], sign * m[2][2]],
    ]
}

fn prime_of(ops: &[RawCartesianOperation], matrix: Mat3, what: &str) -> Result<&'static str> {
    let op = ops
        .iter()
        .find(|x| matrices_equal(x.cartesian, matrix))
        .ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{what}: group does not contain operation named by symbol"),
            )
        })?;
    Ok(if op.time_reversal { "'" } else { "" })
}

fn primed_token(
    token: &str,
    u: Option<Vec3>,
    ops: &[RawCartesianOperation],
    what: &str,
) -> Result<String> {
    if token == "1" {
        return Ok("1".to_string());
    }
    let mut rest = token;
    let mut bar = false;
    if let Some(after) = rest.strip_prefix('-') {
        bar = true;
        rest = after;
    }
    let (digit, after_digit) = match rest.as_bytes().first() {
        Some(b'1'..=b'6') => (Some(rest.as_bytes()[0] - b'0'), &rest[1..]),
        _ => (None, rest),
    };
    let mirror = match after_digit {
        "" => "",
        "m" if digit.is_none() => "m",
        "/m" if digit.is_some() => "/m",
        _ => {
            return Err(SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{what}: unreadable position {token:?}"),
            ));
        }
    };

    let mut out = String::new();
    if let Some(n) = digit {
        if n == 1 {
            out.push_str(if bar { "-1" } else { "1" });
            out.push_str(prime_of(
                ops,
                rotation_mat([0.0, 0.0, 1.0], 1, if bar { -1.0 } else { 1.0 }),
                what,
            )?);
        } else {
            let dir = u.ok_or_else(|| {
                SymcrysError::new(
                    ErrorKind::InvalidInput,
                    format!("{what}: no symmetry direction for position {token}"),
                )
            })?;
            if bar {
                out.push('-');
            }
            out.push(char::from(b'0' + n));
            out.push_str(prime_of(
                ops,
                rotation_mat(dir, n, if bar { -1.0 } else { 1.0 }),
                what,
            )?);
        }
    }
    if !mirror.is_empty() {
        let dir = u.ok_or_else(|| {
            SymcrysError::new(
                ErrorKind::InvalidInput,
                format!("{what}: no symmetry direction for position {token}"),
            )
        })?;
        out.push_str(mirror);
        out.push_str(prime_of(ops, rotation_mat(dir, 2, -1.0), what)?);
    }
    Ok(out)
}

fn split_short_tokens(symbol: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let b = symbol.as_bytes();
    while i < b.len() {
        let start = i;
        if b[i] == b'm' {
            i += 1;
            tokens.push(&symbol[start..i]);
            continue;
        }
        if b[i] == b'-' {
            i += 1;
        }
        if i < b.len() && matches!(b[i], b'1'..=b'6') {
            i += 1;
            if symbol[i..].starts_with("/m") {
                i += 2;
            }
            tokens.push(&symbol[start..i]);
        } else {
            break;
        }
    }
    tokens
}

/// Computes the primed short and full Hermann–Mauguin symbols of a black-and-white group from its
/// class symbols in the same frame and its operations.
pub(crate) fn primed_symbols(
    class_symbols: &ClassSymbols,
    system: CrystalSystem,
    ops: &[RawCartesianOperation],
) -> Result<ClassSymbols> {
    let family = crystal_family(system);
    let directions = position_directions(family);
    let what = format!("Symbol {}", class_symbols.short);
    let full_tokens: Vec<&str> = class_symbols.full.split(' ').collect();
    let mut full_parts = Vec::with_capacity(full_tokens.len());
    for (i, t) in full_tokens.iter().enumerate() {
        full_parts.push(primed_token(t, directions.get(i).copied(), ops, &what)?);
    }

    let short_tokens = split_short_tokens(&class_symbols.short);
    let offset = if family == CrystalFamily::Monoclinic && short_tokens.len() == 1 {
        full_tokens.iter().position(|&t| t != "1").unwrap_or(0)
    } else {
        0
    };
    let mut short = String::new();
    for (i, t) in short_tokens.iter().enumerate() {
        short.push_str(&primed_token(
            t,
            directions.get(i + offset).copied(),
            ops,
            &what,
        )?);
    }
    Ok(ClassSymbols {
        short,
        full: full_parts.join(" "),
    })
}

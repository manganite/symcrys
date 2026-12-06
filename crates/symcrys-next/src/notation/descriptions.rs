//! The Seitz symbols of point operations as text, and the symmetry directions of a setting with the
//! entry of the full symbol at each position.

use std::fmt;
use std::str::FromStr;

use crate::analysis::descriptions::{
    DirectionElements, OperationDescription, OperationKind, Sense, SymmetryPosition,
    direction_elements,
};
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::error::{Error, Result};
use crate::lattice::Uvw;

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
        if self.reverses_time {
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
/// reversal and axis, checked only for their spelling.
fn seitz_parts<const N: usize>(
    text: &str,
    error: &impl Fn() -> Error,
) -> Result<OperationDescription<N>> {
    let (head, axis) = match text.split_once('_') {
        Some((head, axis)) => (
            head,
            Some(format!("[{axis}]").parse::<Uvw<N>>().map_err(|_| error())?),
        ),
        None => (text, None),
    };
    let (head, reverses_time) = match head.strip_suffix('\'') {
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
        reverses_time,
    })
}

/// Whether the axis of a description has coprime indices and is not reversed by the rule of its
/// dimension.
fn axis_as_described<const N: usize>(axis: Uvw<N>, first_positive: bool) -> bool {
    let positive = if first_positive {
        axis.0.iter().find(|&&x| x != 0).is_some_and(|&x| x > 0)
    } else {
        axis.0.iter().any(|&x| x > 0)
    };
    positive && crate::lattice::indices::reduce_indices(axis.0).is_ok_and(|r| r == axis.0)
}

impl FromStr for OperationDescription<3> {
    type Err = Error;

    /// Reads a Seitz symbol as [`Display`](fmt::Display) writes it, spaces around it allowed: the
    /// axis with coprime indices and a positive one, as a description gives it.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text: a symbol of no point operation (a sense for n = 2, no
    /// axis for a rotation), or an axis in another form (`2_002`, `4+_00-1` for `4-_001`).
    fn from_str(text: &str) -> Result<Self> {
        let text = text.trim();
        let error = || Error::Parse {
            input: text.to_string(),
            expected: "a Seitz symbol such as 1, -1', 2_001, m_1-10, 3+_111 or -4-_001".into(),
        };
        let d: Self = seitz_parts(text, &error)?;
        let valid = (d.sense.is_some() == (d.n >= 3))
            && (d.axis.is_some()
                != matches!(d.kind, OperationKind::Identity | OperationKind::Inversion))
            && d.axis.is_none_or(|a| axis_as_described(a, false));
        if !valid {
            return Err(error());
        }
        Ok(d)
    }
}

impl FromStr for OperationDescription<2> {
    type Err = Error;

    /// Reads a Seitz symbol of the plane as [`Display`](fmt::Display) writes it, spaces around it
    /// allowed: `1`, `2`, `3+`, `4-`, `6+`, or `m` with the normal of its line, coprime and its
    /// first non-zero index positive, as a description gives it (`m_10`, `m_1-1`; ITA 2016 Tables
    /// 1.4.2.4 and 1.4.2.5, p. 53).
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text: a symbol of no operation of the plane (`-1`, `-4+`, a
    /// prime, a rotation with an axis, `m` without one), or an axis in another form (`m_20`,
    /// `m_-11` for `m_1-1`).
    fn from_str(text: &str) -> Result<Self> {
        let text = text.trim();
        let error = || Error::Parse {
            input: text.to_string(),
            expected: "a Seitz symbol of the plane such as 1, 2, 4+, 3- or m_1-1".into(),
        };
        let d: Self = seitz_parts(text, &error)?;
        let valid = !d.reverses_time
            && matches!(
                d.kind,
                OperationKind::Identity | OperationKind::Rotation | OperationKind::Reflection
            )
            && (d.sense.is_some() == (d.n >= 3))
            && (d.axis.is_some() == (d.kind == OperationKind::Reflection))
            && d.axis.is_none_or(|a| axis_as_described(a, true));
        if !valid {
            return Err(error());
        }
        Ok(d)
    }
}

/// The symmetry positions of each setting of a group, with the entries of `full`.
fn positions(
    settings: impl Iterator<Item = (&'static str, Vec<Vec<DirectionElements>>)>,
) -> Box<[Box<[SymmetryPosition]>]> {
    settings
        .map(|(full, sets)| {
            let entries: Vec<&'static str> = full.split(' ').collect();
            sets.into_iter()
                .enumerate()
                .map(|(i, directions)| SymmetryPosition {
                    position: i + 1,
                    symbol: entries.get(i).copied(),
                    directions,
                })
                .collect()
        })
        .collect()
}

static CLASSES: Cache<CrystalClass, Box<[Box<[SymmetryPosition]>]>> = Cache::new();
static MAGNETIC: Cache<MagneticPointGroup, Box<[Box<[SymmetryPosition]>]>> = Cache::new();

impl Setting<CrystalClass> {
    /// Every position of the symmetry directions of the setting, with the entry of the full symbol
    /// at it and the elements along each of its directions: the highest rotation n, the highest
    /// rotoinversion n̄ (n = 3, 4, 6) and whether a mirror is normal to it. A triclinic class has
    /// none.
    #[must_use]
    pub fn symmetry_directions(self) -> &'static [SymmetryPosition] {
        let all = CLASSES.get(self.key(), |class| {
            let system = class.crystal_system();
            positions(class.settings().iter().map(|s| {
                (
                    s.full_symbol(),
                    direction_elements(s.operations(), system, s.axes()),
                )
            }))
        });
        &all[self.index() - 1]
    }
}

impl Setting<MagneticPointGroup> {
    /// Every position of the symmetry directions of the setting, as for the crystal classes; the
    /// entry of the full symbol carries the primes of time reversal (`4'/m`), and a grey group has
    /// the entries of its class, without its `1'`, which is no position. The elements count the
    /// operations with and without time reversal alike.
    #[must_use]
    pub fn symmetry_directions(self) -> &'static [SymmetryPosition] {
        let all = MAGNETIC.get(self.key(), |group| {
            let system = group.crystal_system();
            positions(group.settings().iter().map(|s| {
                let full = s.full_symbol();
                let full = full.strip_suffix(" 1'").unwrap_or(full);
                (full, direction_elements(s.operations(), system, s.axes()))
            }))
        });
        &all[self.index() - 1]
    }
}

#[cfg(test)]
mod tests;

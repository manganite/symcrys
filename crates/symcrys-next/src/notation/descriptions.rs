//! The Seitz symbols of point operations as text, and the symmetry directions of a setting with the
//! entry of the full symbol at each position.

use std::fmt;
use std::str::FromStr;

use crate::analysis::descriptions::{
    DirectionElements, OperationDescription, OperationKind, Sense, direction_elements,
};
use crate::catalogue::{Cache, CrystalClass, MagneticPointGroup, Setting};
use crate::error::{Error, Result};
use crate::lattice::Uvw;

impl fmt::Display for OperationDescription {
    /// The Seitz symbol (ITA 2016 § 1.4.2.2, pp. 51–52) written plainly: the symbol, the sense as
    /// `+` or `-`, a prime for time reversal, the axis after `_` with a minus sign for the overbar:
    /// `1`, `-1'`, `2_001`, `m_1-10`, `3+_111`, `-4-_001`, `2'_110`. Rendering (superscripts,
    /// subscripts, overbars) is left to the applications.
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

impl FromStr for OperationDescription {
    type Err = Error;

    /// Reads a Seitz symbol as [`Display`](fmt::Display) writes it.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, also for a symbol that describes no point operation
    /// (a sense for n = 2, no axis for a rotation).
    fn from_str(text: &str) -> Result<Self> {
        let error = || Error::Parse {
            input: text.to_string(),
            expected: "a Seitz symbol such as 1, -1', 2_001, m_1-10, 3+_111 or -4-_001".into(),
        };
        let (head, axis) = match text.split_once('_') {
            Some((head, axis)) => (
                head,
                Some(format!("[{axis}]").parse::<Uvw>().map_err(|_| error())?),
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
        let valid = (sense.is_some() == (n >= 3))
            && (axis.is_some()
                == !matches!(kind, OperationKind::Identity | OperationKind::Inversion))
            && axis.is_none_or(|a| a.0 != [0, 0, 0]);
        if !valid {
            return Err(error());
        }
        Ok(Self {
            kind,
            n,
            axis,
            sense,
            reverses_time,
        })
    }
}

/// One position of the full Hermann–Mauguin symbol of a setting: its symmetry directions with the
/// elements along each.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct SymmetryPosition {
    /// The 1-based position in the full symbol.
    pub position: usize,
    /// The entry of the full symbol at the position, with the primes of time reversal (`4'/m`); none
    /// where the full symbol leaves the position out (the `4` of `4`, the last `1` of `2 3`).
    pub symbol: Option<&'static str>,
    /// The directions of the position (ITA 2016 Table 2.1.3.1, p. 151; for rhombohedral axes
    /// `[111]` and `[1-10]`, `[01-1]`, `[-101]`), in printed order and with printed signs.
    pub directions: Vec<DirectionElements>,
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

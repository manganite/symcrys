//! Shubnikov symbols of point groups of types I and III (ITC Vol. D Table 1.5.2.3).

use crate::error::Result;
use crate::linalg::{Vec3, dot};
use crate::operations::RawCartesianOperation;
use crate::point_groups::rotations::{parallel, rotation_axis, rotation_part};
use crate::tolerances::AXIS_EPSILON;

#[derive(Debug, Clone, Copy)]
struct ShubElement {
    proper: bool,
    n: u8,
    axis: Option<Vec3>,
    time_reversal: bool,
}

fn perpendicular(a: Vec3, b: Vec3) -> bool {
    dot(a, b).abs() < AXIS_EPSILON
}

fn mark(role: &[&ShubElement]) -> &'static str {
    if !role.is_empty() && role.iter().all(|e| e.time_reversal) {
        "_"
    } else {
        ""
    }
}

fn cubic_shubnikov(
    all: &[ShubElement],
    threefold: &[&ShubElement],
    inversion: &[&ShubElement],
) -> String {
    let along = |n: u8, proper: bool| -> Vec<&ShubElement> {
        all.iter()
            .filter(|e| e.proper == proper && e.n == n)
            .collect()
    };
    let a = if inversion.is_empty() {
        format!("{}3", mark(threefold))
    } else {
        let imp3 = along(3, false);
        format!("{}-6", mark(&imp3))
    };
    let four = along(4, true);
    let roto = along(4, false);
    let b = if !four.is_empty() {
        format!("{}4", mark(&four))
    } else if !roto.is_empty() {
        format!("{}-4", mark(&roto))
    } else {
        let two = along(2, true);
        format!("{}2", mark(&two))
    };
    format!("{a}/{b}")
}

fn axial_shubnikov(all: &[ShubElement], inversion: &[&ShubElement]) -> String {
    let top = all.iter().map(|e| e.n).max().unwrap_or(1);
    let candidates: Vec<&ShubElement> = all
        .iter()
        .filter(|e| e.n == top && e.axis.is_some())
        .collect();
    let preferred = candidates
        .iter()
        .copied()
        .find(|e| e.proper && !e.time_reversal)
        .or_else(|| candidates.iter().copied().find(|e| e.proper))
        .unwrap_or(candidates[0]);
    let c = preferred.axis.expect("candidate has axis");

    let about = |proper: bool, n: u8| -> Vec<&ShubElement> {
        all.iter()
            .filter(|e| e.proper == proper && e.n == n && e.axis.is_some_and(|a| parallel(a, c)))
            .collect()
    };
    let horizontal_mirror: Vec<&ShubElement> = all
        .iter()
        .filter(|e| !e.proper && e.n == 2 && e.axis.is_some_and(|a| parallel(a, c)))
        .collect();
    let vertical_mirrors: Vec<&ShubElement> = all
        .iter()
        .filter(|e| !e.proper && e.n == 2 && e.axis.is_some_and(|a| perpendicular(a, c)))
        .collect();
    let horizontal_twofold: Vec<&ShubElement> = all
        .iter()
        .filter(|e| e.proper && e.n == 2 && e.axis.is_some_and(|a| perpendicular(a, c)))
        .collect();
    let n_rotation = all
        .iter()
        .filter(|e| e.proper && e.axis.is_some_and(|a| parallel(a, c)))
        .map(|e| e.n)
        .max()
        .unwrap_or(1);

    let main = if n_rotation == 3 && !about(false, 6).is_empty() {
        format!("{}3", mark(&about(true, 3)))
    } else if n_rotation == 3 && !inversion.is_empty() {
        format!("{}-6", mark(&about(false, 3)))
    } else if n_rotation == 2 && !about(false, 4).is_empty() {
        format!("{}-4", mark(&about(false, 4)))
    } else {
        format!("{}{n_rotation}", mark(&about(true, n_rotation)))
    };

    let vertical = if vertical_mirrors.is_empty() {
        String::new()
    } else {
        format!("{}m", mark(&vertical_mirrors))
    };
    let normal = if horizontal_mirror.is_empty() {
        String::new()
    } else {
        format!("{}m", mark(&horizontal_mirror))
    };

    if !normal.is_empty() && !vertical.is_empty() {
        format!("{vertical}.{main}:{normal}")
    } else if !normal.is_empty() {
        format!("{main}:{normal}")
    } else if !vertical.is_empty() {
        format!("{main}.{vertical}")
    } else if !horizontal_twofold.is_empty() {
        format!("{main}:{}2", mark(&horizontal_twofold))
    } else {
        main
    }
}

/// Computes the ASCII-encoded Shubnikov symbol (`_` for time-reversal underline, `-` for overbar,
/// `.` for centred dot) for operations of a type I or type III group.
pub(crate) fn shubnikov_symbol(operations: &[RawCartesianOperation]) -> Result<String> {
    let mut all = Vec::with_capacity(operations.len());
    for &op in operations {
        let (proper, r, n) = rotation_part(op.cartesian)?;
        let axis = (n > 1).then(|| rotation_axis(r, n));
        all.push(ShubElement {
            proper,
            n,
            axis,
            time_reversal: op.time_reversal,
        });
    }

    let rotations: Vec<&ShubElement> = all.iter().filter(|e| e.proper && e.n > 1).collect();
    let threefold: Vec<&ShubElement> = rotations.iter().copied().filter(|e| e.n == 3).collect();
    let mut threefold_axes: Vec<Vec3> = Vec::new();
    for e in &threefold {
        let ax = e.axis.expect("n=3 has axis");
        if !threefold_axes.iter().any(|&a| parallel(a, ax)) {
            threefold_axes.push(ax);
        }
    }
    let inversion: Vec<&ShubElement> = all.iter().filter(|e| !e.proper && e.n == 1).collect();

    if threefold_axes.len() == 4 {
        return Ok(cubic_shubnikov(&all, &threefold, &inversion));
    }

    if rotations.is_empty() {
        if !inversion.is_empty() {
            return Ok(format!("{}-2", mark(&inversion)));
        }
        let mirrors: Vec<&ShubElement> = all.iter().filter(|e| !e.proper && e.n == 2).collect();
        return Ok(if mirrors.is_empty() {
            "1".to_string()
        } else {
            format!("{}m", mark(&mirrors))
        });
    }

    Ok(axial_shubnikov(&all, &inversion))
}

/// Converts internal Shubnikov ASCII encoding into Unicode combining characters (`\u{0332}`, `\u{0305}`, `·`).
#[must_use]
pub(crate) fn format_shubnikov_unicode(ascii: &str) -> String {
    const LOW_LINE: char = '\u{0332}';
    const OVERBAR: char = '\u{0305}';
    let mut out = String::new();
    let mut underline = false;
    let mut overbar = false;
    for c in ascii.chars() {
        match c {
            '_' => underline = true,
            '-' => overbar = true,
            '.' => out.push('·'),
            ':' | '/' => out.push(c),
            _ => {
                out.push(c);
                if underline {
                    out.push(LOW_LINE);
                }
                if overbar {
                    out.push(OVERBAR);
                }
                underline = false;
                overbar = false;
            }
        }
    }
    out
}

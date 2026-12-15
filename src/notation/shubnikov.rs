//! The Shubnikov symbols of the point groups of three dimensions, written from the elements of
//! their operations (ITC Vol. D Table 1.5.2.3, pp. 111–112).

use crate::analysis::elements::Element;

/// The Shubnikov symbol of a group of type I or III: a cubic group is its threefold axes (`3`, or
/// `6̅` for 3̄), `/`, and the element along the cube axes (`4`, `4̅` or `2`); any other group its
/// main axis, the axis of the highest order of a proper part (of several, that of a rotation
/// without time reversal, else of a rotation): `n`, `4̅` for 4̄, `6̅` for 3̄, `3` with `:m` for 6̄,
/// `2̅` for 1̄, `m` for one reflection; with `m·n:m` for mirrors normal to and containing the
/// axis, `n:m` for the first only, `n·m` for the second only, `n:2` for twofold axes normal to it.
/// An element is underlined where every operation of its role is combined with time reversal.
pub(crate) fn shubnikov<const N: usize>(elements: &[Element<N>]) -> String {
    let of = |proper: bool, n: u8| -> Vec<&Element<N>> {
        elements
            .iter()
            .filter(|e| e.proper() == proper && e.order() == n)
            .collect()
    };
    let inversion = of(false, 1);
    let mut threefold_axes: Vec<[i64; N]> = Vec::new();
    for e in of(true, 3) {
        let a = e.axis().expect("a threefold rotation has an axis");
        if !threefold_axes.contains(&a) {
            threefold_axes.push(a);
        }
    }
    let ascii = if threefold_axes.len() == 4 {
        let a = if inversion.is_empty() {
            format!("{}3", mark(&of(true, 3)))
        } else {
            format!("{}-6", mark(&of(false, 3)))
        };
        let b = if !of(true, 4).is_empty() {
            format!("{}4", mark(&of(true, 4)))
        } else if !of(false, 4).is_empty() {
            format!("{}-4", mark(&of(false, 4)))
        } else {
            format!("{}2", mark(&of(true, 2)))
        };
        format!("{a}/{b}")
    } else if !elements.iter().any(|e| e.proper() && e.order() > 1) {
        if !inversion.is_empty() {
            format!("{}-2", mark(&inversion))
        } else if of(false, 2).is_empty() {
            "1".to_string()
        } else {
            format!("{}m", mark(&of(false, 2)))
        }
    } else {
        axial(elements, &inversion)
    };
    unicode(&ascii)
}

/// The underline of a role: where every operation of it is combined with time reversal.
fn mark<const N: usize>(role: &[&Element<N>]) -> &'static str {
    if !role.is_empty() && role.iter().all(|e| e.reversed) {
        "_"
    } else {
        ""
    }
}

/// The Shubnikov symbol of a group with one main axis, in the ASCII form of [`unicode`].
fn axial<const N: usize>(elements: &[Element<N>], inversion: &[&Element<N>]) -> String {
    let top = elements.iter().map(Element::order).max().unwrap_or(1);
    let candidates: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| e.order() == top && e.axis().is_some())
        .collect();
    let main = candidates
        .iter()
        .copied()
        .find(|e| e.proper() && !e.reversed)
        .or_else(|| candidates.iter().copied().find(|e| e.proper()))
        .unwrap_or(candidates[0]);
    let c = main.axis().expect("a candidate has an axis");
    let about = |proper: bool, n: u8| -> Vec<&Element<N>> {
        elements
            .iter()
            .filter(|e| e.proper() == proper && e.order() == n && e.axis() == Some(c))
            .collect()
    };
    let horizontal_mirror = about(false, 2);
    let vertical_mirrors: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| !e.proper() && e.is_normal_to(c))
        .collect();
    let horizontal_twofold: Vec<&Element<N>> = elements
        .iter()
        .filter(|e| e.proper() && e.is_normal_to(c))
        .collect();
    let n = elements
        .iter()
        .filter(|e| e.proper() && e.axis() == Some(c))
        .map(Element::order)
        .max()
        .unwrap_or(1);
    let axis = if n == 3 && !about(false, 6).is_empty() {
        format!("{}3", mark(&about(true, 3)))
    } else if n == 3 && !inversion.is_empty() {
        format!("{}-6", mark(&about(false, 3)))
    } else if n == 2 && !about(false, 4).is_empty() {
        format!("{}-4", mark(&about(false, 4)))
    } else {
        format!("{}{n}", mark(&about(true, n)))
    };
    let vertical = (!vertical_mirrors.is_empty()).then(|| format!("{}m", mark(&vertical_mirrors)));
    let horizontal =
        (!horizontal_mirror.is_empty()).then(|| format!("{}m", mark(&horizontal_mirror)));
    match (vertical, horizontal) {
        (Some(v), Some(h)) => format!("{v}.{axis}:{h}"),
        (None, Some(h)) => format!("{axis}:{h}"),
        (Some(v), None) => format!("{axis}.{v}"),
        (None, None) if !horizontal_twofold.is_empty() => {
            format!("{axis}:{}2", mark(&horizontal_twofold))
        }
        (None, None) => axis,
    }
}

/// A Shubnikov symbol written in ASCII (`_` before an underlined character, `-` before one with an
/// overbar, `.` for the centred dot) in the characters print uses, the low line before the
/// overbar, Unicode's canonical order.
fn unicode(ascii: &str) -> String {
    const LOW_LINE: char = '\u{0332}';
    const OVERBAR: char = '\u{0305}';
    let mut out = String::new();
    let (mut underline, mut overbar) = (false, false);
    for c in ascii.chars() {
        match c {
            '_' => underline = true,
            '-' => overbar = true,
            '.' => out.push('·'),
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

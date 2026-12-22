//! The parameters of a cell and the restrictions a point group puts on them (ITA 2016 Table
//! 2.1.1.1, p. 143).

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result, one_of};
use crate::math::Matrix;
use crate::notation::names::{find_name, not_read};

/// A parameter of a cell: an edge length or an angle, in the order of ITA 2016 Table 2.1.1.1
/// (p. 143). Its text form is ITA's symbol: `a`, `b`, `c`, `α`, `β`, `γ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CellParameter {
    /// The length of a.
    A,
    /// The length of b.
    B,
    /// The length of c.
    C,
    /// The angle α between b and c.
    Alpha,
    /// The angle β between a and c.
    Beta,
    /// The angle γ between a and b.
    Gamma,
}

/// An angle of a cell, in the order of ITA 2016 Table 2.1.1.1 (p. 143). Its text form is ITA's
/// symbol: `α`, `β`, `γ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub enum CellAngle {
    /// The angle α between b and c.
    Alpha,
    /// The angle β between a and c.
    Beta,
    /// The angle γ between a and b.
    Gamma,
}

impl From<CellAngle> for CellParameter {
    fn from(angle: CellAngle) -> Self {
        Self::from_angle(angle)
    }
}

/// The restrictions on the parameters of the conventional cell of a point group in a setting, as
/// ITA 2016 Table 2.1.1.1 (p. 143) gives them for the conventional coordinate system of the
/// setting (hexagonal or rhombohedral axes for a trigonal class): the parameters to be
/// determined, the parameters that are equal, the angles the group fixes, and the angles
/// conventionally taken non-acute. Each list is in the order of [`CellParameter`] and
/// [`CellAngle`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[must_use]
pub struct CellRestrictions {
    /// The parameters to be determined: those of the cell that the others do not give (`a` for
    /// the square system, where b = a and γ = 90°).
    pub parameters: Vec<CellParameter>,
    /// The sets of parameters that are equal (`[[A, B]]` for the square system).
    pub equal_parameters: Vec<Vec<CellParameter>>,
    /// The angles the group fixes, with their values in degrees (`[(Gamma, 120.0)]` for the
    /// hexagonal system of the plane).
    pub fixed_angles: Vec<(CellAngle, f64)>,
    /// The angles to be determined that are conventionally taken non-acute, at least 90° (`γ` of
    /// the oblique system of the plane).
    pub non_acute_angles: Vec<CellAngle>,
}

impl CellParameter {
    /// The six parameters, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which `Ord` follows.
    ///
    /// ```
    /// use symcrys::lattices::CellParameter;
    ///
    /// assert_eq!(CellParameter::ALL.len(), 6);
    /// assert_eq!(CellParameter::ALL[0], CellParameter::A);
    /// ```
    pub const ALL: [Self; 6] = [
        Self::A,
        Self::B,
        Self::C,
        Self::Alpha,
        Self::Beta,
        Self::Gamma,
    ];

    /// ITA's symbol: `a`, `b`, `c`, `α`, `β`, `γ`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::Alpha => "α",
            Self::Beta => "β",
            Self::Gamma => "γ",
        }
    }

    /// The parameter that is the angle.
    const fn from_angle(angle: CellAngle) -> Self {
        match angle {
            CellAngle::Alpha => Self::Alpha,
            CellAngle::Beta => Self::Beta,
            CellAngle::Gamma => Self::Gamma,
        }
    }
}

impl CellAngle {
    /// The three angles, in the order of ITA 2016 Table 2.1.1.1 (p. 143), which `Ord` follows.
    ///
    /// ```
    /// use symcrys::lattices::CellAngle;
    ///
    /// assert_eq!(CellAngle::ALL.len(), 3);
    /// assert_eq!(CellAngle::ALL[0], CellAngle::Alpha);
    /// ```
    pub const ALL: [Self; 3] = [Self::Alpha, Self::Beta, Self::Gamma];

    /// ITA's symbol: `α`, `β`, `γ`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        CellParameter::from_angle(self).symbol()
    }

    /// The name of its letter: `alpha`, `beta`, `gamma`.
    const fn letter(self) -> &'static str {
        match self {
            Self::Alpha => "alpha",
            Self::Beta => "beta",
            Self::Gamma => "gamma",
        }
    }
}

impl fmt::Display for CellParameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl fmt::Display for CellAngle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl FromStr for CellParameter {
    type Err = Error;

    /// Reads the symbol as [`Display`](fmt::Display) writes it, `a`, `b`, `c`, `α`, `β` or `γ`, and
    /// an angle also by the name of its letter, `alpha`, `beta` or `gamma`, in any case and with any
    /// white space around it.
    ///
    /// ```
    /// use symcrys::lattices::CellParameter;
    ///
    /// assert_eq!("a".parse::<CellParameter>()?, CellParameter::A);
    /// assert_eq!("β".parse::<CellParameter>()?, CellParameter::Beta);
    /// assert_eq!("Gamma".parse::<CellParameter>()?, CellParameter::Gamma);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CellParameter::from_str", || {
            read_parameter(
                text,
                &Self::ALL,
                &CellAngle::ALL.map(|angle| (angle.letter(), Self::from_angle(angle))),
                "a cell parameter",
            )
        })
    }
}

impl FromStr for CellAngle {
    type Err = Error;

    /// Reads the symbol as [`Display`](fmt::Display) writes it, `α`, `β` or `γ`, and the name of its
    /// letter, `alpha`, `beta` or `gamma`, in any case and with any white space around it.
    ///
    /// ```
    /// use symcrys::lattices::CellAngle;
    ///
    /// assert_eq!("α".parse::<CellAngle>()?, CellAngle::Alpha);
    /// assert_eq!("Gamma".parse::<CellAngle>()?, CellAngle::Gamma);
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text.
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("CellAngle::from_str", || {
            read_parameter(
                text,
                &Self::ALL,
                &Self::ALL.map(|angle| (angle.letter(), angle)),
                "an angle of a cell",
            )
        })
    }
}

/// The member of `all` that `text` names, an angle also by the name of its letter in `letters`.
/// The error lists these names beside the symbols, `α (alpha)`, since a keyboard may lack the
/// symbols.
fn read_parameter<T: Copy + PartialEq + fmt::Display>(
    text: &str,
    all: &[T],
    letters: &[(&str, T)],
    what: &str,
) -> Result<T> {
    find_name(text, all, letters.iter().copied()).ok_or_else(|| {
        let listed = all.iter().map(|&parameter| {
            match letters.iter().find(|&&(_, angle)| angle == parameter) {
                Some((letter, _)) => format!("{parameter} ({letter})"),
                None => parameter.to_string(),
            }
        });
        not_read(text, one_of(what, listed))
    })
}

/// The edge length of the basis vector `i` (0 for a), for the dimensions up to 3.
const fn length(i: usize) -> CellParameter {
    match i {
        0 => CellParameter::A,
        1 => CellParameter::B,
        _ => CellParameter::C,
    }
}

/// The angle between the basis vectors `i < j`: α between b and c, β between a and c, γ between
/// a and b (the angle of the plane), for the dimensions up to 3.
const fn angle_between(i: usize, j: usize) -> CellAngle {
    match (i, j) {
        (1, 2) => CellAngle::Alpha,
        (0, 2) => CellAngle::Beta,
        _ => CellAngle::Gamma,
    }
}

/// The sum Σ Wᵀ·E·W of a form E over a group: a form that every W of the group keeps (Wᵀ·G·W = G),
/// the average of E over the group times its order. With the transposes Wᵀ of the operations, the
/// form Σ W·E·Wᵀ of the faces (h ↦ h·W).
///
/// # Errors
///
/// [`Error::Overflow`] where a product or the sum does not fit.
pub(crate) fn invariant_sum<'a, const N: usize>(
    group: impl IntoIterator<Item = &'a Matrix<i64, N>>,
    e: &Matrix<i64, N>,
) -> Result<Matrix<i64, N>> {
    let overflow = || Error::Overflow {
        operation: "the sum of a form over a group",
    };
    group
        .into_iter()
        .try_fold(Matrix::zero(), |sum: Matrix<i64, N>, w| {
            let term = w.transpose().checked_mul(e)?.checked_mul(w)?;
            let mut out = [[0; N]; N];
            for (i, row) in out.iter_mut().enumerate() {
                for (j, x) in row.iter_mut().enumerate() {
                    *x = sum.rows()[i][j]
                        .checked_add(term.rows()[i][j])
                        .ok_or_else(overflow)?;
                }
            }
            Ok(Matrix::new(out))
        })
}

/// The restrictions on the conventional cell of a point group in a setting, the matrices W of its
/// operations (ITA 2016 Table 2.1.1.1, p. 143, in one, two and three dimensions).
///
/// The metric tensors G that every W keeps (`WᵀGW = G`) form a linear space, the same as for the
/// holohedry of the group in the setting: the point symmetry of a lattice whose metric is a
/// general one of the space contains the group and keeps that metric, so its invariant metrics
/// contain the general one and with it the whole space. The sums `Σ WᵀEW` over the group, for the
/// symmetric matrices E with one entry or one symmetric pair of entries 1, span it. What is read
/// off is a property of the space, not of the spanning set:
///
/// - two edges are equal where gᵢᵢ = gⱼⱼ throughout the space;
/// - an angle is fixed where cos = gᵢⱼ/√(gᵢᵢgⱼⱼ) is the same throughout: gᵢⱼ = 0 (90°), or the
///   two edges equal and gᵢⱼ = c·gᵢᵢ with one c (c = ∓1/2: 120° or 60°);
/// - two angles that are not fixed are equal where their four edges are equal and their entries
///   gᵢⱼ equal throughout (α = β = γ of rhombohedral axes).
///
/// The parameters to be determined are the first of each set of equal ones and those no
/// restriction gives. Convention data (ITA 2016 Table 2.1.1.1, footnote §): the angle to be
/// determined is taken non-acute where it is the only angle to be determined, γ of the oblique
/// system and the angle of the unique axis of the monoclinic system; the three angles of the
/// triclinic system and α of rhombohedral axes are not.
///
/// # Panics
///
/// Where the operations do not form a crystallographic point group, so that a sum overflows or a
/// fixed cosine is not 0 or ±1/2: a fault of the crate's data.
pub(crate) fn restrictions_of<'a, const N: usize>(
    linear_parts: impl IntoIterator<Item = &'a Matrix<i64, N>>,
) -> CellRestrictions {
    const DATA: &str = "the operations of a setting form a crystallographic point group";
    let ws: Vec<&Matrix<i64, N>> = linear_parts.into_iter().collect();
    let mut space: Vec<Matrix<i64, N>> = Vec::new();
    for k in 0..N {
        for l in k..N {
            let e = Matrix::new(std::array::from_fn(|i| {
                std::array::from_fn(|j| i64::from((i, j) == (k, l) || (i, j) == (l, k)))
            }));
            space.push(invariant_sum(ws.iter().copied(), &e).expect(DATA));
        }
    }
    let throughout = |holds: &dyn Fn(&Matrix<i64, N>) -> bool| space.iter().all(holds);
    let g = |m: &Matrix<i64, N>, i: usize, j: usize| i128::from(m.rows()[i][j]);

    // The edges, each with the first edge equal to it.
    let first_equal: Vec<usize> = (0..N)
        .map(|i| {
            (0..i)
                .find(|&j| throughout(&|m| g(m, i, i) == g(m, j, j)))
                .unwrap_or(i)
        })
        .collect();
    let equal_edges = |i: usize, j: usize| first_equal[i] == first_equal[j];

    // The angles in the order of `CellAngle`, each fixed to a value or free.
    let mut angles: Vec<(CellAngle, usize, usize)> = (0..N)
        .flat_map(|i| (i + 1..N).map(move |j| (angle_between(i, j), i, j)))
        .collect();
    angles.sort_by_key(|&(angle, ..)| angle);
    let mut fixed_angles = Vec::new();
    let mut free = Vec::new();
    for &(angle, i, j) in &angles {
        if throughout(&|m| g(m, i, j) == 0) {
            fixed_angles.push((angle, 90.0));
            continue;
        }
        let ratio = space
            .iter()
            .find(|m| g(m, i, i) != 0)
            .map(|m| (g(m, i, j), g(m, i, i)))
            .expect(DATA);
        if equal_edges(i, j) && throughout(&|m| g(m, i, j) * ratio.1 == g(m, i, i) * ratio.0) {
            fixed_angles.push((angle, angle_of_cosine(ratio.0, ratio.1)));
        } else {
            free.push((angle, i, j));
        }
    }
    let same_angle = |(_, i, j): (CellAngle, usize, usize),
                      (_, k, l): (CellAngle, usize, usize)| {
        [j, k, l].iter().all(|&n| equal_edges(i, n)) && throughout(&|m| g(m, i, j) == g(m, k, l))
    };
    let first_angle: Vec<usize> = (0..free.len())
        .map(|a| (0..a).find(|&b| same_angle(free[a], free[b])).unwrap_or(a))
        .collect();

    let mut parameters: Vec<CellParameter> = (0..N)
        .filter(|&i| first_equal[i] == i)
        .map(length)
        .collect();
    parameters.extend(
        (0..free.len())
            .filter(|&a| first_angle[a] == a)
            .map(|a| CellParameter::from(free[a].0)),
    );
    let mut equal: Vec<Vec<CellParameter>> = (0..N)
        .filter(|&i| first_equal[i] == i)
        .map(|i| {
            (i..N)
                .filter(|&j| first_equal[j] == i)
                .map(length)
                .collect()
        })
        .collect();
    equal.extend((0..free.len()).filter(|&a| first_angle[a] == a).map(|a| {
        (a..free.len())
            .filter(|&b| first_angle[b] == a)
            .map(|b| CellParameter::from(free[b].0))
            .collect()
    }));
    equal.retain(|set: &Vec<CellParameter>| set.len() > 1);
    let non_acute_angles = match free[..] {
        [(angle, ..)] => vec![angle],
        _ => Vec::new(),
    };
    CellRestrictions {
        parameters,
        equal_parameters: equal,
        fixed_angles,
        non_acute_angles,
    }
}

/// The angle in degrees whose cosine is `numer/denom`, exactly.
///
/// # Panics
///
/// Where the cosine is not 0 or ±1/2, the cosines a crystallographic point group fixes: a fault of
/// the crate's data.
fn angle_of_cosine(numer: i128, denom: i128) -> f64 {
    if numer == 0 {
        90.0
    } else if 2 * numer == -denom {
        120.0
    } else if 2 * numer == denom {
        60.0
    } else {
        unreachable!(
            "a crystallographic point group fixes a cosine to 0 or ±1/2, not {numer}/{denom}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{CellAngle, CellParameter};
    use crate::error::Error;

    const PARAMETERS: [CellParameter; 6] = [
        CellParameter::A,
        CellParameter::B,
        CellParameter::C,
        CellParameter::Alpha,
        CellParameter::Beta,
        CellParameter::Gamma,
    ];
    const ANGLES: [CellAngle; 3] = [CellAngle::Alpha, CellAngle::Beta, CellAngle::Gamma];

    #[test]
    fn a_cell_of_one_dimension_has_its_length_to_be_determined_and_nothing_else() {
        for w in [1, -1] {
            let r = super::restrictions_of([&crate::math::Matrix::new([[w]])]);
            assert_eq!(r.parameters, [CellParameter::A]);
            assert!(
                r.equal_parameters.is_empty()
                    && r.fixed_angles.is_empty()
                    && r.non_acute_angles.is_empty()
            );
        }
    }

    #[test]
    fn every_parameter_is_written_as_ita_writes_it_and_read_back() {
        let written: Vec<String> = PARAMETERS.iter().map(ToString::to_string).collect();
        assert_eq!(written, ["a", "b", "c", "α", "β", "γ"]);
        for p in PARAMETERS {
            assert_eq!(p.to_string().parse::<CellParameter>().unwrap(), p);
            assert_eq!(format!(" {p} ").parse::<CellParameter>().unwrap(), p);
        }
        for a in ANGLES {
            assert_eq!(a.to_string(), CellParameter::from(a).to_string());
            assert_eq!(a.to_string().parse::<CellAngle>().unwrap(), a);
        }
    }

    #[test]
    fn an_angle_is_read_by_its_name_too() {
        for (name, a) in [
            ("alpha", 0),
            ("beta", 1),
            ("gamma", 2),
            ("Gamma", 2),
            ("Γ", 2),
        ] {
            assert_eq!(name.parse::<CellAngle>().unwrap(), ANGLES[a]);
            assert_eq!(
                name.parse::<CellParameter>().unwrap(),
                CellParameter::from(ANGLES[a])
            );
        }
    }

    #[test]
    fn other_texts_are_refused() {
        for text in ["", "-a", "d", "alpha-", "δ", "a b", "aa", "ab"] {
            assert!(
                matches!(text.parse::<CellParameter>(), Err(Error::Parse { input, .. }) if input == text),
                "{text:?}"
            );
        }
        for text in ["a", "c", "", "-γ", "delta"] {
            assert!(
                matches!(text.parse::<CellAngle>(), Err(Error::Parse { input, .. }) if input == text),
                "{text:?}"
            );
        }
    }
}

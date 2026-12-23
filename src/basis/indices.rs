//! Miller and Bravais–Miller indices, the zone law, and symbolic Miller indices.
//!
//! Faces (hkl) and directions `[uvw]` are integer triples; for hexagonal axes a face has the four
//! indices (hkil) with i = −(h + k) and a direction the four `[uvtw]` with u′ = (2u − v)/3,
//! v′ = (2v − u)/3, t = −(u′ + v′), w′ = w, scaled to the smallest integers (Frank,
//! _Acta Cryst._ **18**, 862 (1965), Eqs. (19)–(22), p. 864). Every value is computed exactly,
//! with intermediate values in `i128`; an index of magnitude 2⁶³ (`i64::MIN`) is never returned
//! and is refused as input where it is used, except by `reduced`, which divides it by the
//! greatest common divisor first; a result that does not fit is [`Error::Overflow`].

use std::fmt;
use std::str::FromStr;

use super::linear_forms::{FormLetters, FormRefusal, TermOrder, read_form, write_form};
use crate::error::{Error, Result};
use crate::math::integer::{cross_i128, fit_i64, reduce_i128};
use crate::math::matrix::assert_small;

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "Miller indices";

/// The letters of the Miller indices, in their order: those of a dimension N are the first N.
const INDEX_LETTERS: &str = "hkl";

/// The letter of the third Bravais–Miller index of hexagonal axes, i = −(h + k), where there are
/// h and k (Frank, _Acta Cryst._ **18**, 862 (1965), Eq. (22), p. 864).
const BRAVAIS_MILLER_LETTER: char = 'i';

/// A lattice direction `[uvw]`, by the coefficients of a vector in the basis a, b, c; in the plane
/// `[uv]`, on a line `[u]`.
///
/// On hexagonal axes it has three indices too; [`to_uvtw`](Uvw::to_uvtw) gives the four. The
/// indices are kept as they are given, also with a common divisor: `[220]` and `[110]` are
/// different values, and [`reduced`](Uvw::reduced) gives the coprime ones. `[000]` is a value, but
/// a question that needs a direction refuses it.
// The coefficients of a vector in the basis of a lattice, and below those of a normal in the
// reciprocal basis: ITA 2016 § 1.3.2, p. 23.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub struct Uvw<const N: usize>(pub [i64; N]);

/// A face (hkl), by its Miller indices, the coefficients of its normal in the reciprocal basis a*,
/// b*, c*; in the plane an edge (hk), on a line (h).
///
/// On hexagonal axes it has three indices too; [`to_hkil`](Hkl::to_hkil) gives the four. The
/// indices are kept as they are given, also with a common divisor: (220) and (110) are different
/// values, and [`reduced`](Hkl::reduced) gives the coprime ones. (000) is a value, but a question
/// that needs a face refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub struct Hkl<const N: usize>(pub [i64; N]);

/// The indices in the plain spelling of the crate: digits side by side with a minus sign for the
/// overbar (`110`, `1-10`), separated by commas where an index has more than one digit
/// (`10,-1,0`), so that the text reads back unambiguously.
fn write_indices<const N: usize>(f: &mut fmt::Formatter<'_>, v: [i64; N]) -> fmt::Result {
    if v.iter().all(|x| x.unsigned_abs() < 10) {
        v.iter().try_for_each(|x| write!(f, "{x}"))
    } else {
        for (i, x) in v.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            write!(f, "{x}")?;
        }
        Ok(())
    }
}

impl<const N: usize> fmt::Display for Uvw<N> {
    /// Writes `[1-10]`, a minus sign for the overbar, with commas where an index has more than one
    /// digit, `[10,-1,0]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        write_indices(f, self.0)?;
        f.write_str("]")
    }
}

impl<const N: usize> fmt::Display for Hkl<N> {
    /// Writes `(1-10)`, a minus sign for the overbar, with commas where an index has more than one
    /// digit, `(10,-1,0)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        write_indices(f, self.0)?;
        f.write_str(")")
    }
}

/// What a reading of `N` indices, one `what` per axis, in the brackets `open` … `close` expects,
/// with examples of the dimension: the first N of 1, −1, 0, 0, … written side by side and of 10,
/// −1, 0, 0, … separated by commas.
fn expected_brackets<const N: usize>(what: &str, open: char, close: char) -> String {
    let example = |first: i64| -> Vec<String> {
        (0..N)
            .map(|j| match j {
                0 => first,
                1 => -1,
                _ => 0,
            })
            .map(|x| x.to_string())
            .collect()
    };
    format!(
        "{what} per axis ({N} in all) in {open}{close}, such as {open}{}{close} or \
         {open}{}{close}",
        example(1).concat(),
        example(10).join(",")
    )
}

/// Why a text is no indices in brackets.
pub(crate) enum IndexRefusal {
    /// Not indices as they are written.
    Malformed,
    /// A single index of several digits that begins with 0, the text of `count` indices of one
    /// digit each.
    LeadingZero {
        /// The digits as given.
        digits: String,
        /// Their number.
        count: usize,
    },
    /// An index 0 with a sign.
    SignedZero,
}

impl IndexRefusal {
    /// The error of the refusal of `input` in `operation`: [`Error::Parse`] with what the text
    /// should have been and, where the refusal says more, what is wrong with it.
    pub(crate) fn into_error(
        self,
        operation: &'static str,
        input: &str,
        expected: impl FnOnce() -> String,
    ) -> Error {
        let expected = expected();
        Error::Parse {
            operation,
            input: input.to_string(),
            expected: match self {
                Self::Malformed => expected,
                Self::LeadingZero { digits, count } => format!(
                    "{expected}; an index of several digits does not begin with 0, and {digits} \
                     are {count} indices of one digit each"
                ),
                Self::SignedZero => format!("{expected}; an index 0 has no sign: write 0"),
            }
            .into(),
        }
    }
}

/// The `N` indices inside the brackets `open` … `close`, as `Display` writes them: digits side by
/// side with a minus sign before a negative one, integers separated by commas, or a single index
/// of several digits; spaces allowed. A single index of several digits does not begin with 0, and
/// an index 0 has no sign, so that a text is read as no other value than the one it is written
/// from.
pub(crate) fn read_bracketed<const N: usize>(
    text: &str,
    open: char,
    close: char,
) -> std::result::Result<[i64; N], IndexRefusal> {
    let malformed = || IndexRefusal::Malformed;
    let inner = text
        .trim()
        .strip_prefix(open)
        .and_then(|t| t.strip_suffix(close))
        .ok_or_else(malformed)?;
    let values: Vec<i64> = if inner.contains(',') {
        inner
            .split(',')
            .map(|x| {
                let x = x.trim();
                let value = x.parse::<i64>().map_err(|_| malformed())?;
                if value == 0 && x.starts_with(['+', '-']) {
                    return Err(IndexRefusal::SignedZero);
                }
                Ok(value)
            })
            .collect::<std::result::Result<_, _>>()?
    } else {
        let mut values = Vec::new();
        let mut negative = false;
        for c in inner.chars().filter(|c| !c.is_whitespace()) {
            match (c, c.to_digit(10)) {
                ('-', _) if !negative => negative = true,
                (_, Some(0)) if negative => return Err(IndexRefusal::SignedZero),
                (_, Some(d)) => {
                    let d = i64::from(d);
                    values.push(if negative { -d } else { d });
                    negative = false;
                }
                _ => return Err(malformed()),
            }
        }
        if negative {
            return Err(malformed());
        }
        // Digits side by side are single indices; where they are not N of them, the text is one
        // integer, as `Display` writes a single index of several digits (`[10]` on a line).
        if values.len() == N {
            values
        } else {
            let single = inner.trim();
            // One integer is the indices of a dimension with one index only.
            let value = <[i64; N]>::try_from(vec![single.parse::<i64>().map_err(|_| malformed())?])
                .map_err(|_| malformed())?;
            // Such an index of several digits does not begin with 0, which `Display` never
            // writes: `[001]` is the text of three indices, not of the index 1.
            if single.trim_start_matches('-').starts_with('0') {
                return Err(IndexRefusal::LeadingZero {
                    digits: single.to_string(),
                    count: values.len(),
                });
            }
            value.to_vec()
        }
    };
    // An index of magnitude 2⁶³ is refused as input, as everywhere in the crate.
    if values.contains(&i64::MIN) {
        return Err(malformed());
    }
    <[i64; N]>::try_from(values).map_err(|_| malformed())
}

/// The `N` indices inside the brackets `open` … `close` ([`read_bracketed`]), refused as a text
/// that is not `expected`.
fn read_indices<const N: usize>(
    text: &str,
    open: char,
    close: char,
    expected: impl FnOnce() -> String,
) -> Result<[i64; N]> {
    read_bracketed(text, open, close)
        .map_err(|refusal| refusal.into_error(OPERATION, text, expected))
}

impl<const N: usize> FromStr for Uvw<N> {
    type Err = Error;

    /// Reads `[1-10]`, `[1 -1 0]` or `[10,-1,0]`, as many indices as the dimension: `[12]` is 1, 2
    /// in the plane and 12 on a line.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, among them an index 0 with a sign (`[-0]`, `[1,-0]`)
    /// and, on a line, an index of several digits that begins with 0 (`[001]`, a direction of
    /// space).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Uvw::from_str", || {
            read_indices(text, '[', ']', || {
                expected_brackets::<N>("one index of a lattice direction", '[', ']')
            })
            .map(Self)
        })
    }
}

impl<const N: usize> FromStr for Hkl<N> {
    type Err = Error;

    /// Reads `(1-10)`, `(1 -1 0)` or `(10,-1,0)`, as many indices as the dimension: `(12)` is 1, 2
    /// in the plane and 12 on a line.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, among them an index 0 with a sign (`(-0)`, `(1,-0)`)
    /// and, on a line, an index of several digits that begins with 0 (`(001)`, a face of space).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Hkl::from_str", || {
            read_indices(text, '(', ')', || {
                expected_brackets::<N>("one Miller index", '(', ')')
            })
            .map(Self)
        })
    }
}

fn fit(v: i128, operation: &'static str) -> Result<i64> {
    fit_i64(v).ok_or(Error::Overflow { operation })
}

/// −(a + b), exactly: the third index of hexagonal axes of the first two.
fn minus_sum(a: i64, b: i64) -> i128 {
    -(i128::from(a) + i128::from(b))
}

/// Refuses all zeros and an index of magnitude 2⁶³.
fn check<const N: usize>(v: &[i64; N], operation: &'static str) -> Result<()> {
    if v.contains(&i64::MIN) {
        return Err(Error::Overflow { operation });
    }
    if v.iter().all(|&x| x == 0) {
        return Err(Error::ZeroVector { operation });
    }
    Ok(())
}

/// Integers of `i128` divided by their greatest common divisor, as `i64`.
fn reduce_wide<const N: usize>(values: [i128; N], operation: &'static str) -> Result<[i64; N]> {
    let reduced = reduce_i128(values).ok_or(Error::ZeroVector { operation })?;
    let mut out = [0; N];
    for (o, x) in out.iter_mut().zip(reduced) {
        *o = fit(x, operation)?;
    }
    Ok(out)
}

/// The indices divided by their greatest common divisor, signs kept.
pub(crate) fn reduce_indices<const N: usize>(indices: [i64; N]) -> Result<[i64; N]> {
    reduce_wide(indices.map(i128::from), "index reduction")
}

impl<const N: usize> Uvw<N> {
    /// The direction with coprime indices, `[1-10]` for `[2-20]`: the indices divided by their
    /// greatest common divisor, their signs kept.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for all zeros; [`Error::Overflow`] where a reduced index does not fit,
    /// for `i64::MIN` alone.
    pub fn reduced(self) -> Result<Self> {
        crate::error::named("Uvw::reduced", || reduce_indices(self.0).map(Self))
    }
}

impl<const N: usize> Hkl<N> {
    /// The face with coprime indices, (1-10) for (2-20): the indices divided by their greatest
    /// common divisor, their signs kept.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for all zeros; [`Error::Overflow`] where a reduced index does not fit,
    /// for `i64::MIN` alone.
    pub fn reduced(self) -> Result<Self> {
        crate::error::named("Hkl::reduced", || reduce_indices(self.0).map(Self))
    }
}

impl Hkl<3> {
    /// The face by its four Bravais–Miller indices (hkil) of hexagonal axes, i = −(h + k).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where i does not fit, or for an index `i64::MIN`.
    pub fn to_hkil(self) -> Result<Hkil> {
        crate::error::named("Hkl::to_hkil", || {
            let operation = OPERATION;
            let [h, k, l] = self.0;
            if self.0.contains(&i64::MIN) {
                return Err(Error::Overflow { operation });
            }
            let i = fit(minus_sum(h, k), operation)?;
            Ok(Hkil([h, k, i, l]))
        })
    }

    /// The zone axis of two faces, the lattice direction `[uvw]` of the edge in which they meet, or
    /// `None` for parallel faces.
    ///
    /// It lies in both faces, hu + kv + lw = 0. Its indices are the cross product of the indices of
    /// this face and of `other`, divided by their greatest common divisor, so that the faces in the
    /// other order give the opposite direction.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for (000), which is no face; [`Error::Overflow`] where an index of the
    /// axis does not fit, or for an index `i64::MIN`.
    pub fn zone_axis(self, other: Self) -> Result<Option<Uvw<3>>> {
        crate::error::named("Hkl::zone_axis", || {
            let operation = OPERATION;
            check(&self.0, operation)?;
            check(&other.0, operation)?;
            let c = cross_i128(self.0, other.0);
            if c.iter().all(|&x| x == 0) {
                return Ok(None);
            }
            reduce_wide(c, operation).map(|z| Some(Uvw(z)))
        })
    }
}

impl Uvw<3> {
    /// The direction by its four indices `[uvtw]` of hexagonal axes, in the smallest integers:
    /// `[2u − v, 2v − u, −(u + v), 3w]` divided by their greatest common divisor.
    ///
    /// `[100]` is `[2-1-10]`, not `[10-10]`: unlike those of a face, the first, second and last of
    /// the four indices are in general not the three; for `[110]`, which is `[11-20]`, and for
    /// `[001]` they are.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for `[000]`; [`Error::Overflow`] where an index of the result does not
    /// fit, or for an index `i64::MIN`.
    pub fn to_uvtw(self) -> Result<Uvtw> {
        crate::error::named("Uvw::to_uvtw", || {
            let operation = OPERATION;
            check(&self.0, operation)?;
            let [u, v, w] = self.0.map(i128::from);
            reduce_wide([2 * u - v, 2 * v - u, -(u + v), 3 * w], operation).map(Uvtw)
        })
    }
}

/// A face of hexagonal axes by its four Bravais–Miller indices (hkil), also called Miller–Bravais
/// indices, with i = −(h + k).
///
/// Faces that a hexagonal group makes of one another have the same indices up to their order and
/// signs, such as (10-10), (01-10) and (-1100). The three indices (hkl) are the four without i.
/// (0000) is a value, but a question that needs a face refuses it.
// The Bravais–Miller indices: ITA 2016 § 2.1.3.13, p. 165, and § 3.2.1.2.3, p. 728; Frank, _Acta
// Cryst._ **18**, 862 (1965), Eqs. (21), (22), p. 864, and of a direction Eqs. (19), (20).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub struct Hkil([i64; 4]);

/// A direction of hexagonal axes by its four indices `[uvtw]`, with t = −(u + v).
///
/// They are in general not the three indices with a fourth: `[100]` is `[2-1-10]`
/// ([`Uvw::to_uvtw`]). They need not be the smallest integers; `[2-1-10]` and `[4-2-20]` are
/// different values of the same direction. `[0000]` is a value, but a question that needs a
/// direction refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[must_use]
pub struct Uvtw([i64; 4]);

/// Refuses an index of magnitude 2⁶³ and a third index that is not −(first + second).
fn four(indices: [i64; 4], operation: &'static str, reason: &'static str) -> Result<[i64; 4]> {
    if indices.contains(&i64::MIN) {
        return Err(Error::Overflow { operation });
    }
    let [a, b, c, _] = indices;
    if i128::from(c) != minus_sum(a, b) {
        return Err(Error::InvalidInput { operation, reason });
    }
    Ok(indices)
}

impl Hkil {
    /// The face of the indices h, k, i, l.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where i is not −(h + k); [`Error::Overflow`] for an index
    /// `i64::MIN`.
    pub fn new(indices: [i64; 4]) -> Result<Self> {
        crate::error::named("Hkil::new", || {
            four(
                indices,
                OPERATION,
                "the third index i is not −(h + k): pass i = −(h + k)",
            )
            .map(Self)
        })
    }

    /// The indices h, k, i, l.
    #[must_use]
    pub const fn indices(self) -> [i64; 4] {
        self.0
    }

    /// The face by its three Miller indices (hkl), which are the four without i.
    pub const fn to_hkl(self) -> Hkl<3> {
        let [h, k, _, l] = self.0;
        Hkl([h, k, l])
    }
}

impl Uvtw {
    /// The direction of the indices u, v, t, w.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where t is not −(u + v); [`Error::Overflow`] for an index
    /// `i64::MIN`.
    pub fn new(indices: [i64; 4]) -> Result<Self> {
        crate::error::named("Uvtw::new", || {
            four(
                indices,
                OPERATION,
                "the third index t is not −(u + v): pass t = −(u + v)",
            )
            .map(Self)
        })
    }

    /// The indices u, v, t, w.
    #[must_use]
    pub const fn indices(self) -> [i64; 4] {
        self.0
    }

    /// The direction by its three indices `[uvw]`, in the smallest integers: `[u − t, v − t, w]`
    /// divided by their greatest common divisor.
    ///
    /// # Errors
    ///
    /// [`Error::ZeroVector`] for `[0000]`; [`Error::Overflow`] where an index of the result does
    /// not fit.
    pub fn to_uvw(self) -> Result<Uvw<3>> {
        crate::error::named("Uvtw::to_uvw", || {
            let operation = OPERATION;
            let [u, v, t, w] = self.0.map(i128::from);
            reduce_wide([u - t, v - t, w], operation).map(Uvw)
        })
    }
}

impl fmt::Display for Hkil {
    /// Writes `(1-100)`, a minus sign for the overbar, with commas where an index has more than one
    /// digit, `(10,-10,0,0)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(")?;
        write_indices(f, self.0)?;
        f.write_str(")")
    }
}

impl fmt::Display for Uvtw {
    /// Writes `[2-1-10]`, a minus sign for the overbar, with commas where an index has more than
    /// one digit, `[20,-10,-10,0]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        write_indices(f, self.0)?;
        f.write_str("]")
    }
}

impl FromStr for Hkil {
    type Err = Error;

    /// Reads `(1-100)`, `(1 -1 0 0)` or `(10,-10,0,0)`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text; [`Error::InvalidInput`] for four indices with i not
    /// −(h + k).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Hkil::from_str", || {
            Self::new(read_indices(text, '(', ')', || {
                "four Bravais–Miller indices of a face in (), such as (1-100) or (10,-10,0,0)"
                    .into()
            })?)
        })
    }
}

impl FromStr for Uvtw {
    type Err = Error;

    /// Reads `[2-1-10]`, `[2 -1 -1 0]` or `[20,-10,-10,0]`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text; [`Error::InvalidInput`] for four indices with t not
    /// −(u + v).
    fn from_str(text: &str) -> Result<Self> {
        crate::error::named("Uvtw::from_str", || {
            Self::new(read_indices(text, '[', ']', || {
                "four Bravais–Miller indices of a direction in [], such as [2-1-10] or \
                     [20,-10,-10,0]"
                    .into()
            })?)
        })
    }
}

/// The letters of the Miller indices of the dimension `N`, the first N of h, k, l.
fn index_letters<const N: usize>() -> &'static str {
    assert_small::<N>();
    &INDEX_LETTERS[..N]
}

/// One Miller index in letters, such as `2k-h`: a sum of the letters h, k, l with integer
/// coefficients, and of an integer constant.
///
/// The indices of the faces of a crystal form are written so ([`SymbolicIndices`]). In the plane
/// the letters are h and k, on a line h; the index i of hexagonal axes is −h−k. Two indices are
/// equal where their coefficients and constants are, in whatever order the terms were written.
///
/// `N` is 1, 2 or 3; making, reading and writing an index of another dimension are refused at
/// compile time:
///
/// ```compile_fail,E0080
/// use symcrys::SymbolicIndex;
///
/// let four: SymbolicIndex<4> = "h".parse().unwrap();
/// ```
///
/// ```compile_fail,E0080
/// use symcrys::SymbolicIndex;
///
/// let none = SymbolicIndex::<0>::new([], 1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SymbolicIndex<const N: usize> {
    coefficients: [i64; N],
    constant: i64,
}

/// The Miller indices of a face in letters, such as `h,0,l`: the face for every value of h, k and
/// l, as the faces of a crystal form are written.
///
/// A face has three indices, or four, `h,k,i,l`, of hexagonal axes, the third i = −(h + k). In the
/// plane an edge has two, `h,k`, or three, `h,k,i`, and on a line there is one, `h`.
// Indices in letters, as ITA 2016 § 3.2.1.2.2, p. 723, writes those of a form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolicIndices<const N: usize> {
    indices: [SymbolicIndex<N>; N],
    /// The third index of hexagonal axes, the negative sum of the forms h and k.
    i: Option<SymbolicIndex<N>>,
}

impl<const N: usize> Default for SymbolicIndex<N> {
    /// The index 0, without letters and constant.
    fn default() -> Self {
        assert_small::<N>();
        Self {
            coefficients: [0; N],
            constant: 0,
        }
    }
}

impl<const N: usize> SymbolicIndex<N> {
    /// The index of its coefficients of h, k, l, as many as the dimension, and its constant:
    /// `SymbolicIndex::new([-1, 2, 0], 0)` is `2k-h`.
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] for a coefficient or a constant `i64::MIN`, which has no negation.
    pub fn new(coefficients: [i64; N], constant: i64) -> Result<Self> {
        crate::error::named("SymbolicIndex::new", || {
            assert_small::<N>();
            if coefficients.contains(&i64::MIN) || constant == i64::MIN {
                return Err(Error::Overflow {
                    operation: OPERATION,
                });
            }
            Ok(Self {
                coefficients,
                constant,
            })
        })
    }

    /// The coefficients of h, k, l, as many as the dimension.
    #[must_use]
    pub const fn coefficients(&self) -> [i64; N] {
        self.coefficients
    }

    /// The constant.
    #[must_use]
    pub const fn constant(&self) -> i64 {
        self.constant
    }

    /// The form of the letter i of hexagonal axes, −(h + k), where there are h and k (`N` ≥ 2).
    fn letter_i() -> Option<Self> {
        let mut coefficients = [0; N];
        let [h, k, ..] = coefficients.as_mut_slice() else {
            return None;
        };
        (*h, *k) = (-1, -1);
        Some(Self {
            coefficients,
            constant: 0,
        })
    }

    /// The form with every coefficient negated, which fits, as no coefficient is `i64::MIN`.
    fn negated(self) -> Self {
        Self {
            coefficients: self.coefficients.map(|c| -c),
            constant: -self.constant,
        }
    }

    /// The form −(self + other), the index i of hexagonal axes of the forms h and k; `operation`
    /// names the method in its errors.
    fn negated_sum(&self, other: &Self, operation: &'static str) -> Result<Self> {
        let minus_sum = |a, b| fit(minus_sum(a, b), operation);
        let mut coefficients = [0; N];
        for (c, (&a, &b)) in coefficients
            .iter_mut()
            .zip(self.coefficients.iter().zip(&other.coefficients))
        {
            *c = minus_sum(a, b)?;
        }
        Self::new(coefficients, minus_sum(self.constant, other.constant)?)
    }

    /// Whether the form is −(h + k) of the forms `h` and `k`, exactly.
    fn is_negated_sum(&self, h: &Self, k: &Self) -> bool {
        let is_minus_sum = |i, h, k| i128::from(i) == minus_sum(h, k);
        is_minus_sum(self.constant, h.constant, k.constant)
            && (0..N)
                .all(|n| is_minus_sum(self.coefficients[n], h.coefficients[n], k.coefficients[n]))
    }

    /// The value for the values h, k, l of `values`; `operation` names the method in its errors.
    fn value_in(&self, values: Hkl<N>, operation: &'static str) -> Result<i64> {
        let mut sum = i128::from(self.constant);
        for (&coefficient, &v) in self.coefficients.iter().zip(&values.0) {
            if coefficient == 0 {
                continue;
            }
            if v == i64::MIN {
                return Err(Error::Overflow { operation });
            }
            sum = sum
                .checked_add(i128::from(coefficient) * i128::from(v))
                .ok_or(Error::Overflow { operation })?;
        }
        fit(sum, operation)
    }

    /// The index for given values of the letters, those of a face or an edge `values`: 3 for `2k-h`
    /// and (123).
    ///
    /// # Errors
    ///
    /// [`Error::Overflow`] where the index does not fit, or for a value `i64::MIN` of a letter that
    /// occurs in it.
    pub fn value(&self, values: Hkl<N>) -> Result<i64> {
        crate::error::named("SymbolicIndex::value", || self.value_in(values, OPERATION))
    }
}

impl<const N: usize> fmt::Display for SymbolicIndex<N> {
    /// Writes the terms with a positive coefficient first, then those with a negative one, each in
    /// the order h, k, l with the constant last: `2k-h`, `-h-k`, `1-2h`; `0` without terms.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_form(
            f,
            &self.coefficients,
            self.constant,
            index_letters::<N>(),
            TermOrder::PositiveFirst,
        )
    }
}

/// The letters of the symbolic Miller indices of the dimension `N`, the first N of h, k, l, and
/// i = −(h + k) of hexagonal axes where there are h and k.
fn form_letters<const N: usize>() -> FormLetters<N> {
    assert_small::<N>();
    let i = SymbolicIndex::<N>::letter_i().map(|i| i.coefficients);
    FormLetters::new(INDEX_LETTERS, Some((BRAVAIS_MILLER_LETTER, i)))
}

/// One symbolic Miller index read, or why it is not one: its coefficients and constant, and each
/// written coefficient, of magnitude below 2⁶³.
fn read_index<const N: usize>(text: &str) -> std::result::Result<SymbolicIndex<N>, FormRefusal> {
    let (coefficients, constant) = read_form::<N, i64, i64>(text, &form_letters::<N>(), -i64::MAX)?;
    Ok(SymbolicIndex {
        coefficients,
        constant,
    })
}

/// What a reading of one index in `letters` expects, for its error; with i = −(h + k) where
/// `hexagonal`.
fn expected_form(letters: &str, hexagonal: bool) -> String {
    if hexagonal {
        let i = BRAVAIS_MILLER_LETTER;
        format!(
            "a Miller index in the letters {letters} and {i} = −(h + k), such as h, -2h, 0 or 2k-h"
        )
    } else {
        format!("a Miller index in the letter {letters}, such as h, -2h or 0")
    }
}

impl<const N: usize> FromStr for SymbolicIndex<N> {
    type Err = Error;

    /// Reads an index as [`Display`](fmt::Display) writes it, `2k-h`, with the terms in any order,
    /// `-h+2k`, and with `i` for −h−k in space and in the plane; without spaces.
    ///
    /// Each letter and the constant stand once, and a term after the first begins with its sign.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text, with what is wrong where a letter or the constant
    /// stands twice, a coefficient is zero or a letter is one of another dimension;
    /// [`Error::Overflow`] for a number that does not fit.
    fn from_str(s: &str) -> Result<Self> {
        crate::error::named("SymbolicIndex::from_str", || {
            read_index::<N>(s).map_err(|refusal| {
                refusal.into_error(OPERATION, s, || {
                    expected_form(index_letters::<N>(), Self::letter_i().is_some())
                })
            })
        })
    }
}

impl<const N: usize> SymbolicIndices<N> {
    /// The indices h, k, l, with i = −(h + k) of hexagonal axes third where `hexagonal`.
    pub(crate) fn from_indices(indices: [SymbolicIndex<N>; N], hexagonal: bool) -> Result<Self> {
        let i = match (hexagonal, indices.as_slice()) {
            (true, [h, k, ..]) => Some(h.negated_sum(k, "symbolic Miller indices")?),
            _ => None,
        };
        Ok(Self { indices, i })
    }

    /// The indices h, k, l, in the plane h, k, on a line h; the index i of hexagonal axes is given
    /// by [`i`](Self::i).
    #[must_use]
    pub const fn indices(&self) -> &[SymbolicIndex<N>; N] {
        &self.indices
    }

    /// Whether the indices are those of hexagonal axes, with i: `h,k,i,l` or, in the plane,
    /// `h,k,i`.
    #[must_use]
    pub const fn has_i(&self) -> bool {
        self.i.is_some()
    }

    /// The index i of hexagonal axes, the third index, such as `-2h` of `h,h,-2h,l`; `None` for
    /// indices without it.
    #[must_use]
    pub const fn i(&self) -> Option<&SymbolicIndex<N>> {
        self.i.as_ref()
    }

    /// The face for given values of the letters: (103) for `h,0,l` and (123).
    ///
    /// A letter that does not occur is ignored. The indices are not reduced to coprime ones. With
    /// some values, such as h = k, the face can lie on a more special position than the letters
    /// say; this is not checked.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for values with which every index is zero, which is no face;
    /// [`Error::Overflow`] where an index does not fit, or for a value `i64::MIN` of a letter that
    /// occurs in it.
    pub fn substitute(&self, values: Hkl<N>) -> Result<Hkl<N>> {
        crate::error::named("SymbolicIndices::substitute", || {
            let operation = OPERATION;
            let mut hkl = [0; N];
            for (o, form) in hkl.iter_mut().zip(&self.indices) {
                *o = form.value_in(values, operation)?;
            }
            if hkl.iter().all(|&x| x == 0) {
                return Err(Error::InvalidInput {
                    operation,
                    reason: "the values make every index zero, and indices that are all zero name no \
                             face or edge: pass values that leave an index not zero",
                });
            }
            Ok(Hkl(hkl))
        })
    }
}

impl<const N: usize> fmt::Display for SymbolicIndices<N> {
    /// Writes the indices separated by commas, i third: `h,0,l`, `h,k,i,l`, `h,h,-2h,l`.
    ///
    /// The index i is written `i` where it is −h−k, and `-i` where it is h+k.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letter_i = SymbolicIndex::<N>::letter_i();
        for (n, form) in self.indices.iter().enumerate() {
            if n > 0 {
                f.write_str(",")?;
            }
            write!(f, "{form}")?;
            if n == 1
                && let Some(i) = self.i
            {
                if Some(i) == letter_i {
                    write!(f, ",{BRAVAIS_MILLER_LETTER}")?;
                } else if Some(i.negated()) == letter_i {
                    write!(f, ",-{BRAVAIS_MILLER_LETTER}")?;
                } else {
                    write!(f, ",{i}")?;
                }
            }
        }
        Ok(())
    }
}

/// What a reading of indices in `letters` expects, for its error; with i = −(h + k) third where
/// `hexagonal`.
fn expected_indices(letters: &str, hexagonal: bool) -> String {
    let plain: Vec<String> = letters.chars().map(String::from).collect();
    if hexagonal {
        let mut with_i = plain.clone();
        let i = BRAVAIS_MILLER_LETTER;
        with_i.insert(2, i.to_string());
        format!(
            "one Miller index for each of the letters {letters}, separated by commas, or with \
             hexagonal axes {i} = −(h + k) third, such as {} or {}",
            plain.join(","),
            with_i.join(",")
        )
    } else {
        format!(
            "one Miller index for each of the letters {letters}, separated by commas where there \
             are several, such as {} or -2{}",
            plain.join(","),
            plain.join(",-2")
        )
    }
}

impl<const N: usize> FromStr for SymbolicIndices<N> {
    type Err = Error;

    /// Reads the indices separated by commas, `h,0,l`, with white space around the commas: as many
    /// as the dimension, or one more, i third, for hexagonal axes, `h,k,i,l` or `h,h,-2h,l`.
    ///
    /// The third index of hexagonal axes is the negative sum of the first two, `-2h` after `h,h`;
    /// the letter `i`, which is −h−k, stands only where it is given. `N` is 1, 2 or 3; reading
    /// indices of another dimension is refused at compile time:
    ///
    /// ```compile_fail,E0080
    /// use symcrys::SymbolicIndices;
    ///
    /// let four: SymbolicIndices<4> = "h,k,l,0".parse().unwrap();
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for any other text; [`Error::InvalidInput`] for indices of hexagonal axes
    /// whose third is not the negative sum of the first two; [`Error::Overflow`] for a number that
    /// does not fit.
    fn from_str(s: &str) -> Result<Self> {
        crate::error::named("SymbolicIndices::from_str", || {
            let letters = index_letters::<N>();
            // Hexagonal axes have an index i = −(h + k) where there are h and k.
            let hexagonal = SymbolicIndex::<N>::letter_i().is_some();
            let parse_error = || Error::Parse {
                operation: OPERATION,
                input: s.to_string(),
                expected: expected_indices(letters, hexagonal).into(),
            };
            let parts: Vec<&str> = s.split(',').map(str::trim).collect();
            let forms: Vec<SymbolicIndex<N>> = parts
                .iter()
                .map(|p| read_index::<N>(p))
                .collect::<std::result::Result<_, _>>()
                .map_err(|refusal| {
                    refusal.into_error(OPERATION, s, || expected_indices(letters, hexagonal))
                })?;
            // i = −(h + k) stands third, after h and k.
            let (forms, i) = if hexagonal && forms.len() == N + 1 {
                let mut rest = forms;
                let i = rest.remove(2);
                if !i.is_negated_sum(&rest[0], &rest[1]) {
                    return Err(Error::InvalidInput {
                        operation: OPERATION,
                        reason: "the third index, i of hexagonal axes, is not the negative sum of \
                                 the first two: pass that sum, such as -2h after h,h, or i after \
                                 h,k",
                    });
                }
                (rest, Some(i))
            } else if forms.len() == N && !parts.iter().any(|p| p.contains(BRAVAIS_MILLER_LETTER)) {
                (forms, None)
            } else {
                return Err(parse_error());
            };
            Ok(Self {
                indices: <[SymbolicIndex<N>; N]>::try_from(forms).map_err(|_| parse_error())?,
                i,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hkil(indices: [i64; 4]) -> Hkil {
        Hkil::new(indices).unwrap()
    }

    fn uvtw(indices: [i64; 4]) -> Uvtw {
        Uvtw::new(indices).unwrap()
    }

    #[test]
    fn indices_convert_as_frank_gives_them() {
        assert_eq!(Hkl([2, 4, 6]).reduced(), Ok(Hkl([1, 2, 3])));
        assert_eq!(Uvw([0, -4, 6]).reduced(), Ok(Uvw([0, -2, 3])));
        assert!(matches!(
            Hkl([0, 0]).reduced(),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            Uvw([i64::MIN, 1]).reduced(),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            Hkl([0, 0, i64::MIN]).to_hkil(),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            Hkil::new([1, i64::MIN, i64::MAX, 0]),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(Uvw([i64::MIN, 2]).reduced(), Ok(Uvw([-(1 << 62), 1])));
        assert_eq!(Hkl([1, 0, 0]).to_hkil(), Ok(hkil([1, 0, -1, 0])));
        assert_eq!(hkil([1, 0, -1, 0]).to_hkl(), Hkl([1, 0, 0]));
        assert!(matches!(
            Hkil::new([1, 0, 0, 0]),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            Uvtw::new([1, 0, 0, 0]),
            Err(Error::InvalidInput { .. })
        ));
        assert_eq!(Uvw([1, 0, 0]).to_uvtw(), Ok(uvtw([2, -1, -1, 0])));
        assert_eq!(Uvw([0, 0, 1]).to_uvtw(), Ok(uvtw([0, 0, 0, 1])));
        assert_eq!(uvtw([2, -1, -1, 0]).to_uvw(), Ok(Uvw([1, 0, 0])));
        assert!(matches!(
            uvtw([0, 0, 0, 0]).to_uvw(),
            Err(Error::ZeroVector { .. })
        ));
        assert!(matches!(
            Uvw([0, 0, 0]).to_uvtw(),
            Err(Error::ZeroVector { .. })
        ));
        assert_eq!(
            Hkl([1, 0, 0]).zone_axis(Hkl([0, 1, 0])),
            Ok(Some(Uvw([0, 0, 1])))
        );
        assert_eq!(Hkl([1, 1, 0]).zone_axis(Hkl([2, 2, 0])), Ok(None));
        assert!(matches!(
            Hkl([0, 0, 0]).zone_axis(Hkl([2, 2, 0])),
            Err(Error::ZeroVector { .. })
        ));
        let big = i64::MAX;
        assert!(matches!(
            Hkl([big, big, 0]).to_hkil(),
            Err(Error::Overflow { .. })
        ));
        assert_eq!(Uvw([big, big, 0]).to_uvtw(), Ok(uvtw([1, 1, -2, 0])));
    }

    #[test]
    fn indices_of_every_dimension_read_back_as_they_are_written() {
        for x in [0, 1, -1, 9, 10, -12, 345] {
            let line = Uvw([x]);
            assert_eq!(line.to_string().parse(), Ok(line), "{line}");
            let face = Hkl([x]);
            assert_eq!(face.to_string().parse(), Ok(face), "{face}");
            let plane = Hkl([x, 1]);
            assert_eq!(plane.to_string().parse(), Ok(plane), "{plane}");
            let space = Uvw([1, x, -1]);
            assert_eq!(space.to_string().parse(), Ok(space), "{space}");
        }
        // Digits side by side are single indices; a single integer of other than N digits is
        // one index, which is refused where N indices are needed.
        assert_eq!("[10]".parse::<Uvw<2>>(), Ok(Uvw([1, 0])));
        assert_eq!("[12]".parse::<Uvw<1>>(), Ok(Uvw([12])));
        assert_eq!("[100]".parse::<Uvw<1>>(), Ok(Uvw([100])));
        assert_eq!("(-10)".parse::<Hkl<1>>(), Ok(Hkl([-10])));
        assert_eq!("[0]".parse::<Uvw<1>>(), Ok(Uvw([0])));
        assert!(matches!(
            "[123]".parse::<Uvw<2>>(),
            Err(Error::Parse { .. })
        ));
        assert!(matches!(
            "(1 1)".parse::<Hkl<1>>(),
            Err(Error::Parse { .. })
        ));
    }

    #[test]
    fn a_single_index_of_several_digits_has_no_leading_zero() {
        // `[001]` is three indices; on a line it would be another value than the one `Display`
        // writes, `[1]`, and is refused.
        for text in ["[001]", "[00]", "[ 001 ]", "[010]"] {
            let refused = text.parse::<Uvw<1>>().unwrap_err().to_string();
            assert!(
                refused.contains(", and ") && refused.contains("indices of one digit each"),
                "{refused}"
            );
        }
        let refused = "(010)".parse::<Hkl<1>>().unwrap_err().to_string();
        assert_eq!(
            refused,
            "Hkl::from_str: \"(010)\" is not one Miller index per axis (1 in all) in (), such as \
             (1) or (10); an index of several digits does not begin with 0, and 010 are 3 \
             indices of one digit each"
        );
        assert_eq!("[001]".parse::<Uvw<3>>(), Ok(Uvw([0, 0, 1])));
        assert_eq!("[01]".parse::<Uvw<2>>(), Ok(Uvw([0, 1])));
        assert!(matches!(
            "[001]".parse::<Uvw<2>>(),
            Err(Error::Parse { .. })
        ));
    }

    #[test]
    fn an_index_zero_has_no_sign() {
        // `Display` writes 0 without a sign; a zero with one is refused in every dimension, so
        // that `[-0]` is read as no value of a line, as `[1-0]` none of the plane.
        let refused = "[-0]".parse::<Uvw<1>>().unwrap_err().to_string();
        assert_eq!(
            refused,
            "Uvw::from_str: \"[-0]\" is not one index of a lattice direction per axis (1 in all) \
             in [], such as [1] or [10]; an index 0 has no sign: write 0"
        );
        for text in [
            "[-0]",
            "[1-0]",
            "[1,-0]",
            "[+0,1]",
            "[-01]",
            "[1-00]",
            "[1, -00 ,2]",
        ] {
            for refused in [
                text.parse::<Uvw<1>>().map(|_| ()),
                text.parse::<Uvw<2>>().map(|_| ()),
                text.parse::<Uvw<3>>().map(|_| ()),
            ] {
                let refused = refused.unwrap_err().to_string();
                assert!(
                    refused.ends_with("; an index 0 has no sign: write 0"),
                    "{refused}"
                );
            }
        }
        assert!(
            "(1,0,-0)"
                .parse::<Hkl<3>>()
                .unwrap_err()
                .to_string()
                .ends_with("; an index 0 has no sign: write 0")
        );
        assert_eq!("[0]".parse::<Uvw<1>>(), Ok(Uvw([0])));
        assert_eq!("[1,0]".parse::<Uvw<2>>(), Ok(Uvw([1, 0])));
        assert_eq!("[-1,+1]".parse::<Uvw<2>>(), Ok(Uvw([-1, 1])));
    }

    #[test]
    fn four_indices_read_and_write_as_a_face_or_a_direction() {
        let face = hkil([1, -1, 0, 0]);
        assert_eq!(face.to_string(), "(1-100)");
        assert_eq!("(1-100)".parse(), Ok(face));
        assert_eq!("(1 -1 0 0)".parse(), Ok(face));
        assert_eq!(hkil([10, -10, 0, 1]).to_string(), "(10,-10,0,1)");
        assert_eq!("(10,-10,0,1)".parse(), Ok(hkil([10, -10, 0, 1])));
        assert_eq!(face.indices(), [1, -1, 0, 0]);
        let direction = uvtw([2, -1, -1, 0]);
        assert_eq!(direction.to_string(), "[2-1-10]");
        assert_eq!("[2-1-10]".parse(), Ok(direction));
        assert_eq!(direction.indices(), [2, -1, -1, 0]);
        assert!(matches!(
            "(1000)".parse::<Hkil>(),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!("(100)".parse::<Hkil>(), Err(Error::Parse { .. })));
        assert!(matches!(
            "(2-1-10)".parse::<Uvtw>(),
            Err(Error::Parse { .. })
        ));
    }

    #[test]
    fn the_conversions_of_indices_compute_exactly_beyond_two_to_the_fifty_three() {
        // Indices and values on the way of 2⁵³ or more in magnitude, beyond the range in which an
        // f64 holds every integer, are exact in each of these.
        let p = |e: u32| 1_i64 << e;
        assert_eq!(
            Hkl([p(30), 1, 0]).zone_axis(Hkl([0, p(30), 1])),
            Ok(Some(Uvw([1, -p(30), p(60)])))
        );
        assert_eq!(
            Hkl([p(52), p(52), 0]).to_hkil(),
            Ok(hkil([p(52), p(52), -p(53), 0]))
        );
        assert_eq!(
            hkil([p(61), p(61), -p(62), 1]).to_hkl(),
            Hkl([p(61), p(61), 1])
        );
        assert_eq!(Hkl([p(53), 2, 0]).reduced(), Ok(Hkl([p(52), 1, 0])));
        assert_eq!(
            Uvw([p(60), 0, 1]).to_uvtw(),
            Ok(uvtw([p(61), -p(60), -p(60), 3]))
        );
        assert_eq!(
            uvtw([p(60), p(60), -p(61), 1]).to_uvw(),
            Ok(Uvw([3 * p(60), 3 * p(60), 1]))
        );
    }

    #[test]
    fn symbolic_indices_read_write_and_substitute() {
        let s: SymbolicIndices<3> = "h,h,-2h,l".parse().unwrap();
        assert_eq!(s.substitute(Hkl([3, 0, 1])), Ok(Hkl([3, 3, 1])));
        // A letter the indices do not use is ignored.
        assert_eq!(s.substitute(Hkl([3, 7, 1])), Ok(Hkl([3, 3, 1])));
        assert_eq!(s.to_string(), "h,h,-2h,l");
        let r: SymbolicIndices<3> = "2k-h, -h-k , 0".parse().unwrap();
        assert_eq!(r.to_string(), "2k-h,-h-k,0");
        assert_eq!(r.to_string().parse(), Ok(r));
        let i: SymbolicIndices<3> = "h,k,i,l".parse().unwrap();
        let all = Hkl([1, 2, 3]);
        assert_eq!(i.substitute(all), Ok(Hkl([1, 2, 3])));
        for text in ["h,k", "h,i,l", "hk,0,l", "h 2,0,l"] {
            assert!(
                matches!(text.parse::<SymbolicIndices<3>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
        let zero = Hkl([0, 5, 0]);
        assert!(matches!(
            "h,0,l"
                .parse::<SymbolicIndices<3>>()
                .unwrap()
                .substitute(zero),
            Err(Error::InvalidInput { .. })
        ));
    }

    #[test]
    fn a_third_index_that_is_not_the_negative_sum_of_the_first_two_is_refused() {
        let refused = |e: Result<String>| {
            assert!(
                matches!(
                    e,
                    Err(Error::InvalidInput {
                        operation: "SymbolicIndices::from_str",
                        ..
                    })
                ),
                "{e:?}"
            );
        };
        let space = |text: &str| text.parse::<SymbolicIndices<3>>().map(|i| i.to_string());
        let plane = |text: &str| text.parse::<SymbolicIndices<2>>().map(|i| i.to_string());
        // In each coefficient and in the constant; i is −h−k, not the third of h,h or of 1,1.
        for text in [
            "h,k,l,0",
            "h,k,h,l",
            "h,k,-h,l",
            "h,k,-i,l",
            "h,h,i,l",
            "1,1,i,0",
            "h,k,1-h-k,l",
            "h,k,l-h-k,l",
            "1,0,0,0",
        ] {
            refused(space(text));
        }
        for text in ["1,1,-1", "h,k,k", "h,0,i", "h,k,-i"] {
            refused(plane(text));
        }
        for (text, written) in [
            ("h+1,k-1,-h-k,l", "h+1,k-1,i,l"),
            ("h+1,k,-1-h-k,l", "h+1,k,-h-k-1,l"),
            ("l,-l,0,h", "l,-l,0,h"),
        ] {
            assert_eq!(space(text), Ok(written.to_string()));
        }
        // Compared exactly: a sum that does not fit in an i64 is no index that is written, also not
        // the one it would wrap to.
        let n = i64::MAX;
        refused(space(&format!("{n}h,{n}h,2h,l")));
        refused(space(&format!("{n},1,-{n},0")));
        assert!(space(&format!("{n}h,-{n}h,0,l")).is_ok());
        assert!(space(&format!("{n}h,-h,-{}h,l", n - 1)).is_ok());
    }

    #[test]
    fn the_indices_of_an_edge_are_two_or_three_with_i() {
        let e: SymbolicIndices<2> = "h,k".parse().unwrap();
        let values = Hkl([5, 2]);
        assert_eq!(e.substitute(values), Ok(Hkl([5, 2])));
        assert_eq!(e.to_string(), "h,k");
        assert!(!e.has_i());
        let hexagonal: SymbolicIndices<2> = "h, k, i".parse().unwrap();
        assert_eq!(hexagonal.to_string(), "h,k,i");
        assert_eq!(hexagonal.to_string().parse(), Ok(hexagonal));
        assert!(hexagonal.has_i());
        assert_eq!(hexagonal, "h,k,-h-k".parse().unwrap());
        assert_eq!(hexagonal.substitute(values), Ok(Hkl([5, 2])));
        let numbers: SymbolicIndices<2> = "1,1,-2".parse().unwrap();
        assert_eq!(numbers.substitute(Hkl([0, 0])), Ok(Hkl([1, 1])));
        assert_eq!(numbers.to_string(), "1,1,-2");
        // On a line one index, h, and no i, which needs h and k; no letters beyond l.
        assert_eq!(
            "-2h".parse::<SymbolicIndices<1>>().map(|i| i.to_string()),
            Ok("-2h".to_string())
        );
        for text in ["h,k", "k", "h,i", "i"] {
            assert!(
                matches!(text.parse::<SymbolicIndices<1>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
        // What the error expects is what the dimension reads: no hexagonal axes on a line.
        let expected = |e: Error| match e {
            Error::Parse { expected, .. } => expected.to_string(),
            other => panic!("{other}"),
        };
        let line = expected("h,k".parse::<SymbolicIndices<1>>().unwrap_err());
        assert!(
            line.contains("such as h or -2h") && !line.contains("hexagonal"),
            "{line}"
        );
        let plane = expected("h,l".parse::<SymbolicIndices<2>>().unwrap_err());
        assert!(plane.contains("such as h,k or h,k,i"), "{plane}");
        let space = expected("h,k".parse::<SymbolicIndices<3>>().unwrap_err());
        assert!(space.contains("such as h,k,l or h,k,i,l"), "{space}");
        // An edge has no l, and i stands only among three.
        for text in ["h,l", "l,k,i", "h,k,l", "h,i", "h", "h,k,i,0"] {
            assert!(
                matches!(text.parse::<SymbolicIndices<2>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
        assert!(matches!(
            "h,0"
                .parse::<SymbolicIndices<2>>()
                .unwrap()
                .substitute(Hkl([0, 4])),
            Err(Error::InvalidInput { .. })
        ));
        // A single form of an edge has no letter l, and one of a line no k, l or i.
        for text in ["l", "h+l", "2k-l"] {
            assert!(
                matches!(text.parse::<SymbolicIndex<2>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
        for text in ["k", "l", "i", "h-k", "-i"] {
            assert!(
                matches!(text.parse::<SymbolicIndex<1>>(), Err(Error::Parse { .. })),
                "{text}"
            );
        }
    }

    #[test]
    fn a_form_is_its_coefficients_and_i_is_written_where_it_is_computed() {
        // The terms of an index read in any order; a letter, i among them, stands once.
        let reordered: SymbolicIndices<3> = "-h+2k, 0, l".parse().unwrap();
        assert_eq!(reordered.to_string(), "2k-h,0,l");
        assert_eq!(reordered, "2k-h,0,l".parse().unwrap());
        assert_eq!(reordered.substitute(Hkl([1, 1, 1])), Ok(Hkl([1, 0, 1])));
        let refusal = |text: &str| text.parse::<SymbolicIndices<3>>().unwrap_err().to_string();
        let twice = refusal("h-h,0,l");
        assert!(
            twice.ends_with(
                "; h stands twice in h-h, where each letter stands once: write it once, with the \
                 sum of its coefficients, or leave it out where the sum is zero"
            ),
            "{twice}"
        );
        assert!(refusal("h,k,i+i,l").contains("; i stands twice in i+i"));
        assert!(refusal("h+1-1,k,l").contains("; h+1-1 has two constants"));
        assert!(refusal("h,0k,l").contains("; 0k has a coefficient that is zero"));
        assert_eq!("h+0,0-k,l".parse::<SymbolicIndices<3>>(), "h,-k,l".parse());
        // i is written as ITA writes it wherever it is −h−k, and -i where it is h+k.
        let i: SymbolicIndices<3> = "h,k,i,l".parse().unwrap();
        assert_eq!(i.to_string(), "h,k,i,l");
        assert_eq!(i.to_string().parse(), Ok(i));
        let spelled: SymbolicIndices<3> = "h,k,-h-k,l".parse().unwrap();
        assert_eq!(spelled, i);
        assert_eq!(spelled.to_string(), "h,k,i,l");
        let minus: SymbolicIndices<3> = "-h,-k,-i,-l".parse().unwrap();
        assert_eq!(minus.to_string(), "-h,-k,-i,-l");
        assert_eq!(minus, "-h,-k,h+k,-l".parse().unwrap());
        // An i of other letters is written out.
        let other: SymbolicIndices<3> = "h,h,-2h,l".parse().unwrap();
        assert_eq!(other.i().map(ToString::to_string), Some("-2h".into()));
        assert!(matches!(
            "h,0,l"
                .parse::<SymbolicIndices<3>>()
                .unwrap()
                .substitute(Hkl([i64::MIN, 0, 1])),
            Err(Error::Overflow { .. })
        ));
        // A value of magnitude 2⁶³ of a letter the indices do not use is ignored.
        assert_eq!(
            "h,0,l"
                .parse::<SymbolicIndices<3>>()
                .unwrap()
                .substitute(Hkl([1, i64::MIN, 1])),
            Ok(Hkl([1, 0, 1]))
        );
    }

    #[test]
    fn symbolic_indices_have_the_letters_of_their_dimension() {
        let space: SymbolicIndex<3> = "2k-h+l-1".parse().unwrap();
        assert_eq!(space.coefficients(), [-1, 2, 1]);
        assert_eq!(space.constant(), -1);
        assert_eq!(space.to_string(), "2k+l-h-1");
        assert_eq!(space.value(Hkl([1, 2, 3])), Ok(5));
        let edge: SymbolicIndex<2> = "i".parse().unwrap();
        assert_eq!(edge, SymbolicIndex::new([-1, -1], 0).unwrap());
        assert_eq!(edge.to_string(), "-h-k");
        assert_eq!(edge.value(Hkl([5, 2])), Ok(-7));
        let line: SymbolicIndex<1> = "-2h+1".parse().unwrap();
        assert_eq!((line.coefficients(), line.constant()), ([-2], 1));
        assert_eq!(line.to_string(), "1-2h");
        assert_eq!(line.to_string().parse(), Ok(line));
        assert_eq!(line.value(Hkl([3])), Ok(-5));
        assert_eq!(SymbolicIndex::<1>::default().to_string(), "0");
        assert_eq!(SymbolicIndex::<2>::default(), "0".parse().unwrap());
        for (text, index) in [("-0", "0"), ("h+0", "h"), ("0.0-h", "-h")] {
            assert_eq!(text.parse::<SymbolicIndex<2>>(), index.parse(), "{text}");
        }
        for zero in ["h-h", "0h", "k-0h"] {
            assert!(
                matches!(zero.parse::<SymbolicIndex<2>>(), Err(Error::Parse { .. })),
                "{zero}"
            );
        }
        assert!(matches!(
            SymbolicIndex::new([0], i64::MIN),
            Err(Error::Overflow { .. })
        ));
        // What the error expects is what the dimension reads: i only where there are h and k.
        let expected = |e: Error| match e {
            Error::Parse { expected, .. } => expected.to_string(),
            other => panic!("{other}"),
        };
        let on_line = expected("k".parse::<SymbolicIndex<1>>().unwrap_err());
        assert!(
            on_line.contains("letter h,") && !on_line.contains("i = "),
            "{on_line}"
        );
        let in_plane = expected("l".parse::<SymbolicIndex<2>>().unwrap_err());
        assert!(in_plane.contains("letters hk and i"), "{in_plane}");
    }

    #[test]
    fn hexagonal_symbolic_indices_take_i_from_their_first_two() {
        fn form<const N: usize>(text: &str) -> SymbolicIndex<N> {
            text.parse().unwrap()
        }
        let built = SymbolicIndices::from_indices([form("h"), form("k"), form("l")], true).unwrap();
        assert_eq!(built.to_string(), "h,k,i,l");
        let plain = SymbolicIndices::from_indices([form("h"), form("k")], false).unwrap();
        assert_eq!(plain.to_string(), "h,k");
        let edge = SymbolicIndices::from_indices([form("h"), form("k")], true).unwrap();
        assert_eq!(edge.to_string(), "h,k,i");
        let numbers = SymbolicIndices::from_indices([form("1"), form("1")], true).unwrap();
        assert_eq!(numbers.to_string(), "1,1,-2");
        // A line has no i, which needs h and k.
        let line = SymbolicIndices::from_indices([form("-2h")], true).unwrap();
        assert!(!line.has_i());
        assert_eq!(line.to_string(), "-2h");
        let max = SymbolicIndex::new([i64::MAX, 0], 0).unwrap();
        assert!(matches!(
            SymbolicIndices::from_indices([max, max], true),
            Err(Error::Overflow { .. })
        ));
    }

    #[test]
    fn symbolic_indices_are_exact_at_the_ends_of_the_range() {
        // The order of the terms does not matter, even at the ends of the range.
        let n = i64::MAX;
        let a: SymbolicIndex<3> = format!("{n}h-{n}k-{n}").parse().unwrap();
        let b: SymbolicIndex<3> = format!("-{n}-{n}k+{n}h").parse().unwrap();
        assert_eq!(a, b);
        assert_eq!(a.to_string().parse(), Ok(a));
        // i adds −(h + k) exactly: a sum beyond the range is an overflow, and so is a written
        // coefficient of 2⁶³ or more, also where i would cancel it, and a constant of 2⁶³.
        let edge: SymbolicIndex<3> = format!("{n}h+i").parse().unwrap();
        assert_eq!(edge.coefficients(), [n - 1, -1, 0]);
        let big = "9223372036854775808";
        for beyond in [
            format!("-{n}h+i"),
            format!("{n}k-i"),
            format!("{big}h"),
            format!("-{big}h"),
            format!("-{big}"),
            format!("{big}h+{n}i"),
            format!("{n}h+{big}i"),
            format!("2k-{big}i+{n}h"),
        ] {
            assert_eq!(
                beyond.parse::<SymbolicIndex<3>>(),
                Err(Error::Overflow {
                    operation: "SymbolicIndex::from_str"
                }),
                "{beyond}"
            );
        }
        // Three terms near 2¹²⁶ overflow i128 and are refused, never wrapped.
        let big: SymbolicIndex<3> = format!("{n}h+{n}k+{n}l").parse().unwrap();
        let m = i64::MIN + 1;
        assert!(matches!(
            big.value(Hkl([m, m, m])),
            Err(Error::Overflow { .. })
        ));
        assert!(matches!(
            SymbolicIndex::new([i64::MIN, 0, 0], 0),
            Err(Error::Overflow { .. })
        ));
        // h = k = 2⁶² give a face that fits, though its i does not.
        let four: SymbolicIndices<3> = "h,k,i,l".parse().unwrap();
        let large = Hkl([1 << 62, 1 << 62, 1]);
        assert_eq!(four.substitute(large), Ok(large));
        assert!(four.has_i() && four.i().is_some());
    }
}

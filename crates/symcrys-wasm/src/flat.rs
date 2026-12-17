//! The results of the native module as flat data (`crates/MAPPING.md`, decision 20): the numbers
//! of a result in one `Float64Array`, in the order in which the reader of the layer in TypeScript
//! (`ts/flat.ts`) reads them back and reshapes them into the values of the package. One encoding
//! for every result: a number as it is, an integer as its `number`, a boolean as 0 or 1, a text as
//! its length in UTF-16 code units and the units, a list (an array, a vector, the rows of a
//! matrix) as its length and its entries, an option as 0 for none or 1 and the value, a rational
//! as its numerator and its denominator, a struct as its fields in order. The values of the crate
//! that make up the long results (operations, site symmetries, orbits, Wyckoff positions and their
//! coordinates, matrices, vectors, indices, rationals) are written as they are, by their encoders
//! here and beside their modules; a result of a few fields (a description, a symmetry element, an
//! asymmetric unit, a group identified, a change of coordinates, a setting, the parameters of a
//! cell) is gathered into a struct of its fields first, whose numbers are checked as it is made,
//! and written in the order of its fields (`encode_fields!`). An integer beyond ±(2⁵³ − 1) makes
//! the result an overflow of the operation (rule N). The encoding writes the values the crate gave
//! and nothing else: no field is derived, and the reader reads exactly what is written.

use symcrys::{Hkl, Matrix, Rational, Uvw, Vector};

use crate::boundary::Refusal;
use crate::conversion::{Parts, exact};
use crate::names::{Member, Named};

/// The numbers of a result, in the order its reader reads them, and whether an integer of it lies
/// beyond ±(2⁵³ − 1).
pub(crate) struct Flat {
    data: Vec<f64>,
    overflow: bool,
}

/// A value of a result, written into the numbers of a [`Flat`] result.
pub(crate) trait Encode {
    /// Writes the value.
    fn encode(&self, out: &mut Flat);
}

impl Flat {
    /// The numbers of `value`, a whole result of `operation`: an overflow of the operation where
    /// an integer of it lies beyond ±(2⁵³ − 1).
    pub(crate) fn of<T: Encode + ?Sized>(
        value: &T,
        operation: &'static str,
    ) -> Result<Vec<f64>, Refusal> {
        let mut out = Self {
            data: Vec::with_capacity(64),
            overflow: false,
        };
        value.encode(&mut out);
        if out.overflow {
            Err(Refusal::result_overflow(operation))
        } else {
            Ok(out.data)
        }
    }

    /// Writes a number.
    pub(crate) fn number(&mut self, x: f64) {
        self.data.push(x);
    }

    /// Writes a length, the number of the entries that follow.
    pub(crate) fn length(&mut self, n: usize) {
        // Exact: the length of data in memory, below 2³² in WebAssembly and below 2⁵³ on any host.
        #[allow(clippy::cast_precision_loss)]
        self.data.push(n as f64);
    }

    /// Writes an integer as the `number` that holds it, and marks the result an overflow where no
    /// `number` holds it exactly.
    pub(crate) fn integer(&mut self, n: i64) {
        if let Ok(x) = exact(n) {
            self.data.push(x);
        } else {
            self.overflow = true;
            self.data.push(0.0);
        }
    }
}

impl Encode for f64 {
    fn encode(&self, out: &mut Flat) {
        out.number(*self);
    }
}

impl Encode for bool {
    fn encode(&self, out: &mut Flat) {
        out.number(if *self { 1.0 } else { 0.0 });
    }
}

impl Encode for i64 {
    fn encode(&self, out: &mut Flat) {
        out.integer(*self);
    }
}

/// A count or an index of the crate.
impl Encode for usize {
    fn encode(&self, out: &mut Flat) {
        out.integer(i64::try_from(*self).unwrap_or(i64::MAX));
    }
}

impl Encode for str {
    fn encode(&self, out: &mut Flat) {
        out.length(self.encode_utf16().count());
        out.data.extend(self.encode_utf16().map(f64::from));
    }
}

impl Encode for String {
    fn encode(&self, out: &mut Flat) {
        self.as_str().encode(out);
    }
}

impl<T: Encode + ?Sized> Encode for &T {
    fn encode(&self, out: &mut Flat) {
        (**self).encode(out);
    }
}

impl<T: Encode> Encode for [T] {
    fn encode(&self, out: &mut Flat) {
        out.length(self.len());
        for x in self {
            x.encode(out);
        }
    }
}

impl<T: Encode, const N: usize> Encode for [T; N] {
    fn encode(&self, out: &mut Flat) {
        self.as_slice().encode(out);
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(&self, out: &mut Flat) {
        self.as_slice().encode(out);
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self, out: &mut Flat) {
        match self {
            None => out.number(0.0),
            Some(x) => {
                out.number(1.0);
                x.encode(out);
            }
        }
    }
}

impl<A: Encode, B: Encode> Encode for (A, B) {
    fn encode(&self, out: &mut Flat) {
        self.0.encode(out);
        self.1.encode(out);
    }
}

impl Encode for Rational {
    fn encode(&self, out: &mut Flat) {
        out.integer(self.numer());
        out.integer(self.denom());
    }
}

impl Encode for Parts {
    fn encode(&self, out: &mut Flat) {
        out.number(self.numerator);
        out.number(self.denominator);
    }
}

/// A vector as the list of its components.
impl<T: Encode + Copy, const N: usize> Encode for Vector<T, N> {
    fn encode(&self, out: &mut Flat) {
        self.components().encode(out);
    }
}

/// A matrix as the list of its rows.
impl<T: Encode + Copy, const N: usize> Encode for Matrix<T, N> {
    fn encode(&self, out: &mut Flat) {
        self.rows().encode(out);
    }
}

/// A lattice direction as the list of its indices.
impl<const N: usize> Encode for Uvw<N> {
    fn encode(&self, out: &mut Flat) {
        self.0.encode(out);
    }
}

/// A face as the list of its indices.
impl<const N: usize> Encode for Hkl<N> {
    fn encode(&self, out: &mut Flat) {
        self.0.encode(out);
    }
}

impl<T: Named> Encode for Member<T> {
    fn encode(&self, out: &mut Flat) {
        self.0.name().encode(out);
    }
}

/// Encodes a struct as its fields, in the order listed, which is the order its reader reads.
macro_rules! encode_fields {
    ($ty:ty { $($field:ident),+ $(,)? }) => {
        impl $crate::flat::Encode for $ty {
            fn encode(&self, out: &mut $crate::flat::Flat) {
                $($crate::flat::Encode::encode(&self.$field, out);)+
            }
        }
    };
}
pub(crate) use encode_fields;

#[cfg(test)]
mod tests {
    use super::*;

    const OPERATION: &str = "Flat.test";

    #[test]
    fn a_text_is_its_length_in_utf16_units_and_the_units() {
        // `−` (U+2212) is one unit, `𝑥` (U+1D465) two.
        assert_eq!(
            Flat::of("a−𝑥", OPERATION).ok(),
            Some(vec![4.0, 97.0, 8722.0, 55349.0, 56421.0])
        );
        assert_eq!(Flat::of("", OPERATION).ok(), Some(vec![0.0]));
    }

    #[test]
    fn lists_options_and_pairs_are_written_in_order() {
        let value: (Vec<Option<f64>>, bool) = (vec![Some(-0.5), None], true);
        assert_eq!(
            Flat::of(&value, OPERATION).ok(),
            Some(vec![2.0, 1.0, -0.5, 0.0, 1.0])
        );
        let rows: Vec<Vec<f64>> = vec![vec![1.0, 2.0], vec![]];
        assert_eq!(
            Flat::of(&rows, OPERATION).ok(),
            Some(vec![2.0, 2.0, 1.0, 2.0, 0.0])
        );
    }

    #[test]
    fn the_values_of_the_crate_are_written_as_lists_of_their_entries() {
        let m = Matrix::from([[1_i64, -2], [0, 1]]);
        assert_eq!(
            Flat::of(&m, OPERATION).ok(),
            Some(vec![2.0, 2.0, 1.0, -2.0, 2.0, 0.0, 1.0])
        );
        let half = Rational::new(-1, 2).expect("-1/2 is a rational");
        assert_eq!(
            Flat::of(&Vector::from([half]), OPERATION).ok(),
            Some(vec![1.0, -1.0, 2.0])
        );
        assert_eq!(
            Flat::of(&Uvw([1, 1, 0]), OPERATION).ok(),
            Some(vec![3.0, 1.0, 1.0, 0.0])
        );
    }

    #[test]
    fn an_integer_beyond_the_safe_integers_makes_the_result_an_overflow() {
        let largest = (1_i64 << 53) - 1;
        assert_eq!(
            Flat::of(&[largest, -largest], OPERATION).ok(),
            Some(vec![2.0, 9_007_199_254_740_991.0, -9_007_199_254_740_991.0])
        );
        for n in [largest + 1, -largest - 1, i64::MAX, i64::MIN] {
            assert!(
                matches!(
                    Flat::of(&Some(vec![0, n]), OPERATION),
                    Err(Refusal::Overflow {
                        operation: OPERATION,
                        ..
                    })
                ),
                "{n}"
            );
        }
        let r = Rational::new(1, largest + 1).expect("a rational");
        assert!(Flat::of(&r, OPERATION).is_err());
        assert!(Flat::of(&usize::MAX, OPERATION).is_err());
    }
}

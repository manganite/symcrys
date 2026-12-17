//! The data of the boundary as flat data (`crates/MAPPING.md`, decision 20), in one encoding for
//! both directions: a number as it is, an integer as its `number`, a boolean as 0 or 1, a text as
//! its length in UTF-16 code units and the units, a list (an array, a vector, the rows of a
//! matrix) as its length and its entries, an option as 0 for none or 1 and the value, a rational
//! as its numerator and its denominator, a struct as its fields in order.
//!
//! The results of the native module: the numbers of a result in one `Float64Array`, in the order
//! in which the reader of the layer in TypeScript (`Flat` of `ts/flat.ts`) reads them back and
//! reshapes them into the values of the package. The values of the crate
//! that make up the long results (operations, site symmetries, orbits, Wyckoff positions and their
//! coordinates, matrices, vectors, indices, rationals) are written as they are, by their encoders
//! here and beside their modules; a result of a few fields (a description, a symmetry element, an
//! asymmetric unit, a group identified, a change of coordinates, a setting, the parameters of a
//! cell) is gathered into a struct of its fields first, whose numbers are checked as it is made,
//! and written in the order of its fields (`encode_fields!`). An integer beyond ±(2⁵³ − 1) makes
//! the result an overflow of the operation (rule N). The encoding writes the values the crate gave
//! and nothing else: no field is derived, and the reader reads exactly what is written.
//!
//! The input of the native module: an array of numbers that a caller passes or that a value of
//! the package passes back (a vector, a matrix, the components of a tensor, a point, an
//! operation, a list of them) is written by the writer of the layer (`Input` of `ts/flat.ts`),
//! which checks its types and its structure as it writes, into one `Float64Array`, which crosses
//! the boundary as one copy and which [`Input`] here reads in the same order. What the layer
//! checked is not checked again: every entry of a list of numbers is a number, of a list of
//! integers an integer within ±(2⁵³ − 1), of a list of rationals the parts of a rational. The
//! native module checks what the crate's types decide (the length of a vector against the
//! dimension, the rows of a square matrix) and the crate the values.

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

/// The reader of an input that the layer wrote (`Input` of `ts/flat.ts`), an argument of
/// `operation`: the numbers, read in order from the first.
pub(crate) struct Input<'a> {
    data: &'a [f64],
    at: usize,
    operation: &'static str,
}

impl<'a> Input<'a> {
    /// The value of the whole input `data` of `operation`, read by `value`: a refusal of the kind
    /// `Error` where the numbers read are not all the numbers written, which no input of a caller
    /// causes.
    pub(crate) fn read<T>(
        data: &'a [f64],
        operation: &'static str,
        value: impl FnOnce(&mut Self) -> Result<T, Refusal>,
    ) -> Result<T, Refusal> {
        let mut r = Self {
            data,
            at: 0,
            operation,
        };
        let out = value(&mut r)?;
        if r.at == data.len() {
            Ok(out)
        } else {
            Err(Refusal::Mismatch(format!(
                "symcrys: an input of {} numbers was read as {} by {operation}: the layer and the \
                 native module of the package do not match",
                data.len(),
                r.at
            )))
        }
    }

    /// The operation whose input it reads.
    pub(crate) fn operation(&self) -> &'static str {
        self.operation
    }

    /// The next number; 0 past the end, which [`Input::read`] then refuses.
    pub(crate) fn number(&mut self) -> f64 {
        let x = self.data.get(self.at).copied().unwrap_or(0.0);
        self.at = self.at.saturating_add(1);
        x
    }

    /// The next integer, which the layer checked: an integer within ±(2⁵³ − 1).
    pub(crate) fn integer(&mut self) -> i64 {
        // Exact for the integers the layer writes; the cast saturates for anything else, which
        // `Input::read` refuses as a mismatch where it makes the numbers read differ.
        #[allow(clippy::cast_possible_truncation)]
        let n = self.number() as i64;
        n
    }

    /// The next boolean.
    pub(crate) fn boolean(&mut self) -> bool {
        self.number() != 0.0
    }

    /// The next length: the number of the entries that follow, each of one number at least. A
    /// length that is no count of the numbers left marks the input read past its end.
    pub(crate) fn length(&mut self) -> usize {
        let x = self.number();
        let left = self.data.len().saturating_sub(self.at);
        // A count of the numbers in memory, below 2³² in WebAssembly and below 2⁵³ on any host.
        #[allow(clippy::cast_precision_loss)]
        if x >= 0.0 && x.fract() == 0.0 && x <= left as f64 {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let n = x as usize;
            n
        } else {
            self.at = usize::MAX;
            0
        }
    }

    /// The next text, as its UTF-16 code units, an unpaired surrogate replaced.
    pub(crate) fn text(&mut self) -> String {
        let n = self.length();
        let units: Vec<u16> = (0..n)
            .map(|_| {
                // A code unit the layer wrote, from 0 to 65535.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let unit = self.number() as u16;
                unit
            })
            .collect();
        String::from_utf16_lossy(&units)
    }

    /// The next rational, its numerator and its denominator made a rational by the crate, which
    /// refuses a zero denominator.
    pub(crate) fn rational(&mut self) -> Result<Rational, Refusal> {
        let n = self.integer();
        let d = self.integer();
        Rational::new(n, d).map_err(Refusal::of(self.operation))
    }

    /// The next list, each entry read by `entry`.
    pub(crate) fn list<T>(
        &mut self,
        mut entry: impl FnMut(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Vec<T>, Refusal> {
        let n = self.length();
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(entry(self)?);
        }
        Ok(out)
    }

    /// The next option: `None` for none, else the value read by `value`.
    pub(crate) fn option<T>(
        &mut self,
        value: impl FnOnce(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Option<T>, Refusal> {
        if self.boolean() {
            value(self).map(Some)
        } else {
            Ok(None)
        }
    }

    /// The next list of numbers.
    pub(crate) fn numbers(&mut self) -> Vec<f64> {
        let n = self.length();
        let start = self.at.min(self.data.len());
        let end = start.saturating_add(n).min(self.data.len());
        self.at = self.at.saturating_add(n);
        self.data[start..end].to_vec()
    }

    /// The next list of integers.
    pub(crate) fn integers(&mut self) -> Vec<i64> {
        let n = self.length();
        (0..n).map(|_| self.integer()).collect()
    }

    /// The next list of rationals.
    pub(crate) fn rationals(&mut self) -> Result<Vec<Rational>, Refusal> {
        self.list(Self::rational)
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

    #[test]
    fn an_input_is_read_in_the_order_it_is_written() {
        // A list of two options of rationals, a text and the rows of a matrix.
        let data = [
            2.0, 1.0, 2.0, 1.0, 2.0, -6.0, 4.0, 0.0, 2.0, 97.0, 8722.0, 2.0, 2.0, 1.0, -2.0, 0.0,
        ];
        let read = Input::read(&data, OPERATION, |r| {
            let options = r.list(|r| r.option(Input::rationals))?;
            let text = r.text();
            let rows = r.list(|r| Ok(r.integers()))?;
            Ok((options, text, rows))
        });
        let half = Rational::new(1, 2).expect("1/2 is a rational");
        let minus = Rational::new(-3, 2).expect("-3/2 is a rational");
        let Ok((options, text, rows)) = read else {
            panic!("the input is read");
        };
        assert_eq!(options, vec![Some(vec![half, minus]), None]);
        assert_eq!(text, "a\u{2212}");
        assert_eq!(rows, vec![vec![1, -2], vec![]]);
    }

    #[test]
    fn a_rational_is_made_by_the_crate() {
        let data = [1.0, 1.0, 0.0];
        assert!(matches!(
            Input::read(&data, OPERATION, Input::rationals),
            Err(Refusal::Crate {
                operation: OPERATION,
                ..
            })
        ));
    }

    #[test]
    fn an_input_not_read_as_written_is_refused() {
        // Numbers left over, a list longer than the numbers left, a length that is no count, and
        // numbers read past the end.
        let refused = |data: &[f64]| {
            matches!(
                Input::read(data, OPERATION, |r| Ok(r.numbers())),
                Err(Refusal::Mismatch(_))
            )
        };
        assert!(refused(&[1.0, 5.0, 6.0]));
        assert!(refused(&[3.0, 5.0]));
        assert!(refused(&[-1.0]));
        assert!(refused(&[0.5, 1.0]));
        assert!(refused(&[f64::NAN]));
        assert!(refused(&[]));
        assert!(matches!(
            Input::read(&[2.0], OPERATION, |r| Ok((r.number(), r.number()))),
            Err(Refusal::Mismatch(_))
        ));
        assert!(Input::read(&[2.0, 5.0, 6.0], OPERATION, |r| Ok(r.numbers())).is_ok());
    }
}

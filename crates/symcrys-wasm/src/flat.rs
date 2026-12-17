//! The results of the native module as flat data (`crates/MAPPING.md`, decision 20): the numbers
//! of a result in one `Float64Array`, in the order in which the reader of the layer in TypeScript
//! (`ts/flat.ts`) reads them back and reshapes them into the values of the package. One encoding
//! for every result: a number as it is (an integer of a result is checked within ±(2⁵³ − 1)
//! where it is made, `crate::boundary`), a boolean as 0 or 1, a text as its length in UTF-16 code
//! units and the units, a list as its length and its entries, an option as 0 for none or 1 and
//! the value, a rational as its numerator and its denominator, a struct as its fields in order.
//! The encoding writes the values the crate gave and nothing else: no field is derived, and the
//! reader reads exactly what is written.

use crate::conversion::Parts;
use crate::names::{Member, Named};

/// The numbers of a result, in the order its reader reads them.
#[derive(Default)]
pub(crate) struct Flat(Vec<f64>);

/// A value of a result, written into the numbers of a [`Flat`] result.
pub(crate) trait Encode {
    /// Writes the value.
    fn encode(&self, out: &mut Flat);
}

impl Flat {
    /// The numbers of `value`, a whole result.
    pub(crate) fn of<T: Encode + ?Sized>(value: &T) -> Vec<f64> {
        let mut out = Self::default();
        value.encode(&mut out);
        out.0
    }

    /// Writes a number.
    pub(crate) fn number(&mut self, x: f64) {
        self.0.push(x);
    }

    /// Writes a length, the number of the entries that follow.
    pub(crate) fn length(&mut self, n: usize) {
        // Exact: the length of data in memory, below 2³² in WebAssembly and below 2⁵³ on any host.
        #[allow(clippy::cast_precision_loss)]
        self.0.push(n as f64);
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

impl Encode for str {
    fn encode(&self, out: &mut Flat) {
        out.length(self.encode_utf16().count());
        out.0.extend(self.encode_utf16().map(f64::from));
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

impl Encode for Parts {
    fn encode(&self, out: &mut Flat) {
        out.number(self.numerator);
        out.number(self.denominator);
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

    #[test]
    fn a_text_is_its_length_in_utf16_units_and_the_units() {
        // `−` (U+2212) is one unit, `𝑥` (U+1D465) two.
        assert_eq!(Flat::of("a−𝑥"), vec![4.0, 97.0, 8722.0, 55349.0, 56421.0]);
        assert_eq!(Flat::of(""), vec![0.0]);
    }

    #[test]
    fn lists_options_and_pairs_are_written_in_order() {
        let value: (Vec<Option<f64>>, bool) = (vec![Some(-0.5), None], true);
        assert_eq!(Flat::of(&value), vec![2.0, 1.0, -0.5, 0.0, 1.0]);
        let rows: Vec<Vec<f64>> = vec![vec![1.0, 2.0], vec![]];
        assert_eq!(Flat::of(&rows), vec![2.0, 2.0, 1.0, 2.0, 0.0]);
    }
}

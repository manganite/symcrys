//! The kinds of tensors and the named properties as text, with the names of
//! `docs/conventions.md`, "Tensors".

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};
use crate::tensor::{
    IntrinsicSymmetry, MagneticTensorProperty, TensorKind, TensorProperty, TimeParity,
};

/// The operation of an error made in this module, which the public method that the caller
/// called names after itself.
const OPERATION: &str = "reading of a name of tensors";

/// `what` followed by the names it may be: `a kind of tensor: polar or axial`.
fn one_of(what: &str, names: &[&str]) -> String {
    match names {
        [] => what.to_string(),
        [one] => format!("{what}: {one}"),
        [rest @ .., last] => format!("{what}: {} or {last}", rest.join(", ")),
    }
}

/// Names and values of a small enum, as text both ways.
macro_rules! names {
    ($t:ty, $what:literal, [$($v:path => $name:literal),* $(,)?]) => {
        impl fmt::Display for $t {
            /// The name of `docs/conventions.md`, "Tensors".
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(match self { $($v => $name),* })
            }
        }

        impl FromStr for $t {
            type Err = Error;

            /// Reads the name [`Display`](fmt::Display) writes, spaces around it allowed.
            ///
            /// # Errors
            ///
            /// [`Error::Parse`] for any other text.
            fn from_str(text: &str) -> Result<Self> {
                crate::error::named(concat!(stringify!($t), "::from_str"), || match text.trim() {
                    $($name => Ok($v),)*
                    _ => Err(Error::Parse {
                        operation: OPERATION,
                        input: text.to_string(),
                        expected: one_of($what, &[$($name),*]).into(),
                    }),
                })
            }
        }
    };
}

names!(TensorKind, "a kind of tensor", [TensorKind::Polar => "polar", TensorKind::Axial => "axial"]);
names!(TimeParity, "a parity under time reversal", [TimeParity::Even => "even", TimeParity::Odd => "odd"]);
names!(IntrinsicSymmetry, "an intrinsic symmetry", [
    IntrinsicSymmetry::General => "general",
    IntrinsicSymmetry::SymmetricFirstPair => "symmetric-first-pair",
    IntrinsicSymmetry::SymmetricLastPair => "symmetric-last-pair",
    IntrinsicSymmetry::TotallySymmetric => "totally-symmetric",
    IntrinsicSymmetry::Antisymmetric => "antisymmetric",
    IntrinsicSymmetry::SymmetricPairs => "symmetric-pairs",
    IntrinsicSymmetry::SymmetricPairsExchangeable => "symmetric-pairs-exchangeable",
]);
names!(TensorProperty, "a time-even tensor property", [
    TensorProperty::Pyroelectric => "pyroelectric",
    TensorProperty::Ferroaxial => "ferroaxial",
    TensorProperty::Gyrotropic => "gyrotropic",
    TensorProperty::Piezoelectric => "piezoelectric",
]);
names!(MagneticTensorProperty, "a tensor property", [
    MagneticTensorProperty::Pyroelectric => "pyroelectric",
    MagneticTensorProperty::Ferroaxial => "ferroaxial",
    MagneticTensorProperty::Gyrotropic => "gyrotropic",
    MagneticTensorProperty::Piezoelectric => "piezoelectric",
    MagneticTensorProperty::Ferrotoroidic => "ferrotoroidic",
    MagneticTensorProperty::Ferromagnetic => "ferromagnetic",
    MagneticTensorProperty::Magnetoelectric => "magnetoelectric",
    MagneticTensorProperty::Piezomagnetic => "piezomagnetic",
]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_reads_back() {
        for p in TensorProperty::ALL {
            assert_eq!(p.to_string().parse(), Ok(p));
            assert_eq!(MagneticTensorProperty::from(p).to_string(), p.to_string());
        }
        for p in MagneticTensorProperty::ALL {
            assert_eq!(p.to_string().parse(), Ok(p));
        }
        // A time-odd property is no property of the crystal classes.
        assert!("ferromagnetic".parse::<TensorProperty>().is_err());
        for i in IntrinsicSymmetry::ALL {
            assert_eq!(i.to_string().parse(), Ok(i));
        }
        for k in [TensorKind::Polar, TensorKind::Axial] {
            assert_eq!(k.to_string().parse(), Ok(k));
        }
        for t in [TimeParity::Even, TimeParity::Odd] {
            assert_eq!(t.to_string().parse(), Ok(t));
        }
        // Names of other conventions are no names here.
        for bad in ["i", "c", "ij", "voigt", "Polar"] {
            assert!(
                bad.parse::<TimeParity>().is_err() && bad.parse::<IntrinsicSymmetry>().is_err()
            );
            assert!(bad.parse::<TensorKind>().is_err());
        }
    }

    /// The names an error of parsing lists, after the description of what was expected.
    fn listed<T: FromStr<Err = Error>>() -> Vec<String> {
        match "?".parse::<T>() {
            Err(Error::Parse { expected, .. }) => expected
                .split_once(": ")
                .expect("a description, then the names")
                .1
                .split(", ")
                .flat_map(|part| part.split(" or "))
                .map(str::to_string)
                .collect(),
            other => panic!("not a parse error: {:?}", other.err()),
        }
    }

    #[test]
    fn an_error_of_parsing_lists_the_names_in_the_order_of_kinds_of_tensors() {
        assert_eq!(
            listed::<IntrinsicSymmetry>(),
            Vec::from(IntrinsicSymmetry::ALL.map(|i| i.to_string()))
        );
        assert_eq!(
            listed::<TensorProperty>(),
            Vec::from(TensorProperty::ALL.map(|p| p.to_string()))
        );
        assert_eq!(
            listed::<MagneticTensorProperty>(),
            Vec::from(MagneticTensorProperty::ALL.map(|p| p.to_string()))
        );
    }
}

//! The kinds of tensors and the named properties as text, with the names of symcrys.

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};
use crate::tensor::{IntrinsicSymmetry, TensorKind, TensorProperty, TimeParity};

/// Names and values of a small enum, as text both ways.
macro_rules! names {
    ($t:ty, $what:literal, [$($v:path => $name:literal),* $(,)?]) => {
        impl fmt::Display for $t {
            /// The name of symcrys.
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
                match text.trim() {
                    $($name => Ok($v),)*
                    _ => Err(Error::Parse {
                        input: text.to_string(),
                        expected: concat!($what, ": ", $($name, " "),*).trim_end().into(),
                    }),
                }
            }
        }
    };
}

names!(TensorKind, "polar or axial", [TensorKind::Polar => "polar", TensorKind::Axial => "axial"]);
names!(TimeParity, "even or odd", [TimeParity::Even => "even", TimeParity::Odd => "odd"]);
names!(IntrinsicSymmetry, "an index symmetry", [
    IntrinsicSymmetry::None => "none",
    IntrinsicSymmetry::SymmetricFirstPair => "symmetric-first-pair",
    IntrinsicSymmetry::SymmetricLastPair => "symmetric-last-pair",
    IntrinsicSymmetry::SymmetricPairs => "symmetric-pairs",
    IntrinsicSymmetry::SymmetricPairsExchangeable => "symmetric-pairs-exchangeable",
    IntrinsicSymmetry::Antisymmetric => "antisymmetric",
    IntrinsicSymmetry::TotallySymmetric => "totally-symmetric",
]);
names!(TensorProperty, "a tensor property", [
    TensorProperty::Pyroelectric => "pyroelectric",
    TensorProperty::Ferroaxial => "ferroaxial",
    TensorProperty::Piezoelectric => "piezoelectric",
    TensorProperty::Gyrotropic => "gyrotropic",
    TensorProperty::Ferromagnetic => "ferromagnetic",
    TensorProperty::Ferrotoroidic => "ferrotoroidic",
    TensorProperty::Magnetoelectric => "magnetoelectric",
    TensorProperty::Piezomagnetic => "piezomagnetic",
]);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_reads_back() {
        for p in TensorProperty::ALL {
            assert_eq!(p.to_string().parse(), Ok(p));
        }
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
}

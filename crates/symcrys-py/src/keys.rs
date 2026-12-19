//! The keys of the families (`crates/MAPPING.md`, rule K): each an `enum.Enum` of the layer in
//! Python, whose members are generated from `crates/members.txt` with the symbols that the crate
//! writes as their values. A key is made from any text that the crate reads as its family's key
//! (`FromStr`): the crate reads the text, and the member is the one whose value is the symbol that
//! the crate writes of the key it read.

use std::str::FromStr;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::{Bound, PyAny, PyResult};
use pyo3::pyfunction;
use pyo3::types::{PyString, PyStringMethods};
use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;

use crate::boundary::{Of, Refusal, type_name};

/// The symbol that the crate writes of the key of the family `K` that it reads in `text`, refused
/// as the crate refuses the text, in the constructor of the class `family`.
fn symbol<K>(text: &str, family: &'static str) -> Result<String, Refusal>
where
    K: FromStr<Err = symcrys::Error> + std::fmt::Display,
{
    text.parse::<K>().of(family).map(|key| key.to_string())
}

/// The symbol that the crate writes of the key of the family `family` (the name of its class:
/// `CrystalClass`, `PlaneGroup`, …) that it reads in `text`: the value of the member that the
/// constructor of the class gives for `text` (`CrystalClass("4/m 2/m 2/m")`).
#[pyfunction]
pub(crate) fn read_key(family: &str, text: &Bound<'_, PyAny>) -> PyResult<String> {
    let Ok(text) = text.cast::<PyString>() else {
        return Err(PyTypeError::new_err(format!(
            "{family}: the symbol must be a str, not {}",
            type_name(text)
        )));
    };
    let text = text.to_str()?;
    // The key types, each named as its class in Python, which names the operation of a refusal
    // (the class for a constructor, rule X).
    macro_rules! families {
        ($($key:ident),* $(,)?) => {
            match family {
                $(stringify!($key) => symbol::<$key>(text, stringify!($key)),)*
                _ => {
                    return Err(PyTypeError::new_err(format!(
                        "no family of the package: {family}"
                    )));
                }
            }
        };
    }
    Ok(families!(
        CrystalClass,
        MagneticPointGroup,
        BlackWhitePointGroup,
        PlanePointGroup,
        PlaneGroup,
        FriezeGroup,
        LinePointGroup,
        LineGroup,
    )?)
}

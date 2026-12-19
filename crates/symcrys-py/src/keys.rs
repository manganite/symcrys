//! The keys of the families (`crates/MAPPING.md`, rule K): each an `enum.Enum` of the layer in
//! Python, whose members are generated from `crates/members.txt` in the order of `ALL`, with the
//! symbols that the crate writes as their values. A key crosses the boundary as its position in
//! `ALL` (decision 23): the layer passes the position of a member, which the native module takes
//! as the key at that position, and reads a position that the native module gives as the member
//! at it.

use std::cmp::Ordering;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::{Bound, PyAny, PyResult};
use pyo3::pyfunction;
use pyo3::types::{PyString, PyStringMethods};
use symcrys::CatalogueKey;
use symcrys::crystal_classes::CrystalClass;
use symcrys::frieze_groups::FriezeGroup;
use symcrys::line_groups::LineGroup;
use symcrys::line_point_groups::LinePointGroup;
use symcrys::magnetic_point_groups::{BlackWhitePointGroup, MagneticPointGroup};
use symcrys::plane_groups::PlaneGroup;
use symcrys::plane_point_groups::PlanePointGroup;

use crate::boundary::{Of, type_name};

/// Runs `$body` with `$K` the key type of the family named `$family`, the name of its class in
/// Python, and `$OPERATION` that name; the families are listed here once.
macro_rules! by_family {
    ($family:expr, |$K:ident, $OPERATION:ident| $body:expr) => {
        match $family {
            "CrystalClass" => by_family!(@ CrystalClass, $K, $OPERATION, $body),
            "MagneticPointGroup" => by_family!(@ MagneticPointGroup, $K, $OPERATION, $body),
            "BlackWhitePointGroup" => by_family!(@ BlackWhitePointGroup, $K, $OPERATION, $body),
            "PlanePointGroup" => by_family!(@ PlanePointGroup, $K, $OPERATION, $body),
            "PlaneGroup" => by_family!(@ PlaneGroup, $K, $OPERATION, $body),
            "FriezeGroup" => by_family!(@ FriezeGroup, $K, $OPERATION, $body),
            "LinePointGroup" => by_family!(@ LinePointGroup, $K, $OPERATION, $body),
            "LineGroup" => by_family!(@ LineGroup, $K, $OPERATION, $body),
            other => Err(PyTypeError::new_err(format!("no family of the package: {other}"))),
        }
    };
    (@ $key:ident, $K:ident, $OPERATION:ident, $body:expr) => {{
        type $K = $key;
        const $OPERATION: &str = stringify!($key);
        $body
    }};
}

/// The key of the family `K` at the position `position` in `ALL`, which the layer passes; another
/// position is no member's, which no caller passes.
fn at<K: CatalogueKey>(position: usize) -> PyResult<K> {
    K::ALL
        .get(position)
        .copied()
        .ok_or_else(|| PyValueError::new_err(format!("no key at the position {position}")))
}

/// The position in `ALL` of the key of the family `family` (the name of its class: `CrystalClass`,
/// `PlaneGroup`, …) that the crate reads in `text`: the member that the constructor of the class
/// gives for `text` (`CrystalClass("4/m 2/m 2/m")`), refused as the crate refuses the text, the
/// operation named as the class (a constructor, rule X).
#[pyfunction]
pub(crate) fn read_key(family: &str, text: &Bound<'_, PyAny>) -> PyResult<usize> {
    let Ok(text) = text.cast::<PyString>() else {
        return Err(PyTypeError::new_err(format!(
            "{family}: the symbol must be a str, not {}",
            type_name(text)
        )));
    };
    let text = text.to_str()?;
    by_family!(family, |K, OPERATION| {
        Ok(text.parse::<K>().of(OPERATION)?.ordinal())
    })
}

/// The crate's order of the keys of the family `family` at the positions `a` and `b`: -1, 0 or 1
/// (`<`, `<=`, `>`, `>=` of the class).
#[pyfunction]
pub(crate) fn key_compare(family: &str, a: usize, b: usize) -> PyResult<i32> {
    // A refusal of no operation: the positions are those of the members of the layer.
    by_family!(family, |K, _OPERATION| {
        Ok(match at::<K>(a)?.cmp(&at::<K>(b)?) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        })
    })
}

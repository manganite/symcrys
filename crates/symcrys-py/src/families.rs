//! The families of the catalogue that the package binds, listed once (`crates/MAPPING.md`,
//! decision 23): the table [`every_family!`], of which every dispatch of the native module over the
//! families, of a key by the name of its class and of a setting by its family, and every list of
//! them is made.

use pyo3::PyErr;
use pyo3::exceptions::PyTypeError;

/// The families the package binds, each as `Name => module, dimension, kind, query`: the key type
/// `Name` of the module `module` of the crate, whose class `Name` the module `symcrys.module` of
/// the package exports (decision 1); the dimension of its groups; the kind `point` for the point
/// groups without time reversal, `magnetic` for the magnetic point groups and `affine` for the
/// groups with translations; the query the criteria of the selection of a setting
/// (`SettingQuery`), the `symbol` only or the symbol, the `axes` and the unique axis of the point
/// groups of space; and the key of the black-and-white point groups, the kind `subset of` the
/// family whose keys it names, a subset of the magnetic point groups that ITC names, with a key
/// type of its own that converts into the family's (GUIDE.md §4, "No duplicates") and no
/// settings, the query `none`. The one list of them, of which every dispatch over the families of
/// the native module and every list of them is made, passed as the first argument to the macro
/// `$m` of this crate, named by its path in the crate, before `$args`.
macro_rules! every_family {
    ($($m:ident)::+ $(, $($args:tt)*)?) => {
        $crate::$($m)::+! {[
            CrystalClass => crystal_classes, 3, point, axes;
            MagneticPointGroup => magnetic_point_groups, 3, magnetic, axes;
            PlanePointGroup => plane_point_groups, 2, point, symbol;
            LinePointGroup => line_point_groups, 1, point, symbol;
            PlaneGroup => plane_groups, 2, affine, symbol;
            FriezeGroup => frieze_groups, 2, affine, symbol;
            LineGroup => line_groups, 1, affine, symbol;
            BlackWhitePointGroup => magnetic_point_groups, 3, subset of MagneticPointGroup, none;
        ] $(, $($args)*)?}
    };
}
pub(crate) use every_family;

/// Defines [`family_served!`] of the list, `$d` the token `$` of the macro it defines.
macro_rules! families_served {
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $d:tt
    ) => {
        /// [`served!`] of the family of the list named `$name`, by its kind, its dimension and its
        /// query: whether the families `$families` serve it.
        macro_rules! family_served {
            $(($name, $d families:ident, $d yes:expr, $d no:expr) => {
                $crate::families::served!(
                    $d families, $kind $(of $whole)?, $n, $query, $d yes, $d no
                )
            };)+
        }
        pub(crate) use family_served;
    };
}
pub(crate) use families_served;

every_family!(families::families_served, $);

/// Calls the macro `$m` of this crate, named by its path in the crate, with the families of the
/// list that have settings, every kind but `subset`, in their order, before `$args`.
macro_rules! settled {
    ([$($table:tt)*], $($m:ident)::+ $(, $($args:tt)*)?) => {
        $crate::families::settled! {@ [] [$($table)*] $($m)::+ $(, $($args)*)?}
    };
    (@ [$($kept:tt)*] [] $($m:ident)::+ $(, $($args:tt)*)?) => {
        $crate::$($m)::+! {[$($kept)*] $(, $($args)*)?}
    };
    (
        @ [$($kept:tt)*]
        [$name:ident => $module:ident, $n:tt, subset of $whole:ident, $query:ident; $($rest:tt)*]
        $($m:ident)::+ $(, $($args:tt)*)?
    ) => {
        $crate::families::settled! {@ [$($kept)*] [$($rest)*] $($m)::+ $(, $($args)*)?}
    };
    (
        @ [$($kept:tt)*]
        [$name:ident => $module:ident, $n:tt, $kind:ident, $query:ident; $($rest:tt)*]
        $($m:ident)::+ $(, $($args:tt)*)?
    ) => {
        $crate::families::settled! {
            @ [$($kept)* $name => $module, $n, $kind, $query;] [$($rest)*] $($m)::+ $(, $($args)*)?
        }
    };
}
pub(crate) use settled;

/// `$yes` where a family of the kind `$kind`, the dimension `$n` and the query `$query` is among
/// the families that a call serves, `$families`, else `$no`: the `keys` of every entry of the
/// list; `every` family with settings; the `point` groups, magnetic or not, or those without time
/// reversal (`plain_point`); the families without time reversal (`plain`); the `magnetic` point
/// groups, or the keys of the magnetic point groups (`magnetic_keys`): those of the magnetic
/// families and of their subsets; the `affine` groups (with translations); the point groups of
/// `space`; the families with settings of the plane and of space (`plane_or_space`), or their
/// point groups (`point_plane_or_space`); those whose query has the axes (`axes_query`).
macro_rules! served {
    (keys, $kind:ident $(of $whole:ident)?, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (every, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain_point, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain, point, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plain, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic_keys, magnetic, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (magnetic_keys, subset of $whole:ident, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $crate::families::family_served!($whole, magnetic_keys, $yes, $no)
    };
    (affine, affine, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (space, point, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (space, magnetic, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, point, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, magnetic, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, affine, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, point, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, magnetic, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (plane_or_space, affine, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point_plane_or_space, point, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point_plane_or_space, magnetic, 2, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point_plane_or_space, point, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (point_plane_or_space, magnetic, 3, $query:ident, $yes:expr, $no:expr) => {
        $yes
    };
    (axes_query, $kind:ident $(of $whole:ident)?, $n:tt, axes, $yes:expr, $no:expr) => {
        $yes
    };
    ($families:ident, $kind:ident $(of $whole:ident)?, $n:tt, $query:ident, $yes:expr, $no:expr) => {
        $no
    };
}
pub(crate) use served;

/// Runs `$body` with `$K` the key type of the family whose class the layer names `$family`, and
/// `$OPERATION` the method `$method` as the caller called it (`CrystalClass.order`), for the
/// families of the list that the method serves (`$families`, [`served!`]); the layer calls a
/// method only for the families whose classes have it, and another family is a `TypeError`
/// ([`no_family`]).
macro_rules! by_key {
    ($family:expr, $method:literal, $families:ident, |$K:ident, $OPERATION:ident| $body:expr) => {
        $crate::families::every_family!(
            families::on_key,
            $family,
            $method,
            $families,
            |$K, $OPERATION| $body
        )
    };
}
pub(crate) use by_key;

/// [`by_key!`] over the list.
macro_rules! on_key {
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+],
        $family:expr, $method:literal, $families:ident, |$K:ident, $OPERATION:ident| $body:expr
    ) => {
        match $family {
            $(stringify!($name) => $crate::families::served!($families, $kind $(of $whole)?, $n, $query, {
                type $K = symcrys::$module::$name;
                #[allow(dead_code)]
                const $OPERATION: &str = concat!(stringify!($name), ".", $method);
                $body
            }, Err($crate::families::no_family($method, stringify!($name)))),)+
            other => Err($crate::families::no_family($method, other)),
        }
    };
}
pub(crate) use on_key;

/// The refusal of the method `method` for a family whose class does not have it, which the layer
/// never asks.
pub(crate) fn no_family(method: &str, family: &str) -> PyErr {
    PyTypeError::new_err(format!(
        "no family of the package with the method {method}: {family}"
    ))
}

/// The names of the classes of the families of the list that `$families` serves ([`served!`]),
/// in their order, of all of them or of those in which `$reads` holds of their key type `$K`.
macro_rules! families_where {
    ([$($table:tt)*], $families:ident) => {
        $crate::families::families_where!([$($table)*], $families, |_K| true)
    };
    (
        [$($name:ident => $module:ident, $n:tt, $kind:ident $(of $whole:ident)?, $query:ident;)+], $families:ident,
        |$K:ident| $reads:expr
    ) => {{
        let mut found: Vec<&'static str> = Vec::new();
        $($crate::families::served!($families, $kind $(of $whole)?, $n, $query, {
            #[allow(dead_code)]
            type $K = symcrys::$module::$name;
            if $reads {
                found.push(stringify!($name));
            }
        }, ());)+
        found
    }};
}
pub(crate) use families_where;

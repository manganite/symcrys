//! The questions of points of a setting for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Site symmetry, orbits and Wyckoff positions"): the site symmetry and the
//! orbit of a point, its Wyckoff position, the Wyckoff positions of a setting and the distances of
//! a point to them, under a point group or a group with translations. A point passes the boundary
//! exact, as the parts of its rationals, or in floating point, as the layer names it (`kind`);
//! every answer is the crate's.

use symcrys::{
    MagneticWyckoffPosition, MetricTensors, Points, Tolerance, WyckoffDistanceOptions,
    WyckoffPosition,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::entries;
use crate::boundary::{Refusal, tolerance};
use crate::flat::{Encode, Flat, Input};
use crate::settings::{by_setting, setting_of};
use crate::vectors::{Coefficients, Fixed};

/// The point that a caller passes to `operation` as the coordinates `x` of the kind `kind`
/// (`exact` or `float`), in the dimension `N`, with the tolerance of its options: refused with a
/// `TypeError` for an exact point with a tolerance, which the crate takes with a point in floating
/// point only.
pub(crate) fn point<const N: usize>(
    kind: &JsValue,
    x: &[f64],
    options_tolerance: &JsValue,
    operation: &'static str,
) -> Result<(Fixed<N>, Option<f64>), Refusal> {
    let fixed =
        Coefficients::read(kind, x, "the point", operation)?.fixed::<N>("the point", operation)?;
    let tolerance = tolerance(options_tolerance, operation)?;
    match fixed {
        Fixed::Indices(_) => Err(Refusal::Type(format!(
            "{operation}: the point is an array of coordinates, not indices"
        ))),
        Fixed::Exact(_) if tolerance.is_some() => Err(Refusal::Type(format!(
            "{operation}: an exact point is decided exactly: pass a tolerance with a point in \
             floating point only"
        ))),
        fixed => Ok((fixed, tolerance)),
    }
}

/// The tolerance of points that a caller passes to `operation`, the crate's default for none.
pub(crate) fn points_tolerance(
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<Tolerance<Points>, Refusal> {
    tolerance.map_or(Ok(Tolerance::default()), |t| {
        Tolerance::try_from(t).map_err(Refusal::of(operation))
    })
}

/// `siteSymmetry(x, { tolerance })` of `Setting`: the site symmetry of an exact point or of a
/// point in floating point within the tolerance, under a point group or a group with translations.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_site_symmetry_point(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] x: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "siteSymmetry", every, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => Flat::of(
                &setting.site_symmetry(v).map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Float(v), t) => Flat::of(
                &setting
                    .site_symmetry_with(v, points_tolerance(t, OPERATION)?)
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        })
    })
}

/// `orbit(x, { tolerance })` of `Setting`: the orbit of an exact point, or of a point in floating
/// point set onto its Wyckoff position within the tolerance.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_orbit_point(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] x: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "orbit", every, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => entries(
                &setting.orbit(v).map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Float(v), t) => entries(
                &setting
                    .orbit_with(v, points_tolerance(t, OPERATION)?)
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        })
    })
}

/// A Wyckoff position as a result: its letter, its multiplicity, the oriented symbol of its site
/// symmetry, its coordinates and the operations of the site symmetry of its first coordinates.
impl<const N: usize> Encode for WyckoffPosition<N> {
    fn encode(&self, out: &mut Flat) {
        self.letter().encode_utf8(&mut [0; 4]).encode(out);
        self.multiplicity().encode(out);
        self.site_symmetry_symbol().encode(out);
        self.coordinates().encode(out);
        self.site_symmetry_operations().encode(out);
    }
}

/// A Wyckoff position of a magnetic point group as a result: the fields of a Wyckoff position,
/// then the moments, one integer matrix per coordinate.
impl<const N: usize> Encode for MagneticWyckoffPosition<N> {
    fn encode(&self, out: &mut Flat) {
        self.letter().encode_utf8(&mut [0; 4]).encode(out);
        self.multiplicity().encode(out);
        self.site_symmetry_symbol().encode(out);
        self.coordinates().encode(out);
        self.site_symmetry_operations().encode(out);
        self.moments().encode(out);
    }
}

/// `wyckoffPosition(x, { tolerance })` of `Setting`: the Wyckoff position of an exact point, or
/// the one a point in floating point lies on within the tolerance.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_wyckoff_position(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] x: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "wyckoffPosition", every, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        let position = match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => setting
                .wyckoff_position(v)
                .map_err(Refusal::of(OPERATION))?,
            (Fixed::Float(v), t) => setting
                .wyckoff_position_with(v, points_tolerance(t, OPERATION)?)
                .map_err(Refusal::of(OPERATION))?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        };
        Ok(Flat::of(position, OPERATION)?)
    })
}

/// `wyckoffPositions()` of `Setting`: the Wyckoff positions, the general position first.
///
/// # Errors
///
/// The refusals of the boundary for the key and the number of an instance that is none.
#[wasm_bindgen]
pub fn setting_wyckoff_positions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "wyckoffPositions", every, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        Ok(Flat::of(setting.wyckoff_positions(), OPERATION)?)
    })
}

/// The distance of a point to a Wyckoff position as a result: the position, the point of it
/// nearest to the point given, and the distance, a rational or a number.
fn distances<const N: usize, P: Encode, D: Encode>(
    list: &[symcrys::WyckoffDistance<N, P, D>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    struct Entry<'a, const N: usize, P, D>(&'a symcrys::WyckoffDistance<N, P, D>);
    impl<const N: usize, P: Encode, D: Encode> Encode for Entry<'_, N, P, D> {
        fn encode(&self, out: &mut Flat) {
            self.0.position.encode(out);
            self.0.point.encode(out);
            self.0.distance.encode(out);
        }
    }
    Flat::of(&list.iter().map(Entry).collect::<Vec<_>>(), operation)
}

/// The options of the distances of a point in floating point: the lattice basis, a `LatticeBasis`
/// of the package whose rows the layer passes, and the tolerance of the metric.
fn distance_options<const N: usize>(
    basis: Option<Vec<Vec<f64>>>,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<WyckoffDistanceOptions<N>, Refusal> {
    let mut options = WyckoffDistanceOptions::default();
    if let Some(rows) = basis {
        options =
            options.lattice_basis(crate::lattice::lattice::<N>(rows, "the basis", operation)?);
    }
    if let Some(t) = tolerance {
        options = options
            .tolerance(Tolerance::<MetricTensors>::try_from(t).map_err(Refusal::of(operation))?);
    }
    Ok(options)
}

/// `wyckoffDistances(point, { latticeBasis, tolerance })` of `Setting`: the distance of a point to
/// every Wyckoff position, exact for an exact point, in floating point (with a lattice basis,
/// Euclidean in its metric) for one in floating point.
///
/// # Errors
///
/// The refusals of the boundary for the key, the number, the point and the basis; a `TypeError` for
/// an exact point with options; a `RangeError` for a point or basis of another dimension; the
/// crate's refusals.
#[wasm_bindgen]
pub fn setting_wyckoff_distances(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] number: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] x: &[f64],
    #[wasm_bindgen(unchecked_param_type = "Float64Array")] options_basis: &[f64],
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_setting!(family, "wyckoffDistances", plain, |K, N, OPERATION| {
        let setting = setting_of!(K, key, number, OPERATION);
        // The lattice basis of the options, an option of the rows of the basis of a `LatticeBasis`.
        let basis = Input::read(options_basis, OPERATION, |r| {
            r.option(|r| r.list(|r| Ok(r.numbers())))
        })?;
        Ok(match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => {
                if basis.is_some() {
                    return Err(Refusal::Type(format!(
                        "{OPERATION}: an exact point is measured per coordinate: pass a lattice \
                         basis with a point in floating point only"
                    ))
                    .into());
                }
                distances(
                    &setting
                        .wyckoff_distances(v)
                        .map_err(Refusal::of(OPERATION))?,
                    OPERATION,
                )?
            }
            (Fixed::Float(v), t) => distances(
                &setting
                    .wyckoff_distances_with(v, distance_options::<N>(basis, t, OPERATION)?)
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        })
    })
}

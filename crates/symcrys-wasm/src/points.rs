//! The questions of points of a setting for the classes of the layer in TypeScript
//! (`crates/MAPPING.md`, "Site symmetry, orbits and Wyckoff positions"): the site symmetry and the
//! orbit of a point, its Wyckoff position, the Wyckoff positions of a setting and the distances of
//! a point to them, under a point group or a group with translations. A point passes the boundary
//! exact, as the parts of its rationals, or in floating point, as the layer names it (`kind`);
//! every answer is the crate's.

use serde::Serialize;
use symcrys::{Metric, Points, Rational, Tolerance, WyckoffDistanceOptions, WyckoffPosition};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::analyses::{SiteParts, SiteValue, Value, entries, indices_result};
use crate::boundary::{Refusal, count_result, parts, tolerance};
use crate::conversion::Parts;
use crate::flat::{Encode, Flat, encode_fields};
use crate::indices::CoordinatesParts;
use crate::settings::{by_any_setting, setting_of};
use crate::vectors::{Coefficients, Fixed};

#[wasm_bindgen(typescript_custom_section)]
const POINT_PARTS: &str = r"
/** The fields of a Wyckoff position, its coordinates as the parts of `Coordinates`. */
export interface PositionParts {
  letter: string;
  multiplicity: number;
  siteSymmetrySymbol: string;
  coordinates: CoordinatesParts[];
  siteSymmetryOperations: number[];
}
/** The distance of a point to a Wyckoff position, with the point of the position nearest to it,
 * exact or in floating point. */
export interface DistanceParts {
  position: PositionParts;
  point: number[] | RationalParts[];
  distance: number | RationalParts;
}
";

/// The point that a caller passes to `operation` as the coordinates `x` of the kind `kind`
/// (`exact` or `float`), in the dimension `N`, with the tolerance of its options: refused with a
/// `TypeError` for an exact point with a tolerance, which the crate takes with a point in floating
/// point only.
pub(crate) fn point<const N: usize>(
    kind: &JsValue,
    x: &JsValue,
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
/// The refusals of the boundary for the key, the index and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_site_symmetry_point(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "siteSymmetry", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let parts = match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => SiteParts::of(
                &setting.site_symmetry(v).map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Float(v), t) => SiteParts::of(
                &setting
                    .site_symmetry_with(v, points_tolerance(t, OPERATION)?)
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        };
        Ok(Flat::of(&parts))
    })
}

/// `orbit(x, { tolerance })` of `Setting`: the orbit of an exact point, or of a point in floating
/// point set onto its Wyckoff position within the tolerance.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_orbit_point(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "orbit", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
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

/// [`WyckoffPosition`] at the boundary (`PositionParts`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PositionParts {
    letter: String,
    multiplicity: f64,
    site_symmetry_symbol: String,
    coordinates: Vec<CoordinatesParts>,
    site_symmetry_operations: Vec<f64>,
}

encode_fields!(PositionParts {
    letter,
    multiplicity,
    site_symmetry_symbol,
    coordinates,
    site_symmetry_operations
});

impl PositionParts {
    /// The parts of `p`, a result of `operation`.
    fn of<const N: usize>(
        p: &WyckoffPosition<N>,
        operation: &'static str,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            letter: p.letter().to_string(),
            multiplicity: count_result(p.multiplicity(), operation)?,
            site_symmetry_symbol: p.site_symmetry_symbol().to_owned(),
            coordinates: p
                .coordinates()
                .iter()
                .map(|c| CoordinatesParts::of(c, operation))
                .collect::<Result<_, _>>()?,
            site_symmetry_operations: indices_result(p.site_symmetry_operations(), operation)?,
        })
    }
}

/// `wyckoffPosition(x, { tolerance })` of `Setting`: the Wyckoff position of an exact point, or
/// the one a point in floating point lies on within the tolerance.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index and the point; a `RangeError` for a point
/// of another dimension; the crate's refusals.
#[wasm_bindgen]
pub fn setting_wyckoff_position(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "wyckoffPosition", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let position: &WyckoffPosition<N> = match point::<N>(kind, x, options_tolerance, OPERATION)?
        {
            (Fixed::Exact(v), _) => setting
                .wyckoff_position(v)
                .map_err(Refusal::of(OPERATION))?,
            (Fixed::Float(v), t) => setting
                .wyckoff_position_with(v, points_tolerance(t, OPERATION)?)
                .map_err(Refusal::of(OPERATION))?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        };
        Ok(Flat::of(&PositionParts::of(position, OPERATION)?))
    })
}

/// `wyckoffPositions()` of `Setting`: the Wyckoff positions, the general position first.
///
/// # Errors
///
/// The refusals of the boundary for the key and the index of an instance that is none.
#[wasm_bindgen]
pub fn setting_wyckoff_positions(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "wyckoffPositions", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        let positions: &[WyckoffPosition<N>] = setting.wyckoff_positions();
        let parts = positions
            .iter()
            .map(|p| PositionParts::of(p, OPERATION))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Flat::of(&parts))
    })
}

/// A distance at the boundary: the parts of a rational, or a number.
#[derive(Serialize)]
#[serde(untagged)]
enum Distance {
    /// Exact.
    Exact(Parts),
    /// In floating point.
    Float(f64),
}

impl Encode for Distance {
    fn encode(&self, out: &mut Flat) {
        match self {
            Self::Exact(r) => r.encode(out),
            Self::Float(x) => x.encode(out),
        }
    }
}

/// A kind of distance of the crate as the boundary gives it.
trait Measure {
    /// The distance at the boundary, a result of `operation`.
    fn measure(self, operation: &'static str) -> Result<Distance, Refusal>;
}

impl Measure for Rational {
    fn measure(self, operation: &'static str) -> Result<Distance, Refusal> {
        parts(self, operation).map(Distance::Exact)
    }
}

impl Measure for f64 {
    fn measure(self, _: &'static str) -> Result<Distance, Refusal> {
        Ok(Distance::Float(self))
    }
}

/// The distance of a point to a Wyckoff position at the boundary (`DistanceParts`).
#[derive(Serialize)]
struct DistanceParts {
    position: PositionParts,
    point: SiteValue,
    distance: Distance,
}

encode_fields!(DistanceParts {
    position,
    point,
    distance
});

/// The distances of a list, a result of `operation`.
fn distances<const N: usize, P: Value + Copy, D: Measure + Copy>(
    list: &[symcrys::WyckoffDistance<N, P, D>],
    operation: &'static str,
) -> Result<Vec<f64>, Refusal> {
    let parts = list
        .iter()
        .map(|d| {
            Ok(DistanceParts {
                position: PositionParts::of(d.position, operation)?,
                point: d.point.value(operation)?,
                distance: d.distance.measure(operation)?,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Flat::of(&parts))
}

/// The options of the distances of a point in floating point: the basis, a `Lattice` of the
/// package whose rows the layer passes, and the tolerance of the metric.
fn distance_options<const N: usize>(
    basis: &JsValue,
    tolerance: Option<f64>,
    operation: &'static str,
) -> Result<WyckoffDistanceOptions<N>, Refusal> {
    let mut options = WyckoffDistanceOptions::default();
    if !basis.is_undefined() {
        options = options.basis(crate::lattice::lattice_of::<N>(
            basis,
            "the basis",
            operation,
        )?);
    }
    if let Some(t) = tolerance {
        options =
            options.tolerance(Tolerance::<Metric>::try_from(t).map_err(Refusal::of(operation))?);
    }
    Ok(options)
}

/// `wyckoffDistances(point, { basis, tolerance })` of `Setting`: the distance of a point to every
/// Wyckoff position, exact for an exact point, in floating point (with a basis, Euclidean in its
/// metric) for one in floating point.
///
/// # Errors
///
/// The refusals of the boundary for the key, the index, the point and the basis; a `TypeError` for
/// an exact point with options; a `RangeError` for a point or basis of another dimension; the
/// crate's refusals.
#[wasm_bindgen]
pub fn setting_wyckoff_distances(
    #[wasm_bindgen(unchecked_param_type = "string")] family: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] key: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "number")] index: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "'exact' | 'float'")] kind: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] x: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_basis: &JsValue,
    #[wasm_bindgen(unchecked_param_type = "unknown")] options_tolerance: &JsValue,
) -> Result<Vec<f64>, JsValue> {
    by_any_setting!(family, "wyckoffDistances", |K, N, OPERATION| {
        let setting = setting_of!(K, key, index, OPERATION);
        Ok(match point::<N>(kind, x, options_tolerance, OPERATION)? {
            (Fixed::Exact(v), _) => {
                if !options_basis.is_undefined() {
                    return Err(Refusal::Type(format!(
                        "{OPERATION}: an exact point is measured per coordinate: pass a basis \
                         with a point in floating point only"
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
                    .wyckoff_distances_with(v, distance_options::<N>(options_basis, t, OPERATION)?)
                    .map_err(Refusal::of(OPERATION))?,
                OPERATION,
            )?,
            (Fixed::Indices(_), _) => unreachable!("a point is no indices"),
        })
    })
}

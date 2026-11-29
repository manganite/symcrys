//! Numeric tolerances and bounds, centralized in one place.
//!
//! Each tolerance gates a different quantity with its own metric and upper bound.

use crate::error::{ErrorKind, Result, SymcrysError};

/// Default tolerance for functions that compare caller-supplied numbers (operations, directions,
/// points, and metrics): two values closer than this count as equal in the metric of their kind.
pub const EPSILON: f64 = 1e-5;

/// Snap threshold during group closure: entries within this of an exact value are snapped so
/// rounding errors cannot accumulate over repeated products.
pub const SNAP_EPSILON: f64 = 1e-9;

/// Kind of quantity gated by a caller-supplied tolerance, determining its strict upper bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ToleranceKind {
    /// Per-entry deviation of Cartesian matrices and orthogonality (`R^T R - I`); bound `0.1`.
    Operations,
    /// Euclidean distance between unit direction vectors; bound `1.0`.
    Directions,
    /// Per-coordinate deviation modulo the lattice in the plane; bound `0.5`.
    Points,
    /// Per-entry deviation of the induced Cartesian orthogonality defect `R^T R - I`
    /// (`R = B W B^{-1}`); bound `1.0`.
    Metric,
}

impl ToleranceKind {
    /// Strict upper bound `b` such that any valid tolerance satisfies `0.0 < t < b`.
    #[must_use]
    pub const fn upper_bound(self) -> f64 {
        match self {
            Self::Operations => 0.1,
            Self::Directions | Self::Metric => 1.0,
            Self::Points => 0.5,
        }
    }
}

/// Options for functions that compare caller-supplied floating-point numbers.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ToleranceOptions {
    /// Two numbers closer than this count as equal; defaults to [`EPSILON`] (`1e-5`).
    pub tolerance: Option<f64>,
}

impl ToleranceOptions {
    /// Creates default tolerance options (using [`EPSILON`]).
    #[must_use]
    pub const fn new() -> Self {
        Self { tolerance: None }
    }

    /// Sets an explicit tolerance value.
    #[must_use]
    pub const fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = Some(tolerance);
        self
    }

    /// Validates and resolves the tolerance for `kind`, returning [`EPSILON`] when unset.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::InvalidTolerance`] if the value is non-finite, `<= 0.0`, or
    /// `>= kind.upper_bound()`.
    pub fn resolve(self, kind: ToleranceKind) -> Result<f64> {
        check_tolerance(self.tolerance, kind)
    }
}

/// Validates an optional caller-supplied tolerance for `kind`, defaulting to [`EPSILON`].
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] if the value is non-finite, `<= 0.0`, or
/// `>= kind.upper_bound()`.
pub fn check_tolerance(tolerance: Option<f64>, kind: ToleranceKind) -> Result<f64> {
    let t = tolerance.unwrap_or(EPSILON);
    let bound = kind.upper_bound();
    if t.is_finite() && t > 0.0 && t < bound {
        Ok(t)
    } else {
        Err(SymcrysError::new(
            ErrorKind::InvalidTolerance,
            format!("The tolerance must be a finite number above 0 and below {bound}, not {t}"),
        ))
    }
}

// --- Internal tolerances and bounds (wired incrementally across milestones) ---

#[allow(dead_code)]
pub(crate) const PRODUCT_MATCH: f64 = 0.25;
#[allow(dead_code)]
pub(crate) const IDEAL_SETTLED: f64 = 1e-15;
#[allow(dead_code)]
pub(crate) const IDEAL_UNSETTLED: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const IDEAL_PASSES: usize = 50;
#[allow(dead_code)]
pub(crate) const IDEAL_SNAP: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const IDEAL_RESIDUAL: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const MAX_PIVOT_THRESHOLD: f64 = 1e-2;
#[allow(dead_code)]
pub(crate) const INTEGER_EPSILON: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const ROUNDING_EPSILON: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const EXACT_DENOMINATOR: i64 = 1000;
#[allow(dead_code)]
pub(crate) const EXACT_FRACTION_EPSILON: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const DENOMINATOR_BOUND_SLACK: f64 = 4.0 * f64::EPSILON;
#[allow(dead_code)]
pub(crate) const DENOMINATOR_START_MARGIN: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const BOUNDARY_EPSILON: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const EXACT_PRODUCT_EPSILON: f64 = 1e-6;
#[allow(dead_code)]
pub(crate) const REDUCED_SLACK: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const JACOBI_SETTLED: f64 = 1e-30;
#[allow(dead_code)]
pub(crate) const SINGULAR_RATIO: f64 = 1e-9;
#[allow(dead_code)]
pub(crate) const FLAT_CELL_RATIO: f64 = 1e-6;
#[allow(dead_code)]
pub(crate) const FLAT_CELL_RADICAND: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const AXIS_EPSILON: f64 = 1e-6;
#[allow(dead_code)]
pub(crate) const PIVOT_EPSILON: f64 = 1e-7;
#[allow(dead_code)]
pub(crate) const ELIMINATION_EPSILON: f64 = 1e-12;
#[allow(dead_code)]
pub(crate) const MAX_CLASS_ORDER: usize = 48;
#[allow(dead_code)]
pub(crate) const MAX_FRACTION_DEPTH: usize = 200;
#[allow(dead_code)]
pub(crate) const MAX_POINT_GROUP_ORDER: usize = 96;
#[allow(dead_code)]
pub(crate) const MAX_GROUP_ORDER: usize = 200;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tolerance_is_epsilon() {
        assert_eq!(
            check_tolerance(None, ToleranceKind::Operations),
            Ok(EPSILON)
        );
        assert_eq!(
            ToleranceOptions::new().resolve(ToleranceKind::Directions),
            Ok(EPSILON)
        );
    }

    #[test]
    fn accepts_valid_tolerance_below_bound() {
        let opts = ToleranceOptions::new().with_tolerance(0.05);
        assert_eq!(opts.resolve(ToleranceKind::Operations), Ok(0.05));
        assert_eq!(check_tolerance(Some(0.99), ToleranceKind::Metric), Ok(0.99));
    }

    #[test]
    fn refuses_non_positive_non_finite_or_out_of_bounds_tolerances() {
        for bad in [
            0.0,
            -1e-6,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            0.1,
            0.2,
        ] {
            let err = check_tolerance(Some(bad), ToleranceKind::Operations).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::InvalidTolerance);
        }
        assert!(check_tolerance(Some(0.5), ToleranceKind::Points).is_err());
        assert!(check_tolerance(Some(1.0), ToleranceKind::Directions).is_err());
        assert!(check_tolerance(Some(1.0), ToleranceKind::Metric).is_err());
    }
}

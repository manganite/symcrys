//! Trigonometric functions in degrees.
//!
//! At the multiples of 30° and 45°, the angles of the cells of the crystal families, the values are
//! exact where `f64` holds them (0, ±1/2, ±1) and the correctly rounded square roots otherwise
//! (±√3/2, ±√2/2), the same bits on every platform. At other angles they come from the platform's
//! library, which may differ in the last bit between platforms (GUIDE.md §4).

/// `180/π`, the degrees of a radian.
const DEGREES: f64 = 180.0 / std::f64::consts::PI;

/// The cosine at the multiples of 30° and 45° of `[0°, 360°)`.
fn exact_cos(reduced: f64) -> Option<f64> {
    let h3 = 3.0_f64.sqrt() / 2.0;
    let h2 = 2.0_f64.sqrt() / 2.0;
    let table = [
        (0.0, 1.0),
        (30.0, h3),
        (45.0, h2),
        (60.0, 0.5),
        (90.0, 0.0),
        (120.0, -0.5),
        (135.0, -h2),
        (150.0, -h3),
        (180.0, -1.0),
        (210.0, -h3),
        (225.0, -h2),
        (240.0, -0.5),
        (270.0, 0.0),
        (300.0, 0.5),
        (315.0, h2),
        (330.0, h3),
    ];
    #[allow(clippy::float_cmp)] // the table holds the angles exactly
    table
        .iter()
        .find(|(angle, _)| *angle == reduced)
        .map(|&(_, value)| value)
}

/// `x` modulo 360, in `[0, 360)`: the remainder is exact; adding 360 to a negative one rounds,
/// so that an angle within 10⁻¹³ of a multiple of 360° below zero may become that multiple.
fn reduce(x: f64) -> f64 {
    let r = x % 360.0;
    if r < 0.0 { r + 360.0 } else { r + 0.0 }
}

/// The cosine of `x` degrees, for a finite `x`.
#[must_use]
pub(crate) fn cos_deg(x: f64) -> f64 {
    exact_cos(reduce(x)).unwrap_or_else(|| (x / DEGREES).cos())
}

/// The sine of `x` degrees, for a finite `x`.
#[must_use]
pub(crate) fn sin_deg(x: f64) -> f64 {
    // sin x = cos(90° − x): the shift is exact at the angles of the table, and may round an angle
    // within 10⁻¹³ of one onto it, an absolute change of the sine below 10⁻¹⁵.
    let r = reduce(x);
    let shifted = if r <= 90.0 { 90.0 - r } else { 450.0 - r };
    exact_cos(shifted).unwrap_or_else(|| (x / DEGREES).sin())
}

/// The multiples of 30° and 45° of `[0°, 180°]`.
pub(crate) const MULTIPLES: &[f64] = &[0.0, 30.0, 45.0, 60.0, 90.0, 120.0, 135.0, 150.0, 180.0];

/// The multiple of 30° or 45° within `bound` of the angle `x` in degrees, where there is one and
/// the bound is below half the least distance of two multiples (7.5°, between 30° and 45°), so
/// that it tells them apart; `x` otherwise.
#[must_use]
pub(crate) fn snapped_to_multiple(x: f64, bound: f64) -> f64 {
    let least = MULTIPLES
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min);
    if bound >= least / 2.0 {
        return x;
    }
    MULTIPLES
        .iter()
        .copied()
        .find(|m| (x - m).abs() <= bound)
        .unwrap_or(x)
}

/// The angle in degrees, in `[0°, 180°]`, of the vector `(x, y)` from the positive x axis, for
/// `y >= 0`: exactly 0°, 90° or 180° where `y` or `x` is zero.
#[must_use]
pub(crate) fn atan2_deg(y: f64, x: f64) -> f64 {
    debug_assert!(y >= 0.0);
    if y == 0.0 {
        return if x >= 0.0 { 0.0 } else { 180.0 };
    }
    if x == 0.0 {
        return 90.0;
    }
    y.atan2(x) * DEGREES + 0.0
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // the values are exact
mod tests {
    use super::*;

    #[test]
    fn the_angles_of_the_crystal_families_are_exact() {
        for (x, c) in [
            (0.0, 1.0),
            (60.0, 0.5),
            (90.0, 0.0),
            (120.0, -0.5),
            (180.0, -1.0),
            (-90.0, 0.0),
            (420.0, 0.5),
            (-240.0, -0.5),
            (720.0, 1.0),
        ] {
            assert_eq!(cos_deg(x), c, "cos {x}");
        }
        assert_eq!(cos_deg(30.0), 3.0_f64.sqrt() / 2.0);
        assert_eq!(cos_deg(135.0), -(2.0_f64.sqrt() / 2.0));
        assert_eq!(sin_deg(45.0), 2.0_f64.sqrt() / 2.0);
        for (x, s) in [
            (0.0, 0.0),
            (30.0, 0.5),
            (90.0, 1.0),
            (120.0, 3.0_f64.sqrt() / 2.0),
            (180.0, 0.0),
            (270.0, -1.0),
            (-30.0, -0.5),
        ] {
            assert_eq!(sin_deg(x), s, "sin {x}");
        }
        assert_eq!(atan2_deg(0.0, 1.0), 0.0);
        assert_eq!(atan2_deg(0.0, -1.0), 180.0);
        assert_eq!(atan2_deg(1.0, 0.0), 90.0);
        assert!((atan2_deg(3.0_f64.sqrt(), -1.0) - 120.0).abs() < 1e-12);
        assert!((cos_deg(100.0) - (100.0_f64.to_radians()).cos()).abs() < 1e-15);
    }

    #[test]
    fn an_angle_within_the_bound_of_a_multiple_of_30_or_45_degrees_is_that_multiple() {
        for &m in MULTIPLES {
            for d in [0.0, 1e-13, -1e-13] {
                let x = (m + d).clamp(0.0, 180.0);
                assert_eq!(snapped_to_multiple(x, 1e-12), m, "{x}");
            }
            assert_eq!(snapped_to_multiple(m + 0.5, 0.25), m + 0.5);
        }
        assert_eq!(snapped_to_multiple(37.0, 7.4), 30.0);
        // A bound of half the distance of 30° and 45° tells no multiple apart.
        assert_eq!(snapped_to_multiple(37.0, 7.5), 37.0);
        assert_eq!(snapped_to_multiple(100.0, 1e-12), 100.0);
    }
}

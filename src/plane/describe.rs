//! Geometric descriptions of 2D plane-group and plane point-group operations.

use std::fmt;

use super::affine::{PlaneOperation, exact_operation_from_plain};
use crate::error::{ErrorKind, Result, SymcrysError};
use crate::integers::gcd_u128;
use crate::plane::affine::{
    ExactOperation2, IDENTITY_MAT2, IntMat2, IntVec2, Vec2, check_unimodular2, det2_int,
    mat2_mul_int, rotation_order2, trace2_int,
};
use crate::rational::Rational;
use crate::tolerances::{ToleranceKind, ToleranceOptions};

/// Geometric kind of a 2D symmetry operation (ITA Table 2.1.2.1, p. 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum PlaneOperationKind {
    /// The identity operation `1`.
    Identity,
    /// Pure lattice or fractional translation.
    Translation,
    /// Rotation about a point of order `2`, `3`, `4`, or `6`.
    Rotation,
    /// Mirror reflection across a line.
    Reflection,
    /// Glide reflection along a line.
    GlideReflection,
}

impl PlaneOperationKind {
    /// Kebab-case string matching ITA / TypeScript (`"identity"`, `"translation"`, `"rotation"`,
    /// `"reflection"`, `"glide-reflection"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Translation => "translation",
            Self::Rotation => "rotation",
            Self::Reflection => "reflection",
            Self::GlideReflection => "glide-reflection",
        }
    }
}

impl fmt::Display for PlaneOperationKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Normal direction of a mirror or glide line in the 2D lattice basis (no Cartesian part).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LatticeAxis {
    /// Shortest integer vector along the normal with positive first non-zero component.
    pub lattice: IntVec2,
}

/// Geometric description of an operation in the 2D lattice basis.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OperationDescription {
    /// Operation kind.
    pub kind: PlaneOperationKind,
    /// Order of the linear part (`1` for identity/translation, `2, 3, 4, 6` for rotations, `2` for
    /// reflections/glides).
    pub n: u8,
    /// Rotation sense `'+'` (`a` towards `b`) or `'-'` for `n >= 3`.
    pub sense: Option<char>,
    /// Translation vector for `PlaneOperationKind::Translation`.
    pub translation: Option<Vec2>,
    /// Centre for rotations, or a point on the line (`y = 0` or `x = 0`) for reflections/glides.
    pub point: Option<Vec2>,
    /// Shortest integer direction vector of a mirror/glide line, positive first non-zero entry.
    pub direction: Option<IntVec2>,
    /// Line normal in the lattice basis for reflections/glides.
    pub axis: Option<LatticeAxis>,
    /// Glide vector `(w + W w) / 2` for glide reflections.
    pub glide: Option<Vec2>,
}

/// Internal exact description using `Rational`s for `cell` and `wyckoff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawPlaneOperationDescription {
    pub kind: PlaneOperationKind,
    pub n: u8,
    pub sense: Option<char>,
    pub translation: Option<[Rational; 2]>,
    pub location: Option<[Rational; 2]>,
    pub direction: Option<IntVec2>,
    pub axis: Option<IntVec2>,
    pub glide: Option<[Rational; 2]>,
}

impl RawPlaneOperationDescription {
    pub fn to_public(self) -> OperationDescription {
        OperationDescription {
            kind: self.kind,
            n: self.n,
            sense: self.sense,
            translation: self.translation.map(|t| [t[0].to_f64(), t[1].to_f64()]),
            point: self.location.map(|p| [p[0].to_f64(), p[1].to_f64()]),
            direction: self.direction,
            axis: self.axis.map(|lattice| LatticeAxis { lattice }),
            glide: self.glide.map(|g| [g[0].to_f64(), g[1].to_f64()]),
        }
    }
}

/// Primitive integer 2-vector with positive first non-zero component.
#[must_use]
pub(crate) fn signed_primitive2(v: IntVec2) -> IntVec2 {
    let g = gcd_u128(
        u128::from(v[0].unsigned_abs()),
        u128::from(v[1].unsigned_abs()),
    );
    if g == 0 {
        return v;
    }
    let g_i64 = i64::try_from(g).expect("gcd of i64 components fits in i64");
    let mut p = [v[0] / g_i64, v[1] / g_i64];
    if p[0] < 0 || (p[0] == 0 && p[1] < 0) {
        p = [-p[0], -p[1]];
    }
    p
}

fn primitive_column(m: IntMat2) -> IntVec2 {
    let col = if m[0][0] != 0 || m[1][0] != 0 {
        [m[0][0], m[1][0]]
    } else {
        [m[0][1], m[1][1]]
    };
    signed_primitive2(col)
}

fn matrix_power(m: IntMat2, n: u8) -> Result<IntMat2> {
    let mut p = IDENTITY_MAT2;
    for _ in 0..n {
        p = mat2_mul_int(p, m)?;
    }
    Ok(p)
}

fn describe_rotation2(w: IntMat2, t: [Rational; 2]) -> Result<RawPlaneOperationDescription> {
    let tr = trace2_int(w)?;
    let n = rotation_order2(tr).ok_or_else(|| {
        SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Not a crystallographic rotation: {w:?}"),
        )
    })?;
    if matrix_power(w, n)? != IDENTITY_MAT2 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Not a crystallographic rotation: {w:?}"),
        ));
    }
    if n == 1 {
        return if t[0].is_zero() && t[1].is_zero() {
            Ok(RawPlaneOperationDescription {
                kind: PlaneOperationKind::Identity,
                n: 1,
                sense: None,
                translation: None,
                location: None,
                direction: None,
                axis: None,
                glide: None,
            })
        } else {
            Ok(RawPlaneOperationDescription {
                kind: PlaneOperationKind::Translation,
                n: 1,
                sense: None,
                translation: Some(t),
                location: None,
                direction: None,
                axis: None,
                glide: None,
            })
        };
    }

    let a = [[1 - w[0][0], -w[0][1]], [-w[1][0], 1 - w[1][1]]];
    let d = det2_int(a)?;
    let inv = Rational::new(1, d)?;
    let lx = Rational::from_int(a[1][1])
        .checked_mul(t[0])?
        .checked_add(Rational::from_int(-a[0][1]).checked_mul(t[1])?)?
        .checked_mul(inv)?;
    let ly = Rational::from_int(-a[1][0])
        .checked_mul(t[0])?
        .checked_add(Rational::from_int(a[0][0]).checked_mul(t[1])?)?
        .checked_mul(inv)?;
    let sense = (n > 2).then_some(if w[1][0] > 0 { '+' } else { '-' });
    Ok(RawPlaneOperationDescription {
        kind: PlaneOperationKind::Rotation,
        n,
        sense,
        translation: None,
        location: Some([lx, ly]),
        direction: None,
        axis: None,
        glide: None,
    })
}

fn describe_reflection2(w: IntMat2, t: [Rational; 2]) -> Result<RawPlaneOperationDescription> {
    if trace2_int(w)? != 0 || matrix_power(w, 2)? != IDENTITY_MAT2 {
        return Err(SymcrysError::new(
            ErrorKind::InvalidInput,
            format!("Not a crystallographic reflection: {w:?}"),
        ));
    }
    let wt = [
        Rational::from_int(w[0][0])
            .checked_mul(t[0])?
            .checked_add(Rational::from_int(w[0][1]).checked_mul(t[1])?)?,
        Rational::from_int(w[1][0])
            .checked_mul(t[0])?
            .checked_add(Rational::from_int(w[1][1]).checked_mul(t[1])?)?,
    ];
    let half = Rational::new(1, 2)?;
    let glide = [
        t[0].checked_add(wt[0])?.checked_mul(half)?,
        t[1].checked_add(wt[1])?.checked_mul(half)?,
    ];
    let s = [t[0].checked_sub(glide[0])?, t[1].checked_sub(glide[1])?];
    let direction = primitive_column([[w[0][0] + 1, w[0][1]], [w[1][0], w[1][1] + 1]]);
    let axis = primitive_column([[w[0][0] - 1, w[0][1]], [w[1][0], w[1][1] - 1]]);

    let a = [[1 - w[0][0], -w[0][1]], [-w[1][0], 1 - w[1][1]]];
    let i = usize::from(a[0][0] == 0 && a[0][1] == 0);
    let location = if a[i][0] != 0 {
        [
            s[i].checked_mul(Rational::new(1, a[i][0])?)?,
            Rational::ZERO,
        ]
    } else {
        [
            Rational::ZERO,
            s[i].checked_mul(Rational::new(1, a[i][1])?)?,
        ]
    };
    let is_mirror = glide[0].is_zero() && glide[1].is_zero();
    Ok(RawPlaneOperationDescription {
        kind: if is_mirror {
            PlaneOperationKind::Reflection
        } else {
            PlaneOperationKind::GlideReflection
        },
        n: 2,
        sense: None,
        translation: None,
        location: Some(location),
        direction: Some(direction),
        axis: Some(axis),
        glide: (!is_mirror).then_some(glide),
    })
}

/// Geometrically describes an exact 2D affine operation `(W, w)` in the lattice basis.
pub(crate) fn describe_plane_operation_raw(
    op: ExactOperation2,
) -> Result<RawPlaneOperationDescription> {
    if check_unimodular2(op.matrix, "describe_operations")? == 1 {
        describe_rotation2(op.matrix, op.translation)
    } else {
        describe_reflection2(op.matrix, op.translation)
    }
}

/// Geometrically describes an arbitrary list of 2D lattice-basis operations using default `EPSILON`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidInput`] if any matrix is non-crystallographic or translation cannot
/// be uniquely snapped within `EPSILON` to a rational of denominator `<= 12`.
pub fn describe_operations_of(operations: &[PlaneOperation]) -> Result<Vec<OperationDescription>> {
    describe_operations_of_with(operations, ToleranceOptions::new())
}

/// Geometrically describes an arbitrary list of 2D lattice-basis operations using `options.tolerance`.
///
/// # Errors
///
/// Returns [`ErrorKind::InvalidTolerance`] or [`ErrorKind::InvalidInput`] /
/// [`ErrorKind::ArithmeticOverflow`] for invalid tolerances or operations.
pub fn describe_operations_of_with(
    operations: &[PlaneOperation],
    options: ToleranceOptions,
) -> Result<Vec<OperationDescription>> {
    let tolerance = options.resolve(ToleranceKind::Operations)?;
    operations
        .iter()
        .map(|op| {
            let ex = exact_operation_from_plain(op, tolerance, "describe_operations_of")?;
            Ok(describe_plane_operation_raw(ex)?.to_public())
        })
        .collect()
}

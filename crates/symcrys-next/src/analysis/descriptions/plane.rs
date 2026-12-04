//! The descriptions of the operations of the plane groups, the plane point groups and the frieze
//! groups: what each operation is, its n and sense, the location of its symmetry element and its
//! glide part, as ITA gives them in the block "Symmetry operations" of each plane group (ITA 2016
//! § 2.1.3.9, pp. 160–161; Chapter 2.2, pp. 176–192) and ITC Vol. E in that of each frieze group
//! (Part 2, pp. 32–38), and the data of the Seitz symbol of its linear part (ITA 2016 Tables
//! 1.4.2.4 and 1.4.2.5, p. 53). Exact, in the basis of the conventional cell.

use super::{OperationDescription, OperationKind, Sense};
use crate::catalogue::{Cache, FriezeGroup, PlaneGroup, PlanePointGroup, Setting};
use crate::error::{Error, Result};
use crate::group::AffineGroup;
use crate::lattice::{Coordinates, Uvw};
use crate::math::exact::{self, BigFraction, exactly};
use crate::math::integer::{fit_i64, reduce_i128};
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;

/// The kind of an operation with a translation part, as ITA names the symmetry operations (ITA
/// 2016 Table 2.1.2.1, p. 145): in the plane the identity, a translation, a rotation, a reflection
/// in a line or a glide reflection; in space besides a screw rotation, the inversion and a
/// rotoinversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
#[must_use]
pub enum AffineOperationKind {
    /// The identity 1.
    Identity,
    /// A translation t: the linear part is the identity, the translation is not zero.
    Translation,
    /// A rotation n about a point of the plane or a line of space, n = 2, 3, 4, 6.
    Rotation,
    /// A screw rotation n with a subscript p: a rotation followed by a translation along its axis.
    ScrewRotation,
    /// The inversion 1̄ through a point.
    Inversion,
    /// A rotoinversion n̄, n = 3, 4, 6.
    Rotoinversion,
    /// A reflection m in a line of the plane or a plane of space.
    Reflection,
    /// A glide reflection: a reflection followed by a translation along its line or plane.
    GlideReflection,
}

/// An operation (W, w) described as ITA describes it under "Symmetry operations" (ITA 2016
/// § 2.1.3.9, pp. 160–161): what it is, the data of the Seitz symbol of W, the location of its
/// symmetry element and its glide part, exact and in the basis of the setting. `N` is the
/// dimension.
///
/// The location is that of the operation as given, not of another member of its coset modulo the
/// lattice: the centre of `-y,x+1/2` is (−1/4, 1/4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
#[cfg_attr(
    feature = "serde",
    serde(bound(
        serialize = "OperationDescription<N>: serde::Serialize",
        deserialize = "OperationDescription<N>: serde::Deserialize<'de>"
    ))
)]
#[must_use]
pub struct AffineOperationDescription<const N: usize = 3> {
    /// The kind. An operation whose glide vector is a non-zero lattice vector is a glide
    /// reflection, as it is geometrically, although the symmetry element of its coset is a mirror.
    pub kind: AffineOperationKind,
    /// The linear part W described as a point operation: its n, sense and axis, the R of the Seitz
    /// symbol {R|w} (ITA 2016 Tables 1.4.2.4 and 1.4.2.5, p. 53).
    pub linear: OperationDescription<N>,
    /// For a translation, the translation vector w; none otherwise.
    pub translation: Option<Vector<Rational, N>>,
    /// The location of the symmetry element, as ITA writes it after the symbol (`2 1/4,1/4`,
    /// `b 1/4,y`, `m x+1/2,-x`): for a rotation its centre, the solution p of (I − W)p = w; for a
    /// reflection or glide reflection its line, the points p with (I − W)p = w − g, written with
    /// the one parameter named after the first non-zero component of its direction (the shortest
    /// lattice vector along the line, its first non-zero component positive) and as constant the
    /// point where the line meets y = 0, or x = 0 for a line along a; none for the identity and a
    /// translation.
    pub location: Option<Coordinates<N>>,
    /// For a glide reflection, the glide vector g = (w + W·w)/2, along its line; none otherwise.
    pub glide: Option<Vector<Rational, N>>,
}

impl<const N: usize> AffineOperationDescription<N> {
    /// The direction of the line of a reflection or glide reflection: the shortest lattice vector
    /// along it, its first non-zero component positive, the non-zero column of the location; none
    /// for the other kinds.
    #[must_use]
    pub fn line_direction(&self) -> Option<Uvw<N>> {
        let location = self.location?;
        if !matches!(
            self.kind,
            AffineOperationKind::Reflection | AffineOperationKind::GlideReflection
        ) {
            return None;
        }
        let rows = location.linear.rows();
        (0..N)
            .map(|j| Uvw(std::array::from_fn(|i| rows[i][j])))
            .find(|d| d.0.iter().any(|&x| x != 0))
    }
}

const OPERATION: &str = "description of an operation of the plane";

fn overflow() -> Error {
    Error::Overflow {
        operation: OPERATION,
    }
}

fn not_crystallographic() -> Error {
    Error::InvalidInput {
        operation: OPERATION,
        reason: "the linear part is no operation of a crystallographic plane point group: a \
                 rotation of order 1, 2, 3, 4 or 6, or a reflection",
    }
}

/// The entries of d·I + f·W for d, f ∈ {−1, 0, 1}, exact in `i128`: every entry of W is below 2⁶³
/// in magnitude, so every entry of the result is at most 2⁶³ + 1.
fn combination(d: i128, f: i128, w: &Matrix<i64, 2>) -> [[i128; 2]; 2] {
    let rows = w.rows();
    std::array::from_fn(|i| {
        std::array::from_fn(|j| f * i128::from(rows[i][j]) + if i == j { d } else { 0 })
    })
}

/// The shortest lattice vector along a non-zero column of a 2 × 2 integer matrix of rank 1, its
/// first non-zero component positive.
///
/// # Errors
///
/// [`Error::Overflow`] where a component of it does not fit.
fn primitive_column(m: [[i128; 2]; 2]) -> Result<[i64; 2]> {
    let column = if m[0][0] != 0 || m[1][0] != 0 {
        [m[0][0], m[1][0]]
    } else {
        [m[0][1], m[1][1]]
    };
    let reduced = reduce_i128(column).ok_or(Error::ZeroVector {
        operation: OPERATION,
    })?;
    let sign = reduced.iter().find(|&&x| x != 0).map_or(1, |x| x.signum());
    let mut out = [0; 2];
    for (o, x) in out.iter_mut().zip(reduced) {
        // A component is at most 2⁶³ + 1 in magnitude, so its negation is exact.
        *o = fit_i64(sign * x).ok_or_else(overflow)?;
    }
    Ok(out)
}

/// An integer as an exact fraction.
fn fraction(x: i64) -> Result<BigFraction> {
    Ok(BigFraction::of(Rational::integer(x)?))
}

/// The matrix d·I + f·W as exact fractions.
fn fractions(d: i64, f: i64, w: &Matrix<i64, 2>) -> Result<exact::Rows<2>> {
    let rows = w.rows();
    let entry = |i: usize, j: usize| -> Result<BigFraction> {
        let delta = fraction(if i == j { d } else { 0 })?;
        Ok(delta.add(&fraction(rows[i][j])?.mul(&fraction(f)?)))
    };
    Ok([[entry(0, 0)?, entry(0, 1)?], [entry(1, 0)?, entry(1, 1)?]])
}

/// The matrix d·I + f·W in rationals, where its entries fit.
fn rationals(d: i64, f: i64, w: &Matrix<i64, 2>) -> Result<Matrix<Rational, 2>> {
    let m = combination(d.into(), f.into(), w);
    let mut out = [[Rational::ZERO; 2]; 2];
    for (o, row) in out.iter_mut().zip(m) {
        for (x, v) in o.iter_mut().zip(row) {
            *x = Rational::integer(fit_i64(v).ok_or_else(overflow)?)?;
        }
    }
    Ok(Matrix::new(out))
}

/// The centre of a rotation (W, t) of order above 1: p = (I − W)⁻¹t.
fn centre(w: &Matrix<i64, 2>, t: &Vector<Rational, 2>) -> Result<Vector<Rational, 2>> {
    // For a rotation of finite order with entries above −2⁶³, I − W and its inverse
    // adj(I − W)/(2 − trace W) fit, and the image is exact on the way: an overflow means that the
    // centre does not fit.
    rationals(1, -1, w)?.inverse()?.checked_apply(t)
}

/// The glide vector g = ½(I + W)·t of a reflection or glide reflection (W, t), and the point of
/// its line, the points p with (I − W)p = t − g = ½(I − W)·t, on y = 0, or on x = 0 for a line
/// along a. Computed in rationals and, where a value on the way does not fit, again in fractions
/// of integers of any length: an overflow means that g or the point does not fit.
fn line(
    w: &Matrix<i64, 2>,
    t: &Vector<Rational, 2>,
) -> Result<(Vector<Rational, 2>, Vector<Rational, 2>)> {
    // (I − W) has rank 1; its non-zero row i, (α, β), gives α·x + β·y = s_i on the line, which
    // meets y = 0 unless α = 0, a line along a.
    let a = combination(1, -1, w);
    let i = usize::from(a[0] == [0, 0]);
    let along_a = a[i][0] == 0;
    exactly(
        || {
            let half = Rational::new(1, 2)?;
            let scaled = |v: Vector<Rational, 2>| -> Result<Vector<Rational, 2>> {
                let [x, y] = *v.components();
                Ok(Vector::new([x.checked_mul(half)?, y.checked_mul(half)?]))
            };
            let glide = scaled(rationals(1, 1, w)?.checked_apply(t)?)?;
            let s = scaled(rationals(1, -1, w)?.checked_apply(t)?)?;
            let coefficient = Rational::integer(
                fit_i64(if along_a { a[i][1] } else { a[i][0] }).ok_or_else(overflow)?,
            )?;
            let on_line = s.components()[i].checked_div(coefficient)?;
            let point = if along_a {
                [Rational::ZERO, on_line]
            } else {
                [on_line, Rational::ZERO]
            };
            Ok((glide, Vector::new(point)))
        },
        || {
            let half = BigFraction::of(Rational::new(1, 2)?);
            let tt = exact::components(t.components());
            let glide = exact::image(&fractions(1, 1, w)?, &tt).map(|x| x.mul(&half));
            let identity_minus = fractions(1, -1, w)?;
            let s = exact::image(&identity_minus, &tt).map(|x| x.mul(&half));
            let row = &identity_minus[i];
            let coefficient = if along_a { &row[1] } else { &row[0] };
            let on_line = s[i].div(coefficient).ok_or(Error::ZeroVector {
                operation: OPERATION,
            })?;
            let zero = BigFraction::of(Rational::ZERO);
            let point = if along_a {
                [zero, on_line]
            } else {
                [on_line, zero]
            };
            Ok((
                Vector::new(exact::to_rationals(&glide, OPERATION)?),
                Vector::new(exact::to_rationals(&point, OPERATION)?),
            ))
        },
    )
}

/// The description of the linear part W of an operation of the plane: kind, n, sense, and for a
/// reflection the normal of its line. W is decided by Cayley–Hamilton, W² − tr(W)·W + det(W)·I = 0,
/// without its powers: with det W = 1, a trace −1, 0 or 1 is a rotation of order 3, 4 or 6, a trace
/// 2 or −2 only the identity or the rotation −I; with det W = −1, a trace 0 is a reflection,
/// W² = I.
///
/// # Errors
///
/// [`Error::InvalidInput`] where W is no operation of a crystallographic plane point group;
/// [`Error::Overflow`] only where the normal of a reflection does not fit.
pub(crate) fn describe_plane_point(w: &Matrix<i64, 2>) -> Result<OperationDescription<2>> {
    let rows = w.rows();
    let trace = i128::from(rows[0][0]) + i128::from(rows[1][1]);
    // A determinant that does not fit is not ±1.
    let n = match (w.det().ok(), trace) {
        (Some(1), 2) if *w == Matrix::identity() => 1,
        (Some(1), -2) if *w == Matrix::new([[-1, 0], [0, -1]]) => 2,
        (Some(1), -1) => 3,
        (Some(1), 0) => 4,
        (Some(1), 1) => 6,
        // det W = −1 and trace W = 0 give W² = I: a reflection.
        (Some(-1), 0) => {
            let normal = primitive_column(combination(-1, 1, w))?;
            return Ok(OperationDescription {
                kind: OperationKind::Reflection,
                n: 2,
                axis: Some(Uvw(normal)),
                sense: None,
                reverses_time: false,
            });
        }
        _ => return Err(not_crystallographic()),
    };
    Ok(OperationDescription {
        kind: if n == 1 {
            OperationKind::Identity
        } else {
            OperationKind::Rotation
        },
        n,
        axis: None,
        // The sign of a × W·a for a = (1, 0), the same in every right-handed basis.
        sense: (n >= 3).then(|| {
            if rows[1][0] > 0 {
                Sense::Plus
            } else {
                Sense::Minus
            }
        }),
        reverses_time: false,
    })
}

/// The description of an operation (W, w) of the plane.
///
/// # Errors
///
/// [`Error::InvalidInput`] where W is no operation of a crystallographic plane point group;
/// [`Error::Overflow`] only where a result does not fit: the glide vector, the point of the line
/// or the centre of the location, the normal of a line or its direction. Every value on the way is
/// exact.
pub(crate) fn describe_plane(op: &AffineOp<2>) -> Result<AffineOperationDescription<2>> {
    let w = op.linear_part();
    let t = *op.translation_part();
    let linear = describe_plane_point(w)?;
    let zero = Vector::new([Rational::default(); 2]);
    let description = |kind, translation, location, glide| AffineOperationDescription {
        kind,
        linear,
        translation,
        location,
        glide,
    };
    match (linear.kind, linear.axis) {
        (OperationKind::Identity, _) if t == zero => {
            Ok(description(AffineOperationKind::Identity, None, None, None))
        }
        (OperationKind::Identity, _) => Ok(description(
            AffineOperationKind::Translation,
            Some(t),
            None,
            None,
        )),
        // A point operation of the plane without an axis besides the identity is a rotation.
        (_, None) => {
            let centre = centre(w, &t)?;
            let location = Coordinates {
                linear: Matrix::zero(),
                constant: centre,
            };
            Ok(description(
                AffineOperationKind::Rotation,
                None,
                Some(location),
                None,
            ))
        }
        // Only a reflection has an axis in the plane.
        (_, Some(_)) => {
            let (glide, point) = line(w, &t)?;
            let direction = primitive_column(combination(1, 1, w))?;
            let column = usize::from(direction[0] == 0);
            let location = Coordinates {
                linear: Matrix::new(std::array::from_fn(|r| {
                    std::array::from_fn(|c| if c == column { direction[r] } else { 0 })
                })),
                constant: point,
            };
            let (kind, glide) = if glide == zero {
                (AffineOperationKind::Reflection, None)
            } else {
                (AffineOperationKind::GlideReflection, Some(glide))
            };
            Ok(description(kind, None, Some(location), glide))
        }
    }
}

const DATA: &str = "an operation of the plane catalogue is crystallographic and has small entries";

/// The description of an operation of the catalogue.
fn described(op: &AffineOp<2>) -> AffineOperationDescription<2> {
    describe_plane(op).expect(DATA)
}

/// The description of the linear part of an operation of the catalogue.
fn described_point(w: &Matrix<i64, 2>) -> OperationDescription<2> {
    describe_plane_point(w).expect(DATA)
}

static PLANE_GROUPS: Cache<PlaneGroup, Box<[Box<[AffineOperationDescription<2>]>]>> = Cache::new();
static PLANE_POINT_GROUPS: Cache<PlanePointGroup, Box<[Box<[OperationDescription<2>]>]>> =
    Cache::new();

impl Setting<PlaneGroup> {
    /// The description of each operation, in the order of [`operations`](Self::operations): what
    /// it is, the data of the Seitz symbol of its linear part, the location of its symmetry
    /// element and its glide part, as ITA's block "Symmetry operations" gives them (ITA 2016
    /// Chapter 2.2, pp. 176–192), for a centred group both sets.
    #[must_use]
    pub fn describe_operations(self) -> &'static [AffineOperationDescription<2>] {
        let all = PLANE_GROUPS.get(self.key(), |group| {
            group
                .settings()
                .iter()
                .map(|s| s.operations().iter().map(described).collect())
                .collect()
        });
        &all[self.index() - 1]
    }
}

impl Setting<PlanePointGroup> {
    /// The description of each operation, in the order of [`operations`](Self::operations): kind,
    /// n, sense and, for a reflection, the normal of its line, the data of its Seitz symbol (ITA
    /// 2016 Tables 1.4.2.4 and 1.4.2.5, p. 53), as for the point groups of space.
    #[must_use]
    pub fn describe_operations(self) -> &'static [OperationDescription<2>] {
        let all = PLANE_POINT_GROUPS.get(self.key(), |group| {
            group
                .settings()
                .iter()
                .map(|s| {
                    s.operations()
                        .iter()
                        .map(|op| described_point(op.linear_part()))
                        .collect()
                })
                .collect()
        });
        &all[self.index() - 1]
    }
}

static FRIEZE_GROUPS: Cache<FriezeGroup, Box<[AffineOperationDescription<2>]>> = Cache::new();

impl Setting<FriezeGroup> {
    /// The description of each operation, in the order of [`operations`](Self::operations): what
    /// it is, the data of the Seitz symbol of its linear part, the location of its symmetry element
    /// and its glide part, as the block "Symmetry operations" of ITC Vol. E gives them (Part 2,
    /// pp. 32–38: `2 0,0`, `m 1/4,y`, `g x,0`).
    ///
    /// ```
    /// use symcrys_next::frieze::FriezeGroup;
    ///
    /// let p2mg = FriezeGroup::P2mg.default_setting().describe_operations();
    /// assert_eq!(p2mg[2].location.unwrap().to_string(), "1/4,y");
    /// assert_eq!(p2mg[3].location.unwrap().to_string(), "x,0");
    /// ```
    #[must_use]
    pub fn describe_operations(self) -> &'static [AffineOperationDescription<2>] {
        // A frieze group has one setting.
        FRIEZE_GROUPS.get(self.key(), |group| {
            group
                .default_setting()
                .operations()
                .iter()
                .map(described)
                .collect()
        })
    }
}

impl AffineOp<2> {
    /// What the operation is, as [`describe_operations`](Setting::describe_operations) describes
    /// each operation of a plane group: any operation of the plane in the basis of a lattice, for
    /// instance a product of operations, an operation shifted by a lattice translation, or one of
    /// a site-symmetry group (`(W, w + t)`). The translation is taken as it is, not modulo the
    /// lattice: `x+1,y` is a translation, not the identity.
    ///
    /// ```
    /// use symcrys_next::plane::PlaneGroup;
    /// use symcrys_next::{AffineOp, AffineOperationKind, NonMagnetic, Rational, Vector};
    ///
    /// // The glide reflection -x,y+1/2 of pg, shifted by one cell along a: its line is x = 1/2.
    /// let glide = PlaneGroup::Pg.default_setting().operations()[1];
    /// let cell = Vector::new([Rational::integer(1)?, Rational::ZERO]);
    /// let shifted = AffineOp::new(
    ///     *glide.linear_part(),
    ///     glide.translation_part().checked_add(&cell)?,
    ///     NonMagnetic,
    /// )?;
    /// let description = shifted.describe()?;
    /// assert_eq!(description.kind, AffineOperationKind::GlideReflection);
    /// assert_eq!(description.location.unwrap().to_string(), "1/2,y");
    /// assert_eq!(glide.describe()?.location.unwrap().to_string(), "0,y");
    /// # Ok::<(), symcrys_next::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] where W is no operation of a crystallographic plane point group (a
    /// rotation of order 1, 2, 3, 4 or 6, or a reflection); [`Error::Overflow`] only where a result
    /// does not fit: the glide vector, the point of the line or the centre of the rotation, the
    /// normal of a line or its direction. Every value on the way is exact.
    pub fn describe(&self) -> Result<AffineOperationDescription<2>> {
        describe_plane(self)
    }
}

impl AffineGroup<2> {
    /// The description of each element, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), as [`AffineOp::describe`] gives
    /// it.
    ///
    /// # Errors
    ///
    /// As [`AffineOp::describe`].
    pub fn describe_operations(&self) -> Result<Vec<AffineOperationDescription<2>>> {
        self.reduced_operations()
            .iter()
            .map(AffineOp::describe)
            .collect()
    }
}

#[cfg(test)]
mod tests;

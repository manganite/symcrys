//! The descriptions of the operations of the groups with translations of every dimension: what
//! each operation is, the data of the Seitz symbol of its linear part, its intrinsic translation and
//! the location of its symmetry element, by the general procedure of ITA (ITA 2016 § 1.2.2.4,
//! pp. 15–17), as ITA gives them in the block "Symmetry operations" of each group (ITA 2016
//! § 2.1.3.9, pp. 160–161; for the frieze groups ITC Vol. E, Part 2, pp. 32–38). Exact, in the
//! basis of the setting.

use super::family::Describe;
use super::{OperationDescription, OperationKind, describe_point};
use crate::catalogue::Setting;
use crate::catalogue::affine_group::AffineGroupKey;
use crate::catalogue::affine_group::sealed::Affine;
use crate::error::Result;
use crate::group::AffineGroup;
use crate::lattice::{Coordinates, Uvw};
use crate::math::exact::{self, BigFraction};
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::AffineOp;

/// The kind of an operation with a translation part, as ITA names the symmetry operations (ITA
/// 2016 Table 2.1.2.1, p. 145): the identity, a translation, a rotation, a screw rotation, the
/// inversion, a rotoinversion, a reflection or a glide reflection. On a line the reflection
/// through a point is a reflection; in the plane the inversion is the rotation 2.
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
    /// A screw rotation: a rotation followed by a translation along its axis.
    ScrewRotation,
    /// The inversion 1̄ through a point.
    Inversion,
    /// A rotoinversion n̄, n = 3, 4, 6.
    Rotoinversion,
    /// A reflection m through a point of a line, in a line of the plane or a plane of space.
    Reflection,
    /// A glide reflection: a reflection followed by a translation along its line or plane.
    GlideReflection,
}

/// An operation (W, w) described as ITA describes it under "Symmetry operations" (ITA 2016
/// § 2.1.3.9, pp. 160–161), by the general procedure of ITA (§ 1.2.2.4, pp. 15–17): what it is,
/// the data of the Seitz symbol of W, its intrinsic translation and the location of its symmetry
/// element, exact and in the basis of the setting. `N` is the dimension.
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
pub struct AffineOperationDescription<const N: usize> {
    /// The kind. An operation whose intrinsic translation is a non-zero lattice vector is a screw
    /// rotation or a glide reflection, as it is geometrically, although the symmetry element of
    /// its coset is a rotation axis or a mirror.
    pub kind: AffineOperationKind,
    /// The linear part W described as a point operation: its n, sense and axis, the R of the Seitz
    /// symbol {R|w} (ITA 2016 Tables 1.4.2.1–1.4.2.5, pp. 52–53).
    pub linear: OperationDescription<N>,
    /// For a translation, the translation vector w; none otherwise.
    pub translation: Option<Vector<Rational, N>>,
    /// The location of the symmetry element, as ITA writes it after the symbol (`2 1/4,1/4`,
    /// `b 1/4,y`, `m x+1/2,-x`, `m x+1/2,-x,z`): the points p with (I − W)p = w − `w_g`, `w_g` the
    /// [`intrinsic_translation`](Self::intrinsic_translation); for a rotoinversion its axis, the
    /// line through its [`inversion_point`](Self::inversion_point) fixed by W²; none for the
    /// identity and a translation. Its directions are the shortest lattice vectors of a reduced
    /// echelon basis, the first non-zero component of each positive, each the column of the
    /// parameter named after that component; its constant the point of the element whose
    /// coordinates are zero from the last backwards, as far as the element allows: on a line of
    /// the plane the point where it meets y = 0, or x = 0 for a line along a. In one and two
    /// dimensions the text is the one ITA prints; in space the element is, the text not always
    /// (`docs/conventions.md`, "Axes of operations").
    pub location: Option<Coordinates<N>>,
    /// For a screw rotation or a glide reflection, the intrinsic translation `w_g` = (1/k)·Σ Wʲw over
    /// j = 0, …, k − 1, k the order of W (ITA 2016 § 1.2.2.4, p. 16): the screw part along its
    /// axis, or the glide vector along its line or plane; none where it is zero.
    pub intrinsic_translation: Option<Vector<Rational, N>>,
    /// For a rotoinversion, the inversion point, the one point it fixes; none otherwise.
    pub inversion_point: Option<Vector<Rational, N>>,
}

impl<const N: usize> AffineOperationDescription<N> {
    /// The direction of the line of a reflection or glide reflection of the plane: the shortest
    /// lattice vector along it, its first non-zero component positive, the non-zero column of the
    /// location; none for the other kinds and where the location is no line.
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
        let mut columns = (0..N)
            .map(|j| Uvw(std::array::from_fn(|i| rows[i][j])))
            .filter(|d| d.0.iter().any(|&x| x != 0));
        let first = columns.next()?;
        columns.next().is_none().then_some(first)
    }
}

const OPERATION: &str = "description of an affine operation";

/// An integer as an exact fraction.
fn integer(x: i64) -> BigFraction {
    BigFraction::integer(&BigInt::from_i64(x))
}

/// The matrix d·I + f·W as exact fractions.
fn combination<const N: usize>(d: i64, f: i64, w: &Matrix<i64, N>) -> exact::Rows<N> {
    let rows = w.rows();
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            integer(if i == j { d } else { 0 }).add(&integer(rows[i][j]).mul(&integer(f)))
        })
    })
}

/// One equation a·x = b of a linear system in exact fractions.
type Equation<const N: usize> = ([BigFraction; N], BigFraction);

/// The reduced row echelon form of a linear system, each pivot 1, its zero equations left out, and
/// the columns of the pivots; none where the system has no solution.
fn reduced<const N: usize>(
    mut equations: Vec<Equation<N>>,
) -> Option<(Vec<Equation<N>>, Vec<usize>)> {
    let mut pivots = Vec::new();
    let mut row = 0;
    for column in 0..N {
        let Some(p) = (row..equations.len()).find(|&i| !equations[i].0[column].is_zero()) else {
            continue;
        };
        equations.swap(row, p);
        let pivot = equations[row].0[column].clone();
        let scale = |x: &BigFraction| x.div(&pivot).expect("a pivot is not zero");
        let normal = (
            equations[row].0.each_ref().map(scale),
            scale(&equations[row].1),
        );
        for (i, equation) in equations.iter_mut().enumerate() {
            if i != row && !equation.0[column].is_zero() {
                let f = equation.0[column].clone();
                equation.0 = std::array::from_fn(|j| equation.0[j].sub(&f.mul(&normal.0[j])));
                equation.1 = equation.1.sub(&f.mul(&normal.1));
            }
        }
        equations[row] = normal;
        pivots.push(column);
        row += 1;
    }
    if equations[row..].iter().any(|e| !e.1.is_zero()) {
        return None;
    }
    equations.truncate(row);
    Some((equations, pivots))
}

/// The set of the points x with a·x = t, written as the location of a symmetry element: its
/// directions the shortest lattice vectors of the reduced echelon basis of the solutions of
/// a·x = 0, the first non-zero component of each positive, each in the column of its first
/// non-zero component; its constant the solution whose coordinates are zero from the last
/// backwards, as far as the set allows.
///
/// # Errors
///
/// [`Error::Overflow`] where a direction or the constant does not fit.
fn fixed_set<const N: usize>(a: &exact::Rows<N>, t: &[BigFraction; N]) -> Result<Coordinates<N>> {
    let system: Vec<Equation<N>> = a.iter().cloned().zip(t.iter().cloned()).collect();
    let (equations, pivots) = reduced(system)
        .expect("the fixed set of an operation of the general procedure is not empty");
    // A solution of a·x = 0 for each free column, then their reduced echelon form, so that each
    // direction has its own first non-zero component.
    let free: Vec<Equation<N>> = (0..N)
        .filter(|c| !pivots.contains(c))
        .map(|c| {
            let mut v: [BigFraction; N] = std::array::from_fn(|_| integer(0));
            v[c] = integer(1);
            for (equation, &p) in equations.iter().zip(&pivots) {
                v[p] = integer(0).sub(&equation.0[c]);
            }
            (v, integer(0))
        })
        .collect();
    let mut linear = [[0; N]; N];
    for direction in reduced(free)
        .expect("a homogeneous system has a solution")
        .0
    {
        let d = exact::primitive_integers(&direction.0, OPERATION)?;
        let first = d
            .iter()
            .position(|&x| x != 0)
            .expect("a direction is not zero");
        for (row, x) in linear.iter_mut().zip(d) {
            row[first] = x;
        }
    }
    // The constant: a·x = t with x_i = 0 added from the last coordinate backwards while each
    // equation is independent of those before, until the solution is one point.
    let mut constrained = equations;
    for i in (0..N).rev() {
        if constrained.len() == N {
            break;
        }
        let mut row: [BigFraction; N] = std::array::from_fn(|_| integer(0));
        row[i] = integer(1);
        let mut candidate = constrained.clone();
        candidate.push((row, integer(0)));
        // An equation x_i = 0 that depends on those before either adds nothing or contradicts
        // them; one that does not keeps the system solvable and fixes one more parameter.
        if let Some((next, _)) = reduced(candidate)
            && next.len() > constrained.len()
        {
            constrained = next;
        }
    }
    let point: [BigFraction; N] = std::array::from_fn(|i| constrained[i].1.clone());
    Ok(Coordinates {
        linear: Matrix::new(linear),
        constant: Vector::new(exact::to_rationals(&point, OPERATION)?),
    })
}

/// The order k of W, W^k = I, from its description.
fn order<const N: usize>(linear: &OperationDescription<N>) -> i64 {
    match linear.kind {
        OperationKind::Identity => 1,
        OperationKind::Inversion | OperationKind::Reflection => 2,
        OperationKind::Rotation => i64::from(linear.n),
        // n̄ of odd n has the order 2n.
        OperationKind::Rotoinversion => i64::from(linear.n) * if linear.n % 2 == 1 { 2 } else { 1 },
    }
}

/// The description of an operation (W, w) of any dimension by the general procedure of ITA.
///
/// # Errors
///
/// [`Error::InvalidInput`] where W is no operation of a crystallographic point group;
/// [`Error::Overflow`] only where a result does not fit: the intrinsic translation, a direction or
/// a point of the location, the inversion point, the normal or axis of the linear part. Every
/// value on the way is exact.
pub(crate) fn describe_affine<const N: usize>(
    op: &AffineOp<N>,
) -> Result<AffineOperationDescription<N>> {
    let w = op.linear_part();
    let t = *op.translation_part();
    let linear = describe_point(w)?;
    let description = |kind, translation, location, intrinsic_translation, inversion_point| {
        AffineOperationDescription {
            kind,
            linear,
            translation,
            location,
            intrinsic_translation,
            inversion_point,
        }
    };
    if linear.kind == OperationKind::Identity {
        return Ok(if t.is_zero() {
            description(AffineOperationKind::Identity, None, None, None, None)
        } else {
            description(AffineOperationKind::Translation, Some(t), None, None, None)
        });
    }
    let rows = combination(0, 1, w);
    let tt = exact::components(t.components());
    // The intrinsic translation w_g = (1/k)·Σ Wʲw, and the location part w − w_g.
    let k = order(&linear);
    let mut power = tt.clone();
    let mut sum: [BigFraction; N] = std::array::from_fn(|_| integer(0));
    for _ in 0..k {
        sum = exact::sum(&sum, &power);
        power = exact::image(&rows, &power);
    }
    let intrinsic = sum.map(|x| x.div(&integer(k)).expect("an order is not zero"));
    let location_part = exact::difference(&tt, &intrinsic);
    let screw = Vector::new(exact::to_rationals(&intrinsic, OPERATION)?);
    let screw = (!screw.is_zero()).then_some(screw);
    let identity_minus = combination(1, -1, w);
    match linear.kind {
        OperationKind::Identity => unreachable!("handled above"),
        OperationKind::Rotoinversion => {
            // The inversion point is the one point (W, w) fixes; the axis the line through it
            // that (W, w)² = (W², Ww + w) fixes.
            let point = fixed_set(&identity_minus, &location_part)?.constant;
            let square = exact::product(&rows, &rows);
            let identity_minus_square: exact::Rows<N> = std::array::from_fn(|i| {
                std::array::from_fn(|j| integer(i64::from(i == j)).sub(&square[i][j]))
            });
            let image = exact::sum(&exact::image(&rows, &tt), &tt);
            let axis = fixed_set(&identity_minus_square, &image)?;
            Ok(description(
                AffineOperationKind::Rotoinversion,
                None,
                Some(axis),
                None,
                Some(point),
            ))
        }
        kind => {
            let location = fixed_set(&identity_minus, &location_part)?;
            let kind = match (kind, screw.is_some()) {
                (OperationKind::Inversion, _) => AffineOperationKind::Inversion,
                (OperationKind::Rotation, false) => AffineOperationKind::Rotation,
                (OperationKind::Rotation, true) => AffineOperationKind::ScrewRotation,
                (_, false) => AffineOperationKind::Reflection,
                (_, true) => AffineOperationKind::GlideReflection,
            };
            Ok(description(kind, None, Some(location), screw, None))
        }
    }
}

const DATA: &str = "an operation of the catalogue is crystallographic and has small entries";

impl<K, const N: usize> Describe<K> for AffineOp<N>
where
    K: AffineGroupKey<Operation = Self>,
{
    type Description = AffineOperationDescription<N>;

    fn descriptions(setting: Setting<K>) -> &'static [AffineOperationDescription<N>] {
        let affine = <K as Affine>::affine_of(setting);
        affine.descriptions.get_or_init(|| {
            affine
                .group
                .elements()
                .iter()
                .map(|op| describe_affine(op).expect(DATA))
                .collect()
        })
    }
}

impl<const N: usize> AffineOp<N> {
    /// What the operation is, as [`describe_operations`](Setting::describe_operations) describes
    /// each operation of a group of the catalogue: any operation in the basis of a lattice, for
    /// instance a product of operations, an operation shifted by a lattice translation, or one of
    /// a site-symmetry group (`(W, w + t)`). The translation is taken as it is, not modulo the
    /// lattice: `x+1,y` is a translation, not the identity.
    ///
    /// ```
    /// use symcrys_next::plane_groups::PlaneGroup;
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
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) where W is no operation of a
    /// crystallographic point group; [`Error::Overflow`](crate::Error::Overflow) only where a
    /// result does not fit: the intrinsic translation, a direction or a point of the location, the
    /// inversion point, the normal or axis of the linear part. Every value on the way is exact.
    pub fn describe(&self) -> Result<AffineOperationDescription<N>> {
        describe_affine(self)
    }
}

impl<const N: usize> AffineGroup<N> {
    /// The description of each element, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), as [`AffineOp::describe`] gives
    /// it.
    ///
    /// # Errors
    ///
    /// As [`AffineOp::describe`].
    pub fn describe_operations(&self) -> Result<Vec<AffineOperationDescription<N>>> {
        self.reduced_operations()
            .iter()
            .map(AffineOp::describe)
            .collect()
    }
}

#[cfg(test)]
mod tests;

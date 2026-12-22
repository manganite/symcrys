//! The descriptions of the operations of the groups with translations of every dimension: what
//! each operation is, the data of the Seitz symbol of its linear part, its intrinsic translation and
//! the location of its symmetry element, by the general procedure of ITA (ITA 2016 § 1.2.2.4,
//! pp. 15–17), as ITA gives them in the block "Symmetry operations" of each group (ITA 2016
//! § 2.1.3.9, pp. 160–161; for the frieze groups ITC Vol. E, Part 2, pp. 32–38). Exact, in the
//! basis of the setting.

use super::family::{Describe, Described};
use super::{OperationDescription, OperationKind, describe_point};
use crate::analysis::elements::fixed::location;
use crate::basis::{Coordinates, Uvw};
use crate::catalogue::affine_group::AffineGroupKey;
use crate::catalogue::affine_group::sealed::Affine;
use crate::catalogue::{PointGroupKey, Setting};
use crate::error::Result;
use crate::group::AffineGroup;
use crate::math::exact::{self, BigFraction};
use crate::math::wide::BigInt;
use crate::math::{Matrix, Rational, Vector};
use crate::op::{AffineOp, PointOp};

/// The kind of an operation with a translation part, as ITA names the symmetry operations (ITA
/// 2016 Table 2.1.2.1, p. 145): the identity, a translation, a rotation, a screw rotation, the
/// inversion, a rotoinversion, a reflection or a glide reflection. On a line the reflection
/// through a point is a reflection; in the plane the inversion is the rotation 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

impl AffineOperationKind {
    /// The eight kinds, in the order of the variants.
    ///
    /// ```
    /// use symcrys::AffineOperationKind;
    ///
    /// assert_eq!(AffineOperationKind::ALL.len(), 8);
    /// assert_eq!(AffineOperationKind::ALL[0], AffineOperationKind::Identity);
    /// ```
    pub const ALL: [Self; 8] = [
        Self::Identity,
        Self::Translation,
        Self::Rotation,
        Self::ScrewRotation,
        Self::Inversion,
        Self::Rotoinversion,
        Self::Reflection,
        Self::GlideReflection,
    ];
}

impl std::fmt::Display for AffineOperationKind {
    /// Writes the name that ITA 2016 § 1.2.1 (pp. 12–13) gives the type of isometry, in lower
    /// case and with its words separated by a space: `identity` (the "identity operation",
    /// printed `Identity` in Table 2.1.2.1, p. 145), `translation`, `rotation`, `screw rotation`,
    /// `inversion`, `rotoinversion`, `reflection` or `glide reflection`.
    ///
    /// ```
    /// use symcrys::AffineOperationKind;
    ///
    /// assert_eq!(AffineOperationKind::ScrewRotation.to_string(), "screw rotation");
    /// ```
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Identity => "identity",
            Self::Translation => "translation",
            Self::Rotation => "rotation",
            Self::ScrewRotation => "screw rotation",
            Self::Inversion => "inversion",
            Self::Rotoinversion => "rotoinversion",
            Self::Reflection => "reflection",
            Self::GlideReflection => "glide reflection",
        })
    }
}

impl std::str::FromStr for AffineOperationKind {
    type Err = crate::error::Error;

    /// Reads the name as [`Display`](std::fmt::Display) writes it, its words separated by any
    /// white space and in any case.
    ///
    /// ```
    /// use symcrys::AffineOperationKind;
    ///
    /// assert_eq!(
    ///     " Glide  Reflection ".parse::<AffineOperationKind>()?,
    ///     AffineOperationKind::GlideReflection
    /// );
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`](crate::Error::Parse) for any other text.
    fn from_str(text: &str) -> crate::error::Result<Self> {
        crate::error::named("AffineOperationKind::from_str", || {
            /// The operation of the error, which `named` replaces by this method.
            const OPERATION: &str = "reading of a kind of affine operation";
            crate::catalogue::read_name(text, &Self::ALL, &[]).ok_or_else(|| {
                crate::error::Error::Parse {
                    operation: OPERATION,
                    input: text.to_string(),
                    expected: crate::error::one_of("a kind of operation", Self::ALL).into(),
                }
            })
        })
    }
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
    /// symbol {R|w}. For an operation of a setting it is the description the setting of the point
    /// group gives, along its symmetry directions, the Seitz symbol ITA prints (ITA 2016 Tables
    /// 1.4.2.1–1.4.2.5, pp. 52–53). An operation described without a setting
    /// ([`AffineOp::describe`], [`AffineGroup::describe_operations`]) has the axis or normal of
    /// its own, the shortest integer vector along it with its first non-zero component positive,
    /// and the sense about it: in the plane the printed Seitz symbol, in space at times the
    /// opposite axis and sense (`z,-x,-y` is `3-_1-11`, ITA prints `3+_-11-1` along the symmetry
    /// direction [-1,1,-1]; `docs/conventions.md`, "Axes of operations").
    pub linear: OperationDescription<N>,
    /// For a translation, the translation vector w; none otherwise.
    pub translation: Option<Vector<Rational, N>>,
    /// The location of the symmetry element, as ITA writes it after the symbol (`2 1/4,1/4`,
    /// `b 1/4,y`, `m x+1/2,-x`, `m x+1/2,-x,z`): the points p with (I − W)p = w − `w_g`, `w_g` the
    /// [`intrinsic_translation`](Self::intrinsic_translation); for a rotoinversion its axis, the
    /// line through its [`inversion_point`](Self::inversion_point) fixed by W²; none for the
    /// identity and a translation. Its directions are the shortest integer vectors of a reduced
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
    /// integer vector along it, its first non-zero component positive, the non-zero column of the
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
/// [`Error::InvalidInput`](crate::Error::InvalidInput) where W is no operation of a
/// crystallographic point group; [`Error::Overflow`](crate::Error::Overflow) only where a result
/// does not fit: the intrinsic translation, a direction or a point of the location, the inversion
/// point, the normal or axis of the linear part. Every value on the way is exact.
pub(crate) fn describe_affine<const N: usize>(
    op: &AffineOp<N>,
) -> Result<AffineOperationDescription<N>> {
    describe_parts(op.linear_part(), *op.translation_part())
}

/// The description of the operation (W, w) given by its parts, as [`describe_affine`] gives it;
/// for a point operation w = 0, so that it is described without being made an affine one.
///
/// # Errors
///
/// As [`describe_affine`].
pub(crate) fn describe_parts<const N: usize>(
    w: &Matrix<i64, N>,
    t: Vector<Rational, N>,
) -> Result<AffineOperationDescription<N>> {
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
            let point = location(&identity_minus, &location_part, OPERATION)?.constant;
            let square = exact::product(&rows, &rows);
            let identity_minus_square: exact::Rows<N> = std::array::from_fn(|i| {
                std::array::from_fn(|j| integer(i64::from(i == j)).sub(&square[i][j]))
            });
            let image = exact::sum(&exact::image(&rows, &tt), &tt);
            let axis = location(&identity_minus_square, &image, OPERATION)?;
            Ok(description(
                AffineOperationKind::Rotoinversion,
                None,
                Some(axis),
                None,
                Some(point),
            ))
        }
        kind => {
            let location = location(&identity_minus, &location_part, OPERATION)?;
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

/// The operations of a setting of a group with translations are described as
/// [`describe_affine`] describes them, their linear parts as the setting of the point group
/// describes them, along its symmetry directions: in space the sign of an axis is that of the
/// Seitz symbol of ITA only along the symmetry directions of a setting.
impl<K, const N: usize> Describe<K> for AffineOp<N>
where
    K: AffineGroupKey<Operation = Self>,
    K::PointGroup: Described<N> + PointGroupKey<Operation = PointOp<N>>,
{
    type Description = AffineOperationDescription<N>;

    fn descriptions(setting: Setting<K>) -> &'static [AffineOperationDescription<N>] {
        let affine = <K as Affine>::affine_of(setting);
        affine.descriptions.get_or_init(|| {
            // The operations of the map are those of the setting of the point group, in their
            // order, so that the index of a linear part is that of its description.
            let linear = K::PointGroup::descriptions_of(setting.point_group());
            affine
                .group
                .elements()
                .iter()
                .zip(setting.point_group_map().correspondence())
                .map(|(op, &j)| AffineOperationDescription {
                    linear: linear[j],
                    ..describe_affine(op).expect(DATA)
                })
                .collect()
        })
    }
}

impl<const N: usize> AffineOp<N> {
    /// What the operation is, as [`describe_operations`](Setting::describe_operations) describes
    /// each operation of a group of the catalogue, its linear part without a setting
    /// ([`linear`](AffineOperationDescription::linear)): any operation in the basis of a lattice, for
    /// instance a product of operations, an operation shifted by a lattice translation, or one of
    /// a site-symmetry group (`(W, w + t)`). The translation is taken as it is, not modulo the
    /// lattice: `x+1,y` is a translation, not the identity.
    ///
    /// ```
    /// use symcrys::plane_groups::PlaneGroup;
    /// use symcrys::{AffineOp, AffineOperationKind, NonMagnetic, Rational, Vector};
    ///
    /// // The glide reflection -x,y+1/2 of pg, shifted by one cell along a: its line is x = 1/2.
    /// let glide = PlaneGroup::Pg.standard_setting().operations()[1];
    /// let cell = Vector::new([Rational::from(1), Rational::ZERO]);
    /// let shifted = AffineOp::new(
    ///     *glide.linear_part(),
    ///     glide.translation_part().checked_add(&cell)?,
    ///     NonMagnetic,
    /// )?;
    /// let description = shifted.describe()?;
    /// assert_eq!(description.kind, AffineOperationKind::GlideReflection);
    /// assert_eq!(description.location.unwrap().to_string(), "1/2,y");
    /// assert_eq!(glide.describe()?.location.unwrap().to_string(), "0,y");
    /// # Ok::<(), symcrys::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`](crate::Error::InvalidInput) where W is no operation of a
    /// crystallographic point group; [`Error::Overflow`](crate::Error::Overflow) only where a
    /// result does not fit: the intrinsic translation, a direction or a point of the location, the
    /// inversion point, the normal or axis of the linear part. Every value on the way is exact.
    pub fn describe(&self) -> Result<AffineOperationDescription<N>> {
        crate::error::named("AffineOp::describe", || describe_affine(self))
    }
}

impl<const N: usize> AffineGroup<N> {
    /// The description of each element, in the order of
    /// [`reduced_operations`](AffineGroup::reduced_operations), as [`AffineOp::describe`] gives
    /// it, without a setting.
    ///
    /// # Errors
    ///
    /// As [`AffineOp::describe`].
    pub fn describe_operations(&self) -> Result<Vec<AffineOperationDescription<N>>> {
        crate::error::named("AffineGroup::describe_operations", || {
            self.reduced_operations()
                .iter()
                .map(AffineOp::describe)
                .collect()
        })
    }
}

#[cfg(test)]
mod tests;
